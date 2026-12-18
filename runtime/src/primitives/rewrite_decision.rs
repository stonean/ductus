//! `rewrite-decision` — replace one stored waiver, or a person's deferral of a real bug, in a
//! review record with the decision a person re-judged for it (spec 079, AC33), leaving every
//! other entry and field as the run wrote it.
//!
//! A review run per record would re-judge nothing it was asked to: it keeps a decision on a
//! file its scope does not hold and expires one its passes do not observe again (AC24). So
//! the re-judged decision is written here, by its key, over the entry `process-decisions`
//! applies for it. A waiver is rewritten, since it holds nothing, so replacing it moves no
//! count; and so is a person's deferral of a real bug that is no broken contract, into a
//! person's waiver alone, since a real bug counts in no tier (spec 079, task 56). Any other
//! deferral can hold `done` through a count or `open-findings`, which only the review that
//! re-judges it re-derives. Of what the new decision holds, the record gains only what
//! `write-review` would list for it: a real bug or a broken contract deferred to work that
//! does not release it puts the key's file in `open-findings`, unless the deferral names a
//! work item and the finding is a real bug, a broken contract marked one included (task 55),
//! and a real bug's waiver takes out the file its deferral held there, refused when anything
//! else may hold it.
//!
//! The edit is `prune-review`'s line splice over its list reader ([`ListSpan`]): the entry's
//! lines become [`decisions::render`]'s rendering of it, a list emptied loses its key, and
//! the record is read back through its readers and refused when a field but the two lists
//! it edits reads differently. The write is guarded by [`ReadSnapshot`] (`BE-TXN-002`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::SystemTime;

use crate::primitives::decisions::{self, DECISIONS_KEY, RULE_DECIDER, RawDecision};
use crate::primitives::prune_review::{ListSpan, content, others_than};
use crate::primitives::review_subject::ReviewSubject;
use crate::primitives::{
    PrimitiveError, ReadSnapshot, Result, guarded, line_ending_of, recorded_list_in,
    split_frontmatter_with_offset, validate_single_line,
};
use crate::schema::paths;
use crate::schema::primitives::{
    DecisionOutcome, DecisionRef, Disposition, DispositionOutcome, ReviewBlock,
    RewriteDecisionArgs, RewriteDecisionResult, StoredDecisionEntry,
};

const PRIMITIVE: &str = "rewrite-decision";

/// The list a review record names what it leaves open in.
const OPEN_FINDINGS: &str = "open-findings";

/// The field `write-review` renders right after `open-findings`, which a record holding no
/// such list gains it before.
const AFTER_OPEN_FINDINGS: &str = "skipped-passes:";

/// Execute the `rewrite-decision` primitive against the given project root, stamping the
/// decision from the clock.
///
/// # Errors
///
/// - [`PrimitiveError::MissingArgument`] when neither `feature` nor `project` is given, a
///   `key` or `from-decided-at` is blank, or a deferral or waiver names no `decided-by`.
/// - [`PrimitiveError::InvalidArgument`] naming `project` when both are given; the record's
///   argument when it is absent or holds `fix-rounds-open: true`; `key` when no well-formed
///   entry carries it, when that entry is a deferral but a person's of a real bug that is no
///   broken contract, when a real bug or broken contract left open names no file, or when
///   the file a real bug's deferral holds open may be held by another finding;
///   `disposition.outcome` when such a deferral would become anything but a waiver;
///   `from-decided-at` when the entry holds another `decided-at`;
///   `decided-by` when it is `rule` or spans lines; `real-bug` on a violation's key; and the
///   `disposition` field at fault for an undispositioned outcome, the rule's waiver, a
///   companion `require_companion` refuses or one spanning lines, work that does not exist,
///   and a violation's deferral that releases nothing.
/// - [`PrimitiveError::InvalidPath`] / [`PrimitiveError::FeatureNotFound`] as
///   [`ReviewSubject::resolve`] states, and for a deferral's target leaving the project.
/// - [`PrimitiveError::MissingFrontmatter`], [`PrimitiveError::UnclosedFrontmatter`] or
///   [`PrimitiveError::Yaml`] when the record or its `decisions:` list does not parse.
/// - [`PrimitiveError::UnsplicableRecord`] when the edit cannot be made line by line
///   without changing what it does not edit.
/// - [`PrimitiveError::ChangedSinceRead`] when the record changed between the read and
///   the write (`BE-TXN-002`): nothing is written.
/// - [`PrimitiveError::InvalidSpecsRoot`] / [`PrimitiveError::Toml`] when the project
///   config's `[paths] specs-root` is invalid or the config does not parse.
/// - [`PrimitiveError::Io`] on filesystem failure.
pub fn run(args: &RewriteDecisionArgs, repo: &Path) -> Result<RewriteDecisionResult> {
    rewrite(args, repo, &crate::session::iso8601_utc(SystemTime::now()))
}

/// [`run`], the decision stamped `now`.
fn rewrite(args: &RewriteDecisionArgs, repo: &Path, now: &str) -> Result<RewriteDecisionResult> {
    let feature = one_record(args)?;
    let author = check_decision(args)?;
    let root = paths::Paths::load(repo)?.specs_root;
    let (subject, _) = ReviewSubject::resolve(feature, repo, &root)?;
    let rel = subject.record_rel(&root);
    let record = record_argument(args);
    let snapshot = ReadSnapshot::read(repo, &rel)?;
    let Some(text) = snapshot.text()? else {
        return Err(invalid(record, format!("{rel} holds no review record")));
    };
    let path = Path::new(&rel);
    let (fm, _, offset) = split_frontmatter_with_offset(text, path)?;
    let block: ReviewBlock = serde_norway::from_str(fm).map_err(|source| PrimitiveError::Yaml {
        path: path.into(),
        source,
    })?;
    if block.fix_rounds_open == Some(true) {
        return Err(invalid(
            record,
            format!("{rel} holds `fix-rounds-open: true`, so it is the open run's to write"),
        ));
    }
    let stored: Vec<RawDecision> = recorded_list_in(fm, path, DECISIONS_KEY)?;
    let judged = judge(
        args,
        repo,
        (&root, subject.feature()),
        &block,
        &stored,
        &rel,
    )?;
    let entry = &stored[judged.first];
    let written = written_entry(args, entry, &judged, now, author);
    // A deferral or waiver takes the first entry's place; every other entry under the key
    // goes, as `merge` replaces them, and `fixed` removes them all.
    let removed: BTreeSet<usize> = judged
        .under_key
        .iter()
        .copied()
        .filter(|index| written.is_none() || *index != judged.first)
        .collect();
    let mut open = block.open_findings.clone();
    let unlisted = judged
        .closed_finding
        .as_deref()
        .and_then(|file| open.iter().position(|path| path == file));
    if let Some(at) = unlisted {
        open.remove(at);
    }
    let listed = judged
        .open_finding
        .as_deref()
        .filter(|file| !open.iter().any(|path| path == file));
    let insert_at = listed.map(|file| {
        let at = open.iter().filter(|path| path.as_str() < file).count();
        open.insert(at, file.to_string());
        at
    });

    let unsplicable = |reason: String| PrimitiveError::UnsplicableRecord {
        path: path.into(),
        reason,
    };
    let edit = Edit {
        entries: stored.len(),
        first: judged.first,
        removed: &removed,
        written: written.as_ref(),
        listed: listed.zip(insert_at),
        unlisted,
        listed_before: block.open_findings.len(),
    };
    let new_fm = splice_frontmatter(fm, &edit, line_ending_of(text)).map_err(unsplicable)?;
    let after = format!("{}{new_fm}{}", &text[..offset], &text[offset + fm.len()..]);
    read_back(fm, &after, path, &edit, &open).map_err(unsplicable)?;
    guarded::write_guarded(&snapshot, &after)?;
    Ok(RewriteDecisionResult {
        path: rel,
        before: stored_entry(entry),
        after: written.as_ref().map(stored_entry),
        removed_count: removed.len(),
        open_finding: judged.open_finding,
        closed_finding: judged.closed_finding,
    })
}

/// What a call's decision does to the stored entry it names.
struct Judged {
    /// Every well-formed entry carrying the key, by index.
    under_key: Vec<usize>,
    /// The entry `process-decisions` applies for the key, the first of them.
    first: usize,
    /// The key as that entry stores it, flattened.
    key: String,
    /// The entry is, or the call marks it, a real bug's decision.
    real_bug: bool,
    /// The entry is a broken contract's decision.
    contract_break: bool,
    /// The file the decision leaves open, which `open-findings` lists.
    open_finding: Option<String>,
    /// The file a real bug's deferral held open, which its waiver takes out of
    /// `open-findings`.
    closed_finding: Option<String>,
}

/// Find the waiver, or the real bug's deferral, the call names in `stored`, the record at
/// `rel` whose frontmatter is `block`, and judge what its new decision holds, refusing what
/// would move a count, hold `done` unlisted or take out of `open-findings` a file another
/// finding may hold: `root` is the spec root, and `feature` the record's, none for the
/// project's.
fn judge(
    args: &RewriteDecisionArgs,
    repo: &Path,
    (root, feature): (&str, Option<&str>),
    block: &ReviewBlock,
    stored: &[RawDecision],
    rel: &str,
) -> Result<Judged> {
    let under_key: Vec<(usize, DecisionRef)> = stored
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| entry.to_ref().ok().map(|decision| (index, decision)))
        .filter(|(_, decision)| decisions::same_key(&decision.key, &args.key))
        .collect();
    let Some((first, applied)) = under_key.first() else {
        return Err(invalid(
            "key",
            format!("no well-formed decision in {rel} carries it"),
        ));
    };
    let entry = &stored[*first];
    let violation = decisions::is_violation_key(&applied.key);
    let a_real_bugs_deferral = applied.outcome == DecisionOutcome::Deferred
        && entry.real_bug == Some(true)
        && entry.contract_break != Some(true)
        && !violation;
    if applied.outcome != DecisionOutcome::Waived && !a_real_bugs_deferral {
        return Err(invalid(
            "key",
            "its decision is a deferral, which can hold `done` and is re-decided by the review \
             that re-judges it; only a waiver, or a person's deferral of a real bug that is no \
             broken contract, is rewritten",
        ));
    }
    if a_real_bugs_deferral && args.disposition.outcome != DispositionOutcome::Waived {
        return Err(invalid(
            "disposition.outcome",
            "a real bug's deferral is rewritten only as a person's waiver, which moves no count",
        ));
    }
    let decided_at = entry.decided_at.as_deref().map(str::trim);
    if decided_at != Some(args.from_decided_at.trim()) {
        return Err(invalid(
            "from-decided-at",
            format!(
                "the decision was decided at {}, so it changed since it was judged",
                decided_at.unwrap_or_default()
            ),
        ));
    }
    if violation && args.real_bug {
        return Err(invalid(
            "real-bug",
            "a violation is gating by its tier; a real bug is an observation's mark",
        ));
    }
    let disposition = &args.disposition;
    decisions::refuse_missing_work(
        repo,
        PRIMITIVE,
        "disposition",
        disposition,
        &applied.key,
        stored,
        &[],
    )?;
    let deferred = disposition.outcome == DispositionOutcome::Deferred;
    let released = deferred && decisions::releases(repo, root, feature, disposition);
    if violation && deferred && !released {
        return Err(invalid(
            "disposition",
            "a violation deferred to work that does not release it is counted, and only a \
             review run derives the counts: defer it to another spec's work still to do, or \
             decide it in a review",
        ));
    }
    let real_bug = args.real_bug || entry.real_bug == Some(true);
    let contract_break = entry.contract_break == Some(true);
    let left_open = deferred
        && !released
        && (real_bug || contract_break)
        && !(real_bug && decisions::defers_to_a_work_item(disposition));
    let open_finding = if left_open {
        let file = decisions::key_anchor(&applied.key).ok_or_else(|| {
            invalid(
                "key",
                "it names no file, so the finding the decision leaves open cannot be listed \
                 in `open-findings`",
            )
        })?;
        Some(file.to_string())
    } else {
        None
    };
    let closed_finding = if a_real_bugs_deferral {
        closed_by_the_waiver(repo, (root, feature), block, stored, *first, rel)?
    } else {
        None
    };
    Ok(Judged {
        under_key: under_key.iter().map(|(index, _)| *index).collect(),
        first: *first,
        key: applied.key.clone(),
        real_bug,
        contract_break,
        open_finding,
        closed_finding,
    })
}

/// The file `open-findings` lists for a real bug's deferral at `first` in `stored`, which
/// its waiver takes out: none when the deferral releases the bug, names a work item, or
/// the list does not hold its file. Refused when anything else in the record at `rel` may
/// hold that file — a counted violation, an undispositioned finding, a dispositions map
/// the record lacks, or another stored decision leaving the file open — since only the
/// review that re-derives the list can tell which holds it.
fn closed_by_the_waiver(
    repo: &Path,
    (root, feature): (&str, Option<&str>),
    block: &ReviewBlock,
    stored: &[RawDecision],
    first: usize,
    rel: &str,
) -> Result<Option<String>> {
    let leaves_open = |entry: &RawDecision| -> Option<String> {
        let decision = entry.to_ref().ok()?;
        let marked = entry.real_bug == Some(true) || entry.contract_break == Some(true);
        if decision.outcome != DecisionOutcome::Deferred || !marked {
            return None;
        }
        let disposition = Disposition {
            outcome: DispositionOutcome::Deferred,
            target: decision.target.clone(),
            task: decision.task.clone(),
            work_item: decision.work_item.clone(),
            ..Disposition::default()
        };
        let released = decisions::releases(repo, root, feature, &disposition)
            || (entry.real_bug == Some(true) && decisions::defers_to_a_work_item(&disposition));
        (!released)
            .then(|| decisions::key_anchor(&decision.key).map(str::to_string))
            .flatten()
    };
    let Some(file) = leaves_open(&stored[first]) else {
        return Ok(None);
    };
    if !block.open_findings.contains(&file) {
        return Ok(None);
    }
    let key = stored[first]
        .to_ref()
        .map(|decision| decision.key)
        .unwrap_or_default();
    let undispositioned = block
        .dispositions
        .as_ref()
        .map(|counts| counts.undispositioned);
    let held_elsewhere = block.must_violations > 0
        || block.should_violations > 0
        || undispositioned != Some(0)
        || stored.iter().any(|entry| {
            entry
                .to_ref()
                .is_ok_and(|decision| !decisions::same_key(&decision.key, &key))
                && leaves_open(entry).as_deref() == Some(file.as_str())
        });
    if held_elsewhere {
        return Err(invalid(
            "key",
            format!(
                "its deferral leaves `{file}` in {rel}'s `{OPEN_FINDINGS}`, where a counted \
                 violation, an undispositioned finding or another stored decision may hold it \
                 too, so only the review that re-derives the list can take it out"
            ),
        ));
    }
    Ok(Some(file))
}

/// The entry the call's decision writes in place of `entry`, none for `fixed`: the decision
/// with its companion, stamped `now` and `author`, keeping the entry's key as stored, its
/// `covers` and open-schema fields, and both marks.
fn written_entry(
    args: &RewriteDecisionArgs,
    entry: &RawDecision,
    judged: &Judged,
    now: &str,
    author: Option<String>,
) -> Option<RawDecision> {
    decisions::decision_for(&args.disposition, &judged.key).map(|decision| RawDecision {
        key: entry.key.clone(),
        outcome: Some(
            match decision.outcome {
                DecisionOutcome::Deferred => "deferred",
                DecisionOutcome::Waived => "waived",
            }
            .to_string(),
        ),
        target: decision.target,
        task: decision.task,
        work_item: decision.work_item,
        reason: decision.reason,
        covers: entry.covers,
        gating: None,
        contract_break: judged.contract_break.then_some(true),
        real_bug: judged.real_bug.then_some(true),
        decided_at: Some(now.to_string()),
        decided_by: author,
        extra: entry.extra.clone(),
    })
}

/// The feature whose record a call names, or none for the project record: exactly one of
/// `feature` and `project`, so a call that lost its feature is refused rather than applied
/// to the project record.
fn one_record(args: &RewriteDecisionArgs) -> Result<Option<&str>> {
    match (args.feature.as_deref(), args.project) {
        (Some(_), true) => Err(invalid(
            "project",
            "it names the project record, which takes no feature",
        )),
        (None, false) => Err(PrimitiveError::MissingArgument {
            primitive: PRIMITIVE.into(),
            argument: "feature".into(),
            reason: "name the feature whose review.md holds the decision, or set project for \
                     the project record"
                .into(),
        }),
        (feature, _) => Ok(feature),
    }
}

/// The argument naming the record a call rewrites.
fn record_argument(args: &RewriteDecisionArgs) -> &'static str {
    if args.project { "project" } else { "feature" }
}

/// Check the key, the judgment's `from-decided-at` and the decision, and return who made
/// it: none for `fixed`, which stores nothing.
fn check_decision(args: &RewriteDecisionArgs) -> Result<Option<String>> {
    let missing = |argument: &str, reason: &str| PrimitiveError::MissingArgument {
        primitive: PRIMITIVE.into(),
        argument: argument.into(),
        reason: reason.into(),
    };
    if args.key.trim().is_empty() {
        return Err(missing("key", "the stored decision is named by its key"));
    }
    if args.from_decided_at.trim().is_empty() {
        return Err(missing(
            "from-decided-at",
            "the stored decision's decided-at as it was judged",
        ));
    }
    let disposition = &args.disposition;
    match disposition.outcome {
        DispositionOutcome::Undispositioned => {
            return Err(invalid(
                "disposition.outcome",
                "a rewrite records a decision: fixed, deferred or waived",
            ));
        }
        DispositionOutcome::Waived if disposition.by_rule => {
            return Err(invalid(
                "disposition.by-rule",
                "the rule waives only in the run that observed the finding; a rewrite records \
                 a person's decision or a fix",
            ));
        }
        _ => {}
    }
    for (argument, companion) in
        decisions::require_companion(PRIMITIVE, "disposition", disposition)?
    {
        validate_single_line(PRIMITIVE, &argument, companion)?;
    }
    if disposition.outcome == DispositionOutcome::Fixed {
        return Ok(None);
    }
    let who = decisions::nonblank(args.decided_by.as_deref())
        .map(str::trim)
        .ok_or_else(|| missing("decided-by", "a deferral or a waiver names who decided it"))?;
    if who == RULE_DECIDER {
        return Err(invalid(
            "decided-by",
            "`rule` is the disposition rule's, which decides only in a run",
        ));
    }
    validate_single_line(PRIMITIVE, "decided-by", who)?;
    Ok(Some(who.to_string()))
}

/// The edit a call makes to its record's frontmatter.
struct Edit<'a> {
    /// How many entries `decisions:` holds.
    entries: usize,
    /// The index of the entry applied for the key.
    first: usize,
    /// The entries removed, by index.
    removed: &'a BTreeSet<usize>,
    /// The entry written in the first's place; none for `fixed`.
    written: Option<&'a RawDecision>,
    /// The file added to `open-findings`, and the index it takes there.
    listed: Option<(&'a str, usize)>,
    /// The index in `open-findings` of the file taken out of it.
    unlisted: Option<usize>,
    /// How many paths `open-findings` held.
    listed_before: usize,
}

/// `fm` with [`Edit`] made line by line: the first entry's lines replaced by the written
/// entry's, every removed entry's dropped, a list emptied dropped with its key, the listed
/// file inserted where it sorts in `open-findings`, which a record without one gains before
/// its `skipped-passes:` line, as `write-review` orders them, and the unlisted file's line
/// dropped, the list's key with it when it was the only one. Each line written ends as the
/// record's lines do. `Err` names what would not split into one item per entry.
fn splice_frontmatter(
    fm: &str,
    edit: &Edit<'_>,
    ending: &str,
) -> std::result::Result<String, String> {
    let lines: Vec<&str> = fm.split_inclusive('\n').collect();
    let span = |key: &str, entries: usize| -> std::result::Result<ListSpan, String> {
        ListSpan::of(&lines, key)
            .filter(|span| span.items.len() == entries)
            .ok_or_else(|| {
                format!(
                    "its `{key}:` list's {entries} entries are not {entries} items at two \
                     spaces under a `{key}:` line"
                )
            })
    };
    let list = span(DECISIONS_KEY, edit.entries)?;
    let mut dropped: BTreeSet<usize> = BTreeSet::new();
    let mut inserted: BTreeMap<usize, String> = BTreeMap::new();
    if edit.removed.len() == edit.entries {
        dropped.extend(list.key..list.end);
    } else {
        for &index in edit.removed {
            dropped.extend(list.item(index));
        }
    }
    if let Some(entry) = edit.written {
        let item = list.item(edit.first);
        dropped.extend(item.clone());
        let mut rendered = String::new();
        decisions::render(&mut rendered, std::slice::from_ref(entry));
        let lines = rendered
            .strip_prefix(&format!("{DECISIONS_KEY}:\n"))
            .unwrap_or_default();
        inserted.insert(item.start, lines.replace('\n', ending));
    }
    if let Some((file, at)) = edit.listed {
        let line = format!(
            "  - {}{ending}",
            crate::primitives::write_review::yaml_string(file)
        );
        if edit.listed_before == 0 {
            let before = lines
                .iter()
                .position(|line| content(line).starts_with(AFTER_OPEN_FINDINGS))
                .ok_or_else(|| {
                    format!(
                        "it holds no `{AFTER_OPEN_FINDINGS}` line to list `{OPEN_FINDINGS}` before"
                    )
                })?;
            let opened = inserted.entry(before).or_default();
            opened.push_str(OPEN_FINDINGS);
            opened.push(':');
            opened.push_str(ending);
            opened.push_str(&line);
        } else {
            // A list ending the frontmatter has no line to insert before, so the file is not
            // written there, and the read-back refuses the edit.
            let open = span(OPEN_FINDINGS, edit.listed_before)?;
            let before = open.items.get(at).copied().unwrap_or(open.end);
            inserted.entry(before).or_default().push_str(&line);
        }
    }
    if let Some(at) = edit.unlisted {
        let open = span(OPEN_FINDINGS, edit.listed_before)?;
        if edit.listed_before == 1 {
            dropped.extend(open.key..open.end);
        } else {
            dropped.extend(open.item(at));
        }
    }
    let mut spliced = String::with_capacity(fm.len());
    for (at, line) in lines.iter().enumerate() {
        if let Some(text) = inserted.get(&at) {
            spliced.push_str(text);
        }
        if !dropped.contains(&at) {
            spliced.push_str(line);
        }
    }
    // The frontmatter ends without its last newline, which the closing fence holds, so an
    // entry written at its last line leaves a newline the fence would double.
    if !fm.ends_with('\n') && spliced.ends_with('\n') {
        spliced.pop();
    }
    Ok(spliced)
}

/// Refuse a spliced record that does not read, through the readers every consumer uses, as
/// the original with the edit made: every field but `decisions:` and `open-findings` the
/// same value, whether or not the record's schema names it; `decisions:` the same less the
/// removed entries, the written one in the first's place; and `open-findings` as `open`.
fn read_back(
    before_fm: &str,
    after: &str,
    path: &Path,
    edit: &Edit<'_>,
    open: &[String],
) -> std::result::Result<(), String> {
    let (after_fm, _, _) =
        split_frontmatter_with_offset(after, path).map_err(|error| error.to_string())?;
    let edited = [DECISIONS_KEY, OPEN_FINDINGS];
    if others_than(before_fm, &edited)? != others_than(after_fm, &edited)? {
        return Err(format!(
            "a field beside `{DECISIONS_KEY}:` and `{OPEN_FINDINGS}` would change"
        ));
    }
    let list = |fm: &str| {
        recorded_list_in::<serde_norway::Value>(fm, path, DECISIONS_KEY)
            .map_err(|error| error.to_string())
    };
    let before = list(before_fm)?;
    let after_list = list(after_fm)?;
    let mut expected = before
        .into_iter()
        .enumerate()
        .filter(|(index, _)| !edit.removed.contains(index))
        .map(|(index, entry)| (index != edit.first || edit.written.is_none()).then_some(entry));
    let mut read = after_list.into_iter();
    loop {
        match (expected.next(), read.next()) {
            (None, None) => break,
            (Some(Some(kept)), Some(entry)) if kept == entry => {}
            (Some(None), Some(entry))
                if serde_norway::from_value::<RawDecision>(entry.clone())
                    .ok()
                    .as_ref()
                    == edit.written => {}
            _ => {
                return Err(format!(
                    "its `{DECISIONS_KEY}:` list would not read as the edit leaves it"
                ));
            }
        }
    }
    let listed: Vec<String> =
        recorded_list_in(after_fm, path, OPEN_FINDINGS).map_err(|error| error.to_string())?;
    if listed != open {
        return Err(format!(
            "its `{OPEN_FINDINGS}` list would not read as the edit leaves it"
        ));
    }
    Ok(())
}

/// A stored entry's fields as the result reports them.
fn stored_entry(entry: &RawDecision) -> StoredDecisionEntry {
    StoredDecisionEntry {
        key: entry.key.clone().unwrap_or_default(),
        outcome: decisions::rendered_outcome(entry.outcome.as_deref())
            .unwrap_or_default()
            .trim()
            .to_string(),
        target: entry.target.clone(),
        task: entry.task.clone(),
        work_item: entry.work_item.clone(),
        reason: entry.reason.clone(),
        covers: entry.covers,
        contract_break: entry.contract_break == Some(true),
        real_bug: entry.real_bug == Some(true),
        decided_at: entry.decided_at.clone(),
        decided_by: entry.decided_by.clone(),
    }
}

/// `argument` refused for `reason`.
fn invalid(argument: &str, reason: impl Into<String>) -> PrimitiveError {
    PrimitiveError::InvalidArgument {
        primitive: PRIMITIVE.into(),
        argument: argument.into(),
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::primitives::git_fixture::write;
    use crate::schema::primitives::Disposition;

    const RECORD: &str = "specs/001-x/review.md";
    const NOW: &str = "2026-12-07T00:00:00Z";
    const T0: &str = "2026-11-01T00:00:00Z";

    /// A rule's waiver of an observation in 001-x's code.
    const A: &str = "bug: a — `src/a.rs`";
    /// A person's waiver carrying an open-schema field.
    const B: &str = "bug: b — `src/b.rs`";
    /// A person's waiver of a violation covering two findings.
    const C: &str = "rule SEC-BE-014 at src/c.rs in `walk`";
    /// A deferral to another spec's work.
    const D: &str = "bug: d — `src/d.rs`";
    /// A person's waiver of a broken contract.
    const E: &str = "bug: e — `src/e.rs`";

    const HEAD: &str = "---\nspec: 001-x\nlast-run: 2026-11-01T00:00:00Z\nmust-violations: 0\n\
                        contract-breaks: 0\nskipped-passes: []\nx-custom: kept\nblocking: false\n\
                        dispositions:\n  fixed: 0\n  deferred: 1\n  waived: 4\n  undispositioned: 0\n";
    const TAIL: &str = "---\n\n# Review — 001-x\n\n## Summary\n\nA run.\n";

    fn waiver(key: &str, by: &str, extra: &str) -> String {
        format!(
            "  - key: \"{key}\"\n    outcome: waived\n    reason: why\n{extra}    \
             decided-at: {T0}\n    decided-by: {by}\n"
        )
    }

    fn entries() -> Vec<String> {
        vec![
            waiver(A, "rule", ""),
            waiver(B, "dev@example.com", "") + "    x-note: kept\n",
            waiver(C, "dev@example.com", "    covers: 2\n"),
            format!(
                "  - key: \"{D}\"\n    outcome: deferred\n    target: specs/002-y/tasks.md\n    \
                 task: \"3\"\n    decided-at: {T0}\n    decided-by: dev@example.com\n"
            ),
            waiver(E, "dev@example.com", "    contract-break: true\n"),
        ]
    }

    /// A record holding `entries` as its `decisions:` list, after `head`.
    fn record_with(head: &str, entries: &[String]) -> String {
        let list: String = entries.concat();
        format!("{head}decisions:\n{list}{TAIL}")
    }

    fn full_record() -> String {
        record_with(HEAD, &entries())
    }

    /// Spec 001-x, `in-progress` with task 1 open, holding `record`; spec 002-y with task 3
    /// open; and spec 003-z `done`.
    fn project(record: &str) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(
            &root.join("specs/001-x/spec.md"),
            "---\nstatus: in-progress\n---\n# 001\n",
        );
        write(
            &root.join("specs/001-x/tasks.md"),
            "# Tasks\n\n## 1. Fix\n\n- [ ] Fix it\n",
        );
        write(
            &root.join("specs/002-y/spec.md"),
            "---\nstatus: in-progress\n---\n# 002\n",
        );
        write(
            &root.join("specs/002-y/tasks.md"),
            "# Tasks\n\n## 3. Other\n\n- [ ] Do it\n",
        );
        write(
            &root.join("specs/003-z/spec.md"),
            "---\nstatus: done\n---\n# 003\n",
        );
        write(&root.join(RECORD), record);
        tmp
    }

    fn read(repo: &Path) -> String {
        std::fs::read_to_string(repo.join(RECORD)).unwrap()
    }

    fn waived(reason: &str) -> Disposition {
        Disposition {
            outcome: DispositionOutcome::Waived,
            reason: Some(reason.into()),
            ..Disposition::default()
        }
    }

    fn deferred(target: &str, task: Option<&str>) -> Disposition {
        Disposition {
            outcome: DispositionOutcome::Deferred,
            target: Some(target.into()),
            task: task.map(str::to_string),
            ..Disposition::default()
        }
    }

    fn fixed() -> Disposition {
        Disposition {
            outcome: DispositionOutcome::Fixed,
            ..Disposition::default()
        }
    }

    fn args(key: &str, disposition: Disposition) -> RewriteDecisionArgs {
        RewriteDecisionArgs {
            feature: Some("001-x".into()),
            key: key.into(),
            from_decided_at: T0.into(),
            disposition,
            decided_by: Some("dev@example.com".into()),
            ..RewriteDecisionArgs::default()
        }
    }

    fn call(args: &RewriteDecisionArgs, repo: &Path) -> Result<RewriteDecisionResult> {
        rewrite(args, repo, NOW)
    }

    /// The argument an `InvalidArgument` or `MissingArgument` names.
    fn refused(result: Result<RewriteDecisionResult>) -> String {
        match result {
            Err(
                PrimitiveError::InvalidArgument { argument, .. }
                | PrimitiveError::MissingArgument { argument, .. },
            ) => argument,
            other => panic!("expected a refused argument, got {other:?}"),
        }
    }

    /// The rule's waiver of a real bug becomes a person's, marked, in its place, and every
    /// other byte of the record is as the run wrote it: `last-run`, the counts, the other
    /// entries, the open-schema field and the body.
    #[test]
    fn a_rules_waiver_becomes_a_persons_leaving_every_other_byte() {
        let tmp = project(&full_record());
        let mut call_args = args(A, waived("a person's reason"));
        call_args.real_bug = true;
        let result = call(&call_args, tmp.path()).unwrap();
        let written = format!(
            "  - key: \"{A}\"\n    outcome: waived\n    reason: a person's reason\n    \
             real-bug: true\n    decided-at: {NOW}\n    decided-by: dev@example.com\n"
        );
        assert_eq!(
            read(tmp.path()),
            full_record().replacen(&waiver(A, "rule", ""), &written, 1)
        );
        assert_eq!(result.path, RECORD);
        assert_eq!(result.before.decided_by.as_deref(), Some("rule"));
        assert_eq!(result.before.outcome, "waived");
        let after = result.after.unwrap();
        assert!(after.real_bug);
        assert_eq!(after.decided_at.as_deref(), Some(NOW));
        assert_eq!(after.reason.as_deref(), Some("a person's reason"));
        assert_eq!(result.removed_count, 0);
        assert_eq!(result.open_finding, None);
    }

    /// A fixed finding stores no decision, so its entry goes, and only its lines.
    #[test]
    fn a_fixed_finding_removes_its_entry() {
        let tmp = project(&full_record());
        let result = call(&args(A, fixed()), tmp.path()).unwrap();
        assert_eq!(
            read(tmp.path()),
            full_record().replacen(&waiver(A, "rule", ""), "", 1)
        );
        assert_eq!(result.after, None);
        assert_eq!(result.removed_count, 1);
    }

    /// Fixing the only entry leaves no list, so its key goes too, as `write-review` writes
    /// a list with nothing in it.
    #[test]
    fn fixing_the_only_entry_drops_the_list_with_its_key() {
        let tmp = project(&record_with(HEAD, &[waiver(A, "rule", "")]));
        call(&args(A, fixed()), tmp.path()).unwrap();
        assert_eq!(read(tmp.path()), format!("{HEAD}{TAIL}"));
    }

    /// Every well-formed entry under the key goes with the rewrite, as `merge` replaces
    /// them, and a malformed one stays: it cannot be proven dead.
    #[test]
    fn a_later_duplicate_goes_and_a_malformed_entry_stays() {
        let malformed = format!("  - key: \"{A}\"\n    outcome: waived\n");
        let tmp = project(&record_with(
            HEAD,
            &[
                waiver(A, "rule", ""),
                malformed.clone(),
                waiver(A, "rule", ""),
            ],
        ));
        let result = call(&args(A, waived("a person's reason")), tmp.path()).unwrap();
        assert_eq!(result.removed_count, 1);
        let after = read(tmp.path());
        assert_eq!(
            after.matches(&format!("key: \"{A}\"")).count(),
            2,
            "{after}"
        );
        assert!(after.contains(&malformed), "{after}");
        assert!(!after.contains("decided-by: rule"), "{after}");
    }

    /// A real bug deferred to its own spec's task is left open, so its file joins
    /// `open-findings`, which the record gains before `skipped-passes:`.
    #[test]
    fn a_real_bug_deferred_to_its_own_spec_is_listed_open() {
        let tmp = project(&full_record());
        let mut call_args = args(A, deferred("specs/001-x/tasks.md", Some("1")));
        call_args.real_bug = true;
        let result = call(&call_args, tmp.path()).unwrap();
        assert_eq!(result.open_finding.as_deref(), Some("src/a.rs"));
        let after = read(tmp.path());
        assert!(
            after
                .contains("contract-breaks: 0\nopen-findings:\n  - src/a.rs\nskipped-passes: []\n"),
            "{after}"
        );
    }

    /// A rewrite that lists a file open leaves the disabled sets after `skipped-passes`
    /// as they stand (spec 025, AC23).
    #[test]
    fn a_rewrite_leaves_the_disabled_sets_as_they_stand() {
        let head = HEAD.replace("skipped-passes: []\n", "skipped-passes: []\ndisabled-rule-files:\n  - quality-cross.md\n  - security-backend.md\ndisabled-rules:\n  - QUAL-FIX-001\n");
        let tmp = project(&record_with(&head, &entries()));
        let mut call_args = args(A, deferred("specs/001-x/tasks.md", Some("1")));
        call_args.real_bug = true;
        call(&call_args, tmp.path()).unwrap();
        let after = read(tmp.path());
        assert!(
            after.contains("open-findings:\n  - src/a.rs\nskipped-passes: []\ndisabled-rule-files:\n  - quality-cross.md\n  - security-backend.md\ndisabled-rules:\n  - QUAL-FIX-001\n"),
            "{after}"
        );
    }

    /// A list already there gains the file where it sorts, and one it already names is
    /// left as it is.
    #[test]
    fn an_open_finding_sorts_into_the_list_once() {
        let head = HEAD.replace(
            "skipped-passes",
            "open-findings:\n  - src/0.rs\n  - src/z.rs\nskipped-passes",
        );
        let tmp = project(&record_with(&head, &entries()));
        let mut call_args = args(A, deferred("specs/001-x/tasks.md", Some("1")));
        call_args.real_bug = true;
        call(&call_args, tmp.path()).unwrap();
        let after = read(tmp.path());
        assert!(
            after.contains("open-findings:\n  - src/0.rs\n  - src/a.rs\n  - src/z.rs\n"),
            "{after}"
        );

        let listed = head.replace("  - src/z.rs\n", "  - src/a.rs\n");
        let tmp = project(&record_with(&listed, &entries()));
        let result = call(&call_args, tmp.path()).unwrap();
        assert_eq!(result.open_finding.as_deref(), Some("src/a.rs"));
        assert_eq!(read(tmp.path()).matches("  - src/a.rs\n").count(), 1);
    }

    /// A real bug deferred to another spec's work still to do, or recorded as an external
    /// work item, is released, so nothing joins `open-findings`; and so is the project
    /// record's, for which every spec is another.
    #[test]
    fn a_real_bug_released_is_not_listed_open() {
        let mut work_item = deferred("specs/001-x/tasks.md", Some("1"));
        work_item.work_item = Some("PROJ-1".into());
        for disposition in [deferred("specs/002-y/tasks.md", Some("3")), work_item] {
            let tmp = project(&full_record());
            let mut call_args = args(A, disposition);
            call_args.real_bug = true;
            let result = call(&call_args, tmp.path()).unwrap();
            assert_eq!(result.open_finding, None);
            assert!(!read(tmp.path()).contains("open-findings"));
        }

        let tmp = project("");
        write(&tmp.path().join("specs/review.md"), &full_record());
        let mut call_args = args(A, deferred("specs/001-x/tasks.md", Some("1")));
        call_args.feature = None;
        call_args.project = true;
        call_args.real_bug = true;
        let result = call(&call_args, tmp.path()).unwrap();
        assert_eq!(result.path, "specs/review.md");
        assert_eq!(result.open_finding, None);
    }

    /// Task 55: a work item releases a real bug, a broken contract marked one included,
    /// and no other, so a broken contract the impact bar leaves no real bug, deferred to a
    /// work item alone, is left open, its file listed.
    #[test]
    fn a_work_item_releases_a_broken_contract_only_marked_a_real_bug() {
        let mut work_item = deferred("specs/001-x/tasks.md", Some("1"));
        work_item.work_item = Some("PROJ-1".into());
        let tmp = project(&full_record());
        let result = call(&args(E, work_item.clone()), tmp.path()).unwrap();
        assert_eq!(result.open_finding.as_deref(), Some("src/e.rs"));

        let tmp = project(&full_record());
        let mut marked = args(E, work_item);
        marked.real_bug = true;
        let result = call(&marked, tmp.path()).unwrap();
        assert_eq!(result.open_finding, None);
        assert!(!read(tmp.path()).contains("open-findings"));
    }

    /// A person's deferral of a real bug, re-judged against AC34.
    const F: &str = "bug: f — `src/f.rs`";

    /// A person's deferral of `key`, marked a real bug, to `task` of `target`'s tasks.md.
    fn real_bug_deferral(key: &str, target: &str, task: &str, extra: &str) -> String {
        format!(
            "  - key: \"{key}\"\n    outcome: deferred\n    target: specs/{target}/tasks.md\n    \
             task: \"{task}\"\n{extra}    real-bug: true\n    decided-at: {T0}\n    \
             decided-by: dev@example.com\n"
        )
    }

    /// The waiver a person's re-judgment writes in a real bug's deferral's place.
    fn written_waiver(key: &str) -> String {
        format!(
            "  - key: \"{key}\"\n    outcome: waived\n    reason: no real bug\n    \
             real-bug: true\n    decided-at: {NOW}\n    decided-by: dev@example.com\n"
        )
    }

    /// Task 56: a person's deferral of a real bug to another spec's work still to do, which
    /// released it, becomes a person's waiver in its place, marked still, and the record is
    /// otherwise as the run wrote it, `open-findings` included.
    #[test]
    fn a_real_bugs_deferral_becomes_a_persons_waiver() {
        let mut list = entries();
        list.push(real_bug_deferral(F, "002-y", "3", ""));
        let before = record_with(HEAD, &list);
        let tmp = project(&before);
        let result = call(&args(F, waived("no real bug")), tmp.path()).unwrap();
        assert_eq!(
            read(tmp.path()),
            before.replacen(
                &real_bug_deferral(F, "002-y", "3", ""),
                &written_waiver(F),
                1
            )
        );
        assert_eq!(result.before.outcome, "deferred");
        let after = result.after.unwrap();
        assert_eq!(after.outcome, "waived");
        assert!(after.real_bug);
        assert_eq!(result.open_finding, None);
        assert_eq!(result.closed_finding, None);

        // A deferral that held no file open (to work already complete, or released while
        // something else holds its file) leaves `open-findings` as it was.
        let held = HEAD
            .replace(
                "skipped-passes",
                "open-findings:\n  - src/f.rs\nskipped-passes",
            )
            .replace("undispositioned: 0", "undispositioned: 1");
        for (head, deferral) in [
            (HEAD.to_string(), real_bug_deferral(F, "003-z", "1", "")),
            (held.clone(), real_bug_deferral(F, "002-y", "3", "")),
            (
                held,
                real_bug_deferral(F, "001-x", "1", "    work-item: PROJ-1\n"),
            ),
        ] {
            let before = record_with(&head, std::slice::from_ref(&deferral));
            let tmp = project(&before);
            let result = call(&args(F, waived("no real bug")), tmp.path()).unwrap();
            assert_eq!(result.closed_finding, None, "{deferral}");
            assert_eq!(
                read(tmp.path()),
                before.replacen(&deferral, &written_waiver(F), 1)
            );
        }
    }

    /// Task 56: a real bug deferred to its own spec's task held its file in
    /// `open-findings`, and a person's waiver takes the file out, the list's key with it
    /// when the file was all it held.
    #[test]
    fn a_real_bugs_own_deferral_waived_takes_its_file_out_of_open_findings() {
        let deferral = real_bug_deferral(F, "001-x", "1", "");
        for (listed, left) in [
            (
                "open-findings:\n  - src/0.rs\n  - src/f.rs\nskipped-passes",
                "open-findings:\n  - src/0.rs\nskipped-passes",
            ),
            (
                "open-findings:\n  - src/f.rs\nskipped-passes",
                "skipped-passes",
            ),
        ] {
            let head = HEAD.replace("skipped-passes", listed);
            let mut list = entries();
            list.push(deferral.clone());
            let tmp = project(&record_with(&head, &list));
            let result = call(&args(F, waived("no real bug")), tmp.path()).unwrap();
            assert_eq!(result.closed_finding.as_deref(), Some("src/f.rs"));
            let expected = record_with(&HEAD.replace("skipped-passes", left), &list).replacen(
                &deferral,
                &written_waiver(F),
                1,
            );
            assert_eq!(read(tmp.path()), expected);
        }

        // A broken contract marked a real bug and deferred to a work item is released, so
        // it holds the file no more than the deferral's own key does (task 55).
        let released = format!(
            "  - key: \"bug: h — `src/f.rs`\"\n    outcome: deferred\n    work-item: PROJ-1\n    \
             contract-break: true\n    real-bug: true\n    decided-at: {T0}\n    \
             decided-by: dev@example.com\n"
        );
        let head = HEAD.replace(
            "skipped-passes",
            "open-findings:\n  - src/f.rs\nskipped-passes",
        );
        let tmp = project(&record_with(&head, &[deferral.clone(), released.clone()]));
        let result = call(&args(F, waived("no real bug")), tmp.path()).unwrap();
        assert_eq!(result.closed_finding.as_deref(), Some("src/f.rs"));
        assert_eq!(
            read(tmp.path()),
            record_with(HEAD, &[written_waiver(F), released])
        );

        // A later duplicate under the key goes with the rewrite, so it holds nothing.
        let head = HEAD.replace(
            "skipped-passes",
            "open-findings:\n  - src/f.rs\nskipped-passes",
        );
        let tmp = project(&record_with(&head, &[deferral.clone(), deferral.clone()]));
        let result = call(&args(F, waived("no real bug")), tmp.path()).unwrap();
        assert_eq!(result.closed_finding.as_deref(), Some("src/f.rs"));
        assert_eq!(result.removed_count, 1);
        assert_eq!(read(tmp.path()), record_with(HEAD, &[written_waiver(F)]));
    }

    /// Task 56: only a person's deferral of a real bug that is no broken contract is
    /// rewritten, and only into a waiver; the record is left as it was.
    #[test]
    fn only_a_real_bugs_deferral_becomes_only_a_waiver() {
        let broken = real_bug_deferral(F, "002-y", "3", "    contract-break: true\n");
        let violation = real_bug_deferral(C, "002-y", "3", "");
        for (key, entry) in [(F, broken), (C, violation)] {
            let tmp = project(&record_with(HEAD, std::slice::from_ref(&entry)));
            assert_eq!(
                refused(call(&args(key, waived("no real bug")), tmp.path())),
                "key"
            );
            assert_eq!(read(tmp.path()), record_with(HEAD, &[entry]));
        }

        let deferral = real_bug_deferral(F, "002-y", "3", "");
        for disposition in [deferred("specs/002-y/tasks.md", Some("3")), fixed()] {
            let tmp = project(&record_with(HEAD, std::slice::from_ref(&deferral)));
            assert_eq!(
                refused(call(&args(F, disposition), tmp.path())),
                "disposition.outcome"
            );
            assert_eq!(
                read(tmp.path()),
                record_with(HEAD, std::slice::from_ref(&deferral))
            );
        }
    }

    /// Task 56: a file a counted violation, an undispositioned finding or another stored
    /// decision may hold too stays in `open-findings`, and the call is refused, writing
    /// nothing, as it is for a record with no `dispositions:` map to read that from.
    #[test]
    fn a_file_another_finding_may_hold_is_not_taken_out() {
        let listed = HEAD.replace(
            "skipped-passes",
            "open-findings:\n  - src/f.rs\nskipped-passes",
        );
        let deferral = real_bug_deferral(F, "001-x", "1", "");
        let sibling = real_bug_deferral("bug: g — `src/f.rs`", "001-x", "1", "");
        let broken = format!(
            "  - key: \"bug: h — `src/f.rs`\"\n    outcome: deferred\n    target: \
             specs/001-x/tasks.md\n    task: \"1\"\n    contract-break: true\n    \
             decided-at: {T0}\n    decided-by: dev@example.com\n"
        );
        let cases = [
            (
                listed.replace("must-violations: 0", "must-violations: 1"),
                vec![deferral.clone()],
            ),
            (
                listed.replace(
                    "must-violations: 0",
                    "must-violations: 0\nshould-violations: 1",
                ),
                vec![deferral.clone()],
            ),
            (
                listed.replace("undispositioned: 0", "undispositioned: 1"),
                vec![deferral.clone()],
            ),
            (
                listed.replace(
                    "dispositions:\n  fixed: 0\n  deferred: 1\n  waived: 4\n  undispositioned: 0\n",
                    "",
                ),
                vec![deferral.clone()],
            ),
            (listed.clone(), vec![deferral.clone(), sibling]),
            (listed.clone(), vec![deferral.clone(), broken.clone()]),
            (
                listed.clone(),
                vec![
                    deferral.clone(),
                    broken.replace(
                        "    contract-break:",
                        "    work-item: PROJ-1\n    contract-break:",
                    ),
                ],
            ),
        ];
        for (head, list) in cases {
            let before = record_with(&head, &list);
            let tmp = project(&before);
            assert_eq!(
                refused(call(&args(F, waived("no real bug")), tmp.path())),
                "key",
                "{head}"
            );
            assert_eq!(read(tmp.path()), before);
        }
    }

    /// A broken contract's stored mark holds it open as a real bug's does, and the mark,
    /// a violation's `covers` and an open-schema field all stay on the entry.
    #[test]
    fn the_entry_keeps_its_marks_covers_and_extras() {
        let tmp = project(&full_record());
        let result = call(
            &args(E, deferred("specs/001-x/tasks.md", Some("1"))),
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.open_finding.as_deref(), Some("src/e.rs"));
        assert!(result.after.unwrap().contract_break);
        assert!(read(tmp.path()).contains("    contract-break: true\n    decided-at: 2026-12-07"));

        let tmp = project(&full_record());
        call(&args(B, waived("another reason")), tmp.path()).unwrap();
        assert!(read(tmp.path()).contains("decided-by: dev@example.com\n    x-note: kept\n"));

        let tmp = project(&full_record());
        let result = call(
            &args(C, deferred("specs/002-y/tasks.md", Some("3"))),
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.after.unwrap().covers, Some(2));
    }

    /// Exactly one of `feature` and `project` names the record.
    #[test]
    fn a_call_names_one_record() {
        let tmp = project(&full_record());
        // A project record holding the key, which a call that lost its feature must not
        // reach.
        write(&tmp.path().join("specs/review.md"), &full_record());
        let mut neither = args(A, fixed());
        neither.feature = None;
        let result = call(&neither, tmp.path());
        assert!(
            matches!(&result, Err(PrimitiveError::MissingArgument { argument, .. }) if argument == "feature"),
            "{result:?}"
        );
        let mut both = args(A, fixed());
        both.project = true;
        assert_eq!(refused(call(&both, tmp.path())), "project");
        assert_eq!(read(tmp.path()), full_record());
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("specs/review.md")).unwrap(),
            full_record()
        );
    }

    /// A record that is absent, or holds an open fix-round loop, is refused.
    #[test]
    fn an_absent_or_open_record_is_refused() {
        let tmp = project(&full_record());
        std::fs::remove_file(tmp.path().join(RECORD)).unwrap();
        assert_eq!(refused(call(&args(A, fixed()), tmp.path())), "feature");

        let open = HEAD.replace(
            "blocking: false\n",
            "fix-rounds-open: true\nblocking: false\n",
        );
        let tmp = project(&record_with(&open, &entries()));
        assert_eq!(refused(call(&args(A, fixed()), tmp.path())), "feature");
    }

    /// A blank key or `from-decided-at` names nothing to judge.
    #[test]
    fn a_blank_key_or_judgment_is_missing() {
        let tmp = project(&full_record());
        let mut blank = args(" ", fixed());
        let missing = |result: Result<RewriteDecisionResult>, name: &str| {
            assert!(
                matches!(&result, Err(PrimitiveError::MissingArgument { argument, .. }) if argument == name),
                "{result:?}"
            );
        };
        missing(call(&blank, tmp.path()), "key");
        blank = args(A, fixed());
        blank.from_decided_at = " ".into();
        missing(call(&blank, tmp.path()), "from-decided-at");
        assert_eq!(read(tmp.path()), full_record());
    }

    /// A file left open has nowhere to go in a record with no `skipped-passes:` line and no
    /// `open-findings` list, or with that list ending the frontmatter, so nothing is written.
    #[test]
    fn an_open_finding_with_nowhere_to_go_is_refused_unwritten() {
        let unplaced = record_with(&HEAD.replace("skipped-passes: []\n", ""), &entries());
        let last = format!(
            "{}open-findings:\n  - src/0.rs\n{TAIL}",
            record_with(&HEAD.replace("skipped-passes: []\n", ""), &entries())
                .strip_suffix(TAIL)
                .unwrap()
        );
        for text in [unplaced, last] {
            let tmp = project(&text);
            let mut call_args = args(A, deferred("specs/001-x/tasks.md", Some("1")));
            call_args.real_bug = true;
            let result = call(&call_args, tmp.path());
            assert!(
                matches!(result, Err(PrimitiveError::UnsplicableRecord { .. })),
                "{result:?}"
            );
            assert_eq!(read(tmp.path()), text);
        }
    }

    /// The key must name a stored waiver as it was judged: not missing, not a deferral that
    /// is no real bug's, and still holding the `decided-at` the judgment read.
    #[test]
    fn the_key_names_a_waiver_as_it_was_judged() {
        let tmp = project(&full_record());
        assert_eq!(
            refused(call(&args("bug: gone", fixed()), tmp.path())),
            "key"
        );
        assert_eq!(refused(call(&args(D, fixed()), tmp.path())), "key");
        let mut stale = args(A, fixed());
        stale.from_decided_at = NOW.into();
        assert_eq!(refused(call(&stale, tmp.path())), "from-decided-at");
        assert_eq!(read(tmp.path()), full_record());
    }

    /// The key a call names is matched as a stored one is, flattened to one line.
    #[test]
    fn a_key_is_matched_as_one_line() {
        let tmp = project(&full_record());
        let result = call(&args("  bug: a —\n`src/a.rs`  ", fixed()), tmp.path()).unwrap();
        assert_eq!(result.before.key, A);
    }

    /// A rewrite records a person's decision or a fix: never an undispositioned outcome,
    /// the rule's waiver, a waiver without its reason, or a decision nobody made.
    #[test]
    fn a_rewrite_records_a_persons_decision_or_a_fix() {
        let tmp = project(&full_record());
        let none = Disposition::default();
        assert_eq!(
            refused(call(&args(A, none), tmp.path())),
            "disposition.outcome"
        );
        let mut by_rule = waived("noise");
        by_rule.by_rule = true;
        assert_eq!(
            refused(call(&args(A, by_rule), tmp.path())),
            "disposition.by-rule"
        );
        let mut reasonless = waived("x");
        reasonless.reason = None;
        assert_eq!(
            refused(call(&args(A, reasonless), tmp.path())),
            "disposition.reason"
        );
        let mut nobody = args(A, waived("a reason"));
        nobody.decided_by = None;
        assert_eq!(refused(call(&nobody, tmp.path())), "decided-by");
        let mut the_rule = args(A, waived("a reason"));
        the_rule.decided_by = Some(" rule ".into());
        assert_eq!(refused(call(&the_rule, tmp.path())), "decided-by");
        let mut two_lines = args(A, waived("a reason\nand a heading"));
        assert_eq!(refused(call(&two_lines, tmp.path())), "disposition.reason");
        two_lines = args(A, waived("a reason"));
        two_lines.decided_by = Some("dev@example.com\n# heading".into());
        assert_eq!(refused(call(&two_lines, tmp.path())), "decided-by");
        assert_eq!(read(tmp.path()), full_record());
        let mut fixed_by_nobody = args(A, fixed());
        fixed_by_nobody.decided_by = None;
        assert!(call(&fixed_by_nobody, tmp.path()).is_ok());
    }

    /// A real bug's stored mark holds a deferral open without the call's flag, and stays on
    /// the entry, as a run that matches it keeps it.
    #[test]
    fn a_stored_real_bug_mark_is_kept_without_the_flag() {
        let marked = "bug: m — `src/m.rs`";
        let tmp = project(&record_with(
            HEAD,
            &[waiver(marked, "dev@example.com", "    real-bug: true\n")],
        ));
        let result = call(
            &args(marked, deferred("specs/001-x/tasks.md", Some("1"))),
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.open_finding.as_deref(), Some("src/m.rs"));
        assert!(result.after.unwrap().real_bug);
        assert!(read(tmp.path()).contains("    real-bug: true\n    decided-at: 2026-12-07"));
    }

    /// A violation takes no real-bug mark, and a deferral of one that releases nothing, which
    /// a review would count, is refused, while one another spec's work releases is not.
    #[test]
    fn a_violation_is_rewritten_only_where_no_count_moves() {
        let tmp = project(&full_record());
        let mut marked = args(C, waived("a reason"));
        marked.real_bug = true;
        assert_eq!(refused(call(&marked, tmp.path())), "real-bug");
        assert_eq!(
            refused(call(
                &args(C, deferred("specs/001-x/tasks.md", Some("1"))),
                tmp.path()
            )),
            "disposition"
        );
        assert_eq!(read(tmp.path()), full_record());
        assert!(
            call(
                &args(C, deferred("specs/002-y/tasks.md", Some("3"))),
                tmp.path()
            )
            .is_ok()
        );
    }

    /// A deferral's work must exist, and a real bug left open must name the file it is
    /// listed under.
    #[test]
    fn a_deferral_names_work_that_exists_and_an_open_bug_its_file() {
        let tmp = project(&full_record());
        assert_eq!(
            refused(call(
                &args(A, deferred("specs/002-y/tasks.md", Some("9"))),
                tmp.path()
            )),
            "disposition.task"
        );
        let fileless = "bug: no file named";
        let tmp = project(&record_with(HEAD, &[waiver(fileless, "rule", "")]));
        let mut call_args = args(fileless, deferred("specs/001-x/tasks.md", Some("1")));
        call_args.real_bug = true;
        assert_eq!(refused(call(&call_args, tmp.path())), "key");
    }

    /// A list written in flow style does not split into one item per entry, so nothing is
    /// written.
    #[test]
    fn a_list_that_does_not_split_is_refused_unwritten() {
        let flow = format!(
            "{HEAD}decisions: [{{key: \"{A}\", outcome: waived, reason: why, decided-at: \
             {T0}, decided-by: rule}}]\n{TAIL}"
        );
        // Items at four spaces: the list's key is there, and no item at two spaces under it.
        let deeper = record_with(HEAD, &[waiver(A, "rule", "")]).replace("\n  ", "\n    ");
        for text in [flow, deeper] {
            let tmp = project(&text);
            let result = call(&args(A, waived("a reason")), tmp.path());
            assert!(
                matches!(result, Err(PrimitiveError::UnsplicableRecord { .. })),
                "{result:?}"
            );
            assert_eq!(read(tmp.path()), text);
        }
    }

    /// The read-back refuses a splice that would change a field beside the two lists, one the
    /// record's schema does not name included, leave an entry it keeps reading differently,
    /// write an entry other than the decision, or leave `open-findings` other than the edit's.
    #[test]
    fn a_splice_that_would_change_anything_but_the_edit_is_refused() {
        let path = Path::new(RECORD);
        let before = "spec: 001-x\nx-custom: kept\ndecisions:\n  - key: a\n  - key: b";
        let none = BTreeSet::new();
        let kept = Edit {
            entries: 2,
            first: 0,
            removed: &none,
            written: None,
            listed: None,
            unlisted: None,
            listed_before: 0,
        };
        let fenced = |fm: &str| format!("---\n{fm}\n---\n");
        assert_eq!(read_back(before, &fenced(before), path, &kept, &[]), Ok(()));
        let lost = "spec: 001-x\ndecisions:\n  - key: a\n  - key: b";
        assert!(read_back(before, &fenced(lost), path, &kept, &[]).is_err());
        let changed = "spec: 001-x\nx-custom: kept\ndecisions:\n  - key: a\n  - key: c";
        assert!(read_back(before, &fenced(changed), path, &kept, &[]).is_err());
        let listed = format!("{before}\nopen-findings:\n  - src/a.rs");
        assert!(read_back(before, &fenced(&listed), path, &kept, &[]).is_err());
        assert_eq!(
            read_back(
                before,
                &fenced(&listed),
                path,
                &kept,
                &["src/a.rs".to_string()]
            ),
            Ok(())
        );

        let entry = RawDecision {
            key: Some("a".into()),
            outcome: Some("waived".into()),
            reason: Some("r".into()),
            decided_at: Some(NOW.into()),
            decided_by: Some("dev@example.com".into()),
            ..RawDecision::default()
        };
        let replaced = Edit {
            written: Some(&entry),
            ..kept
        };
        let written = format!(
            "spec: 001-x\nx-custom: kept\ndecisions:\n  - key: a\n    outcome: waived\n    \
             reason: r\n    decided-at: {NOW}\n    decided-by: dev@example.com\n  - key: b"
        );
        assert_eq!(
            read_back(before, &fenced(&written), path, &replaced, &[]),
            Ok(())
        );
        let other = written.replace("reason: r", "reason: s");
        assert!(read_back(before, &fenced(&other), path, &replaced, &[]).is_err());
    }

    /// `BE-TXN-002`: a record another writer changed between the read and the write is
    /// left as that writer made it.
    #[test]
    fn a_record_changed_since_its_read_is_left_as_the_other_writer_made_it() {
        let tmp = project(&full_record());
        let result = guarded::between_read_and_write(
            guarded::theirs_lands(&tmp.path().join(RECORD)),
            || call(&args(A, waived("a reason")), tmp.path()),
        );
        assert!(
            matches!(result, Err(PrimitiveError::ChangedSinceRead { .. })),
            "{result:?}"
        );
        assert_eq!(read(tmp.path()), format!("{}\nTheirs.\n", full_record()));
    }
}

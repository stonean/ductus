//! The analyze record's subject set, its digest, and the freshness comparison
//! every surface reads.
//!
//! **One reference point, in one place.** `/{project}:analyze` reads a spec's
//! artifacts from disk, so what it examined is a *tree state*, not a commit.
//! The first implementation of this check compared `analyze.analyzed-against`
//! — a commit sha — against `HEAD`, which silently redefined the record's
//! subject from "what the analysis read" to "what happened to be committed at
//! the time". Those coincide only when the working tree is clean, and at the
//! moment analyze runs it usually is not: `/{project}:review` has just written
//! `review.md`, and `mark-task` and
//! `mark-criterion` rewrote `tasks.md` and `spec.md` minutes before that. The
//! consequence was a gate that blocked records it should have passed — the
//! paths the analysis *had* read came back as changes on the next commit — and
//! a gate with false positives is the one people route around, which is the
//! failure `check_review_gate`'s own history records twice.
//!
//! So staleness is a **content** comparison: the record carries a per-path
//! digest of the subject set as the run read it, and freshness is a digest
//! match. `analyzed-against` survives as provenance, and freshness reads it
//! for one thing — the mechanical-sweep rename exemption, which genuinely
//! needs two trees; `rule_verdicts` also reads it, for a changed rule file's
//! copy (spec 088).
//!
//! The second thing this buys is that the two surfaces no longer need
//! different reference points. A commit sha cannot describe a working tree, so
//! the gate had to read commits while `/{project}:review`'s row read the tree,
//! and one implementation could still return two answers. A digest answers the
//! same way wherever it is asked (spec 047, `analyze-record-freshness`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::primitives::resolve_anchor::heading_lines;
use crate::primitives::{hex, read_text};
use crate::schema::primitives::{AnalyzeBlock, RecordFreshness};

/// Any `.md` artifact under the feature except the analyze record itself —
/// the analyze record's subject set.
///
/// Deliberately wider than the review record's durable contracts
/// ([`is_review_contract`]), and the two must not be merged: a review reads
/// *code*, so `review.md` is its output rather than its input, while an analysis reads *artifacts*, and `review.md`
/// is among the ones its families assert on. Excluding `review.md` would
/// exempt the single edit that most often invalidates an analyze record.
///
/// ## `analysis.md` is excluded outright, and excising its frontmatter was not
/// enough
///
/// `/{project}:analyze` writes this file, so it is the command's **output**,
/// exactly as `review.md` is `/{project}:review`'s and is excluded from
/// [`is_review_contract`] for the identical stated reason. Nothing reads its
/// body: its readers — the pre-done gate, `write-review`'s analyze-freshness
/// row, `read-spec`, `validate-frontmatter`, `process-decisions`,
/// `write-analysis` and `prune-plan` reading its stored decisions, and
/// `/{project}:analyze` judging drift from the record it has just written —
/// read its frontmatter.
///
/// Spec 057 first excluded only that frontmatter, which is the half the record
/// moved with. That left the **body** digested, and `write-analysis` rewrites
/// the body in the same call — so any run whose Summary or counts differed from
/// the previous one digested the pre-write body, wrote a different one, and
/// reported itself stale. Measured on `020-code-review` on 2026-09-16: the
/// first run left the gate answering `blocked: analysis is stale — 1
/// artifact(s) changed since it ran: specs/020-code-review/analysis.md`, and a
/// second run with identical arguments converged. Two runs to record one
/// analysis is a false block, and the plan's own note says a gate with false
/// positives is the one people route around.
///
/// The whole-file exclusion makes 057's AC7 unconditionally true rather than
/// true-when-the-body-happens-not-to-change.
pub(crate) fn is_analyze_subject(rel_within_feature: &str) -> bool {
    if rel_within_feature == crate::primitives::ANALYSIS_RECORD_FILE {
        return false;
    }
    Path::new(rel_within_feature)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

/// The design subjects of a spec: what a rule's Verification is judged
/// against, `spec.md`, `plan.md`, `data-model.md` and each scenario, and the
/// set a stored rule verdict's currency is read over (spec 082).
///
/// Narrower than [`is_analyze_subject`], and deliberately so. `tasks.md`
/// changes with every tick and `review.md` with every review, and neither is
/// a design: counting either would judge every rule again, against its changed
/// sections, after each of them,
/// the cost the analysis digest's wider set pays for the gate's sake. Wider
/// than [`is_review_contract`], which leaves `spec.md` out for the reasons its
/// comment gives; a verdict about the spec's own text needs it. A scenario is
/// a markdown file under `scenarios/`, as there.
pub(crate) fn is_design_subject(rel_within_feature: &str) -> bool {
    let is_md = Path::new(rel_within_feature)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
    matches!(rel_within_feature, "spec.md" | "plan.md" | "data-model.md")
        || (rel_within_feature.starts_with("scenarios/") && is_md)
}

/// A scenario or the data model — the artifacts a **review** reads code against,
/// and the subject set of the review record's digest.
///
/// Deliberately narrower than [`is_analyze_subject`], and the two must not be
/// merged. A review reads *code*, so `review.md` is its output rather than its
/// input — counting it would put each review's own record in the next review's
/// scope as a changed contract. An analysis reads *artifacts*, so that same file
/// is among its subjects. Same mechanism, different claims.
///
/// The review digest stales nothing: a review is owed for code alone (spec 081),
/// and a contract changed since the review only joins the scope of the next
/// review that runs, through `compute-review-scope`.
///
/// ## `spec.md`'s exclusion now rests on nothing, and is kept anyway
///
/// `spec.md` was excluded for the same stated reason as `review.md`:
/// `write-review` touched both, so digesting either would have staled the
/// record it was writing. Spec 057 moved the record to `review.md`, and
/// `write-review` no longer touches `spec.md` at all — so for that half the
/// reason has lapsed, and the exclusion is now a bare fact rather than a
/// consequence.
///
/// It is left in place deliberately. Adding `spec.md` to this set would put
/// every spec-body edit in the scope of the next review that runs, a change to
/// what that review reads — defensible on its own merits, and not something
/// 057's relocation, whose whole claim (AC4) was that the gate's verdicts were
/// unchanged, could slip in. Whoever revisits it should argue it as its own
/// change, and should know that this comment, not a stale rationale, is what
/// they are overturning.
pub(crate) fn is_review_contract(rel_within_feature: &str) -> bool {
    let is_md = Path::new(rel_within_feature)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
    (rel_within_feature.starts_with("scenarios/") && is_md) || rel_within_feature == "data-model.md"
}

/// The subject set's digest, plus the subjects that could not be read.
///
/// Paths are relative to the feature directory, so the map is short and stays
/// meaningful if the spec is ever moved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SubjectDigest {
    /// path-within-feature → lowercase-hex sha256 of the digested content.
    pub digests: BTreeMap<String, String>,
    /// Subjects that exist but could not be read, recorded rather than
    /// digested as empty — an unreadable subject is not a matching one.
    pub unreadable: Vec<String>,
}

/// Digest every analyze subject under `feature_dir`.
///
/// `analysis.md` is not digested at all: [`is_analyze_subject`] excludes the
/// whole file, and every other subject is digested whole but `spec.md`, whose
/// acceptance criteria are digested with their checkboxes normalized
/// ([`without_criterion_ticks`]), and `tasks.md`, digested without its checked
/// tasks' prose ([`without_checked_task_prose`]). That exclusion is
/// load-bearing rather than tidy: the record is written after the subjects are
/// read, so a digest covering it could never match on the next comparison and
/// every run would stale itself. Measured on the sha-diff design the same
/// exclusion was what took the flagged population from 54 of 54 specs down
/// to 1.
///
/// It began as an excision of `spec.md`'s `analyze:` block and moved with the
/// record (spec 057), first as an excision of `analysis.md`'s frontmatter —
/// which left the body, rewritten by the same call, inside the digest — and
/// then as the whole-file exclusion. `spec.md` is now digested in full, which
/// means a frontmatter edit there moves the digest — visible where the old
/// excision hid it — and only a criterion's tick does not.
///
/// Both failure modes are reported, and they are one line apart: a subject the
/// walk could not **reach** and one it opened and could not **read** both land
/// in `unreadable`. Only reporting the second would let an unreachable
/// subdirectory shrink the subject set silently, so a digest taken after it
/// became unreadable would compare clean against one taken before.
pub(crate) fn subject_digest(feature_dir: &Path, is_subject: fn(&str) -> bool) -> SubjectDigest {
    subject_digest_with(feature_dir, is_subject, None)
}

/// [`subject_digest`], with `spec_text` read in place of `spec.md`'s text on
/// disk when it is `Some`, so `backfill-section-digest` can digest the
/// subjects as they read with `spec.md` at another status through the one
/// per-file hash (spec 088, AC3).
pub(crate) fn subject_digest_with(
    feature_dir: &Path,
    is_subject: fn(&str) -> bool,
    spec_text: Option<&str>,
) -> SubjectDigest {
    let mut digests = BTreeMap::new();
    let mut unreadable = walk_subjects(feature_dir, is_subject, |rel, text| {
        let text = spec_in_place(&rel, text, spec_text);
        // Every subject is digested whole. A record's own artifact is
        // excluded by the membership predicate rather than partially
        // excised here: excising only the frontmatter left the body —
        // which the same call rewrites — inside the digest, so a run
        // whose report changed staled itself (spec 057, and see
        // `is_analyze_subject`). `spec.md` is digested in full too,
        // with the block gone there is nothing in it to excise; only
        // its criteria's ticks are normalized, which no analysis
        // judges (`without_criterion_ticks`), and `tasks.md`'s checked
        // tasks' prose (`without_checked_task_prose`).
        let digest = Sha256::digest(digested_text(&rel, text).as_bytes());
        digests.insert(rel, hex(&digest));
    });
    unreadable.sort();
    SubjectDigest {
        digests,
        unreadable,
    }
}

/// Walk `feature_dir` for the subjects `is_subject` selects, handing each
/// readable one's path within the feature and its text to `each`, and return
/// the subjects the walk could not reach or read, unsorted.
fn walk_subjects(
    feature_dir: &Path,
    is_subject: fn(&str) -> bool,
    mut each: impl FnMut(String, &str),
) -> Vec<String> {
    let mut unreadable = Vec::new();
    for entry in walkdir::WalkDir::new(feature_dir).follow_links(false) {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                // A subject the walk could not *reach* is recorded, not
                // dropped. Discarding it would shrink the subject set with no
                // trace — a permission-denied `scenarios/` would digest clean
                // against a record taken when its files were readable, which
                // is the same conflation the `unreadable` field exists to
                // prevent one line down. The path may be a directory rather
                // than a subject; it is recorded anyway, because what is
                // unreachable is everything beneath it.
                let path = error
                    .path()
                    .and_then(|path| path.strip_prefix(feature_dir).ok())
                    .map(|path| path.to_string_lossy().replace('\\', "/"))
                    .filter(|path| !path.is_empty())
                    .unwrap_or_else(|| ".".to_string());
                unreadable.push(path);
                continue;
            }
        };
        if !entry.file_type().is_file() {
            continue;
        }
        let Ok(rel) = entry.path().strip_prefix(feature_dir) else {
            continue;
        };
        let rel = rel.to_string_lossy().replace('\\', "/");
        if !is_subject(&rel) {
            continue;
        }
        match read_text(entry.path()) {
            Ok(text) => each(rel, &text),
            Err(_) => unreadable.push(rel),
        }
    }
    unreadable
}

/// The `section-digest` of `feature_dir` (spec 082, AC7): each section of
/// each design subject ([`is_design_subject`]), keyed as [`file_sections`]
/// keys it. A subject that cannot be read contributes no key; the record's
/// `analyzed-unreadable` names it, and no verdict is reused over it.
pub(crate) fn section_digest(feature_dir: &Path) -> BTreeMap<String, String> {
    section_digest_with(feature_dir, None)
}

/// [`section_digest`], with `spec_text` read in place of `spec.md`'s text on
/// disk when it is `Some` (spec 088, AC3).
pub(crate) fn section_digest_with(
    feature_dir: &Path,
    spec_text: Option<&str>,
) -> BTreeMap<String, String> {
    let mut sections = BTreeMap::new();
    walk_subjects(feature_dir, is_design_subject, |rel, text| {
        sections.extend(file_sections(&rel, spec_in_place(&rel, text, spec_text)));
    });
    sections
}

/// `spec_text` for the subject `rel` when it is `spec.md` and one is given,
/// else the text the walk read.
fn spec_in_place<'a>(rel: &str, text: &'a str, spec_text: Option<&'a str>) -> &'a str {
    match spec_text {
        Some(spec) if rel == "spec.md" => spec,
        _ => text,
    }
}

/// The sections of one design subject, `rel` within the feature, with their
/// digests: each heading's own text, from its heading line to the next
/// heading of any level, keyed `<rel>#<Heading>`, and the text before the
/// first heading, frontmatter included, keyed `<rel>` alone, so every
/// subject holds a key and its addition or removal shows. Headings are read
/// by [`heading_lines`], so one inside a fence or a comment is content, and
/// headings reading alike share one key, digested together in order, as a
/// citation resolves by that equality. A section's own text and not its
/// subsections, since an edit to a subsection would otherwise change every
/// heading above it, and one edit would mark the whole file changed.
/// `spec.md` is read with its criteria's ticks normalized, as its
/// whole-file digest is. A digest is the first 16 hex characters of
/// SHA-256: it detects change, and nothing trusts it for integrity.
pub(crate) fn file_sections(rel: &str, text: &str) -> BTreeMap<String, String> {
    let text = if rel == "spec.md" {
        without_criterion_ticks(text)
    } else {
        text.to_string()
    };
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let headings = heading_lines(&text);
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let first = headings.first().map_or(lines.len(), |heading| heading.line);
    texts.insert(rel.to_string(), lines[..first].concat());
    for (index, heading) in headings.iter().enumerate() {
        let end = headings
            .get(index + 1)
            .map_or(lines.len(), |next| next.line);
        texts
            .entry(format!("{rel}#{}", heading.text))
            .or_default()
            .push_str(&lines[heading.line..end].concat());
    }
    texts
        .into_iter()
        .map(|(key, section)| {
            let mut digest = hex(&Sha256::digest(section.as_bytes()));
            digest.truncate(16);
            (key, digest)
        })
        .collect()
}

/// The text a subject's digest covers: `spec.md` without its criteria's ticks,
/// `tasks.md` without its checked tasks' prose, and any other subject as written.
fn digested_text<'a>(rel: &str, text: &'a str) -> std::borrow::Cow<'a, str> {
    match rel {
        "spec.md" => without_criterion_ticks(text).into(),
        "tasks.md" => without_checked_task_prose(text).into(),
        _ => text.into(),
    }
}

/// `tasks.md`'s text with each checked task's prose left out: what its analyze
/// digest covers (spec 079, task 57 and its review; the agent's recommendation,
/// adopted by the operator, 2026-12-09).
///
/// A task is a numbered task heading's block, to the next heading at its level or
/// above. One holding at least one box, every one checked, keeps its heading line,
/// one checked marker for each box, the `scenarios/{slug}.md` pointers any of its
/// lines names, a fixed `Done when` marker for each line `parse_done_when` accepts,
/// and, whole, each line [`line_citations::flagged`] flags, and drops the rest.
/// A note added to a checked task, or its prose reworded, leaves the digest where
/// it was, since no analysis judges it beyond what is kept: the rules read the
/// design subjects, the scenario check reads every revision of `tasks.md` for a
/// pointer, `check_task_consistency` blocks a task with no Done-when clause, and
/// `check_line_number_citations` blocks a cited line number. A task with an
/// unchecked box, every line outside a task, and a line in a fence or comment are
/// digested as written, and a box's state is kept, so checking or unchecking one
/// still moves the digest.
pub(crate) fn without_checked_task_prose(text: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut scanner = crate::primitives::SkipScanner::default();
    let skipped: Vec<bool> = lines
        .iter()
        .map(|line| scanner.skip(line.trim_end_matches(['\r', '\n'])))
        .collect();
    let heading = |at: usize| {
        (!skipped[at])
            .then(|| crate::primitives::parse_atx_heading(lines[at].trim_end_matches(['\r', '\n'])))
            .flatten()
            .map(|(level, text)| {
                (
                    level,
                    crate::primitives::split_numbered_heading(&text).is_some(),
                )
            })
    };
    let checkbox = |at: usize| {
        (!skipped[at])
            .then(|| crate::primitives::checkbox::find_checkbox_line(lines[at]))
            .flatten()
    };
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while at < lines.len() {
        let Some((level, true)) = heading(at) else {
            out.push_str(lines[at]);
            at += 1;
            continue;
        };
        let end = (at + 1..lines.len())
            .find(|&next| heading(next).is_some_and(|(next_level, _)| next_level <= level))
            .unwrap_or(lines.len());
        let boxes: Vec<(usize, usize)> = (at + 1..end)
            .filter_map(|line| checkbox(line).map(|(_, marker)| (line, marker)))
            .collect();
        let checked = !boxes.is_empty()
            && boxes
                .iter()
                .all(|&(line, marker)| lines[line].as_bytes()[marker] != b' ');
        out.push_str(lines[at]);
        for line in at + 1..end {
            if !checked || skipped[line] {
                out.push_str(lines[line]);
                continue;
            }
            let bare = lines[line].trim_end_matches(['\r', '\n']);
            if !crate::primitives::line_citations::flagged(bare).is_empty() {
                out.push_str(lines[line]);
                continue;
            }
            let pointers = scenario_pointers(lines[line]);
            let done_when = crate::primitives::parse_done_when(bare).is_some();
            match checkbox(line) {
                Some(_) => out.push_str("- [x]"),
                None if pointers.is_empty() && !done_when => continue,
                None => {}
            }
            if done_when {
                out.push_str(" Done when");
            }
            for pointer in pointers {
                out.push(' ');
                out.push_str(pointer);
            }
            out.push('\n');
        }
        at = end;
    }
    out
}

/// Each `scenarios/{slug}.md` pointer `line` names, in order: `scenarios/`, then a
/// run of letters, digits, `.`, `_` or `-` whose extension is `md`, so `scenarios/.md`,
/// a name with no extension, is none.
fn scenario_pointers(line: &str) -> Vec<&str> {
    const PREFIX: &str = "scenarios/";
    let mut pointers = Vec::new();
    let mut from = 0;
    while let Some(found) = line[from..].find(PREFIX) {
        let start = from + found;
        let slug_end = line[start + PREFIX.len()..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
            .map_or(line.len(), |len| start + PREFIX.len() + len);
        let pointer = &line[start..slug_end];
        if Path::new(pointer)
            .extension()
            .is_some_and(|ext| ext == "md")
        {
            pointers.push(pointer);
        }
        from = slug_end.max(start + PREFIX.len());
    }
    pointers
}

/// Whether `recorded`, a record's digest of the subject `rel` in `dir`, is the whole
/// file's as it stands: every record written before task 57 digested `tasks.md` whole,
/// and one whose run read the same text is current (spec 079, task 57).
fn whole_file_matches(dir: &Path, rel: &str, recorded: Option<&String>) -> bool {
    recorded.is_some_and(|recorded| {
        read_text(&dir.join(rel))
            .is_ok_and(|text| hex(&Sha256::digest(text.as_bytes())) == *recorded)
    })
}

/// `spec.md`'s text with every acceptance criterion's checkbox marker set to
/// a space: what its analyze digest covers (066 scenario
/// `checkbox-state-is-outside-the-analysis-digest`).
///
/// A tick or an untick between the analysis and the gate changes nothing the
/// analysis judged — no artifact family and no rule's Verification reads a
/// criterion's state, and `/{project}:implement` checks the ticks itself
/// before it proposes `done` — so it leaves the digest where it was. A
/// criterion's text, and every other line, is digested as written. The lines
/// normalized are the ones `mark-criterion` can flip, found through the same
/// walker, so a checkbox elsewhere in `spec.md`, or in a comment or fence
/// inside the criteria, stays content.
pub(crate) fn without_criterion_ticks(text: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let markers: BTreeMap<usize, usize> =
        crate::primitives::mark_criterion::collect_checkbox_line_indices(&lines)
            .into_iter()
            .collect();
    lines
        .iter()
        .enumerate()
        .map(|(idx, line)| match markers.get(&idx) {
            Some(&marker) => crate::primitives::checkbox::flip_checkbox_at(line, marker, false).1,
            None => (*line).to_string(),
        })
        .collect()
}

/// Compare a spec's recorded analyze digest against its subjects as they are
/// now.
///
/// The single implementation behind both surfaces (spec 047 AC14) — the
/// completion gate and `/{project}:review`'s `analyze` row both call this, and
/// because the comparison is of content rather than commits there is no
/// reference point left for them to differ on.
///
/// Ordering of the arms matters. A record with no digest is
/// [`RecordFreshness::Undeterminable`], never `Current`: nothing on disk says
/// what those runs examined, and every record written before this change is in
/// that state. It does not block, so the gate stops *enforcing* freshness for
/// a spec until its next analyze writes a digest — self-healing, and
/// deliberately not a grandfather clause. The record is not exempt, it is
/// unreadable, and the result says which.
pub(crate) fn freshness_of(
    repo: &Path,
    rel_dir: &str,
    last_run: Option<&str>,
    recorded_against: Option<&str>,
    recorded: Option<&BTreeMap<String, String>>,
    is_subject: fn(&str) -> bool,
    digest_field: &str,
) -> RecordFreshness {
    let Some(last_run) = last_run.map(str::to_string) else {
        return RecordFreshness::NeverRun;
    };
    let analyzed_against = recorded_against.unwrap_or_default().to_string();
    // `None` is a record that never took a digest. An empty map is a digest
    // that was taken over a subject set with nothing in it — a spec with no
    // scenarios and no data model — which is current, not unjudgeable.
    let Some(recorded) = recorded else {
        return RecordFreshness::Undeterminable {
            reason: format!("the record carries no {digest_field}, so what it examined is unknown"),
        };
    };

    let dir = repo.join(rel_dir);
    let current = subject_digest(&dir, is_subject);
    let mut changed: BTreeSet<String> = BTreeSet::new();
    for (path, digest) in &current.digests {
        if recorded.get(path) != Some(digest) && !whole_file_matches(&dir, path, recorded.get(path))
        {
            changed.insert(format!("{rel_dir}/{path}"));
        }
    }
    // A subject the record covered that is now gone is a change too — a
    // deleted scenario alters what an analysis would find.
    for path in recorded.keys() {
        if !current.digests.contains_key(path) {
            changed.insert(format!("{rel_dir}/{path}"));
        }
    }
    // An unreadable subject is not a matching one. It cannot be compared, so
    // it is reported as changed rather than passed over — the safe direction,
    // and re-running a read-only analyze costs nothing.
    for path in &current.unreadable {
        changed.insert(format!("{rel_dir}/{path}"));
    }

    let changed = exempt_renames(repo, rel_dir, &analyzed_against, changed);
    if changed.is_empty() {
        return RecordFreshness::Current {
            last_run,
            analyzed_against,
        };
    }
    RecordFreshness::Stale {
        last_run,
        analyzed_against,
        paths: changed.into_iter().collect(),
    }
}

/// Drop the candidates whose change was a uniform repo-wide rename.
///
/// Freshness's one read of `analyzed-against`, which `rule_verdicts` also reads
/// for a changed rule file's copy (spec 088). A contract that changed only
/// in spelling states what it stated before, so a rename sweep must not stale
/// the record — §drift-prevention's mechanical-sweep rule, which the review record's digest
/// applies through the same exemption. Measured on the review half before it had the
/// exemption, the un-exempted rule called 19 of 46 `done` specs stale, every
/// one a consequence of 049's `govern → ductus` sweep and none a real change.
///
/// When the trees are unavailable — no repo, an unresolvable `analyzed-against`
/// from a rebase or shallow clone, an uncommitted change with no committed
/// counterpart — the exemption cannot run and every candidate is **kept**.
/// Reporting a rename as stale over-reports; dropping a real change under
/// cover of an exemption that never ran would not.
///
/// The index describes committed trees and the candidates the working tree, so
/// a candidate whose working tree differs from its `HEAD` blob in what the
/// digest sees is kept too: an edit left uncommitted on top of a committed
/// sweep is a change the index never saw (066's review of AC6). A criterion's
/// tick is not what the digest sees, and a line ending a checkout converts is
/// compared alike ([`uncommitted_change_digested`]).
fn exempt_renames(
    repo: &Path,
    rel_dir: &str,
    analyzed_against: &str,
    candidates: BTreeSet<String>,
) -> BTreeSet<String> {
    if candidates.is_empty() || analyzed_against.trim().is_empty() {
        return candidates;
    }
    // The sweep index is keyed by git's names, from the work tree; the
    // candidates are the project's. In a project in a subdirectory of its
    // repository every lookup missed, and a missing path reads as a real
    // change, so the exemption never ran (spec 059).
    let Ok(project) = crate::primitives::ProjectRepository::discover(repo) else {
        return candidates;
    };
    let repository = &project.repository;
    let base_tree = repository
        .revparse_single(analyzed_against.trim())
        .and_then(|object| object.peel_to_commit())
        .and_then(|commit| commit.tree());
    let head_tree = repository
        .head()
        .and_then(|head| head.peel_to_commit())
        .and_then(|commit| commit.tree());
    let (Ok(base_tree), Ok(head_tree)) = (base_tree, head_tree) else {
        return candidates;
    };
    let index =
        crate::primitives::mechanical_sweep::SweepIndex::build(repository, &base_tree, &head_tree);
    let prefix = format!("{rel_dir}/");
    candidates
        .into_iter()
        .filter(|path| {
            let git_path = project.to_git(path);
            let rel = path.strip_prefix(&prefix).unwrap_or(path);
            uncommitted_change_digested(repository, &head_tree, &git_path, &repo.join(path), rel)
                || index.changed_beyond_spelling(&git_path)
        })
        .collect()
}

/// Whether the file at `on_disk`, the subject `rel` within its feature, differs from
/// its blob at `HEAD` in what a subject digest covers: line endings are compared alike,
/// as a checkout that converts them leaves them, and the text normalized as
/// [`subject_digest`] normalizes it ([`digested_text`]), so a tick or a checked task's
/// prose left uncommitted over a committed sweep keeps the exemption. A file `HEAD`
/// does not hold as text, or that cannot be read, differs.
fn uncommitted_change_digested(
    repository: &git2::Repository,
    head_tree: &git2::Tree<'_>,
    git_path: &str,
    on_disk: &Path,
    rel: &str,
) -> bool {
    let at_head = head_tree
        .get_path(Path::new(git_path))
        .and_then(|entry| entry.to_object(repository))
        .and_then(|object| object.peel_to_blob())
        .ok()
        .and_then(|blob| String::from_utf8(blob.content().to_vec()).ok());
    let (Some(at_head), Ok(now)) = (at_head, read_text(on_disk)) else {
        return true;
    };
    let digested = |text: &str| digested_text(rel, &text.replace("\r\n", "\n")).into_owned();
    digested(&at_head) != digested(&now)
}

/// The freshness of a spec's `analyze:` record.
pub(crate) fn analyze_freshness(
    repo: &Path,
    rel_dir: &str,
    analyze: Option<&AnalyzeBlock>,
) -> RecordFreshness {
    let Some(analyze) = analyze else {
        return RecordFreshness::NeverRun;
    };
    let freshness = freshness_of(
        repo,
        rel_dir,
        analyze.last_run.as_deref(),
        analyze.analyzed_against.as_deref(),
        // Empty is treated as absent here: `spec.md` is always a subject, so
        // an empty analyze digest can only mean the record predates the field.
        Some(&analyze.analyzed_digest).filter(|d| !d.is_empty()),
        is_analyze_subject,
        "analyzed-digest",
    );
    let spec_path = repo.join(rel_dir).join("spec.md");
    let done = read_text(&spec_path)
        .ok()
        .and_then(|content| crate::primitives::frontmatter_status(&content, &spec_path))
        .is_some_and(|status| status == "done");
    if done {
        without_plan_edits(repo, rel_dir, freshness)
    } else {
        freshness
    }
}

/// A `done` spec's freshness with content edits to `plan.md` and `tasks.md`
/// dropped.
///
/// A `plan.md` or `tasks.md` edit adding no unchecked task takes no back-edge
/// on a `done` spec (§spec-lifecycle), so the record is not judged stale for
/// one: re-running analyze for it cannot reopen the spec for the edit. An edit
/// that adds an unchecked task is the same diff here; reopening the spec for
/// it is `/{project}:amend`'s offer or a `/{project}:prune` run's job, not this
/// row's. A **deleted** `plan.md` or `tasks.md`
/// still counts, because analyze reports a missing one at `planned` or later as
/// blocking. A spec short of `done` keeps both, because the pre-`done` gate
/// reads its analysis against them (spec 041,
/// `a-plan-edit-does-not-reopen-a-done-spec`).
fn without_plan_edits(repo: &Path, rel_dir: &str, freshness: RecordFreshness) -> RecordFreshness {
    let RecordFreshness::Stale {
        last_run,
        analyzed_against,
        paths,
    } = freshness
    else {
        return freshness;
    };
    let edited_in_place = |path: &String| {
        ["plan.md", "tasks.md"]
            .iter()
            .any(|name| *path == format!("{rel_dir}/{name}") && repo.join(path).is_file())
    };
    let paths: Vec<String> = paths.into_iter().filter(|p| !edited_in_place(p)).collect();
    if paths.is_empty() {
        RecordFreshness::Current {
            last_run,
            analyzed_against,
        }
    } else {
        RecordFreshness::Stale {
            last_run,
            analyzed_against,
            paths,
        }
    }
}

/// The freshness of a spec's `review:` record.
///
/// The same call as [`analyze_freshness`] over a narrower subject set, which is
/// the whole of the difference between the two records' freshness. It replaced
/// a commit-range diff for the reason that one is documented at the top of this
/// module: `/{project}:review` reads the working tree and recorded a *commit*,
/// so a scenario written in-session came back as a durable contract that had
/// changed since the review, when it had changed only since the commit the
/// review was labelled with.
pub(crate) fn review_freshness(
    repo: &Path,
    rel_dir: &str,
    review: Option<&crate::schema::primitives::ReviewBlock>,
) -> RecordFreshness {
    let Some(review) = review else {
        return RecordFreshness::NeverRun;
    };
    freshness_of(
        repo,
        rel_dir,
        review.last_run.as_deref(),
        review.reviewed_against.as_deref(),
        review.reviewed_digest.as_ref(),
        is_review_contract,
        "reviewed-digest",
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::tempdir;

    fn seed(dir: &Path, analyze_block: &str) {
        fs::create_dir_all(dir.join("scenarios")).unwrap();
        fs::write(
            dir.join("spec.md"),
            format!("---\nstatus: in-progress\ndependencies: []\n{analyze_block}---\n\n# Spec\n"),
        )
        .unwrap();
        fs::write(dir.join("tasks.md"), "# Tasks\n\n- [ ] work\n").unwrap();
        fs::write(dir.join("scenarios/a.md"), "# A\n").unwrap();
        fs::write(dir.join("notes.txt"), "not a subject\n").unwrap();
    }

    #[test]
    fn only_markdown_under_the_feature_is_a_subject() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        let digest = subject_digest(tmp.path(), is_analyze_subject);
        let paths: Vec<&str> = digest.digests.keys().map(String::as_str).collect();
        assert_eq!(paths, vec!["scenarios/a.md", "spec.md", "tasks.md"]);
    }

    /// The design subjects are the spec, the plan, the data model and the
    /// scenarios: a `tasks.md` or `review.md` edit leaves their digest, and
    /// every design subject's edit moves it (spec 082, AC1).
    #[test]
    fn a_tasks_or_review_edit_leaves_the_design_subject_digest() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        fs::write(tmp.path().join("plan.md"), "# Plan\n").unwrap();
        fs::write(tmp.path().join("data-model.md"), "# Data\n").unwrap();
        fs::write(tmp.path().join("review.md"), "# Review\n").unwrap();
        let before = subject_digest(tmp.path(), is_design_subject);
        let paths: Vec<&str> = before.digests.keys().map(String::as_str).collect();
        assert_eq!(
            paths,
            vec!["data-model.md", "plan.md", "scenarios/a.md", "spec.md"]
        );

        fs::write(tmp.path().join("tasks.md"), "# Tasks\n\n- [x] work\n").unwrap();
        fs::write(tmp.path().join("review.md"), "# Review\n\nrewritten\n").unwrap();
        assert_eq!(before, subject_digest(tmp.path(), is_design_subject));

        for edited in ["plan.md", "data-model.md", "scenarios/a.md"] {
            let original = fs::read_to_string(tmp.path().join(edited)).unwrap();
            fs::write(tmp.path().join(edited), format!("{original}edit\n")).unwrap();
            assert_ne!(
                before.digests,
                subject_digest(tmp.path(), is_design_subject).digests,
                "{edited}"
            );
            fs::write(tmp.path().join(edited), original).unwrap();
        }
        assert!(!is_design_subject("notes.md"));
        assert!(!is_design_subject("scenarios/a.txt"));
        assert!(!is_design_subject("analysis.md"));
    }

    /// The exclusion the whole comparison rests on, at its new address: the
    /// record is written after the subjects are read, so a digest covering it
    /// could never match and every run would stale itself. It moved with the
    /// record — from `spec.md`'s `analyze:` block to `analysis.md` (spec 057
    /// AC7).
    ///
    /// **It covers the whole file, not just the frontmatter**, and this test
    /// pins that rather than the narrower rule it replaced. `write-analysis`
    /// rewrites the report body in the same call that writes the record, so
    /// excising the frontmatter alone left every run whose counts or Summary
    /// changed digesting a body it was about to replace — reporting itself
    /// stale, and converging only on a second identical run.
    #[test]
    fn the_record_is_not_a_subject_of_its_own_digest() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        fs::write(
            tmp.path().join("analysis.md"),
            "---\nspec: 001-x\nlast-run: null\n---\n\n# Analysis\n\nOne finding.\n",
        )
        .unwrap();
        let before = subject_digest(tmp.path(), is_analyze_subject);

        // A second run records different counts, a different timestamp, *and*
        // a different report body — which is what every run with a changed
        // result does.
        fs::write(
            tmp.path().join("analysis.md"),
            "---\nspec: 001-x\nlast-run: 2026-09-07T00:00:00Z\nadvisory: 4\nblocking: false\n---\n\n# Analysis\n\nTwelve findings.\n",
        )
        .unwrap();
        let after = subject_digest(tmp.path(), is_analyze_subject);

        assert!(
            !before.digests.contains_key("analysis.md"),
            "the analyze record is its own command's output and must not be a subject"
        );
        assert_eq!(
            before.digests, after.digests,
            "rewriting the record — frontmatter or body — must not stale it"
        );
    }

    /// The other half: with the block gone, `spec.md` is digested whole, so a
    /// frontmatter edit there **does** move the digest. The old excision would
    /// have hidden it.
    #[test]
    fn a_spec_frontmatter_edit_does_change_its_digest() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        let before = subject_digest(tmp.path(), is_analyze_subject);
        fs::write(
            tmp.path().join("spec.md"),
            "---\nstatus: done\ndependencies: []\n---\n\n# Spec\n",
        )
        .unwrap();
        let after = subject_digest(tmp.path(), is_analyze_subject);
        assert_ne!(before.digests["spec.md"], after.digests["spec.md"]);
    }

    /// A spec whose criteria carry `first` and `second` as their markers,
    /// with a checkbox in a fence inside them (`fenced`) and one outside them
    /// (`outside`), each set on its own.
    fn spec_with_criteria(
        first: char,
        second: char,
        text: &str,
        fenced: char,
        outside: char,
    ) -> String {
        format!(
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# Spec\n\n\
             ## Acceptance Criteria\n\n- [{first}] AC1: {text}\n- [{second}] AC2: Second.\n\n\
             ```text\n- [{fenced}] Not a criterion: fenced.\n```\n\n\
             ## Non-Goals\n\n- [{outside}] Not a criterion: outside the section.\n"
        )
    }

    fn spec_digest(dir: &Path, spec: &str) -> String {
        fs::write(dir.join("spec.md"), spec).unwrap();
        subject_digest(dir, is_analyze_subject).digests["spec.md"].clone()
    }

    /// Ticking or unticking a criterion, in either case, leaves `spec.md`'s
    /// digest where it was (066 scenario
    /// `checkbox-state-is-outside-the-analysis-digest`).
    #[test]
    fn a_criterion_tick_does_not_move_the_spec_digest() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        let analyzed = spec_digest(
            tmp.path(),
            &spec_with_criteria(' ', 'x', "First.", ' ', ' '),
        );
        for (first, second) in [('x', 'x'), ('X', ' '), (' ', ' ')] {
            assert_eq!(
                spec_digest(
                    tmp.path(),
                    &spec_with_criteria(first, second, "First.", ' ', ' ')
                ),
                analyzed,
                "[{first}] [{second}]"
            );
        }
    }

    /// Everything but a criterion's tick still moves the digest: its text, a
    /// checkbox outside the criteria, and one in a fence inside them.
    #[test]
    fn every_other_spec_edit_still_moves_its_digest() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        let analyzed = spec_digest(
            tmp.path(),
            &spec_with_criteria(' ', 'x', "First.", ' ', ' '),
        );
        assert_ne!(
            spec_digest(
                tmp.path(),
                &spec_with_criteria(' ', 'x', "First, reworded.", ' ', ' ')
            ),
            analyzed,
            "a criterion's text"
        );
        assert_ne!(
            spec_digest(
                tmp.path(),
                &spec_with_criteria(' ', 'x', "First.", 'x', ' ')
            ),
            analyzed,
            "a checkbox in a fence inside the criteria"
        );
        assert_ne!(
            spec_digest(
                tmp.path(),
                &spec_with_criteria(' ', 'x', "First.", ' ', 'x')
            ),
            analyzed,
            "a checkbox outside the criteria"
        );
    }

    /// The exclusion is the record's alone — the *review* record stays a
    /// subject, body and frontmatter both, because `review.md` is an input to
    /// an analysis rather than its output. Excluding it would exempt the single
    /// edit that most often invalidates an analyze record, which is the
    /// asymmetry `is_analyze_subject` and `is_review_contract` exist to keep.
    #[test]
    fn the_review_record_remains_a_subject() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        fs::write(
            tmp.path().join("review.md"),
            "---\nspec: 001-x\nlast-run: null\n---\n\n# Review\n\nOne finding.\n",
        )
        .unwrap();
        let before = subject_digest(tmp.path(), is_analyze_subject);
        fs::write(
            tmp.path().join("review.md"),
            "---\nspec: 001-x\nlast-run: 2026-09-07T00:00:00Z\n---\n\n# Review\n\nTwelve findings.\n",
        )
        .unwrap();
        let after = subject_digest(tmp.path(), is_analyze_subject);
        assert_ne!(before.digests["review.md"], after.digests["review.md"]);
    }

    #[test]
    fn a_body_edit_does_change_the_spec_digest() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        let before = subject_digest(tmp.path(), is_analyze_subject);
        fs::write(
            tmp.path().join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# Spec\n\nNew scope.\n",
        )
        .unwrap();
        let after = subject_digest(tmp.path(), is_analyze_subject);
        assert_ne!(before.digests["spec.md"], after.digests["spec.md"]);
    }

    fn block_with(digests: &[(&str, &str)]) -> AnalyzeBlock {
        AnalyzeBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            analyzed_against: None,
            analyzed_digest: digests
                .iter()
                .map(|(p, d)| ((*p).to_string(), (*d).to_string()))
                .collect(),
            ..AnalyzeBlock::default()
        }
    }

    #[test]
    fn a_matching_digest_is_current() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let recorded = subject_digest(&dir, is_analyze_subject);
        let analyze = AnalyzeBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            analyzed_digest: recorded.digests,
            ..AnalyzeBlock::default()
        };
        let result = analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze));
        assert!(
            matches!(result, RecordFreshness::Current { .. }),
            "{result:?}"
        );
    }

    #[test]
    fn a_changed_subject_is_stale_and_named() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let recorded = subject_digest(&dir, is_analyze_subject);
        let analyze = AnalyzeBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            analyzed_digest: recorded.digests,
            ..AnalyzeBlock::default()
        };
        fs::write(dir.join("tasks.md"), "# Tasks\n\n- [x] work\n").unwrap();

        let RecordFreshness::Stale { paths, .. } =
            analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze))
        else {
            panic!("a changed subject must be stale");
        };
        assert_eq!(paths, vec!["specs/001-x/tasks.md".to_string()]);
    }

    /// A record taken over `seed`'s artifacts, with the spec at `status`.
    fn recorded_at(dir: &Path, status: &str) -> AnalyzeBlock {
        fs::write(
            dir.join("spec.md"),
            format!("---\nstatus: {status}\ndependencies: []\n---\n\n# Spec\n"),
        )
        .unwrap();
        fs::write(dir.join("plan.md"), "# Plan\n\n## Overview\n\nA.\n").unwrap();
        AnalyzeBlock {
            last_run: Some("2026-10-26T00:00:00Z".into()),
            analyzed_digest: subject_digest(dir, is_analyze_subject).digests,
            ..AnalyzeBlock::default()
        }
    }

    /// The `done` half of spec 041's `a-plan-edit-does-not-reopen-a-done-spec`:
    /// a plan or tasks edit in place, adding no unchecked task, takes no
    /// back-edge, so it does not stale the record.
    #[test]
    fn a_plan_or_tasks_edit_does_not_stale_a_done_specs_record() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let analyze = recorded_at(&dir, "done");
        fs::write(dir.join("plan.md"), "# Plan\n\n## Overview\n\nB.\n").unwrap();
        fs::write(dir.join("tasks.md"), "# Tasks\n").unwrap();
        let result = analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze));
        assert!(
            matches!(result, RecordFreshness::Current { .. }),
            "{result:?}"
        );
    }

    /// The other direction: the same edit on a spec short of `done` stales it,
    /// and a `done` spec's other subjects still do.
    #[test]
    fn a_plan_edit_stales_an_open_spec_and_a_spec_edit_stales_a_done_one() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let analyze = recorded_at(&dir, "in-progress");
        fs::write(dir.join("plan.md"), "# Plan\n\n## Overview\n\nB.\n").unwrap();
        let RecordFreshness::Stale { paths, .. } =
            analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze))
        else {
            panic!("a plan edit on an in-progress spec must stale its record");
        };
        assert_eq!(paths, vec!["specs/001-x/plan.md".to_string()]);

        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let analyze = recorded_at(&dir, "done");
        fs::write(dir.join("scenarios/a.md"), "# A, changed\n").unwrap();
        let RecordFreshness::Stale { paths, .. } =
            analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze))
        else {
            panic!("a scenario edit on a done spec must stale its record");
        };
        assert_eq!(paths, vec!["specs/001-x/scenarios/a.md".to_string()]);
    }

    /// A deleted `plan.md` on a `done` spec still stales its record: analyze
    /// reports a missing plan at `planned` or later as blocking, so only an
    /// edit in place is dropped.
    #[test]
    fn a_done_specs_deleted_plan_still_stales_its_record() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let analyze = recorded_at(&dir, "done");
        fs::remove_file(dir.join("plan.md")).unwrap();
        let RecordFreshness::Stale { paths, .. } =
            analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze))
        else {
            panic!("a deleted plan must stale a done spec's record");
        };
        assert_eq!(paths, vec!["specs/001-x/plan.md".to_string()]);
    }

    /// A deleted scenario changes what an analysis would find, so a subject the
    /// record covered and that is now gone counts.
    #[test]
    fn a_deleted_subject_is_stale() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let recorded = subject_digest(&dir, is_analyze_subject);
        let analyze = AnalyzeBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            analyzed_digest: recorded.digests,
            ..AnalyzeBlock::default()
        };
        fs::remove_file(dir.join("scenarios/a.md")).unwrap();

        let RecordFreshness::Stale { paths, .. } =
            analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze))
        else {
            panic!("a deleted subject must be stale");
        };
        assert!(
            paths.iter().any(|p| p.ends_with("scenarios/a.md")),
            "{paths:?}"
        );
    }

    /// Every record written before this change. Not current, not stale — the
    /// gate stops enforcing freshness until the next analyze writes a digest.
    #[test]
    fn a_record_with_no_digest_is_undeterminable() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let analyze = AnalyzeBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            analyzed_against: Some("abc123".into()),
            ..AnalyzeBlock::default()
        };
        let result = analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze));
        let RecordFreshness::Undeterminable { reason } = result else {
            panic!("a digest-less record cannot be judged: {result:?}");
        };
        assert!(reason.contains("no analyzed-digest"), "{reason}");
    }

    #[test]
    fn an_absent_block_is_never_analyzed() {
        let tmp = tempdir().unwrap();
        assert_eq!(
            analyze_freshness(tmp.path(), "specs/001-x", None),
            RecordFreshness::NeverRun
        );
        let no_run = block_with(&[("spec.md", "deadbeef")]);
        let no_run = AnalyzeBlock {
            last_run: None,
            ..no_run
        };
        assert_eq!(
            analyze_freshness(tmp.path(), "specs/001-x", Some(&no_run)),
            RecordFreshness::NeverRun
        );
    }

    /// The false-positive path the sha diff had, as a test. An analysis that
    /// read a dirty tree and recorded what it read must not stale when that
    /// same content is committed — the content never changed, only its commit
    /// status did, and the digest does not look at commits.
    #[test]
    fn committing_content_the_analysis_already_read_is_not_stale() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let repository = git2::Repository::init(tmp.path()).unwrap();

        // The analysis reads the tree — including an uncommitted edit — and
        // records exactly that.
        fs::write(dir.join("tasks.md"), "# Tasks\n\n- [x] work\n").unwrap();
        let recorded = subject_digest(&dir, is_analyze_subject);

        // Now commit it. Under the sha diff this became `analyze-stale`.
        let mut index = repository.index().unwrap();
        index
            .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree = repository.find_tree(index.write_tree().unwrap()).unwrap();
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();
        let sha = repository
            .commit(
                Some("HEAD"),
                &sig,
                &sig,
                "commit the analyzed content",
                &tree,
                &[],
            )
            .unwrap()
            .to_string();

        let analyze = AnalyzeBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            analyzed_against: Some(sha),
            analyzed_digest: recorded.digests,
            ..AnalyzeBlock::default()
        };
        let result = analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze));
        assert!(
            matches!(result, RecordFreshness::Current { .. }),
            "committing what the analysis read must not stale it: {result:?}"
        );
    }

    /// The same answer before and after a commit — what collapsing the two
    /// reference points into one buys.
    #[test]
    fn the_answer_does_not_depend_on_commit_status() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        git2::Repository::init(tmp.path()).unwrap();
        let recorded = subject_digest(&dir, is_analyze_subject);
        let analyze = AnalyzeBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            analyzed_digest: recorded.digests,
            ..AnalyzeBlock::default()
        };

        // Uncommitted change: stale.
        fs::write(dir.join("scenarios/a.md"), "# A\n\nChanged.\n").unwrap();
        let before = analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze));

        // Commit it: still stale, and the same paths.
        let repository = git2::Repository::open(tmp.path()).unwrap();
        let mut index = repository.index().unwrap();
        index
            .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree = repository.find_tree(index.write_tree().unwrap()).unwrap();
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();
        repository
            .commit(Some("HEAD"), &sig, &sig, "commit the change", &tree, &[])
            .unwrap();
        let after = analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze));

        assert_eq!(
            before, after,
            "the comparison must not depend on commit status"
        );
    }

    /// A project at `proj/` in a subdirectory of its repository, with one
    /// scenario and a data model, and a document in another project; each
    /// names `/govern`. Commits that as the base, records both digests
    /// against it, then rewrites each file as `edit` renders it and commits
    /// again. Returns the project root and the analyze and review records.
    fn swept_subdirectory_project(
        root: &Path,
        edit: impl Fn(&str, &str) -> String,
    ) -> (
        PathBuf,
        AnalyzeBlock,
        crate::schema::primitives::ReviewBlock,
    ) {
        use crate::primitives::git_fixture;
        let (repository, project) = git_fixture::subdirectory_project(root);
        let dir = project.join("specs/001-x");
        seed(&dir, "");
        let files = [
            (
                dir.join("scenarios/a.md"),
                "# A\n\nRun `/govern`. Timeout is 30s.\n",
            ),
            (
                dir.join("data-model.md"),
                "# Model\n\nWritten by `/govern`.\n",
            ),
            (root.join("other/docs/x.md"), "Run `/govern` to sync.\n"),
        ];
        for (path, body) in &files {
            git_fixture::write(path, body);
        }
        let base = git_fixture::commit_all(&repository, "base").to_string();
        let analyze = AnalyzeBlock {
            last_run: Some("2026-09-26T00:00:00Z".into()),
            analyzed_against: Some(base.clone()),
            analyzed_digest: subject_digest(&dir, is_analyze_subject).digests,
            ..AnalyzeBlock::default()
        };
        let review = crate::schema::primitives::ReviewBlock {
            last_run: Some("2026-09-26T00:00:00Z".into()),
            reviewed_against: Some(base),
            reviewed_digest: Some(subject_digest(&dir, is_review_contract).digests),
            ..crate::schema::primitives::ReviewBlock::default()
        };
        for (path, body) in &files {
            let name = path.file_name().unwrap().to_str().unwrap();
            git_fixture::write(path, &edit(name, body));
        }
        git_fixture::commit_all(&repository, "sweep");
        (project, analyze, review)
    }

    /// A uniform repo-wide rename, across two projects, in a project in a
    /// subdirectory of its repository. The sweep index names paths from the
    /// work tree, so looked up by the project's names every subject missed,
    /// read as changed, and both records went stale over a rename (spec 059).
    #[test]
    fn a_rename_sweep_leaves_a_subdirectory_projects_records_current() {
        let tmp = tempdir().unwrap();
        let (project, analyze, review) =
            swept_subdirectory_project(tmp.path(), |_, body| body.replace("/govern", "/ductus"));
        let result = analyze_freshness(&project, "specs/001-x", Some(&analyze));
        assert!(
            matches!(result, RecordFreshness::Current { .. }),
            "{result:?}"
        );
        let result = review_freshness(&project, "specs/001-x", Some(&review));
        assert!(
            matches!(result, RecordFreshness::Current { .. }),
            "{result:?}"
        );
    }

    #[test]
    fn a_real_change_inside_a_sweep_still_stales_a_subdirectory_project() {
        let tmp = tempdir().unwrap();
        let (project, analyze, review) = swept_subdirectory_project(tmp.path(), |name, body| {
            let swept = body.replace("/govern", "/ductus");
            if name == "a.md" {
                swept.replace("30s", "60s")
            } else {
                swept
            }
        });
        let expected = vec!["specs/001-x/scenarios/a.md".to_string()];
        match analyze_freshness(&project, "specs/001-x", Some(&analyze)) {
            RecordFreshness::Stale { paths, .. } => assert_eq!(paths, expected),
            other => panic!("expected stale, got {other:?}"),
        }
        match review_freshness(&project, "specs/001-x", Some(&review)) {
            RecordFreshness::Stale { paths, .. } => assert_eq!(paths, expected),
            other => panic!("expected stale, got {other:?}"),
        }
    }

    /// A commit whose only change strips line-number citations leaves both
    /// records current, and one that also changes a word stales them (066 AC6).
    #[test]
    fn a_strip_only_commit_leaves_the_records_current() {
        use crate::primitives::git_fixture;
        type Case = (fn(&str) -> String, bool);
        let cases: [Case; 2] = [
            (
                |body| body.replace("a.rs:12", "a.rs").replace("b.md#L3", "b.md"),
                true,
            ),
            (
                |body| body.replace("a.rs:12", "a.rs").replace("30s", "60s"),
                false,
            ),
        ];
        for (edit, current) in cases {
            let tmp = tempdir().unwrap();
            let (repository, project) = git_fixture::subdirectory_project(tmp.path());
            let dir = project.join("specs/001-x");
            seed(&dir, "");
            let scenario = dir.join("scenarios/a.md");
            let body = "# A\n\nAs `a.rs:12` and [b](b.md#L3) show, the timeout is 30s.\n";
            git_fixture::write(&scenario, body);
            let base = git_fixture::commit_all(&repository, "base").to_string();
            let analyze = AnalyzeBlock {
                last_run: Some("2026-11-17T00:00:00Z".into()),
                analyzed_against: Some(base.clone()),
                analyzed_digest: subject_digest(&dir, is_analyze_subject).digests,
                ..AnalyzeBlock::default()
            };
            let review = crate::schema::primitives::ReviewBlock {
                last_run: Some("2026-11-17T00:00:00Z".into()),
                reviewed_against: Some(base),
                reviewed_digest: Some(subject_digest(&dir, is_review_contract).digests),
                ..crate::schema::primitives::ReviewBlock::default()
            };
            git_fixture::write(&scenario, &edit(body));
            git_fixture::commit_all(&repository, "strip");
            let analysis = analyze_freshness(&project, "specs/001-x", Some(&analyze));
            assert_eq!(
                matches!(analysis, RecordFreshness::Current { .. }),
                current,
                "{analysis:?}"
            );
            let reviewed = review_freshness(&project, "specs/001-x", Some(&review));
            assert_eq!(
                matches!(reviewed, RecordFreshness::Current { .. }),
                current,
                "{reviewed:?}"
            );
        }
    }

    /// A committed strip exempts only what it committed: an edit left
    /// uncommitted on top of it, which the sweep index never saw, stales both
    /// records (066's review of AC6).
    #[test]
    fn an_uncommitted_edit_over_a_committed_strip_still_stales() {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let (repository, project) = git_fixture::subdirectory_project(tmp.path());
        let dir = project.join("specs/001-x");
        seed(&dir, "");
        let scenario = dir.join("scenarios/a.md");
        let body = "# A\n\nAs `a.rs:12` shows, the timeout is 30s.\n";
        git_fixture::write(&scenario, body);
        let base = git_fixture::commit_all(&repository, "base").to_string();
        let analyze = AnalyzeBlock {
            last_run: Some("2026-11-18T00:00:00Z".into()),
            analyzed_against: Some(base.clone()),
            analyzed_digest: subject_digest(&dir, is_analyze_subject).digests,
            ..AnalyzeBlock::default()
        };
        let review = crate::schema::primitives::ReviewBlock {
            last_run: Some("2026-11-18T00:00:00Z".into()),
            reviewed_against: Some(base),
            reviewed_digest: Some(subject_digest(&dir, is_review_contract).digests),
            ..crate::schema::primitives::ReviewBlock::default()
        };
        let stripped = body.replace("a.rs:12", "a.rs");
        git_fixture::write(&scenario, &stripped);
        git_fixture::commit_all(&repository, "strip");
        git_fixture::write(&scenario, &stripped.replace("30s", "60s"));
        let expected = vec!["specs/001-x/scenarios/a.md".to_string()];
        match analyze_freshness(&project, "specs/001-x", Some(&analyze)) {
            RecordFreshness::Stale { paths, .. } => assert_eq!(paths, expected),
            other => panic!("expected stale, got {other:?}"),
        }
        match review_freshness(&project, "specs/001-x", Some(&review)) {
            RecordFreshness::Stale { paths, .. } => assert_eq!(paths, expected),
            other => panic!("expected stale, got {other:?}"),
        }
    }

    /// A `tasks.md` with a checked task (1), an open one (2) holding a checked box too,
    /// and one with no box (3), its preamble `preamble`,
    /// task 1's box text `done`, its done-when `when`, and task 1's extra lines `extra`.
    fn tasks_with(preamble: &str, done: &str, when: &str, extra: &str) -> String {
        format!(
            "---\nnext-task: 4\n---\n\n# Tasks\n\n{preamble}\n\n## 1. Done work\n\n\
             - [x] {done}\n{extra}\n- **Done when**: {when}\n\n## 2. Open work\n\n\
             - [x] started\n- [ ] do it\n\n- **Done when**: it is done\n\n\
             ## 3. Unboxed\n\nProse.\n"
        )
    }

    fn tasks_digest(dir: &Path, tasks: &str) -> String {
        fs::write(dir.join("tasks.md"), tasks).unwrap();
        subject_digest(dir, is_analyze_subject).digests["tasks.md"].clone()
    }

    /// Spec 079, task 57: a checked task's prose, its box text and done-when and a line
    /// added to it, leaves `tasks.md`'s digest where it was; its heading, its boxes' state,
    /// the scenario pointers it names, a fenced line in it, an open task's text and every
    /// line outside a task still move it.
    #[test]
    fn a_checked_tasks_prose_does_not_move_the_tasks_digest() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        let base = |done: &str| tasks_with("Preamble.", done, "it is done", "");
        let analyzed = tasks_digest(tmp.path(), &base("did it, see `scenarios/a.md`"));
        for same in [
            base("did it, then noted, see `scenarios/a.md`"),
            tasks_with(
                "Preamble.",
                "did it, see `scenarios/a.md`",
                "it is done, noted",
                "",
            ),
            tasks_with(
                "Preamble.",
                "did it, see `scenarios/a.md`",
                "it is done",
                "\nA note added later.\n",
            ),
        ] {
            assert_eq!(tasks_digest(tmp.path(), &same), analyzed, "{same}");
        }
        let fenced = |inside: &str| {
            tasks_with(
                "Preamble.",
                "did it, see `scenarios/a.md`",
                "it is done",
                &format!("\n```text\n{inside}\n```\n"),
            )
        };
        let fenced_digest = tasks_digest(tmp.path(), &fenced("one"));
        for (what, moved) in [
            ("a pointer", base("did it, see `scenarios/b.md`")),
            (
                "a box",
                base("did it, see `scenarios/a.md`").replacen("- [x]", "- [ ]", 1),
            ),
            (
                "a heading",
                base("did it, see `scenarios/a.md`").replace("## 1. Done work", "## 1. Work"),
            ),
            (
                "an open task",
                base("did it, see `scenarios/a.md`").replace("- [ ] do it", "- [ ] do that"),
            ),
            (
                "a task with no box",
                base("did it, see `scenarios/a.md`").replace("Prose.", "Prose, reworded."),
            ),
            (
                "a checked box added",
                base("did it, see `scenarios/a.md`").replace(
                    "- **Done when**: it is done\n\n## 2.",
                    "- [x] more\n- **Done when**: it is done\n\n## 2.",
                ),
            ),
            (
                "the preamble",
                tasks_with(
                    "Preamble, reworded.",
                    "did it, see `scenarios/a.md`",
                    "it is done",
                    "",
                ),
            ),
        ] {
            assert_ne!(tasks_digest(tmp.path(), &moved), analyzed, "{what}");
        }
        assert_ne!(
            tasks_digest(tmp.path(), &fenced("two")),
            fenced_digest,
            "a fenced line"
        );
    }

    /// Spec 079, review of 2026-12-09: a checked task's Done-when line is kept as a
    /// marker, so deleting the clause moves `tasks.md`'s digest and rewording it does
    /// not (`check_task_consistency` blocks a task with none).
    #[test]
    fn a_checked_tasks_done_when_clause_is_kept_as_a_marker() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        let analyzed = tasks_digest(
            tmp.path(),
            &tasks_with("Preamble.", "did it", "it is done", ""),
        );
        let reworded = tasks_with("Preamble.", "did it", "it is done, reworded", "");
        assert_eq!(tasks_digest(tmp.path(), &reworded), analyzed, "reworded");
        let deleted = tasks_with("Preamble.", "did it", "it is done", "").replacen(
            "- **Done when**: it is done\n",
            "",
            1,
        );
        assert_ne!(tasks_digest(tmp.path(), &deleted), analyzed, "deleted");
        let as_box = tasks_with("Preamble.", "did it", "it is done", "").replacen(
            "- **Done when**: it is done",
            "- [x] Done when: it is done",
            1,
        );
        let as_box_digest = tasks_digest(tmp.path(), &as_box);
        let unclaused = as_box.replacen("Done when: it is done", "it is done", 1);
        assert_ne!(
            tasks_digest(tmp.path(), &unclaused),
            as_box_digest,
            "a box clause reworded out of one"
        );
    }

    /// Spec 079, review of 2026-12-09: a line-number citation added to a note in a
    /// checked task, or to a checked box's text, moves `tasks.md`'s digest
    /// (`check_line_number_citations` blocks it), and a note with none moves nothing
    /// (`a_checked_tasks_prose_does_not_move_the_tasks_digest` covers the note).
    #[test]
    fn a_line_number_citation_in_a_checked_task_moves_the_tasks_digest() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        let analyzed = tasks_digest(
            tmp.path(),
            &tasks_with("Preamble.", "did it", "it is done", "\nA note.\n"),
        );
        let plain = tasks_with("Preamble.", "did it", "it is done", "\nA note, reworded.\n");
        assert_eq!(tasks_digest(tmp.path(), &plain), analyzed, "a plain note");
        let note = tasks_with(
            "Preamble.",
            "did it",
            "it is done",
            "\nA note, see `a.rs:12`.\n",
        );
        let noted = tasks_digest(tmp.path(), &note);
        assert_ne!(noted, analyzed, "a cited note");
        let moved = note.replace("a.rs:12", "a.rs:13");
        assert_ne!(
            tasks_digest(tmp.path(), &moved),
            noted,
            "a changed citation"
        );
        let boxed = tasks_with(
            "Preamble.",
            "did it, see `a.rs:12`",
            "it is done",
            "\nA note.\n",
        );
        assert_ne!(tasks_digest(tmp.path(), &boxed), analyzed, "a cited box");
    }

    /// The scenario pointers a line names: each `scenarios/{slug}.md`, and nothing that
    /// is not one.
    #[test]
    fn a_line_names_only_its_scenario_pointers() {
        assert_eq!(
            scenario_pointers(
                "see `scenarios/a.md` and scenarios/b-c_1.md, not scenarios/ nor scenarios/d-longer-name \
                 nor scenarios/.md nor scenarios/e.txt"
            ),
            ["scenarios/a.md", "scenarios/b-c_1.md"]
        );
    }

    /// Spec 079, task 57: a record that digested `tasks.md` whole, before task 57, stays
    /// current while the file is as it read it; one taken since stays current over a
    /// note added to a checked task, as 011's re-analysis did not.
    #[test]
    fn a_checked_tasks_note_leaves_the_analysis_current() {
        let tmp = tempdir().unwrap();
        seed(tmp.path(), "");
        let tasks = tasks_with("Preamble.", "did it", "it is done", "");
        fs::write(tmp.path().join("tasks.md"), &tasks).unwrap();
        let mut digests = subject_digest(tmp.path(), is_analyze_subject).digests;
        let record = |digests: BTreeMap<String, String>| AnalyzeBlock {
            last_run: Some("2026-12-09T00:00:00Z".into()),
            analyzed_digest: digests,
            ..AnalyzeBlock::default()
        };
        let current = |block: &AnalyzeBlock| {
            matches!(
                analyze_freshness(tmp.path(), "", Some(block)),
                RecordFreshness::Current { .. }
            )
        };
        let taken = record(digests.clone());
        digests.insert("tasks.md".into(), hex(&Sha256::digest(tasks.as_bytes())));
        let whole = record(digests);
        assert!(current(&taken));
        assert!(current(&whole), "a whole-file digest of the same text");
        fs::write(
            tmp.path().join("tasks.md"),
            tasks_with("Preamble.", "did it, then noted", "it is done", ""),
        )
        .unwrap();
        assert!(current(&taken), "a note on a checked task");
        assert!(!current(&whole), "a whole-file digest of other text");
    }

    /// Spec 079, task 57: a checked task's note left uncommitted over a committed
    /// citation strip in `tasks.md` keeps the strip's exemption, as a tick does.
    #[test]
    fn a_checked_tasks_note_left_uncommitted_keeps_the_strip_exempt() {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let (repository, project) = git_fixture::subdirectory_project(tmp.path());
        let dir = project.join("specs/001-x");
        seed(&dir, "");
        let tasks_path = dir.join("tasks.md");
        let tasks = tasks_with("Preamble.", "did it", "it is done", "")
            .replace("- [ ] do it", "- [ ] do it, as `a.rs:12` shows");
        git_fixture::write(&tasks_path, &tasks);
        let base = git_fixture::commit_all(&repository, "base").to_string();
        let analyze = AnalyzeBlock {
            last_run: Some("2026-12-09T00:00:00Z".into()),
            analyzed_against: Some(base),
            analyzed_digest: subject_digest(&dir, is_analyze_subject).digests,
            ..AnalyzeBlock::default()
        };
        let stripped = tasks.replace("a.rs:12", "a.rs");
        git_fixture::write(&tasks_path, &stripped);
        git_fixture::commit_all(&repository, "strip");
        git_fixture::write(
            &tasks_path,
            &stripped.replace("- [x] did it", "- [x] did it, noted"),
        );
        let result = analyze_freshness(&project, "specs/001-x", Some(&analyze));
        assert!(
            matches!(result, RecordFreshness::Current { .. }),
            "{result:?}"
        );
    }

    /// What the digest does not see stays outside the check: a criterion ticked,
    /// uncommitted, over a committed strip leaves the analysis current (066
    /// scenario `checkbox-state-is-outside-the-analysis-digest`).
    #[test]
    fn a_tick_left_uncommitted_over_a_committed_strip_keeps_the_analysis_current() {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let (repository, project) = git_fixture::subdirectory_project(tmp.path());
        let dir = project.join("specs/001-x");
        seed(&dir, "");
        let spec = dir.join("spec.md");
        let body = "---\nstatus: in-progress\ndependencies: []\n---\n\n# Spec\n\n\
            ## Acceptance Criteria\n\n- [ ] AC1: As `a.rs:12` shows.\n";
        git_fixture::write(&spec, body);
        let base = git_fixture::commit_all(&repository, "base").to_string();
        let analyze = AnalyzeBlock {
            last_run: Some("2026-11-18T00:00:00Z".into()),
            analyzed_against: Some(base),
            analyzed_digest: subject_digest(&dir, is_analyze_subject).digests,
            ..AnalyzeBlock::default()
        };
        let stripped = body.replace("a.rs:12", "a.rs");
        git_fixture::write(&spec, &stripped);
        git_fixture::commit_all(&repository, "strip");
        git_fixture::write(&spec, &stripped.replace("- [ ] AC1", "- [x] AC1"));
        let result = analyze_freshness(&project, "specs/001-x", Some(&analyze));
        assert!(
            matches!(result, RecordFreshness::Current { .. }),
            "{result:?}"
        );
    }

    /// A checkout that converts line endings holds CRLF where `HEAD` holds LF, and
    /// that is no uncommitted change: the analysis read the CRLF file, a strip was
    /// committed, and the stripped file on disk keeps the exemption.
    #[test]
    fn converted_line_endings_over_a_committed_strip_keep_the_exemption() {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let (repository, project) = git_fixture::subdirectory_project(tmp.path());
        let dir = project.join("specs/001-x");
        seed(&dir, "");
        let scenario = dir.join("scenarios/a.md");
        let body = "# A\n\nAs `a.rs:12` shows, the timeout is 30s.\n";
        git_fixture::write(&scenario, body);
        let base = git_fixture::commit_all(&repository, "base").to_string();
        git_fixture::write(&scenario, &body.replace('\n', "\r\n"));
        let analyze = AnalyzeBlock {
            last_run: Some("2026-11-18T00:00:00Z".into()),
            analyzed_against: Some(base),
            analyzed_digest: subject_digest(&dir, is_analyze_subject).digests,
            ..AnalyzeBlock::default()
        };
        let stripped = body.replace("a.rs:12", "a.rs");
        git_fixture::write(&scenario, &stripped);
        git_fixture::commit_all(&repository, "strip");
        git_fixture::write(&scenario, &stripped.replace('\n', "\r\n"));
        let result = analyze_freshness(&project, "specs/001-x", Some(&analyze));
        assert!(
            matches!(result, RecordFreshness::Current { .. }),
            "{result:?}"
        );
    }

    /// The reach failure, not the read failure — the one that used to be
    /// dropped by `filter_map(Result::ok)`.
    ///
    /// Unix only: the test makes `scenarios/` untraversable with a mode
    /// bit, which Windows has no equivalent of, so there it would assert
    /// nothing.
    #[cfg(unix)]
    #[test]
    fn a_subject_the_walk_cannot_reach_is_recorded() {
        use std::os::unix::fs::PermissionsExt as _;
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        // Make `scenarios/` untraversable so the walk errors on it rather
        // than on any single file.
        let scenarios = dir.join("scenarios");
        fs::set_permissions(&scenarios, fs::Permissions::from_mode(0o000)).unwrap();
        let digest = subject_digest(&dir, is_analyze_subject);
        // Restore before asserting, so a failure cannot leave the tempdir
        // undeletable.
        fs::set_permissions(&scenarios, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(
            !digest.unreadable.is_empty(),
            "an unreachable subdirectory must not shrink the subject set silently: {digest:?}"
        );
        assert!(
            !digest.digests.contains_key("scenarios/a.md"),
            "the unreachable file is not digested: {digest:?}"
        );
    }

    // --- the review's narrower subject set ----------------------------------

    #[test]
    fn the_review_contract_set_is_scenarios_and_the_data_model() {
        assert!(is_review_contract("scenarios/a.md"));
        assert!(is_review_contract("data-model.md"));
        // A review's own outputs are not its inputs: counting them would put
        // each review's own record in the next review's scope.
        assert!(!is_review_contract("review.md"));
        assert!(!is_review_contract("spec.md"));
        // Ephemeral by construction, and churning — the scoping that keeps
        // this gate off the path people route around.
        assert!(!is_review_contract("tasks.md"));
        assert!(!is_review_contract("plan.md"));
        // All four of those *are* analyze subjects. Same mechanism, different
        // claims.
        for path in ["review.md", "spec.md", "tasks.md", "plan.md"] {
            assert!(is_analyze_subject(path), "{path}");
        }
    }

    fn review_block(digest: Option<&SubjectDigest>) -> crate::schema::primitives::ReviewBlock {
        crate::schema::primitives::ReviewBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            reviewed_digest: digest.map(|d| d.digests.clone()),
            ..crate::schema::primitives::ReviewBlock::default()
        }
    }

    #[test]
    fn a_matching_contract_digest_is_current() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let recorded = subject_digest(&dir, is_review_contract);
        let result = review_freshness(
            tmp.path(),
            "specs/001-x",
            Some(&review_block(Some(&recorded))),
        );
        assert!(
            matches!(result, RecordFreshness::Current { .. }),
            "{result:?}"
        );
    }

    /// Editing `review.md` or `spec.md` stales the *analyze* record and not
    /// the review's — the asymmetry stated as a test, since it is the one
    /// thing a reader is most likely to take for an omission.
    #[test]
    fn a_review_output_stales_the_analysis_and_not_the_review() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let contracts = subject_digest(&dir, is_review_contract);
        let subjects = subject_digest(&dir, is_analyze_subject);
        fs::write(dir.join("review.md"), "# Review\n\nNo findings.\n").unwrap();

        let review = review_freshness(
            tmp.path(),
            "specs/001-x",
            Some(&review_block(Some(&contracts))),
        );
        assert!(
            matches!(review, RecordFreshness::Current { .. }),
            "{review:?}"
        );

        let analyze = AnalyzeBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            analyzed_digest: subjects.digests,
            ..AnalyzeBlock::default()
        };
        let analyze = analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze));
        assert!(
            matches!(analyze, RecordFreshness::Stale { .. }),
            "{analyze:?}"
        );
    }

    /// A spec with no scenarios and no data model records an **empty** digest,
    /// which is current. Absent is unjudgeable; empty is examined-and-clean,
    /// and a bare map cannot tell them apart.
    #[test]
    fn an_empty_contract_digest_is_current_but_an_absent_one_is_not() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# S\n",
        )
        .unwrap();

        let empty = subject_digest(&dir, is_review_contract);
        assert!(empty.digests.is_empty());
        let current =
            review_freshness(tmp.path(), "specs/001-x", Some(&review_block(Some(&empty))));
        assert!(
            matches!(current, RecordFreshness::Current { .. }),
            "{current:?}"
        );

        let absent = review_freshness(tmp.path(), "specs/001-x", Some(&review_block(None)));
        let RecordFreshness::Undeterminable { reason } = absent else {
            panic!("a record that took no digest cannot be judged: {absent:?}");
        };
        assert!(reason.contains("no reviewed-digest"), "{reason}");
    }

    #[test]
    fn an_unreadable_subject_is_reported_not_matched() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        seed(&dir, "");
        let recorded = subject_digest(&dir, is_analyze_subject);
        let analyze = AnalyzeBlock {
            last_run: Some("2026-09-07T00:00:00Z".into()),
            analyzed_digest: recorded.digests,
            ..AnalyzeBlock::default()
        };
        // Invalid UTF-8 makes the subject unreadable rather than absent.
        fs::write(dir.join("scenarios/a.md"), [0xff, 0xfe, 0x00]).unwrap();

        let result = analyze_freshness(tmp.path(), "specs/001-x", Some(&analyze));
        let RecordFreshness::Stale { paths, .. } = result else {
            panic!("an unreadable subject is not a matching one: {result:?}");
        };
        assert!(
            paths.iter().any(|p| p.ends_with("scenarios/a.md")),
            "{paths:?}"
        );
    }

    /// Spec 082, AC7: a design subject's sections are each heading's own
    /// text, the text before the first heading under the bare path; a heading
    /// in a fence is content; headings reading alike share a key; an edit to
    /// a subsection changes no heading above it; and a criterion's tick in
    /// `spec.md` changes no section.
    #[test]
    fn a_subject_s_sections_are_each_heading_s_own_text() {
        let plan = "pre\n# Plan\n\nIntro.\n\n## A\n\n```md\n## Fenced\n```\n\n### A1\n\nx\n\n## B\n\ny\n\n## A\n\nz\n";
        let sections = file_sections("plan.md", plan);
        assert_eq!(
            sections.keys().map(String::as_str).collect::<Vec<_>>(),
            [
                "plan.md",
                "plan.md#A",
                "plan.md#A1",
                "plan.md#B",
                "plan.md#Plan"
            ]
        );
        assert!(sections.values().all(|digest| digest.len() == 16));
        let edited = file_sections("plan.md", &plan.replace("\nx\n", "\nchanged\n"));
        let changed: Vec<&String> = sections
            .keys()
            .filter(|key| sections.get(*key) != edited.get(*key))
            .collect();
        assert_eq!(changed, ["plan.md#A1"], "a subsection edit moves only it");
        let second_a = file_sections("plan.md", &plan.replace("\nz\n", "\nw\n"));
        assert_ne!(sections["plan.md#A"], second_a["plan.md#A"]);
        let fenced = file_sections("plan.md", &plan.replace("## Fenced", "## Moved"));
        assert_ne!(sections["plan.md#A"], fenced["plan.md#A"]);
        assert_eq!(sections["plan.md#B"], fenced["plan.md#B"]);

        let spec = "---\nstatus: draft\n---\n\n# S\n\n## Acceptance Criteria\n\n- [ ] AC1: one\n";
        assert_eq!(
            file_sections("spec.md", spec),
            file_sections("spec.md", &spec.replace("- [ ]", "- [x]"))
        );
        assert_ne!(
            file_sections("spec.md", spec)["spec.md"],
            file_sections("spec.md", &spec.replace("draft", "done"))["spec.md"]
        );
    }
}

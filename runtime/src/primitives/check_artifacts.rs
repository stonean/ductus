//! `check-artifacts` — `/ductus:analyze`'s residual deterministic check families, for
//! one feature.
//!
//! Owns the families `schema::descriptions::CHECK_ARTIFACTS` lists (spec 067, scenarios analyze-artifact-checks,
//! link-adjacent-drift-family, criterion-path-existence-family and
//! body-path-existence-family; spec 022,
//! scenarios scenario-open-question-signal and criterion-label-assignment;
//! spec 058 for disposition drift). What each does is
//! `schema::descriptions::CHECK_ARTIFACTS`; these notes are for maintainers:
//!
//! - **spec-integrity** (blocking) and **plan-consistency** (blocking when
//!   `plan.md` exists) — the deterministic items of reference §"Spec
//!   integrity" and §"Plan consistency" (spec 067, scenario
//!   `spec-integrity-and-plan-consistency-are-run`); the semantic ones are
//!   the host's, step 15. See [`check_spec_integrity`] and
//!   [`check_plan_consistency`].
//! - **artifact-completeness** (blocking) — reference §"Artifact
//!   completeness (blocking)": `plan.md` and
//!   `tasks.md` are required when status is `planned` or later
//!   (`planned` / `in-progress` / `done`). `data-model.md` is **never**
//!   required here: the reference conditions it on "feature introduces or
//!   modifies domain entities" — a semantic judgment the runtime cannot
//!   make deterministically, so it stays optional (and with the host).
//! - **task-consistency** (blocking) — reference §"Task consistency
//!   (blocking if tasks exist)": no two tasks carry
//!   the same number, in any order down the file, and every task section
//!   carries a `Done when` clause. The reference's "tasks reference the
//!   plan" item is a semantic-link judgment and stays with the
//!   host. Runs only when `tasks.md` exists.
//! - **scenario-consistency** (advisory) — reference §"Scenario
//!   consistency (advisory)": a `scenarios/*.md` that no task in
//!   `tasks.md` references is flagged, at every status, only when no
//!   revision of `tasks.md` ever named it, since a spent task may have been
//!   pruned or the file reset (067's `scenario-consistency-reads-tasks-history`);
//!   a history that cannot be consulted flags nothing and reports each
//!   unmapped scenario as skipped. It never requires a pruned spent task to
//!   persist (constitution §tasks-phase — `tasks.md` is ephemeral).
//! - **review-state-drift** (blocking) — reference §"Review state drift
//!   (blocking)": a `done` spec holding an unticked criterion or an unchecked
//!   box, or whose `review.md` record has `last-run` unset, `blocking: true`, a
//!   non-zero `should-violations`, a broken contract or a real bug in `open-findings` or the
//!   `fix-rounds-open` mark, drifted. The third condition arrived with 045's task 15: §implement-phase
//!   forbids reaching `done` over an outstanding SHOULD, and the count is what
//!   states whether one is outstanding. The grandfather rule applies to the record's
//!   conditions: a `done` spec with no `review.md` at all predates `/ductus:review` and is
//!   exempt from them, and a criterion or a box has no such rule.
//! - **artifact-unreadable at `done`** (blocking, across families) — an
//!   artifact a family was meant to scan but could not read is a skipped
//!   target below `done` and a **blocking finding at it**. The general rule
//!   is that an unknown is never escalated into a defect, and this is the one
//!   exception: that rule is about *other* files — another spec's
//!   frontmatter, an upstream service — where the defect is not this spec's.
//!   Here the subject is the spec's own artifact, in its own directory, that
//!   its own analysis could not read. The concrete case is
//!   `scenario-open-questions`, which blocks at `done`: an unreadable
//!   scenario contributed no questions and, as a skip, no finding, so a
//!   scenario carrying unresolved questions that would not parse passed the
//!   gate built to catch exactly that. See [`record_unreadable_artifact`].
//! - **disposition-drift** (advisory) — a `done` spec whose `review.md`
//!   records one or more undispositioned observations (spec 058). Only gating
//!   findings hold `done` (`findings-cost-in-proportion-to-risk`), and an
//!   outstanding SHOULD on a `done` spec is review-state drift's, so this
//!   keeps undecided observations visible without reopening the spec:
//!   `/{project}:analyze --fix` does not revert on it. A record without a
//!   `dispositions:` map produces nothing here: it predates the field, and a
//!   backfilled map would assert dispositions nobody made.
//! - **cross-spec-impact-drift** (advisory) — a `done` spec declaring a
//!   `cross-spec-impact:` entry no back-link discharges, one whose affected
//!   spec is read through a link leaving the project included, which only the
//!   gate reads, and only on the way to `done` (spec 079).
//! - **scenario-open-questions** (blocking at `done`, advisory otherwise)
//!   — a scenario is an organizational split of the spec, so its
//!   unresolved questions are the spec's questions for completeness. At
//!   `done` that state contradicts the completion rule outright; before
//!   `done` the questions are real remaining work but not yet a defect.
//!   Deliberately **no grandfather rule**, unlike review-state drift: an
//!   unresolved question is a present-tense defect whenever it arrived
//!   (spec 046).
//! - **link-adjacent-drift** (advisory) — an artifact's own prose asserting
//!   an open state that its own sibling link's target contradicts: the
//!   question called open while the target reports none, the work called
//!   absent while the target is `in-progress` or `done`. The grounding
//!   check is structurally blind to this — it verifies a claim is *cited*,
//!   not that it is *true*, so a stale claim citing its source passes
//!   (spec 045). Advisory at introduction, with a documented promotion
//!   criterion in `analyze.md`.
//! - **criterion-path-existence** (advisory) — a filesystem path named in an
//!   `in-progress` or `done` spec's acceptance criterion that no longer
//!   resolves. An AC is a contract, so naming a path asserts it is part of
//!   the delivered system; nothing re-verifies that after a later spec
//!   deletes the subject. Reads **inside** inline code spans, the inverse of
//!   the family above — which is why the two are separate families rather
//!   than one check with a flag (spec 045). A path the repository's ignore
//!   rules ignore is recorded `gitignored` rather than flagged.
//! - **body-path-existence** (advisory) — a path named in an `in-progress`
//!   or `done` spec's body, plan, data model or scenarios that existed in
//!   this repository and no longer resolves. Body prose may name a dead path
//!   correctly while describing history, so two discriminators gate it: a
//!   path no revision ever held is a name, not a file (`never-existed`), and
//!   a line describing a transition is not a presence claim
//!   (`not-a-live-claim`). See [`check_body_path_existence`].
//! - **line-number-citations** (blocking) — a citation of a path by line
//!   number in the spec, plan, tasks, data model, research or a scenario,
//!   which 050's AC24 forbids, by the definition 066's mechanical-edit rule
//!   shares (spec 067, AC5). Examined at every status, with no
//!   history read. See [`check_line_number_citations`].
//! - **The two path families are status-gated.** They examine a spec at
//!   `in-progress` and `done`, where the analysis the pre-`done` gate reads
//!   is taken; at any other status each records one `status-gated` skip
//!   naming the spec's `spec.md`, so its silence never reads as a clean
//!   result (067's `status-gated-families-are-not-silent`). See
//!   [`path_family_examines`].
//! - **criterion-labels** (advisory) — the enforcement half of the `AC{n}`
//!   labelling pass: a duplicate label within one spec, a `next-criterion`
//!   that no longer exceeds the body, and an unlabelled criterion in a spec
//!   that has been labelled. Assignment is `label-criteria`'s, enforcement
//!   is this family's, because a criterion typed by hand in an editor never
//!   touches a primitive (spec 013).
//!
//! **`analysis.md` is judged by no family here** — neither its dispositions
//! nor its own state (`last-run`, `blocking`). Every family runs inside
//! `/{project}:analyze`, whose own run is about to replace that record, so a
//! finding read from it could never clear: it is blocking, cannot be
//! waived, and outlives every re-run. `/{project}:analyze` judges both from
//! the record it writes instead (scenarios
//! `analysis-drift-judges-the-record-it-writes` and
//! `analyze-state-drift-judges-the-record-it-writes`). The analyze-state drift
//! family spec 047 added here is gone for that reason.
//!
//! Parsing reuses the shared machinery — `split_frontmatter` for the spec
//! frontmatter, [`crate::primitives::read_tasks`] for the task list,
//! [`crate::primitives::read_spec`] for spec state and scenario questions,
//! [`crate::primitives::split_blocks`] for the prose unit, and
//! `label_criteria::stored_counter` for the criterion counter — so this
//! primitive sees exactly the artifact structure every other primitive
//! sees (no hand-rolled parsers).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use crate::primitives::check_review_gate::cross_spec_impact_states;
use crate::primitives::label_criteria::StoredCounter;
use crate::primitives::line_citations;
use crate::primitives::owed_work::{describe_unchecked, unticked_criteria};
use crate::primitives::{
    BlockReading, MarkdownBlock, PrimitiveError, ProjectRepository, Result, inline_code_spans,
    label_criteria, list_scenario_files, parse_atx_heading, read_spec, read_tasks, read_text,
    rel_path, scenario_name_cmp, section_line_indices, split_blocks, split_blocks_reading, unquote,
};
use crate::schema::paths;
use crate::schema::primitives::{
    ArtifactFinding, CheckArtifactsArgs, CheckArtifactsResult, CrossSpecImpactState, ListsForm,
    ReadSpecArgs, ReadTasksArgs, SkippedTarget, Task,
};
use crate::schema::severity::AnalyzeSeverity;
use crate::schema::status::COMPATIBLE_STATUSES;

/// Execute the `check-artifacts` primitive against the given repo root.
///
/// # Errors
///
/// Returns [`PrimitiveError::FeatureNotFound`] when the feature directory
/// is absent, [`PrimitiveError::MissingFrontmatter`] /
/// [`PrimitiveError::UnclosedFrontmatter`] / [`PrimitiveError::Yaml`] when
/// `spec.md` has no parseable frontmatter (the frontmatter-schema family is
/// `validate-frontmatter`'s job — this primitive needs a readable `status` to
/// classify tiers at all), [`PrimitiveError::Io`] on filesystem failures,
/// and what `bounded_lists::place` returns: [`PrimitiveError::InvalidReadSize`]
/// for a malformed `[artifacts] read-size-bytes`, or a list file that cannot
/// be written.
///
/// The result is inline while it fits `[artifacts] read-size-bytes`, and past
/// it carries `findings` and `skipped` in the file it names and only their
/// counts inline (`bounded_lists::place`; spec 080, AC7).
pub fn run(args: &CheckArtifactsArgs, repo: &Path) -> Result<CheckArtifactsResult> {
    let checked = compute(args, repo)?;
    let lists = serde_json::json!({
        "findings": checked.findings,
        "skipped": checked.skipped,
    });
    let mut result = CheckArtifactsResult {
        feature: checked.feature,
        status: checked.status,
        findings_count: checked.findings.len(),
        findings: Some(checked.findings),
        clean: checked.clean,
        skipped_count: checked.skipped.len(),
        skipped: Some(checked.skipped),
        path: checked.path,
        form: ListsForm::Inline,
        lists_file: None,
    };
    if let Some(file) =
        super::bounded_lists::place(repo, "check-artifacts", &args.feature, &result, &lists)?
    {
        result.form = ListsForm::File;
        result.findings = None;
        result.skipped = None;
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// The links under the feature directory that leave the project, and a
/// `target-unparseable` skip for each. The caller opens nothing at or beneath
/// one ([`super::OutwardLinks::covers`]).
fn skip_outward_links(
    repo: &Path,
    root: &str,
    feature: &str,
) -> Result<(super::OutwardLinks, Vec<SkippedTarget>)> {
    let outward = super::OutwardLinks::find(repo, &format!("{root}/{feature}"))?;
    let mut skipped = Vec::new();
    for link in outward.links() {
        record_skip(
            &mut skipped,
            OUTWARD_LINK_FAMILY,
            "target-unparseable",
            &rel_path(link, repo),
        );
    }
    Ok((outward, skipped))
}

/// The families that read the spec's and its siblings' text: link-adjacent
/// drift, both path-existence families, line-number citations, and the
/// integrity families.
fn check_text_families(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    spec: &read_spec::SpecRead,
    (root, feature): (&str, &str),
    repo: &Path,
    outward: &super::OutwardLinks,
) {
    let feature_dir = repo.join(root).join(feature);
    let spec_path = feature_dir.join("spec.md");
    let status = spec.frontmatter.status.as_str();
    check_link_adjacent_drift(findings, skipped, &feature_dir, spec, repo, outward);
    check_criterion_path_existence(findings, skipped, status, spec, &spec_path, repo);
    check_body_path_existence(findings, skipped, status, &feature_dir, repo, outward);
    check_line_number_citations(findings, skipped, status, &feature_dir, repo, outward);
    check_integrity(
        findings,
        skipped,
        spec,
        (root, feature),
        &spec_path,
        repo,
        outward,
    );
}

/// One check of a feature's artifacts, whole: what `check-artifacts` returns,
/// before its result is bounded. Each field is [`CheckArtifactsResult`]'s of
/// the same name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Checked {
    pub(crate) feature: String,
    pub(crate) status: String,
    pub(crate) findings: Vec<ArtifactFinding>,
    pub(crate) clean: bool,
    pub(crate) skipped: Vec<SkippedTarget>,
    pub(crate) path: String,
}

impl Checked {
    /// A result with no finding, carrying only `skipped`: the run examined
    /// nothing else.
    fn empty(
        args: &CheckArtifactsArgs,
        repo: &Path,
        spec_path: &Path,
        skipped: Vec<SkippedTarget>,
    ) -> Self {
        Self {
            feature: args.feature.clone(),
            status: String::new(),
            findings: Vec::new(),
            clean: true,
            skipped,
            path: rel_path(spec_path, repo),
        }
    }
}

/// The `read-tasks` arguments for the feature `args` names.
fn tasks_args(args: &CheckArtifactsArgs) -> ReadTasksArgs {
    ReadTasksArgs {
        feature: args.feature.clone(),
    }
}

/// Run every family, every finding and skip whole.
///
/// # Errors
///
/// As [`run`], less the list file's.
pub(crate) fn compute(args: &CheckArtifactsArgs, repo: &Path) -> Result<Checked> {
    let root = paths::Paths::load(repo)?.specs_root;
    // The argument is checked whole, as every primitive's is, and the
    // directory is walked as `validate_feature_argument` walks it, but a link
    // that leaves the project is not a refusal of the call: it is a
    // `target-unparseable` skip and nothing behind it is opened (scenario
    // `sibling-symlink-trust-boundary`).
    super::validate_feature_contained(repo, &root, &args.feature)?;
    let feature_dir = repo.join(&root).join(&args.feature);
    if !feature_dir.is_dir() {
        return Err(PrimitiveError::FeatureNotFound {
            root,
            feature: args.feature.clone(),
        });
    }
    let (outward, mut skipped) = skip_outward_links(repo, &root, &args.feature)?;
    let spec_path = feature_dir.join("spec.md");
    if outward.covers(&spec_path) {
        // The spec is the subject: with it unread there is no status to gate
        // a family on and no criterion to check, so the run ends with the
        // skip alone, which says nothing was examined.
        return Ok(Checked {
            status: "unreadable".into(),
            ..Checked::empty(args, repo, &spec_path, skipped)
        });
    }
    // One read of the spec, through `read-spec` — the same delegation the task
    // list and the scenario questions already use. Parsing it a second time
    // here would leave two independent notions of the spec's frontmatter in
    // one function, which is the drift the no-hand-rolled-parsers constraint
    // in the module docs exists to prevent. `read-spec` raises the same
    // FeatureNotFound / MissingFrontmatter / UnclosedFrontmatter / Yaml / Io
    // variants on the same file, so the documented error contract above is
    // unchanged.
    let spec = read_spec::read_checked_unlinked(
        &ReadSpecArgs {
            feature: args.feature.clone(),
            include_body: false,
        },
        repo,
        &root,
        &|path| outward.covers(path),
    )?;
    let frontmatter = &spec.frontmatter;
    let status = frontmatter.status.clone();

    let mut findings: Vec<ArtifactFinding> = Vec::new();
    check_completeness(
        &mut findings,
        &feature_dir,
        (&root, &args.feature),
        (&status, &outward),
    );

    // Task parsing is shared by families (b) and (c); parse once.
    let tasks_md = feature_dir.join("tasks.md");
    let tasks = read_and_check_tasks(
        &mut findings,
        &mut skipped,
        args,
        (repo, &root),
        (&status, &tasks_md, &outward),
    );
    check_scenario_consistency(
        &mut findings,
        &mut skipped,
        (&root, &args.feature),
        &status,
        tasks.as_ref().map(|t| t.tasks.as_slice()),
        repo,
        &outward,
    );
    // The records live in their own artifacts now (spec 057), and `read-spec`
    // has already loaded the review record. One that exists but will not parse
    // is no never-run state and no clean one: it is recorded as an unreadable
    // artifact (a skipped target below `done`, blocking at `done`), beside
    // `validate-frontmatter`'s hard fail, which is kept. An absent one keeps
    // the grandfather exemption.
    check_review_record_readable(
        &mut findings,
        &mut skipped,
        &spec,
        &status,
        &spec_path,
        repo,
    );
    let review_record = spec.review.as_ref();
    check_review_drift(&mut findings, review_record, &status, &spec_path, repo);
    check_unticked_criteria(
        &mut findings,
        &spec.acceptance_criteria,
        &status,
        &spec_path,
        repo,
    );
    if status == "done" && tasks.is_some() {
        // `tasks` is `Some` only for a `tasks.md` the link guard let through.
        check_unchecked_boxes(&mut findings, &tasks_md, &spec_path, repo)?;
    }
    check_disposition_drift(&mut findings, review_record, &status, &spec_path, repo);
    check_cross_spec_impact_drift(
        &mut findings,
        &frontmatter.cross_spec_impact,
        (&root, &args.feature),
        &status,
        &spec_path,
        repo,
    );
    check_scenario_open_questions(&mut findings, &mut skipped, &spec, &spec_path, repo);
    check_text_families(
        &mut findings,
        &mut skipped,
        &spec,
        (&root, &args.feature),
        repo,
        &outward,
    );

    let clean = findings.is_empty();
    Ok(Checked {
        feature: args.feature.clone(),
        status,
        findings,
        clean,
        skipped,
        path: rel_path(&spec_path, repo),
    })
}

/// The feature's task list, with task consistency checked, `None` for a
/// `tasks.md` that is absent or that the link guard skipped. One that will not
/// read is an unreadable artifact, as `plan.md` is, never an abort of the whole
/// run (067's AC3): the families that need the list (task consistency, scenario
/// mapping, unchecked boxes) examine nothing, and this records that.
fn read_and_check_tasks(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    args: &CheckArtifactsArgs,
    (repo, root): (&Path, &str),
    (status, tasks_md, outward): (&str, &Path, &super::OutwardLinks),
) -> Option<read_tasks::TaskList> {
    if outward.covers(tasks_md) || !tasks_md.is_file() {
        return None;
    }
    let read = read_tasks::read_checked(&tasks_args(args), repo, root);
    match &read {
        Ok(list) => check_task_consistency(findings, &list.tasks, &list.path),
        Err(_) => record_unreadable_artifact(
            findings,
            skipped,
            "task-consistency",
            status,
            rel_path(tasks_md, repo),
        ),
    }
    read.ok()
}

/// The families that read the spec's own text and its plan: criterion labels,
/// then spec integrity and plan consistency, for the feature under `root`.
fn check_integrity(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    spec: &read_spec::SpecRead,
    (root, feature): (&str, &str),
    spec_path: &Path,
    repo: &Path,
    outward: &super::OutwardLinks,
) {
    let status = spec.frontmatter.status.as_str();
    check_criterion_labels(findings, spec, spec_path, repo);
    check_spec_integrity(findings, spec, status, spec_path, repo);
    let feature_dir = repo.join(root).join(feature);
    check_plan_consistency(
        findings,
        skipped,
        status,
        &feature_dir,
        (root, feature),
        outward,
    );
}

/// Spec integrity (blocking) — reference §"Spec integrity (blocking)", its
/// deterministic half (spec 067, scenario
/// `spec-integrity-and-plan-consistency-are-run`): the spec has an
/// `## Acceptance Criteria` section, with at least one checkbox from
/// `clarified` on, none of its criteria empty or a placeholder, and no open
/// question in its own body from `clarified` on. A `draft` with no criteria
/// is not flagged: the minimum belongs to the clarify gate. The fourth bullet,
/// no implementation code in the spec, is the host's judgment (step 15).
fn check_spec_integrity(
    findings: &mut Vec<ArtifactFinding>,
    spec: &read_spec::SpecRead,
    status: &str,
    spec_path: &Path,
    repo: &Path,
) {
    let path = rel_path(spec_path, repo);
    let mut blocking = |message: String| {
        findings.push(ArtifactFinding {
            family: "spec-integrity".into(),
            severity: AnalyzeSeverity::Blocking,
            message,
            path: path.clone(),
        });
    };
    if !spec
        .sections
        .iter()
        .any(|section| section.heading == "Acceptance Criteria")
    {
        blocking("the spec has no '## Acceptance Criteria' section".into());
    } else if status != "draft" && spec.acceptance_criteria.is_empty() {
        blocking(format!(
            "status '{status}' needs at least one acceptance criterion (a checkbox item), and \
             the spec has none"
        ));
    }
    for criterion in &spec.acceptance_criteria {
        if is_placeholder_criterion(&criterion.text) {
            blocking(format!(
                "acceptance criterion is empty or a placeholder: {:?}",
                criterion.text
            ));
        }
    }
    if status != "draft" && !spec.open_questions.is_empty() {
        blocking(format!(
            "status '{status}' with {} open question(s) in the spec body: only 'draft' \
             tolerates them (run /clarify, or /amend on a fresh question)",
            spec.open_questions.len()
        ));
    }
}

/// Whether a criterion's text is empty or only a template slot: nothing, a
/// placeholder word (`TBD`, `TODO`, `TBC`, `FIXME`, `placeholder`, `n/a`), an
/// ellipsis, or text wholly inside angle or curly brackets.
fn is_placeholder_criterion(text: &str) -> bool {
    let text = text.trim();
    let bare = text.trim_end_matches(['.', ':']).to_lowercase();
    // One bracketed span and nothing else: `<b>bold</b> output … the <i>`
    // starts and ends with brackets and is a real criterion, so the inside
    // holds neither bracket.
    let wholly_inside = |open: char, close: char| {
        text.strip_prefix(open)
            .and_then(|rest| rest.strip_suffix(close))
            .is_some_and(|inner| !inner.contains(open) && !inner.contains(close))
    };
    let bracketed = wholly_inside('<', '>') || wholly_inside('{', '}');
    text.is_empty()
        || bracketed
        || matches!(
            bare.as_str(),
            "tbd" | "todo" | "tbc" | "fixme" | "placeholder" | "n/a" | "" | "…"
        )
}

/// Plan consistency (blocking if `plan.md` exists) — reference §"Plan
/// consistency (blocking if plan exists)", its deterministic half: the plan
/// links this spec, its Technical Decisions section holds something, and its
/// Affected Files section names at least one path. A decision's rationale and
/// a contradiction of `system.md` are the host's judgment (step 15). A spec
/// with no `plan.md` is skipped, as the heading says. A `plan.md` that exists
/// but cannot be read is recorded as [`record_unreadable_artifact`] records
/// one (spec 067 task 31): returning silently would let a plan the family
/// never examined read as examined and clean (`QUAL-CLAIM-001`).
fn check_plan_consistency(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    status: &str,
    feature_dir: &Path,
    (root, feature): (&str, &str),
    outward: &super::OutwardLinks,
) {
    let plan = feature_dir.join("plan.md");
    if outward.covers(&plan) {
        return;
    }
    let path = format!("{root}/{feature}/plan.md");
    let text = match super::read_text_if_present(&plan) {
        Ok(Some(text)) => text,
        Ok(None) => return,
        Err(_) => {
            record_unreadable_artifact(findings, skipped, "plan-consistency", status, path);
            return;
        }
    };
    let mut blocking = |message: String| {
        findings.push(ArtifactFinding {
            family: "plan-consistency".into(),
            severity: AnalyzeSeverity::Blocking,
            message,
            path: path.clone(),
        });
    };
    if !plan_references_spec(&text, feature) {
        blocking(
            "the plan does not reference its spec (no link to spec.md, and neither the feature \
             directory name nor its number appears)"
                .into(),
        );
    }
    let lines: Vec<&str> = text.lines().collect();
    let (has_decisions, decisions) = plan_section(&lines, "Technical Decisions");
    if !has_decisions {
        blocking(absent_plan_section("Technical Decisions"));
    } else if !decisions
        .iter()
        .any(|&i| !without_inline_comments(lines[i]).trim().is_empty())
    {
        blocking("the plan's Technical Decisions section states no decision".into());
    }
    let (has_files, files) = plan_section(&lines, "Affected Files");
    if !has_files {
        blocking(absent_plan_section("Affected Files"));
    } else if !lists_a_file(&lines, &files) {
        blocking(
            "the plan's Affected Files section lists no file: no list item, table row, \
             code span or path outside comments"
                .into(),
        );
    }
}

/// A plan's section by heading, matched without regard to case (the one place a
/// heading is not matched exactly, spec 067 scenario
/// `a-plan-heading-is-matched-without-regard-to-case`), with whether the
/// heading exists: an absent section and an empty one are different findings.
fn plan_section(lines: &[&str], heading: &str) -> (bool, Vec<usize>) {
    super::section_line_indices_by(lines, |h| h.eq_ignore_ascii_case(heading))
}

fn absent_plan_section(heading: &str) -> String {
    format!(
        "the plan has no '## {heading}' section (the heading is matched without regard to \
         case; a differently worded heading is not read)"
    )
}

/// Whether an Affected Files section, given as its line indices, lists a file
/// outside comments: a list item or a table body row with text, a code span,
/// or a word holding a `/`. The section is a planning aid the template calls
/// non-exhaustive, so this catches only one left empty or holding its
/// scaffold, never a spelling: an unbackticked `- internal/widget.go` and a
/// bare `- Makefile` both list a file.
fn lists_a_file(lines: &[&str], section: &[usize]) -> bool {
    let mut header_seen = false;
    section.iter().any(|&i| {
        let line = without_inline_comments(lines[i]);
        let trimmed = line.trim();
        if trimmed.starts_with('|') {
            let cells: Vec<&str> = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            let separator = cells
                .iter()
                .all(|cell| !cell.is_empty() && cell.chars().all(|c| matches!(c, '-' | ':')));
            if separator {
                header_seen = true;
                return false;
            }
            return header_seen && cells.first().is_some_and(|cell| !cell.is_empty());
        }
        // The CommonMark list-item markers: `-`, `*` and `+` bullets, and
        // digits then `.` or `)`.
        let item = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "))
            .or_else(|| {
                let digits = trimmed.trim_start_matches(|c: char| c.is_ascii_digit());
                (digits.len() < trimmed.len())
                    .then(|| {
                        digits
                            .strip_prefix(". ")
                            .or_else(|| digits.strip_prefix(") "))
                    })
                    .flatten()
            });
        item.is_some_and(|text| !text.trim().is_empty())
            || inline_code_spans(&line)
                .into_iter()
                .any(|span| !line[span].trim().is_empty())
            || trimmed.split_whitespace().any(|word| word.contains('/'))
    })
}

/// Whether a plan references its spec: a link to its `spec.md`, or the feature
/// named by directory name or by its number, as the plans written before the
/// plan template carried the link do in their title. The number is the part
/// before the first `-` of a sequential directory and `{identifier}.{n}` of a
/// branch-scoped one, which [`super::parse_feature_dir`] tells apart: the
/// identifier may hold a `-`, so the first `-` of `my-branch.1-slug` is no
/// number.
fn plan_references_spec(text: &str, feature: &str) -> bool {
    let own = format!("{feature}/spec.md");
    let links = markdown_link_targets(text).any(|target| {
        let target = target.trim_start_matches("./");
        target == "spec.md" || target.ends_with(&own)
    });
    links
        || text.contains(feature)
        || if let Some(super::FeatureForm::BranchScoped { identifier, n }) =
            super::parse_feature_dir(feature)
        {
            names_token(text, &format!("{identifier}.{n}"))
        } else {
            let number = feature.split('-').next().unwrap_or(feature);
            text.split(|c: char| !(c.is_alphanumeric() || c == '.'))
                .any(|token| token.trim_matches('.') == number)
        }
}

/// Whether `text` holds `needle` as a token of its own: not preceded by a
/// letter, digit, `-` or `.`, and not followed by a letter or digit, so
/// `my-branch.1` is not found inside `xmy-branch.1` or `my-branch.12`.
fn names_token(text: &str, needle: &str) -> bool {
    text.match_indices(needle).any(|(start, matched)| {
        let before = text[..start].chars().next_back();
        let after = text[start + matched.len()..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '-' | '.'))
            && !after.is_some_and(char::is_alphanumeric)
    })
}

/// `line` with each `<!-- ... -->` that opens and closes on it removed, the
/// inline comments the shared scanner leaves in (it skips only multi-line
/// ones).
fn without_inline_comments(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find("<!--") {
        out.push_str(&rest[..open]);
        match rest[open..].find("-->") {
            Some(close) => rest = &rest[open + close + 3..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// The target of every inline markdown link `](target)` in `text`, anchor
/// and title stripped.
fn markdown_link_targets(text: &str) -> impl Iterator<Item = &str> {
    text.split("](").skip(1).filter_map(|rest| {
        let end = rest.find(')')?;
        let target = rest[..end].split(['#', ' ']).next()?;
        (!target.is_empty()).then_some(target)
    })
}

/// (a) Artifact completeness — reference §"Artifact completeness
/// (blocking)": `plan.md` / `tasks.md` required at `planned` or later. A
/// `draft` or `clarified` spec with neither file produces no finding
/// (files are required by status tier, not universally). `data-model.md`
/// is never required (see module docs).
fn check_completeness(
    findings: &mut Vec<ArtifactFinding>,
    feature_dir: &Path,
    (root, feature): (&str, &str),
    (status, outward): (&str, &super::OutwardLinks),
) {
    // "planned or later" is the same lifecycle tail `schema::status`
    // derives as `COMPATIBLE_STATUSES` (planned / in-progress / done).
    if !COMPATIBLE_STATUSES.contains(&status) {
        return;
    }
    for file in ["plan.md", "tasks.md"] {
        let target = feature_dir.join(file);
        // A link that leaves the project is a file that exists, one the run
        // declined to open: the outward-link skip says so, and it is no
        // missing artifact.
        if outward.covers(&target) {
            continue;
        }
        if !target.is_file() {
            findings.push(ArtifactFinding {
                family: "artifact-completeness".into(),
                severity: AnalyzeSeverity::Blocking,
                message: format!("{file} is required at status '{status}' but does not exist"),
                path: format!("{root}/{feature}/{file}"),
            });
        }
    }
}

/// (b) Task consistency — reference §"Task consistency (blocking if
/// tasks exist)": no numbered heading repeats an earlier one's number, since
/// `mark-task` ticks the first heading carrying a number and never reaches a
/// later one, and every task section carries a `Done when` clause. The
/// numbers need not rise down the file: `/{project}:implement` walks file
/// order, and `append-task` numbers past the highest present, so a task it
/// adds to an earlier phase sits above a lower number (spec 084, AC22).
fn check_task_consistency(findings: &mut Vec<ArtifactFinding>, tasks: &[Task], tasks_path: &str) {
    let mut seen: HashSet<super::TaskNumber> = HashSet::new();
    for task in tasks {
        if let Some(number) = super::TaskNumber::parse(&task.number)
            && !seen.insert(number)
        {
            findings.push(ArtifactFinding {
                family: "task-consistency".into(),
                severity: AnalyzeSeverity::Blocking,
                message: format!(
                    "task {} ({}) repeats an earlier task's number",
                    task.number, task.heading
                ),
                path: tasks_path.to_string(),
            });
        }
        if task.done_when.is_none() {
            findings.push(ArtifactFinding {
                family: "task-consistency".into(),
                severity: AnalyzeSeverity::Blocking,
                message: format!(
                    "task {} ({}) has no Done when clause",
                    task.number, task.heading
                ),
                path: tasks_path.to_string(),
            });
        }
    }
}

/// (c) Scenario→task mapping — reference §"Scenario consistency
/// (advisory)".
///
/// An unmapped scenario is a finding, at every status, **only when no task
/// for it ever existed**, proven from `tasks.md` history rather than
/// inferred from the file. `tasks.md` is not a durable index (§tasks-phase),
/// so its *current* silence proves nothing: a spent task may have been
/// pruned or the file reset, and after a reset `append-task` numbers from 1
/// again, so the file's shape cannot say which. Its *history* can — a
/// scenario that was implemented had a task at some point, and one that was
/// hand-added and never implemented never did (000's
/// `scenario-without-task-visibility`, extended below `done` by 067's
/// `scenario-consistency-reads-tasks-history`). No `tasks.md` is not
/// evaluable: the completeness family owns the missing-file signal at
/// `planned`+, and a pre-plan spec's scenarios have no tasks yet by design.
///
/// A history that cannot be consulted produces no finding, and records each
/// unmapped scenario as a `no-readable-state` skip: the family could not
/// examine it, and a clean result that said nothing would read as examined
/// and found mapped (`QUAL-CLAIM-001`).
///
/// A scenario is *mapped* when its slug appears in any task's heading,
/// subtask text, or `Done when` clause — this matches `append-task`'s
/// default-body convention (`scenarios/{slug}.md`) while tolerating
/// hand-written references that name the slug without the path.
fn check_scenario_consistency(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    (root, feature): (&str, &str),
    status: &str,
    tasks: Option<&[Task]>,
    repo: &Path,
    outward: &super::OutwardLinks,
) {
    let Some(tasks) = tasks else {
        return;
    };
    let scenarios_dir = repo.join(root).join(feature).join("scenarios");
    let listed = unlinked_scenario_files(&scenarios_dir, outward);
    // A `scenarios/` that refuses a listing holds scenarios this family cannot
    // map, so it is named unread, never read as one holding none
    // (`QUAL-CLAIM-001`; task 81).
    if listed.refusal.is_some() {
        record_unreadable_artifact(
            findings,
            skipped,
            "scenario-consistency",
            status,
            rel_path(&scenarios_dir, repo),
        );
        return;
    }
    let unmapped: Vec<String> = scenario_slugs(&scenarios_dir, &listed, outward)
        .into_iter()
        .filter(|slug| !scenario_mapped(tasks, slug))
        .collect();
    if unmapped.is_empty() {
        return;
    }
    // One history walk for every unmapped slug, and only when there is one —
    // the common case does no git work at all.
    let Some(ever) = ever_tasked_slugs(repo, root, feature, &unmapped) else {
        for slug in &unmapped {
            record_skip(
                skipped,
                "scenario-consistency",
                "no-readable-state",
                &format!("{root}/{feature}/scenarios/{slug}.md"),
            );
        }
        return;
    };
    let done = status == "done";
    for slug in unmapped.into_iter().filter(|slug| !ever.contains(slug)) {
        // A `done` spec's finding says what history cannot establish; below
        // `done` the spec is still being built, and the scenario's task is
        // simply owed.
        let message = if done {
            format!(
                "scenario {slug}.md has no task in tasks.md and never had one in its history, \
                 so it may describe behavior that was never implemented — or it may document \
                 already-shipped behavior written after the fact, which this check cannot \
                 distinguish. The operator decides; nothing is reopened automatically"
            )
        } else {
            format!(
                "scenario {slug}.md has no task in tasks.md and never had one in its history; \
                 append the task that implements it"
            )
        };
        findings.push(ArtifactFinding {
            family: "scenario-consistency".into(),
            severity: AnalyzeSeverity::Advisory,
            message,
            path: format!("{root}/{feature}/scenarios/{slug}.md"),
        });
    }
}

/// Which of `slugs` any revision of the feature's `tasks.md` ever named.
///
/// The pickaxe question — *did a task for this scenario exist at any point* —
/// answered by walking the file's history and testing each blob. A scenario
/// that was implemented had a task before it was pruned; one that was
/// hand-added and never implemented never did.
///
/// **Fails safe toward the missed finding.** `None` means the history could not
/// be consulted at all — no git repository, an unreadable walk — and the caller
/// treats that as *every slug was tasked*, suppressing every finding. §tasks-phase forbids treating
/// `tasks.md` as a durable index, so a pruned spent task never produces a finding, and a check that cannot
/// consult history must not manufacture one from its own blindness. This is the
/// opposite default from [`crate::primitives::mechanical_sweep`], where an
/// unreadable diff withholds an *exemption*; there the unprovable thing is a
/// claim of sameness, here it is a claim of absence.
fn ever_tasked_slugs(
    repo: &Path,
    root: &str,
    feature: &str,
    slugs: &[String],
) -> Option<BTreeSet<String>> {
    // History names the file from the git work tree, which is not the
    // project root when the project sits in a subdirectory of its repository.
    let project = ProjectRepository::discover(repo).ok()?;
    let repository = &project.repository;
    let rel = project.to_git(&format!("{root}/{feature}/tasks.md"));
    // A shallow clone holds only part of the history, so a scenario whose
    // task lived in a commit it lacks would read as never tasked. The history
    // cannot be consulted in full, which fails safe below.
    if repository.is_shallow() {
        return None;
    }
    let mut walk = repository.revwalk().ok()?;
    walk.push_head().ok()?;
    let mut seen: BTreeSet<String> = BTreeSet::new();
    // `tasks.md` is unchanged across most commits, so each distinct blob is
    // decoded and scanned once however many commits carry it.
    let mut scanned: HashSet<git2::Oid> = HashSet::new();
    for oid in walk {
        if seen.len() == slugs.len() {
            break;
        }
        // Any revision the walk cannot read fails the whole walk safe, as
        // 000's `scenario-without-task-visibility` requires of an unreadable
        // history or a non-UTF-8 blob: skipping it could flag a scenario whose
        // task appeared only there.
        let tree = repository.find_commit(oid.ok()?).ok()?.tree().ok()?;
        let Ok(entry) = tree.get_path(Path::new(&rel)) else {
            // `tasks.md` did not exist at this revision.
            continue;
        };
        if !scanned.insert(entry.id()) {
            continue;
        }
        let blob = repository.find_blob(entry.id()).ok()?;
        let text = std::str::from_utf8(blob.content()).ok()?;
        for slug in slugs {
            if !seen.contains(slug) && text.contains(slug.as_str()) {
                seen.insert(slug.clone());
            }
        }
    }
    Some(seen)
}

/// [`list_scenario_files`] unless `scenarios_dir` is, or lies under, a link
/// that leaves the project: listing it would open and stat every entry of a
/// directory outside the project before [`super::OutwardLinks::covers`] could
/// drop the names (`BE-INPUT-004`), so such a directory lists as empty.
fn unlinked_scenario_files(
    scenarios_dir: &Path,
    outward: &super::OutwardLinks,
) -> super::ListedScenarios {
    if outward.covers(scenarios_dir) {
        return super::ListedScenarios::default();
    }
    list_scenario_files(scenarios_dir)
}

/// The scenario files a family reads, each the path it reads at: the listed
/// ones in listing order, then each entry the listing could not offer as a
/// scenario, which the family's read of it then fails and records as an
/// unreadable artifact, as it records a file that cannot be read
/// (`QUAL-CLAIM-001`). A `scenarios/` directory that exists and refuses a
/// listing is among those entries, as the listing names it (task 81), and is
/// handed over itself, its read failing the same way; a regular file named
/// `scenarios` is not, since its read would succeed and scan it as an
/// artifact. A path under a link leaving the project is dropped.
fn scenario_artifact_paths(scenarios_dir: &Path, outward: &super::OutwardLinks) -> Vec<PathBuf> {
    let listed = unlinked_scenario_files(scenarios_dir, outward);
    listed
        .files
        .iter()
        .map(|name| scenarios_dir.join(name))
        .chain(listed.unreadable)
        .filter(|path| path.as_path() != scenarios_dir || scenarios_dir.is_dir())
        .filter(|path| !outward.covers(path))
        .collect()
}

/// List scenario slugs (`*.md` basenames without extension) under the
/// feature's `scenarios/` directory, sorted, from its listing `listed`. Empty
/// when the directory is absent. Enumerates via the shared
/// [`list_scenario_files`] so the `.md` match is CASE-INSENSITIVE — the same
/// set `dashboard` counts, closing the `FOO.MD`-counted-by-one-surface-only
/// divergence.
fn scenario_slugs(
    scenarios_dir: &Path,
    listed: &super::ListedScenarios,
    outward: &super::OutwardLinks,
) -> Vec<String> {
    let mut slugs: Vec<String> = listed
        .files
        .iter()
        .filter(|name| !outward.covers(&scenarios_dir.join(name)))
        .filter_map(|name| {
            Path::new(name)
                .file_stem()
                .and_then(|stem| stem.to_str())
                .map(str::to_string)
        })
        .collect();
    // Same comparator every scenario-presenting surface uses, so stripping
    // the extension here cannot reintroduce a second order (spec 046).
    slugs.sort_by(|a, b| scenario_name_cmp(a, b));
    slugs
}

/// `true` when any task references the scenario slug (heading, subtask
/// text, or `Done when` clause).
fn scenario_mapped(tasks: &[Task], slug: &str) -> bool {
    tasks.iter().any(|task| {
        task.heading.contains(slug)
            || task.subtasks.iter().any(|s| s.text.contains(slug))
            || task.done_when.as_deref().is_some_and(|d| d.contains(slug))
    })
}

/// Record an artifact the family was meant to scan but could not read.
///
/// **At `done` this is a blocking finding, not a skipped target**, and the
/// asymmetry with every other skip reason is deliberate. The general rule —
/// stated in `/{project}:analyze`'s Unexamined targets section and inherited
/// from the `status-unreadable` precedent for cross-service references — is
/// that an unknown is never escalated into a defect. That rule is about
/// *other* files: another spec's frontmatter, an upstream service's state.
/// Nothing about them is this spec's fault, and blocking it for their defect
/// would punish the wrong artifact.
///
/// This reason is the exception because its subject is the spec's **own**
/// artifact, in its own directory, that its own analysis could not read. That
/// is not an unknown about someone else; it is the analysis unable to examine
/// its own subject.
///
/// The concrete case, and the reason this is not merely principled:
/// `scenario-open-questions` is **blocking at `done`** — a spec is not
/// complete while its scenarios carry unresolved questions (spec 046). An
/// unreadable scenario contributes no questions and, as a skip, no finding —
/// so a scenario carrying unresolved questions that happens not to parse
/// passed the gate built to catch exactly that. A check that could not run,
/// wearing the costume of one that passed, *inside* the gate rather than
/// beside it.
///
/// Below `done` it stays a skipped target. There the questions check is
/// advisory anyway, the spec is still in flight, and an unreadable artifact
/// mid-work is a state to report rather than a gate to fail.
fn record_unreadable_artifact(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    family: &str,
    status: &str,
    path: String,
) {
    if status == "done" {
        findings.push(ArtifactFinding {
            family: family.into(),
            severity: AnalyzeSeverity::Blocking,
            message: format!(
                "unreadable artifact: {path} could not be read, so this check never examined it — a done spec cannot rest on an analysis that could not read its own subject"
            ),
            path,
        });
    } else {
        skipped.push(SkippedTarget {
            family: family.into(),
            reason: "artifact-unreadable".into(),
            path,
        });
    }
}

/// Record a `review.md` that exists but whose record would not parse
/// ([`read_spec::SpecRead::review_unreadable`]) as an unreadable artifact of
/// the review-state-drift family.
fn check_review_record_readable(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    spec: &read_spec::SpecRead,
    status: &str,
    spec_path: &Path,
    repo: &Path,
) {
    if spec.review_unreadable {
        record_unreadable_artifact(
            findings,
            skipped,
            "review-state-drift",
            status,
            rel_path(
                &spec_path.with_file_name(crate::primitives::REVIEW_RECORD_FILE),
                repo,
            ),
        );
    }
}

/// (d3) Disposition drift — a `done` spec whose `review.md` counts
/// undispositioned observations (spec 058), named at the advisory tier with
/// the command that decides them; only a broken contract or a real bug among them holds `done`,
/// which review-state drift reports.
/// A map-less record is silent, and `analysis.md` is judged by
/// `/{project}:analyze` from the record it writes: see the module doc.
fn check_disposition_drift(
    findings: &mut Vec<ArtifactFinding>,
    review: Option<&crate::schema::primitives::ReviewBlock>,
    status: &str,
    spec_path: &Path,
    repo: &Path,
) {
    if status != "done" {
        return;
    }
    let Some((review, counts)) = review.and_then(|r| Some((r, r.dispositions?))) else {
        return; // predates dispositions: grandfathered, never backfilled
    };
    if counts.undispositioned == 0 {
        return;
    }
    // A re-run with no `--since` stops on `review-owed: false`, and forced it reads a
    // window that may not hold them, then rewrites the record without them.
    let since = review.diff_base.as_deref().map_or_else(
        || "--since naming a commit before the reviewed change".to_string(),
        |base| format!("--since={base}"),
    );
    findings.push(ArtifactFinding {
        family: "disposition-drift".into(),
        severity: AnalyzeSeverity::Advisory,
        message: format!(
            "disposition drift: done spec's review.md records {} undispositioned finding(s) — \
             re-run the review command with {since}, so it reads them again and decides each; \
             only a broken contract or a real bug among them holds done",
            counts.undispositioned
        ),
        path: rel_path(spec_path, repo),
    });
}

/// (d) Review-state drift — reference §"Review state drift (blocking)":
/// each condition on the record the module doc names, on a `done` spec.
/// Grandfather rule: a `done` spec with **no** review record predates
/// `/ductus:review` and is exempt. Specs not at `done`
/// are silently exempt (`review.md` is written lazily on first review).
fn check_review_drift(
    findings: &mut Vec<ArtifactFinding>,
    review: Option<&crate::schema::primitives::ReviewBlock>,
    status: &str,
    spec_path: &Path,
    repo: &Path,
) {
    if status != "done" {
        return;
    }
    let Some(review) = review else {
        return; // grandfathered: no review record at all
    };
    let spec_rel = rel_path(spec_path, repo);
    if review.last_run.is_none() {
        findings.push(ArtifactFinding {
            family: "review-state-drift".into(),
            severity: AnalyzeSeverity::Blocking,
            message: "review drift: done spec missing review (review.last-run unset) — \
                      run the review command"
                .into(),
            path: spec_rel.clone(),
        });
    }
    if review.blocking {
        findings.push(ArtifactFinding {
            family: "review-state-drift".into(),
            severity: AnalyzeSeverity::Blocking,
            message: "review drift: done spec has unresolved MUST violations \
                      (review.blocking true) — see review.md"
                .into(),
            path: spec_rel.clone(),
        });
    }
    // An outstanding SHOULD at `done` is the state §implement-phase names
    // and forbids: the review gate "blocks on an unwaived SHOULD as on a
    // MUST". A SHOULD is addressed by being **fixed** — which drops it from
    // the count — or by
    // being moved under the review's waived section with its rationale, which
    // also drops it. A non-zero count therefore means neither happened, and
    // the finding is still filed under its original heading.
    //
    // Nothing caught this before, and the reason is worth recording: Family
    // 31 compared the spec's `review:` block against `review.md`, but
    // one `/{project}:review` run wrote both. A fix applied *during* a pass
    // that never re-runs left the two consistently stale and that family
    // clean. 023 sat at `done` with `should-violations: 1` while its own
    // report said "Fixed during this pass", and a hand sweep found it, not
    // the tooling (spec 023 review, 2026-08-30).
    //
    // Blocking, like its two siblings above, because the claim is the same
    // shape: this spec should not be `done` in this state, and `--fix`
    // reverts it rather than editing the count — the count is the review's to
    // write, and rewriting it here would erase the finding instead of
    // resolving it.
    if review.should_violations > 0 {
        findings.push(ArtifactFinding {
            family: "review-state-drift".into(),
            severity: AnalyzeSeverity::Blocking,
            message: format!(
                "review drift: done spec has {} outstanding SHOULD violation(s) — fix each, \
                 waive it with its rationale, or defer it to pipeline work on another spec, \
                 then re-run the review so the count states what is outstanding",
                review.should_violations
            ),
            path: spec_rel.clone(),
        });
    }
    // The gate blocks on this mark only on the way to `done`, so on a `done` spec a
    // review cut off in its loop leaves its fixes possibly unread with nothing reading
    // the mark. The review's last write clears it.
    if review.fix_rounds_open == Some(true) {
        findings.push(ArtifactFinding {
            family: "review-state-drift".into(),
            severity: AnalyzeSeverity::Blocking,
            message: "review drift: done spec's review was cut off with its fix-round loop \
                      open (fix-rounds-open), so its fixes may be unread — run the review \
                      command, whose last write clears it"
                .into(),
            path: spec_rel.clone(),
        });
    }
    // A broken contract or a real bug the review left open holds `done` as those counts do, and
    // neither of them holds it, so it gets its own line (spec 079).
    if !review.blocking && review.should_violations == 0 && !review.open_findings.is_empty() {
        findings.push(ArtifactFinding {
            family: "review-state-drift".into(),
            severity: AnalyzeSeverity::Blocking,
            message: format!(
                "review drift: done spec has a broken contract or a real bug its review left open \
                 in {} — fix it, have a person waive it, or defer it where a deferral releases it, \
                 then re-run the review",
                review.open_findings.join(", ")
            ),
            path: spec_rel,
        });
    }
}

/// (d5) A `done` spec holding an unchecked box: `done` says the work is complete, and the
/// gate holds it short of that, so one here got past the gate or arrived after it. No
/// grandfather rule, as a record's absence says nothing about this (spec 079).
fn check_unchecked_boxes(
    findings: &mut Vec<ArtifactFinding>,
    tasks: &Path,
    spec_path: &Path,
    repo: &Path,
) -> Result<()> {
    if let Some(owed) = describe_unchecked(&read_text(tasks)?) {
        findings.push(ArtifactFinding {
            family: "review-state-drift".into(),
            severity: AnalyzeSeverity::Blocking,
            message: format!(
                "review drift: done spec's tasks.md holds {owed} — finish each and tick it, \
                 or remove one no longer owed"
            ),
            path: rel_path(spec_path, repo),
        });
    }
    Ok(())
}

/// (d4) A `done` spec declaring a cross-spec impact no back-link discharges: the gate
/// reads the declaration only on the way to `done`, and an entry added afterwards is a
/// correction, so nothing else would (spec 079). Advisory: `--fix` does not revert it.
fn check_cross_spec_impact_drift(
    findings: &mut Vec<ArtifactFinding>,
    declared: &[String],
    (root, feature): (&str, &str),
    status: &str,
    spec_path: &Path,
    repo: &Path,
) {
    if status != "done" {
        return;
    }
    let entries = cross_spec_impact_states(declared, feature, repo, root);
    let outside: Vec<&str> = entries
        .iter()
        .filter(|entry| entry.state == CrossSpecImpactState::OutsideProject)
        .map(|entry| entry.spec.as_str())
        .collect();
    let owed: Vec<&str> = entries
        .iter()
        .filter(|entry| {
            entry.state != CrossSpecImpactState::Discharged
                && entry.state != CrossSpecImpactState::OutsideProject
        })
        .map(|entry| entry.spec.as_str())
        .collect();
    let mut parts = Vec::new();
    if !owed.is_empty() {
        parts.push(format!(
            "done spec declares an impact on {} with no back-link there — add the signpost, or correct the entry",
            owed.join(", ")
        ));
    }
    if !outside.is_empty() {
        parts.push(format!(
            "{} is read through a link that leaves the project, so nothing proves a back-link there — replace the link with the file's content",
            outside.join(", ")
        ));
    }
    if parts.is_empty() {
        return;
    }
    findings.push(ArtifactFinding {
        family: "cross-spec-impact-drift".into(),
        severity: AnalyzeSeverity::Advisory,
        message: format!("cross-spec impact drift: {}", parts.join("; ")),
        path: rel_path(spec_path, repo),
    });
}

/// (d2) A `done` spec holding an unticked criterion: `done` says each is verified
/// (§spec-lifecycle), so the two cannot both stand. No grandfather rule, as a record's
/// absence says nothing about this. The criteria name themselves, so a person can tell
/// a tick never made from one taken back.
fn check_unticked_criteria(
    findings: &mut Vec<ArtifactFinding>,
    criteria: &[crate::schema::primitives::AcceptanceCriterion],
    status: &str,
    spec_path: &Path,
    repo: &Path,
) {
    if status != "done" {
        return;
    }
    let unticked: Vec<&str> = unticked_criteria(criteria)
        .map(|(_, criterion)| criterion.label.as_deref().unwrap_or(&criterion.text))
        .collect();
    if unticked.is_empty() {
        return;
    }
    findings.push(ArtifactFinding {
        family: "review-state-drift".into(),
        severity: AnalyzeSeverity::Blocking,
        message: format!(
            "criterion drift: done spec has unticked acceptance criteria ({}) — verify and \
             tick each, or reopen the spec and correct it",
            unticked.join(", ")
        ),
        path: rel_path(spec_path, repo),
    });
}

/// (e) Scenario open questions — a scenario is an organizational split of
/// the spec, so its unresolved questions are the spec's questions for the
/// purpose of completeness. **Blocking at `done`**: that state directly
/// contradicts the completion rule, though `--fix` does not revert it, since
/// an open question is no owed work and reopens no `done` spec (spec 084).
/// **Advisory otherwise**: the questions are
/// real remaining work, but a spec still in flight is allowed to carry
/// them.
///
/// Deliberately **no grandfather rule**, unlike [`check_review_drift`]. An
/// absent review record genuinely marks a spec as predating that
/// feature; an unresolved scenario question is a present-tense defect
/// whenever it arrived, and exempting it would preserve exactly the state
/// this check exists to surface (spec 046).
///
/// Reads the scan `read-spec` already took, through its collector, so this
/// finding, the `check-review-gate` block, and the count surfaced to the user
/// can never disagree.
fn check_scenario_open_questions(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    spec: &read_spec::SpecRead,
    spec_path: &Path,
    repo: &Path,
) {
    let status = spec.frontmatter.status.as_str();
    // A scenario that could not be read is reported as a skipped target, not
    // as a finding and not as silence. It is not a defect — nothing can be
    // proven about a file that will not parse — but a zero-finding result
    // over a subject the family never read would be indistinguishable from a
    // fully-examined clean one (QUAL-CLAIM-001). Each is recorded at the
    // path the scan read, the listed file, the entry the listing could not
    // offer or the `scenarios/` directory, never
    // one rebuilt from its slug (spec 046, task 12).
    for target in &spec.scenario_unreadable_paths {
        record_unreadable_artifact(
            findings,
            skipped,
            "scenario-open-questions",
            status,
            rel_path(target, repo),
        );
    }
    let questions = &spec.scenario_open_questions;
    if questions.is_empty() {
        return;
    }
    let scenarios = read_spec::scenario_names(questions);
    let severity = if status == "done" {
        AnalyzeSeverity::Blocking
    } else {
        AnalyzeSeverity::Advisory
    };
    findings.push(ArtifactFinding {
        family: "scenario-open-questions".into(),
        severity,
        message: format!(
            "{} unresolved open question(s) in scenario(s) {} — a spec is not complete while its scenarios carry questions",
            questions.len(),
            scenarios.join(", ")
        ),
        path: rel_path(spec_path, repo),
    });
}

// --- (f) link-adjacent decision drift ---------------------------------------

/// The six closed open-state tells (spec 045), each with the class of target
/// state it contradicts. Framework-fixed with no per-project configuration
/// surface: the promotion criterion counts findings across a repo, so a
/// per-project list would make that threshold measure configuration rather
/// than drift. `TBD` and `deferred` were dropped from the seed list — the
/// first asserts nothing about the *target*, the second contradicts the
/// convention that a deferral is a resolution with a condition.
const TELLS: [(&str, TellClass); 6] = [
    ("open question", TellClass::Question),
    ("unresolved", TellClass::Question),
    ("still open", TellClass::Question),
    ("not yet", TellClass::Implementation),
    ("does not exist", TellClass::Implementation),
    ("left unimplemented", TellClass::Implementation),
];

/// The kind of target state a tell makes a claim about.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TellClass {
    /// "this question is open" — contradicted by a zero question count.
    Question,
    /// "this work is unbuilt" — contradicted by a spec at `in-progress`/`done`.
    ///
    /// `does not exist` belongs here rather than to a file-existence test. A
    /// link that resolves always points at a present file, so testing presence
    /// could only ever *fire*, never filter — a test that cannot fail is not a
    /// test. The full-repo run confirmed it: the single finding it produced
    /// across 47 specs was `017/detect-dependency-cycles.md`, whose prose says
    /// an *override mechanism* "does not exist today" while linking to a
    /// scenario that does. Judging the tell against the target's lifecycle
    /// status is the reading in this spec's Behavior section, and the one that
    /// can be wrong.
    Implementation,
}

/// What a resolved link target can be read for. A scenario deliberately has
/// no status: deriving one from its task checkbox was rejected because a
/// spent task pruned per §tasks-phase leaves the same absence as an
/// unimplemented one.
enum TargetState {
    Spec {
        status: String,
        open_questions: usize,
    },
    Scenario {
        open_questions: usize,
    },
    /// A sibling artifact carrying neither a status nor questions
    /// (`plan.md`, `tasks.md`, `data-model.md`): existence only.
    Opaque,
}

/// Outcome of testing one tell class against one target's readable state.
enum Contradiction {
    /// The state contradicts the tell; the string describes it for the message.
    Yes(String),
    /// The state is readable and agrees with the tell.
    No,
    /// The target carries no state this class can be evaluated against.
    Unreadable,
}

/// (f) Link-adjacent decision drift (advisory) — an artifact's own prose
/// asserting an open state that its own sibling link's target contradicts.
///
/// Scans `spec.md`, `plan.md`, `tasks.md`, and `scenarios/*.md`. For each
/// block-level element carrying at least one tell, every sibling link in that
/// block is evaluated independently, so a block with three links fires only
/// for the target whose state actually contradicts.
///
/// An unreadable target is recorded in `skipped`, never escalated into a
/// finding: an unknown is not a defect (spec 045), but a family that emits
/// nothing because it could not look must say so (`QUAL-CLAIM-001`).
fn check_link_adjacent_drift(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    feature_dir: &Path,
    spec: &read_spec::SpecRead,
    repo: &Path,
    outward: &super::OutwardLinks,
) {
    let spec_status = spec.frontmatter.status.clone();
    let spec_questions = spec.open_questions.len();
    // Both per-scenario signals are derived once, up front: the counts come
    // from the `read-spec` result already in hand, and readability from one
    // pass over the scenario directory. Testing either per link would re-open
    // the same file once for every citation of it.
    let mut scenario_questions: HashMap<&str, usize> = HashMap::new();
    for question in &spec.scenario_open_questions {
        *scenario_questions
            .entry(question.scenario.as_str())
            .or_insert(0) += 1;
    }
    let scenarios_dir = feature_dir.join("scenarios");
    let readable_scenarios: HashSet<String> = unlinked_scenario_files(&scenarios_dir, outward)
        .files
        .iter()
        // The symlink test short-circuits the read: a linked entry is never
        // opened, so its destination is never touched. It lands in the
        // `target-unparseable` outcome downstream, the same as a file that
        // cannot be read.
        .filter(|name| {
            let path = scenarios_dir.join(name);
            !traverses_symlink(&path, feature_dir) && read_text(&path).is_ok()
        })
        .map(|name| Path::new(name).file_stem().unwrap_or_default())
        .filter_map(|stem| stem.to_str().map(str::to_string))
        .collect();

    for artifact in scanned_artifacts(feature_dir, outward) {
        let citing = rel_path(&artifact, repo);
        let (Ok(content), Some(from_dir)) = (read_text(&artifact), artifact.parent()) else {
            // The family could not read an artifact it was meant to scan.
            // Dropping it silently would let a partially-scanned feature
            // report exactly what a fully-scanned clean one reports
            // (`QUAL-CLAIM-001`), so the gap is recorded instead.
            record_unreadable_artifact(
                findings,
                skipped,
                "link-adjacent-drift",
                &spec_status,
                citing.clone(),
            );
            continue;
        };
        for block in split_blocks(&content) {
            let fired = fired_tells(&block.text);
            if fired.is_empty() {
                continue;
            }
            for target in sibling_targets(&block, from_dir, feature_dir) {
                let state = read_target_state(
                    &target,
                    &scenarios_dir,
                    feature_dir,
                    &spec_status,
                    spec_questions,
                    &scenario_questions,
                    &readable_scenarios,
                );
                let target_rel = rel_path(&target, repo);
                match state {
                    Err(reason) => record_skip(skipped, "link-adjacent-drift", reason, &target_rel),
                    Ok(state) => evaluate(
                        findings,
                        skipped,
                        &fired,
                        &state,
                        &block,
                        &citing,
                        &target_rel,
                    ),
                }
            }
        }
    }
}

/// Emit at most one finding for one (block, link) pair, or record the skip.
fn evaluate(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    fired: &[usize],
    state: &TargetState,
    block: &MarkdownBlock,
    citing: &str,
    target_rel: &str,
) {
    let mut contradicting: Vec<&str> = Vec::new();
    let mut description: Option<String> = None;
    let mut unreadable = false;
    // `fired` is in TELLS order, so the rendered list is stable across runs.
    for &idx in fired {
        let (tell, class) = TELLS[idx];
        match contradiction(class, state) {
            Contradiction::Yes(desc) => {
                contradicting.push(tell);
                description.get_or_insert(desc);
            }
            Contradiction::No => {}
            Contradiction::Unreadable => unreadable = true,
        }
    }
    if contradicting.is_empty() {
        // Only a tell that could not be evaluated is worth recording — a tell
        // the target simply agrees with is an ordinary clean result.
        if unreadable {
            record_skip(
                skipped,
                "link-adjacent-drift",
                "no-readable-state",
                target_rel,
            );
        }
        return;
    }
    let tells = contradicting
        .iter()
        .map(|t| format!("`{t}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let desc = description.unwrap_or_default();
    findings.push(ArtifactFinding {
        family: "link-adjacent-drift".into(),
        severity: AnalyzeSeverity::Advisory,
        message: format!(
            "line {}: prose asserting {tells} is contradicted by its link target \
             {target_rel}, which {desc}",
            block.line
        ),
        path: citing.to_string(),
    });
}

/// Test one tell class against one target's readable state.
fn contradiction(class: TellClass, state: &TargetState) -> Contradiction {
    match (class, state) {
        (
            TellClass::Question,
            TargetState::Spec { open_questions, .. } | TargetState::Scenario { open_questions },
        ) => {
            if *open_questions == 0 {
                Contradiction::Yes("reports zero open questions".into())
            } else {
                Contradiction::No
            }
        }
        (TellClass::Implementation, TargetState::Spec { status, .. }) => {
            if status == "in-progress" || status == "done" {
                Contradiction::Yes(format!("is `{status}`"))
            } else {
                Contradiction::No
            }
        }
        // An implementation-state tell against a scenario or an opaque
        // artifact: nothing readable to judge it by (spec 045, AC14).
        _ => Contradiction::Unreadable,
    }
}

/// The statuses at which `criterion-path-existence` and `body-path-existence`
/// examine a spec (spec 067 scenario `status-gated-families-are-not-silent`).
/// `in-progress` is among them because the analysis the pre-`done` gate reads
/// is taken there: scoped to `done` alone, the two families never ran for it.
const PATH_FAMILY_STATUSES: [&str; 2] = ["in-progress", "done"];

/// Whether the path families examine a spec at `status`. At any other status —
/// `draft`, `clarified`, `planned`, or a value outside the set — `family`
/// records one `status-gated` skip naming the spec's `spec.md` and examines
/// nothing, so its silence never reads as a family that ran and found nothing.
/// Excluded by construction: it recurs on every such run, so it never
/// restricts decision pruning. A spec with no `status` never reaches here:
/// `read-spec` refuses its frontmatter, and this primitive with it.
fn path_family_examines(
    skipped: &mut Vec<SkippedTarget>,
    family: &str,
    status: &str,
    spec_md: &str,
) -> bool {
    if PATH_FAMILY_STATUSES.contains(&status) {
        return true;
    }
    record_skip(skipped, family, "status-gated", spec_md);
    false
}

/// The repository's own ignore rules, as `git check-ignore` reads them, for
/// the criterion family's `gitignored` skip and `check-orphaned-references`'
/// exemption: a criterion naming local state
/// such as `.ductus/session.toml` resolves in a working checkout and not in a
/// fresh clone, so without the rule one spec's result differs by tree.
///
/// Opened at most once per call, on the first candidate that needs it.
/// Outside a git repository, or when a lookup fails, nothing is ignored and
/// the candidate falls through to the finding, as before the rule existed: an
/// unanswered lookup is not evidence that a path is local state. A rule kept
/// only inside a directory absent from the tree is not seen, which is why the
/// shipped gitignore template lists `/.ductus/results/`.
pub(crate) struct IgnoreRules<'a> {
    repo: &'a Path,
    project: std::cell::OnceCell<Option<ProjectRepository>>,
}

impl<'a> IgnoreRules<'a> {
    pub(crate) fn new(repo: &'a Path) -> Self {
        Self {
            repo,
            project: std::cell::OnceCell::new(),
        }
    }

    /// Whether the ignore rules ignore `rel`, a path from the project root. A
    /// trailing `/` is kept, so a directory-only rule (`/.ductus/bin/`)
    /// matches a directory candidate.
    pub(crate) fn ignores(&self, rel: &str) -> bool {
        let project = self
            .project
            .get_or_init(|| ProjectRepository::discover(self.repo).ok());
        project.as_ref().is_some_and(|project| {
            project
                .repository
                .is_path_ignored(project.to_git(rel))
                .unwrap_or(false)
        })
    }
}

/// Record a skipped target once. The fact is about the target, so the same
/// target reached twice by one family collapses to one entry.
fn record_skip(skipped: &mut Vec<SkippedTarget>, family: &str, reason: &str, path: &str) {
    if skipped
        .iter()
        .any(|s| s.family == family && s.reason == reason && s.path == path)
    {
        return;
    }
    skipped.push(SkippedTarget {
        family: family.into(),
        reason: reason.into(),
        path: path.into(),
    });
}

/// The artifacts this family scans, in a fixed order (spec 045, AC6).
///
/// `review.md` is deliberately absent: a review record is pinned to its
/// `reviewed-against` sha and describes the state at that commit, so its prose
/// is correct as written and would flag systematically.
fn scanned_artifacts(feature_dir: &Path, outward: &super::OutwardLinks) -> Vec<PathBuf> {
    feature_artifacts(feature_dir, outward, &["spec.md", "plan.md", "tasks.md"])
}

/// The distinct sibling-link targets in `block`, in first-appearance order.
fn sibling_targets(block: &MarkdownBlock, from_dir: &Path, feature_dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for line in block.text.lines() {
        for href in link_hrefs(line) {
            if let Some(path) = resolve_sibling(&href, from_dir, feature_dir)
                && !out.contains(&path)
            {
                out.push(path);
            }
        }
    }
    out
}

/// Inline-link hrefs in `line` that sit outside every inline-code span.
fn link_hrefs(line: &str) -> Vec<String> {
    let spans = inline_code_spans(line);
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(rel) = line[from..].find("](") {
        let open = from + rel + 2;
        let Some(close_rel) = line[open..].find(')') else {
            break;
        };
        if !spans.iter().any(|span| span.contains(&open)) {
            out.push(line[open..open + close_rel].to_string());
        }
        from = open + close_rel + 1;
    }
    out
}

/// Resolve a link href against the citing file's directory, keeping it only
/// when it lands inside the feature directory.
///
/// Resolution is **lexical**: a target may legitimately not exist, and
/// `canonicalize` both fails on a missing path and makes the answer depend on
/// symlinks — which would break the repeat-run determinism guarantee.
fn resolve_sibling(href: &str, from_dir: &Path, feature_dir: &Path) -> Option<PathBuf> {
    // A fragment on a sibling target is stripped and the file part used; a
    // bare fragment names no file at all.
    let file_part = href.split('#').next()?.trim();
    if file_part.is_empty() {
        return None;
    }
    // A scheme-bearing target (`https:`, `mailto:`) is not a sibling. Testing
    // before the first `/` keeps a path containing a colon from being mistaken
    // for one.
    let head = file_part.split('/').next().unwrap_or(file_part);
    if head.contains(':') {
        return None;
    }
    let mut resolved = from_dir.to_path_buf();
    for component in Path::new(file_part).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            Component::Normal(part) => resolved.push(part),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    resolved.starts_with(feature_dir).then_some(resolved)
}

/// `true` when any component of `target` at or below `base` is a symbolic
/// link.
///
/// [`resolve_sibling`] resolves lexically and tests containment on the result,
/// which closes the escape a link *target* could attempt — `..` is consumed by
/// `PathBuf::pop`, so `../../../etc/passwd` never passes `starts_with`. What
/// lexical resolution cannot see is a symlink committed **inside** the feature
/// directory (`scenarios/evil.md -> /etc/shadow`): it resolves inside the base
/// and would then be opened.
///
/// Testing for a link rather than canonicalizing is deliberate. Canonicalizing
/// fails on a legitimately-missing target and makes the answer depend on where
/// a link points, which would break the repeat-run determinism AC8 requires.
/// This test depends only on *whether* a component is a link, never on its
/// destination, so a repeat run still yields the same answer.
fn traverses_symlink(target: &Path, base: &Path) -> bool {
    let Ok(rest) = target.strip_prefix(base) else {
        return false;
    };
    let mut probe = base.to_path_buf();
    for component in rest.components() {
        probe.push(component);
        match std::fs::symlink_metadata(&probe) {
            Ok(meta) if meta.file_type().is_symlink() => return true,
            Ok(_) => {}
            // A component that does not exist cannot be a link. The
            // missing-target outcome downstream reports it.
            Err(_) => return false,
        }
    }
    false
}

/// Indices into [`TELLS`] whose tell appears in `text` outside every
/// inline-code span, in `TELLS` order. The code-span exemption is what lets a
/// document *describe* this check without tripping it.
fn fired_tells(text: &str) -> Vec<usize> {
    let mut fired = Vec::new();
    for (idx, (tell, _)) in TELLS.iter().enumerate() {
        if text.lines().any(|line| contains_outside_code(line, tell)) {
            fired.push(idx);
        }
    }
    fired
}

/// `true` when `needle` appears in `line` outside every inline-code span.
/// Matching is ASCII-case-insensitive; `to_ascii_lowercase` preserves byte
/// length, so offsets into the lowered copy still index the original's spans.
fn contains_outside_code(line: &str, needle: &str) -> bool {
    let lowered = line.to_ascii_lowercase();
    if !lowered.contains(needle) {
        return false;
    }
    let spans = inline_code_spans(line);
    let mut from = 0;
    while let Some(rel) = lowered[from..].find(needle) {
        let pos = from + rel;
        if !spans.iter().any(|span| span.contains(&pos)) {
            return true;
        }
        from = pos + 1;
    }
    false
}

/// Read whatever state `target` carries, or the reason it cannot be examined.
fn read_target_state(
    target: &Path,
    scenarios_dir: &Path,
    feature_dir: &Path,
    spec_status: &str,
    spec_questions: usize,
    scenario_questions: &HashMap<&str, usize>,
    readable_scenarios: &HashSet<String>,
) -> std::result::Result<TargetState, &'static str> {
    // Before `is_file`, which follows links: a symlinked sibling is reported
    // as unexaminable rather than read through. See [`traverses_symlink`].
    if traverses_symlink(target, feature_dir) {
        return Err("target-unparseable");
    }
    if !target.is_file() {
        return Err("target-missing");
    }
    if target == feature_dir.join("spec.md") {
        return Ok(TargetState::Spec {
            status: spec_status.to_string(),
            open_questions: spec_questions,
        });
    }
    if target.parent() == Some(scenarios_dir) {
        let slug = target
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default();
        // The question collector tolerates absent or malformed frontmatter and
        // still finds the questions section, so only a file that cannot be read
        // at all is opaque — and that was established in the single up-front
        // pass rather than by re-opening the file here.
        if !readable_scenarios.contains(slug) {
            return Err("target-unparseable");
        }
        return Ok(TargetState::Scenario {
            open_questions: scenario_questions.get(slug).copied().unwrap_or(0),
        });
    }
    Ok(TargetState::Opaque)
}

// --- (g) acceptance-criterion path existence --------------------------------

/// (g) Criterion path existence (advisory) — a filesystem path named in an
/// `in-progress` or `done` spec's acceptance criterion that no longer resolves.
///
/// Scoped to `## Acceptance Criteria` on `in-progress` and `done` specs, and
/// nothing else; at any other status the family records one `status-gated`
/// skip ([`path_family_examines`]). An `in-progress` criterion naming a file
/// the spec has yet to create is a finding until the file lands. An
/// acceptance criterion is a **contract**: naming a path asserts that path is
/// part of the delivered system. Body prose may name a dead path perfectly
/// correctly while describing history — 026's own Behavior section records
/// that spec 043 deleted `framework/workflows/` — so widening this check to
/// whole spec bodies would flag true statements. Body prose is
/// [`check_body_path_existence`]'s, which adds the two discriminators that
/// make a body-wide check safe.
///
/// Reads **only inside** inline code spans, the inverse of
/// [`check_link_adjacent_drift`]'s rule. Paths are backticked by convention,
/// which is exactly the context the tell scan must ignore; one family cannot
/// hold both rules coherently, which is why these are two.
///
/// A criterion only counts as a live assertion when it actually claims the
/// path is *present* — see [`NON_ASSERTION_MARKERS`]. An unresolved path the
/// repository's own ignore rules ignore is recorded `gitignored`, never a
/// finding ([`IgnoreRules`]).
fn check_criterion_path_existence(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    status: &str,
    spec: &read_spec::SpecRead,
    spec_path: &Path,
    repo: &Path,
) {
    let citing = rel_path(spec_path, repo);
    if !path_family_examines(skipped, "criterion-path-existence", status, &citing) {
        return;
    }
    // Read once per feature, not per candidate: the manifest is one file and
    // an empty set (the adopter case) costs a single failed open.
    let ships_elsewhere = adopter_destinations(repo);
    let ignore_rules = IgnoreRules::new(repo);
    for criterion in &spec.acceptance_criteria {
        let asserts = is_live_assertion(&criterion.text);
        for candidate in candidate_paths(&criterion.text) {
            // A criterion that describes a deletion, a rename, an adopter's
            // checkout, or an example is not claiming its paths are present
            // here, so a path that fails to resolve confirms it or is
            // irrelevant to it — never contradicts it. Recorded rather than
            // silently dropped, the same way `root-absent` is.
            if !asserts {
                record_skip(
                    skipped,
                    "criterion-path-existence",
                    "not-a-live-claim",
                    &candidate,
                );
                continue;
            }
            // A trailing slash marks a directory reference; either kind of
            // entry satisfies the criterion.
            // Resolved lexically before any probe: a candidate whose `..`
            // leaves the project, or whose path runs through a link that
            // does (below), is never stat'd (`BE-INPUT-004`), only
            // recorded as `outside-project`, a gap in what the run could see:
            // `root-absent` says a top-level segment is missing here, which a
            // suspect citation is not.
            let Some(trimmed) = lexical_in_project(candidate.trim_end_matches('/'), repo, repo)
            else {
                record_skip(
                    skipped,
                    "criterion-path-existence",
                    OUTSIDE_PROJECT,
                    &candidate,
                );
                continue;
            };
            let trimmed = trimmed.as_str();
            // A symbolic link on the way that resolves outside the project is
            // never followed: `exists()` would stat the file it leads to
            // (`BE-INPUT-004`).
            if leaves_project_by_link(repo, trimmed) {
                record_skip(
                    skipped,
                    "criterion-path-existence",
                    OUTSIDE_PROJECT,
                    &candidate,
                );
                continue;
            }
            if repo.join(trimmed).exists() {
                continue;
            }
            // When the candidate's own top-level segment is absent, this repo
            // has nothing to say about the path — a framework repo's criteria
            // legitimately name paths that live in an *adopter's* checkout,
            // under a top-level directory this repo lacks, and calling those
            // drifted would be asserting a defect from an absence of evidence.
            // Recorded rather than exempted, so the report says what went
            // unexamined instead of quietly reading as clean. In an adopter
            // repo the root does exist, so real drift beneath it is still
            // caught — the rule self-corrects where it matters.
            let root = trimmed.split('/').next().unwrap_or(trimmed);
            if !repo.join(root).exists() {
                record_skip(
                    skipped,
                    "criterion-path-existence",
                    "root-absent",
                    &candidate,
                );
                continue;
            }
            // The path resolves in the repo this criterion is *about*, which
            // is not this one: it is a destination this repo declares it
            // ships into an adopter's checkout. `root-absent` above cannot
            // catch these — their top-level segments (`specs`, `.ductus`,
            // `.githooks`) all exist here — so without this arm a framework
            // repo reports a defect for every file it correctly delivers
            // elsewhere. Recorded, never dropped: the report still says the
            // path went unexamined and why.
            if ships_to_adopter(&ships_elsewhere, trimmed) {
                record_skip(
                    skipped,
                    "criterion-path-existence",
                    "ships-to-adopter",
                    &candidate,
                );
                continue;
            }
            // Local state the repository's own ignore rules keep out of every
            // clone — a session file, a runtime pointer — resolves in a working
            // checkout and not in a fresh one, so its absence here says which
            // tree this is, not whether the criterion holds.
            if ignore_rules.ignores(&candidate) {
                record_skip(
                    skipped,
                    "criterion-path-existence",
                    "gitignored",
                    &candidate,
                );
                continue;
            }
            findings.push(ArtifactFinding {
                family: "criterion-path-existence".into(),
                severity: AnalyzeSeverity::Advisory,
                message: format!(
                    "acceptance criterion names `{candidate}`, which no longer resolves: \
                     \"{}\"",
                    criterion.text
                ),
                path: citing.clone(),
            });
        }
    }
}

/// Phrases that make a criterion something other than a live claim that its
/// paths are present. Closed and framework-fixed, for the same reason the
/// open-state tell list is: the promotion criterion counts findings across a
/// repo, so a per-project list would make that threshold measure
/// configuration rather than drift.
///
/// This is the tell scan's co-occurrence design inverted. There, a phrase
/// asserting an open state is contradicted by a target that is closed. Here, a
/// phrase asserting *absence* — or scoping the path to somewhere other than
/// this repo — is **confirmed** by a path that does not resolve, so the finding
/// would be exactly backwards. Five groups, each earned against real criteria
/// in this repo's `done` specs:
///
/// - **deletion / retirement** — `framework/commands/capture.md is deleted` is
///   satisfied *because* the path is gone;
/// - **rename** — `framework/rules/configuration.md is renamed to …-cross.md`
///   names the old path deliberately, as does the parenthetical history form
///   `(was `.claude/gov-session.json` pre-0.10.0)`;
/// - **migration subject** — `whose target paths cover …` names paths a
///   migration exists to remove, i.e. manifest data rather than a delivery
///   claim;
/// - **adopter scope** — `writes it to specs/rules/security-backend.md in the
///   project` describes a scaffolded checkout, not this one;
/// - **hedge / example** — `(e.g., docs/rules/internal-api.md)` and
///   `scripts/lint-ductus-toml.sh (if it exists)` claim nothing at all.
///
/// The whole criterion is exempted, not just the matched path: these phrases
/// describe a *transition*, and a criterion about a transition names its
/// endpoints together. Erring toward silence matches how the rest of this
/// family already errs (code-spans only, `root-absent`). The groups are five,
/// not four, since the migration-subject group was added.
///
/// A sixth group exists and is deliberately **not** in this list: a criterion
/// asserting a path was *never created*. Its negator and its verb are split by
/// the noun between them, so no fixed phrase spans the construction, and the
/// phrase that would (`was created`) exempts positive delivery claims too.
/// [`asserts_negated_creation`] carries it as a clause-scoped predicate
/// instead — same inversion, one tense earlier.
const NON_ASSERTION_MARKERS: [&str; 15] = [
    // `deleted` subsumes the former `is deleted` / `are deleted` pair. The
    // narrower forms missed the past-tense-agent phrasing a criterion reaches
    // for when it names the commit that did the deleting — 045's own AC18,
    // `… after `531e3ea` deleted both`, is the case that earned the widening.
    // A criterion carrying the word at all is describing a removal, which is
    // the group's whole premise.
    "deleted",
    "does not exist",
    // Subsumes `no longer exists` and catches the plural — 021's pointer,
    // `AC7's CI workflow … and two of the three generators it named … no
    // longer exist`, is the case that earned the widening.
    "no longer exist",
    "is removed",
    "are removed",
    "since retired",
    "is renamed to",
    "are renamed to",
    "renamed from",
    // The parenthetical-history form of a rename: `… for session state (was
    // `.claude/gov-session.json` pre-0.10.0)`. The old path is named to date
    // the change, never to claim it is still there. The opening paren keeps
    // this from matching an ordinary past-tense `was`.
    "(was ",
    // A path named as the *subject of a migration record* — `whose target
    // paths cover … `framework/workflows/`` — is data inside a manifest
    // describing what to remove, not a claim that the path is delivered.
    "target paths",
    // The same subject in the TOML key's own spelling: a plan describing a
    // migration entry names its `target_paths` (042's and 043's plans).
    "target_paths",
    "in the project",
    "if it exists",
    "e.g.",
];

/// Repo-relative destinations this repo declares it scaffolds into an
/// adopter's checkout, derived from `framework/bootstrap/ductus.md` — the
/// canonical registry of what lands where, per the constitution's
/// canonical-sources map. Two arms, read independently: the **Shared Files**
/// manifest tables ([`manifest_destinations`]) and each registered agent's
/// scaffold paths ([`agent_scaffold_destinations`]).
///
/// Empty when that file is absent, which is the discriminator: an adopter
/// checkout has no `framework/bootstrap/` (it receives the installed command,
/// not the framework source), so the suppression below simply never engages
/// there. That is the correct shape rather than a limitation — in an adopter
/// these destinations *do* resolve, so they produce no finding to suppress.
///
/// Derivation failure yields an empty set, which fails toward **reporting**:
/// a broken parse means findings are emitted, never silently swallowed.
/// Family 18 of `/{project}:audit` guards the inverse direction for the marker
/// list; here the safe default is built into the return value.
pub(crate) fn adopter_destinations(repo: &Path) -> BTreeSet<String> {
    // A manifest that is, or lies under, a link leaving the project is not
    // read: the empty set is the adopter's answer too, and only ever adds
    // findings (`BE-INPUT-004`).
    let manifest = "framework/bootstrap/ductus.md";
    if super::leaves_project(repo, manifest) {
        return BTreeSet::new();
    }
    let Ok(text) = std::fs::read_to_string(repo.join(manifest)) else {
        return BTreeSet::new();
    };
    let mut out = manifest_destinations(&text);
    out.extend(agent_scaffold_destinations(&text));
    out
}

/// The **Shared Files** arm of [`adopter_destinations`]: the destination
/// column of every table row whose cell is exactly one backticked span.
fn manifest_destinations(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        if !line.starts_with('|') {
            continue;
        }
        let cols: Vec<&str> = line.trim().trim_matches('|').split('|').collect();
        if cols.len() < 2 {
            continue;
        }
        let cell = cols[1].trim();
        // Exactly one backticked span, nothing else — skips header rows
        // (`Destination Path`), separator rows, and prose cells.
        let Some(inner) = cell.strip_prefix('`').and_then(|c| c.strip_suffix('`')) else {
            continue;
        };
        if !inner.is_empty() && !inner.contains('`') {
            out.insert(inner.to_string());
        }
    }
    out
}

/// The §Derived values rows whose per-layout formula names a file `/ductus`
/// scaffolds into an agent's config directory, compared with the row label's
/// backticks dropped and case folded.
const SCAFFOLD_ROWS: [&str; 2] = ["ductus install path", "settings file"];

/// The **registry** arm of [`adopter_destinations`] (spec 067 scenario
/// `per-agent-scaffold-paths-ship-to-adopter`). A per-agent scaffold path is
/// not a Shared Files row: it is the agent's `config_dir` substituted into a
/// layout-derived formula, which the manifest carries only as an inert
/// placeholder. So for every `## Agent Registry` row this substitutes the
/// row's `config_dir` into the §Derived values `ductus` install path and
/// Settings file formulas for its `layout`, and takes its §MCP registration
/// target.
///
/// Every registered agent contributes, not only the ones dogfooded here — the
/// set describes what this repo ships, not what it happens to materialize. A
/// cell is read for its first backticked span, so a trailing note beside the
/// path (`{config_dir}/settings.json` (no permission-gating surface)) does not
/// drop the row. A result still carrying a placeholder is left out. Each table is
/// read on its own: one that is missing contributes nothing, which fails
/// toward reporting and never empties the Shared Files arm.
fn agent_scaffold_destinations(text: &str) -> BTreeSet<String> {
    let mut formulas: HashMap<&str, Vec<&str>> = HashMap::new();
    for table in tables_under(text, "Derived values") {
        let Some((header, rows)) = table.split_first() else {
            continue;
        };
        for row in rows {
            let label = row.first().map(|cell| cell.replace('`', "").to_lowercase());
            if !label.is_some_and(|l| SCAFFOLD_ROWS.contains(&l.trim())) {
                continue;
            }
            for (layout, cell) in header.iter().zip(row).skip(1) {
                if let (Some(layout), Some(formula)) = (first_span(layout), first_span(cell)) {
                    formulas.entry(layout).or_default().push(formula);
                }
            }
        }
    }

    let mut mcp_targets: HashMap<&str, &str> = HashMap::new();
    for table in tables_under(text, "MCP registration (per-agent)") {
        let Some((header, rows)) = table.split_first() else {
            continue;
        };
        let (Some(k), Some(t)) = (column(header, "key"), column(header, "mcp target")) else {
            continue;
        };
        for row in rows {
            let span = |i: usize| row.get(i).and_then(|cell| first_span(cell));
            if let (Some(key), Some(target)) = (span(k), span(t)) {
                mcp_targets.insert(key, target);
            }
        }
    }

    let mut out = BTreeSet::new();
    for table in tables_under(text, "Agent Registry") {
        let Some((header, rows)) = table.split_first() else {
            continue;
        };
        let (Some(k), Some(c), Some(l)) = (
            column(header, "key"),
            column(header, "config_dir"),
            column(header, "layout"),
        ) else {
            continue;
        };
        for row in rows {
            let span = |i: usize| row.get(i).and_then(|cell| first_span(cell));
            let (Some(key), Some(config_dir), Some(layout)) = (span(k), span(c), span(l)) else {
                continue;
            };
            let derived = formulas.get(layout).into_iter().flatten().copied();
            for formula in derived.chain(mcp_targets.get(key).copied()) {
                let path = formula.replace("{config_dir}", config_dir);
                if !path.contains(['{', '}', '<', '>']) {
                    out.insert(path);
                }
            }
        }
    }
    out
}

/// The tables in the section `heading` names, each as rows of cells, header
/// first, separator rows dropped. The section is located by the shared
/// [`section_line_indices`], so it spans its subsections and a table quoted
/// inside a fenced block or an HTML comment is never read as the registry.
/// A table ends at the first line that is not one of its rows. A heading that
/// does not occur yields none.
pub(crate) fn tables_under<'a>(text: &'a str, heading: &str) -> Vec<Vec<Vec<&'a str>>> {
    let lines: Vec<&'a str> = text.lines().collect();
    let mut tables: Vec<Vec<Vec<&'a str>>> = Vec::new();
    let mut last_row: Option<usize> = None;
    for idx in section_line_indices(&lines, heading) {
        let line = lines[idx].trim();
        if !line.starts_with('|') {
            continue;
        }
        let continues = last_row.is_some_and(|prev| prev + 1 == idx);
        last_row = Some(idx);
        let cells: Vec<&str> = line.trim_matches('|').split('|').collect();
        if cells
            .iter()
            .all(|cell| cell.trim().chars().all(|ch| matches!(ch, '-' | ':')))
        {
            continue;
        }
        if !continues {
            tables.push(Vec::new());
        }
        if let Some(table) = tables.last_mut() {
            table.push(cells);
        }
    }
    tables
}

/// The index of the header cell naming `name`, backticks dropped, case folded.
fn column(header: &[&str], name: &str) -> Option<usize> {
    header
        .iter()
        .position(|cell| cell.replace('`', "").trim().eq_ignore_ascii_case(name))
}

/// The content of the first inline-code span in `cell`, when it has one.
pub(crate) fn first_span(cell: &str) -> Option<&str> {
    let range = inline_code_spans(cell).into_iter().next()?;
    Some(cell[range].trim()).filter(|span| !span.is_empty())
}

/// `true` when `candidate` is one of the adopter destinations, or is a
/// directory containing one. The directory case is what lets a criterion name
/// `specs/templates/` and match the six per-file template rows beneath it.
///
/// The candidate is trailing-slash-normalized before the directory test. A
/// candidate already written with the slash — which is how a criterion or an
/// `AGENTS.md` line usually spells a directory, and exactly the spelling this
/// doc comment's own example uses — otherwise built the prefix
/// `specs/templates//` and matched nothing, so a reference to a shipped
/// directory escaped the exclusion and was reported as local breakage.
/// `is_path_like` trims the same way one file over; this is the second half of
/// that normalization.
pub(crate) fn ships_to_adopter(destinations: &BTreeSet<String>, candidate: &str) -> bool {
    let candidate = candidate.trim_end_matches('/');
    if destinations.contains(candidate) {
        return true;
    }
    let prefix = format!("{candidate}/");
    destinations.iter().any(|d| d.starts_with(&prefix))
}

/// The clause-scoped vocabulary behind [`asserts_negated_creation`]. Both
/// lists are closed, matched as whole words, and framework-fixed for the same
/// reason [`NON_ASSERTION_MARKERS`] is: a per-project vocabulary would make
/// the family's promotion threshold measure configuration rather than drift.
const CREATION_NEGATORS: [&str; 4] = ["no", "not", "never", "without"];
/// Companion of [`CREATION_NEGATORS`]; see [`asserts_negated_creation`].
const CREATION_VERBS: [&str; 3] = ["created", "added", "introduced"];

/// `true` when the criterion asserts a path was **never brought into
/// existence** — the deletion group's inversion, one tense earlier. Such a
/// criterion is *satisfied* by its path failing to resolve, exactly as
/// `X is deleted` is, so flagging it is equally backwards.
///
/// This is a predicate rather than a sixth entry in [`NON_ASSERTION_MARKERS`],
/// and the reason is the construction rather than the vocabulary. The negator
/// is separated from the verb by the noun it negates — ``no nested
/// `server/.git/` repository was created`` — so no fixed phrase spans them,
/// while the phrase that *would* match every such criterion (`was created`)
/// exempts positive delivery claims too and blinds the family. That is
/// strictly worse than the false positive it fixes.
///
/// Three rules keep the predicate from collapsing into that phrase:
///
/// - **Clause-scoped.** A bare `no` elsewhere in the criterion must not exempt
///   a creation claim in another clause — ``…`scripts/gen-spec-deps.sh` was
///   added by this spec; no further generators are needed`` is a live claim
///   about a path that must still resolve.
/// - **Word-matched.** `not` hides as a substring inside `cannot` and `note`,
///   `no` inside `nano`; the negator has to be the whole word. An identifier is
///   one word — `_` joins, so `introduced_in` is not the verb `introduced`.
/// - **Ordered.** The negator must precede the verb. English negates a verb
///   from in front of it (`no X was created`, `was never added`, `without a
///   lock file being created`), so a negator *after* the verb belongs to
///   something else: ``was created and not modified since`` is a delivery
///   claim carrying a trailing qualifier.
fn asserts_negated_creation(lowered: &str) -> bool {
    clauses(lowered).any(|clause| {
        let mut negated = false;
        for word in clause.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if CREATION_NEGATORS.contains(&word) {
                negated = true;
            } else if negated && CREATION_VERBS.contains(&word) {
                return true;
            }
        }
        false
    })
}

/// A criterion's clauses: split on `;`, `,`, and a sentence-ending `. `.
///
/// The period test is **a period followed by a space**, never the bare
/// character, and that is what makes clause splitting usable in a family whose
/// whole subject is paths. A bare `.` splitter cuts `server/.git/` and
/// `master.key` in half, stranding a negator in one fragment and its verb in
/// the next — which is exactly how the first draft of this predicate failed to
/// exempt the criterion it was written for. A criterion-final period needs no
/// split, and `e.g.` never reaches here: it is a marker, so the criterion is
/// already exempt.
///
/// Over-splitting errs toward *flagging* — a negated-creation clause
/// interrupted by a comma (`no repository, nor its index, was created`) stays
/// a finding. That is the safe direction for a predicate whose failure mode is
/// blinding the family, and it is the one place this family deliberately does
/// not err toward silence.
fn clauses(text: &str) -> impl Iterator<Item = &str> {
    text.split([';', ',']).flat_map(|part| part.split(". "))
}

/// `true` when the criterion claims its paths are present — i.e. it carries
/// none of [`NON_ASSERTION_MARKERS`] and does not assert that a path was never
/// created. Marker matching is ASCII-case-insensitive over the whole
/// criterion, code spans included: a marker is prose, and a criterion that
/// carries one anywhere is describing a transition throughout.
/// [`asserts_negated_creation`] is the one clause-scoped half, for the reason
/// its own docs give.
fn is_live_assertion(text: &str) -> bool {
    let lowered = text.to_ascii_lowercase();
    !NON_ASSERTION_MARKERS
        .iter()
        .any(|marker| lowered.contains(marker))
        && !asserts_negated_creation(&lowered)
}

/// Candidate filesystem paths named inside `text`'s inline code spans, in
/// first-appearance order. `derive-routing-candidates`' path-claim source reads
/// the paths a description names through it, so a path is one by the same
/// grammar wherever the framework reads one from prose.
pub(crate) fn candidate_paths(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        for span in inline_code_spans(line) {
            let content = normalize_candidate(line[span].trim());
            if is_path_like(content) && !out.iter().any(|seen| seen == content) {
                out.push(content.to_string());
            }
        }
    }
    out
}

/// Strip the quoting a criterion may wrap a path in, and a leading `./` that
/// names the same file as the bare form.
fn normalize_candidate(content: &str) -> &str {
    let unquoted = content
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .or_else(|| {
            content
                .strip_prefix('\'')
                .and_then(|rest| rest.strip_suffix('\''))
        })
        .unwrap_or(content);
    unquoted.strip_prefix("./").unwrap_or(unquoted)
}

/// The acceptance-criterion path grammar (spec 045 data-model).
///
/// Every exclusion earns its place against real criteria text in this repo:
/// `:` rejects URLs, `path:line` citations, and every slash-command
/// reference; the braces reject placeholders; the bracket and star forms
/// reject globs; a leading `-` rejects flags; a leading `/` rejects an
/// absolute path, since the check makes claims about this repository only.
///
/// The separator must be **internal**: a token whose only `/` is its last
/// character is a bare directory *name* used conceptually — "the feature's
/// `scenarios/` directory" — not a path to resolve against the repo root.
/// Two further rejections, both for tokens that are *written* as paths but
/// name no file: a non-ASCII character, which in practice is the `…` of an
/// elided path (`scripts/…`); and the framework's own spec-number placeholder
/// `NNN` (`specs/NNN-feature/review.md`), the unbraced sibling of the `{…}`
/// forms already excluded.
fn is_path_like(content: &str) -> bool {
    const REJECTED: [char; 11] = ['{', '}', '*', '?', '[', ']', '<', '>', '$', '|', ':'];
    content.trim_end_matches('/').contains('/')
        && !content.starts_with('-')
        && !content.starts_with('/')
        && !content.contains("NNN")
        && content.is_ascii()
        && !content.chars().any(char::is_whitespace)
        && !content.chars().any(|c| REJECTED.contains(&c))
}

// --- (i) body path existence -----------------------------------------------

/// The skip reason of a path-family candidate whose lexical resolution leaves
/// the project. In the *could not be read* class, not the excluded-by-
/// construction one `root-absent` sits in (`framework/reference/analyze.md`,
/// Unexamined targets).
const OUTSIDE_PROJECT: &str = "outside-project";

/// The family a skipped link that leaves the project is recorded under: the
/// link guard is no check of its own, so it emits no finding, only skips.
const OUTWARD_LINK_FAMILY: &str = "outward-link";

/// The family name [`check_body_path_existence`] reports and skips under.
const BODY_PATH_FAMILY: &str = "body-path-existence";

/// Phrases that mark a body line as describing a transition rather than
/// claiming a path is present, beyond [`NON_ASSERTION_MARKERS`].
///
/// Body prose states transitions in forms acceptance criteria do not use: an
/// imperative (Delete, Remove), an Affected Files row whose action cell is
/// Delete, and the rename notation, an arrow between two code spans.
/// Each entry was measured on its own against the done specs and kept only
/// when every line it exempted was a transition statement (spec 067 scenario
/// `body-path-existence-family`). Bare `→` was not: it exempts any line that
/// carries a pipeline diagram, hiding a stale path beside it, so only the arrow
/// between two code spans is a marker. Body-only, so the criterion family's
/// list and its documented groups are unchanged.
const BODY_TRANSITION_MARKERS: [&str; 7] = [
    "delete",
    "remove",
    "retire",
    "replaced",
    "superseded",
    "rename to",
    "` → `",
];

/// One unresolved candidate waiting on the history walk.
struct BodyCandidate {
    /// The citing artifact, repo-relative.
    citing: String,
    /// The path as written, which the finding and any skip name.
    candidate: String,
    /// The path resolved against the project root, which history is asked about.
    resolved: String,
    /// The line it was read from, quoted in the finding.
    line: String,
}

/// (i) Body path existence (advisory) — a path named in an `in-progress` or
/// `done` spec's body, plan, data model or scenarios that existed in this
/// repository and no longer resolves (spec 067 scenarios
/// `body-path-existence-family` and `status-gated-families-are-not-silent`).
/// At any other status the family records one `status-gated` skip
/// ([`path_family_examines`]). A path an `in-progress` spec has yet to create
/// is no finding: no revision held it, so it is `never-existed`.
///
/// [`check_criterion_path_existence`] stops at acceptance criteria because
/// body prose may name a dead path correctly while describing history. Two
/// discriminators make the rest of the spec checkable without flagging those
/// true statements:
///
/// - **History.** A path no revision ever held — an example, a hypothetical, a
///   rejected alternative that was never built — is a name, not a file, and is
///   recorded `never-existed`. Only a path that existed and is gone is a
///   finding. One walk from HEAD per call answers every candidate at once.
/// - **Line-scoped markers.** A line carrying a criterion marker, a
///   [`BODY_TRANSITION_MARKERS`] entry or a negated-creation clause describes
///   a transition, and its paths are recorded `not-a-live-claim`. Lines are
///   logical ([`logical_lines`]): a paragraph, a list item, a blockquote
///   paragraph, a table row or a heading, its hard wraps joined, so an
///   Affected Files row with a `Delete` action exempts itself and a wrapped
///   sentence keeps its marker.
///
/// The acceptance criteria are skipped (the criterion family owns them), as are
/// fenced blocks and HTML comments. Candidates follow the criterion grammar,
/// with a `#fragment` stripped; one starting `../` resolves from the citing
/// file's directory, and one that climbs out of the project, lexically or through a
/// symbolic link, is recorded `outside-project`. A
/// history that cannot be consulted fails safe, as `scenario-consistency`
/// does: each remaining candidate is recorded `no-readable-state` and nothing
/// is flagged.
fn check_body_path_existence(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    status: &str,
    feature_dir: &Path,
    repo: &Path,
    outward: &super::OutwardLinks,
) {
    let spec_md = rel_path(&feature_dir.join("spec.md"), repo);
    if !path_family_examines(skipped, BODY_PATH_FAMILY, status, &spec_md) {
        return;
    }
    let ships_elsewhere = adopter_destinations(repo);
    let mut pending: Vec<BodyCandidate> = Vec::new();
    for artifact in body_artifacts(feature_dir, outward) {
        let citing = rel_path(&artifact, repo);
        let Ok(text) = read_text(&artifact) else {
            record_unreadable_artifact(findings, skipped, BODY_PATH_FAMILY, status, citing);
            continue;
        };
        let from_dir = artifact.parent().unwrap_or(feature_dir);
        let is_spec = artifact.file_name().is_some_and(|name| name == "spec.md");
        let mut in_criteria = false;
        for line in logical_lines(&text) {
            let line = line.as_str();
            if let Some((level, heading)) = parse_atx_heading(line)
                && level <= 2
            {
                in_criteria = is_spec && level == 2 && heading.trim() == "Acceptance Criteria";
            }
            if in_criteria {
                continue;
            }
            let lowered = line.to_ascii_lowercase();
            let asserts = is_live_assertion(line)
                && !BODY_TRANSITION_MARKERS
                    .iter()
                    .any(|marker| lowered.contains(marker));
            for candidate in candidate_paths(line) {
                let Some(resolved) = resolve_body_path(&candidate, from_dir, repo) else {
                    record_skip(skipped, BODY_PATH_FAMILY, OUTSIDE_PROJECT, &candidate);
                    continue;
                };
                if leaves_project_by_link(repo, &resolved) {
                    record_skip(skipped, BODY_PATH_FAMILY, OUTSIDE_PROJECT, &candidate);
                    continue;
                }
                if resolved.is_empty() || repo.join(&resolved).exists() {
                    continue;
                }
                let root = resolved.split('/').next().unwrap_or(&resolved);
                let reason = if !repo.join(root).exists() {
                    Some("root-absent")
                } else if ships_to_adopter(&ships_elsewhere, &resolved) {
                    Some("ships-to-adopter")
                } else if !asserts {
                    Some("not-a-live-claim")
                } else {
                    None
                };
                if let Some(reason) = reason {
                    record_skip(skipped, BODY_PATH_FAMILY, reason, &candidate);
                    continue;
                }
                pending.push(BodyCandidate {
                    citing: citing.clone(),
                    candidate,
                    resolved,
                    line: line.trim().to_string(),
                });
            }
        }
    }
    if pending.is_empty() {
        return;
    }
    let wanted: BTreeSet<String> = pending.iter().map(|c| c.resolved.clone()).collect();
    let Some(existed) = paths_in_history(repo, &wanted) else {
        for c in &pending {
            record_skip(skipped, BODY_PATH_FAMILY, "no-readable-state", &c.candidate);
        }
        return;
    };
    for c in pending {
        if !existed.contains(&c.resolved) {
            record_skip(skipped, BODY_PATH_FAMILY, "never-existed", &c.candidate);
            continue;
        }
        findings.push(ArtifactFinding {
            family: BODY_PATH_FAMILY.into(),
            severity: AnalyzeSeverity::Advisory,
            message: format!(
                "names `{}`, which existed in this repository and no longer resolves: \"{}\"",
                c.candidate, c.line
            ),
            path: c.citing,
        });
    }
}

/// `text` as the body family reads it: one logical line per markdown block —
/// paragraph, list item, table row, blockquote paragraph or heading, the split
/// [`split_blocks_reading`] makes with quotes and headings kept — its hard
/// wraps joined by a space and a quote's `>` markers removed.
///
/// The body family's markers and code spans are read per logical line, not per
/// physical one. A hard-wrapped sentence puts its marker on one physical line
/// and its path on the next, and a double-backtick span quoting an example can
/// open on one line and close on the next; read physically, the first escapes
/// its exemption and the second is misparsed into a candidate.
fn logical_lines(text: &str) -> Vec<String> {
    let reading = BlockReading {
        quotes: true,
        headings: true,
    };
    split_blocks_reading(text, reading)
        .into_iter()
        .map(|block| {
            block
                .text
                .lines()
                .map(unquote)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

/// The artifacts [`check_body_path_existence`] reads, in a fixed order:
/// `spec.md`, `plan.md` and `data-model.md` when present, then each scenario
/// in the shared scenario order.
fn body_artifacts(feature_dir: &Path, outward: &super::OutwardLinks) -> Vec<PathBuf> {
    feature_artifacts(
        feature_dir,
        outward,
        &["spec.md", "plan.md", "data-model.md"],
    )
}

/// The `names` under `feature_dir` that are present, in the order given, then
/// each scenario in the shared scenario order, then each entry the listing
/// could not offer ([`scenario_artifact_paths`]), leaving out each one reached
/// through a link that leaves the project. A name is kept when it exists as
/// any entry, a dangling link included, so the family's read of one that is no
/// readable file fails and records it as unreadable rather than dropping it
/// unseen (`QUAL-CLAIM-001`).
fn feature_artifacts(
    feature_dir: &Path,
    outward: &super::OutwardLinks,
    names: &[&str],
) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = names
        .iter()
        .map(|name| feature_dir.join(name))
        .filter(|path| !outward.covers(path) && path.symlink_metadata().is_ok())
        .collect();
    out.extend(scenario_artifact_paths(
        &feature_dir.join("scenarios"),
        outward,
    ));
    out
}

/// The family name [`check_line_number_citations`] reports under.
const LINE_CITATION_FAMILY: &str = "line-number-citations";

/// (j) Line-number citations (blocking) — a citation of a path by line number
/// in a spec's `spec.md`, `plan.md`, `tasks.md`, `data-model.md`,
/// `research.md` or a scenario, which 050's AC24 forbids since the line drifts
/// as the code moves (067 AC5). What a citation is, is `line_citations`',
/// the definition 066's mechanical-edit rule reads too, so removing a
/// citation this flags is a mechanical edit.
///
/// Every status is examined, a `draft` spec's citation being as wrong as a
/// `done` one's, and nothing is grandfathered, so no history is read. A line
/// inside a fenced block and a blockquote line are skipped; an HTML comment is
/// read. An artifact that cannot be read is recorded as the other families
/// record one.
fn check_line_number_citations(
    findings: &mut Vec<ArtifactFinding>,
    skipped: &mut Vec<SkippedTarget>,
    status: &str,
    feature_dir: &Path,
    repo: &Path,
    outward: &super::OutwardLinks,
) {
    for artifact in citation_artifacts(feature_dir, outward) {
        let citing = rel_path(&artifact, repo);
        let Ok(text) = read_text(&artifact) else {
            record_unreadable_artifact(findings, skipped, LINE_CITATION_FAMILY, status, citing);
            continue;
        };
        let mut scanner = super::SkipScanner::default();
        for (index, line) in text.lines().enumerate() {
            if (scanner.skip(line) && scanner.in_fence()) || line.trim_start().starts_with('>') {
                continue;
            }
            let cited = line_citations::find(line)
                .into_iter()
                .map(|citation| citation.path_start..citation.suffix.end)
                .chain(line_citations::find_set_apart(line));
            for span in cited {
                // Only the set-apart colon form begins with `:`, and it cannot be told
                // from a port in a span of its own (spec 067 scenario
                // `a-bare-port-span-names-its-remedy`).
                let port_hint = if line[span.clone()].starts_with(':') {
                    " (a bare `:N` code span is read as a line number; write a port with its host, as `localhost:8080`)"
                } else {
                    ""
                };
                findings.push(ArtifactFinding {
                    family: LINE_CITATION_FAMILY.into(),
                    severity: AnalyzeSeverity::Blocking,
                    message: format!(
                        "line {}: `{}` cites a line by number, which drifts as the code moves; name the symbol, test, heading or a quoted phrase it points at instead (§grounding){port_hint}",
                        index + 1,
                        &line[span]
                    ),
                    path: citing.clone(),
                });
            }
        }
    }
}

/// The artifacts [`check_line_number_citations`] reads, in a fixed order:
/// `spec.md`, `plan.md`, `tasks.md`, `data-model.md` and `research.md` when
/// present, then each scenario in the shared scenario order. The run records
/// `review.md` and `analysis.md` are not among them.
fn citation_artifacts(feature_dir: &Path, outward: &super::OutwardLinks) -> Vec<PathBuf> {
    feature_artifacts(
        feature_dir,
        outward,
        &[
            "spec.md",
            "plan.md",
            "tasks.md",
            "data-model.md",
            "research.md",
        ],
    )
}

/// `path` resolved lexically against `base`, as a project-relative string, or
/// `None` when the resolution leaves `repo` (or `path` is rooted). Lexical, as
/// [`resolve_sibling`] is: nothing is stat'd, so a path naming a file outside
/// the project is never probed (`BE-INPUT-004`).
fn lexical_in_project(path: &str, base: &Path, repo: &Path) -> Option<String> {
    let mut resolved = base.to_path_buf();
    for component in Path::new(path).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            Component::Normal(part) => resolved.push(part),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    let rel = resolved.strip_prefix(repo).ok()?;
    Some(rel.to_string_lossy().replace('\\', "/"))
}

/// Whether `rel`, a project-relative path [`lexical_in_project`] resolved,
/// passes through a symbolic link that resolves outside the project: the
/// half of `BE-INPUT-004` a lexical test cannot do, and the same notion of
/// outward as the sibling-link family's ([`super::OutwardLinks`]), judged by
/// the shared link check. A project root that cannot be resolved counts as
/// leaving, since nothing under it can be judged, so the candidate is
/// recorded `outside-project` rather than probed.
fn leaves_project_by_link(repo: &Path, rel: &str) -> bool {
    super::canonical_base(repo)
        .and_then(|canonical| super::check_links_on(repo, &canonical, rel))
        .is_err()
}

/// A candidate's project-relative path, its `#fragment` stripped and any
/// trailing slash dropped. A candidate starting `../` (or naming `..`) resolves
/// from `from_dir`, any other, an elided `.../x` and `..hidden/x` included,
/// from the project root; either way the resolution is lexical.
/// `None` when it leaves the project lexically, which the caller records as an
/// `outside-project` skip (a link out is judged separately,
/// [`leaves_project_by_link`]).
fn resolve_body_path(candidate: &str, from_dir: &Path, repo: &Path) -> Option<String> {
    let file_part = candidate.split('#').next()?.trim_end_matches('/');
    let base = if file_part == ".." || file_part.starts_with("../") {
        from_dir
    } else {
        repo
    };
    lexical_in_project(file_part, base, repo)
}

/// Which of `wanted` (project-relative) any revision from HEAD held, as a file
/// or a directory. `None` when the history cannot be consulted in full — no
/// repository, a shallow clone, an unreadable revision — which the caller
/// treats as unknown, never as absent. Stops once every path is found.
fn paths_in_history(repo: &Path, wanted: &BTreeSet<String>) -> Option<BTreeSet<String>> {
    let project = ProjectRepository::discover(repo).ok()?;
    let repository = &project.repository;
    if repository.is_shallow() {
        return None;
    }
    let git_paths: Vec<(&String, String)> = wanted.iter().map(|p| (p, project.to_git(p))).collect();
    let mut walk = repository.revwalk().ok()?;
    walk.push_head().ok()?;
    let mut found: BTreeSet<String> = BTreeSet::new();
    for oid in walk {
        if found.len() == wanted.len() {
            break;
        }
        let tree = repository.find_commit(oid.ok()?).ok()?.tree().ok()?;
        for (path, git_path) in &git_paths {
            if !found.contains(*path) && tree.get_path(Path::new(git_path)).is_ok() {
                found.insert((*path).clone());
            }
        }
    }
    Some(found)
}

// --- (h) acceptance-criterion labels ----------------------------------------

/// (h) Criterion labels (advisory) — the enforcement half of the `AC{n}`
/// labelling pass (spec 013). Assignment belongs to `label-criteria`;
/// enforcement has to live here because a criterion typed by hand in an
/// editor never touches a primitive. Three invariants, each checkable from
/// the artifact alone with no git history read:
///
/// - **A duplicate `AC{n}` within one spec.** Ambiguous, so it is a defect
///   the audit reports rather than a state a tool resolves by picking the
///   first match.
/// - **A counter that no longer exceeds the body.** `next-criterion` is
///   what makes a retired label unreissuable, so one that has fallen to or
///   below the highest label present means the next assignment hands a
///   *live* label to a second requirement. A value that is not a positive
///   integer is reported the same way and never repaired: a corrupted
///   counter may mean a label was already reissued, and repairing it in
///   place would hide that.
/// - **An unlabelled criterion in a spec that has been labelled.** The gate
///   is the counter's presence, not a grandfather date — 013 defines an
///   absent `next-criterion` as "no labels assigned yet" rather than a
///   defect, and rejects per-spec exemption state outright. The corpus
///   backfill is what makes the check universal: once every spec carries a
///   counter, an unlabelled criterion means a hand edit the pre-commit hook
///   never saw.
///
/// Runs at every status. A label is an identifier rather than a contract
/// about the delivered system, so — unlike [`check_criterion_path_existence`]
/// — it is as wrong to duplicate one in a `draft` as in a `done` spec.
///
/// Contributes nothing to [`SkippedTarget`]: its entire subject is the
/// spec's own frontmatter and criteria list, both already parsed and in
/// hand, so there is no target it can fail to examine.
fn check_criterion_labels(
    findings: &mut Vec<ArtifactFinding>,
    spec: &read_spec::SpecRead,
    spec_path: &Path,
    repo: &Path,
) {
    let citing = rel_path(spec_path, repo);
    let labels: Vec<Option<u32>> = spec
        .acceptance_criteria
        .iter()
        .map(|criterion| criterion.label.as_deref().and_then(label_number))
        .collect();

    // Reported at the second occurrence, so the order is body order and a
    // label repeated three times still yields one finding.
    let mut seen: HashSet<u32> = HashSet::new();
    let mut reported: HashSet<u32> = HashSet::new();
    for label in labels.iter().flatten() {
        if !seen.insert(*label) && reported.insert(*label) {
            findings.push(ArtifactFinding {
                family: "criterion-labels".into(),
                severity: AnalyzeSeverity::Advisory,
                message: format!(
                    "duplicate acceptance-criterion label AC{label} — a label addresses \
                     exactly one criterion, so an ambiguous one cannot be resolved"
                ),
                path: citing.clone(),
            });
        }
    }

    // The counter is read through the labelling pass's own parser, so the
    // pass and the audit can never disagree about what the field says.
    let counter = match read_text(spec_path) {
        Ok(content) => label_criteria::stored_counter(&content),
        // Unreachable in practice — `read-spec` already read this file to
        // produce `spec` — and a re-read that fails says nothing about the
        // labels, so it yields no finding rather than a speculative one.
        Err(_) => return,
    };
    let body_max = labels.iter().flatten().copied().max();
    match &counter {
        StoredCounter::Malformed(value) => findings.push(ArtifactFinding {
            family: "criterion-labels".into(),
            severity: AnalyzeSeverity::Advisory,
            message: format!(
                "next-criterion is `{value}`, which is not a positive integer — the \
                 labelling pass refuses a spec with a corrupted counter rather than \
                 repairing it, since the corruption may mean a label was already reissued"
            ),
            path: citing.clone(),
        }),
        StoredCounter::Valid(next) => {
            if let Some(max_label) = body_max
                && *next <= max_label
            {
                findings.push(ArtifactFinding {
                    family: "criterion-labels".into(),
                    severity: AnalyzeSeverity::Advisory,
                    message: format!(
                        "next-criterion {next} is at or below AC{max_label}, the highest \
                         label in the body — the next assignment would reissue a label \
                         a live criterion already carries"
                    ),
                    path: citing.clone(),
                });
            }
        }
        // Never labelled: 013's edge case, and not a defect.
        StoredCounter::Absent => {}
    }

    if matches!(counter, StoredCounter::Absent) {
        return;
    }
    for (index, criterion) in spec.acceptance_criteria.iter().enumerate() {
        if criterion.label.is_none() {
            findings.push(ArtifactFinding {
                family: "criterion-labels".into(),
                severity: AnalyzeSeverity::Advisory,
                message: format!(
                    "acceptance criterion {index} carries no AC label in a spec that has \
                     been labelled — run the labelling pass: \"{}\"",
                    criterion.text
                ),
                path: citing.clone(),
            });
        }
    }
}

/// The numeric part of an `AC{n}` label as `read-spec` reports it. `read-spec`
/// builds the string from the shared parser's integer, so the round-trip is
/// total; the fallible signature keeps this from being an assumption the
/// audit asserts.
fn label_number(label: &str) -> Option<u32> {
    label.strip_prefix("AC")?.parse().ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// The tests read the whole result: [`super::compute`], which [`super::run`]
    /// bounds, less the two integrity families: the fixtures below are sparse
    /// specs and plans written for the family each names, and `spec-integrity`
    /// and `plan-consistency` have their own tests, which call
    /// [`run_every_family`].
    fn run(args: &CheckArtifactsArgs, repo: &Path) -> Result<Checked> {
        let mut checked = compute(args, repo)?;
        checked
            .findings
            .retain(|f| !matches!(f.family.as_str(), "spec-integrity" | "plan-consistency"));
        checked.clean = checked.findings.is_empty();
        Ok(checked)
    }

    /// Every family, the two integrity families included.
    fn run_every_family(args: &CheckArtifactsArgs, repo: &Path) -> Result<Checked> {
        compute(args, repo)
    }
    use std::fs;
    use tempfile::tempdir;

    const FEATURE: &str = "042-demo";

    fn args() -> CheckArtifactsArgs {
        CheckArtifactsArgs {
            feature: FEATURE.into(),
        }
    }

    fn write(repo: &Path, rel: &str, body: &str) {
        let path = repo.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, body).unwrap();
    }

    /// The spec body alone. The `review` argument survives for the callers
    /// that describe a review state, but the block it names no longer lands in
    /// this file — see [`seed_review`], which the same callers use to put it
    /// where the record now lives (spec 057).
    fn spec(status: &str) -> String {
        format!("---\nstatus: {status}\ndependencies: []\n---\n\n# Demo\n")
    }

    /// Write a review record to the artifact that owns it.
    fn seed_review(repo: &Path, block: &str) {
        let mut body = String::new();
        for line in block.lines() {
            body.push_str(line.strip_prefix("  ").unwrap_or(line));
            body.push('\n');
        }
        write(
            repo,
            &format!("specs/{FEATURE}/review.md"),
            &format!("---\nspec: {FEATURE}\n{body}---\n\n# Review — {FEATURE}\n"),
        );
    }

    /// Write the spec plus whichever records the case carries, each into the
    /// artifact that owns it (spec 057).
    ///
    /// `None` means the record is absent, which is the grandfather case these
    /// families exempt — a `done` spec predating the command. That was "no
    /// block in the frontmatter" and is now "no artifact"; the state the tests
    /// describe is unchanged.
    fn seed_feature(repo: &Path, status: &str, review: Option<&str>, analyze: Option<&str>) {
        write(
            repo,
            &format!("specs/{FEATURE}/spec.md"),
            &format!("---\nstatus: {status}\ndependencies: []\n---\n\n# Demo\n"),
        );
        for (block, file, heading) in [
            (review, "review.md", "Review"),
            (analyze, "analysis.md", "Analysis"),
        ] {
            let Some(block) = block else { continue };
            let mut body = String::new();
            for line in block.lines() {
                body.push_str(line.strip_prefix("  ").unwrap_or(line));
                body.push('\n');
            }
            write(
                repo,
                &format!("specs/{FEATURE}/{file}"),
                &format!("---\nspec: {FEATURE}\n{body}---\n\n# {heading} — {FEATURE}\n"),
            );
        }
    }

    /// `analysis.md` is the record the calling `/analyze` run is about to
    /// replace, so no family judges its state: a blocking record, or one whose
    /// `last-run` is unset, produces nothing here. `/analyze` judges both from
    /// the record it writes (scenario
    /// `analyze-state-drift-judges-the-record-it-writes`); read from the old
    /// record, the finding blocked every re-run, even one that fixed its cause.
    #[test]
    fn the_analysis_record_s_own_state_is_never_judged_here() {
        for record in [
            "  last-run: null\n  blocking: false",
            "  last-run: 2026-07-10T00:00:00Z\n  hard-fail: 1\n  blocking-findings: 2\n  blocking: true",
        ] {
            let tmp = tempdir().unwrap();
            seed_feature(tmp.path(), "done", Some(CLEAN_REVIEW), Some(record));
            write(
                tmp.path(),
                &format!("specs/{FEATURE}/plan.md"),
                "# Demo Plan\n",
            );
            write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
            let result = run(&args(), tmp.path()).unwrap();
            assert!(result.findings.is_empty(), "{:?}", families(&result));
        }
    }

    const CLEAN_ANALYZE: &str = "  last-run: 2026-07-10T00:00:00Z\n  analyzed-against: abc\n  hard-fail: 0\n  blocking-findings: 0\n  advisory: 2\n  unexamined: 1\n  blocking: false";

    const OWED: &str =
        "  dispositions:\n    fixed: 0\n    deferred: 0\n    waived: 0\n    undispositioned: 2";

    fn disposition_families(result: &Checked) -> Vec<String> {
        result
            .findings
            .iter()
            .filter(|f| f.family == "disposition-drift")
            .map(|f| f.message.clone())
            .collect()
    }

    fn seed_done_with(repo: &Path, status: &str, review: &str, analyze: &str) {
        seed_feature(repo, status, Some(review), Some(analyze));
        write(repo, &format!("specs/{FEATURE}/plan.md"), "# Demo Plan\n");
        write(repo, &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
    }

    #[test]
    fn a_done_spec_whose_review_owes_decisions_is_disposition_drift() {
        let tmp = tempdir().unwrap();
        seed_done_with(
            tmp.path(),
            "done",
            &format!("{CLEAN_REVIEW}\n{OWED}"),
            CLEAN_ANALYZE,
        );
        let result = run(&args(), tmp.path()).unwrap();
        let drift = disposition_families(&result);
        assert_eq!(drift.len(), 1, "{drift:?}");
        assert!(
            drift[0].contains("review.md records 2 undispositioned"),
            "{drift:?}"
        );
        assert!(drift[0].contains("re-run the review command"), "{drift:?}");
        // Spec 058's findings-cost-in-proportion-to-risk: undecided
        // observations stay visible on a done spec but no longer hold it.
        assert!(result.findings.iter().any(|f| f.family == "disposition-drift"
            && f.severity == AnalyzeSeverity::Advisory));
        assert!(
            !result
                .findings
                .iter()
                .any(|f| f.family == "disposition-drift" && f.severity == AnalyzeSeverity::Blocking)
        );
    }

    /// A re-run with no `--since` stops on `review-owed: false`, and forced it reads
    /// nothing, so the message names the window that reads them again (spec 079).
    #[test]
    fn disposition_drift_names_the_window_that_reads_the_findings_again() {
        let tmp = tempdir().unwrap();
        seed_done_with(
            tmp.path(),
            "done",
            &format!("{CLEAN_REVIEW}\n{OWED}\n  diff-base: 1234abc"),
            CLEAN_ANALYZE,
        );
        let drift = disposition_families(&run(&args(), tmp.path()).unwrap());
        assert!(drift[0].contains("--since=1234abc"), "{drift:?}");

        seed_done_with(
            tmp.path(),
            "done",
            &format!("{CLEAN_REVIEW}\n{OWED}"),
            CLEAN_ANALYZE,
        );
        let drift = disposition_families(&run(&args(), tmp.path()).unwrap());
        assert!(drift[0].contains("--since naming a commit"), "{drift:?}");
    }

    /// A review cut off on a `done` spec left a mark no gate reads there, its fixes
    /// possibly unread (spec 079).
    #[test]
    fn a_done_spec_holding_the_open_mark_is_review_state_drift() {
        let tmp = tempdir().unwrap();
        let mark = format!("{CLEAN_REVIEW}\n  fix-rounds-open: true");
        seed_done_with(tmp.path(), "done", &mark, CLEAN_ANALYZE);
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), vec![("review-state-drift", "blocking")]);
        assert!(result.findings[0].message.contains("cut off"), "{result:?}");

        seed_done_with(tmp.path(), "in-progress", &mark, CLEAN_ANALYZE);
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), Vec::<(&str, &str)>::new());
    }

    /// `done` says the work is complete, so a box left on one is drift, wherever it
    /// sits, and it names the box. Below `done` a box is ordinary, and a comment's
    /// example box is none (owner, 2026-11-06).
    #[test]
    fn a_done_spec_holding_an_unchecked_box_is_review_state_drift() {
        let tmp = tempdir().unwrap();
        for tasks in [
            "# T\n\n## 1. A\n\n- [x] a\n- [ ] owed\n\n- **Done when**: a.\n",
            "# T\n\n## 1. A\n\n- [x] a\n\n- **Done when**: a.\n\n## Later\n\n- [ ] owed\n",
            "# T\n\n## 1. A\n\n- [x] a\n\n- **Done when**: a.\n\n## 1a. B\n\n- [ ] owed\n",
        ] {
            seed_done_with(tmp.path(), "done", CLEAN_REVIEW, CLEAN_ANALYZE);
            write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), tasks);
            let result = run(&args(), tmp.path()).unwrap();
            let drift: Vec<&str> = result
                .findings
                .iter()
                .filter(|f| {
                    f.family == "review-state-drift" && f.severity == AnalyzeSeverity::Blocking
                })
                .map(|f| f.message.as_str())
                .collect();
            assert_eq!(drift.len(), 1, "{tasks}: {:?}", result.findings);
            assert!(drift[0].contains("1 unchecked box"), "{drift:?}");
            assert!(drift[0].contains("owed"), "{drift:?}");
        }

        let tasks =
            "# T\n\n<!--\n- [ ] an example\n-->\n\n## 1. A\n\n- [x] a\n\n- **Done when**: a.\n";
        seed_done_with(tmp.path(), "done", CLEAN_REVIEW, CLEAN_ANALYZE);
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), tasks);
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), Vec::<(&str, &str)>::new());

        seed_done_with(tmp.path(), "in-progress", CLEAN_REVIEW, CLEAN_ANALYZE);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/tasks.md"),
            "# T\n\n## 1. A\n\n- [ ] owed\n\n- **Done when**: a.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), Vec::<(&str, &str)>::new());
    }

    fn impact_findings(result: &Checked) -> Vec<String> {
        result
            .findings
            .iter()
            .filter(|f| {
                f.family == "cross-spec-impact-drift" && f.severity == AnalyzeSeverity::Advisory
            })
            .map(|f| f.message.clone())
            .collect()
    }

    /// An entry added on `done` is a correction, and the gate that reads it has
    /// passed, so this is the only reader. Nothing but a back-link clears it, and below
    /// `done` it stays the gate's (spec 079).
    #[test]
    fn a_done_spec_whose_impact_is_undischarged_is_advisory_drift() {
        let tmp = tempdir().unwrap();
        seed_done_with(tmp.path(), "done", CLEAN_REVIEW, CLEAN_ANALYZE);
        let spec = format!("specs/{FEATURE}/spec.md");
        let with = |status: &str, entries: &str| {
            format!(
                "---\nstatus: {status}\ndependencies: []\ncross-spec-impact: [{entries}]\n---\n\n# Demo\n"
            )
        };
        write(
            tmp.path(),
            "specs/050-up/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n# Up\n",
        );
        write(tmp.path(), &spec, &with("done", "050-up, 051-gone"));
        let drift = impact_findings(&run(&args(), tmp.path()).unwrap());
        assert_eq!(drift.len(), 1, "{drift:?}");
        assert!(
            drift[0].contains("050-up") && drift[0].contains("051-gone"),
            "{drift:?}"
        );

        write(tmp.path(), &spec, &with("in-progress", "050-up"));
        assert_eq!(
            impact_findings(&run(&args(), tmp.path()).unwrap()),
            Vec::<String>::new()
        );

        write(tmp.path(), &spec, &with("done", "050-up"));
        write(
            tmp.path(),
            "specs/050-up/spec.md",
            &format!(
                "---\nstatus: done\ndependencies: []\n---\n\n# Up\n\nSee [demo](../{FEATURE}/spec.md).\n"
            ),
        );
        assert_eq!(
            impact_findings(&run(&args(), tmp.path()).unwrap()),
            Vec::<String>::new()
        );
    }

    /// An affected spec read through a link that leaves the project is named
    /// as such, and the back-link behind the link discharges nothing.
    #[cfg(unix)]
    #[test]
    fn an_impact_read_through_an_outward_link_is_drift_naming_the_link() {
        let tmp = tempdir().unwrap();
        let outer = tempdir().unwrap();
        seed_done_with(tmp.path(), "done", CLEAN_REVIEW, CLEAN_ANALYZE);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            "---\nstatus: done\ndependencies: []\ncross-spec-impact: [050-up]\n---\n\n# Demo\n",
        );
        fs::create_dir_all(tmp.path().join("specs/050-up")).unwrap();
        fs::write(
            outer.path().join("spec.md"),
            format!(
                "---\nstatus: done\ndependencies: []\n---\n\nSee [demo](../{FEATURE}/spec.md).\n"
            ),
        )
        .unwrap();
        std::os::unix::fs::symlink(
            outer.path().join("spec.md"),
            tmp.path().join("specs/050-up/spec.md"),
        )
        .unwrap();

        let drift = impact_findings(&run(&args(), tmp.path()).unwrap());

        assert_eq!(drift.len(), 1, "{drift:?}");
        assert!(
            drift[0].contains("050-up") && drift[0].contains("leaves the project"),
            "{drift:?}"
        );
        assert!(
            !drift[0].contains("no back-link there"),
            "a link out is not a missing signpost: {drift:?}"
        );
    }

    /// `analysis.md` is the record the calling `/analyze` run is about to
    /// replace, so its drift is judged from the record that run writes, not
    /// here: a finding read from the old record could never clear (scenario
    /// `analysis-drift-judges-the-record-it-writes`).
    #[test]
    fn the_analysis_record_is_not_judged_by_this_family() {
        let tmp = tempdir().unwrap();
        seed_done_with(
            tmp.path(),
            "done",
            CLEAN_REVIEW,
            &format!("{CLEAN_ANALYZE}\n{OWED}"),
        );
        assert_eq!(
            disposition_families(&run(&args(), tmp.path()).unwrap()),
            [] as [String; 0]
        );
    }

    #[test]
    fn disposition_drift_is_silent_below_done_and_for_a_map_less_record() {
        let tmp = tempdir().unwrap();
        seed_done_with(
            tmp.path(),
            "in-progress",
            &format!("{CLEAN_REVIEW}\n{OWED}"),
            &format!("{CLEAN_ANALYZE}\n{OWED}"),
        );
        assert_eq!(
            disposition_families(&run(&args(), tmp.path()).unwrap()),
            [] as [String; 0]
        );

        let tmp = tempdir().unwrap();
        seed_done_with(tmp.path(), "done", CLEAN_REVIEW, CLEAN_ANALYZE);
        assert!(
            disposition_families(&run(&args(), tmp.path()).unwrap()).is_empty(),
            "a record predating the map is grandfathered, never backfilled"
        );
    }

    #[test]
    fn disposition_drift_follows_review_state_drift() {
        let tmp = tempdir().unwrap();
        seed_done_with(
            tmp.path(),
            "done",
            &format!(
                "{}\n{OWED}",
                CLEAN_REVIEW.replace("blocking: false", "blocking: true")
            ),
            CLEAN_ANALYZE,
        );
        let result = run(&args(), tmp.path()).unwrap();
        let order: Vec<&str> = result.findings.iter().map(|f| f.family.as_str()).collect();
        let review_at = order
            .iter()
            .position(|f| *f == "review-state-drift")
            .unwrap();
        let disposition_at = order
            .iter()
            .position(|f| *f == "disposition-drift")
            .unwrap();
        assert!(review_at < disposition_at, "{order:?}");
    }

    const GOOD_TASKS: &str = "# Demo Tasks\n\n\
        ## 1. Implement retry\n\n\
        - [x] Implement the behavior described in `scenarios/retry-on-timeout.md`\n\n\
        - **Done when**: retries pass.\n\n\
        ## 2. Wire CLI\n\n\
        - [x] sub\n\n\
        - **Done when**: CLI works.\n";

    fn families(result: &Checked) -> Vec<(&str, &str)> {
        result
            .findings
            .iter()
            .map(|f| (f.family.as_str(), f.severity.as_str()))
            .collect()
    }

    // --- artifact completeness -------------------------------------------------

    #[test]
    fn draft_spec_with_no_plan_or_tasks_is_clean() {
        // Edge case from the scenario: files are required by status tier,
        // not universally.
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("draft"));
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.clean, "{:?}", result.findings);
        assert_eq!(result.status, "draft");
        assert_eq!(result.path, "specs/042-demo/spec.md");
    }

    #[test]
    fn planned_spec_missing_plan_and_tasks_yields_blocking_findings() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("planned"));
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(
            families(&result),
            vec![
                ("artifact-completeness", "blocking"),
                ("artifact-completeness", "blocking")
            ]
        );
        assert!(result.findings[0].message.contains("plan.md"));
        assert_eq!(result.findings[0].path, "specs/042-demo/plan.md");
        assert!(result.findings[1].message.contains("tasks.md"));
    }

    #[test]
    fn data_model_is_never_required() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("planned"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            result.clean,
            "no data-model.md finding expected: {:?}",
            result.findings
        );
    }

    // --- task consistency --------------------------------------------------------

    #[test]
    fn numbered_tasks_with_done_when_are_clean() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.clean, "{:?}", result.findings);
    }

    /// A number repeated anywhere down the file is reported once per repeat,
    /// not only beside the task it repeats, since `mark-task` reaches only
    /// the first heading carrying it (spec 084, AC22).
    #[test]
    fn a_repeated_task_number_yields_blocking_finding() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        let tasks = "# T\n\n\
            ## 1. First\n\n- [ ] a\n\n- **Done when**: done.\n\n\
            ## 2. Second\n\n- [ ] b\n\n- **Done when**: done.\n\n\
            ## 1. Again\n\n- [ ] c\n\n- **Done when**: done.\n";
        write(tmp.path(), "specs/042-demo/tasks.md", tasks);
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(
            result.findings,
            vec![ArtifactFinding {
                family: "task-consistency".into(),
                severity: AnalyzeSeverity::Blocking,
                message: "task 1 (Again) repeats an earlier task's number".into(),
                path: "specs/042-demo/tasks.md".into(),
            }]
        );
    }

    /// Numbers that do not rise down the file are no finding: the walk reads
    /// file order, and `append-task` numbers a task it adds to an earlier
    /// phase past the highest present (spec 084, AC22).
    #[test]
    fn task_numbers_out_of_order_yield_no_finding() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        let tasks = "# T\n\n\
            ## 2. Second\n\n- [ ] a\n\n- **Done when**: done.\n\n\
            ## 30. Appended\n\n- [ ] b\n\n- **Done when**: done.\n\n\
            ## 1. Out of order\n\n- [ ] c\n\n- **Done when**: done.\n";
        write(tmp.path(), "specs/042-demo/tasks.md", tasks);
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.clean, "{:?}", result.findings);
    }

    #[test]
    fn missing_done_when_yields_blocking_finding() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        let tasks = "# T\n\n## 1. No done-when\n\n- [ ] a\n";
        write(tmp.path(), "specs/042-demo/tasks.md", tasks);
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), vec![("task-consistency", "blocking")]);
        assert!(
            result.findings[0]
                .message
                .contains("task 1 (No done-when) has no Done when clause")
        );
    }

    #[test]
    fn task_checks_skip_when_tasks_file_absent() {
        // "blocking if tasks exist" — a clarified spec with no tasks.md
        // gets no task-consistency findings (and no completeness ones
        // either, below the planned tier).
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("clarified"));
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.clean, "{:?}", result.findings);
    }

    // --- scenario consistency ------------------------------------------------------

    /// `alpha`'s task, as `append-task`'s default body renders it.
    const ALPHA_TASKED: &str = "# T\n\n## 1. Alpha\n\n\
        - [x] Implement `scenarios/alpha.md`\n\n\
        - **Done when**: alpha.\n";

    /// A `tasks.md` reset to template state: no task sections.
    const RESET_TASKS: &str = "# T\n\nTasks derived from the [plan](plan.md). Complete in order.\n";

    /// A git-backed spec at `status` with one scenario per slug, whose
    /// `tasks.md` is committed as each of `revisions` in turn, the last one
    /// left as the working file. Returns the scenario-consistency findings.
    fn history_findings(status: &str, slugs: &[&str], revisions: &[&str]) -> Vec<ArtifactFinding> {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            &spec(status),
        );
        write(tmp.path(), &format!("specs/{FEATURE}/plan.md"), "# Plan\n");
        for slug in slugs {
            write(
                tmp.path(),
                &format!("specs/{FEATURE}/scenarios/{slug}.md"),
                "---\nsection: \"X\"\n---\n\n# X\n",
            );
        }
        for (n, body) in revisions.iter().enumerate() {
            write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), body);
            git_fixture::commit_all(&repository, &format!("tasks revision {n}"));
        }
        run(&args(), tmp.path())
            .unwrap()
            .findings
            .into_iter()
            .filter(|f| f.family == "scenario-consistency")
            .collect()
    }

    #[test]
    fn a_scenario_never_tasked_below_done_is_reported() {
        let findings = history_findings("in-progress", &["unmapped-scenario"], &[GOOD_TASKS]);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].severity.as_str(), "advisory");
        assert_eq!(
            findings[0].path,
            "specs/042-demo/scenarios/unmapped-scenario.md"
        );
        assert_eq!(
            findings[0].message,
            "scenario unmapped-scenario.md has no task in tasks.md and never had one in its \
             history; append the task that implements it"
        );
    }

    #[test]
    fn mapped_scenario_produces_no_finding() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        write(
            tmp.path(),
            "specs/042-demo/scenarios/retry-on-timeout.md",
            "---\nsection: \"X\"\n---\n\n# Retry\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.clean, "{:?}", result.findings);
        // Every scenario is mapped, so no history was needed and none was
        // missed, even with no repository to read it from.
        assert!(result.skipped.is_empty(), "{:?}", result.skipped);
    }

    #[test]
    fn bare_slug_reference_satisfies_the_mapping() {
        // The referencing-task rule is a SLUG match across heading,
        // subtask text, and `Done when` — not a `scenarios/{slug}.md`
        // path match. `mapped_scenario_produces_no_finding` covers the
        // path form that `append-task`'s default body emits; this covers
        // the hand-written form the rule deliberately tolerates. Both
        // exist because a second surface applying the narrower path rule
        // disagrees with this family asymmetrically: /ductus:amend's
        // reconcile pass would offer a task for a scenario already
        // mapped here (specs/067-analyze-and-audit-checks/data-model.md,
        // registered canonical in constitution §drift-prevention).
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        let hand_written = "# Demo Tasks\n\n\
            ## 1. Implement scenario: retry-on-timeout\n\n\
            - [ ] wire the backoff\n\n\
            - **Done when**: retries pass.\n\n\
            ## 2. Wire CLI\n\n\
            - [ ] sub\n\n\
            - **Done when**: CLI works.\n";
        write(tmp.path(), "specs/042-demo/tasks.md", hand_written);
        write(
            tmp.path(),
            "specs/042-demo/scenarios/retry-on-timeout.md",
            "---\nsection: \"X\"\n---\n\n# Retry\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            !families(&result)
                .iter()
                .any(|(f, _)| *f == "scenario-consistency"),
            "a task naming the scenario by bare slug is a reference: {:?}",
            result.findings
        );
    }

    /// A keep-pending prune dropped `alpha`'s spent task; history still
    /// names it (§tasks-phase: `tasks.md` is no durable index, so a pruned
    /// spent task never produces a finding).
    #[test]
    fn a_task_pruned_by_keep_pending_satisfies_the_mapping() {
        let pending = "## 2. Wire CLI\n\n- [ ] sub\n\n- **Done when**: CLI works.\n";
        let findings = history_findings(
            "in-progress",
            &["alpha"],
            &[
                &format!("{ALPHA_TASKED}\n{pending}"),
                &format!("# T\n\n{pending}"),
            ],
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn a_task_removed_by_a_reset_satisfies_the_mapping() {
        let findings = history_findings("in-progress", &["alpha"], &[ALPHA_TASKED, RESET_TASKS]);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// After a reset `append-task` numbers the next task 1, so the file looks
    /// unpruned. Read from its shape, it flagged every implemented scenario of
    /// a reopened spec — all 68 of 022's (067's
    /// `scenario-consistency-reads-tasks-history`).
    #[test]
    fn a_restart_at_one_after_a_reset_flags_no_implemented_scenario() {
        let restarted = "# T\n\n## 1. New work\n\n- [ ] new\n\n- **Done when**: new.\n";
        let findings = history_findings(
            "in-progress",
            &["alpha"],
            &[ALPHA_TASKED, RESET_TASKS, restarted],
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// A reset `tasks.md` is the shape a pruned `done` spec is in. Read from
    /// its shape, it vouched for every scenario before history was asked, so
    /// `beta`, which no revision ever named, went unreported. The message is
    /// pinned: a stored decision is keyed on it.
    #[test]
    fn a_done_spec_with_reset_tasks_reports_a_never_tasked_scenario() {
        let findings = history_findings("done", &["alpha", "beta"], &[ALPHA_TASKED, RESET_TASKS]);
        let flagged: Vec<(&str, &str)> = findings
            .iter()
            .map(|f| (f.path.as_str(), f.message.as_str()))
            .collect();
        assert_eq!(
            flagged,
            vec![(
                "specs/042-demo/scenarios/beta.md",
                "scenario beta.md has no task in tasks.md and never had one in its history, \
                 so it may describe behavior that was never implemented — or it may document \
                 already-shipped behavior written after the fact, which this check cannot \
                 distinguish. The operator decides; nothing is reopened automatically"
            )]
        );
    }

    /// A `done` spec in a subdirectory of its repository: `alpha`'s task was
    /// pruned from `tasks.md` and `beta` never had one. History names
    /// `tasks.md` from the work tree, so asked by the path from the project
    /// root it found no revision at all and flagged `alpha` as never tasked
    /// too, which is the finding this walk exists to suppress (spec 059).
    #[test]
    fn a_subdirectory_projects_pruned_task_is_found_in_history() {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let (repository, project) = git_fixture::subdirectory_project(tmp.path());
        write(&project, &format!("specs/{FEATURE}/spec.md"), &spec("done"));
        write(&project, &format!("specs/{FEATURE}/plan.md"), "# Plan\n");
        for slug in ["alpha", "beta"] {
            write(
                &project,
                &format!("specs/{FEATURE}/scenarios/{slug}.md"),
                "---\nsection: \"X\"\n---\n\n# X\n",
            );
        }
        let tasks = format!("specs/{FEATURE}/tasks.md");
        write(
            &project,
            &tasks,
            "# T\n\n## 1. Alpha\n\n- [x] Implement `scenarios/alpha.md`\n\n- **Done when**: alpha.\n",
        );
        git_fixture::commit_all(&repository, "feat: alpha");
        // Replace `alpha`'s task, so only history can answer whether it was
        // ever tasked.
        write(
            &project,
            &tasks,
            "# T\n\n## 1. Other\n\n- [x] other\n\n- **Done when**: other.\n",
        );
        git_fixture::commit_all(&repository, "chore: reset tasks");

        let result = run(&args(), &project).unwrap();
        let flagged: Vec<&str> = result
            .findings
            .iter()
            .filter(|f| f.family == "scenario-consistency")
            .map(|f| f.path.as_str())
            .collect();
        assert_eq!(flagged, vec![format!("specs/{FEATURE}/scenarios/beta.md")]);
    }

    /// A `done` spec whose history cannot be read in full flags nothing, as
    /// 000's `scenario-without-task-visibility` requires. Builds the repository
    /// the history walk reads: `alpha`'s task, then a `tasks.md` that no
    /// longer names it.
    fn history_fixture(first_tasks: &[u8]) -> (tempfile::TempDir, git2::Repository) {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            &spec("done"),
        );
        write(tmp.path(), &format!("specs/{FEATURE}/plan.md"), "# Plan\n");
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/scenarios/alpha.md"),
            "---\nsection: \"X\"\n---\n\n# X\n",
        );
        let tasks = tmp.path().join(format!("specs/{FEATURE}/tasks.md"));
        std::fs::write(&tasks, first_tasks).unwrap();
        git_fixture::commit_all(&repository, "feat: alpha");
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/tasks.md"),
            "# T\n\n## 1. Other\n\n- [x] other\n\n- **Done when**: other.\n",
        );
        git_fixture::commit_all(&repository, "chore: reset tasks");
        (tmp, repository)
    }

    /// The scenario-consistency findings' paths, and the family's skipped
    /// targets as `(reason, path)`.
    fn scenario_outcome(repo: &Path) -> (Vec<String>, Vec<(String, String)>) {
        let result = run(&args(), repo).unwrap();
        let findings = result
            .findings
            .iter()
            .filter(|f| f.family == "scenario-consistency")
            .map(|f| f.path.clone())
            .collect();
        let skipped = result
            .skipped
            .iter()
            .filter(|s| s.family == "scenario-consistency")
            .map(|s| (s.reason.clone(), s.path.clone()))
            .collect();
        (findings, skipped)
    }

    /// An unread history flags `alpha` nowhere and says it was not examined.
    fn alpha_skipped_unflagged() -> (Vec<String>, Vec<(String, String)>) {
        (
            Vec::new(),
            vec![(
                "no-readable-state".to_string(),
                "specs/042-demo/scenarios/alpha.md".to_string(),
            )],
        )
    }

    /// A revision whose `tasks.md` is not UTF-8 is one the walk cannot read.
    /// Skipping it flagged `alpha`, whose task appeared only there.
    #[test]
    fn a_revision_the_walk_cannot_decode_flags_nothing() {
        let (tmp, _repository) =
            history_fixture(b"# T\n\n## 1. Alpha \xff\n\n- [x] scenarios/alpha.md\n");
        assert_eq!(scenario_outcome(tmp.path()), alpha_skipped_unflagged());
    }

    /// A shallow clone lacks commits, so a scenario whose task lived in one
    /// would read as never tasked; the walk fails safe instead.
    #[test]
    fn a_shallow_history_flags_nothing() {
        let (tmp, repository) = history_fixture(b"# T\n\n## 1. Other\n\n- [x] other\n");
        let head = repository.head().unwrap().target().unwrap();
        std::fs::write(tmp.path().join(".git/shallow"), format!("{head}\n")).unwrap();
        assert!(repository.is_shallow());
        assert_eq!(scenario_outcome(tmp.path()), alpha_skipped_unflagged());
    }

    /// With no repository to consult, the history walk fails safe at every
    /// status (000's `scenario-without-task-visibility`): an unmapped scenario
    /// flags nothing, and is reported as not examined.
    #[test]
    fn a_spec_outside_a_repository_flags_no_scenario() {
        for status in ["in-progress", "done"] {
            let tmp = tempdir().unwrap();
            write(tmp.path(), "specs/042-demo/spec.md", &spec(status));
            write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
            write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
            write(
                tmp.path(),
                "specs/042-demo/scenarios/unmapped.md",
                "---\nsection: \"X\"\n---\n\n# X\n",
            );
            let result = run(&args(), tmp.path()).unwrap();
            assert!(result.clean, "{status}: {:?}", result.findings);
            assert_eq!(
                result.skipped,
                vec![SkippedTarget {
                    family: "scenario-consistency".into(),
                    reason: "no-readable-state".into(),
                    path: "specs/042-demo/scenarios/unmapped.md".into(),
                }],
                "{status}"
            );
        }
    }

    // --- body path existence --------------------------------------------------------

    /// A git-backed `status` spec whose `plan.md` is `plan`. Each of `deleted`
    /// is committed, then removed in a second commit, so history holds it and
    /// HEAD does not. `scripts/keep.sh` keeps the `scripts` root present.
    fn body_fixture(status: &str, plan: &str, deleted: &[&str]) -> tempfile::TempDir {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            &spec(status),
        );
        write(tmp.path(), &format!("specs/{FEATURE}/plan.md"), plan);
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        write(tmp.path(), "scripts/keep.sh", "#!/bin/sh\n");
        for path in deleted {
            write(tmp.path(), path, "gone soon\n");
        }
        git_fixture::commit_all(&repository, "feat: the files exist");
        for path in deleted {
            std::fs::remove_file(tmp.path().join(path)).unwrap();
        }
        let mut index = repository.index().unwrap();
        index.update_all(["*"], None).unwrap();
        index.write().unwrap();
        git_fixture::commit_all(&repository, "chore: remove them");
        tmp
    }

    /// The body family's findings as `(path, message)` and its skips as
    /// `(reason, path)`.
    type BodyOutcome = (Vec<(String, String)>, Vec<(String, String)>);

    fn body_outcome(repo: &Path) -> BodyOutcome {
        let result = run(&args(), repo).unwrap();
        let findings = result
            .findings
            .iter()
            .filter(|f| f.family == BODY_PATH_FAMILY)
            .map(|f| (f.path.clone(), f.message.clone()))
            .collect();
        let skipped = result
            .skipped
            .iter()
            .filter(|s| s.family == BODY_PATH_FAMILY)
            .map(|s| (s.reason.clone(), s.path.clone()))
            .collect();
        (findings, skipped)
    }

    #[test]
    fn a_body_line_naming_a_deleted_path_is_a_finding() {
        let tmp = body_fixture(
            "done",
            "# Plan\n\nThe hook runs `scripts/old.sh` on every commit.\n",
            &["scripts/old.sh"],
        );
        let (findings, skipped) = body_outcome(tmp.path());
        assert_eq!(
            findings,
            vec![(
                "specs/042-demo/plan.md".to_string(),
                "names `scripts/old.sh`, which existed in this repository and no longer \
                 resolves: \"The hook runs `scripts/old.sh` on every commit.\""
                    .to_string()
            )]
        );
        assert!(skipped.is_empty(), "{skipped:?}");
    }

    /// An example or a never-built alternative is a name, not a file: no
    /// revision held it, so nothing about it went stale.
    #[test]
    fn a_path_no_revision_held_is_recorded_never_existed() {
        let tmp = body_fixture(
            "done",
            "# Plan\n\nA shared `scripts/normalize.sh` was considered and not built.\n",
            &[],
        );
        assert_eq!(
            body_outcome(tmp.path()),
            (
                Vec::new(),
                vec![(
                    "never-existed".to_string(),
                    "scripts/normalize.sh".to_string()
                )]
            )
        );
    }

    /// Each body-only marker exempts its line: an Affected Files row with a
    /// `Delete` action, and the `` `old` → `new` `` rename notation.
    #[test]
    fn a_line_describing_a_transition_is_not_a_live_claim() {
        let tmp = body_fixture(
            "done",
            "# Plan\n\n| `scripts/old.sh` | Delete | Replaced by the runtime |\n\n\
             Rename `scripts/gone.sh` → `scripts/keep.sh` in one commit.\n",
            &["scripts/old.sh", "scripts/gone.sh"],
        );
        let (findings, skipped) = body_outcome(tmp.path());
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(
            skipped,
            vec![
                ("not-a-live-claim".to_string(), "scripts/old.sh".to_string()),
                (
                    "not-a-live-claim".to_string(),
                    "scripts/gone.sh".to_string()
                ),
            ]
        );
    }

    /// The criterion family owns `## Acceptance Criteria`; the body family must
    /// not report the same path a second time.
    #[test]
    fn acceptance_criteria_are_left_to_the_criterion_family() {
        let tmp = body_fixture("done", "# Plan\n", &["scripts/old.sh"]);
        let spec_md = format!(
            "{}\n## Acceptance Criteria\n\n- [x] AC1: `scripts/old.sh` runs on every commit\n\n## Notes\n\nNothing.\n",
            spec("done")
        );
        write(tmp.path(), &format!("specs/{FEATURE}/spec.md"), &spec_md);
        assert_eq!(body_outcome(tmp.path()), (Vec::new(), Vec::new()));
    }

    /// `../spec.md` cited from a scenario resolves from the scenario's own
    /// directory; a `#fragment` is stripped before resolving.
    #[test]
    fn relative_paths_and_fragments_resolve_before_any_check() {
        let tmp = body_fixture("done", "# Plan\n\nSee `scripts/keep.sh#usage`.\n", &[]);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/scenarios/a.md"),
            "---\nsection: \"X\"\n---\n\n# A\n\nThe parent is `../spec.md`.\n",
        );
        assert_eq!(body_outcome(tmp.path()), (Vec::new(), Vec::new()));
    }

    /// Only `../` (or `..` alone) climbs from the citing directory: a name
    /// that merely begins with two dots, an elision `.../x` or `..hidden/x`,
    /// is a name under the project root.
    #[test]
    fn only_a_dotdot_segment_resolves_from_the_citing_directory() {
        let repo = Path::new("/p");
        let from = Path::new("/p/specs/042-demo");
        assert_eq!(
            resolve_body_path("../043-x/spec.md", from, repo).as_deref(),
            Some("specs/043-x/spec.md")
        );
        assert_eq!(
            resolve_body_path("../", from, repo).as_deref(),
            Some("specs")
        );
        assert_eq!(
            resolve_body_path("..hidden/x", from, repo).as_deref(),
            Some("..hidden/x")
        );
        assert_eq!(
            resolve_body_path(".../x", from, repo).as_deref(),
            Some(".../x")
        );
    }

    #[test]
    fn fenced_and_commented_paths_are_not_read() {
        let tmp = body_fixture(
            "done",
            "# Plan\n\n```text\nscripts run `scripts/old.sh`\n```\n\n<!--\n`scripts/old.sh`\n-->\n",
            &["scripts/old.sh"],
        );
        assert_eq!(body_outcome(tmp.path()), (Vec::new(), Vec::new()));
    }

    /// A candidate whose top-level segment is absent here names an adopter's
    /// checkout, as in the criterion family.
    #[test]
    fn an_absent_root_is_recorded_root_absent() {
        let tmp = body_fixture("done", "# Plan\n\nAgents read `.ductus/rules.md`.\n", &[]);
        assert_eq!(
            body_outcome(tmp.path()),
            (
                Vec::new(),
                vec![("root-absent".to_string(), ".ductus/rules.md".to_string())]
            )
        );
    }

    /// No repository to consult: each candidate is unexamined, never flagged.
    #[test]
    fn an_unreadable_history_records_no_readable_state() {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            &spec("done"),
        );
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/plan.md"),
            "# Plan\n\nThe hook runs `scripts/old.sh`.\n",
        );
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        write(tmp.path(), "scripts/keep.sh", "#!/bin/sh\n");
        assert_eq!(
            body_outcome(tmp.path()),
            (
                Vec::new(),
                vec![(
                    "no-readable-state".to_string(),
                    "scripts/old.sh".to_string()
                )]
            )
        );
    }

    /// A hard-wrapped sentence keeps its marker: the transition word on one
    /// physical line exempts the path on the next.
    #[test]
    fn a_marker_on_a_wrapped_line_exempts_the_whole_sentence() {
        let tmp = body_fixture(
            "done",
            "# Plan\n\nThe hook that once ran the generator was retired; it\nlived at `scripts/old.sh`.\n",
            &["scripts/old.sh"],
        );
        assert_eq!(
            body_outcome(tmp.path()),
            (
                Vec::new(),
                vec![("not-a-live-claim".to_string(), "scripts/old.sh".to_string())]
            )
        );
    }

    /// A double-backtick span quoting an example may open on one physical line
    /// and close on the next; read as one logical line, its content is prose,
    /// not a candidate path.
    #[test]
    fn a_wrapped_double_backtick_span_is_not_split_into_a_candidate() {
        let tmp = body_fixture(
            "done",
            "# Plan\n\nAn example criterion reads ``the hook runs\n`scripts/old.sh` on every commit`` here.\n",
            &["scripts/old.sh"],
        );
        assert_eq!(body_outcome(tmp.path()), (Vec::new(), Vec::new()));
    }

    /// A one-line HTML comment is not prose: a path inside it is not read,
    /// though the text around it is.
    #[test]
    fn a_path_inside_a_one_line_comment_is_not_read() {
        let tmp = body_fixture(
            "done",
            "# Plan\n\nThe hook runs. <!-- was `scripts/old.sh` --> It is fast.\n",
            &["scripts/old.sh"],
        );
        assert_eq!(body_outcome(tmp.path()), (Vec::new(), Vec::new()));
    }

    /// A post-completion note is a hard-wrapped blockquote: the marker on its
    /// first `>` line covers the path on its second.
    #[test]
    fn a_wrapped_blockquote_keeps_its_marker() {
        let tmp = body_fixture(
            "done",
            "# Plan\n\n> **Note:** a later spec retired the hook\n> (`scripts/old.sh`) and its CI job.\n",
            &["scripts/old.sh"],
        );
        assert_eq!(
            body_outcome(tmp.path()),
            (
                Vec::new(),
                vec![("not-a-live-claim".to_string(), "scripts/old.sh".to_string())]
            )
        );
    }

    /// The analysis the pre-`done` gate reads is taken at `in-progress`, so the
    /// family runs there as at `done` (067's
    /// `status-gated-families-are-not-silent`).
    #[test]
    fn an_in_progress_body_naming_a_deleted_path_is_a_finding() {
        let tmp = body_fixture(
            "in-progress",
            "# Plan\n\nThe hook runs `scripts/old.sh` on every commit.\n",
            &["scripts/old.sh"],
        );
        assert_eq!(
            body_outcome(tmp.path()),
            (
                vec![(
                    "specs/042-demo/plan.md".to_string(),
                    "names `scripts/old.sh`, which existed in this repository and no longer \
                     resolves: \"The hook runs `scripts/old.sh` on every commit.\""
                        .to_string()
                )],
                Vec::new()
            )
        );
    }

    /// Below `in-progress`, and at a status outside the set, the family
    /// examines nothing and records one `status-gated` skip naming the spec.
    #[test]
    fn a_body_below_in_progress_is_status_gated() {
        for status in ["draft", "clarified", "planned", "shipped"] {
            let tmp = body_fixture(
                status,
                "# Plan\n\nThe hook runs `scripts/old.sh` on every commit.\n",
                &["scripts/old.sh"],
            );
            assert_eq!(
                body_outcome(tmp.path()),
                (
                    Vec::new(),
                    vec![(
                        "status-gated".to_string(),
                        "specs/042-demo/spec.md".to_string()
                    )]
                ),
                "{status}"
            );
        }
    }

    // --- review state drift ---------------------------------------------------------

    #[test]
    fn done_spec_with_unset_last_run_yields_blocking_finding() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("done"));
        seed_review(tmp.path(), "  blocking: false");
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), vec![("review-state-drift", "blocking")]);
        assert!(result.findings[0].message.contains("review.last-run unset"));
        assert_eq!(result.findings[0].path, "specs/042-demo/spec.md");
    }

    #[test]
    fn done_spec_with_blocking_review_yields_blocking_finding() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("done"));
        seed_review(
            tmp.path(),
            "  last-run: 2026-07-01T00:00:00Z\n  blocking: true\n  must-violations: 2",
        );
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), vec![("review-state-drift", "blocking")]);
        assert!(
            result.findings[0]
                .message
                .contains("unresolved MUST violations")
        );
    }

    /// A broken contract left open holds `done` as a gating count does, so reaching
    /// `done` past it is drift, and it names the file. A SHOULD reports once, its own
    /// line, though its file is listed too.
    #[test]
    fn done_spec_with_a_finding_left_open_yields_blocking_finding() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("done"));
        seed_review(
            tmp.path(),
            "  last-run: 2026-07-01T00:00:00Z\n  blocking: false\n  must-violations: 0\n  should-violations: 0\n  open-findings:\n    - src/a.rs",
        );
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), vec![("review-state-drift", "blocking")]);
        assert!(result.findings[0].message.contains("src/a.rs"));

        seed_review(
            tmp.path(),
            "  last-run: 2026-07-01T00:00:00Z\n  blocking: false\n  must-violations: 0\n  should-violations: 1\n  open-findings:\n    - src/a.rs",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), vec![("review-state-drift", "blocking")]);

        seed_review(
            tmp.path(),
            "  last-run: 2026-07-01T00:00:00Z\n  blocking: true\n  must-violations: 1\n  should-violations: 0\n  open-findings:\n    - src/a.rs",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), vec![("review-state-drift", "blocking")]);
    }

    #[test]
    fn done_spec_with_outstanding_should_yields_blocking_finding() {
        // The 023 shape, reproduced. It sat at `done` with
        // `should-violations: 1` while its own report said the finding was
        // "Fixed during this pass" — and nothing caught it, because Family 31
        // compares the frontmatter block against review.md and one review run
        // writes both, so the two were consistently stale.
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("done"));
        seed_review(
            tmp.path(),
            "  last-run: 2026-07-01T00:00:00Z\n  blocking: false\n  must-violations: 0\n  should-violations: 1",
        );
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(families(&result), vec![("review-state-drift", "blocking")]);
        let msg = &result.findings[0].message;
        assert!(msg.contains("1 outstanding SHOULD"), "{msg}");
        // The fix names all three exits, because a SHOULD whose answer is
        // "keep as-is" is waived rather than fixed, one to be fixed later is
        // deferred (spec 076), and a message naming only the first would push
        // an operator toward the wrong one.
        assert!(msg.contains("waive it with its rationale"), "{msg}");
        assert!(
            msg.contains("defer it to pipeline work on another spec"),
            "{msg}"
        );
    }

    #[test]
    fn done_spec_with_zero_should_is_clean() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("done"));
        seed_review(
            tmp.path(),
            "  last-run: 2026-07-01T00:00:00Z\n  blocking: false\n  must-violations: 0\n  should-violations: 0",
        );
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.clean, "{:?}", result.findings);
    }

    #[test]
    fn an_outstanding_should_on_a_spec_still_in_flight_is_not_a_finding() {
        // A SHOULD is real remaining work, and a spec that has not claimed
        // completion is allowed to carry it. The rule is about the *state*
        // `done` asserts, not about the finding existing.
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        seed_review(
            tmp.path(),
            "  last-run: 2026-07-01T00:00:00Z\n  blocking: false\n  must-violations: 0\n  should-violations: 3",
        );
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            !families(&result)
                .iter()
                .any(|(f, _)| *f == "review-state-drift"),
            "{:?}",
            result.findings
        );
    }

    #[test]
    fn done_spec_without_review_block_is_grandfathered() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("done"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.clean, "{:?}", result.findings);
    }

    #[test]
    fn non_done_spec_with_empty_review_block_is_exempt() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        seed_review(tmp.path(), "  blocking: false");
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.clean, "{:?}", result.findings);
    }

    // --- plumbing --------------------------------------------------------------------

    #[test]
    fn missing_feature_errors() {
        let tmp = tempdir().unwrap();
        let err = run(&args(), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::FeatureNotFound { .. }));
    }

    #[test]
    fn multiple_families_report_in_declared_order() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("done"));
        seed_review(tmp.path(), "  blocking: true");
        // done + no plan.md/tasks.md + review drift (last-run unset AND
        // blocking true) → completeness ×2, then review drift ×2. The
        // scenario family is silent: there is no `tasks.md` to map against.
        write(
            tmp.path(),
            "specs/042-demo/scenarios/some-scenario.md",
            "---\nsection: \"X\"\n---\n\n# X\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(
            families(&result),
            vec![
                ("artifact-completeness", "blocking"),
                ("artifact-completeness", "blocking"),
                ("review-state-drift", "blocking"),
                ("review-state-drift", "blocking"),
            ]
        );
        assert!(!result.clean);
    }

    // --- scenario open questions ----------------------------------------------

    const CLEAN_REVIEW: &str = "  last-run: 2026-07-10T00:00:00Z\n  reviewed-against: abc\n  must-violations: 0\n  should-violations: 0\n  low-confidence: 0\n  blocking: false";

    const SCENARIO_ASKING: &str = "---\nsection: Behavior\n---\n\n# Retry on timeout\n\n## Open Questions\n\n- Retry budget per call or per request?\n";

    /// Seed a feature at `status` whose single scenario carries one
    /// unresolved question, with plan/tasks present so completeness and
    /// task-consistency stay quiet and the assertion isolates this family.
    fn seed_with_questioning_scenario(repo: &Path, status: &str) {
        write(repo, &format!("specs/{FEATURE}/spec.md"), &spec(status));
        write(repo, &format!("specs/{FEATURE}/plan.md"), "# Demo Plan\n");
        write(repo, &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        write(
            repo,
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            SCENARIO_ASKING,
        );
    }

    #[test]
    fn scenario_questions_are_blocking_on_a_done_spec() {
        let tmp = tempdir().unwrap();
        seed_with_questioning_scenario(tmp.path(), "done");
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(
            families(&result),
            vec![("scenario-open-questions", "blocking")]
        );
        let message = &result.findings[0].message;
        assert!(
            message.contains("retry-on-timeout"),
            "the finding names the scenario, got: {message}"
        );
    }

    #[test]
    fn scenario_questions_are_advisory_before_done() {
        for status in ["draft", "clarified", "planned", "in-progress"] {
            let tmp = tempdir().unwrap();
            seed_with_questioning_scenario(tmp.path(), status);
            let result = run(&args(), tmp.path()).unwrap();
            assert!(
                families(&result).contains(&("scenario-open-questions", "advisory")),
                "expected an advisory finding at {status}, got {:?}",
                families(&result)
            );
        }
    }

    #[test]
    fn a_done_spec_predating_this_check_is_not_grandfathered() {
        // Unlike review-state drift, where an absent `review.md` marks
        // a spec as predating that feature, an unresolved scenario question
        // is a present-tense defect whenever it arrived (spec 046).
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            &spec("done"),
        );
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/plan.md"),
            "# Demo Plan\n",
        );
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            SCENARIO_ASKING,
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            families(&result).contains(&("scenario-open-questions", "blocking")),
            "no review block must not exempt the scenario check, got {:?}",
            families(&result)
        );
    }

    #[test]
    fn an_unparseable_scenario_produces_no_blocking_finding() {
        // The gate has the matching test; this pins the finding half of
        // the same rule. Nothing can be proven about the questions of a
        // scenario whose frontmatter will not parse, so it contributes none
        // and raises no finding (spec 046). That is not the unreadable-
        // artifact case `record_unreadable_artifact` makes blocking at
        // `done`: this file reads as text.
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            &spec("done"),
        );
        seed_review(tmp.path(), CLEAN_REVIEW);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/plan.md"),
            "# Demo Plan\n",
        );
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            "---\nsection: Behavior\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            !families(&result)
                .iter()
                .any(|(f, _)| *f == "scenario-open-questions"),
            "got {:?}",
            families(&result)
        );
    }

    // --- link-adjacent drift ---------------------------------------------------

    const SCENARIO_SETTLED: &str = "---\nsection: Behavior\n---\n\n# Retry on timeout\n\n## Open Questions\n\n*None — captured during scenario authoring.*\n";

    /// Seed an `in-progress` feature whose one scenario carries no questions,
    /// with `plan.md` supplied by the test. `in-progress` keeps review drift
    /// exempt and lets the scenario→task mapping stay satisfied, so the
    /// assertions isolate this family.
    fn seed_for_drift(repo: &Path, plan_body: &str) {
        write(
            repo,
            &format!("specs/{FEATURE}/spec.md"),
            &spec("in-progress"),
        );
        seed_review(repo, CLEAN_REVIEW);
        write(repo, &format!("specs/{FEATURE}/plan.md"), plan_body);
        write(repo, &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        write(
            repo,
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            SCENARIO_SETTLED,
        );
    }

    fn drift(result: &Checked) -> Vec<&ArtifactFinding> {
        result
            .findings
            .iter()
            .filter(|f| f.family == "link-adjacent-drift")
            .collect()
    }

    #[test]
    fn a_stale_open_question_claim_yields_an_advisory_finding() {
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nThe [retry scenario](scenarios/retry-on-timeout.md) still has an open question.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        let found = drift(&result);
        assert_eq!(found.len(), 1, "{:?}", result.findings);
        // AC7: advisory, never blocking.
        assert_eq!(found[0].severity, AnalyzeSeverity::Advisory);
        // AC4: the citing file and line, the target, and the contradicting state.
        assert_eq!(found[0].path, "specs/042-demo/plan.md");
        let message = &found[0].message;
        assert!(message.contains("line 3"), "{message}");
        assert!(
            message.contains("specs/042-demo/scenarios/retry-on-timeout.md"),
            "{message}"
        );
        assert!(message.contains("zero open questions"), "{message}");
        assert!(message.contains("`open question`"), "{message}");
    }

    #[test]
    fn prose_matching_its_link_targets_produces_nothing() {
        // AC5, and the result that has to stay quiet for the check to be
        // worth running.
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nThe [retry scenario](scenarios/retry-on-timeout.md) is settled.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(drift(&result).is_empty(), "{:?}", result.findings);
        assert!(result.skipped.is_empty(), "{:?}", result.skipped);
    }

    #[test]
    fn a_multi_link_block_fires_only_for_the_contradicting_target() {
        // AC12: evaluation is per link.
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\n- The [asking one](scenarios/asking.md) and the \
             [settled one](scenarios/retry-on-timeout.md) still have an open question.\n",
        );
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/scenarios/asking.md"),
            "---\nsection: Behavior\n---\n\n# Asking\n\n## Open Questions\n\n- Which budget?\n",
        );
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/tasks.md"),
            "# T\n\n## 1. Both\n\n- [ ] `scenarios/retry-on-timeout.md` and `scenarios/asking.md`\n\n- **Done when**: done.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        let found = drift(&result);
        assert_eq!(found.len(), 1, "{:?}", result.findings);
        assert!(
            found[0].message.contains("retry-on-timeout.md"),
            "only the settled target contradicts: {}",
            found[0].message
        );
    }

    #[test]
    fn a_tell_in_an_exempt_context_produces_no_finding() {
        // AC13: fenced code, HTML comment, blockquote, inline code span.
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\n\
             ```\n[a](scenarios/retry-on-timeout.md) is still open\n```\n\n\
             <!-- [b](scenarios/retry-on-timeout.md) is still open -->\n\n\
             > [c](scenarios/retry-on-timeout.md) is still open\n\n\
             The [d](scenarios/retry-on-timeout.md) tell `still open` sits in code font.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(drift(&result).is_empty(), "{:?}", result.findings);
    }

    #[test]
    fn an_implementation_tell_against_a_scenario_is_skipped_not_flagged() {
        // AC14 applying AC9: a scenario carries no lifecycle status, so a
        // tell needing one has nothing to be judged against.
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nThe [retry scenario](scenarios/retry-on-timeout.md) is not yet implemented.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(drift(&result).is_empty(), "{:?}", result.findings);
        assert_eq!(result.skipped.len(), 1, "{:?}", result.skipped);
        assert_eq!(result.skipped[0].family, "link-adjacent-drift");
        assert_eq!(result.skipped[0].reason, "no-readable-state");
        assert_eq!(
            result.skipped[0].path,
            "specs/042-demo/scenarios/retry-on-timeout.md"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_sibling_is_skipped_not_read_through() {
        // Scenario sibling-symlink-trust-boundary. Lexical resolution keeps a
        // link *target* from escaping; this covers the other half — a link
        // committed inside the feature dir pointing outside it. The check must
        // report it as unexaminable, never follow it.
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nThe [linked](scenarios/linked.md) question is still open.\n",
        );
        let outside = tmp.path().join("outside-the-feature.md");
        std::fs::write(&outside, "secret\n").unwrap();
        std::os::unix::fs::symlink(
            &outside,
            tmp.path()
                .join(format!("specs/{FEATURE}/scenarios/linked.md")),
        )
        .unwrap();

        let result = run(&args(), tmp.path()).unwrap();
        assert!(drift(&result).is_empty(), "{:?}", result.findings);
        let skipped: Vec<_> = result
            .skipped
            .iter()
            .filter(|s| {
                s.family == "link-adjacent-drift" && s.path.ends_with("scenarios/linked.md")
            })
            .collect();
        assert_eq!(skipped.len(), 1, "{:?}", result.skipped);
        assert_eq!(skipped[0].reason, "target-unparseable");
        // The escape stays closed in the other direction too: a link whose
        // target climbs out lexically is refused before any probe.
        assert_eq!(
            resolve_sibling(
                "../../../etc/passwd",
                &tmp.path().join(format!("specs/{FEATURE}/scenarios")),
                &tmp.path().join(format!("specs/{FEATURE}")),
            ),
            None
        );
    }

    #[test]
    fn a_missing_target_is_skipped_not_flagged() {
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nThe [gone](scenarios/gone.md) question is still open.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(drift(&result).is_empty(), "{:?}", result.findings);
        assert_eq!(result.skipped.len(), 1, "{:?}", result.skipped);
        assert_eq!(result.skipped[0].reason, "target-missing");
        // The honesty contract: nothing was found, and the result says the
        // subject could not be examined rather than reading as clean.
        assert!(result.clean, "no finding was produced");
    }

    /// The gate this closes. `scenario-open-questions` is blocking at `done`,
    /// but an unreadable scenario contributed no questions and — as a skip —
    /// no finding, so a scenario carrying unresolved questions that happens
    /// not to parse passed the gate built to catch exactly that.
    #[test]
    fn an_unreadable_artifact_blocks_a_done_spec() {
        let tmp = tempdir().unwrap();
        seed_feature(tmp.path(), "done", Some(CLEAN_REVIEW), Some(CLEAN_ANALYZE));
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/plan.md"),
            "# Plan\n\nNothing to see.\n",
        );
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        // Creates scenarios/ so the unreadable file below has a home.
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            SCENARIO_SETTLED,
        );
        fs::write(
            tmp.path()
                .join(format!("specs/{FEATURE}/scenarios/broken.md")),
            [0xff, 0xfe, 0xfd],
        )
        .unwrap();
        let result = run(&args(), tmp.path()).unwrap();

        let blocking: Vec<_> = result
            .findings
            .iter()
            .filter(|f| {
                f.severity == AnalyzeSeverity::Blocking && f.message.contains("unreadable artifact")
            })
            .collect();
        assert!(!blocking.is_empty(), "{:?}", result.findings);
        assert!(
            blocking
                .iter()
                .all(|f| f.path == "specs/042-demo/scenarios/broken.md")
        );
        // It is a defect now, not an unknown: it must not also be counted as
        // unexamined, or one file would be both.
        assert!(
            !result
                .skipped
                .iter()
                .any(|s| s.reason == "artifact-unreadable"),
            "{:?}",
            result.skipped
        );
    }

    /// `plan-consistency` names a `plan.md` it could not read under its own
    /// family (spec 067 task 31, `QUAL-CLAIM-001` from 000's review): below
    /// `done` a skipped target, where it used to return silently, so the plan
    /// the family never examined read as examined and clean there.
    #[test]
    fn an_unreadable_plan_is_skipped_under_plan_consistency() {
        let tmp = tempdir().unwrap();
        seed_for_drift(tmp.path(), "# Plan\n");
        fs::write(
            tmp.path().join(format!("specs/{FEATURE}/plan.md")),
            [0xff, 0xfe, 0xfd],
        )
        .unwrap();
        let result = run_every_family(&args(), tmp.path()).unwrap();
        assert!(
            result.skipped.iter().any(|s| s.family == "plan-consistency"
                && s.reason == "artifact-unreadable"
                && s.path == "specs/042-demo/plan.md"),
            "{:?}",
            result.skipped
        );
        assert!(
            !result
                .findings
                .iter()
                .any(|f| f.family == "plan-consistency"),
            "{:?}",
            result.findings
        );
    }

    /// At `done` the same plan is a blocking finding under `plan-consistency`,
    /// as every family's unreadable artifact is ([`record_unreadable_artifact`]).
    #[test]
    fn an_unreadable_plan_blocks_a_done_spec_under_plan_consistency() {
        let tmp = tempdir().unwrap();
        seed_feature(tmp.path(), "done", Some(CLEAN_REVIEW), Some(CLEAN_ANALYZE));
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        fs::write(
            tmp.path().join(format!("specs/{FEATURE}/plan.md")),
            [0xff, 0xfe, 0xfd],
        )
        .unwrap();
        let result = run_every_family(&args(), tmp.path()).unwrap();
        assert!(
            result
                .findings
                .iter()
                .any(|f| f.family == "plan-consistency"
                    && f.severity == AnalyzeSeverity::Blocking
                    && f.message.contains("unreadable artifact")
                    && f.path == "specs/042-demo/plan.md"),
            "{:?}",
            result.findings
        );
        assert!(
            !result
                .skipped
                .iter()
                .any(|s| s.family == "plan-consistency"),
            "{:?}",
            result.skipped
        );
    }

    /// A `tasks.md` that is not UTF-8 is an unreadable artifact, as `plan.md`
    /// is (067's AC3), never an abort of the run: below `done` a skipped
    /// target under `task-consistency`.
    #[test]
    fn an_unreadable_tasks_file_is_skipped_below_done_not_an_abort() {
        let tmp = tempdir().unwrap();
        seed_for_drift(tmp.path(), "# Plan\n");
        fs::write(
            tmp.path().join(format!("specs/{FEATURE}/tasks.md")),
            [0xff, 0xfe, 0xfd],
        )
        .unwrap();
        let result = run_every_family(&args(), tmp.path()).unwrap();
        assert!(
            result.skipped.iter().any(|s| s.family == "task-consistency"
                && s.reason == "artifact-unreadable"
                && s.path == "specs/042-demo/tasks.md"),
            "{:?}",
            result.skipped
        );
    }

    /// At `done` the same `tasks.md` is a blocking finding under
    /// `task-consistency`, and the run still returns a result.
    #[test]
    fn an_unreadable_tasks_file_blocks_a_done_spec_under_task_consistency() {
        let tmp = tempdir().unwrap();
        seed_feature(tmp.path(), "done", Some(CLEAN_REVIEW), Some(CLEAN_ANALYZE));
        fs::write(
            tmp.path().join(format!("specs/{FEATURE}/tasks.md")),
            [0xff, 0xfe, 0xfd],
        )
        .unwrap();
        let result = run_every_family(&args(), tmp.path()).unwrap();
        assert!(
            result
                .findings
                .iter()
                .any(|f| f.family == "task-consistency"
                    && f.severity == AnalyzeSeverity::Blocking
                    && f.message.contains("unreadable artifact")
                    && f.path == "specs/042-demo/tasks.md"),
            "{:?}",
            result.findings
        );
        assert!(
            !result
                .skipped
                .iter()
                .any(|s| s.family == "task-consistency"),
            "{:?}",
            result.skipped
        );
    }

    /// Below `done` it stays a skipped target: the questions check is advisory
    /// there, the spec is in flight, and an unreadable artifact mid-work is a
    /// state to report rather than a gate to fail.
    #[test]
    fn an_unreadable_artifact_below_done_is_still_only_skipped() {
        let tmp = tempdir().unwrap();
        seed_for_drift(tmp.path(), "# Plan\n\nNothing to see.\n");
        fs::write(
            tmp.path()
                .join(format!("specs/{FEATURE}/scenarios/broken.md")),
            [0xff, 0xfe, 0xfd],
        )
        .unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            !result
                .findings
                .iter()
                .any(|f| f.message.contains("unreadable artifact")),
            "{:?}",
            result.findings
        );
        assert!(
            result
                .skipped
                .iter()
                .any(|s| s.reason == "artifact-unreadable")
        );
    }

    /// The paths `scenario-open-questions` records as unreadable, in order.
    fn unreadable_scenario_paths(skipped: &[SkippedTarget]) -> Vec<String> {
        skipped
            .iter()
            .filter(|s| s.family == "scenario-open-questions" && s.reason == "artifact-unreadable")
            .map(|s| s.path.clone())
            .collect()
    }

    /// An unreadable scenario is recorded at the file the shared listing
    /// named, its extension's case included, never at one rebuilt from its
    /// slug (spec 046, task 12).
    #[test]
    fn an_unreadable_scenario_is_recorded_at_its_listed_name() {
        let tmp = tempdir().unwrap();
        seed_for_drift(tmp.path(), "# Plan\n\nNothing to see.\n");
        fs::write(
            tmp.path()
                .join(format!("specs/{FEATURE}/scenarios/Broken.MD")),
            [0xff, 0xfe, 0xfd],
        )
        .unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(
            unreadable_scenario_paths(&result.skipped),
            [format!("specs/{FEATURE}/scenarios/Broken.MD")],
            "{:?}",
            result.skipped
        );
    }

    /// A dangling `.md` link is no regular file, so the shared listing does not
    /// offer it as a scenario: it is recorded at its own path as an unreadable
    /// target under `scenario-open-questions` and under the families that scan
    /// scenarios, never dropped (scenario `unreadable-scenario-is-reported`).
    #[cfg(unix)]
    #[test]
    fn a_dangling_scenario_link_is_recorded_as_unreadable() {
        let tmp = tempdir().unwrap();
        seed_for_drift(tmp.path(), "# Plan\n\nNothing to see.\n");
        let link = tmp
            .path()
            .join(format!("specs/{FEATURE}/scenarios/dangling.md"));
        std::os::unix::fs::symlink(tmp.path().join("gone"), &link).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        let path = format!("specs/{FEATURE}/scenarios/dangling.md");
        assert_eq!(
            unreadable_scenario_paths(&result.skipped),
            std::slice::from_ref(&path),
            "{:?}",
            result.skipped
        );
        assert!(
            result
                .skipped
                .iter()
                .any(|s| s.family == "link-adjacent-drift"
                    && s.reason == "artifact-unreadable"
                    && s.path == path),
            "{:?}",
            result.skipped
        );
        for family in ["body-path-existence", "line-number-citations"] {
            assert!(
                result.skipped.iter().any(|s| s.family == family
                    && s.reason == "artifact-unreadable"
                    && s.path == path),
                "{family}: {:?}",
                result.skipped
            );
        }
    }

    /// At `done` the dangling link is a blocking finding, as an unreadable
    /// scenario file is.
    #[cfg(unix)]
    #[test]
    fn a_dangling_scenario_link_blocks_a_done_spec() {
        let tmp = tempdir().unwrap();
        seed_feature(tmp.path(), "done", Some(CLEAN_REVIEW), Some(CLEAN_ANALYZE));
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        let dir = tmp.path().join(format!("specs/{FEATURE}/scenarios"));
        fs::create_dir_all(&dir).unwrap();
        std::os::unix::fs::symlink(tmp.path().join("gone"), dir.join("dangling.md")).unwrap();
        let result = run_every_family(&args(), tmp.path()).unwrap();
        assert!(
            result
                .findings
                .iter()
                .any(|f| f.family == "scenario-open-questions"
                    && f.severity == AnalyzeSeverity::Blocking
                    && f.message.contains("unreadable artifact")
                    && f.path == format!("specs/{FEATURE}/scenarios/dangling.md")),
            "{:?}",
            result.findings
        );
        for family in [
            "link-adjacent-drift",
            "body-path-existence",
            "line-number-citations",
        ] {
            assert!(
                result.findings.iter().any(|f| f.family == family
                    && f.severity == AnalyzeSeverity::Blocking
                    && f.message.contains("unreadable artifact")
                    && f.path == format!("specs/{FEATURE}/scenarios/dangling.md")),
                "{family}: {:?}",
                result.findings
            );
        }
    }

    /// A `review.md` that exists but will not parse is no never-run state: at
    /// `done` it blocks, below `done` it is a skipped target, both under
    /// `review-state-drift`; an absent one keeps the grandfather exemption.
    #[test]
    fn an_unparseable_review_record_is_recorded_as_unreadable() {
        let broken = "---\nspec: 042-demo\nreview: [unclosed\n---\n\n# Review\n";
        let path = format!("specs/{FEATURE}/review.md");

        let tmp = tempdir().unwrap();
        seed_feature(tmp.path(), "done", None, Some(CLEAN_ANALYZE));
        write(tmp.path(), &path, broken);
        let done = run_every_family(&args(), tmp.path()).unwrap();
        assert!(
            done.findings
                .iter()
                .any(|f| f.family == "review-state-drift"
                    && f.severity == AnalyzeSeverity::Blocking
                    && f.message.contains("unreadable artifact")
                    && f.path == path),
            "{:?}",
            done.findings
        );

        let tmp = tempdir().unwrap();
        seed_feature(tmp.path(), "in-progress", None, None);
        write(tmp.path(), &path, broken);
        let early = run(&args(), tmp.path()).unwrap();
        assert!(
            early
                .skipped
                .iter()
                .any(|s| s.family == "review-state-drift"
                    && s.reason == "artifact-unreadable"
                    && s.path == path),
            "{:?}",
            early.skipped
        );

        let tmp = tempdir().unwrap();
        seed_feature(tmp.path(), "done", None, Some(CLEAN_ANALYZE));
        let absent = run_every_family(&args(), tmp.path()).unwrap();
        assert!(
            absent
                .findings
                .iter()
                .all(|f| f.family != "review-state-drift"),
            "{:?}",
            absent.findings
        );
        assert!(
            absent
                .skipped
                .iter()
                .all(|s| s.family != "review-state-drift"),
            "{:?}",
            absent.skipped
        );
    }

    /// A dangling `data-model.md` or `research.md` link is an entry the
    /// families that read it cannot read, so below `done` each records it as an
    /// unreadable target, never dropping it unseen.
    #[cfg(unix)]
    #[test]
    fn a_dangling_optional_artifact_link_is_recorded_as_unreadable() {
        for name in ["data-model.md", "research.md"] {
            let tmp = tempdir().unwrap();
            seed_for_drift(tmp.path(), "# Plan\n\nNothing to see.\n");
            let link = tmp.path().join(format!("specs/{FEATURE}/{name}"));
            std::os::unix::fs::symlink(tmp.path().join("gone"), &link).unwrap();
            let result = run(&args(), tmp.path()).unwrap();
            let path = format!("specs/{FEATURE}/{name}");
            let families: &[&str] = if name == "research.md" {
                &["line-number-citations"]
            } else {
                &["body-path-existence", "line-number-citations"]
            };
            for family in families {
                assert!(
                    result.skipped.iter().any(|s| s.family == *family
                        && s.reason == "artifact-unreadable"
                        && s.path == path),
                    "{name} {family}: {:?}",
                    result.skipped
                );
            }
        }
    }

    /// At `done` the same dangling link is a blocking finding, not a clean
    /// read.
    #[cfg(unix)]
    #[test]
    fn a_dangling_optional_artifact_link_blocks_a_done_spec() {
        for name in ["data-model.md", "research.md"] {
            let tmp = tempdir().unwrap();
            seed_feature(tmp.path(), "done", Some(CLEAN_REVIEW), Some(CLEAN_ANALYZE));
            write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
            let link = tmp.path().join(format!("specs/{FEATURE}/{name}"));
            std::os::unix::fs::symlink(tmp.path().join("gone"), &link).unwrap();
            let result = run_every_family(&args(), tmp.path()).unwrap();
            let path = format!("specs/{FEATURE}/{name}");
            let families: &[&str] = if name == "research.md" {
                &["line-number-citations"]
            } else {
                &["body-path-existence", "line-number-citations"]
            };
            for family in families {
                assert!(
                    result.findings.iter().any(|f| f.family == *family
                        && f.severity == AnalyzeSeverity::Blocking
                        && f.message.contains("unreadable artifact")
                        && f.path == path),
                    "{name} {family}: {:?}",
                    result.findings
                );
            }
        }
    }

    /// A dangling `plan.md` or `tasks.md` link is an artifact
    /// `link-adjacent-drift` scans and cannot read, so below `done` it records
    /// it as an unreadable target, as the families that read it beside it do,
    /// never dropping it unseen (`QUAL-CLAIM-001`).
    #[cfg(unix)]
    #[test]
    fn a_dangling_scanned_artifact_link_is_recorded_as_unreadable() {
        for name in ["plan.md", "tasks.md"] {
            let tmp = tempdir().unwrap();
            seed_for_drift(tmp.path(), "# Plan\n\nNothing to see.\n");
            let link = tmp.path().join(format!("specs/{FEATURE}/{name}"));
            fs::remove_file(&link).unwrap();
            std::os::unix::fs::symlink(tmp.path().join("gone"), &link).unwrap();
            let result = run(&args(), tmp.path()).unwrap();
            let path = format!("specs/{FEATURE}/{name}");
            assert!(
                result
                    .skipped
                    .iter()
                    .any(|s| s.family == "link-adjacent-drift"
                        && s.reason == "artifact-unreadable"
                        && s.path == path),
                "{name}: {:?}",
                result.skipped
            );
        }
    }

    /// At `done` the same dangling link is a blocking `link-adjacent-drift`
    /// finding, not a clean scan.
    #[cfg(unix)]
    #[test]
    fn a_dangling_scanned_artifact_link_blocks_a_done_spec() {
        for name in ["plan.md", "tasks.md"] {
            let tmp = tempdir().unwrap();
            seed_feature(tmp.path(), "done", Some(CLEAN_REVIEW), Some(CLEAN_ANALYZE));
            write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
            let link = tmp.path().join(format!("specs/{FEATURE}/{name}"));
            if link.symlink_metadata().is_ok() {
                fs::remove_file(&link).unwrap();
            }
            std::os::unix::fs::symlink(tmp.path().join("gone"), &link).unwrap();
            let result = run_every_family(&args(), tmp.path()).unwrap();
            let path = format!("specs/{FEATURE}/{name}");
            assert!(
                result
                    .findings
                    .iter()
                    .any(|f| f.family == "link-adjacent-drift"
                        && f.severity == AnalyzeSeverity::Blocking
                        && f.message.contains("unreadable artifact")
                        && f.path == path),
                "{name}: {:?}",
                result.findings
            );
        }
    }

    /// A `scenarios/` that refuses a listing is recorded as the directory
    /// itself, never as a file under it (spec 046, task 12).
    #[cfg(unix)]
    #[test]
    fn a_scenarios_directory_that_refuses_a_listing_is_recorded_as_itself() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempdir().unwrap();
        seed_for_drift(tmp.path(), "# Plan\n\nNothing to see.\n");
        let dir = tmp.path().join(format!("specs/{FEATURE}/scenarios"));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o000)).unwrap();
        let unlistable = fs::read_dir(&dir).is_err();
        let result = run(&args(), tmp.path());
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        // A test that cannot make its subject must fail, never pass unrun.
        assert!(
            unlistable,
            "permissions do not bind (running as root?): no directory can be made unlistable"
        );
        let result = result.unwrap();
        assert_eq!(
            unreadable_scenario_paths(&result.skipped),
            [format!("specs/{FEATURE}/scenarios")],
            "{:?}",
            result.skipped
        );
    }

    /// Each other family that reads scenarios records a `scenarios/` that
    /// refuses a listing too, as the directory itself, never reading it as one
    /// with no scenarios (`QUAL-CLAIM-001`; task 81).
    #[cfg(unix)]
    #[test]
    fn a_scenarios_directory_that_refuses_a_listing_is_recorded_by_each_family_reading_scenarios() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempdir().unwrap();
        seed_for_drift(tmp.path(), "# Plan\n\nNothing to see.\n");
        let dir = tmp.path().join(format!("specs/{FEATURE}/scenarios"));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o000)).unwrap();
        let unlistable = fs::read_dir(&dir).is_err();
        let result = run(&args(), tmp.path());
        // Restore before asserting, so a failure cannot leave the tempdir
        // undeletable.
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        // A test that cannot make its subject must fail, never pass unrun.
        assert!(
            unlistable,
            "permissions do not bind (running as root?): no directory can be made unlistable"
        );
        let result = result.unwrap();
        let path = format!("specs/{FEATURE}/scenarios");
        for family in [
            "link-adjacent-drift",
            "body-path-existence",
            "line-number-citations",
            "scenario-consistency",
        ] {
            assert!(
                result.skipped.iter().any(|s| s.family == family
                    && s.reason == "artifact-unreadable"
                    && s.path == path),
                "{family}: {:?}",
                result.skipped
            );
        }
    }

    /// At `done` each such family's record of that directory blocks.
    #[cfg(unix)]
    #[test]
    fn a_scenarios_directory_that_refuses_a_listing_blocks_a_done_spec_in_each_family() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempdir().unwrap();
        seed_feature(tmp.path(), "done", Some(CLEAN_REVIEW), Some(CLEAN_ANALYZE));
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            SCENARIO_SETTLED,
        );
        let dir = tmp.path().join(format!("specs/{FEATURE}/scenarios"));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o000)).unwrap();
        let unlistable = fs::read_dir(&dir).is_err();
        let result = run_every_family(&args(), tmp.path());
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(
            unlistable,
            "permissions do not bind (running as root?): no directory can be made unlistable"
        );
        let result = result.unwrap();
        let path = format!("specs/{FEATURE}/scenarios");
        for family in [
            "link-adjacent-drift",
            "body-path-existence",
            "line-number-citations",
            "scenario-consistency",
        ] {
            assert!(
                result.findings.iter().any(|f| f.family == family
                    && f.severity == AnalyzeSeverity::Blocking
                    && f.message.contains("unreadable artifact")
                    && f.path == path),
                "{family}: {:?}",
                result.findings
            );
        }
    }

    #[test]
    fn an_unreadable_citing_artifact_is_recorded_not_dropped() {
        // The citing side of QUAL-CLAIM-001: a scanned artifact the family
        // could not read must not leave a partially-scanned feature looking
        // exactly like a fully-scanned clean one.
        let tmp = tempdir().unwrap();
        seed_for_drift(tmp.path(), "# Plan\n\nNothing to see.\n");
        // Invalid UTF-8 is the reachable form of unreadable here.
        fs::write(
            tmp.path()
                .join(format!("specs/{FEATURE}/scenarios/broken.md")),
            [0xff, 0xfe, 0xfd],
        )
        .unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert!(drift(&result).is_empty(), "{:?}", result.findings);
        // Scoped by family: one unreadable file is legitimately skipped by
        // every family whose subject it is, which is what `family` on
        // SkippedTarget distinguishes. `scenario-open-questions` also records
        // it (asserted below) — two records of one file, not a duplicate.
        let skips: Vec<_> = result
            .skipped
            .iter()
            .filter(|s| s.reason == "artifact-unreadable" && s.family == "link-adjacent-drift")
            .collect();
        assert_eq!(skips.len(), 1, "{:?}", result.skipped);
        assert_eq!(skips[0].path, "specs/042-demo/scenarios/broken.md");

        // The same file is the scenario-question collector's subject too, and
        // it yields no questions — so without this record the family would
        // report clean over a scenario it never read (QUAL-CLAIM-001).
        let scenario_skips: Vec<_> = result
            .skipped
            .iter()
            .filter(|s| s.family == "scenario-open-questions")
            .collect();
        assert_eq!(scenario_skips.len(), 1, "{:?}", result.skipped);
        assert_eq!(scenario_skips[0].reason, "artifact-unreadable");
        assert_eq!(scenario_skips[0].path, "specs/042-demo/scenarios/broken.md");
    }

    #[test]
    fn cross_feature_and_external_links_are_out_of_scope() {
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nSee [other](../099-other/spec.md) and [web](https://example.com/x) \
             — the question is still open.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(drift(&result).is_empty(), "{:?}", result.findings);
        assert!(
            result.skipped.is_empty(),
            "a non-sibling is not a skipped target: {:?}",
            result.skipped
        );
    }

    #[test]
    fn every_artifact_kind_in_the_feature_directory_is_scanned() {
        // AC6: spec.md, plan.md, tasks.md, scenarios/*.md.
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nThe [scenario](scenarios/retry-on-timeout.md) still has an open question.\n",
        );
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            &format!(
                "{}\nThe [scenario](scenarios/retry-on-timeout.md) still has an open question.\n",
                spec("in-progress")
            ),
        );
        seed_review(tmp.path(), CLEAN_REVIEW);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/tasks.md"),
            "# T\n\n## 1. Retry\n\n- [ ] The [scenario](scenarios/retry-on-timeout.md) still has an open question.\n\n- **Done when**: done.\n",
        );
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            "---\nsection: Behavior\n---\n\n# Retry on timeout\n\nThe [spec](../spec.md) still has an open question.\n\n## Open Questions\n\n*None — captured during scenario authoring.*\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        let citing: Vec<&str> = drift(&result).iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            citing,
            vec![
                "specs/042-demo/spec.md",
                "specs/042-demo/plan.md",
                "specs/042-demo/tasks.md",
                "specs/042-demo/scenarios/retry-on-timeout.md",
            ],
            "{:?}",
            result.findings
        );
    }

    #[test]
    fn repeat_runs_produce_identical_findings_and_skips() {
        // AC8. Nothing on this path reads wall-clock time or raw directory
        // order, so two runs over an unchanged tree must agree exactly.
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nThe [retry scenario](scenarios/retry-on-timeout.md) still has an open question, \
             and the [gone one](scenarios/gone.md) is not yet built.\n",
        );
        let first = run(&args(), tmp.path()).unwrap();
        let second = run(&args(), tmp.path()).unwrap();
        assert_eq!(first.findings, second.findings);
        assert_eq!(first.skipped, second.skipped);
        assert!(
            !first.findings.is_empty(),
            "the fixture must produce output"
        );
        assert!(!first.skipped.is_empty(), "the fixture must produce skips");
    }

    #[test]
    fn a_changed_section_behind_a_working_link_is_not_flagged() {
        // The recorded non-goal: the link resolves, but the cited section no
        // longer says what the prose claims. Verifying that needs a fragment
        // anchor or semantic reading, so the check has no opinion.
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nSee the note in [tasks](tasks.md) about the retry budget.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(drift(&result).is_empty(), "{:?}", result.findings);
    }

    #[test]
    fn no_new_family_can_block_a_gate() {
        // AC7 as an invariant rather than a per-test assertion.
        let tmp = tempdir().unwrap();
        seed_for_drift(
            tmp.path(),
            "# Plan\n\nThe [retry scenario](scenarios/retry-on-timeout.md) still has an open question.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            result
                .findings
                .iter()
                .filter(|f| f.family == "link-adjacent-drift")
                .all(|f| f.severity == AnalyzeSeverity::Advisory),
            "{:?}",
            result.findings
        );
    }

    // --- criterion path existence ----------------------------------------------

    /// A spec at `status` whose Acceptance Criteria section is supplied by the
    /// test, with plan/tasks present so the other families stay quiet.
    fn unticked_findings(status: &str, criteria: &str) -> Vec<ArtifactFinding> {
        let tmp = tempfile::tempdir().unwrap();
        seed_with_criteria(tmp.path(), status, criteria);
        run(
            &CheckArtifactsArgs {
                feature: FEATURE.to_string(),
            },
            tmp.path(),
        )
        .unwrap()
        .findings
        .into_iter()
        .filter(|finding| finding.message.starts_with("criterion drift"))
        .collect()
    }

    /// `done` says each is verified, whether or not a review record exists.
    #[test]
    fn a_done_spec_with_an_unticked_criterion_has_drifted() {
        let findings = unticked_findings("done", "- [x] AC1: one\n- [ ] AC2: two\n- [ ] three\n");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].family, "review-state-drift");
        assert_eq!(findings[0].severity, AnalyzeSeverity::Blocking);
        assert!(
            findings[0].message.contains("AC2, three"),
            "{}",
            findings[0].message
        );
    }

    #[test]
    fn a_done_spec_with_every_criterion_ticked_has_not() {
        assert_eq!(unticked_findings("done", "- [x] AC1: one\n"), []);
    }

    #[test]
    fn an_unticked_criterion_below_done_is_work_in_hand() {
        assert_eq!(unticked_findings("in-progress", "- [ ] AC1: one\n"), []);
    }

    fn seed_with_criteria(repo: &Path, status: &str, criteria: &str) {
        write(
            repo,
            &format!("specs/{FEATURE}/spec.md"),
            &format!("{}\n## Acceptance Criteria\n\n{criteria}", spec(status)),
        );
        write(repo, &format!("specs/{FEATURE}/plan.md"), "# Demo Plan\n");
        write(repo, &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
    }

    /// A minimal **Shared Files** manifest, enough for `adopter_destinations`
    /// to derive from. Mirrors the real table's two-column shape.
    fn seed_manifest(repo: &Path) {
        write(
            repo,
            "framework/bootstrap/ductus.md",
            "# ductus\n\n## Shared Files\n\n\
             | Source Path | Destination Path |\n\
             | --- | --- |\n\
             | `framework/constitution.md` | `.ductus/constitution.md` |\n\
             | `framework/templates/spec/spec.md` | `specs/templates/spec.md` |\n\
             | `framework/rules/security-backend.md` | `specs/rules/security-backend.md` |\n",
        );
    }

    /// The helper normalizes its own candidate rather than trusting the
    /// caller to. Both call sites reach it differently:
    /// `criterion-path-existence` passes an already-trimmed span, so it was
    /// never affected; `check-orphaned-references` passes the raw target, and
    /// a directory written with its trailing slash — which is how prose
    /// normally spells one — built the prefix `specs/rules//` and matched
    /// nothing, so a reference to a shipped directory was reported as local
    /// breakage on every run.
    #[test]
    fn ships_to_adopter_matches_a_directory_written_with_a_trailing_slash() {
        let destinations: BTreeSet<String> = [
            "specs/rules/security-backend.md".to_string(),
            "specs/templates/spec.md".to_string(),
            ".ductus/constitution.md".to_string(),
        ]
        .into_iter()
        .collect();

        // The regression: both spellings of a shipped directory must match.
        assert!(ships_to_adopter(&destinations, "specs/rules"));
        assert!(
            ships_to_adopter(&destinations, "specs/rules/"),
            "a trailing slash must not defeat the directory prefix test"
        );
        assert!(ships_to_adopter(&destinations, "specs/templates/"));

        // Exact destinations still match, with or without stray slashes.
        assert!(ships_to_adopter(&destinations, ".ductus/constitution.md"));

        // And a directory this repo does not ship into still does not match,
        // so the normalization widened nothing.
        assert!(!ships_to_adopter(&destinations, "specs/scenarios/"));
        assert!(!ships_to_adopter(&destinations, "runtime/src/"));
    }

    #[test]
    fn a_path_this_repo_ships_to_adopters_is_skipped_not_flagged() {
        // Scenario criterion-adopter-scope-destinations. `root-absent` cannot
        // catch these — `specs` and `.ductus` both exist here — so without the
        // manifest check a framework repo reports a defect for every file it
        // correctly delivers elsewhere.
        for (criterion, subject) in [
            (
                "- [x] A freshly adopted project has the constitution at `.ductus/constitution.md`.\n",
                ".ductus/constitution.md",
            ),
            (
                "- [x] The \"Secure\" principle references `specs/rules/security-backend.md`.\n",
                "specs/rules/security-backend.md",
            ),
            // The directory case: the criterion names a folder that contains
            // manifest destinations rather than being one itself.
            (
                "- [x] Copies spec templates into `specs/templates/`.\n",
                "specs/templates/",
            ),
        ] {
            let tmp = tempdir().unwrap();
            seed_with_criteria(tmp.path(), "done", criterion);
            seed_manifest(tmp.path());
            fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
            let result = run(&args(), tmp.path()).unwrap();
            assert!(
                path_findings(&result).is_empty(),
                "ships to an adopter, must not flag: {criterion} -> {:?}",
                result.findings
            );
            assert!(
                result
                    .skipped
                    .iter()
                    .any(|s| s.reason == "ships-to-adopter" && s.path == subject),
                "the skip must be recorded, not silent: {criterion} -> {:?}",
                result.skipped
            );
        }
    }

    /// The three registry tables `agent_scaffold_destinations` reads, in the
    /// real file's shapes: both agents (`claude`, `pi`), cells carrying a
    /// trailing note, and a formula still holding a placeholder after
    /// substitution.
    const REGISTRY: &str = "## Agent Registry\n\n\
        | `key` | `name` | `config_dir` | `layout` |\n\
        | --- | --- | --- | --- |\n\
        | `claude` | Claude Code | `.claude` | `claude-style` |\n\
        | `pi` | Pi | `.pi` | `pi` |\n\n\
        ### Derived values\n\n\
        | Derived value | Formula |\n\
        | --- | --- |\n\
        | Configure source path | `framework/bootstrap/configure/{key}.md` |\n\n\
        | Derived value | `claude-style` | `pi` |\n\
        | --- | --- | --- |\n\
        | Command/skill path | `{config_dir}/commands/{project}/<name>.md` | `{config_dir}/prompts/{project}-<name>.md` |\n\
        | `ductus` install path | `{config_dir}/commands/ductus.md` | `{config_dir}/prompts/ductus.md` |\n\
        | Settings file | `{config_dir}/settings.local.json` | `{config_dir}/settings.json` (no permission-gating surface) |\n\
        | Native rules file | `CLAUDE.md` | `AGENTS.md` |\n\n\
        ### MCP registration (per-agent)\n\n\
        | `key` | MCP target | scope | mechanism |\n\
        | --- | --- | --- | --- |\n\
        | `claude` | `.mcp.json` | `project-committed` | `write-file` |\n\
        | `pi` | `.pi/extensions/ductus.ts` (the bridge) | `project-local` (gitignored) | `write-file` |\n\n\
        ## Shared Files\n";

    #[test]
    fn the_registry_arm_derives_each_agents_scaffold_paths() {
        // Scenario per-agent-scaffold-paths-ship-to-adopter. Exactly these:
        // the install path and settings file per registered agent, plus the
        // MCP targets. Not the command path (`{project}` and
        // `<name>` survive substitution), not the rules file (a row this
        // arm does not read).
        let got = agent_scaffold_destinations(REGISTRY);
        let want: BTreeSet<String> = [
            ".claude/commands/ductus.md",
            ".claude/settings.local.json",
            ".mcp.json",
            ".pi/extensions/ductus.ts",
            ".pi/prompts/ductus.md",
            ".pi/settings.json",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        assert_eq!(got, want);
    }

    #[test]
    fn a_table_quoted_in_a_fence_or_comment_is_not_the_registry() {
        // The section is read through the shared fence- and comment-aware
        // walker: an example registry row inside a code fence or an HTML
        // comment under the heading describes a shape, and must not ship an
        // agent that is not registered.
        let quoted = REGISTRY.replace(
            "| `pi` | Pi | `.pi` | `pi` |\n",
            "| `pi` | Pi | `.pi` | `pi` |\n\n\
             ```text\n\
             | `key` | `name` | `config_dir` | `layout` |\n\
             | --- | --- | --- | --- |\n\
             | `fenced` | Fenced | `.fenced` | `pi` |\n\
             ```\n\n\
             <!--\n\
             | `key` | `name` | `config_dir` | `layout` |\n\
             | --- | --- | --- | --- |\n\
             | `commented` | Commented | `.commented` | `pi` |\n\
             -->\n",
        );
        let got = agent_scaffold_destinations(&quoted);
        assert!(
            got.iter()
                .all(|p| !p.starts_with(".fenced/") && !p.starts_with(".commented/")),
            "a quoted row was read as a registered agent: {got:?}"
        );
        assert!(got.contains(".pi/prompts/ductus.md"), "{got:?}");
    }

    #[test]
    fn a_missing_registry_table_contributes_nothing_from_its_arm() {
        // Each table is read on its own. Without the registry there is no
        // agent to substitute into the formulas, so the arm is empty; the
        // Derived values and MCP tables alone name no concrete path.
        let without_registry = REGISTRY.replace("## Agent Registry", "## Something Else");
        assert!(agent_scaffold_destinations(&without_registry).is_empty());
        // Without Derived values only the MCP targets remain.
        let without_derived = REGISTRY.replace("### Derived values", "### Not The Table");
        assert_eq!(
            agent_scaffold_destinations(&without_derived),
            [".mcp.json", ".pi/extensions/ductus.ts"]
                .into_iter()
                .map(str::to_string)
                .collect::<BTreeSet<_>>()
        );
    }

    #[test]
    fn the_real_registry_yields_every_agents_scaffold_paths() {
        // The guard against the subject silently narrowing: a change to the
        // bootstrap's table shapes that broke the parse would empty the arm,
        // and the family would go back to flagging 064's install criteria.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let text = fs::read_to_string(root.join("framework/bootstrap/ductus.md")).unwrap();
        let got = agent_scaffold_destinations(&text);
        for path in [
            // 064 AC1/AC3 — the case that surfaced this.
            ".pi/prompts/ductus.md",
            ".pi/settings.json",
            ".pi/extensions/ductus.ts",
            // Claude's paths contribute alongside Pi's.
            ".claude/commands/ductus.md",
            ".claude/settings.local.json",
            ".mcp.json",
        ] {
            assert!(got.contains(path), "missing {path}: {got:?}");
        }
        assert!(
            got.iter().all(|p| !p.contains(['{', '<'])),
            "a placeholder leaked: {got:?}"
        );
    }

    #[test]
    fn a_registered_agents_scaffold_path_is_skipped_not_flagged() {
        // The dogfooded agent's paths (`.pi` exists here, so root-absent does
        // not fire) and Claude's, whose segment exists all the same.
        for (criterion, subject) in [
            (
                "- [x] The self-install lands at `.pi/prompts/ductus.md`.\n",
                ".pi/prompts/ductus.md",
            ),
            (
                "- [x] Pi's settings seed is `.pi/settings.json`.\n",
                ".pi/settings.json",
            ),
            (
                "- [x] The installer lands at `.claude/commands/ductus.md`.\n",
                ".claude/commands/ductus.md",
            ),
        ] {
            let tmp = tempdir().unwrap();
            seed_with_criteria(tmp.path(), "done", criterion);
            write(tmp.path(), "framework/bootstrap/ductus.md", REGISTRY);
            fs::create_dir_all(tmp.path().join(".pi/prompts")).unwrap();
            fs::create_dir_all(tmp.path().join(".claude")).unwrap();
            let result = run(&args(), tmp.path()).unwrap();
            assert!(
                path_findings(&result).is_empty(),
                "ships to an adopter, must not flag: {criterion} -> {:?}",
                result.findings
            );
            assert!(
                result
                    .skipped
                    .iter()
                    .any(|s| s.reason == "ships-to-adopter" && s.path == subject),
                "the skip must be recorded, not silent: {criterion} -> {:?}",
                result.skipped
            );
        }
    }

    #[test]
    fn a_config_dir_path_no_registry_row_derives_still_flags() {
        // The suppression is scoped to derived destinations, not a blanket
        // `{config_dir}/` exemption.
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] The prompt lives at `.pi/prompts/stale-prompt.md`.\n",
        );
        write(tmp.path(), "framework/bootstrap/ductus.md", REGISTRY);
        fs::create_dir_all(tmp.path().join(".pi/prompts")).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(path_findings(&result).len(), 1, "{:?}", result.findings);
    }

    #[test]
    fn the_shared_files_arm_survives_a_missing_registry() {
        // The two arms fail independently: a manifest with Shared Files and
        // no registry still suppresses its rows, while a registry path then
        // flags — reported rather than swallowed.
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] Adopted at `.ductus/constitution.md`; installer at `.pi/prompts/ductus.md`.\n",
        );
        seed_manifest(tmp.path());
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::create_dir_all(tmp.path().join(".pi/prompts")).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        let found = path_findings(&result);
        assert_eq!(found.len(), 1, "{:?}", result.findings);
        assert!(
            found[0]
                .message
                .starts_with("acceptance criterion names `.pi/prompts/ductus.md`"),
            "{found:?}"
        );
        assert!(
            result
                .skipped
                .iter()
                .any(|s| s.reason == "ships-to-adopter" && s.path == ".ductus/constitution.md"),
            "{:?}",
            result.skipped
        );
    }

    #[test]
    fn without_a_manifest_nothing_is_suppressed() {
        // The adopter case: no `framework/bootstrap/ductus.md`, so derivation
        // yields an empty set and the check reports as before. Fails toward
        // reporting, never toward silence.
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] A freshly adopted project has the constitution at `.ductus/constitution.md`.\n",
        );
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(path_findings(&result).len(), 1, "{:?}", result.findings);
        assert!(
            !result
                .skipped
                .iter()
                .any(|s| s.reason == "ships-to-adopter"),
            "{:?}",
            result.skipped
        );
    }

    #[test]
    fn a_genuinely_stale_path_still_flags_alongside_the_manifest() {
        // The suppression must be scoped to declared destinations, not a
        // blanket exemption: a path the manifest does not ship is still drift.
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] The hygiene tool lives at `scripts/lint-ductus-toml.sh`.\n",
        );
        seed_manifest(tmp.path());
        fs::create_dir_all(tmp.path().join("scripts")).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(path_findings(&result).len(), 1, "{:?}", result.findings);
    }

    fn path_findings(result: &Checked) -> Vec<&ArtifactFinding> {
        result
            .findings
            .iter()
            .filter(|f| f.family == "criterion-path-existence")
            .collect()
    }

    /// The originating case: 026's AC5, after `531e3ea` deleted both subjects.
    const ORIGINATING_CRITERION: &str = "- [x] Registry equivalence verifies every entry in `framework/workflows/registry.json` against `scripts/audit/registry-equivalence.sh`\n";

    #[test]
    fn the_originating_case_is_reproduced() {
        // AC18. Both named paths are gone, exactly as they are gone from
        // `ductus` after spec 043 sunset the workflows feature — while their
        // parent trees survive, which is what makes their absence provable
        // rather than merely unknown. The fixture creates `framework/` and
        // `scripts/` for that reason: without them the root-absent rule would
        // (correctly) call the paths unexaminable instead.
        let tmp = tempdir().unwrap();
        seed_with_criteria(tmp.path(), "done", ORIGINATING_CRITERION);
        fs::create_dir_all(tmp.path().join("framework")).unwrap();
        fs::create_dir_all(tmp.path().join("scripts/audit")).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        let found = path_findings(&result);
        assert_eq!(found.len(), 2, "{:?}", result.findings);
        assert!(
            found[0]
                .message
                .contains("framework/workflows/registry.json"),
            "{}",
            found[0].message
        );
        assert!(
            found[1]
                .message
                .contains("scripts/audit/registry-equivalence.sh"),
            "{}",
            found[1].message
        );
        // AC7: advisory, and anchored on the citing spec.
        assert_eq!(found[0].severity, AnalyzeSeverity::Advisory);
        assert_eq!(found[0].path, "specs/042-demo/spec.md");
        // The criterion text is carried so the reader sees which contract broke.
        assert!(found[0].message.contains("Registry equivalence"));
    }

    /// The analysis the pre-`done` gate reads is taken at `in-progress`, so the
    /// family runs there as at `done` (067's
    /// `status-gated-families-are-not-silent`).
    #[test]
    fn an_in_progress_criterion_naming_a_deleted_path_is_a_finding() {
        let tmp = tempdir().unwrap();
        seed_with_criteria(tmp.path(), "in-progress", ORIGINATING_CRITERION);
        fs::create_dir_all(tmp.path().join("framework")).unwrap();
        fs::create_dir_all(tmp.path().join("scripts")).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        let found = path_findings(&result);
        assert_eq!(found.len(), 2, "{:?}", result.findings);
        assert!(
            found[0]
                .message
                .contains("framework/workflows/registry.json"),
            "{}",
            found[0].message
        );
        assert!(
            !result
                .skipped
                .iter()
                .any(|s| s.family == "criterion-path-existence"),
            "{:?}",
            result.skipped
        );
    }

    /// Below `in-progress`, and at a status outside the set, the family
    /// examines nothing and says so once: a `status-gated` skip naming the
    /// spec, never a finding and never silence.
    #[test]
    fn a_criterion_below_in_progress_is_status_gated() {
        for status in ["draft", "clarified", "planned", "shipped"] {
            let tmp = tempdir().unwrap();
            seed_with_criteria(tmp.path(), status, ORIGINATING_CRITERION);
            fs::create_dir_all(tmp.path().join("framework")).unwrap();
            fs::create_dir_all(tmp.path().join("scripts")).unwrap();
            let result = run(&args(), tmp.path()).unwrap();
            assert!(
                path_findings(&result).is_empty(),
                "expected no findings at {status}: {:?}",
                result.findings
            );
            let gated: Vec<&SkippedTarget> = result
                .skipped
                .iter()
                .filter(|s| s.family == "criterion-path-existence")
                .collect();
            assert_eq!(
                gated,
                [&SkippedTarget {
                    family: "criterion-path-existence".into(),
                    reason: "status-gated".into(),
                    path: format!("specs/{FEATURE}/spec.md"),
                }],
                "{status}"
            );
        }
    }

    /// A git repository whose `.gitignore` ignores two kinds of local state,
    /// and a spec at `status` whose criterion names `criterion`. `.ductus/`
    /// holds a tracked file, so its root is present and the paths reach the
    /// ignore arm rather than `root-absent`.
    fn seed_ignored_state(repo: &Path, status: &str, criterion: &str) {
        git2::Repository::init(repo).unwrap();
        write(repo, ".gitignore", "/.ductus/session.toml\n/.ductus/bin/\n");
        write(repo, ".ductus/keep.txt", "tracked\n");
        seed_with_criteria(repo, status, criterion);
    }

    /// Local state the repository's ignore rules keep out of every clone
    /// resolves in a working checkout and not in a fresh one, so it is
    /// recorded `gitignored`, never a finding; a directory-only rule matches a
    /// directory candidate.
    #[test]
    fn a_criterion_path_git_ignores_is_a_gitignored_skip() {
        let tmp = tempdir().unwrap();
        seed_ignored_state(
            tmp.path(),
            "done",
            "- [x] The session is `.ductus/session.toml`, the pointer `.ductus/bin/ductus` in `.ductus/bin/`\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(path_findings(&result).is_empty(), "{:?}", result.findings);
        let skips: Vec<(&str, &str)> = result
            .skipped
            .iter()
            .filter(|s| s.family == "criterion-path-existence")
            .map(|s| (s.reason.as_str(), s.path.as_str()))
            .collect();
        assert_eq!(
            skips,
            [
                ("gitignored", ".ductus/session.toml"),
                ("gitignored", ".ductus/bin/ductus"),
                ("gitignored", ".ductus/bin/"),
            ]
        );
    }

    /// The same shape of path, not ignored, is still a finding: the arm reads
    /// the ignore rules, not the root.
    #[test]
    fn an_unignored_absent_criterion_path_is_still_a_finding() {
        let tmp = tempdir().unwrap();
        seed_ignored_state(
            tmp.path(),
            "done",
            "- [x] The table lives in `.ductus/registry.toml`\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        let found = path_findings(&result);
        assert_eq!(found.len(), 1, "{:?}", result.findings);
        assert!(
            found[0].message.contains(".ductus/registry.toml"),
            "{}",
            found[0].message
        );
    }

    /// A project in a subdirectory of its repository is asked about through
    /// the work tree's path: its own `.gitignore` ignores the session file
    /// only as `proj/.ductus/session.toml`.
    #[test]
    fn a_subdirectory_project_reads_its_ignore_rules_through_the_work_tree() {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let (_repository, project) = git_fixture::subdirectory_project(tmp.path());
        write(&project, ".gitignore", "/.ductus/session.toml\n");
        seed_with_criteria(
            &project,
            "done",
            "- [x] The session is `.ductus/session.toml`\n",
        );
        let result = run(&args(), &project).unwrap();
        assert!(path_findings(&result).is_empty(), "{:?}", result.findings);
        assert!(
            result
                .skipped
                .iter()
                .any(|s| s.family == "criterion-path-existence"
                    && s.reason == "gitignored"
                    && s.path == ".ductus/session.toml"),
            "{:?}",
            result.skipped
        );
    }

    #[test]
    fn body_prose_naming_a_deleted_path_is_not_flagged() {
        // AC17, and the reason the check is scoped to criteria: 026's own
        // Behavior section correctly records a path that is supposed to be
        // gone. Widening the scope would flag a true statement.
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            &format!(
                "{}\n## Behavior\n\nRetired by spec 043, which deleted `framework/workflows/`.\n\n\
                 ## Acceptance Criteria\n\n- [x] The audit runs in CI\n",
                spec("done")
            ),
        );
        seed_review(tmp.path(), CLEAN_REVIEW);
        write(tmp.path(), &format!("specs/{FEATURE}/plan.md"), "# Plan\n");
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        let result = run(&args(), tmp.path()).unwrap();
        assert!(path_findings(&result).is_empty(), "{:?}", result.findings);
    }

    #[test]
    fn the_grammar_rejects_everything_that_is_not_a_path() {
        // Each rejection is load-bearing against real criteria text: without
        // it the check would be a noise generator rather than a signal.
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] `/{project}:analyze` documents it, per `https://example.com/spec` and \
             `runtime/src/primitives/mod.rs:841`, across `specs/*/spec.md`, passing `--exclude=a/b`, \
             touching `scripts/…` and `specs/NNN-feature/review.md`\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            path_findings(&result).is_empty(),
            "no candidate should survive the grammar: {:?}",
            result.findings
        );
    }

    #[test]
    fn a_path_whose_root_is_absent_is_skipped_not_flagged() {
        // A framework repo's criteria legitimately name paths that live in an
        // *adopter's* checkout. Calling those drifted would assert a defect
        // from an absence of evidence — so they are recorded, not flagged.
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] A freshly adopted project has the constitution at `.ductus/constitution.md`\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(path_findings(&result).is_empty(), "{:?}", result.findings);
        let skips: Vec<_> = result
            .skipped
            .iter()
            .filter(|s| s.family == "criterion-path-existence")
            .collect();
        assert_eq!(skips.len(), 1, "{:?}", result.skipped);
        assert_eq!(skips[0].reason, "root-absent");
        assert_eq!(skips[0].path, ".ductus/constitution.md");
    }

    /// A project nested in a directory that also holds `secret.txt`, which a
    /// candidate `specs/../../secret.txt` would reach by an interior `..`.
    fn project_beside_a_file() -> (tempfile::TempDir, std::path::PathBuf) {
        let outer = tempdir().unwrap();
        std::fs::write(outer.path().join("secret.txt"), "outside\n").unwrap();
        let project = outer.path().join("project");
        std::fs::create_dir(&project).unwrap();
        (outer, project)
    }

    /// Replace `rel` under `project` with a link to a file, in the directory
    /// above it, holding `body`: a link that leaves the project.
    #[cfg(unix)]
    fn link_outside(project: &Path, rel: &str, body: &str) {
        let outside = project
            .parent()
            .unwrap()
            .join(format!("outside-{}", rel.replace('/', "-")));
        fs::write(&outside, body).unwrap();
        let link = project.join(rel);
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(&outside, &link).unwrap();
    }

    fn outward_skips(result: &Checked) -> Vec<(&str, &str)> {
        result
            .skipped
            .iter()
            .filter(|s| s.family == OUTWARD_LINK_FAMILY)
            .map(|s| (s.reason.as_str(), s.path.as_str()))
            .collect()
    }

    #[cfg(unix)]
    #[test]
    fn a_scenario_linked_outside_the_project_is_skipped_while_the_run_continues() {
        // Scenario sibling-symlink-trust-boundary: a link that leaves the
        // project is never read through (`BE-INPUT-004`). The scenario behind
        // it asks a question; read through, it would block this `done` spec.
        let (_outer, project) = project_beside_a_file();
        seed_with_questioning_scenario(&project, "done");
        link_outside(
            &project,
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            SCENARIO_ASKING,
        );
        let result = run(&args(), &project).unwrap();
        assert!(result.findings.is_empty(), "{:?}", result.findings);
        assert_eq!(
            outward_skips(&result),
            vec![(
                "target-unparseable",
                "specs/042-demo/scenarios/retry-on-timeout.md"
            )]
        );
    }

    /// A link that leaves the project is a file that exists, so the
    /// completeness family, which asks whether `plan.md` exists, must not
    /// call a dangling one missing beside the outward-link skip.
    #[cfg(unix)]
    #[test]
    fn a_dangling_link_out_of_the_project_is_no_missing_artifact() {
        let (outer, project) = project_beside_a_file();
        seed_with_questioning_scenario(&project, "planned");
        let plan = project.join(format!("specs/{FEATURE}/plan.md"));
        fs::remove_file(&plan).unwrap();
        std::os::unix::fs::symlink(outer.path().join("missing.md"), &plan).unwrap();
        let result = run(&args(), &project).unwrap();
        assert!(
            result
                .findings
                .iter()
                .all(|f| f.family != "artifact-completeness"),
            "{:?}",
            result.findings
        );
        assert_eq!(
            outward_skips(&result),
            vec![("target-unparseable", "specs/042-demo/plan.md")]
        );
    }

    /// A `scenarios/` directory that is a link out of the project is not
    /// listed: the names behind it are an outside directory's, and the plan
    /// says nothing behind a link is opened.
    #[cfg(unix)]
    #[test]
    fn a_scenarios_directory_linked_outside_the_project_is_not_listed() {
        let (outer, project) = project_beside_a_file();
        let feature_dir = project.join(format!("specs/{FEATURE}"));
        fs::create_dir_all(&feature_dir).unwrap();
        let outside = outer.path().join("outside-scenarios");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("a.md"), SCENARIO_ASKING).unwrap();
        let scenarios = feature_dir.join("scenarios");
        std::os::unix::fs::symlink(&outside, &scenarios).unwrap();
        let outward =
            crate::primitives::OutwardLinks::find(&project, &format!("specs/{FEATURE}")).unwrap();
        assert!(outward.covers(&scenarios));
        // Without the guard the outside names are listed.
        assert_eq!(
            list_scenario_files(&scenarios).files,
            vec!["a.md".to_string()]
        );
        assert_eq!(
            unlinked_scenario_files(&scenarios, &outward),
            crate::primitives::ListedScenarios::default()
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_fixed_name_file_linked_outside_the_project_is_never_read() {
        // Each file is replaced in turn by a link to content that would
        // produce a finding if read, and the run still reports the rest. The
        // families that read `plan.md` and the scenarios' bodies are not run
        // here (`run` drops the integrity families, and the body-path and
        // drift families need history and a link target), so
        // `a_linked_body_is_read_by_no_family` covers those reads.
        let bad_review = format!(
            "---\nspec: {FEATURE}\n{}\n---\n",
            CLEAN_REVIEW
                .replace("blocking: false", "blocking: true")
                .replace("  ", "")
        );
        for (file, body) in [
            ("plan.md", "# No link, no decisions\n"),
            ("tasks.md", "# Tasks\n\n## 1. No done-when\n\n- [ ] x\n"),
            ("review.md", bad_review.as_str()),
        ] {
            let (_outer, project) = project_beside_a_file();
            seed_with_questioning_scenario(&project, "done");
            seed_review(&project, CLEAN_REVIEW);
            link_outside(&project, &format!("specs/{FEATURE}/{file}"), body);
            let result = run(&args(), &project).unwrap();
            assert_eq!(
                outward_skips(&result),
                vec![(
                    "target-unparseable",
                    format!("specs/{FEATURE}/{file}").as_str()
                )],
                "{file}"
            );
            let blocked: Vec<_> = result
                .findings
                .iter()
                .filter(|f| f.family != "scenario-open-questions")
                .collect();
            assert!(blocked.is_empty(), "{file}: {blocked:?}");
            assert!(
                result
                    .findings
                    .iter()
                    .any(|f| f.family == "scenario-open-questions"),
                "{file}: the rest of the run still examined the scenario"
            );
        }
    }

    /// A `done` spec in a repository whose `scripts/old.sh` existed and is
    /// gone, with the settled scenario `retry-on-timeout` and the review
    /// record the spec's status asks for. Nothing in it is linked outside the
    /// project yet.
    #[cfg(unix)]
    fn linked_body_fixture() -> (tempfile::TempDir, std::path::PathBuf) {
        use crate::primitives::git_fixture;
        let (outer, project) = project_beside_a_file();
        let repository = git2::Repository::init(&project).unwrap();
        write(
            &project,
            &format!("specs/{FEATURE}/spec.md"),
            &format!(
                "{}\n## Acceptance Criteria\n\n- [x] It works\n",
                spec("done")
            ),
        );
        write(
            &project,
            &format!("specs/{FEATURE}/plan.md"),
            "# Plan\n\nSee [the spec](spec.md).\n\n## Technical Decisions\n\n\
             ### Retry\n\nRetry once, because a second failure is not transient.\n\n\
             ## Affected Files\n\n- `scripts/keep.sh`\n",
        );
        write(&project, &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        write(
            &project,
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            SCENARIO_SETTLED,
        );
        seed_review(&project, CLEAN_REVIEW);
        write(&project, "scripts/keep.sh", "#!/bin/sh\n");
        write(&project, "scripts/old.sh", "gone soon\n");
        git_fixture::commit_all(&repository, "feat: the files exist");
        fs::remove_file(project.join("scripts/old.sh")).unwrap();
        let mut index = repository.index().unwrap();
        index.update_all(["*"], None).unwrap();
        index.write().unwrap();
        git_fixture::commit_all(&repository, "chore: remove it");
        (outer, project)
    }

    /// The families that find something in `result`, sorted and distinct.
    #[cfg(unix)]
    fn finding_families(result: &Checked) -> Vec<&str> {
        let mut out: Vec<&str> = result.findings.iter().map(|f| f.family.as_str()).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_body_is_read_by_no_family() {
        // A body every family that reads it would flag: the plan has no link
        // to its spec, names a deleted path, and asserts an open question on a
        // settled scenario; the scenario names the same deleted path, asserts
        // its spec unbuilt, and no task references it. As a file in the tree
        // the run flags each family; behind a link that leaves the project it
        // flags none, so removing a guard on any of those reads fails here.
        let plan = "# Plan\n\nThe hook runs `scripts/old.sh` on every commit.\n\n\
                    The [retry scenario](scenarios/retry-on-timeout.md) still has an open question.\n";
        let scenario = "---\nsection: Behavior\n---\n\n# Unmapped\n\n\
                        The hook runs `scripts/old.sh` on every commit.\n\n\
                        The [spec](../spec.md) is not yet implemented.\n";
        for (rel, body, expected) in [
            (
                "plan.md",
                plan,
                vec![BODY_PATH_FAMILY, "link-adjacent-drift", "plan-consistency"],
            ),
            (
                "scenarios/unmapped.md",
                scenario,
                vec![
                    BODY_PATH_FAMILY,
                    "link-adjacent-drift",
                    "scenario-consistency",
                ],
            ),
        ] {
            let file = format!("specs/{FEATURE}/{rel}");
            // The control: the same body as a file in the tree.
            let (_outer, project) = linked_body_fixture();
            write(&project, &file, body);
            let read = run_every_family(&args(), &project).unwrap();
            assert_eq!(
                finding_families(&read),
                expected,
                "{rel} as a file: {:?}",
                read.findings
            );
            // The same body behind a link that leaves the project.
            let (_outer, project) = linked_body_fixture();
            link_outside(&project, &file, body);
            let linked = run_every_family(&args(), &project).unwrap();
            assert_eq!(
                outward_skips(&linked),
                vec![("target-unparseable", file.as_str())]
            );
            assert!(linked.findings.is_empty(), "{rel}: {:?}", linked.findings);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_spec_linked_outside_the_project_ends_the_run_with_the_skip_alone() {
        let (_outer, project) = project_beside_a_file();
        seed_with_questioning_scenario(&project, "done");
        link_outside(&project, &format!("specs/{FEATURE}/spec.md"), &spec("done"));
        let result = run(&args(), &project).unwrap();
        assert!(result.findings.is_empty(), "{:?}", result.findings);
        assert_eq!(result.status, "unreadable");
        assert_eq!(
            outward_skips(&result),
            vec![("target-unparseable", "specs/042-demo/spec.md")]
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_that_stays_inside_the_project_is_not_an_outward_link() {
        let (_outer, project) = project_beside_a_file();
        seed_with_questioning_scenario(&project, "done");
        write(&project, "shared/retry.md", SCENARIO_ASKING);
        let link = project.join(format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"));
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(project.join("shared/retry.md"), &link).unwrap();
        let result = run(&args(), &project).unwrap();
        assert!(outward_skips(&result).is_empty(), "{:?}", result.skipped);
    }

    #[test]
    fn a_criterion_path_leaving_the_project_is_recorded_not_probed() {
        let (_outer, project) = project_beside_a_file();
        seed_with_criteria(
            &project,
            "done",
            "- [x] The file exists at `specs/../../secret.txt`\n",
        );
        let result = run(&args(), &project).unwrap();
        assert!(path_findings(&result).is_empty(), "{:?}", result.findings);
        let skips: Vec<_> = result
            .skipped
            .iter()
            .filter(|s| s.family == "criterion-path-existence")
            .collect();
        assert_eq!(skips.len(), 1, "{:?}", result.skipped);
        assert_eq!(skips[0].reason, "outside-project");
        assert_eq!(skips[0].path, "specs/../../secret.txt");
    }

    #[test]
    fn a_body_path_leaving_the_project_is_recorded_not_probed() {
        let (_outer, project) = project_beside_a_file();
        seed_with_criteria(&project, "done", "- [x] Something holds\n");
        write(
            &project,
            &format!("specs/{FEATURE}/plan.md"),
            "# Plan\n\nReads `specs/../../secret.txt` on every run.\n",
        );
        let result = run(&args(), &project).unwrap();
        let skips: Vec<_> = result
            .skipped
            .iter()
            .filter(|s| s.family == BODY_PATH_FAMILY)
            .map(|s| (s.reason.as_str(), s.path.as_str()))
            .collect();
        assert_eq!(skips, vec![("outside-project", "specs/../../secret.txt")]);
        assert!(
            result.findings.iter().all(|f| f.family != BODY_PATH_FAMILY),
            "{:?}",
            result.findings
        );
    }

    /// A project holding `shared/data.txt`, a link to a file outside it, and
    /// `shared/real.txt`, a plain file; both exist when stat'd.
    #[cfg(unix)]
    fn project_with_an_outward_link() -> (tempfile::TempDir, std::path::PathBuf) {
        let (outer, project) = project_beside_a_file();
        fs::create_dir(project.join("shared")).unwrap();
        fs::write(project.join("shared/real.txt"), "inside\n").unwrap();
        std::os::unix::fs::symlink(
            outer.path().join("secret.txt"),
            project.join("shared/data.txt"),
        )
        .unwrap();
        (outer, project)
    }

    #[cfg(unix)]
    #[test]
    fn a_criterion_path_through_a_link_out_of_the_project_is_recorded_not_probed() {
        // `BE-INPUT-004`: the lexical screen passes `shared/data.txt`, and
        // `exists()` would follow the link to a file outside the project.
        let (_outer, project) = project_with_an_outward_link();
        seed_with_criteria(
            &project,
            "done",
            "- [x] The file exists at `shared/data.txt`, beside `shared/real.txt`\n",
        );
        let result = run(&args(), &project).unwrap();
        assert!(path_findings(&result).is_empty(), "{:?}", result.findings);
        let skips: Vec<_> = result
            .skipped
            .iter()
            .filter(|s| s.family == "criterion-path-existence")
            .map(|s| (s.reason.as_str(), s.path.as_str()))
            .collect();
        assert_eq!(skips, vec![("outside-project", "shared/data.txt")]);
    }

    #[cfg(unix)]
    #[test]
    fn a_body_path_through_a_link_out_of_the_project_is_recorded_not_probed() {
        let (_outer, project) = project_with_an_outward_link();
        seed_with_criteria(&project, "done", "- [x] Something holds\n");
        write(
            &project,
            &format!("specs/{FEATURE}/plan.md"),
            "# Plan\n\nReads `shared/data.txt` and `shared/real.txt` on every run.\n",
        );
        let result = run(&args(), &project).unwrap();
        let skips: Vec<_> = result
            .skipped
            .iter()
            .filter(|s| s.family == BODY_PATH_FAMILY)
            .map(|s| (s.reason.as_str(), s.path.as_str()))
            .collect();
        assert_eq!(skips, vec![("outside-project", "shared/data.txt")]);
        assert!(
            result.findings.iter().all(|f| f.family != BODY_PATH_FAMILY),
            "{:?}",
            result.findings
        );
    }

    #[test]
    fn a_present_root_still_proves_a_missing_path() {
        // The rule self-corrects: where the root exists — an adopter repo, or
        // `framework/` here — a missing path beneath it is provable again.
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] The constitution ships to `.ductus/constitution.md`\n",
        );
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(path_findings(&result).len(), 1, "{:?}", result.findings);
    }

    #[test]
    fn a_criterion_that_is_not_a_live_claim_is_skipped_not_flagged() {
        // The sharpest of the five: a deletion criterion is *satisfied* by the
        // path being gone, so flagging it is exactly backwards. All five
        // groups are covered here because they share one exemption.
        for criterion in [
            "- [x] `framework/commands/capture.md` is deleted; its generated copy is regenerated as deleted.\n",
            "- [x] `framework/workflows/` does not exist, and no live artifact references it.\n",
            "- [x] `framework/rules/configuration.md` is renamed to `framework/rules/configuration-cross.md`.\n",
            "- [x] The ductus command writes it to `specs/rules/security-backend.md` in the project.\n",
            "- [x] Project-local rule files outside the rule dir (e.g., `docs/rules/internal-api.md`) still load.\n",
            "- [x] The key is validated by `scripts/lint-ductus-toml.sh` (if it exists).\n",
            // Scenario criterion-non-assertion-phrasings — the three forms the
            // narrower list missed, each earned against a real criterion in
            // this repo. Past-tense agent (045 AC18):
            "- [x] The check reproduces the case: 026's AC5 naming `framework/workflows/registry.json` after `531e3ea` deleted both.\n",
            // Parenthetical rename history (003):
            "- [x] Commands reference `.govern.session.toml` for session state (was `.claude/gov-session.json` pre-0.10.0).\n",
            // Migration subject (043) — manifest data naming what to remove:
            "- [x] `framework/migrations.toml` carries an entry whose target paths cover `framework/workflows/`.\n",
            // Scenario criterion-negated-creation-phrasing — the sixth group,
            // carried by a clause-scoped predicate rather than a phrase. The
            // first is the reported adopter criterion verbatim: its negator
            // and verb are split by the noun between them, and the path it
            // asserts was never created carries a `.` that a naive clause
            // splitter cuts in half.
            "- [x] AC13: `server/.gitignore` exists (Rails-generated) and `server/config/master.key` is git-ignored and not committed; no nested `server/.git/` repository was created.\n",
            // Negator adjacent to the verb, past tense:
            "- [x] `framework/workflows/registry.json` was never created, and nothing references it.\n",
            // Negator adjacent to the verb, present participle:
            "- [x] The run completes without a `.ductus/lock` file being created.\n",
            // A creation verb other than `created`:
            "- [x] No `scripts/lint-ductus-toml.sh` was added by this spec.\n",
        ] {
            let tmp = tempdir().unwrap();
            seed_with_criteria(tmp.path(), "done", criterion);
            fs::create_dir_all(tmp.path().join("framework/rules")).unwrap();
            fs::create_dir_all(tmp.path().join("specs/rules")).unwrap();
            fs::create_dir_all(tmp.path().join("docs/rules")).unwrap();
            let result = run(&args(), tmp.path()).unwrap();
            assert!(
                path_findings(&result).is_empty(),
                "not a live claim, must not flag: {criterion} -> {:?}",
                result.findings
            );
            assert!(
                result
                    .skipped
                    .iter()
                    .any(|s| s.reason == "not-a-live-claim"),
                "the exemption must be recorded, not silent: {criterion} -> {:?}",
                result.skipped
            );
        }
    }

    #[test]
    fn a_live_claim_alongside_a_transition_word_still_flags() {
        // The marker list is closed and phrase-shaped on purpose: "adopter"
        // alone must not exempt a criterion, or 018's real stale path
        // ("runs the adopter-relevant generators (currently
        // `scripts/gen-spec-deps.sh`)") would go unreported.
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] The hook runs the adopter-relevant generators (currently `scripts/gen-spec-deps.sh`).\n",
        );
        fs::create_dir_all(tmp.path().join("scripts")).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(path_findings(&result).len(), 1, "{:?}", result.findings);
    }

    #[test]
    fn a_negator_outside_the_creation_clause_still_flags() {
        // The guard on the negated-creation predicate, and the reason it is
        // clause-scoped rather than criterion-scoped: `no` and `not` are
        // common in criteria prose, so matching them anywhere in the criterion
        // would exempt the delivery claim sitting in a different clause — the
        // over-exemption that makes a blinded family worse than a false
        // positive. Each case names a path that does not resolve.
        for criterion in [
            // Negator in a later clause than the creation verb:
            "- [x] `scripts/gen-spec-deps.sh` was added by this spec; no further generators are needed.\n",
            // Negator in the same clause but *after* the verb — a delivery
            // claim carrying a trailing qualifier, not a negated creation.
            "- [x] `scripts/gen-spec-deps.sh` was created and not modified since.\n",
            // A creation verb with no negator anywhere.
            "- [x] `scripts/gen-spec-deps.sh` was introduced by this spec.\n",
            // The verb only inside an identifier: `introduced_in` is a field
            // name, so `not … introduced_in` negates nothing (043's
            // completion-gate line).
            "- [x] `scripts/gen-spec-deps.sh` ships; the spec is not done until `v{introduced_in}` is tagged.\n",
        ] {
            let tmp = tempdir().unwrap();
            seed_with_criteria(tmp.path(), "done", criterion);
            fs::create_dir_all(tmp.path().join("scripts")).unwrap();
            let result = run(&args(), tmp.path()).unwrap();
            assert_eq!(
                path_findings(&result).len(),
                1,
                "a live claim must still flag: {criterion} -> {:?}",
                result.findings
            );
        }
    }

    #[test]
    fn the_plural_and_the_toml_key_are_non_assertion_markers() {
        // Both earned on the body corpus: each line is a true statement naming
        // a path that is gone, and each was flagged before its widening.
        for line in [
            "AC7's CI workflow (`.github/workflows/old.yml`) and its generators no longer exist.",
            "adopter-relative `target_paths` = `scripts/gen-spec-deps.sh`, `scripts/lib/specs-root.sh`",
        ] {
            assert!(!is_live_assertion(line), "must not be a live claim: {line}");
        }
    }

    #[test]
    fn a_dotted_path_does_not_split_the_clause_that_negates_its_creation() {
        // The regression this predicate's first draft had: splitting clauses
        // on a bare `.` cuts `server/.git/` between the negator and the verb,
        // so the criterion that motivated the whole change went on flagging.
        // Asserted at the predicate rather than through `run`, because the
        // failure is invisible once the criterion is exempted by other means.
        let ac13 = "ac13: `server/.gitignore` exists (rails-generated) and \
                    `server/config/master.key` is git-ignored and not committed; \
                    no nested `server/.git/` repository was created.";
        assert!(
            asserts_negated_creation(ac13),
            "the negator and its verb share a clause: {ac13}"
        );
        assert!(!is_live_assertion(ac13));
    }

    #[test]
    fn a_bare_directory_name_is_not_a_path() {
        // "the feature's `scenarios/` directory" names a concept, not a path
        // to resolve — the separator has to be internal to count.
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] `target` reports no scenarios when the feature has no `scenarios/` directory\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(path_findings(&result).is_empty(), "{:?}", result.findings);
        assert!(result.skipped.is_empty(), "{:?}", result.skipped);
    }

    #[test]
    fn quoting_and_dot_slash_are_normalized_away() {
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] The loader reads `\"framework/rules/demo-cross.md\"` and `./framework/rules/demo-cross.md`\n",
        );
        fs::create_dir_all(tmp.path().join("framework/rules")).unwrap();
        write(tmp.path(), "framework/rules/demo-cross.md", "# Demo\n");
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            path_findings(&result).is_empty(),
            "both forms name the same present file: {:?}",
            result.findings
        );
    }

    #[test]
    fn a_resolving_path_produces_no_finding() {
        let tmp = tempdir().unwrap();
        seed_with_criteria(
            tmp.path(),
            "done",
            "- [x] The generator lives at `scripts/gen-demo.sh` and its rules at `framework/rules/`\n",
        );
        write(tmp.path(), "scripts/gen-demo.sh", "#!/bin/sh\n");
        // A directory reference, trailing slash and all, resolves too.
        fs::create_dir_all(tmp.path().join("framework/rules")).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert!(path_findings(&result).is_empty(), "{:?}", result.findings);
    }

    #[test]
    fn scenarios_without_questions_produce_no_finding() {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/spec.md"),
            &spec("done"),
        );
        seed_review(tmp.path(), CLEAN_REVIEW);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/plan.md"),
            "# Demo Plan\n",
        );
        write(tmp.path(), &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
        write(
            tmp.path(),
            &format!("specs/{FEATURE}/scenarios/retry-on-timeout.md"),
            "---\nsection: Behavior\n---\n\n## Open Questions\n\n*None — captured during scenario authoring.*\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(
            !families(&result)
                .iter()
                .any(|(f, _)| *f == "scenario-open-questions"),
            "got {:?}",
            families(&result)
        );
    }

    // --- criterion labels ----------------------------------------------------

    /// Seed a feature whose spec carries `criteria` under `## Acceptance
    /// Criteria` and, when `counter` is set, that raw `next-criterion:`
    /// value. The counter is a string rather than an integer so a corrupted
    /// one — a state this family reports — can be seeded at all.
    fn seed_with_labels(repo: &Path, status: &str, counter: Option<&str>, criteria: &str) {
        let counter_line = counter.map_or_else(String::new, |c| format!("next-criterion: {c}\n"));
        write(
            repo,
            &format!("specs/{FEATURE}/spec.md"),
            &format!(
                "---\nstatus: {status}\ndependencies: []\n{counter_line}---\n\n\
                 # Demo\n\n## Acceptance Criteria\n\n{criteria}"
            ),
        );
        write(repo, &format!("specs/{FEATURE}/plan.md"), "# Demo Plan\n");
        write(repo, &format!("specs/{FEATURE}/tasks.md"), GOOD_TASKS);
    }

    fn label_findings(result: &Checked) -> Vec<&ArtifactFinding> {
        result
            .findings
            .iter()
            .filter(|f| f.family == "criterion-labels")
            .collect()
    }

    #[test]
    fn a_labelled_spec_with_a_current_counter_is_clean() {
        let tmp = tempdir().unwrap();
        seed_with_labels(
            tmp.path(),
            "in-progress",
            Some("3"),
            "- [x] AC1: First.\n- [ ] AC2: Second.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(label_findings(&result).is_empty(), "{:?}", result.findings);
        assert!(result.skipped.is_empty(), "{:?}", result.skipped);
    }

    #[test]
    fn a_duplicate_label_is_reported_once_per_label() {
        // Three occurrences of AC2, one finding: the defect is the label,
        // not each line carrying it.
        let tmp = tempdir().unwrap();
        seed_with_labels(
            tmp.path(),
            "in-progress",
            Some("9"),
            "- [x] AC1: First.\n- [ ] AC2: Second.\n- [ ] AC2: Third.\n- [ ] AC2: Fourth.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        let found = label_findings(&result);
        assert_eq!(found.len(), 1, "{:?}", result.findings);
        assert_eq!(found[0].severity, AnalyzeSeverity::Advisory);
        assert_eq!(found[0].path, "specs/042-demo/spec.md");
        assert!(found[0].message.contains("duplicate"), "{:?}", found[0]);
        assert!(found[0].message.contains("AC2"), "{:?}", found[0]);
    }

    #[test]
    fn a_duplicate_is_reported_at_every_status() {
        // A label is an identifier, not a contract about the delivered
        // system, so — unlike criterion-path-existence — a draft is as wrong
        // to duplicate one in as a done spec.
        let tmp = tempdir().unwrap();
        seed_with_labels(
            tmp.path(),
            "draft",
            Some("4"),
            "- [ ] AC3: First.\n- [ ] AC3: Second.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(label_findings(&result).len(), 1, "{:?}", result.findings);
    }

    #[test]
    fn a_counter_at_or_below_the_body_maximum_is_reported() {
        // The retirement mechanism failing: the next assignment would hand
        // AC3 to a second requirement.
        let tmp = tempdir().unwrap();
        seed_with_labels(
            tmp.path(),
            "in-progress",
            Some("3"),
            "- [x] AC1: First.\n- [x] AC2: Second.\n- [ ] AC3: Third.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        let found = label_findings(&result);
        assert_eq!(found.len(), 1, "{:?}", result.findings);
        assert!(
            found[0].message.contains("next-criterion 3"),
            "{:?}",
            found[0]
        );
        assert!(found[0].message.contains("AC3"), "{:?}", found[0]);
    }

    #[test]
    fn a_counter_above_the_body_maximum_is_clean_across_a_gap() {
        // Gaps are legal and mean retired labels — AC2 missing is not a
        // defect, and the counter still exceeds every label present.
        let tmp = tempdir().unwrap();
        seed_with_labels(
            tmp.path(),
            "in-progress",
            Some("42"),
            "- [x] AC1: First.\n- [ ] AC7: Seventh.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(label_findings(&result).is_empty(), "{:?}", result.findings);
    }

    #[test]
    fn a_malformed_counter_is_reported() {
        let tmp = tempdir().unwrap();
        seed_with_labels(
            tmp.path(),
            "in-progress",
            Some("zero"),
            "- [x] AC1: First.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        let found = label_findings(&result);
        assert_eq!(found.len(), 1, "{:?}", result.findings);
        assert!(found[0].message.contains("`zero`"), "{:?}", found[0]);
    }

    #[test]
    fn a_counter_below_one_is_reported() {
        let tmp = tempdir().unwrap();
        seed_with_labels(tmp.path(), "in-progress", Some("0"), "- [x] AC1: First.\n");
        let result = run(&args(), tmp.path()).unwrap();
        let found = label_findings(&result);
        assert_eq!(found.len(), 1, "{:?}", result.findings);
        assert!(
            found[0].message.contains("not a positive integer"),
            "{:?}",
            found[0]
        );
    }

    #[test]
    fn an_unlabelled_criterion_is_reported_in_a_labelled_spec() {
        let tmp = tempdir().unwrap();
        seed_with_labels(
            tmp.path(),
            "in-progress",
            Some("3"),
            "- [x] AC1: First.\n- [ ] Typed by hand.\n- [ ] AC2: Third.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        let found = label_findings(&result);
        assert_eq!(found.len(), 1, "{:?}", result.findings);
        assert!(
            found[0].message.contains("acceptance criterion 1"),
            "{:?}",
            found[0]
        );
        assert!(
            found[0].message.contains("Typed by hand."),
            "{:?}",
            found[0]
        );
    }

    #[test]
    fn a_spec_that_has_never_been_labelled_is_clean() {
        // 013's edge case: an absent next-criterion means "no labels
        // assigned yet", not a defect. The corpus backfill is what makes the
        // unlabelled check universal — not a per-spec grandfather date.
        let tmp = tempdir().unwrap();
        seed_with_labels(
            tmp.path(),
            "in-progress",
            None,
            "- [x] First.\n- [ ] Second.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert!(label_findings(&result).is_empty(), "{:?}", result.findings);
    }

    #[test]
    fn the_family_never_records_a_skipped_target() {
        // Its whole subject is the spec's own frontmatter and criteria list,
        // both already parsed — there is no target it can fail to examine,
        // so a finding-producing run still skips nothing.
        let tmp = tempdir().unwrap();
        seed_with_labels(
            tmp.path(),
            "in-progress",
            Some("1"),
            "- [x] AC1: First.\n- [ ] AC1: Second.\n- [ ] Unlabelled.\n",
        );
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(label_findings(&result).len(), 3, "{:?}", result.findings);
        assert!(
            !result
                .skipped
                .iter()
                .any(|s| s.family == "criterion-labels"),
            "{:?}",
            result.skipped
        );
    }

    fn numbering_findings(tasks: &str) -> Vec<String> {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(tmp.path(), "specs/042-demo/tasks.md", tasks);
        run(&args(), tmp.path())
            .unwrap()
            .findings
            .into_iter()
            .filter(|f| f.family == "task-consistency")
            .map(|f| f.message)
            .collect()
    }

    fn task(number: &str) -> String {
        format!("## {number}. T\n\n- [ ] a\n\n- **Done when**: done.\n\n")
    }

    /// `11` and `11a` are two numbers, in either order.
    #[test]
    fn suffixed_task_numbers_that_differ_are_clean() {
        let tasks = format!("# T\n\n{}{}{}", task("11"), task("11a"), task("12"));
        assert_eq!(numbering_findings(&tasks), Vec::<String>::new());
        let ahead = format!("# T\n\n{}{}", task("11a"), task("11"));
        assert_eq!(numbering_findings(&ahead), Vec::<String>::new());
    }

    #[test]
    fn a_repeated_suffixed_task_number_is_reported() {
        let twice = format!("# T\n\n{}{}", task("11a"), task("11a"));
        assert_eq!(
            numbering_findings(&twice),
            vec!["task 11a (T) repeats an earlier task's number"]
        );
    }

    /// A suffixed task is held to every rule a numbered one is, `Done when`
    /// included (spec 041, scenario `a-suffixed-task-number-is-a-task`).
    #[test]
    fn a_suffixed_task_is_held_to_done_when() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", &spec("in-progress"));
        write(tmp.path(), "specs/042-demo/plan.md", "# Plan\n");
        write(
            tmp.path(),
            "specs/042-demo/tasks.md",
            "# T\n\n## 11a. T\n\n- [ ] a\n",
        );
        let messages: Vec<String> = run(&args(), tmp.path())
            .unwrap()
            .findings
            .into_iter()
            .map(|f| f.message)
            .collect();
        assert!(
            messages
                .iter()
                .any(|m| m == "task 11a (T) has no Done when clause"),
            "{messages:?}"
        );
    }

    // --- spec integrity and plan consistency ----------------------------------

    const GOOD_PLAN: &str = "# Plan\n\nImplements [042 — Demo](spec.md).\n\n## Technical Decisions\n\n\
        Use a queue, because it bounds memory.\n\n## Affected Files\n\n\
        | File | Action | Purpose |\n| --- | --- | --- |\n| `src/queue.rs` | Create | The queue |\n";

    fn spec_with(status: &str, body: &str) -> String {
        format!("---\nstatus: {status}\ndependencies: []\n---\n\n# Demo\n\n{body}")
    }

    /// The integrity findings of a `{status}` spec and optional plan, as
    /// `(family, message)`.
    fn integrity(status: &str, body: &str, plan: Option<&str>) -> Vec<(String, String)> {
        integrity_in(FEATURE, status, body, plan)
    }

    /// [`integrity`] for the feature directory `feature`.
    fn integrity_in(
        feature: &str,
        status: &str,
        body: &str,
        plan: Option<&str>,
    ) -> Vec<(String, String)> {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            &format!("specs/{feature}/spec.md"),
            &spec_with(status, body),
        );
        if let Some(plan) = plan {
            write(tmp.path(), &format!("specs/{feature}/plan.md"), plan);
        }
        let args = CheckArtifactsArgs {
            feature: feature.into(),
        };
        run_every_family(&args, tmp.path())
            .unwrap()
            .findings
            .into_iter()
            .filter(|f| matches!(f.family.as_str(), "spec-integrity" | "plan-consistency"))
            .inspect(|f| assert_eq!(f.severity, AnalyzeSeverity::Blocking))
            .map(|f| (f.family, f.message))
            .collect()
    }

    const GOOD_BODY: &str = "## Acceptance Criteria\n\n- [ ] The queue bounds memory.\n\n\
        ## Open Questions\n\n*None.*\n";

    #[test]
    fn a_whole_spec_and_plan_raise_no_integrity_finding() {
        assert_eq!(integrity("planned", GOOD_BODY, Some(GOOD_PLAN)), vec![]);
    }

    #[test]
    fn a_spec_without_an_acceptance_criteria_section_is_blocking_at_every_status() {
        for status in ["draft", "clarified", "done"] {
            let found = integrity(status, "## Open Questions\n\n*None.*\n", None);
            assert_eq!(found.len(), 1, "{status}: {found:?}");
            assert_eq!(found[0].0, "spec-integrity");
            assert!(found[0].1.contains("no '## Acceptance Criteria' section"));
        }
    }

    /// The scenario's first edge case: the minimum belongs to the clarify
    /// gate, so a draft with an empty section is clean and a clarified one is
    /// not.
    #[test]
    fn a_criterion_free_section_is_blocking_only_from_clarified() {
        let body = "## Acceptance Criteria\n\nTo be written.\n";
        assert_eq!(integrity("draft", body, None), vec![]);
        let found = integrity("clarified", body, None);
        assert_eq!(found.len(), 1);
        assert!(found[0].1.contains("at least one acceptance criterion"));
    }

    #[test]
    fn an_empty_or_placeholder_criterion_is_blocking() {
        for text in [
            "",
            "TBD",
            "todo.",
            "<criterion>",
            "{criterion}",
            "N/A",
            "TBC",
            "fixme:",
            "Placeholder",
            "…",
            "...",
        ] {
            let body = format!("## Acceptance Criteria\n\n- [ ] {text}\n- [ ] A real one.\n");
            let found = integrity("draft", &body, None);
            assert_eq!(found.len(), 1, "{text:?}: {found:?}");
            assert!(found[0].1.contains("empty or a placeholder"), "{text:?}");
        }
        let real = "## Acceptance Criteria\n\n- [ ] Handles TBD values without crashing.\n";
        assert_eq!(integrity("draft", real, None), vec![]);
        // A criterion that merely starts and ends with brackets is real: only
        // one bracketed span and nothing else is a template slot.
        for text in [
            "<b>bold</b> output is escaped by the <i>",
            "{a: 1} parses into {b}",
            "<a> and <b>",
            "{ one } or { two }",
            "<criterion}",
            "{criterion>",
        ] {
            let body = format!("## Acceptance Criteria\n\n- [ ] {text}\n");
            assert_eq!(integrity("draft", &body, None), vec![], "{text:?}");
        }
    }

    #[test]
    fn an_open_question_is_blocking_from_clarified_and_tolerated_at_draft() {
        let body = "## Acceptance Criteria\n\n- [ ] One.\n\n## Open Questions\n\n- Which queue?\n";
        assert_eq!(integrity("draft", body, None), vec![]);
        for status in ["clarified", "in-progress"] {
            let found = integrity(status, body, None);
            assert_eq!(found.len(), 1, "{status}: {found:?}");
            assert!(found[0].1.contains("open question"));
        }
    }

    #[test]
    fn a_none_list_item_does_not_block_a_clarified_spec() {
        let body = "## Acceptance Criteria\n\n- [ ] One.\n\n## Open Questions\n\n- None\n";
        assert_eq!(integrity("clarified", body, None), vec![]);
    }

    #[test]
    fn a_plan_heading_is_matched_without_regard_to_case() {
        let plan = "# Plan\n\n[spec](spec.md)\n\n## Technical decisions\n\nUse X.\n\n\
            ## AFFECTED FILES\n\n`src/a.rs`\n";
        assert_eq!(integrity("planned", GOOD_BODY, Some(plan)), vec![]);
    }

    #[test]
    fn an_absent_plan_section_is_reported_as_absent() {
        let no_files = "# Plan\n\n[spec](spec.md)\n\n## Technical Decisions\n\nUse X.\n";
        let found = integrity("planned", GOOD_BODY, Some(no_files));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("has no '## Affected Files' section"));
        assert!(!found[0].1.contains("lists no file"));
        let reworded = "# Plan\n\n[spec](spec.md)\n\n## Technical Decisions and Rationale\n\nUse X.\n\n\
            ## Affected Files\n\n`src/a.rs`\n";
        let found = integrity("planned", GOOD_BODY, Some(reworded));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0]
                .1
                .contains("has no '## Technical Decisions' section")
        );
    }

    #[test]
    fn a_plan_that_does_not_reference_its_spec_is_blocking() {
        let plan = GOOD_PLAN.replace("Implements [042 — Demo](spec.md).", "Implements the thing.");
        let found = integrity("planned", GOOD_BODY, Some(&plan));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, "plan-consistency");
        assert!(found[0].1.contains("does not reference its spec"));
        // A plan written before the template carried the link names its feature.
        let old = GOOD_PLAN.replace("Implements [042 — Demo](spec.md).", "# 042 — Demo Plan");
        assert_eq!(integrity("planned", GOOD_BODY, Some(&old)), vec![]);
        // Another spec's link is no reference to this one.
        let other = GOOD_PLAN
            .replace("(spec.md)", "(../043-other/spec.md)")
            .replace("[042 — Demo]", "[Other]");
        assert_eq!(integrity("planned", GOOD_BODY, Some(&other)).len(), 1);
    }

    /// A branch-scoped directory's number is `{identifier}.{n}`, not the part
    /// before its first `-`: the identifier may hold one, and then the first
    /// word of the name (`my`) would stand in for the number.
    #[test]
    fn a_branch_scoped_plan_is_matched_by_its_identifier_and_counter() {
        let feature = "my-branch.1-demo";
        let plan = |intro: &str| GOOD_PLAN.replace("Implements [042 — Demo](spec.md).", intro);
        let found = integrity_in(
            feature,
            "planned",
            GOOD_BODY,
            Some(&plan("Implements the thing for my users.")),
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("does not reference its spec"));
        // The token inside a longer one is no reference.
        for intro in ["Staged in xmy-branch.1.", "Staged in my-branch.12."] {
            let found = integrity_in(feature, "planned", GOOD_BODY, Some(&plan(intro)));
            assert_eq!(found.len(), 1, "{intro}: {found:?}");
        }
        // The number alone, the directory name and the link each reference it.
        for intro in [
            "Plan for my-branch.1.",
            "# my-branch.1-demo plan",
            "Implements [Demo](spec.md).",
        ] {
            let found = integrity_in(feature, "planned", GOOD_BODY, Some(&plan(intro)));
            assert_eq!(found, vec![], "{intro}");
        }
    }

    #[test]
    fn a_plan_with_no_decision_or_no_affected_path_is_blocking() {
        let no_decision = "# Plan\n\n[spec](spec.md)\n\n## Technical Decisions\n\n\
            <!-- decisions go here -->\n\n## Affected Files\n\n`src/a.rs`\n";
        let found = integrity("planned", GOOD_BODY, Some(no_decision));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("states no decision"));
        let no_path = "# Plan\n\n[spec](spec.md)\n\n## Technical Decisions\n\nUse X.\n\n\
            ## Affected Files\n\nTo be listed.\n";
        let found = integrity("planned", GOOD_BODY, Some(no_path));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("lists no file"));
        // The template's scaffold, a table inside a comment and a bare
        // header, lists nothing.
        let scaffold = no_path.replace(
            "To be listed.",
            "<!-- Example:\n\n| File | Action |\n| --- | --- |\n| `src/a` | Create |\n\n-->\n\n\
             | File | Action | Purpose |\n| --- | --- | --- |",
        );
        assert_eq!(integrity("planned", GOOD_BODY, Some(&scaffold)).len(), 1);
    }

    /// An adopter's plan lists its files in any spelling the template's
    /// planning aid admits: unbackticked bullets, extensionless root files,
    /// numbered items, a table of bare paths, or prose naming a path.
    #[test]
    fn affected_files_in_any_spelling_list_a_file() {
        let plan = |files: &str| {
            format!(
                "# Plan\n\n[spec](spec.md)\n\n## Technical Decisions\n\nUse X.\n\n\
                 ## Affected Files\n\n{files}\n"
            )
        };
        for files in [
            "- internal/widgets/widget.go",
            "- Makefile\n- Dockerfile",
            "1. Makefile",
            "+ Makefile",
            "1) Makefile",
            "| File | Action |\n| --- | --- |\n| Makefile | Modify |",
            "Edits internal/widgets/widget.go only.",
            "`Makefile`",
        ] {
            assert_eq!(
                integrity("planned", GOOD_BODY, Some(&plan(files))),
                vec![],
                "{files:?} lists a file"
            );
        }
    }

    /// The scenario's second edge case: no plan, no plan check.
    #[test]
    fn a_spec_with_no_plan_skips_plan_consistency() {
        assert_eq!(integrity("clarified", GOOD_BODY, None), vec![]);
    }

    /// A manifest that is a link leaving the project is not read: the set is
    /// empty, as it is for an adopter, whatever the outside file declares
    /// (`BE-INPUT-004`; 022 task 42).
    #[cfg(unix)]
    #[test]
    fn a_manifest_linked_outside_the_project_derives_no_destinations() {
        let repo = tempfile::tempdir().unwrap();
        seed_manifest(repo.path());
        assert!(!adopter_destinations(repo.path()).is_empty());

        let manifest =
            std::fs::read_to_string(repo.path().join("framework/bootstrap/ductus.md")).unwrap();
        std::fs::remove_file(repo.path().join("framework/bootstrap/ductus.md")).unwrap();
        let _outside = crate::primitives::outward::file(
            repo.path(),
            "framework/bootstrap/ductus.md",
            &manifest,
        );
        assert!(adopter_destinations(repo.path()).is_empty());
    }

    /// The `line-number-citations` findings of `result`, as (path, message).
    fn citation_findings(result: &Checked) -> Vec<(String, String)> {
        result
            .findings
            .iter()
            .filter(|f| f.family == LINE_CITATION_FAMILY)
            .map(|f| (f.path.clone(), f.message.clone()))
            .collect()
    }

    /// Append `text` to the artifact at `rel`.
    fn append(repo: &Path, rel: &str, text: &str) {
        let path = repo.join(rel);
        let mut body = fs::read_to_string(&path).unwrap();
        body.push_str(text);
        fs::write(path, body).unwrap();
    }

    /// A citation in each examined artifact is one blocking finding naming its
    /// line, and one in either run record is none (067 AC5).
    #[test]
    fn a_line_number_citation_is_reported_in_each_examined_artifact() {
        let tmp = tempdir().unwrap();
        let repo = tmp.path();
        seed_feature(repo, "draft", Some(CLEAN_REVIEW), Some(CLEAN_ANALYZE));
        for record in ["review.md", "analysis.md"] {
            append(
                repo,
                &format!("specs/{FEATURE}/{record}"),
                "\nAt `c.rs:9`.\n",
            );
        }
        write(
            repo,
            &format!("specs/{FEATURE}/spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# Demo\n\nSee `src/a.rs:12`.\n",
        );
        let others = [
            "plan.md",
            "tasks.md",
            "data-model.md",
            "research.md",
            "scenarios/s.md",
        ];
        for file in others {
            write(
                repo,
                &format!("specs/{FEATURE}/{file}"),
                "# X\n\nAt [b](b.md#L3).\n",
            );
        }
        let result = compute(&args(), repo).unwrap();
        let found = citation_findings(&result);
        let paths: Vec<String> = found.iter().map(|(path, _)| path.clone()).collect();
        let mut expected = vec![format!("specs/{FEATURE}/spec.md")];
        expected.extend(others.iter().map(|file| format!("specs/{FEATURE}/{file}")));
        assert_eq!(paths, expected);
        assert!(
            found[0].1.starts_with("line 8: `src/a.rs:12` cites"),
            "{found:?}"
        );
        assert!(
            found[1].1.starts_with("line 3: `b.md#L3` cites"),
            "{found:?}"
        );
        assert!(
            result
                .findings
                .iter()
                .filter(|f| f.family == LINE_CITATION_FAMILY)
                .all(|f| f.severity == AnalyzeSeverity::Blocking)
        );
    }

    /// A fenced line, a blockquote and a host's port are no finding; an HTML
    /// comment, one spanning lines included, is read, since AC5 excludes only
    /// fences and blockquotes.
    #[test]
    fn fenced_quoted_and_port_text_is_no_citation_finding() {
        let tmp = tempdir().unwrap();
        let repo = tmp.path();
        write(
            repo,
            &format!("specs/{FEATURE}/spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# Demo\n\n```text\nsrc/a.rs:12\n```\n\n\
             > Quoted `src/a.rs:12`.\n\nConnect to db.internal:5432.\n\n<!--\nsee src/b.rs:4\n-->\n",
        );
        let found = citation_findings(&compute(&args(), repo).unwrap());
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("`src/b.rs:4`"), "{found:?}");
    }

    /// A four-backtick block holding a triple-backtick example is one fenced
    /// block, so a citation inside its inner fence is no finding while the same
    /// token after the block is.
    #[test]
    fn a_nested_fence_hides_a_citation_until_the_outer_one_closes() {
        let tmp = tempdir().unwrap();
        let repo = tmp.path();
        write(
            repo,
            &format!("specs/{FEATURE}/spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# Demo\n\n````md\n```text\nsrc/a.rs:12\n```\nsrc/a.rs:13\n````\n\nSee `src/b.rs:4`.\n",
        );
        let found = citation_findings(&compute(&args(), repo).unwrap());
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("`src/b.rs:4`"), "{found:?}");
    }

    /// A line number set apart from its file in its own code span is reported
    /// too, since it is as much a line citation as one attached to its path.
    #[test]
    fn a_line_number_set_apart_from_its_file_is_reported() {
        let tmp = tempdir().unwrap();
        let repo = tmp.path();
        write(
            repo,
            &format!("specs/{FEATURE}/spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# Demo\n\nSee `src/a.rs:12` and `:388`.\n",
        );
        let found = citation_findings(&compute(&args(), repo).unwrap());
        let cited: Vec<&str> = found
            .iter()
            .map(|(_, message)| message.split('`').nth(1).unwrap())
            .collect();
        assert_eq!(cited, vec!["src/a.rs:12", ":388"], "{found:?}");
    }

    /// A bare `:N` span cannot be told from a port, so its finding names the remedy;
    /// a path-attached citation and a `#LN` span carry no hint (067's
    /// `a-bare-port-span-names-its-remedy`).
    #[test]
    fn a_bare_colon_span_names_the_port_remedy() {
        let tmp = tempdir().unwrap();
        let repo = tmp.path();
        write(
            repo,
            &format!("specs/{FEATURE}/spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# Demo\n\nSee `src/a.rs:12`, `:8080` and `#L3`.\n",
        );
        let found = citation_findings(&compute(&args(), repo).unwrap());
        let hinted: Vec<(&str, bool)> = found
            .iter()
            .map(|(_, message)| {
                (
                    message.split('`').nth(1).unwrap(),
                    message.contains("localhost:8080"),
                )
            })
            .collect();
        assert_eq!(
            hinted,
            vec![("src/a.rs:12", false), (":8080", true), ("#L3", false)],
            "{found:?}"
        );
    }

    /// An artifact the family cannot read is recorded as every family records one: a
    /// skipped target below `done` and a blocking finding at `done`, never passed over as
    /// clean (067 AC5, task 37). `research.md` is read by this family alone.
    #[test]
    fn an_unreadable_artifact_is_recorded_by_the_line_number_family() {
        for (status, at_done) in [("in-progress", false), ("done", true)] {
            let tmp = tempdir().unwrap();
            let repo = tmp.path();
            write(
                repo,
                &format!("specs/{FEATURE}/spec.md"),
                &format!("---\nstatus: {status}\ndependencies: []\n---\n\n# Demo\n"),
            );
            fs::write(
                repo.join(format!("specs/{FEATURE}/research.md")),
                [0xff, 0xfe, 0xfd],
            )
            .unwrap();
            let result = compute(&args(), repo).unwrap();
            let research = format!("specs/{FEATURE}/research.md");
            let skipped = result.skipped.iter().any(|target| {
                target.family == LINE_CITATION_FAMILY
                    && target.reason == "artifact-unreadable"
                    && target.path == research
            });
            let blocked = result.findings.iter().any(|finding| {
                finding.family == LINE_CITATION_FAMILY
                    && finding.severity == AnalyzeSeverity::Blocking
                    && finding.path == research
            });
            assert_eq!(
                (skipped, blocked),
                (!at_done, at_done),
                "{status}: {:?} {:?}",
                result.skipped,
                result.findings
            );
        }
    }

    /// The rule holds at every status, so the family is not status-gated.
    #[test]
    fn a_line_number_citation_is_reported_at_every_status() {
        for status in ["draft", "clarified", "in-progress", "done"] {
            let tmp = tempdir().unwrap();
            let repo = tmp.path();
            write(
                repo,
                &format!("specs/{FEATURE}/spec.md"),
                &format!(
                    "---\nstatus: {status}\ndependencies: []\n---\n\n# Demo\n\nSee `src/a.rs:12`.\n"
                ),
            );
            let found = citation_findings(&compute(&args(), repo).unwrap());
            assert_eq!(found.len(), 1, "{status}: {found:?}");
        }
    }
}

//! `prune-plan` — find the `plan.md` sections outside the design record, and
//! remove the ones the host lists.
//!
//! A plan records the design as it stands (§plan-phase), and its design
//! record is the plan template's own `##` sections, compared ASCII
//! case-insensitively ([`DESIGN_RECORD`]). A preview reports every other
//! `##` section with its size, a digest, the advisory `/{project}:analyze`
//! records for it, and whether `analysis.md` already stores a person's waiver for
//! that advisory. An apply removes the sections the host lists by heading
//! and digest, refusing the whole write when any of them changed since the
//! preview, because the host judged its moves against the text it read.
//!
//! Which pieces of a section last, and where each goes, is the host's
//! judgment. Everything here is deterministic, and no section's text ever
//! leaves the runtime.

use std::path::Path;

use sha2::{Digest, Sha256};

use crate::primitives::decisions::{RawDecision, read_decisions, same_key};
use crate::primitives::prune_tasks::{BoundedPruneResult, OpenRegion, bound_result};
use crate::primitives::prune_tasks::{one_feature_or_all, read_status, size_of};
use crate::primitives::read_tasks::adds_unchecked_box;
use crate::primitives::write_analysis::finding_key_of;
use crate::primitives::{
    ANALYSIS_RECORD_FILE, PrimitiveError, ProjectRepository, ReadSnapshot, Result, hex,
    join_blocks, line_ending_of, list_feature_dirs, parse_atx_heading, read_text, rel_path,
};
use crate::schema::paths;
use crate::schema::primitives::{
    DecisionOutcome, ListsForm, PlanFinding, PlanRemoval, PlanSection, PrunePlanArgs,
    PrunePlanResult, PrunePlanSummary, PruneWalk, PruneWalkEntry, SkipReason, SkippedFeature,
    UnexaminedTail,
};

/// The plan template's `##` headings, in template order — the design record.
/// A unit test ([`tests::design_record_matches_the_plan_template`]) holds this
/// to `framework/templates/spec/plan.md`, as `prune-tasks` holds its reset
/// body to the tasks template, so an adopter's customized template does not
/// apply.
const DESIGN_RECORD: [&str; 7] = [
    "Overview",
    "Technical Decisions",
    "Affected Files",
    "Data Model",
    "Trade-offs",
    "Open Questions Resolved",
    "Cross-spec impact",
];

/// The analyze family a section outside the design record is reported under.
const FAMILY: &str = "plan-record";

/// Whether `heading` names a design-record section.
fn is_design_record(heading: &str) -> bool {
    let heading = heading.trim();
    DESIGN_RECORD
        .iter()
        .any(|record| record.eq_ignore_ascii_case(heading))
}

/// The advisory for a section outside the design record. The one function
/// that builds it, so the finding `/{project}:analyze` records and the key
/// prune looks its stored decision up by cannot disagree.
pub(crate) fn plan_section_finding(heading: &str) -> PlanFinding {
    PlanFinding {
        family: FAMILY.to_string(),
        message: format!("plan.md §{heading} is outside the design record"),
    }
}

/// One segmented block of a plan: the preamble, a level-1 heading group, or
/// a `##` section.
struct Block {
    /// The heading of a `##` section; `None` for the preamble and a level-1
    /// heading group, which are always kept.
    heading: Option<String>,
    lines: Vec<String>,
}

impl Block {
    /// The section's text: its lines from the heading to the last non-blank
    /// line, joined by `\n`. The digest and the size both read this, so a
    /// blank line at a seam never changes either.
    fn text(&self) -> String {
        let end = self
            .lines
            .iter()
            .rposition(|line| !line.trim().is_empty())
            .map_or(0, |last| last + 1);
        self.lines[..end].join("\n")
    }
}

/// Segment `content` into blocks. A block opens at every heading of level 2
/// or above outside a fenced block or an HTML comment, so a `##` in either is
/// not structure, and a `###` stays inside the section that holds it.
fn segment(content: &str) -> (Vec<Block>, Option<UnexaminedTail>) {
    let mut region = OpenRegion::default();
    let mut blocks = vec![Block {
        heading: None,
        lines: Vec::new(),
    }];
    for (index, line) in content.lines().enumerate() {
        // `observe` runs first on every line, so the scanner advances in order.
        if !region.observe(index, line)
            && let Some((level, heading)) = parse_atx_heading(line)
            && level <= 2
        {
            blocks.push(Block {
                heading: (level == 2).then_some(heading),
                lines: vec![line.to_string()],
            });
            continue;
        }
        if let Some(block) = blocks.last_mut() {
            block.lines.push(line.to_string());
        }
    }
    (blocks, region.tail(0))
}

/// Execute the `prune-plan` primitive against the given project root: one
/// feature's preview or apply, or every feature's preview under `all`.
///
/// # Errors
///
/// - [`PrimitiveError::MissingArgument`] when neither `feature` nor `all` is
///   given, or when `apply` lists nothing to remove.
/// - [`PrimitiveError::InvalidArgument`] when both `feature` and `all` are
///   given, when `all` comes with `apply`, and when `remove` is given without
///   `apply` or names a design-record section.
/// - [`PrimitiveError::InvalidPath`] when `feature` would escape the spec root,
///   or when the feature directory, or a link inside it, resolves outside the
///   project.
/// - [`PrimitiveError::FeatureNotFound`] when the feature directory is absent.
/// - [`PrimitiveError::MissingSpecFile`] / [`PrimitiveError::StatusFieldMissing`]
///   / [`PrimitiveError::MissingFrontmatter`] /
///   [`PrimitiveError::UnclosedFrontmatter`] / [`PrimitiveError::Yaml`] when
///   the spec status cannot be read.
/// - [`PrimitiveError::Yaml`] when `analysis.md`'s `decisions:` list does not
///   parse, and [`PrimitiveError::UnclosedFrontmatter`] when its frontmatter
///   never closes — read as empty, either would propose every section already
///   decided.
/// - [`PrimitiveError::Git`] when a call against a `done` spec cannot read
///   HEAD for the reopen trigger.
/// - [`PrimitiveError::InvalidReadSize`] / [`PrimitiveError::Toml`] when
///   `[artifacts] read-size-bytes` is malformed or the config does not parse,
///   before any write.
/// - [`PrimitiveError::ChangedSinceRead`] when `plan.md` changed between the
///   apply's read and its write (`BE-TXN-002`): nothing is written and the
///   other writer's change stands, so the host re-runs the preview.
/// - [`PrimitiveError::Io`] on filesystem failure, a spec root that exists and
///   cannot be listed included.
///
/// Each error writes nothing, except a list file that cannot be written after
/// an applied removal: the removal stands (`bounded_lists::place`).
pub fn run(args: &PrunePlanArgs, repo: &Path) -> Result<PrunePlanResult> {
    let root = paths::Paths::load(repo)?.specs_root;
    let feature = one_feature_or_all("prune-plan", args.feature.as_deref(), args.all)?;
    // Refused before the `remove` list is checked, so a walk asked to apply is
    // told why it cannot rather than to list a section it then may not remove.
    if feature.is_none() && args.apply {
        return Err(PrimitiveError::InvalidArgument {
            primitive: "prune-plan".into(),
            argument: "apply".into(),
            reason: "each plan section is a judgment about one spec's content; \
                     apply one spec at a time"
                .into(),
        });
    }
    check_removals(args)?;
    // The read size bounds the result only after an applied removal is
    // written, so a malformed one halts here, before any write, rather than
    // fail a call whose writes stand.
    super::check_artifact_size::resolve_threshold(repo)?;
    let Some(feature) = feature else {
        let mut result = PrunePlanResult {
            summary: None,
            walk: Some(walk(args, repo, &root)?),
            form: ListsForm::Inline,
            lists_file: None,
        };
        bound_result(
            repo,
            "prune-plan",
            super::bounded_lists::ALL_SPECS,
            &mut result,
        )?;
        return Ok(result);
    };
    let mut result = PrunePlanResult {
        summary: Some(summarize(feature, args, repo, &root)?),
        walk: None,
        form: ListsForm::Inline,
        lists_file: None,
    };
    bound_result(repo, "prune-plan", feature, &mut result)?;
    Ok(result)
}

impl BoundedPruneResult for PrunePlanResult {
    fn lists(&self) -> serde_json::Value {
        match (&self.summary, &self.walk) {
            (Some(summary), _) => serde_json::json!({ "sections": &summary.sections }),
            (None, Some(walk)) => {
                serde_json::json!({ "features": &walk.features, "skipped": &walk.skipped })
            }
            (None, None) => serde_json::json!({}),
        }
    }

    fn move_to_file(&mut self, file: String) {
        self.form = ListsForm::File;
        self.lists_file = Some(file);
        if let Some(summary) = &mut self.summary {
            summary.sections = None;
        }
        if let Some(walk) = &mut self.walk {
            walk.features = None;
            walk.skipped = None;
        }
    }
}

/// Every feature's preview, in corpus order. A feature is listed when its
/// plan holds a section outside the record, when its `plan.md` carries an
/// `unexamined-tail`, or when it is a `done` spec whose tree already requires a
/// reopen — the one thing a walk must not drop, since `/{project}:prune` names
/// that reopen on the spec's row. Any other feature
/// is examined and left out, and one with no `plan.md` is skipped with that
/// reason, as is a feature directory whose name is not UTF-8 (`name-not-utf8`),
/// which is never examined.
fn walk(args: &PrunePlanArgs, repo: &Path, root: &str) -> Result<PruneWalk<PrunePlanSummary>> {
    let listed = list_feature_dirs(repo, root)?;
    let names = &listed.decoded;
    let mut features = Vec::new();
    let mut skipped = Vec::new();
    for feature in names {
        let summary = summarize(feature, args, repo, root)?;
        if summary.sections_count > 0
            || summary.reopen_required == Some(true)
            || summary.unexamined_tail.is_some()
        {
            features.push(PruneWalkEntry {
                feature: feature.clone(),
                summary,
            });
        } else if summary.missing {
            skipped.push(SkippedFeature {
                feature: feature.clone(),
                reason: SkipReason::NoPlanFile,
            });
        }
    }
    skipped.extend(name_not_utf8(&listed.undecodable));
    Ok(PruneWalk {
        examined: u32::try_from(names.len()).unwrap_or(u32::MAX),
        features_count: features.len(),
        unexamined_count: features
            .iter()
            .filter(|entry| entry.summary.unexamined_tail.is_some())
            .count(),
        features: Some(features),
        skipped_count: skipped.len(),
        skipped: Some(skipped),
    })
}

/// A walk's skip for each feature directory whose name is not UTF-8, named
/// lossily ([`super::ListedPaths`]): it has no spelling to open, so it is
/// neither read nor counted in `examined` (022 task 79). Shared with
/// `prune-tasks`' walk, which skips with the same reason.
pub(crate) fn name_not_utf8(undecodable: &[String]) -> impl Iterator<Item = SkippedFeature> + '_ {
    undecodable.iter().map(|feature| SkippedFeature {
        feature: feature.clone(),
        reason: SkipReason::NameNotUtf8,
    })
}

/// One feature's preview or apply.
fn summarize(
    feature: &str,
    args: &PrunePlanArgs,
    repo: &Path,
    root: &str,
) -> Result<PrunePlanSummary> {
    summarize_between(feature, args, repo, root, || {})
}

/// [`summarize`], calling `before_write` after everything is read and
/// computed and before the write, which a test replaces to change `plan.md`
/// in that window.
fn summarize_between(
    feature: &str,
    args: &PrunePlanArgs,
    repo: &Path,
    root: &str,
    before_write: impl FnOnce(),
) -> Result<PrunePlanSummary> {
    super::validate_feature_argument(repo, root, feature)?;
    let feature_dir = repo.join(root).join(feature);
    if !feature_dir.is_dir() {
        return Err(PrimitiveError::FeatureNotFound {
            root: root.to_string(),
            feature: feature.to_string(),
        });
    }
    let status = read_status(&feature_dir, root, feature)?;
    let plan_path = feature_dir.join("plan.md");
    let tasks_rel = format!("{root}/{feature}/tasks.md");

    // The snapshot is what the write compares against (`BE-TXN-002`).
    let snapshot = if plan_path.is_file() {
        Some(ReadSnapshot::read(
            repo,
            &format!("{root}/{feature}/plan.md"),
        )?)
    } else {
        None
    };
    let content = match &snapshot {
        Some(snapshot) => snapshot.text()?,
        None => None,
    };
    let (blocks, unexamined_tail) = content.map(segment).unwrap_or_default();
    let stored = read_decisions(&feature_dir, ANALYSIS_RECORD_FILE)?;
    let (examined, outside) = outside_record(&blocks, &stored);
    let (claimed, stale_sections) = claim(&outside, &args.remove);

    let before = content.unwrap_or_default();
    let ending = line_ending_of(before);
    let without = |drop: &[usize]| -> String {
        if drop.is_empty() {
            return before.to_string();
        }
        let kept: Vec<&[String]> = blocks
            .iter()
            .enumerate()
            .filter(|(idx, _)| !drop.contains(idx))
            .map(|(_, block)| block.lines.as_slice())
            .collect();
        join_blocks(&kept, ending)
    };

    // With no plan every listed removal is stale, so an apply over a missing
    // plan is refused by the same test.
    // A plan that ends inside an open region is never written: the lines
    // after the opener sit inside one block, so a section it swallowed could
    // be removed with it.
    let applied = args.apply && stale_sections.is_empty() && unexamined_tail.is_none();
    let after = if applied {
        without(&claimed)
    } else if args.apply {
        before.to_string()
    } else {
        let proposed: Vec<usize> = outside
            .iter()
            .filter(|(_, section)| !section.decided)
            .map(|(idx, _)| *idx)
            .collect();
        without(&proposed)
    };

    // Computed before the write, so an apply that cannot read HEAD writes
    // nothing. Only `tasks.md` can require one — a plan edit on a `done` spec
    // takes no back-edge (§spec-lifecycle) — so a reopen the tree already
    // carries, from edits made before the run, is known before the host
    // writes anything.
    let reopen_required = if status == "done" {
        Some(reopen_required(repo, &tasks_rel)?)
    } else {
        None
    };
    before_write();
    if applied && let Some(snapshot) = &snapshot {
        snapshot.write_if_unchanged(&after)?;
    }

    Ok(PrunePlanSummary {
        path: rel_path(&plan_path, repo),
        missing: content.is_none(),
        status,
        sections_examined: examined,
        sections_count: outside.len(),
        sections: Some(outside.into_iter().map(|(_, section)| section).collect()),
        applied,
        stale_sections,
        size_before: size_of(before),
        size_after: size_of(&after),
        reopen_required,
        unexamined_tail,
    })
}

/// Every section of `blocks` outside the design record, with the index of its
/// block, and the count of `##` sections read. A section is decided when
/// `stored` holds a well-formed waiver by a person under its finding's exact key:
/// the disposition rule waives every plan-record finding, which decides nothing
/// about where the section belongs (§plan-phase, spec 079).
fn outside_record(blocks: &[Block], stored: &[RawDecision]) -> (u32, Vec<(usize, PlanSection)>) {
    let decided = |finding: &PlanFinding| {
        let key = finding_key_of(&finding.family, &finding.message);
        stored.iter().any(|entry| {
            entry.to_ref().is_ok_and(|decision| {
                decision.outcome == DecisionOutcome::Waived
                    && !decision.by_rule
                    && same_key(&decision.key, &key)
            })
        })
    };
    let mut examined = 0u32;
    let mut outside = Vec::new();
    for (idx, block) in blocks.iter().enumerate() {
        let Some(heading) = block.heading.as_deref() else {
            continue;
        };
        examined += 1;
        if is_design_record(heading) {
            continue;
        }
        let text = block.text();
        let finding = plan_section_finding(heading);
        outside.push((
            idx,
            PlanSection {
                heading: heading.to_string(),
                ordinal: examined,
                lines: text.lines().count(),
                bytes: text.len(),
                digest: hex(&Sha256::digest(text.as_bytes())),
                decided: decided(&finding),
                finding,
            },
        ));
    }
    (examined, outside)
}

/// Match each removal to a distinct section of that heading and digest.
/// Returns the block indexes claimed and the heading of each removal left
/// unmatched — the section changed or went since the preview.
fn claim(outside: &[(usize, PlanSection)], remove: &[PlanRemoval]) -> (Vec<usize>, Vec<String>) {
    let mut claimed: Vec<usize> = Vec::new();
    let mut stale = Vec::new();
    for removal in remove {
        match outside.iter().find(|(idx, section)| {
            !claimed.contains(idx)
                && section.heading == removal.heading
                && section.digest == removal.digest
        }) {
            Some((idx, _)) => claimed.push(*idx),
            None => stale.push(removal.heading.clone()),
        }
    }
    (claimed, stale)
}

/// Refuse a `remove` list the call cannot honor: an apply that lists nothing,
/// a list with no apply to act on it, or a design-record section, which prune
/// never removes.
fn check_removals(args: &PrunePlanArgs) -> Result<()> {
    if args.apply && args.remove.is_empty() {
        return Err(PrimitiveError::MissingArgument {
            primitive: "prune-plan".into(),
            argument: "remove".into(),
            reason: "an apply removes the sections it lists, so list at least one".into(),
        });
    }
    if !args.apply && !args.remove.is_empty() {
        return Err(PrimitiveError::InvalidArgument {
            primitive: "prune-plan".into(),
            argument: "remove".into(),
            reason: "only an apply removes sections; pass apply with the list".into(),
        });
    }
    if let Some(record) = args
        .remove
        .iter()
        .find(|removal| is_design_record(&removal.heading))
    {
        return Err(PrimitiveError::InvalidArgument {
            primitive: "prune-plan".into(),
            argument: "remove".into(),
            reason: format!(
                "§{} is a design-record section, which prune never removes",
                record.heading
            ),
        });
    }
    Ok(())
}

/// Whether the tree takes a `done` spec's back-edge against HEAD: `tasks.md`
/// adds an unchecked checkbox to HEAD's, leaving the spec with work owed. An
/// edit confined to `plan.md` never does, whatever it corrects
/// (§spec-lifecycle). A `tasks.md` absent at HEAD holds no box, as
/// `read_tasks::adds_unchecked_box` reads it, so each one written since is new.
fn reopen_required(repo: &Path, tasks_rel: &str) -> Result<bool> {
    let head = ProjectRepository::discover(repo)?
        .read_at_head(tasks_rel)?
        .unwrap_or_default();
    let tasks = repo.join(tasks_rel);
    let now = if tasks.is_file() {
        read_text(&tasks)?
    } else {
        String::new()
    };
    Ok(adds_unchecked_box(&now, &head))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::primitives::git_fixture::{commit_all, write};
    use std::fs;
    use std::path::PathBuf;
    use tempfile::tempdir;

    const FEATURE: &str = "041-task-pruning";

    fn feature_dir(repo: &Path) -> PathBuf {
        repo.join("specs").join(FEATURE)
    }

    /// A project with `spec.md` at `status` and, when given, `plan.md`.
    fn project(repo: &Path, status: &str, plan: Option<&str>) {
        write(
            &feature_dir(repo).join("spec.md"),
            &format!("---\nstatus: {status}\ndependencies: []\n---\n\n# Spec\n"),
        );
        if let Some(plan) = plan {
            write(&feature_dir(repo).join("plan.md"), plan);
        }
    }

    fn preview() -> PrunePlanArgs {
        PrunePlanArgs {
            feature: Some(FEATURE.into()),
            all: false,
            apply: false,
            remove: Vec::new(),
        }
    }

    /// One feature's summary from a single-feature call.
    fn run(args: &PrunePlanArgs, repo: &Path) -> Result<PrunePlanSummary> {
        super::run(args, repo).map(|result| result.summary.expect("a single-feature summary"))
    }

    fn apply(sections: &[&PlanSection]) -> PrunePlanArgs {
        PrunePlanArgs {
            feature: Some(FEATURE.into()),
            all: false,
            apply: true,
            remove: sections
                .iter()
                .map(|section| PlanRemoval {
                    heading: section.heading.clone(),
                    digest: section.digest.clone(),
                })
                .collect(),
        }
    }

    fn plan_text(repo: &Path) -> String {
        fs::read_to_string(feature_dir(repo).join("plan.md")).unwrap()
    }

    const PLAN: &str = "# 041 — Plan\n\nImplements the spec.\n\n## Overview\n\nThe approach.\n\n## Technical Decisions\n\n### A decision\n\nWhy.\n\n## Implementation notes\n\nA journal entry.\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n\n## Trade-offs\n\nRejected X.\n";

    #[test]
    fn a_preview_reports_each_section_outside_the_record_and_writes_nothing() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        let result = run(&preview(), tmp.path()).unwrap();
        assert!(!result.missing);
        assert_eq!(result.sections_examined, 5);
        assert_eq!(result.sections_count, 1);
        let section = &result.sections.as_ref().unwrap()[0];
        assert_eq!(section.heading, "Implementation notes");
        assert_eq!(section.ordinal, 3);
        assert_eq!(section.lines, 3);
        assert_eq!(section.finding.family, "plan-record");
        assert_eq!(
            section.finding.message,
            "plan.md §Implementation notes is outside the design record"
        );
        assert!(!section.decided);
        assert!(!result.applied);
        assert!(result.reopen_required.is_none());
        assert!(result.size_after.bytes < result.size_before.bytes);
        assert_eq!(plan_text(tmp.path()), PLAN, "a preview must not write");
    }

    fn set_read_size(repo: &Path, bytes: u32) {
        write(
            &repo.join(".ductus/config.toml"),
            &format!("[artifacts]\nread-size-bytes = {bytes}\n"),
        );
    }

    /// Under the read size one feature's `sections` stay in the result, with
    /// their count, and no list file is written (spec 080, AC7).
    #[test]
    fn a_summary_under_the_read_size_keeps_its_sections_inline() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        set_read_size(tmp.path(), 50_000);
        let result = super::run(&preview(), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::Inline);
        assert_eq!(result.lists_file, None);
        let summary = result.summary.expect("a single-feature summary");
        assert_eq!(summary.sections_count, 1);
        assert_eq!(summary.sections.as_ref().map(Vec::len), Some(1));
        assert!(!tmp.path().join(".ductus/results").exists());
    }

    /// Past the read size one feature's `sections` move to a file, with their
    /// count inline in both forms: the count the walker reads the file by.
    #[test]
    fn a_summary_past_the_read_size_moves_its_sections_to_a_file() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        set_read_size(tmp.path(), 1);
        let result = super::run(&preview(), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        let summary = result.summary.clone().expect("a single-feature summary");
        assert_eq!(summary.sections, None);
        assert_eq!(summary.sections_count, 1);
        let file = tmp.path().join(result.lists_file.clone().unwrap());
        let lists: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(lists["sections"].as_array().map(Vec::len), Some(1));
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "prune-plan",
            &serde_json::to_value(&result).unwrap(),
            &lists,
        );
    }

    /// A malformed read size halts an applying call before the removal.
    #[test]
    fn a_malformed_read_size_halts_an_applying_call_before_any_write() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        let previewed = run(&preview(), tmp.path()).unwrap();
        write(
            &tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = \"big\"\n",
        );
        let err = super::run(
            &apply(&[&previewed.sections.as_ref().unwrap()[0]]),
            tmp.path(),
        )
        .unwrap_err();
        assert!(
            matches!(err, PrimitiveError::InvalidReadSize { .. }),
            "{err:?}"
        );
        assert_eq!(plan_text(tmp.path()), PLAN, "nothing written");
    }

    #[test]
    fn a_heading_inside_a_fence_or_a_comment_is_not_a_section() {
        let tmp = tempdir().unwrap();
        let plan = "# P\n\n## Overview\n\n```markdown\n## Not a section\n```\n\n<!--\n## Nor this\n-->\n\n## Technical Decisions\n\nText.\n";
        project(tmp.path(), "planned", Some(plan));
        let result = run(&preview(), tmp.path()).unwrap();
        assert_eq!(result.sections_examined, 2);
        assert_eq!(result.sections_count, 0);
        assert_eq!(result.sections, Some(Vec::new()));
    }

    #[test]
    fn headings_compare_case_insensitively() {
        let tmp = tempdir().unwrap();
        let plan = "# P\n\n## overview\n\nA.\n\n## TECHNICAL DECISIONS\n\nB.\n\n## Cross-Spec Impact\n\nC.\n\n## Tradeoffs\n\nD.\n";
        project(tmp.path(), "planned", Some(plan));
        let result = run(&preview(), tmp.path()).unwrap();
        let headings: Vec<&str> = result
            .sections
            .iter()
            .flatten()
            .map(|s| s.heading.as_str())
            .collect();
        // Case is ignored; punctuation is not.
        assert_eq!(headings, ["Tradeoffs"]);
    }

    #[test]
    fn an_apply_removes_the_listed_section_and_normalizes_the_seam() {
        let tmp = tempdir().unwrap();
        // No blank line between the section before and the one removed, so a
        // plain join would butt its last line against the next heading.
        let plan = PLAN.replace(
            "Why.\n\n## Implementation notes",
            "Why.\n## Implementation notes",
        );
        project(tmp.path(), "in-progress", Some(&plan));
        let previewed = run(&preview(), tmp.path()).unwrap();
        let result = run(
            &apply(&[&previewed.sections.as_ref().unwrap()[0]]),
            tmp.path(),
        )
        .unwrap();
        assert!(result.applied);
        assert_eq!(result.stale_sections, [] as [String; 0]);
        let written = plan_text(tmp.path());
        assert!(!written.contains("Implementation notes"));
        assert!(!written.contains("A journal entry."));
        assert!(written.contains("### A decision\n\nWhy.\n\n## Affected Files"));
        assert!(!written.contains("\n\n\n"));
        assert_eq!(result.size_after.bytes, written.len());
        // Only a call against a `done` spec computes the trigger.
        assert!(result.reopen_required.is_none());
    }

    /// A change to a section the apply does not touch, landing after the apply
    /// read the plan, is kept: the apply is refused, never written over it
    /// (`BE-TXN-002`). The digests of the listed sections still match, so only
    /// the compare before the rename sees it.
    #[test]
    fn an_apply_refuses_a_plan_changed_after_it_was_read() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        let previewed = run(&preview(), tmp.path()).unwrap();
        let args = apply(&[&previewed.sections.as_ref().unwrap()[0]]);
        let theirs = PLAN.replace("Rejected X.", "Rejected X, and Y.");
        let err = summarize_between(FEATURE, &args, tmp.path(), "specs", || {
            write(&feature_dir(tmp.path()).join("plan.md"), &theirs);
        })
        .unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::ChangedSinceRead { path }
                if path == Path::new("specs/041-task-pruning/plan.md")),
            "{err:?}"
        );
        assert_eq!(plan_text(tmp.path()), theirs);
    }

    #[test]
    fn a_digest_mismatch_refuses_the_whole_apply() {
        let tmp = tempdir().unwrap();
        let plan = format!("{PLAN}\n## Resuming from here\n\nOrder.\n");
        project(tmp.path(), "in-progress", Some(&plan));
        let previewed = run(&preview(), tmp.path()).unwrap();
        assert_eq!(previewed.sections_count, 2);
        // The journal changes after the preview; the other section does not.
        let edited = plan.replace("A journal entry.", "A journal entry, edited.");
        write(&feature_dir(tmp.path()).join("plan.md"), &edited);
        let result = run(
            &apply(&[
                &previewed.sections.as_ref().unwrap()[0],
                &previewed.sections.as_ref().unwrap()[1],
            ]),
            tmp.path(),
        )
        .unwrap();
        assert!(!result.applied);
        assert_eq!(result.stale_sections, ["Implementation notes"]);
        assert_eq!(
            plan_text(tmp.path()),
            edited,
            "a refused apply writes nothing, not even the unchanged section's removal"
        );
    }

    #[test]
    fn a_removal_naming_no_section_is_stale() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        let args = PrunePlanArgs {
            feature: Some(FEATURE.into()),
            all: false,
            apply: true,
            remove: vec![PlanRemoval {
                heading: "Gone".into(),
                digest: "00".into(),
            }],
        };
        let result = run(&args, tmp.path()).unwrap();
        assert!(!result.applied);
        assert_eq!(result.stale_sections, ["Gone"]);
        assert_eq!(plan_text(tmp.path()), PLAN);
    }

    #[test]
    fn a_design_record_section_is_never_removed() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        let args = PrunePlanArgs {
            feature: Some(FEATURE.into()),
            all: false,
            apply: true,
            remove: vec![PlanRemoval {
                heading: "overview".into(),
                digest: "00".into(),
            }],
        };
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(
            matches!(err, PrimitiveError::InvalidArgument { .. }),
            "{err}"
        );
        assert_eq!(plan_text(tmp.path()), PLAN);
    }

    #[test]
    fn remove_and_apply_come_together() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        let nothing_listed = PrunePlanArgs {
            feature: Some(FEATURE.into()),
            all: false,
            apply: true,
            remove: Vec::new(),
        };
        assert!(matches!(
            run(&nothing_listed, tmp.path()).unwrap_err(),
            PrimitiveError::MissingArgument { .. }
        ));
        let no_apply = PrunePlanArgs {
            feature: Some(FEATURE.into()),
            all: false,
            apply: false,
            remove: vec![PlanRemoval {
                heading: "Implementation notes".into(),
                digest: "00".into(),
            }],
        };
        assert!(matches!(
            run(&no_apply, tmp.path()).unwrap_err(),
            PrimitiveError::InvalidArgument { .. }
        ));
    }

    /// The disposition rule waives every plan-record finding, which decides nothing
    /// about where a section belongs, so `/prune` still proposes it (spec 079).
    #[test]
    fn a_waiver_the_rule_made_does_not_set_decided() {
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        project(tmp.path(), "done", Some(PLAN));
        write(
            &feature_dir(tmp.path()).join("analysis.md"),
            "---\nspec: 041-task-pruning\ndecisions:\n  - key: \"plan-record — plan.md §Implementation notes is outside the design record\"\n    outcome: waived\n    reason: not mechanical\n    decided-at: 2026-09-29T00:00:00Z\n    decided-by: rule\n---\n\n# Analysis\n",
        );
        commit_all(&repository, "done");
        let result = run(&preview(), tmp.path()).unwrap();
        assert!(result.sections_count > 0, "{result:?}");
        assert!(
            result
                .sections
                .iter()
                .flatten()
                .all(|section| !section.decided)
        );
    }

    #[test]
    fn a_stored_waiver_sets_decided() {
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let plan = format!("{PLAN}\n## Known limitations\n\nDesign.\n");
        project(tmp.path(), "done", Some(&plan));
        // A waiver of the journal's finding, a deferral of the limitations':
        // only the waiver marks its section decided.
        write(
            &feature_dir(tmp.path()).join("analysis.md"),
            "---\nspec: 041-task-pruning\ndecisions:\n  - key: \"plan-record — plan.md §Implementation notes is outside the design record\"\n    outcome: waived\n    reason: deliberate\n    decided-at: 2026-09-29T00:00:00Z\n    decided-by: a@b.c\n  - key: \"plan-record — plan.md §Known limitations is outside the design record\"\n    outcome: deferred\n    target: specs/041-task-pruning/tasks.md\n    decided-at: 2026-09-29T00:00:00Z\n    decided-by: a@b.c\n---\n\n# Analysis\n",
        );
        // A `done` spec's preview reads HEAD for the reopen trigger.
        commit_all(&repository, "done");
        let result = run(&preview(), tmp.path()).unwrap();
        let decided: Vec<(&str, bool)> = result
            .sections
            .iter()
            .flatten()
            .map(|s| (s.heading.as_str(), s.decided))
            .collect();
        assert_eq!(
            decided,
            [("Implementation notes", true), ("Known limitations", false)]
        );
        // The preview's size-after proposes only the undecided section.
        let only_limitations = size_of(&plan.replace("\n## Known limitations\n\nDesign.\n", ""));
        assert_eq!(result.size_after, only_limitations);
    }

    #[test]
    fn a_missing_plan_is_reported_not_an_error() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "clarified", None);
        let result = run(&preview(), tmp.path()).unwrap();
        assert!(result.missing);
        assert_eq!(result.sections_examined, 0);
        assert_eq!(result.sections, Some(Vec::new()));
        assert!(!feature_dir(tmp.path()).join("plan.md").exists());
    }

    fn all() -> PrunePlanArgs {
        PrunePlanArgs {
            feature: None,
            all: true,
            apply: false,
            remove: Vec::new(),
        }
    }

    /// The bound judges the result as it is sent, its own `form` included: a
    /// result exactly at the read size is inline, and one byte under it is
    /// not, for one feature and for a walk alike.
    #[test]
    fn a_result_is_held_to_the_read_size_as_it_is_sent() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        for args in [preview(), all()] {
            set_read_size(tmp.path(), 50_000);
            let whole = super::run(&args, tmp.path()).unwrap();
            assert_eq!(whole.form, ListsForm::Inline);
            let sent = serde_json::to_vec(&whole).unwrap().len();
            set_read_size(tmp.path(), u32::try_from(sent).unwrap());
            let fits = super::run(&args, tmp.path()).unwrap();
            assert_eq!(fits.form, ListsForm::Inline, "exactly at the size fits");
            set_read_size(tmp.path(), u32::try_from(sent - 1).unwrap());
            let over = super::run(&args, tmp.path()).unwrap();
            assert_eq!(over.form, ListsForm::File, "one byte over does not");
            assert!(over.lists_file.is_some());
        }
    }

    /// Past the read size a walk's `features` and `skipped` move to a file,
    /// with their counts inline, and the result carries `form` and
    /// `lists-file` once; its entries carry neither.
    #[test]
    fn a_walk_past_the_read_size_moves_its_lists_to_a_file() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        write(
            &tmp.path().join("specs/002-draft/spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# Spec\n",
        );
        set_read_size(tmp.path(), 1);
        let result = super::run(&all(), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        assert!(result.summary.is_none());
        let walk = result.walk.clone().expect("an all walk");
        assert_eq!((walk.features, walk.skipped), (None, None));
        assert_eq!((walk.features_count, walk.skipped_count), (1, 1));
        let file = tmp.path().join(result.lists_file.clone().unwrap());
        let lists: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(lists["features"].as_array().map(Vec::len), Some(1));
        assert_eq!(lists["skipped"].as_array().map(Vec::len), Some(1));
        assert!(lists["features"][0].get("form").is_none());
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "prune-plan",
            &serde_json::to_value(&result).unwrap(),
            &lists,
        );
    }

    #[test]
    fn a_walk_lists_plans_with_sections_outside_the_record_and_skips_missing_ones() {
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let clean = "# P\n\n## Overview\n\nA.\n";
        for (name, status, plan) in [
            ("1234.10-late", "done", Some(PLAN)),
            ("1234.2-early", "done", Some(PLAN)),
            ("002-first", "in-progress", Some(PLAN)),
            ("003-clean", "done", Some(clean)),
            ("004-draft", "draft", None),
        ] {
            let dir = tmp.path().join("specs").join(name);
            write(
                &dir.join("spec.md"),
                &format!("---\nstatus: {status}\ndependencies: []\n---\n\n# Spec\n"),
            );
            if let Some(plan) = plan {
                write(&dir.join("plan.md"), plan);
            }
        }
        // Each `done` spec's preview reads HEAD for the reopen trigger.
        commit_all(&repository, "corpus");
        let walk = super::run(&all(), tmp.path())
            .unwrap()
            .walk
            .expect("an all walk");
        let order: Vec<(&str, &str)> = walk
            .features
            .as_deref()
            .unwrap()
            .iter()
            .map(|f| (f.feature.as_str(), f.summary.status.as_str()))
            .collect();
        assert_eq!(
            order,
            [
                ("002-first", "in-progress"),
                ("1234.2-early", "done"),
                ("1234.10-late", "done")
            ]
        );
        assert_eq!(
            walk.skipped.as_deref().unwrap(),
            [SkippedFeature {
                feature: "004-draft".into(),
                reason: SkipReason::NoPlanFile,
            }]
        );
        assert_eq!(walk.examined, 5);
    }

    /// A walk is refused as a whole when one feature fails the path check,
    /// here a `plan.md` that links outside the project (scenario
    /// `a-path-argument-resolves-inside-its-base`, the corpus-walk edge case).
    #[cfg(unix)]
    #[test]
    fn a_walk_is_refused_by_a_feature_holding_an_outward_link() {
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        for name in ["002-first", "003-linked"] {
            let dir = tmp.path().join("specs").join(name);
            write(
                &dir.join("spec.md"),
                "---\nstatus: in-progress\ndependencies: []\n---\n\n# Spec\n",
            );
            write(&dir.join("plan.md"), PLAN);
        }
        commit_all(&repository, "corpus");
        let outside = tempdir().unwrap();
        fs::write(outside.path().join("plan.md"), PLAN).unwrap();
        let linked = tmp.path().join("specs/003-linked/plan.md");
        fs::remove_file(&linked).unwrap();
        std::os::unix::fs::symlink(outside.path().join("plan.md"), &linked).unwrap();
        let err = super::run(&all(), tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidPath { reason, .. }
                if reason.contains("plan.md")),
            "{err:?}"
        );
    }

    #[test]
    fn a_plan_walk_is_preview_only() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "done", Some(PLAN));
        let mut applying = all();
        applying.apply = true;
        applying.remove = vec![PlanRemoval {
            heading: "Implementation notes".into(),
            digest: "00".into(),
        }];
        let err = super::run(&applying, tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { argument, .. } if argument == "apply"),
            "{err}"
        );
        assert_eq!(plan_text(tmp.path()), PLAN);
        // Refused for the walk even with nothing listed, rather than being
        // told to list a section it then may not remove.
        let mut nothing_listed = all();
        nothing_listed.apply = true;
        let err = super::run(&nothing_listed, tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { argument, .. } if argument == "apply"),
            "{err}"
        );
        let mut neither = all();
        neither.all = false;
        assert!(matches!(
            super::run(&neither, tmp.path()).unwrap_err(),
            PrimitiveError::MissingArgument { .. }
        ));
    }

    #[test]
    fn a_walk_lists_a_done_spec_whose_tree_requires_a_reopen() {
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let clean = "# P\n\n## Overview\n\nA.\n\n## Technical Decisions\n\nWhy.\n";
        let spec = |name: &str, status: &str| {
            write(
                &tmp.path().join("specs").join(name).join("spec.md"),
                &format!("---\nstatus: {status}\ndependencies: []\n---\n\n# Spec\n"),
            );
        };
        spec("001-edited", "done");
        write(&tmp.path().join("specs/001-edited/plan.md"), clean);
        spec("002-no-plan", "done");
        write(
            &tmp.path().join("specs/002-no-plan/tasks.md"),
            "# Tasks\n\n## 1. Done\n\n- [x] a\n",
        );
        spec("003-quiet", "done");
        write(&tmp.path().join("specs/003-quiet/plan.md"), clean);
        spec("004-draft", "draft");
        commit_all(&repository, "corpus");
        // Edits made before the run: a design-record change, which does not
        // reopen (§spec-lifecycle), and owed work on a spec with no
        // plan, which does. Neither spec has a section to prune.
        write(
            &tmp.path().join("specs/001-edited/plan.md"),
            &clean.replace("Why.", "Why, as it now stands."),
        );
        write(
            &tmp.path().join("specs/002-no-plan/tasks.md"),
            "# Tasks\n\n## 1. Done\n\n- [x] a\n\n## 2. Owed\n\n- [ ] b\n",
        );
        let walk = super::run(&all(), tmp.path())
            .unwrap()
            .walk
            .expect("an all walk");
        let listed: Vec<(&str, Option<bool>)> = walk
            .features
            .as_deref()
            .unwrap()
            .iter()
            .map(|f| (f.feature.as_str(), f.summary.reopen_required))
            .collect();
        assert_eq!(listed, [("002-no-plan", Some(true))]);
        assert_eq!(
            walk.skipped.as_deref().unwrap(),
            [SkippedFeature {
                feature: "004-draft".into(),
                reason: SkipReason::NoPlanFile,
            }]
        );
        assert_eq!(walk.examined, 4);
    }

    #[test]
    fn a_section_listed_twice_is_claimed_once() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        let previewed = run(&preview(), tmp.path()).unwrap();
        let journal = &previewed.sections.as_ref().unwrap()[0];
        let result = run(&apply(&[journal, journal]), tmp.path()).unwrap();
        assert!(!result.applied);
        assert_eq!(result.stale_sections, ["Implementation notes"]);
        assert_eq!(plan_text(tmp.path()), PLAN);
    }

    #[test]
    fn an_apply_keeps_crlf_line_endings() {
        let tmp = tempdir().unwrap();
        let crlf = PLAN.replace('\n', "\r\n");
        project(tmp.path(), "in-progress", Some(&crlf));
        let previewed = run(&preview(), tmp.path()).unwrap();
        let result = run(
            &apply(&[&previewed.sections.as_ref().unwrap()[0]]),
            tmp.path(),
        )
        .unwrap();
        assert!(result.applied);
        let written = plan_text(tmp.path());
        assert!(!written.contains("Implementation notes"));
        assert_eq!(
            written.matches('\n').count(),
            written.matches("\r\n").count(),
            "every line ending stays CRLF: {written:?}"
        );
    }

    #[test]
    fn design_record_matches_the_plan_template() {
        let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf();
        let template =
            fs::read_to_string(repo_root.join("framework/templates/spec/plan.md")).unwrap();
        let headings: Vec<String> = segment(&template)
            .0
            .into_iter()
            .filter_map(|block| block.heading)
            .collect();
        assert_eq!(
            headings, DESIGN_RECORD,
            "DESIGN_RECORD drifted from framework/templates/spec/plan.md"
        );
    }

    // --- the reopen trigger ---------------------------------------------

    /// A committed `done` spec with `PLAN` and a fully checked `tasks.md`.
    fn committed_done_spec(root: &Path) -> git2::Repository {
        let repository = git2::Repository::init(root).unwrap();
        project(root, "done", Some(PLAN));
        write(
            &feature_dir(root).join("tasks.md"),
            "# Tasks\n\n## 1. Done\n\n- [x] a\n",
        );
        commit_all(&repository, "done");
        repository
    }

    fn remove_journal(root: &Path) -> PrunePlanSummary {
        let previewed = run(&preview(), root).unwrap();
        run(&apply(&[&previewed.sections.as_ref().unwrap()[0]]), root).unwrap()
    }

    #[test]
    fn a_removal_only_diff_does_not_reopen() {
        let tmp = tempdir().unwrap();
        let _repository = committed_done_spec(tmp.path());
        let result = remove_journal(tmp.path());
        assert!(result.applied);
        assert_eq!(result.reopen_required, Some(false));
    }

    /// HEAD holds no task list, so each box in one written since is new, as
    /// `read_tasks::adds_unchecked_box` reads it, and one holding none adds nothing.
    #[test]
    fn a_task_list_absent_at_head_counts_every_box() {
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        project(tmp.path(), "done", Some(PLAN));
        commit_all(&repository, "done, with no task list");
        write(
            &feature_dir(tmp.path()).join("tasks.md"),
            "# Tasks\n\n## 1. Done\n\n- [x] a\n",
        );
        assert_eq!(remove_journal(tmp.path()).reopen_required, Some(false));

        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        project(tmp.path(), "done", Some(PLAN));
        commit_all(&repository, "done, with no task list");
        write(
            &feature_dir(tmp.path()).join("tasks.md"),
            "# Tasks\n\n## 1. Owed\n\n- [ ] b\n",
        );
        assert_eq!(remove_journal(tmp.path()).reopen_required, Some(true));
    }

    #[test]
    fn a_changed_design_record_section_does_not_reopen() {
        // The host moves a decision home before the removal: a plan edit,
        // which takes no back-edge on a `done` spec (§spec-lifecycle).
        let tmp = tempdir().unwrap();
        let _repository = committed_done_spec(tmp.path());
        let moved = PLAN.replace("Why.\n", "Why, as it now stands.\n");
        write(&feature_dir(tmp.path()).join("plan.md"), &moved);
        let result = remove_journal(tmp.path());
        assert!(result.applied);
        assert_eq!(result.reopen_required, Some(false));
    }

    #[test]
    fn an_added_unchecked_task_reopens() {
        let tmp = tempdir().unwrap();
        let _repository = committed_done_spec(tmp.path());
        write(
            &feature_dir(tmp.path()).join("tasks.md"),
            "# Tasks\n\n## 1. Done\n\n- [x] a\n\n## 2. Owed\n\n- [ ] b\n",
        );
        let result = remove_journal(tmp.path());
        assert_eq!(result.reopen_required, Some(true));
    }

    #[test]
    fn an_unchecked_box_in_a_comment_or_a_fence_adds_nothing() {
        // The tasks template's guidance comment carries example `- [ ]` lines,
        // so a reset body holds them: they are not owed work.
        let tmp = tempdir().unwrap();
        let _repository = committed_done_spec(tmp.path());
        write(
            &feature_dir(tmp.path()).join("tasks.md"),
            "# Tasks\n\n## 1. Done\n\n- [x] a\n\n<!--\n- [ ] an example\n-->\n\n```markdown\n- [ ] another\n```\n",
        );
        let result = remove_journal(tmp.path());
        assert_eq!(result.reopen_required, Some(false));
    }

    #[test]
    fn adding_one_unchecked_box_and_checking_another_reopens() {
        // The count of unchecked boxes is unchanged; the diff still adds one.
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        project(tmp.path(), "done", Some(PLAN));
        write(
            &feature_dir(tmp.path()).join("tasks.md"),
            "# Tasks\n\n## 1. Owed\n\n- [ ] a\n",
        );
        commit_all(&repository, "done, carrying an unchecked box");
        write(
            &feature_dir(tmp.path()).join("tasks.md"),
            "# Tasks\n\n## 1. Owed\n\n- [x] a\n\n## 2. More\n\n- [ ] b\n",
        );
        let result = remove_journal(tmp.path());
        assert_eq!(result.reopen_required, Some(true));
    }

    #[test]
    fn moving_or_reindenting_an_unchecked_box_does_not_reopen() {
        let tmp = tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        project(tmp.path(), "done", Some(PLAN));
        write(
            &feature_dir(tmp.path()).join("tasks.md"),
            "# Tasks\n\n## 1. One\n\n- [ ] a\n\n## 2. Two\n\n- [x] b\n",
        );
        commit_all(&repository, "done, carrying an unchecked box");
        // The unchecked box moves under task 2 and is nested there.
        write(
            &feature_dir(tmp.path()).join("tasks.md"),
            "# Tasks\n\n## 1. One\n\nProse.\n\n## 2. Two\n\n- [x] b\n  - [ ] a\n",
        );
        let result = remove_journal(tmp.path());
        assert_eq!(result.reopen_required, Some(false));
    }

    #[test]
    fn a_preview_reports_the_reopen_the_tree_already_carries() {
        let tmp = tempdir().unwrap();
        let _repository = committed_done_spec(tmp.path());
        let clean = run(&preview(), tmp.path()).unwrap();
        assert_eq!(clean.reopen_required, Some(false));
        // Owed work added before the run is known at the preview.
        write(
            &feature_dir(tmp.path()).join("tasks.md"),
            "# Tasks\n\n## 1. Done\n\n- [x] a\n\n## 2. Owed\n\n- [ ] b\n",
        );
        let result = run(&preview(), tmp.path()).unwrap();
        assert_eq!(result.reopen_required, Some(true));
        assert!(!result.applied);
        assert_eq!(plan_text(tmp.path()), PLAN, "a preview must not write");
    }

    #[test]
    fn an_apply_that_cannot_read_head_writes_nothing() {
        // No repository: the trigger cannot be computed, and the removal must
        // not land ahead of the error.
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(PLAN));
        let previewed = run(&preview(), tmp.path()).unwrap();
        project(tmp.path(), "done", None);
        let err = run(
            &apply(&[&previewed.sections.as_ref().unwrap()[0]]),
            tmp.path(),
        )
        .unwrap_err();
        assert!(matches!(err, PrimitiveError::Git(..)), "{err}");
        assert_eq!(plan_text(tmp.path()), PLAN);
    }

    #[test]
    fn the_reopen_trigger_reads_head_from_a_project_in_a_repository_subdirectory() {
        let tmp = tempdir().unwrap();
        let (repository, root) = crate::primitives::git_fixture::subdirectory_project(tmp.path());
        project(&root, "done", Some(PLAN));
        write(
            &feature_dir(&root).join("tasks.md"),
            "# Tasks\n\n## 1. Done\n\n- [x] a\n",
        );
        commit_all(&repository, "done");
        write(
            &feature_dir(&root).join("tasks.md"),
            "# Tasks\n\n## 1. Done\n\n- [x] a\n\n## 2. Owed\n\n- [ ] b\n",
        );
        let result = remove_journal(&root);
        assert_eq!(result.reopen_required, Some(true));
    }

    /// A walk of a spec root that is a link out of the project is refused,
    /// not reported as a corpus that held no feature (`BE-INPUT-004`; 022
    /// task 48).
    #[cfg(unix)]
    #[test]
    fn a_walk_of_a_spec_root_linked_outside_the_project_is_refused() {
        let tmp = tempdir().unwrap();
        let _outside = crate::primitives::outward::dir(tmp.path(), "specs", |_| {});
        let result = super::run(&all(), tmp.path());
        assert!(crate::primitives::outward::refused(&result), "{result:?}");
    }

    /// A `## Notes` section outside the record holds a fence that never
    /// closes, and the design-record `## Technical Decisions` after it sits
    /// inside that fence, so it is part of the Notes block. Removing Notes
    /// would remove it too; the file is reported unexamined and no apply
    /// removes anything (spec 041, scenario
    /// `an-open-fenced-block-or-comment-is-not-examined`).
    const OPEN_FENCE_PLAN: &str = "# 041 — Plan\n\n## Overview\n\nThe approach.\n\n## Notes\n\n```sh\n\n## Technical Decisions\n\nWhy.\n";

    #[test]
    fn an_unclosed_fence_under_a_non_record_section_cannot_remove_the_design_record() {
        let tmp = tempdir().unwrap();
        project(tmp.path(), "in-progress", Some(OPEN_FENCE_PLAN));
        let previewed = run(&preview(), tmp.path()).unwrap();
        assert_eq!(
            previewed.unexamined_tail,
            Some(UnexaminedTail {
                from_line: 9,
                cause: crate::schema::primitives::TailCause::OpenFence
            })
        );
        let notes = previewed
            .sections
            .as_ref()
            .unwrap()
            .iter()
            .find(|section| section.heading == "Notes")
            .expect("Notes is outside the record");
        let applied = run(&apply(&[notes]), tmp.path()).unwrap();
        assert!(!applied.applied);
        assert_eq!(applied.stale_sections, [] as [String; 0]);
        assert!(applied.unexamined_tail.is_some());
        assert_eq!(plan_text(tmp.path()), OPEN_FENCE_PLAN, "nothing removed");
    }

    #[test]
    fn an_unclosed_comment_is_reported_with_its_cause() {
        let tmp = tempdir().unwrap();
        let plan = OPEN_FENCE_PLAN.replace("```sh", "<!-- a note");
        project(tmp.path(), "in-progress", Some(&plan));
        let result = run(&preview(), tmp.path()).unwrap();
        assert_eq!(
            result.unexamined_tail,
            Some(UnexaminedTail {
                from_line: 9,
                cause: crate::schema::primitives::TailCause::OpenComment
            })
        );
    }

    /// A closed fence reports no tail, the key absent from the wire.
    #[test]
    fn a_closed_fence_reports_no_tail() {
        let tmp = tempdir().unwrap();
        let plan = OPEN_FENCE_PLAN.replace("```sh\n\n", "```sh\n\n```\n\n");
        project(tmp.path(), "in-progress", Some(&plan));
        let result = run(&preview(), tmp.path()).unwrap();
        assert_eq!(result.unexamined_tail, None);
        let wire = serde_json::to_value(&result).unwrap();
        assert!(!wire.as_object().unwrap().contains_key("unexamined-tail"));
    }

    /// A walk lists a plan with a tail, though it holds no section outside the
    /// record to report, and counts it.
    #[test]
    fn a_walk_lists_a_plan_with_a_tail_and_counts_it() {
        let tmp = tempdir().unwrap();
        project(
            tmp.path(),
            "in-progress",
            Some("# P\n\n## Overview\n\n```sh\n\n## Technical Decisions\n"),
        );
        let other = tmp.path().join("specs/042-other");
        write(
            &other.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# Spec\n",
        );
        write(&other.join("plan.md"), "# P\n\n## Overview\n\nFine.\n");
        let walk_args = PrunePlanArgs {
            feature: None,
            all: true,
            apply: false,
            remove: Vec::new(),
        };
        let walk = super::run(&walk_args, tmp.path())
            .unwrap()
            .walk
            .expect("a walk");
        assert_eq!(walk.unexamined_count, 1);
        let listed: Vec<&str> = walk
            .features
            .as_ref()
            .unwrap()
            .iter()
            .map(|entry| entry.feature.as_str())
            .collect();
        assert_eq!(listed, [FEATURE]);
    }

    /// A walk skips a feature directory whose name is not UTF-8 as
    /// `name-not-utf8`, never counting it examined (022 task 79).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_walk_skips_an_undecodable_feature_directory() {
        let tmp = tempdir().unwrap();
        crate::primitives::git_fixture::undecodable_feature(tmp.path());
        let args = PrunePlanArgs {
            feature: None,
            all: true,
            apply: false,
            remove: Vec::new(),
        };
        let walked = walk(&args, tmp.path(), "specs").unwrap();
        assert_eq!(walked.examined, 0);
        assert_eq!(
            walked.skipped,
            Some(vec![SkippedFeature {
                feature: crate::primitives::git_fixture::UNDECODABLE_FEATURE.into(),
                reason: SkipReason::NameNotUtf8,
            }])
        );
    }
}

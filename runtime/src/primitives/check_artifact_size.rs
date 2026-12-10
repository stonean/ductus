//! `check-artifact-size` — warn when a spec artifact is larger than an agent can read in
//! one call (spec 063). What it measures and returns is
//! `schema::descriptions::CHECK_ARTIFACT_SIZE`.
//!
//! An agent's file reader returns only part of a file past a host-specific cap, and a
//! command that reads a spec artifact once, at setup, then works from part of it without
//! saying so — the failure §grounding's *A partial read is not a read* names. The warning
//! arrives where fixing it is cheapest: `/{project}:clarify` and `/{project}:plan` print
//! it and never gate on it, and `/{project}:analyze` records it as advisory.
//!
//! **Bytes, not tokens.** The runtime has no tokenizer, and the cap that matters differs
//! per host and per host setting, so a file's length on disk is the measurable proxy and
//! the threshold is a heuristic the project may set. The warning therefore says a file
//! *may* not be read in one call, never that it *will* be truncated.
//!
//! **Project files** (spec 063, scenario `project-files-are-measured`, for spec
//! 075) are a second subject set: `AGENTS.md` and the spec root's `system.md`,
//! `events.md` and `errors.md`, against the same threshold. `staged` measures
//! each one's index copy against its `HEAD` copy for the pre-commit hook.
//! Each project file's **parts** (spec 087), the markdown files directly under
//! its `.ductus/docs/` parts directory, are measured with them, as
//! `project_parts` lists them, with the integrity findings over them.
//!
//! **Bounded** (BE-PAYLOAD-001). `oversized`, `skipped` and `notices` grow with
//! a spec directory's scenario count, and `parts` and `part-findings` with the
//! project's parts, so [`run`] bounds them as `check-artifacts` bounds its
//! lists (`bounded_lists::place`): inline while the result fits `[artifacts]
//! read-size-bytes`, and past it in the file `lists-file` names, keyed by the
//! feature, or by [`PROJECT_FILES_KEY`] for a call naming none, with each
//! list's count inline in both forms. Writing that file is the primitive's
//! only write.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::primitives::decisions::{RawDecision, read_decisions};
use crate::primitives::prune_tasks::read_status;
use crate::primitives::{
    ANALYSIS_RECORD_FILE, PrimitiveError, ProjectRepository, Result, bounded_lists, flatten_line,
    project_parts, read_text, rel_path, scenario_name_cmp,
};
use crate::schema::config_keys;
use crate::schema::paths;
use crate::schema::primitives::{
    ArtifactFix, ArtifactKind, CheckArtifactSizeArgs, CheckArtifactSizeResult, DecisionsState,
    FixKind, ListsForm, OversizedArtifact, PartFinding, PartSize, ProjectFileKind, ProjectFileSize,
    ProjectSizeState, ReadSizeThreshold, SizeProjectHalf, SizeSpecHalf, SkippedTarget,
    ThresholdSource,
};

/// The finding family `/{project}:analyze` records an oversized artifact
/// under, and the family a skipped subject is listed under.
pub(crate) const FAMILY: &str = "artifact-size";

/// The skip reason for a subject that exists but could not be measured — the
/// reason `check-artifacts` and `write-analysis` already count as could not be
/// read.
pub const UNREADABLE: &str = "artifact-unreadable";

/// The fixed subjects, in subject order. Scenarios follow them. `research.md`,
/// `review.md`, `analysis.md` and any file the project added are never
/// subjects: no command reads the first, and the runtime regenerates the two
/// records whole on every run, so no fix applies to them (spec 063).
const FIXED_SUBJECTS: [(&str, ArtifactKind); 4] = [
    ("spec.md", ArtifactKind::Spec),
    ("plan.md", ArtifactKind::Plan),
    ("tasks.md", ArtifactKind::Tasks),
    ("data-model.md", ArtifactKind::DataModel),
];

/// The threshold when `[artifacts] read-size-bytes` is unset: the round
/// number below the smallest file recorded past a host's read cap (spec 063,
/// Resolved Questions).
pub(crate) const DEFAULT_READ_SIZE_BYTES: u64 = 50_000;

/// The smallest threshold a project may set. A threshold is a byte count every
/// read-page count is divided by, so zero is not one; there is no maximum.
pub(crate) const MIN_READ_SIZE_BYTES: u64 = 1;

/// The config section and key the threshold is read from.
pub(crate) const SECTION: &str = "artifacts";
pub(crate) const KEY: &str = "read-size-bytes";

/// The path segment a call naming no feature keys its list file by, under
/// `.ductus/results/check-artifact-size/`, in place of the feature: such a
/// call measures the four project files alone, which belong to no spec.
pub(crate) const PROJECT_FILES_KEY: &str = "project-files";

/// What [`compute`] measures, whole: [`CheckArtifactSizeResult`] before [`run`]
/// decides where its three lists go.
#[derive(Debug)]
struct Measured {
    threshold: ReadSizeThreshold,
    examined: u32,
    oversized: Vec<OversizedArtifact>,
    skipped: Vec<SkippedTarget>,
    notices: Vec<String>,
    spec: Option<SizeSpecHalf>,
    project: Option<SizeProjectHalf>,
}

/// Measure `args.feature`'s subject artifacts, the four project files, or
/// both, against the configured read size: [`whole`], returned through
/// [`bound`], with its lists inline while the result fits `[artifacts]
/// read-size-bytes`, and past it in the file `lists-file` names and only their
/// counts inline (`bounded_lists::place`).
///
/// # Errors
///
/// Every error [`compute`] returns, and those [`bound`] returns.
pub fn run(args: &CheckArtifactSizeArgs, repo: &Path) -> Result<CheckArtifactSizeResult> {
    bound(args, repo, whole(args, repo)?)
}

/// The result with every list inline, whatever its size: [`run`]'s before
/// [`bound`] places it. The CLI names each refused or unmeasurable subject
/// on stderr from it, so a blocked commit names every one even when the
/// result moves its lists to a file, as `check-corpus-links` names each
/// broken link.
///
/// # Errors
///
/// Every error [`compute`] returns.
pub fn whole(args: &CheckArtifactSizeArgs, repo: &Path) -> Result<CheckArtifactSizeResult> {
    let measured = compute(args, repo)?;
    Ok(CheckArtifactSizeResult {
        threshold: measured.threshold,
        examined: measured.examined,
        form: ListsForm::Inline,
        oversized_count: measured.oversized.len(),
        oversized: Some(measured.oversized),
        skipped_count: measured.skipped.len(),
        skipped: Some(measured.skipped),
        notices_count: measured.notices.len(),
        notices: Some(measured.notices),
        lists_file: None,
        spec: measured.spec,
        project: measured.project,
    })
}

/// Bound `result`, a [`whole`] result of `args`, to one read: inline while it
/// fits the read size, and past it with its lists in the file `lists-file`
/// names under the feature, or [`PROJECT_FILES_KEY`] for a call naming none.
/// The file holds `oversized`, `skipped` and `notices`, and the project half's
/// `parts`, `part-findings` and `refused` when the result counts them, each
/// present even when empty, since the exec walker restores every list the
/// result counts.
///
/// # Errors
///
/// Those `bounded_lists::place` returns for a list file that cannot be
/// written or a results directory that resolves outside the project. A file
/// that cannot be written fails the call, so a result never names lists that
/// are not on disk.
pub fn bound(
    args: &CheckArtifactSizeArgs,
    repo: &Path,
    mut result: CheckArtifactSizeResult,
) -> Result<CheckArtifactSizeResult> {
    let key = args.feature.as_deref().unwrap_or(PROJECT_FILES_KEY);
    let mut lists = serde_json::json!({
        "oversized": result.oversized,
        "skipped": result.skipped,
        "notices": result.notices,
    });
    if let Some(project) = &result.project {
        lists["parts"] = serde_json::json!(project.parts);
        if let Some(findings) = &project.part_findings {
            lists["part-findings"] = serde_json::json!(findings);
        }
        if let Some(refused) = &project.refused {
            lists["refused"] = serde_json::json!(refused);
        }
    }
    if let Some(file) = bounded_lists::place(repo, PRIMITIVE, key, &result, &lists)? {
        result.form = ListsForm::File;
        result.oversized = None;
        result.skipped = None;
        result.notices = None;
        if let Some(project) = &mut result.project {
            project.parts = None;
            project.part_findings = None;
            project.refused = None;
        }
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// What [`run`] measures, with every list whole.
///
/// # Errors
///
/// - [`PrimitiveError::MissingArgument`] when neither `feature` nor
///   `project-files` is named, or `staged` is set without `project-files`.
/// - [`PrimitiveError::InvalidArgument`] when `staged` is set with `feature`.
/// - [`PrimitiveError::InvalidPath`] when `feature` would escape the spec root,
///   or when the feature directory, or a link inside it, resolves outside the
///   project.
/// - [`PrimitiveError::FeatureNotFound`] when the feature directory is absent.
/// - [`PrimitiveError::MissingSpecFile`] / [`PrimitiveError::StatusFieldMissing`]
///   / [`PrimitiveError::MissingFrontmatter`] /
///   [`PrimitiveError::UnclosedFrontmatter`] / [`PrimitiveError::Yaml`] when
///   the spec status cannot be read: every fix's effect on a `done` spec turns
///   on it.
/// - [`PrimitiveError::Toml`] when the config file does not parse, as for
///   every config reader: the project's configuration is broken for every
///   command, and a size check is not the place to paper over that.
/// - [`PrimitiveError::InvalidReadSize`] when `[artifacts] read-size-bytes`
///   is set to anything but a positive whole number, or `artifacts` is not a
///   table: the project set a value, so the default never stands in for it.
/// - [`PrimitiveError::Io`] when the config file exists but cannot be read.
/// - [`PrimitiveError::Git`] when `staged` is set and the project's repository
///   or its `HEAD` cannot be read: a staged check that could not look never
///   reads as one that found nothing. An index that cannot be read is not an
///   error: each project file is then `unreadable` and listed in `skipped`, so
///   the CLI exits 1.
fn compute(args: &CheckArtifactSizeArgs, repo: &Path) -> Result<Measured> {
    check_args(args)?;
    let root = paths::Paths::load(repo)?.specs_root;
    let feature = match &args.feature {
        Some(feature) => {
            super::validate_feature_argument(repo, &root, feature)?;
            let feature_dir = repo.join(&root).join(feature);
            if !feature_dir.is_dir() {
                return Err(PrimitiveError::FeatureNotFound {
                    root,
                    feature: feature.clone(),
                });
            }
            let status = read_status(&feature_dir, &root, feature)?;
            Some((feature.clone(), feature_dir, status))
        }
        None => None,
    };
    let (threshold, mut notices) = resolve_threshold(repo)?;

    let mut skipped = Vec::new();
    let mut examined: u32 = 0;
    let mut oversized = Vec::new();
    if let Some((_, feature_dir, status)) = &feature {
        for (path, kind) in subjects(feature_dir, repo, &mut skipped) {
            let rel = rel_path(&path, repo);
            let Some(bytes) = measure(&path, &rel, &mut skipped) else {
                continue;
            };
            examined += 1;
            let pages = bytes.div_ceil(threshold.bytes).max(1);
            if pages >= 2 {
                oversized.push(oversized_artifact(
                    rel,
                    kind,
                    bytes,
                    pages,
                    threshold.bytes,
                    status,
                ));
            }
        }
    }

    let project = if args.project_files {
        Some(project_half(
            args.staged,
            (repo, &root),
            threshold.bytes,
            &mut examined,
            &mut oversized,
            &mut skipped,
        )?)
    } else {
        None
    };

    let spec = feature.map(|(feature, feature_dir, status)| SizeSpecHalf {
        decisions: decide(&feature_dir, repo, &mut oversized, &mut notices),
        path: rel_path(&feature_dir.join("spec.md"), repo),
        feature,
        status,
    });
    Ok(Measured {
        threshold,
        examined,
        oversized,
        skipped,
        notices,
        spec,
        project,
    })
}

/// The project half: the four project files and their parts, each measured,
/// with every measured one counted in `examined` and every one over
/// `threshold` appended to `oversized`, after the spec's subjects.
fn project_half(
    staged: bool,
    (repo, root): (&Path, &str),
    threshold: u64,
    examined: &mut u32,
    oversized: &mut Vec<OversizedArtifact>,
    skipped: &mut Vec<SkippedTarget>,
) -> Result<SizeProjectHalf> {
    let records = measure_project_files(staged, repo, root, threshold)?;
    for record in &records {
        if record.state == ProjectSizeState::Unreadable {
            skip(skipped, record.path.clone());
        }
    }
    let (parts, part_findings) = if staged {
        (staged_parts(repo, root, threshold, skipped)?, None)
    } else {
        let (parts, findings) = disk_parts(repo, root, skipped);
        (parts, Some(findings))
    };
    let measured = records
        .iter()
        .map(|record| (&record.path, record.bytes, ArtifactKind::ProjectFile))
        .chain(
            parts
                .iter()
                .map(|part| (&part.path, part.bytes, ArtifactKind::ProjectPart)),
        );
    for (path, bytes, kind) in measured {
        let Some(bytes) = bytes else {
            continue;
        };
        *examined += 1;
        let pages = bytes.div_ceil(threshold).max(1);
        if pages >= 2 {
            oversized.push(oversized_artifact(
                path.clone(),
                kind,
                bytes,
                pages,
                threshold,
                "",
            ));
        }
    }
    // Staged, every measured subject carries `refused`; without it none does.
    let refused = staged.then(|| {
        records
            .iter()
            .map(|record| (&record.path, record.refused))
            .chain(parts.iter().map(|part| (&part.path, part.refused)))
            .filter(|(_, refused)| *refused == Some(true))
            .map(|(path, _)| path.clone())
            .collect::<Vec<_>>()
    });
    Ok(SizeProjectHalf {
        project_files: records,
        parts_count: parts.len(),
        parts: Some(parts),
        part_findings_count: part_findings.as_ref().map(Vec::len),
        part_findings,
        refused_count: refused.as_ref().map(Vec::len),
        refused,
    })
}

const PRIMITIVE: &str = "check-artifact-size";

/// Refuse an argument set that names nothing to measure, or a staged mode
/// that has no project files to read or a feature it cannot read from the
/// index, before anything is read.
fn check_args(args: &CheckArtifactSizeArgs) -> Result<()> {
    if args.feature.is_none() && !args.project_files {
        return Err(PrimitiveError::MissingArgument {
            primitive: PRIMITIVE.into(),
            argument: "feature".into(),
            reason: "name a feature, or set project-files to measure the four project files".into(),
        });
    }
    if args.staged && !args.project_files {
        return Err(PrimitiveError::MissingArgument {
            primitive: PRIMITIVE.into(),
            argument: "project-files".into(),
            reason: "staged measures the project files' index copies, so set project-files".into(),
        });
    }
    if args.staged && args.feature.is_some() {
        return Err(PrimitiveError::InvalidArgument {
            primitive: PRIMITIVE.into(),
            argument: "staged".into(),
            reason: "staged measures project files only; drop feature".into(),
        });
    }
    Ok(())
}

/// The four project files, in subject order, each with its project-relative
/// path. `prune-project` takes them from here.
pub(crate) fn project_subjects(root: &str) -> [(ProjectFileKind, String); 4] {
    [
        (ProjectFileKind::Agents, "AGENTS.md".to_string()),
        (ProjectFileKind::System, format!("{root}/system.md")),
        (ProjectFileKind::Events, format!("{root}/events.md")),
        (ProjectFileKind::Errors, format!("{root}/errors.md")),
    ]
}

/// One record per project file. A file that does not exist is `absent`, which
/// a missing spec subject never is: a project with no `events.md` must read
/// differently from one whose `events.md` was measured.
fn measure_project_files(
    staged: bool,
    repo: &Path,
    root: &str,
    threshold: u64,
) -> Result<Vec<ProjectFileSize>> {
    let project = staged
        .then(|| ProjectRepository::discover(repo))
        .transpose()?;
    // Read once for every file: `staged_index` opens it afresh each call.
    let index = project
        .as_ref()
        .and_then(|project| project.staged_index().ok());
    let mut records = Vec::new();
    for (kind, rel) in project_subjects(root) {
        let record = |state, bytes: Option<u64>| ProjectFileSize {
            path: rel.clone(),
            kind,
            state,
            bytes,
            head_bytes: None,
            refused: None,
        };
        let Some(project) = &project else {
            let on_disk = repo.join(&rel);
            // A file that is, or lies under, a link leaving the project is
            // not opened: it is unreadable here, never measured (`BE-INPUT-004`).
            if super::leaves_project(repo, &rel) {
                records.push(record(ProjectSizeState::Unreadable, None));
                continue;
            }
            records.push(match on_disk.symlink_metadata() {
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    record(ProjectSizeState::Absent, None)
                }
                _ => match measure(&on_disk, &rel, &mut Vec::new()) {
                    Some(bytes) => record(ProjectSizeState::Measured, Some(bytes)),
                    None => record(ProjectSizeState::Unreadable, None),
                },
            });
            continue;
        };
        let mut entry = match staged_bytes(project, index.as_ref(), &rel) {
            Staged::Absent => record(ProjectSizeState::Absent, None),
            Staged::Unreadable => record(ProjectSizeState::Unreadable, None),
            Staged::Measured(bytes) => record(ProjectSizeState::Measured, Some(bytes)),
        };
        if let Some(bytes) = entry.bytes {
            let head = head_bytes(project, &rel)?;
            entry.head_bytes = head;
            entry.refused = Some(is_refused(bytes, head, threshold));
        }
        records.push(entry);
    }
    Ok(records)
}

/// The parts on disk (`project_parts`), each measured, and the integrity
/// findings over them. A part that is a link leaving the project is never
/// opened, and it and every directory that could not be listed are recorded
/// in `skipped`, so a part that could not be measured is unknown, never
/// absent.
fn disk_parts(
    repo: &Path,
    root: &str,
    skipped: &mut Vec<SkippedTarget>,
) -> (Vec<PartSize>, Vec<PartFinding>) {
    let found = project_parts::project_parts(repo, root);
    for dir in found.unlisted {
        skip(skipped, dir);
    }
    let parts = found
        .parts
        .into_iter()
        .map(|part| {
            let bytes = if part.outside {
                skip(skipped, part.path.clone());
                None
            } else {
                measure(&repo.join(&part.path), &part.path, skipped)
            };
            part_size(part.path, part.project_file, bytes, part.linked)
        })
        .collect();
    (parts, found.findings)
}

/// The parts the index holds: each entry directly under a parts directory
/// that names a markdown file (`project_parts::part_of`), measured on its
/// staged copy against its `HEAD` copy as a project file is. A part deleted
/// in this commit is no entry, so it is never refused. An index that cannot
/// be read records `.ductus/docs` in `skipped`: the parts it holds are
/// unknown.
///
/// # Errors
///
/// [`PrimitiveError::Git`] when the project's repository, or its `HEAD`,
/// cannot be read, as for a project file.
fn staged_parts(
    repo: &Path,
    root: &str,
    threshold: u64,
    skipped: &mut Vec<SkippedTarget>,
) -> Result<Vec<PartSize>> {
    let project = ProjectRepository::discover(repo)?;
    let Ok(index) = project.staged_index() else {
        skip(skipped, project_parts::DOCS_DIR.to_string());
        return Ok(Vec::new());
    };
    let subjects = project_subjects(root);
    // Each part with its project file, paired by the part's own kind.
    let mut found: Vec<(usize, String, String)> = index
        .iter()
        .filter_map(|entry| {
            let git_path = String::from_utf8_lossy(&entry.path).into_owned();
            let rel = project.to_project(&git_path)?;
            let kind = project_parts::part_of(rel)?;
            let order = project_parts::KINDS.iter().position(|k| *k == kind)?;
            let file = &subjects.iter().find(|(subject, _)| *subject == kind)?.1;
            Some((order, rel.to_string(), file.clone()))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| scenario_name_cmp(&a.1, &b.1)));
    // A conflicted path is one entry per stage: one part.
    found.dedup();
    let mut parts = Vec::new();
    for (_, rel, project_file) in found {
        let mut part = match staged_bytes(&project, Some(&index), &rel) {
            Staged::Measured(bytes) => part_size(rel, project_file, Some(bytes), None),
            // Listed by the index, yet no one staged copy is there to read.
            Staged::Absent | Staged::Unreadable => {
                skip(skipped, rel.clone());
                part_size(rel, project_file, None, None)
            }
        };
        if let Some(bytes) = part.bytes {
            part.head_bytes = head_bytes(&project, &part.path)?;
            part.refused = Some(is_refused(bytes, part.head_bytes, threshold));
        }
        parts.push(part);
    }
    Ok(parts)
}

/// Whether a staged file of `bytes` is refused: over `threshold`, and larger
/// than its `HEAD` copy when it has one, so a file left unchanged or shrunk
/// passes.
fn is_refused(bytes: u64, head: Option<u64>, threshold: u64) -> bool {
    bytes > threshold && head.is_none_or(|head| bytes > head)
}

/// A part's record: `measured` with its `bytes`, or `unreadable` without.
fn part_size(
    path: String,
    project_file: String,
    bytes: Option<u64>,
    linked: Option<bool>,
) -> PartSize {
    PartSize {
        path,
        project_file,
        state: if bytes.is_some() {
            ProjectSizeState::Measured
        } else {
            ProjectSizeState::Unreadable
        },
        bytes,
        linked,
        head_bytes: None,
        refused: None,
    }
}

/// A project file's copy in the index.
enum Staged {
    /// The index holds no copy: never added, or deleted in this commit.
    Absent,
    /// The index holds the path but its blob cannot be read, or it is in an
    /// unresolved conflict, so there is no one staged copy.
    Unreadable,
    Measured(u64),
}

/// `rel`'s copy in `index`, the pending commit's index
/// ([`ProjectRepository::staged_index`]), or `None` when it could not be read.
fn staged_bytes(project: &ProjectRepository, index: Option<&git2::Index>, rel: &str) -> Staged {
    let git_path = project.to_git(rel);
    let Some(index) = index else {
        return Staged::Unreadable;
    };
    let Some(entry) = index.get_path(Path::new(&git_path), 0) else {
        let conflicted = (1..=3).any(|stage| index.get_path(Path::new(&git_path), stage).is_some());
        return if conflicted {
            Staged::Unreadable
        } else {
            Staged::Absent
        };
    };
    match project.repository.find_blob(entry.id) {
        Ok(blob) => Staged::Measured(blob.size() as u64),
        Err(_) => Staged::Unreadable,
    }
}

/// The length of `rel`'s blob in `HEAD`'s tree: `None` when `HEAD` has no
/// copy, or the repository has no commits.
///
/// # Errors
///
/// [`PrimitiveError::Git`] when `HEAD` exists and cannot be read, so a staged
/// check that could not compare never reads as one that found no `HEAD` copy.
fn head_bytes(project: &ProjectRepository, rel: &str) -> Result<Option<u64>> {
    let head = match project.repository.head() {
        Ok(head) => head,
        Err(err) if err.code() == git2::ErrorCode::UnbornBranch => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    let tree = head.peel_to_commit()?.tree()?;
    let entry = match tree.get_path(Path::new(&project.to_git(rel))) {
        Ok(entry) => entry,
        Err(err) if err.code() == git2::ErrorCode::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    Ok(Some(project.repository.find_blob(entry.id())?.size() as u64))
}

/// Mark each oversized artifact a stored waiver still covers, and say
/// whether the stored decisions could be read.
///
/// `/{project}:analyze` matches a finding to a stored decision by judgment,
/// because most findings are worded by the host and drift. That cannot hold
/// the spec's numeric rule — a waiver holds until its file grows into
/// another read page (spec 063, AC10) — so this primitive decides it, as
/// `prune-plan` marks a plan section `decided`, and hands `/{project}:analyze`
/// the stored key to fire.
///
/// Unlike `prune-plan`, a list that cannot be read is not an error.
/// `/{project}:clarify` and `/{project}:plan` invoke this too, and must not
/// fail on a defect in a record they do not own. Nothing is decided then, and
/// a notice says why, so a reader never takes undecided for checked.
fn decide(
    feature_dir: &Path,
    repo: &Path,
    oversized: &mut [OversizedArtifact],
    notices: &mut Vec<String>,
) -> DecisionsState {
    let record = feature_dir.join(ANALYSIS_RECORD_FILE);
    if !record.is_file() {
        return DecisionsState::Absent;
    }
    let stored = match read_decisions(feature_dir, ANALYSIS_RECORD_FILE) {
        Ok(stored) => stored,
        Err(err) => {
            notices.push(format!(
                "the stored decisions in `{}` could not be read ({err}); no oversized \
                 artifact is treated as already waived",
                rel_path(&record, repo)
            ));
            return DecisionsState::Unreadable;
        }
    };
    for artifact in oversized.iter_mut() {
        artifact.decision_key = stored
            .iter()
            .find_map(|decision| covering_key(decision, &artifact.path, artifact.pages));
        artifact.decided = artifact.decision_key.is_some();
    }
    DecisionsState::Read
}

/// `decision`'s key when it is a waiver of `path` recorded at a read-page
/// count of at least `pages`. A deferred decision never covers a size: only a
/// waiver records that the operator accepted it. The outcome is read through
/// [`RawDecision::to_ref`], which owns the outcome names and their pre-076
/// aliases (`discarded`), so a malformed entry — a waiver naming work, say —
/// covers nothing, as it applies to nothing anywhere else (`QUAL-GROUND-001`).
fn covering_key(decision: &RawDecision, path: &str, pages: u64) -> Option<String> {
    if !decision
        .to_ref()
        .is_ok_and(|waiver| waiver.outcome == crate::schema::primitives::DecisionOutcome::Waived)
    {
        return None;
    }
    let key = decision.key.as_deref()?;
    let (recorded_path, recorded_pages) = parse_key(&flatten_line(key))?;
    (recorded_path == path && recorded_pages >= pages).then(|| key.to_string())
}

/// The path and read-page count a stored `artifact-size` key records, or
/// `None` for any other family or any key that does not parse under
/// [`finding_message`]'s format — an unparseable key is never matched.
fn parse_key(key: &str) -> Option<(String, u64)> {
    let (family, message) = key.split_once(" — ")?;
    if family.trim() != FAMILY {
        return None;
    }
    let (path, rest) = message.strip_prefix('`')?.split_once("` is ")?;
    let (bytes, rest) = rest.split_once(" bytes, ")?;
    let (pages, rest) = rest.split_once(" read pages at the ")?;
    let threshold = rest.strip_suffix("-byte read size")?;
    bytes.parse::<u64>().ok()?;
    threshold.parse::<u64>().ok()?;
    Some((path.to_string(), pages.parse().ok()?))
}

/// Every subject that exists, in subject order. A missing fixed subject is
/// left out silently: at `draft` a missing `plan.md` is a state, not a gap in
/// the check. A `scenarios/` directory that exists but cannot be listed is
/// one skipped entry, never an empty list, since a listing nobody could read
/// says nothing about what it holds.
fn subjects(
    feature_dir: &Path,
    repo: &Path,
    skipped: &mut Vec<SkippedTarget>,
) -> Vec<(PathBuf, ArtifactKind)> {
    let mut found: Vec<(PathBuf, ArtifactKind)> = FIXED_SUBJECTS
        .iter()
        .map(|(name, kind)| (feature_dir.join(name), *kind))
        .filter(|(path, _)| path.symlink_metadata().is_ok())
        .collect();
    let scenarios = feature_dir.join("scenarios");
    if !scenarios.is_dir() {
        return found;
    }
    let Ok(entries) = std::fs::read_dir(&scenarios) else {
        skip(skipped, rel_path(&scenarios, repo));
        return found;
    };
    let names = scenario_names(
        entries.map(|entry| entry.map(|entry| entry.file_name())),
        |name| scenarios.join(name).is_dir(),
        &rel_path(&scenarios, repo),
        skipped,
    );
    found.extend(
        names
            .into_iter()
            .map(|name| (scenarios.join(name), ArtifactKind::Scenario)),
    );
    found
}

/// The scenario names in one listing of `scenarios/` (`listing`), in the
/// shared scenario ordering: each `*.md` that is not a directory.
///
/// Nothing in the listing is dropped without a trace (`QUAL-CLAIM-001`). An
/// entry the listing returned as an error leaves the directory not fully
/// listed, so the directory is recorded skipped, once, as an unlistable one
/// is. A name that is not valid UTF-8 is kept and measured like any other,
/// its path reported lossily: dropping it, as the shared scenario lister
/// does, would leave a scenario unmeasured under a result that reads as fully
/// examined.
fn scenario_names(
    entries: impl IntoIterator<Item = std::io::Result<OsString>>,
    is_dir: impl Fn(&OsStr) -> bool,
    listing: &str,
    skipped: &mut Vec<SkippedTarget>,
) -> Vec<OsString> {
    let mut names = Vec::new();
    let mut complete = true;
    for entry in entries {
        let Ok(name) = entry else {
            complete = false;
            continue;
        };
        let markdown = Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
        if markdown && !is_dir(&name) {
            names.push(name);
        }
    }
    if !complete {
        skip(skipped, listing.to_string());
    }
    // The raw bytes break a tie only lossy names can produce.
    names.sort_by(|a, b| {
        scenario_name_cmp(&a.to_string_lossy(), &b.to_string_lossy()).then_with(|| a.cmp(b))
    });
    names
}

/// A subject's length on disk, or `None` after recording it skipped when it
/// cannot be opened for reading or is not a regular file. The length is the
/// file's metadata, read without the content: the bytes an agent's reader
/// receives, line endings and multi-byte characters included, at the cost of
/// one stat rather than a read of the very file that may be too large.
fn measure(path: &Path, rel: &str, skipped: &mut Vec<SkippedTarget>) -> Option<u64> {
    let measured = std::fs::File::open(path)
        .and_then(|file| file.metadata())
        .ok()
        .filter(std::fs::Metadata::is_file)
        .map(|metadata| metadata.len());
    if measured.is_none() {
        skip(skipped, rel.to_string());
    }
    measured
}

fn skip(skipped: &mut Vec<SkippedTarget>, path: String) {
    skipped.push(SkippedTarget {
        family: FAMILY.into(),
        reason: UNREADABLE.into(),
        path,
    });
}

/// The record for one subject over the threshold: its fixes, the warning the
/// commands print, and the finding message `/{project}:analyze` records.
fn oversized_artifact(
    path: String,
    kind: ArtifactKind,
    bytes: u64,
    pages: u64,
    threshold: u64,
    status: &str,
) -> OversizedArtifact {
    let fixes: Vec<ArtifactFix> = fix_plan(kind)
        .into_iter()
        .map(|(fix, text)| ArtifactFix {
            fix,
            text: text.to_string(),
        })
        .collect();
    let listed: Vec<&str> = fixes.iter().map(|fix| fix.text.as_str()).collect();
    let mut warning = format!(
        "`{path}` is {bytes} bytes, over the {threshold}-byte read size ({pages} read pages), \
         so an agent may not read it in one call. Fixes: {}.",
        listed.join("; ")
    );
    if status == "done" {
        warning.push(' ');
        warning.push_str(DONE_RULE);
    }
    let message = finding_message(&path, bytes, pages, threshold);
    OversizedArtifact {
        path,
        kind,
        bytes,
        pages,
        fixes,
        warning,
        message,
        decided: false,
        decision_key: None,
    }
}

/// The `artifact-size` finding message. Its format is a contract: the
/// decided rule parses a stored key back under it, so the numbers carry no
/// separators and the path is the only backticked span.
pub(crate) fn finding_message(path: &str, bytes: u64, pages: u64, threshold: u64) -> String {
    format!("`{path}` is {bytes} bytes, {pages} read pages at the {threshold}-byte read size")
}

/// The manual split route: no command splits a spec, so the text names the
/// steps and only commands that exist.
macro_rules! split_route {
    () => {
        "split the spec by hand, since no command splits one, when a slice can reach done \
         on its own: create the new spec with the specify command, move the content into it, \
         and link it from this one"
    };
}

const SPLIT: &str = split_route!();

/// A `tasks.md` still over the threshold once pruned means the spec itself is
/// too big, so the spec's own fixes follow the prune.
const SPLIT_AFTER_PRUNE: &str = concat!(
    "if it is still over the read size after pruning, the spec itself is too big: ",
    split_route!()
);

/// The fixes for `kind`, in the spec's order.
fn fix_plan(kind: ArtifactKind) -> Vec<(FixKind, &'static str)> {
    match kind {
        ArtifactKind::Tasks => vec![
            (
                FixKind::Prune,
                "prune its spent task sections with the prune command",
            ),
            (FixKind::Split, SPLIT_AFTER_PRUNE),
            (FixKind::Trim, "or trim spec.md"),
        ],
        ArtifactKind::Spec => vec![(FixKind::Split, SPLIT), (FixKind::Trim, "trim spec.md")],
        ArtifactKind::Plan => vec![
            (FixKind::Split, SPLIT),
            (
                FixKind::Trim,
                "trim plan.md: its code sketches, and the Affected Files rows for finished work",
            ),
        ],
        ArtifactKind::DataModel => vec![
            (FixKind::Split, SPLIT),
            (
                FixKind::Trim,
                "trim data-model.md, never into sub-files: the review's contract digest \
                 tracks data-model.md by its exact name",
            ),
        ],
        ArtifactKind::Scenario => vec![(
            FixKind::Promote,
            "promote the scenario to its own spec with the specify command (§scenario-promotion)",
        )],
        ArtifactKind::ProjectFile => vec![(
            FixKind::PruneProject,
            "move its entries to their homes with the prune command, run as prune --project",
        )],
        ArtifactKind::ProjectPart => vec![(
            FixKind::SplitPart,
            "split it into sibling parts in its parts directory, each named by a pointer in its \
             project file, since parts do not nest",
        )],
    }
}

/// What any fix does to a `done` spec, stated once after a `done` spec's fixes:
/// a `done` spec is `in-progress` exactly while its `tasks.md` holds an
/// unchecked box or its `spec.md` an unticked criterion (§spec-lifecycle, spec
/// 084), so the state the fix leaves decides, never the fix's kind. A project
/// file belongs to no spec, and its caller passes it no status.
const DONE_RULE: &str = "A fix reopens this done spec only if it leaves an unchecked box in its \
                         tasks.md or an unticked criterion in its spec.md.";

/// The threshold to check at, and a notice for each key in `[artifacts]`
/// the shared registry does not recognize (spec 019): a mistyped
/// `read-size-byte` beside an unset `read-size-bytes` is named rather than
/// leaving the default to apply without a word.
///
/// The file is found through the config ladder every reader uses. The key is
/// read as a raw value so a wrong type is named by setting and value rather
/// than surfacing as a parse error: anything but a positive integer halts
/// with [`PrimitiveError::InvalidReadSize`], and so does a non-table
/// `artifacts`, since it cannot hold the key. Only an unset key, or an absent
/// file, means the default (`CFG-ENV-008`). `prune-project` judges the
/// project files' `over-limit` by it too, and `resolve-constitutions`'
/// measured entry each loaded shared constitution's, so all three read one
/// limit one way.
pub(crate) fn resolve_threshold(repo: &Path) -> Result<(ReadSizeThreshold, Vec<String>)> {
    let (path, name) = paths::resolve_config(repo);
    super::contained_file(repo, &path)?;
    if super::is_missing(&path) {
        return Ok((DEFAULT_THRESHOLD, Vec::new()));
    }
    let content = read_text(&path)?;
    let parsed: toml::Table = toml::from_str(&content).map_err(|source| PrimitiveError::Toml {
        path: path.clone(),
        source,
    })?;
    let threshold = configured_threshold(&parsed, path)?;
    let notices = config_keys::unknown_keys_in(&parsed, &[SECTION])
        .iter()
        .map(|key| key.notice(name))
        .collect();
    Ok((threshold, notices))
}

/// The threshold when `[artifacts] read-size-bytes` is unset.
const DEFAULT_THRESHOLD: ReadSizeThreshold = ReadSizeThreshold {
    bytes: DEFAULT_READ_SIZE_BYTES,
    source: ThresholdSource::Default,
};

/// The threshold `parsed`, the config file at `path`, sets, or the default
/// when it sets none.
fn configured_threshold(parsed: &toml::Table, path: PathBuf) -> Result<ReadSizeThreshold> {
    let (setting, value) = match parsed.get(SECTION) {
        None => return Ok(DEFAULT_THRESHOLD),
        Some(toml::Value::Table(section)) => match section.get(KEY) {
            None => return Ok(DEFAULT_THRESHOLD),
            Some(value) => {
                if let toml::Value::Integer(bytes) = value
                    && let Ok(bytes) = u64::try_from(*bytes)
                    && bytes >= MIN_READ_SIZE_BYTES
                {
                    return Ok(ReadSizeThreshold {
                        bytes,
                        source: ThresholdSource::Config,
                    });
                }
                (format!("[{SECTION}] {KEY}"), value)
            }
        },
        // Whatever it holds, a non-table `artifacts` cannot carry the key.
        Some(other) => (SECTION.to_string(), other),
    };
    Err(PrimitiveError::InvalidReadSize {
        path,
        setting,
        value: flatten_line(&value.to_string()),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use tempfile::TempDir;

    /// A dangling `.ductus/config.toml` is a config that exists and cannot be
    /// read: the limit's resolution reports it naming the file, never the
    /// default.
    #[cfg(unix)]
    #[test]
    fn a_dangling_config_link_halts_the_threshold_naming_it() {
        let tmp = repo(None);
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::os::unix::fs::symlink(
            tmp.path().join("gone.toml"),
            tmp.path().join(".ductus/config.toml"),
        )
        .unwrap();
        let err = resolve_threshold(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("config.toml"), "{err}");
    }

    /// A repo holding one draft spec, and `config` at `.ductus/config.toml`
    /// when given.
    fn repo(config: Option<&str>) -> TempDir {
        let tmp = TempDir::new().unwrap();
        let feature = tmp.path().join("specs/001-a");
        std::fs::create_dir_all(&feature).unwrap();
        std::fs::write(
            feature.join("spec.md"),
            "---\nstatus: draft\n---\n\n# 001 — A\n",
        )
        .unwrap();
        if let Some(body) = config {
            std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
            std::fs::write(tmp.path().join(".ductus/config.toml"), body).unwrap();
        }
        tmp
    }

    fn spec_half(result: &Measured) -> &SizeSpecHalf {
        result.spec.as_ref().expect("a feature half")
    }

    fn check(tmp: &TempDir) -> Result<Measured> {
        compute(
            &CheckArtifactSizeArgs {
                feature: Some("001-a".into()),
                ..Default::default()
            },
            tmp.path(),
        )
    }

    #[test]
    fn no_config_file_is_the_default() {
        let result = check(&repo(None)).unwrap();
        assert_eq!(result.threshold.bytes, 50_000);
        assert_eq!(result.threshold.source, ThresholdSource::Default);
        assert_eq!(result.notices, [] as [String; 0]);
        assert_eq!(spec_half(&result).status, "draft");
    }

    #[test]
    fn an_unset_key_is_the_default() {
        for config in ["[paths]\nspecs-root = \"specs\"\n", "[artifacts]\n"] {
            let result = check(&repo(Some(config))).unwrap();
            assert_eq!(
                result.threshold.source,
                ThresholdSource::Default,
                "{config}"
            );
            assert_eq!(result.threshold.bytes, 50_000);
            assert_eq!(result.notices, [] as [String; 0]);
        }
    }

    #[test]
    fn a_mistyped_key_is_named_and_the_default_applies() {
        // `read-size-byte` for `read-size-bytes` would otherwise leave the
        // check at the default without a word (spec 019); a section the
        // primitive does not read is not its to report.
        let result = check(&repo(Some(
            "[artifacts]\nread-size-byte = 80000\n[rules]\nsurface = []\n",
        )))
        .unwrap();
        assert_eq!(result.threshold.source, ThresholdSource::Default);
        assert_eq!(result.threshold.bytes, 50_000);
        assert_eq!(
            result.notices,
            [
                "unknown config key: [artifacts] read-size-byte (.ductus/config.toml) — this version of ductus does not read it"
            ]
        );
        // Beside a valid setting, the setting still applies.
        let result = check(&repo(Some(
            "[artifacts]\nread-size-bytes = 120000\nread-size = 1\n",
        )))
        .unwrap();
        assert_eq!(result.threshold.bytes, 120_000);
        assert_eq!(result.notices.len(), 1, "{:?}", result.notices);
    }

    #[test]
    fn the_registry_recognizes_every_key_this_reader_reads() {
        use crate::schema::config_keys::unrecognized;
        assert_eq!(unrecognized(&[], &[SECTION]), [] as [String; 0]);
        assert_eq!(unrecognized(&[SECTION], &[KEY]), [] as [String; 0]);
    }

    #[test]
    fn a_positive_integer_is_used() {
        let result = check(&repo(Some("[artifacts]\nread-size-bytes = 120000\n"))).unwrap();
        assert_eq!(result.threshold.bytes, 120_000);
        assert_eq!(result.threshold.source, ThresholdSource::Config);
        assert_eq!(result.notices, [] as [String; 0]);
        // Lowering it is as valid as raising it.
        let result = check(&repo(Some("[artifacts]\nread-size-bytes = 1\n"))).unwrap();
        assert_eq!(result.threshold.bytes, 1);
    }

    /// The error a present but invalid setting halts with: the setting, the
    /// value as written, and the message that names both with the file and
    /// the accepted form.
    fn invalid(config: &str) -> (String, String, String) {
        let err = check(&repo(Some(config))).unwrap_err();
        let message = err.to_string();
        let PrimitiveError::InvalidReadSize {
            path,
            setting,
            value,
        } = err
        else {
            panic!("expected InvalidReadSize, got {err:?}");
        };
        assert!(path.ends_with(".ductus/config.toml"), "{}", path.display());
        (setting, value, message)
    }

    #[test]
    fn every_invalid_shape_halts_naming_the_setting_and_value() {
        // A string, a fraction, an array and a boolean do not parse as a
        // whole number (CFG-ENV-008); zero and a negative parse but fall
        // below the minimum of 1 (CFG-ENV-005). All halt alike, and none
        // falls back to the default.
        for (value, written) in [
            ("\"50kb\"", "\"50kb\""),
            ("50000.5", "50000.5"),
            ("0", "0"),
            ("-1", "-1"),
            ("[50000]", "[50000]"),
            ("true", "true"),
        ] {
            let config = format!("[artifacts]\nread-size-bytes = {value}\n");
            let (setting, rejected, message) = invalid(&config);
            assert_eq!(setting, "[artifacts] read-size-bytes", "{value}");
            assert_eq!(rejected, written, "{value}");
            assert!(message.contains(written), "{message}");
            assert!(
                message.contains("`[artifacts] read-size-bytes`"),
                "{message}"
            );
            assert!(message.contains(".ductus/config.toml"), "{message}");
            assert!(
                message.contains("a whole number of bytes, at least 1"),
                "{message}"
            );
        }
    }

    #[test]
    fn a_non_table_section_halts() {
        let (setting, value, message) = invalid("artifacts = 50000\n");
        assert_eq!(setting, "artifacts");
        assert_eq!(value, "50000");
        assert!(message.contains("invalid `artifacts`"), "{message}");
    }

    #[test]
    fn an_invalid_value_is_named_on_one_line() {
        // A line break inside a TOML string reaches the message as a space,
        // so committed config cannot forge a second line in it. TOML renders
        // a string holding a newline as a multi-line string, raw newlines
        // and all, and passes U+2028 through unescaped; both are flattened.
        let (_, value, message) = invalid("[artifacts]\nread-size-bytes = \"5\\nx\"\n");
        assert!(!value.contains('\n') && value.contains("5 x"), "{value:?}");
        assert!(!message.contains('\n'), "{message:?}");
        let (_, value, message) = invalid("[artifacts]\nread-size-bytes = \"5\\u2028x\"\n");
        assert_eq!(value, "\"5 x\"");
        assert!(!message.contains('\u{2028}'), "{message:?}");
    }

    #[test]
    fn an_unparseable_config_file_is_an_error() {
        let err = check(&repo(Some("[artifacts\nread-size-bytes = 1\n"))).unwrap_err();
        assert!(matches!(err, PrimitiveError::Toml { .. }), "{err:?}");
    }

    /// A repo at `status` checking at a 100-byte threshold, holding `files`
    /// (path under the feature, byte count) filled with `x`.
    fn sized(status: &str, files: &[(&str, usize)]) -> TempDir {
        let tmp = repo(Some("[artifacts]\nread-size-bytes = 100\n"));
        let feature = tmp.path().join("specs/001-a");
        std::fs::write(
            feature.join("spec.md"),
            format!("---\nstatus: {status}\n---\n\n# 001 — A\n"),
        )
        .unwrap();
        for (path, bytes) in files {
            let path = feature.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "x".repeat(*bytes)).unwrap();
        }
        tmp
    }

    fn paths_of(result: &Measured) -> Vec<&str> {
        result.oversized.iter().map(|o| o.path.as_str()).collect()
    }

    fn fix_kinds(artifact: &OversizedArtifact) -> Vec<FixKind> {
        artifact.fixes.iter().map(|f| f.fix).collect()
    }

    #[test]
    fn only_the_subjects_are_examined() {
        // Every non-subject is far over the threshold; none is reported.
        let tmp = sized(
            "draft",
            &[
                ("research.md", 5_000),
                ("review.md", 5_000),
                ("analysis.md", 5_000),
                ("notes.md", 5_000),
                ("scenarios/nested/deep.md", 5_000),
                ("scenarios/a.txt", 5_000),
            ],
        );
        let result = check(&tmp).unwrap();
        assert!(result.oversized.is_empty(), "{:?}", paths_of(&result));
        assert_eq!(result.skipped, [] as [SkippedTarget; 0]);
        // Only spec.md exists among the subjects.
        assert_eq!(result.examined, 1);
    }

    #[test]
    fn a_missing_subject_is_neither_reported_nor_skipped() {
        let tmp = sized("draft", &[("tasks.md", 50)]);
        let result = check(&tmp).unwrap();
        assert_eq!(result.examined, 2, "spec.md and tasks.md");
        assert_eq!(result.oversized, [] as [OversizedArtifact; 0]);
        assert!(result.skipped.is_empty(), "{:?}", result.skipped);
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_subject_is_skipped_never_clean() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = sized("draft", &[("plan.md", 5_000), ("scenarios/a.md", 10)]);
        let feature = tmp.path().join("specs/001-a");
        let plan = feature.join("plan.md");
        std::fs::set_permissions(&plan, std::fs::Permissions::from_mode(0o000)).unwrap();
        // A broken symlink is a scenario that exists and cannot be opened.
        std::os::unix::fs::symlink(feature.join("gone.md"), feature.join("scenarios/b.md"))
            .unwrap();
        // A test that cannot make its subject must fail, never pass unrun.
        if std::fs::File::open(&plan).is_ok() {
            std::fs::set_permissions(&plan, std::fs::Permissions::from_mode(0o644)).unwrap();
            panic!("permissions do not bind (running as root?): no file can be made unreadable");
        }
        let result = check(&tmp).unwrap();
        std::fs::set_permissions(&plan, std::fs::Permissions::from_mode(0o644)).unwrap();
        let skipped: Vec<(&str, &str, &str)> = result
            .skipped
            .iter()
            .map(|s| (s.family.as_str(), s.reason.as_str(), s.path.as_str()))
            .collect();
        assert_eq!(
            skipped,
            [
                (
                    "artifact-size",
                    "artifact-unreadable",
                    "specs/001-a/plan.md"
                ),
                (
                    "artifact-size",
                    "artifact-unreadable",
                    "specs/001-a/scenarios/b.md"
                ),
            ]
        );
        assert_eq!(result.oversized, [] as [OversizedArtifact; 0]);
        assert_eq!(result.examined, 2, "spec.md and scenarios/a.md");
    }

    #[cfg(unix)]
    #[test]
    fn an_unlistable_scenarios_directory_is_skipped() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = sized("draft", &[("scenarios/a.md", 5_000)]);
        let scenarios = tmp.path().join("specs/001-a/scenarios");
        std::fs::set_permissions(&scenarios, std::fs::Permissions::from_mode(0o000)).unwrap();
        let listable = std::fs::read_dir(&scenarios).is_ok();
        let result = check(&tmp);
        std::fs::set_permissions(&scenarios, std::fs::Permissions::from_mode(0o755)).unwrap();
        // A test that cannot make its subject must fail, never pass unrun.
        assert!(
            !listable,
            "permissions do not bind (running as root?): no directory can be made unlistable"
        );
        let result = result.unwrap();
        assert_eq!(result.skipped.len(), 1);
        assert_eq!(result.skipped[0].path, "specs/001-a/scenarios");
        assert_eq!(result.oversized, [] as [OversizedArtifact; 0]);
    }

    #[test]
    fn a_listing_entry_that_cannot_be_read_skips_the_directory_once() {
        let mut skipped = Vec::new();
        let names = scenario_names(
            [
                Ok(OsString::from("b.md")),
                Err(std::io::Error::other("readdir failed")),
                Ok(OsString::from("a.md")),
                Err(std::io::Error::other("readdir failed again")),
            ],
            |_| false,
            "specs/001-a/scenarios",
            &mut skipped,
        );
        // What the listing did return is still measured.
        assert_eq!(names, ["a.md", "b.md"]);
        let skipped: Vec<(&str, &str, &str)> = skipped
            .iter()
            .map(|s| (s.family.as_str(), s.reason.as_str(), s.path.as_str()))
            .collect();
        assert_eq!(
            skipped,
            [(
                "artifact-size",
                "artifact-unreadable",
                "specs/001-a/scenarios"
            )]
        );
    }

    #[test]
    fn a_complete_listing_skips_nothing() {
        let mut skipped = Vec::new();
        let names = scenario_names(
            ["c.txt", "dir.md", "B.md", "a.MD"].map(|n| Ok(OsString::from(n))),
            |name| name == "dir.md",
            "specs/001-a/scenarios",
            &mut skipped,
        );
        assert_eq!(names, ["a.MD", "B.md"]);
        assert!(skipped.is_empty(), "{skipped:?}");
    }

    /// A name that is not valid UTF-8 is a scenario like any other. APFS
    /// refuses such a name, so the listing is built in memory rather than on
    /// disk, which keeps the test running on every Unix host.
    #[cfg(unix)]
    #[test]
    fn a_name_that_is_not_utf8_is_kept_not_dropped() {
        use std::os::unix::ffi::OsStrExt;
        let raw = OsStr::from_bytes(b"\xff.md").to_os_string();
        let mut skipped = Vec::new();
        let names = scenario_names(
            [Ok(raw.clone()), Ok(OsString::from("a.md"))],
            |_| false,
            "specs/001-a/scenarios",
            &mut skipped,
        );
        assert_eq!(names, [OsString::from("a.md"), raw]);
        assert!(skipped.is_empty(), "{skipped:?}");
    }

    #[test]
    fn the_size_is_the_bytes_on_disk() {
        let tmp = sized("draft", &[]);
        // 60 CRLF lines of one character and a multi-byte dash: 3 bytes a
        // line plus 3 for the dash, counted as written.
        let body = format!("{}—", "x\r\n".repeat(60));
        let plan = tmp.path().join("specs/001-a/plan.md");
        std::fs::write(&plan, &body).unwrap();
        let result = check(&tmp).unwrap();
        assert_eq!(result.oversized.len(), 1);
        assert_eq!(result.oversized[0].bytes, 183);
        assert_eq!(result.oversized[0].bytes, body.len() as u64);
    }

    /// BE-PAYLOAD-001: the result is inline while it fits the read size, up
    /// to its own size exactly; one byte under that, the three lists move
    /// whole to the file `lists-file` names, with `form` and each count inline
    /// in both forms.
    #[cfg(unix)]
    #[test]
    fn a_result_past_the_read_size_names_a_file_holding_every_list() {
        // An oversized plan, a scenario that is a broken link (skipped) and an
        // unknown `[artifacts]` key (a notice): every list is non-empty.
        let tmp = sized("draft", &[("plan.md", 6_000)]);
        let feature = tmp.path().join("specs/001-a");
        std::fs::create_dir_all(feature.join("scenarios")).unwrap();
        std::os::unix::fs::symlink(feature.join("gone.md"), feature.join("scenarios/b.md"))
            .unwrap();
        let read_size = |bytes: usize| {
            std::fs::write(
                tmp.path().join(".ductus/config.toml"),
                format!("[artifacts]\nread-size-bytes = {bytes}\nread-size-byte = 1\n"),
            )
            .unwrap();
        };
        let args = CheckArtifactSizeArgs {
            feature: Some("001-a".into()),
            ..Default::default()
        };

        read_size(5_000);
        let whole = compute(&args, tmp.path()).unwrap();
        let counts = (
            whole.oversized.len(),
            whole.skipped.len(),
            whole.notices.len(),
        );
        assert_eq!(counts, (1, 1, 1), "{whole:?}");
        let inline = run(&args, tmp.path()).unwrap();
        assert_eq!(inline.form, ListsForm::Inline);
        assert_eq!(inline.lists_file, None);
        assert_eq!(inline.oversized.as_deref(), Some(&whole.oversized[..]));
        assert_eq!(inline.skipped.as_deref(), Some(&whole.skipped[..]));
        assert_eq!(inline.notices.as_deref(), Some(&whole.notices[..]));
        assert_eq!(
            (
                inline.oversized_count,
                inline.skipped_count,
                inline.notices_count
            ),
            counts
        );
        assert!(
            !tmp.path().join(".ductus/results").exists(),
            "an inline result wrote a list file"
        );

        // From 1,000 to 5,999 bytes the threshold is four digits and the plan
        // two to six read pages, so the result is the same length at each.
        let size = serde_json::to_vec(&inline).unwrap().len();
        assert!((1_000..6_000).contains(&size), "{size}");
        read_size(size);
        assert_eq!(run(&args, tmp.path()).unwrap().form, ListsForm::Inline);

        read_size(size - 1);
        let whole = compute(&args, tmp.path()).unwrap();
        let bounded = run(&args, tmp.path()).unwrap();
        assert_eq!(bounded.form, ListsForm::File);
        assert_eq!(
            (&bounded.oversized, &bounded.skipped, &bounded.notices),
            (&None, &None, &None)
        );
        assert_eq!(
            (
                bounded.oversized_count,
                bounded.skipped_count,
                bounded.notices_count
            ),
            counts
        );
        let file = bounded.lists_file.clone().unwrap();
        assert!(
            file.starts_with(".ductus/results/check-artifact-size/001-a/"),
            "{file}"
        );
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        assert_eq!(
            lists["oversized"],
            serde_json::to_value(&whole.oversized).unwrap()
        );
        assert_eq!(
            lists["skipped"],
            serde_json::to_value(&whole.skipped).unwrap()
        );
        assert_eq!(
            lists["notices"],
            serde_json::to_value(&whole.notices).unwrap()
        );
        bounded_lists::assert_counts_name_the_file(
            PRIMITIVE,
            &serde_json::to_value(&bounded).unwrap(),
            &lists,
        );
    }

    /// A call naming no feature keys its list file by `project-files`, one
    /// naming a feature by the feature, and the file holds each list even when
    /// it is empty.
    #[test]
    fn a_file_form_call_is_keyed_by_its_feature_or_by_the_project_files() {
        let tmp = project_tree(1, 1);
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 10\n",
        )
        .unwrap();
        let alone = run(&project_args(None, false), tmp.path()).unwrap();
        assert_eq!(alone.form, ListsForm::File);
        let file = alone.lists_file.unwrap();
        assert!(
            file.starts_with(".ductus/results/check-artifact-size/project-files/"),
            "{file}"
        );
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        for list in ["oversized", "skipped", "notices"] {
            assert_eq!(lists[list], serde_json::json!([]), "{list}");
        }
        let with_feature = run(&project_args(Some("001-a"), false), tmp.path()).unwrap();
        let file = with_feature.lists_file.unwrap();
        assert!(
            file.starts_with(".ductus/results/check-artifact-size/001-a/"),
            "{file}"
        );
    }

    #[test]
    fn a_file_at_the_threshold_is_not_reported_and_one_byte_over_is() {
        let at = check(&sized("draft", &[("plan.md", 100)])).unwrap();
        assert_eq!(at.oversized, [] as [OversizedArtifact; 0]);
        let over = check(&sized("draft", &[("plan.md", 101)])).unwrap();
        assert_eq!(over.oversized.len(), 1);
        assert_eq!(over.oversized[0].pages, 2);
        let three = check(&sized("draft", &[("plan.md", 201)])).unwrap();
        assert_eq!(three.oversized[0].pages, 3);
    }

    #[test]
    fn subjects_come_in_subject_order_with_scenarios_last() {
        let tmp = sized(
            "draft",
            &[
                ("data-model.md", 500),
                ("tasks.md", 500),
                ("plan.md", 500),
                ("scenarios/B.md", 500),
                ("scenarios/a.md", 500),
            ],
        );
        std::fs::write(
            tmp.path().join("specs/001-a/spec.md"),
            format!("---\nstatus: draft\n---\n\n{}", "x".repeat(500)),
        )
        .unwrap();
        let result = check(&tmp).unwrap();
        assert_eq!(
            paths_of(&result),
            [
                "specs/001-a/spec.md",
                "specs/001-a/plan.md",
                "specs/001-a/tasks.md",
                "specs/001-a/data-model.md",
                "specs/001-a/scenarios/a.md",
                "specs/001-a/scenarios/B.md",
            ]
        );
        assert_eq!(result.examined, 6);
    }

    #[test]
    fn each_kind_names_the_fixes_from_the_spec_table() {
        let tmp = sized(
            "draft",
            &[
                ("plan.md", 500),
                ("tasks.md", 500),
                ("data-model.md", 500),
                ("scenarios/a.md", 500),
            ],
        );
        let result = check(&tmp).unwrap();
        let by_kind = |kind| result.oversized.iter().find(|o| o.kind == kind).unwrap();
        assert_eq!(
            fix_kinds(by_kind(ArtifactKind::Tasks)),
            [FixKind::Prune, FixKind::Split, FixKind::Trim]
        );
        assert_eq!(
            fix_kinds(by_kind(ArtifactKind::Plan)),
            [FixKind::Split, FixKind::Trim]
        );
        assert_eq!(
            fix_kinds(by_kind(ArtifactKind::DataModel)),
            [FixKind::Split, FixKind::Trim]
        );
        assert_eq!(
            fix_kinds(by_kind(ArtifactKind::Scenario)),
            [FixKind::Promote]
        );
        let tasks = by_kind(ArtifactKind::Tasks);
        assert!(tasks.fixes[0].text.contains("the prune command"));
        assert!(
            tasks.fixes[1]
                .text
                .contains("still over the read size after pruning")
        );
        let plan = by_kind(ArtifactKind::Plan);
        assert!(plan.fixes[1].text.contains("code sketches"));
        assert!(plan.fixes[1].text.contains("Affected Files"));
        let data_model = by_kind(ArtifactKind::DataModel);
        assert!(data_model.fixes[1].text.contains("never into sub-files"));
        let scenario = by_kind(ArtifactKind::Scenario);
        assert!(scenario.fixes[0].text.contains("its own spec"));
        // No fix is a waiver: only /{project}:analyze offers one.
        for artifact in &result.oversized {
            assert!(
                artifact.fixes.iter().all(|f| !f.text.contains("waive")),
                "{}",
                artifact.warning
            );
        }
    }

    #[test]
    fn spec_md_is_split_or_trimmed() {
        let tmp = sized("draft", &[]);
        std::fs::write(
            tmp.path().join("specs/001-a/spec.md"),
            format!("---\nstatus: draft\n---\n\n{}", "x".repeat(500)),
        )
        .unwrap();
        let result = check(&tmp).unwrap();
        assert_eq!(result.oversized[0].kind, ArtifactKind::Spec);
        assert_eq!(
            fix_kinds(&result.oversized[0]),
            [FixKind::Split, FixKind::Trim]
        );
    }

    /// A `done` spec's warning states the owed-work rule once, after its fixes,
    /// and no fix names a reopen of its own (spec 084, AC18); below `done` a
    /// warning says nothing of reopening. The finding message, which a stored
    /// waiver's key is parsed under, carries neither.
    #[test]
    fn a_done_specs_warning_states_the_owed_work_rule_once() {
        let files = [
            ("plan.md", 500),
            ("tasks.md", 500),
            ("data-model.md", 500),
            ("scenarios/a.md", 500),
        ];
        for status in ["draft", "clarified", "planned", "in-progress"] {
            let result = check(&sized(status, &files)).unwrap();
            assert_eq!(result.oversized.len(), 4, "{status}");
            for artifact in &result.oversized {
                assert!(!artifact.warning.contains("reopen"), "{}", artifact.warning);
            }
        }
        let result = check(&sized("done", &files)).unwrap();
        assert_eq!(result.oversized.len(), 4);
        for artifact in &result.oversized {
            let warning = &artifact.warning;
            assert!(warning.ends_with(&format!(". {DONE_RULE}")), "{warning}");
            assert_eq!(warning.matches("reopen").count(), 1, "{warning}");
            // The rule's own words: only an unchecked box or an unticked
            // criterion reopens, so reversing its meaning fails here.
            assert!(
                warning.contains(
                    "reopens this done spec only if it leaves an unchecked box in its tasks.md"
                ) && warning.contains("or an unticked criterion in its spec.md"),
                "{warning}"
            );
            assert!(
                artifact.fixes.iter().all(|f| !f.text.contains("reopen")),
                "{warning}"
            );
            assert!(!artifact.message.contains("reopen"), "{}", artifact.message);
        }
    }

    #[test]
    fn warnings_say_may_never_will_and_name_only_real_commands() {
        let files = [
            ("plan.md", 500),
            ("tasks.md", 500),
            ("data-model.md", 500),
            ("scenarios/a.md", 500),
        ];
        for status in ["draft", "done"] {
            let result = check(&sized(status, &files)).unwrap();
            assert_eq!(result.oversized.len(), 4);
            for artifact in &result.oversized {
                let warning = &artifact.warning;
                assert!(warning.contains("may not read it in one call"), "{warning}");
                let words = warning
                    .split(|c: char| !c.is_alphanumeric())
                    .map(str::to_lowercase);
                assert!(words.clone().all(|w| w != "will"), "{warning}");
                // Every command named is one that exists.
                assert!(!warning.contains("{project}"), "{warning}");
                for (at, _) in warning.match_indices(" command") {
                    let named = warning[..at].rsplit(' ').next().unwrap_or_default();
                    assert!(
                        ["specify", "prune"].contains(&named) || named == "no",
                        "{warning}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_warning_and_message_name_the_size_threshold_and_pages() {
        let result = check(&sized("draft", &[("plan.md", 250)])).unwrap();
        let plan = &result.oversized[0];
        assert_eq!(
            plan.message,
            "`specs/001-a/plan.md` is 250 bytes, 3 read pages at the 100-byte read size"
        );
        assert!(plan.warning.starts_with(
            "`specs/001-a/plan.md` is 250 bytes, over the 100-byte read size (3 read pages)"
        ));
        assert!(!plan.decided && plan.decision_key.is_none());
    }

    /// The key `/{project}:analyze` stores for an `artifact-size` finding on
    /// `path`, built through the writer's own key function.
    fn stored_key(path: &str, bytes: u64, pages: u64, threshold: u64) -> String {
        crate::primitives::write_analysis::finding_key_of(
            FAMILY,
            &finding_message(path, bytes, pages, threshold),
        )
    }

    /// Write `analysis.md` storing `decisions` as (key, outcome) pairs.
    fn record(tmp: &TempDir, decisions: &[(&str, &str)]) {
        use std::fmt::Write as _;
        let mut body = String::from("---\nspec: 001-a\ndecisions:\n");
        for (key, outcome) in decisions {
            let companion = if *outcome == "deferred" {
                "target: specs/001-a/tasks.md"
            } else {
                "reason: accepted"
            };
            write!(
                body,
                "  - key: {key:?}\n    outcome: {outcome}\n    {companion}\n    \
                 decided-at: 2026-10-04T00:00:00Z\n    decided-by: a@b.c\n"
            )
            .unwrap();
        }
        body.push_str("---\n\n# Analysis\n");
        std::fs::write(tmp.path().join("specs/001-a/analysis.md"), body).unwrap();
    }

    const PLAN: &str = "specs/001-a/plan.md";

    /// A 250-byte plan: three read pages at the 100-byte threshold.
    fn three_page_plan() -> TempDir {
        sized("in-progress", &[("plan.md", 250)])
    }

    #[test]
    fn no_record_decides_nothing() {
        let result = check(&three_page_plan()).unwrap();
        assert_eq!(spec_half(&result).decisions, DecisionsState::Absent);
        assert!(!result.oversized[0].decided);
    }

    #[test]
    fn a_record_with_no_decisions_is_read_and_decides_nothing() {
        let tmp = three_page_plan();
        std::fs::write(
            tmp.path().join("specs/001-a/analysis.md"),
            "---\nspec: 001-a\n---\n\n# Analysis\n",
        )
        .unwrap();
        let result = check(&tmp).unwrap();
        assert_eq!(spec_half(&result).decisions, DecisionsState::Read);
        assert!(!result.oversized[0].decided);
    }

    /// Spec 076: a waiver recorded before the rename carries `discarded`,
    /// and it still covers the size it accepted.
    #[test]
    fn a_waiver_recorded_before_076_still_covers_its_size() {
        let tmp = three_page_plan();
        let key = stored_key(PLAN, 240, 3, 100);
        record(&tmp, &[(&key, "discarded")]);
        let plan = &check(&tmp).unwrap().oversized[0];
        assert!(plan.decided);
    }

    /// `QUAL-GROUND-001`: the outcome is read through `RawDecision::to_ref`,
    /// so a waiver that names work — malformed, applying to nothing anywhere
    /// else (spec 076's data model) — does not cover a size either.
    #[test]
    fn a_malformed_waiver_covers_nothing() {
        let tmp = three_page_plan();
        let key = stored_key(PLAN, 240, 3, 100);
        let body = format!(
            "---\nspec: 001-a\ndecisions:\n  - key: {key:?}\n    outcome: waived\n    \
             reason: accepted\n    work-item: PROJ-1\n    decided-at: 2026-10-04T00:00:00Z\n    \
             decided-by: a@b.c\n---\n\n# Analysis\n"
        );
        std::fs::write(tmp.path().join("specs/001-a/analysis.md"), body).unwrap();
        let result = check(&tmp).unwrap();
        assert!(!result.oversized[0].decided, "{:?}", result.oversized[0]);
    }

    #[test]
    fn a_waiver_at_the_same_page_count_decides() {
        let tmp = three_page_plan();
        let key = stored_key(PLAN, 240, 3, 100);
        record(&tmp, &[(&key, "waived")]);
        let result = check(&tmp).unwrap();
        assert_eq!(spec_half(&result).decisions, DecisionsState::Read);
        let plan = &result.oversized[0];
        assert!(plan.decided);
        // The stored key, not today's message: the bytes have changed, and the
        // key is what process-decisions matches.
        assert_eq!(plan.decision_key.as_deref(), Some(key.as_str()));
        assert_ne!(key, stored_key(PLAN, 250, 3, 100));
    }

    #[test]
    fn a_waiver_at_a_higher_page_count_decides() {
        let tmp = three_page_plan();
        record(&tmp, &[(&stored_key(PLAN, 380, 4, 100), "waived")]);
        assert!(check(&tmp).unwrap().oversized[0].decided);
    }

    #[test]
    fn growth_into_another_page_fires_again() {
        let tmp = three_page_plan();
        record(&tmp, &[(&stored_key(PLAN, 190, 2, 100), "waived")]);
        let plan = &check(&tmp).unwrap().oversized[0];
        assert!(!plan.decided);
        assert!(plan.decision_key.is_none());
    }

    #[test]
    fn a_threshold_change_is_judged_by_the_recount() {
        // Waived at three pages of 100 bytes.
        let key = stored_key(PLAN, 250, 3, 100);
        // At 200 bytes the plan is two pages: still covered.
        let tmp = repo(Some("[artifacts]\nread-size-bytes = 200\n"));
        std::fs::write(tmp.path().join(PLAN), "x".repeat(250)).unwrap();
        record(&tmp, &[(&key, "waived")]);
        assert!(check(&tmp).unwrap().oversized[0].decided);
        // At 50 bytes it is five pages: it fires again.
        let tmp = repo(Some("[artifacts]\nread-size-bytes = 50\n"));
        std::fs::write(tmp.path().join(PLAN), "x".repeat(250)).unwrap();
        record(&tmp, &[(&key, "waived")]);
        assert!(!check(&tmp).unwrap().oversized[0].decided);
    }

    #[test]
    fn only_a_waiver_of_the_same_path_decides() {
        let tmp = three_page_plan();
        record(
            &tmp,
            &[
                (&stored_key(PLAN, 250, 3, 100), "deferred"),
                (&stored_key("specs/001-a/tasks.md", 250, 3, 100), "waived"),
                ("artifact-size — `specs/001-a/plan.md` is too big", "waived"),
                (
                    "plan-record — `specs/001-a/plan.md` is 250 bytes, 3 read pages at the \
                     100-byte read size",
                    "waived",
                ),
            ],
        );
        let result = check(&tmp).unwrap();
        assert_eq!(spec_half(&result).decisions, DecisionsState::Read);
        assert!(!result.oversized[0].decided);
    }

    #[test]
    fn the_first_covering_waiver_supplies_the_key() {
        let tmp = three_page_plan();
        let first = stored_key(PLAN, 260, 3, 100);
        let second = stored_key(PLAN, 380, 4, 100);
        record(&tmp, &[(&first, "waived"), (&second, "waived")]);
        let plan = &check(&tmp).unwrap().oversized[0];
        assert_eq!(plan.decision_key.as_deref(), Some(first.as_str()));
    }

    #[test]
    fn an_unreadable_record_decides_nothing_and_says_so() {
        let tmp = three_page_plan();
        std::fs::write(
            tmp.path().join("specs/001-a/analysis.md"),
            "---\ndecisions: {not: a-list}\n---\n",
        )
        .unwrap();
        let result = check(&tmp).unwrap();
        assert_eq!(spec_half(&result).decisions, DecisionsState::Unreadable);
        assert!(!result.oversized[0].decided);
        assert_eq!(result.notices.len(), 1);
        assert!(
            result.notices[0].contains("specs/001-a/analysis.md"),
            "{}",
            result.notices[0]
        );
    }

    #[test]
    fn a_key_parses_back_to_its_path_and_pages() {
        let key = stored_key("specs/a b/plan.md", 123_456, 3, 50_000);
        assert_eq!(parse_key(&key), Some(("specs/a b/plan.md".to_string(), 3)));
        assert_eq!(parse_key("artifact-size — not the format"), None);
        assert_eq!(
            parse_key("artifact-size — `p` is many bytes, 3 read pages at the 100-byte read size"),
            None
        );
    }

    #[test]
    fn a_missing_feature_is_refused() {
        let tmp = repo(None);
        let err = compute(
            &CheckArtifactSizeArgs {
                feature: Some("999-none".into()),
                ..Default::default()
            },
            tmp.path(),
        )
        .unwrap_err();
        assert!(
            matches!(err, PrimitiveError::FeatureNotFound { .. }),
            "{err:?}"
        );
    }

    // -- project files (scenario `project-files-are-measured`) ---------------

    fn project_args(feature: Option<&str>, staged: bool) -> CheckArtifactSizeArgs {
        CheckArtifactSizeArgs {
            feature: feature.map(str::to_string),
            project_files: true,
            staged,
        }
    }

    fn project(result: &Measured) -> &[ProjectFileSize] {
        &result
            .project
            .as_ref()
            .expect("a project half")
            .project_files
    }

    fn state_of(result: &Measured, path: &str) -> (ProjectSizeState, Option<u64>) {
        let file = project(result).iter().find(|f| f.path == path).unwrap();
        (file.state, file.bytes)
    }

    /// A project at a 100-byte threshold with `AGENTS.md` and `system.md`
    /// written, `events.md` and `errors.md` absent.
    fn project_tree(agents: usize, system: usize) -> TempDir {
        let tmp = repo(Some("[artifacts]\nread-size-bytes = 100\n"));
        std::fs::write(tmp.path().join("AGENTS.md"), "x".repeat(agents)).unwrap();
        std::fs::write(tmp.path().join("specs/system.md"), "x".repeat(system)).unwrap();
        tmp
    }

    #[test]
    fn a_call_naming_nothing_to_measure_is_an_argument_error() {
        let tmp = project_tree(1, 1);
        let none = compute(&CheckArtifactSizeArgs::default(), tmp.path()).unwrap_err();
        assert!(
            matches!(none, PrimitiveError::MissingArgument { .. }),
            "{none:?}"
        );
        let staged_alone = CheckArtifactSizeArgs {
            staged: true,
            feature: Some("001-a".into()),
            ..Default::default()
        };
        let err = compute(&staged_alone, tmp.path()).unwrap_err();
        assert!(
            matches!(err, PrimitiveError::MissingArgument { .. }),
            "{err:?}"
        );
        let both = project_args(Some("001-a"), true);
        let err = compute(&both, tmp.path()).unwrap_err();
        assert!(
            matches!(err, PrimitiveError::InvalidArgument { .. }),
            "{err:?}"
        );
    }

    #[test]
    fn the_two_halves_share_no_key_and_a_feature_call_carries_only_its_own() {
        let tmp = project_tree(1, 1);
        // A read size the results fit, so each carries its lists inline.
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 100000\n",
        )
        .unwrap();
        let feature_only = serde_json::to_value(
            run(
                &CheckArtifactSizeArgs {
                    feature: Some("001-a".into()),
                    ..Default::default()
                },
                tmp.path(),
            )
            .unwrap(),
        )
        .unwrap();
        let mut keys: Vec<&String> = feature_only.as_object().unwrap().keys().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "decisions",
                "examined",
                "feature",
                "form",
                "notices",
                "notices-count",
                "oversized",
                "oversized-count",
                "path",
                "skipped",
                "skipped-count",
                "status",
                "threshold"
            ]
        );
        let project_only =
            serde_json::to_value(run(&project_args(None, false), tmp.path()).unwrap()).unwrap();
        let object = project_only.as_object().unwrap();
        assert!(object.contains_key("project-files"));
        for key in ["feature", "status", "decisions", "path"] {
            assert!(!object.contains_key(key), "{key}");
        }
    }

    #[test]
    fn one_byte_over_is_reported_and_the_threshold_itself_is_not() {
        let tmp = project_tree(101, 100);
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        assert_eq!(paths_of(&result), ["AGENTS.md"]);
        let agents = &result.oversized[0];
        assert_eq!(
            (agents.kind, agents.bytes, agents.pages),
            (ArtifactKind::ProjectFile, 101, 2)
        );
        assert_eq!(
            state_of(&result, "specs/system.md"),
            (ProjectSizeState::Measured, Some(100))
        );
        assert_eq!(result.examined, 2);
        assert!(result.spec.is_none());
    }

    #[test]
    fn an_absent_project_file_is_reported_though_a_missing_spec_subject_is_not() {
        let tmp = project_tree(1, 1);
        let result = compute(&project_args(Some("001-a"), false), tmp.path()).unwrap();
        assert_eq!(
            state_of(&result, "specs/events.md"),
            (ProjectSizeState::Absent, None)
        );
        assert_eq!(
            state_of(&result, "specs/errors.md"),
            (ProjectSizeState::Absent, None)
        );
        // 001-a has only spec.md: the missing plan.md is left out, silently.
        assert_eq!(result.skipped, []);
        assert_eq!(result.examined, 3, "spec.md, AGENTS.md and system.md");
        let kinds: Vec<ProjectFileKind> = project(&result).iter().map(|f| f.kind).collect();
        assert_eq!(
            kinds,
            [
                ProjectFileKind::Agents,
                ProjectFileKind::System,
                ProjectFileKind::Events,
                ProjectFileKind::Errors
            ]
        );
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_project_file_is_skipped_never_clean() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = project_tree(1, 1);
        let agents = tmp.path().join("AGENTS.md");
        std::fs::set_permissions(&agents, std::fs::Permissions::from_mode(0o000)).unwrap();
        // A test that cannot make its subject must fail, never pass unrun.
        if std::fs::File::open(&agents).is_ok() {
            std::fs::set_permissions(&agents, std::fs::Permissions::from_mode(0o644)).unwrap();
            panic!("permissions do not bind (running as root?): no file can be made unreadable");
        }
        let result = compute(&project_args(None, false), tmp.path());
        std::fs::set_permissions(&agents, std::fs::Permissions::from_mode(0o644)).unwrap();
        let result = result.unwrap();
        assert_eq!(
            state_of(&result, "AGENTS.md"),
            (ProjectSizeState::Unreadable, None)
        );
        let skipped: Vec<(&str, &str)> = result
            .skipped
            .iter()
            .map(|s| (s.reason.as_str(), s.path.as_str()))
            .collect();
        assert_eq!(skipped, [("artifact-unreadable", "AGENTS.md")]);
        assert_eq!(result.examined, 1, "only system.md was measured");
    }

    #[test]
    fn a_project_file_names_one_fix_and_no_effect_on_a_done_spec() {
        let tmp = project_tree(250, 1);
        let spec = tmp.path().join("specs/001-a/spec.md");
        std::fs::write(&spec, "---\nstatus: done\n---\n\n# 001 — A\n").unwrap();
        let result = compute(&project_args(Some("001-a"), false), tmp.path()).unwrap();
        let agents = &result.oversized[0];
        assert_eq!(fix_kinds(agents), [FixKind::PruneProject]);
        assert!(!agents.warning.contains("reopen"), "{}", agents.warning);
        assert!(
            agents.warning.contains("prune --project"),
            "{}",
            agents.warning
        );
        assert!(agents.warning.contains("may not read it in one call"));
        assert_eq!(
            agents.message,
            "`AGENTS.md` is 250 bytes, 3 read pages at the 100-byte read size"
        );
    }

    #[test]
    fn a_stored_waiver_covers_a_project_file_until_it_grows_a_page() {
        let tmp = project_tree(250, 1);
        record(&tmp, &[(&stored_key("AGENTS.md", 250, 3, 100), "waived")]);
        let result = compute(&project_args(Some("001-a"), false), tmp.path()).unwrap();
        assert!(result.oversized[0].decided);
        std::fs::write(tmp.path().join("AGENTS.md"), "x".repeat(350)).unwrap();
        let result = compute(&project_args(Some("001-a"), false), tmp.path()).unwrap();
        assert!(!result.oversized[0].decided, "grew into a fourth page");
    }

    /// A repository whose project sits in `proj/`, at a 100-byte threshold,
    /// with `files` (project path, bytes) committed.
    fn staged_project(files: &[(&str, usize)]) -> (TempDir, git2::Repository, PathBuf) {
        use crate::primitives::git_fixture::{commit_all, subdirectory_project, write};
        let tmp = TempDir::new().unwrap();
        let (repository, project) = subdirectory_project(tmp.path());
        write(
            &project.join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 100\n",
        );
        for (path, bytes) in files {
            write(&project.join(path), &"x".repeat(*bytes));
        }
        if !files.is_empty() {
            commit_all(&repository, "base");
        }
        (tmp, repository, project)
    }

    /// Stage `path` (project-relative) with `bytes` of content.
    fn stage(repository: &git2::Repository, project: &Path, path: &str, bytes: usize) {
        crate::primitives::git_fixture::write(&project.join(path), &"x".repeat(bytes));
        let mut index = repository.index().unwrap();
        index.add_path(&Path::new("proj").join(path)).unwrap();
        index.write().unwrap();
    }

    fn refused(project: &Path, path: &str) -> (Option<u64>, Option<u64>, Option<bool>) {
        let result = compute(&project_args(None, true), project).unwrap();
        let file = self::project(&result)
            .iter()
            .find(|f| f.path == path)
            .unwrap();
        (file.bytes, file.head_bytes, file.refused)
    }

    #[test]
    fn staged_growth_of_an_over_limit_file_is_refused_and_a_shrink_or_no_change_is_not() {
        let (_tmp, repository, project) = staged_project(&[("AGENTS.md", 150)]);
        // Unchanged: the index copy is the HEAD copy.
        assert_eq!(
            refused(&project, "AGENTS.md"),
            (Some(150), Some(150), Some(false))
        );
        stage(&repository, &project, "AGENTS.md", 151);
        assert_eq!(
            refused(&project, "AGENTS.md"),
            (Some(151), Some(150), Some(true))
        );
        stage(&repository, &project, "AGENTS.md", 120);
        assert_eq!(
            refused(&project, "AGENTS.md"),
            (Some(120), Some(150), Some(false))
        );
        // Growth that stays within the limit is never refused.
        let (_tmp, repository, project) = staged_project(&[("AGENTS.md", 50)]);
        stage(&repository, &project, "AGENTS.md", 100);
        assert_eq!(
            refused(&project, "AGENTS.md"),
            (Some(100), Some(50), Some(false))
        );
        stage(&repository, &project, "AGENTS.md", 101);
        assert_eq!(
            refused(&project, "AGENTS.md"),
            (Some(101), Some(50), Some(true))
        );
    }

    #[test]
    fn staged_measures_the_index_copy_not_the_work_tree() {
        let (_tmp, repository, project) = staged_project(&[("AGENTS.md", 10)]);
        stage(&repository, &project, "AGENTS.md", 20);
        // An unstaged edit past the limit is not what the commit carries.
        std::fs::write(project.join("AGENTS.md"), "x".repeat(500)).unwrap();
        assert_eq!(
            refused(&project, "AGENTS.md"),
            (Some(20), Some(10), Some(false))
        );
    }

    #[test]
    fn a_staged_new_file_over_the_limit_is_refused_and_so_is_one_in_a_repository_with_no_commits() {
        let (_tmp, repository, project) = staged_project(&[("AGENTS.md", 5)]);
        stage(&repository, &project, "specs/events.md", 101);
        assert_eq!(
            refused(&project, "specs/events.md"),
            (Some(101), None, Some(true))
        );
        // No commits at all: nothing has a HEAD copy.
        let (_tmp, repository, project) = staged_project(&[]);
        stage(&repository, &project, "AGENTS.md", 101);
        assert_eq!(
            refused(&project, "AGENTS.md"),
            (Some(101), None, Some(true))
        );
        stage(&repository, &project, "specs/system.md", 100);
        assert_eq!(
            refused(&project, "specs/system.md"),
            (Some(100), None, Some(false))
        );
    }

    #[test]
    fn a_staged_deletion_leaves_the_file_absent_and_not_refused() {
        let (_tmp, repository, project) = staged_project(&[("AGENTS.md", 150)]);
        let mut index = repository.index().unwrap();
        index
            .remove_path(&Path::new("proj").join("AGENTS.md"))
            .unwrap();
        index.write().unwrap();
        let result = compute(&project_args(None, true), &project).unwrap();
        let file = &self::project(&result)[0];
        assert_eq!(
            (file.state, file.bytes, file.refused),
            (ProjectSizeState::Absent, None, None)
        );
        assert_eq!(result.oversized, []);
    }

    #[test]
    fn staged_without_a_repository_is_an_error_never_clean() {
        let tmp = project_tree(1, 1);
        let err = compute(&project_args(None, true), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::Git(_)), "{err:?}");
    }

    /// `the read-size threshold`'s config read refuses a `.ductus/config.toml` that is a link
    /// leaving the project, naming it, and reads nothing through it
    /// (`BE-INPUT-004`; 022 task 42).
    #[cfg(unix)]
    #[test]
    fn a_config_file_linked_outside_the_project_is_refused_unread() {
        let repo = tempfile::tempdir().unwrap();
        let _outside = crate::primitives::outward::file(
            repo.path(),
            ".ductus/config.toml",
            "[artifacts]\nread-size-bytes = 9\n",
        );
        assert!(crate::primitives::outward::refused(&resolve_threshold(
            repo.path()
        )));
    }

    /// A project file that is a link leaving the project is reported
    /// unreadable, never measured through the link (`BE-INPUT-004`; 022
    /// task 42).
    #[cfg(unix)]
    #[test]
    fn a_project_file_linked_outside_the_project_is_unreadable_not_measured() {
        let repo = tempfile::tempdir().unwrap();
        let _outside = crate::primitives::outward::file(repo.path(), "AGENTS.md", "outside\n");
        let records = measure_project_files(false, repo.path(), "specs", 100).unwrap();
        let agents = records.iter().find(|r| r.path == "AGENTS.md").unwrap();
        assert_eq!(agents.state, ProjectSizeState::Unreadable);
        assert_eq!(agents.bytes, None);
    }

    // -- parts (spec 087) ------------------------------------------------------

    use crate::schema::primitives::PartFindingKind;

    /// [`project_tree`] whose `system.md` is an index linking one part, the
    /// part holding `bytes`.
    fn indexed_tree(bytes: usize) -> TempDir {
        let tmp = project_tree(1, 1);
        std::fs::write(
            tmp.path().join("specs/system.md"),
            "[storage](../.ductus/docs/system/storage.md)\n",
        )
        .unwrap();
        write_part(&tmp, ".ductus/docs/system/storage.md", bytes);
        tmp
    }

    fn write_part(tmp: &TempDir, rel: &str, bytes: usize) {
        let path = tmp.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x".repeat(bytes)).unwrap();
    }

    fn half(result: &Measured) -> &SizeProjectHalf {
        result.project.as_ref().expect("a project half")
    }

    fn parts(result: &Measured) -> &[PartSize] {
        half(result).parts.as_deref().expect("parts inline")
    }

    #[test]
    fn a_part_is_listed_under_its_project_file_with_its_state() {
        let tmp = indexed_tree(40);
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        assert_eq!(
            parts(&result),
            [PartSize {
                path: ".ductus/docs/system/storage.md".into(),
                project_file: "specs/system.md".into(),
                state: ProjectSizeState::Measured,
                bytes: Some(40),
                linked: Some(true),
                head_bytes: None,
                refused: None,
            }]
        );
        assert_eq!(half(&result).parts_count, 1);
        assert_eq!(result.examined, 3, "AGENTS.md, system.md and its part");
        assert_eq!(result.skipped, []);
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_part_is_unreadable_and_skipped_never_clean() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = indexed_tree(40);
        let part = tmp.path().join(".ductus/docs/system/storage.md");
        std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o000)).unwrap();
        // A test that cannot make its subject must fail, never pass unrun.
        if std::fs::File::open(&part).is_ok() {
            std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o644)).unwrap();
            panic!("permissions do not bind (running as root?): no file can be made unreadable");
        }
        let result = compute(&project_args(None, false), tmp.path());
        std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o644)).unwrap();
        let result = result.unwrap();
        let listed = &parts(&result)[0];
        assert_eq!(
            (listed.state, listed.bytes),
            (ProjectSizeState::Unreadable, None)
        );
        let skipped: Vec<(&str, &str)> = result
            .skipped
            .iter()
            .map(|s| (s.reason.as_str(), s.path.as_str()))
            .collect();
        assert_eq!(
            skipped,
            [("artifact-unreadable", ".ductus/docs/system/storage.md")]
        );
        assert_eq!(result.examined, 2, "the part was not measured");
    }

    /// A part that is a link leaving the project is unreadable and never
    /// opened, so its outside length is never reported (`BE-INPUT-004`).
    #[cfg(unix)]
    #[test]
    fn a_part_linked_outside_the_project_is_unreadable_not_measured() {
        let tmp = indexed_tree(40);
        let _outside = crate::primitives::outward::file(
            tmp.path(),
            ".ductus/docs/system/elsewhere.md",
            &"x".repeat(500),
        );
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        let elsewhere = parts(&result)
            .iter()
            .find(|part| part.path == ".ductus/docs/system/elsewhere.md")
            .unwrap();
        assert_eq!(
            (elsewhere.state, elsewhere.bytes),
            (ProjectSizeState::Unreadable, None)
        );
        assert!(
            result
                .skipped
                .iter()
                .any(|s| s.path == ".ductus/docs/system/elsewhere.md"),
            "{:?}",
            result.skipped
        );
        assert_eq!(paths_of(&result), Vec::<&str>::new());
    }

    #[test]
    #[cfg(unix)]
    fn a_parts_directory_that_cannot_be_listed_is_skipped_never_empty() {
        let tmp = indexed_tree(40);
        let _outside = crate::primitives::outward::dir(tmp.path(), ".ductus/docs/errors", |dir| {
            std::fs::write(dir.join("auth.md"), "x".repeat(500)).unwrap();
        });
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        let skipped: Vec<&str> = result.skipped.iter().map(|s| s.path.as_str()).collect();
        assert_eq!(skipped, [".ductus/docs/errors"]);
        assert_eq!(
            parts(&result).len(),
            1,
            "nothing is listed through the link"
        );
    }

    #[test]
    #[cfg(unix)]
    fn a_non_markdown_entry_that_is_a_link_leaving_the_project_is_skipped_and_no_part() {
        let tmp = indexed_tree(40);
        let _outside =
            crate::primitives::outward::file(tmp.path(), ".ductus/docs/system/diagram.png", "png");
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        let skipped: Vec<(&str, &str)> = result
            .skipped
            .iter()
            .map(|s| (s.path.as_str(), s.reason.as_str()))
            .collect();
        assert_eq!(
            skipped,
            [(".ductus/docs/system/diagram.png", "artifact-unreadable")]
        );
        assert!(
            !parts(&result)
                .iter()
                .any(|part| part.path.ends_with("diagram.png")),
            "{:?}",
            parts(&result)
        );
    }

    #[test]
    fn a_part_one_byte_over_is_reported_with_its_fix_and_one_at_the_threshold_is_not() {
        let tmp = indexed_tree(101);
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        assert_eq!(paths_of(&result), [".ductus/docs/system/storage.md"]);
        let part = &result.oversized[0];
        assert_eq!(
            (part.kind, part.bytes, part.pages),
            (ArtifactKind::ProjectPart, 101, 2)
        );
        assert_eq!(fix_kinds(part), [FixKind::SplitPart]);
        assert!(part.warning.contains("sibling parts"), "{}", part.warning);
        assert!(
            part.warning.contains("100-byte read size"),
            "{}",
            part.warning
        );
        assert!(!part.warning.contains("reopen"), "{}", part.warning);
        assert_eq!(
            part.message,
            "`.ductus/docs/system/storage.md` is 101 bytes, 2 read pages at the 100-byte read size"
        );

        let tmp = indexed_tree(100);
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        assert_eq!(paths_of(&result), Vec::<&str>::new());
        assert_eq!(parts(&result)[0].bytes, Some(100));
    }

    #[test]
    fn a_stored_waiver_covers_a_part_until_it_grows_a_page() {
        let tmp = indexed_tree(250);
        let path = ".ductus/docs/system/storage.md";
        record(&tmp, &[(&stored_key(path, 250, 3, 100), "waived")]);
        let result = compute(&project_args(Some("001-a"), false), tmp.path()).unwrap();
        let part = result.oversized.iter().find(|o| o.path == path).unwrap();
        assert!(part.decided, "{part:?}");
        write_part(&tmp, path, 350);
        let result = compute(&project_args(Some("001-a"), false), tmp.path()).unwrap();
        let part = result.oversized.iter().find(|o| o.path == path).unwrap();
        assert!(!part.decided, "grew into a fourth page");
    }

    #[test]
    fn every_markdown_file_directly_under_a_parts_directory_is_measured_linked_or_not() {
        let tmp = indexed_tree(10);
        for (rel, bytes) in [
            (".ductus/docs/agents/procedure.md", 11),
            (".ductus/docs/system/unlinked.md", 12),
            (".ductus/docs/events/orders.md", 13),
            (".ductus/docs/errors/auth.md", 14),
        ] {
            write_part(&tmp, rel, bytes);
        }
        write_part(&tmp, ".ductus/docs/system/diagram.png", 500);
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        let measured: Vec<(&str, &str, Option<u64>)> = parts(&result)
            .iter()
            .map(|p| (p.path.as_str(), p.project_file.as_str(), p.bytes))
            .collect();
        assert_eq!(
            measured,
            [
                (".ductus/docs/agents/procedure.md", "AGENTS.md", Some(11)),
                (
                    ".ductus/docs/system/storage.md",
                    "specs/system.md",
                    Some(10)
                ),
                (
                    ".ductus/docs/system/unlinked.md",
                    "specs/system.md",
                    Some(12)
                ),
                (".ductus/docs/events/orders.md", "specs/events.md", Some(13)),
                (".ductus/docs/errors/auth.md", "specs/errors.md", Some(14)),
            ]
        );
        assert_eq!(result.examined, 7, "two project files and five parts");
        assert_eq!(paths_of(&result), Vec::<&str>::new(), "the png is no part");
    }

    #[test]
    fn each_integrity_finding_is_listed_and_a_clean_project_lists_none() {
        let tmp = indexed_tree(10);
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        assert_eq!(half(&result).part_findings.as_deref(), Some(&[][..]));
        assert_eq!(half(&result).part_findings_count, Some(0));
        assert_eq!(
            (&half(&result).refused, half(&result).refused_count),
            (&None, None),
            "nothing is refused unstaged"
        );

        std::fs::write(
            tmp.path().join("specs/system.md"),
            "[storage](../.ductus/docs/system/storage.md) [gone](../.ductus/docs/system/gone.md)\n",
        )
        .unwrap();
        write_part(&tmp, ".ductus/docs/system/orphan.md", 10);
        write_part(&tmp, ".ductus/docs/system/deeper/inner.md", 10);
        write_part(&tmp, ".ductus/docs/sytem/storage.md", 10);
        write_part(&tmp, ".ductus/docs/stray.md", 10);
        let result = compute(&project_args(None, false), tmp.path()).unwrap();
        let findings: Vec<(PartFindingKind, &str)> = half(&result)
            .part_findings
            .as_deref()
            .unwrap()
            .iter()
            .map(|f| (f.kind, f.path.as_str()))
            .collect();
        assert_eq!(
            findings,
            [
                (PartFindingKind::NotAPart, ".ductus/docs/stray.md"),
                (
                    PartFindingKind::NestedFile,
                    ".ductus/docs/system/deeper/inner.md"
                ),
                (PartFindingKind::MissingPart, ".ductus/docs/system/gone.md"),
                (
                    PartFindingKind::UnlinkedPart,
                    ".ductus/docs/system/orphan.md"
                ),
                (PartFindingKind::NotAPartsDirectory, ".ductus/docs/sytem"),
            ]
        );
        assert_eq!(half(&result).part_findings_count, Some(5));
        // A finding is advisory: nothing joins `oversized` or `skipped` for it.
        assert_eq!(paths_of(&result), Vec::<&str>::new());
        assert_eq!(result.skipped, []);
    }

    /// A project whose four project files name no parts gets every earlier
    /// key and value (AC8): a feature-only call carries no parts at all, and
    /// a `project-files` call adds the two lists, empty, and their counts, 0.
    #[test]
    fn a_project_with_no_parts_keeps_every_earlier_key_and_value() {
        let tmp = project_tree(5, 6);
        std::fs::write(tmp.path().join("specs/events.md"), "x").unwrap();
        std::fs::write(tmp.path().join("specs/errors.md"), "xx").unwrap();
        // A read size the results fit, so each carries its lists inline.
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 100000\n",
        )
        .unwrap();
        let feature_only = serde_json::to_string(
            &run(
                &CheckArtifactSizeArgs {
                    feature: Some("001-a".into()),
                    ..Default::default()
                },
                tmp.path(),
            )
            .unwrap(),
        )
        .unwrap();
        assert!(!feature_only.contains("part"), "{feature_only}");
        let project =
            serde_json::to_value(run(&project_args(None, false), tmp.path()).unwrap()).unwrap();
        assert_eq!(
            project,
            serde_json::json!({
                "threshold": {"bytes": 100_000, "source": "config"},
                "examined": 4,
                "form": "inline",
                "oversized": [],
                "oversized-count": 0,
                "skipped": [],
                "skipped-count": 0,
                "notices": [],
                "notices-count": 0,
                "project-files": [
                    {"path": "AGENTS.md", "kind": "agents", "state": "measured", "bytes": 5},
                    {"path": "specs/system.md", "kind": "system", "state": "measured", "bytes": 6},
                    {"path": "specs/events.md", "kind": "events", "state": "measured", "bytes": 1},
                    {"path": "specs/errors.md", "kind": "errors", "state": "measured", "bytes": 2},
                ],
                "parts": [],
                "parts-count": 0,
                "part-findings": [],
                "part-findings-count": 0,
            })
        );
    }

    #[test]
    fn a_file_form_project_call_holds_its_parts_and_findings_in_the_file() {
        let tmp = indexed_tree(10);
        write_part(&tmp, ".ductus/docs/stray.md", 10);
        let whole = compute(&project_args(None, false), tmp.path()).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 10\n",
        )
        .unwrap();
        let bounded = run(&project_args(None, false), tmp.path()).unwrap();
        assert_eq!(bounded.form, ListsForm::File);
        let project = bounded.project.as_ref().unwrap();
        assert_eq!((&project.parts, &project.part_findings), (&None, &None));
        assert_eq!(
            (project.parts_count, project.part_findings_count),
            (1, Some(1))
        );
        let lists: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(tmp.path().join(bounded.lists_file.as_ref().unwrap()))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            lists["parts"],
            serde_json::to_value(&half(&whole).parts).unwrap()
        );
        assert_eq!(
            lists["part-findings"],
            serde_json::to_value(&half(&whole).part_findings).unwrap()
        );
        bounded_lists::assert_counts_name_the_file(
            PRIMITIVE,
            &serde_json::to_value(&bounded).unwrap(),
            &lists,
        );
    }

    /// Staged, `refused` is bounded with the other lists and `refused-count`
    /// stays inline, so the exit reads a count in either form.
    #[test]
    fn a_staged_file_form_result_holds_its_refused_list_in_the_file() {
        let (_tmp, repository, project) = staged_project(&[("AGENTS.md", 150)]);
        stage(&repository, &project, "AGENTS.md", 151);
        stage(&repository, &project, ".ductus/docs/errors/auth.md", 101);
        let bounded = run(&project_args(None, true), &project).unwrap();
        assert_eq!(bounded.form, ListsForm::File);
        let half = bounded.project.as_ref().unwrap();
        assert_eq!((&half.refused, half.refused_count), (&None, Some(2)));
        let lists: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(project.join(bounded.lists_file.as_ref().unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(
            lists["refused"],
            serde_json::json!(["AGENTS.md", ".ductus/docs/errors/auth.md"])
        );
        assert!(lists.get("part-findings").is_none(), "not computed staged");
        bounded_lists::assert_counts_name_the_file(
            PRIMITIVE,
            &serde_json::to_value(&bounded).unwrap(),
            &lists,
        );
    }

    #[test]
    fn a_staged_part_is_measured_on_its_index_copy_against_its_head_copy() {
        let (_tmp, repository, project) =
            staged_project(&[("AGENTS.md", 5), (".ductus/docs/system/storage.md", 150)]);
        let staged = |project: &Path| {
            let result = compute(&project_args(None, true), project).unwrap();
            assert_eq!(half(&result).part_findings, None, "not computed staged");
            assert_eq!(half(&result).part_findings_count, None);
            let refused: Vec<&String> = parts(&result)
                .iter()
                .filter(|p| p.refused == Some(true))
                .map(|p| &p.path)
                .collect();
            assert_eq!(
                half(&result)
                    .refused
                    .as_ref()
                    .map(|r| r.iter().collect::<Vec<_>>()),
                Some(refused),
                "`refused` lists each refused part"
            );
            assert_eq!(
                half(&result).refused_count,
                half(&result).refused.as_ref().map(Vec::len)
            );
            parts(&result)
                .iter()
                .map(|p| (p.path.clone(), p.bytes, p.head_bytes, p.refused, p.linked))
                .collect::<Vec<_>>()
        };
        let storage = ".ductus/docs/system/storage.md".to_string();
        assert_eq!(
            staged(&project),
            [(storage.clone(), Some(150), Some(150), Some(false), None)]
        );
        stage(&repository, &project, ".ductus/docs/system/storage.md", 151);
        assert_eq!(
            staged(&project),
            [(storage.clone(), Some(151), Some(150), Some(true), None)]
        );
        stage(&repository, &project, ".ductus/docs/system/storage.md", 120);
        assert_eq!(
            staged(&project),
            [(storage.clone(), Some(120), Some(150), Some(false), None)]
        );
        // A new part over the limit has no HEAD copy, so it is refused.
        stage(&repository, &project, ".ductus/docs/events/orders.md", 101);
        let after = staged(&project);
        assert_eq!(
            after[1],
            (
                ".ductus/docs/events/orders.md".to_string(),
                Some(101),
                None,
                Some(true),
                None
            )
        );
        // A non-markdown file and a nested one are no parts, staged or not.
        stage(
            &repository,
            &project,
            ".ductus/docs/system/diagram.png",
            500,
        );
        stage(
            &repository,
            &project,
            ".ductus/docs/system/deeper/inner.md",
            500,
        );
        assert_eq!(staged(&project).len(), 2);
        // A part deleted in the commit is no entry, so it is never refused.
        let mut index = repository.index().unwrap();
        index
            .remove_path(&Path::new("proj").join(".ductus/docs/system/storage.md"))
            .unwrap();
        index.write().unwrap();
        let after = staged(&project);
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].0, ".ductus/docs/events/orders.md");
    }
}

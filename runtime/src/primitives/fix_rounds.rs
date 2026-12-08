//! The fix-round loop's shared parts (spec 078): the round directory, the
//! working-tree snapshot every round's base is, and the `[review]
//! re-reads-off` switch.
//!
//! Shapes: `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use git2::{IndexAddOption, Oid, Signature};

use crate::primitives::commit_attribution::{Attributor, Share, SpecShare, project_share};
use crate::primitives::compute_review_scope::{PlanEntries, project_diff_options, project_paths};
use crate::primitives::discover_rule_files::{MIN_REASON_LEN, rendered, toml_type_name};
use crate::primitives::review_subject::ReviewSubject;
use crate::primitives::{
    ChangedPaths, PathBytes, PrimitiveError, ProjectRepository, Result, parse_feature_dir,
};
use crate::schema::paths;
use crate::schema::primitives::{ReReadFinding, ReReadSeverity};

/// Where the loop's files live, from the project root.
pub(crate) const ROUNDS_DIR: &str = ".ductus/review-rounds";

/// The re-read budget: after this many re-reads that found a MUST or SHOULD,
/// the host starts no fix round without the operator's decision (spec 078,
/// AC6). Its one home: `start-fix-rounds` reports it as `budget`, and
/// `write-review` derives `budget-stop` from it.
pub(crate) const RE_READ_BUDGET: usize = 2;

/// The `[review]` key that switches the fix-round loop off. Its value is the
/// reason, which every round the loop would have re-read is waived with.
pub(crate) const RE_READS_OFF: &str = "re-reads-off";

/// A briefed round's record, `round.toml`: what `check-prescriptions` needs to
/// apply the re-read's edits to the tree the re-read read.
pub(crate) const ROUND_FILE: &str = "round.toml";
/// The brief a briefed round's re-read follows.
pub(crate) const BRIEF_FILE: &str = "brief.md";
/// The file a re-read writes its findings and prescriptions to, last.
pub(crate) const RESULT_FILE: &str = "result.json";

/// The subject's round directory's record of when the run's loop started,
/// written by `start-fix-rounds` (spec 078, AC17). A file beside the round
/// subdirectories, never inside one, so a round's own files are unchanged.
pub(crate) const START_FILE: &str = "start.toml";

/// `start.toml`: when `start-fix-rounds` ran, as the runtime's own clock read
/// it, in the `YYYY-MM-DDTHH:MM:SSZ` shape the session files use.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct StartRecord {
    /// The UTC time the loop started.
    #[serde(rename = "started-at")]
    pub(crate) started_at: String,
}

/// `round.toml`: the snapshot a briefed round's re-read reads, and the paths
/// that changed between the round's base, which names its directory, and that
/// snapshot.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct RoundRecord {
    /// The snapshot sha the brief was written at.
    pub(crate) snapshot: String,
    /// The round's changed paths, from the project root.
    pub(crate) paths: Vec<String>,
}

/// The full sha of the commit `base` names, whatever spelling the caller
/// used. A round's directory is named by it, so every primitive resolves its
/// `base` here, and [`round_rel`] only ever names a fixed-shape directory.
///
/// # Errors
///
/// [`PrimitiveError::Git`] when `base` names no commit.
pub(crate) fn resolve_base(project: &ProjectRepository, base: &str) -> Result<String> {
    Ok(project
        .repository
        .revparse_single(base)?
        .peel_to_commit()?
        .id()
        .to_string())
}

/// A briefed round's `round.toml`, or the reason it cannot be read: absent,
/// since no round was briefed at the base, or not parsing. `dir` is the
/// round's directory.
///
/// # Errors
///
/// [`PrimitiveError::Io`] when the file exists but cannot be read.
pub(crate) fn read_round_record(dir: &Path) -> Result<std::result::Result<RoundRecord, String>> {
    let record_path = dir.join(ROUND_FILE);
    match std::fs::read_to_string(&record_path) {
        Ok(text) => Ok(toml::from_str(&text).map_err(|err| {
            format!(
                "{} does not parse: {}",
                record_path.display(),
                super::flatten_line(&err.to_string())
            )
        })),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Err(format!(
            "{} does not exist: no round was briefed at this base",
            record_path.display()
        ))),
        Err(source) => Err(PrimitiveError::Io {
            path: record_path,
            source,
        }),
    }
}

/// Count each MUST or SHOULD finding on a path the round did not change as
/// a NOTE, and return how many were (spec 078, AC4): a finding outside the
/// round changes nothing in it, whatever severity the re-read gave it, so it
/// drives no fix round and counts toward no budget. `paths` are the round's,
/// from its `round.toml`, as git spells them; a finding's path is compared
/// in that spelling ([`lexical`]), so `./src/a.rs` is the round's `src/a.rs`.
pub(crate) fn demote_out_of_round(findings: &mut [ReReadFinding], paths: &[String]) -> usize {
    let mut demoted = 0;
    for finding in findings.iter_mut() {
        let path = lexical(&finding.path);
        if finding.severity != ReReadSeverity::Note && !paths.contains(&path) {
            finding.severity = ReReadSeverity::Note;
            demoted += 1;
        }
    }
    demoted
}

/// `path` as git spells a path from the project root: trimmed, with empty and
/// `.` segments dropped. Lexical only: the file system is never consulted,
/// and a `..` segment is kept, so it names no round path.
fn lexical(path: &str) -> String {
    path.trim()
        .split('/')
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// A MUST or SHOULD finding with no prescribed edit: the diff check cannot
/// verify its fix, so it needs a fix, a deferral or a waiver of its own.
pub(crate) fn is_unprescribed(finding: &ReReadFinding) -> bool {
    finding.severity != ReReadSeverity::Note && finding.edits.is_empty()
}

/// A briefed round's directory, `{subject's rounds}/{base}`, from the project
/// root. `base` is a full sha [`resolve_base`] returned, so it is a safe name.
pub(crate) fn round_rel(subject: ReviewSubject<'_>, base: &str) -> String {
    format!("{ROUNDS_DIR}/{}/{base}", subject.name())
}

/// A briefed round's directory for reading, checked to resolve inside the
/// project and created nowhere: a reader writes no ignore file.
///
/// # Errors
///
/// [`PrimitiveError::InvalidPath`] when it, or a link on the way to it,
/// resolves outside the project.
pub(crate) fn round_dir_to_read(
    repo: &Path,
    subject: ReviewSubject<'_>,
    base: &str,
) -> Result<PathBuf> {
    let rel = round_rel(subject, base);
    super::validate_contained(repo, &rel)?;
    Ok(repo.join(rel))
}

/// A re-read's `result.json`, as `read-re-read` and `check-prescriptions` read
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ResultFile {
    /// No file, or one whose `complete` is not `true`: the re-read did not
    /// finish. Carries the reason.
    Incomplete(String),
    /// Not JSON of the result file's shape. Carries the reason.
    Unparseable(String),
    /// A finished re-read and its findings.
    Complete(Vec<ReReadFinding>),
}

/// The result file's top level. Unknown fields are refused, as they are in
/// each finding and edit, so a misspelled key is a reported problem rather
/// than a silently dropped prescription.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultDoc {
    #[serde(default)]
    complete: bool,
    findings: Vec<ReReadFinding>,
}

/// Read the result file at `path`.
///
/// # Errors
///
/// [`PrimitiveError::Io`] when the file exists but cannot be read; an absent
/// file is [`ResultFile::Incomplete`], since a re-read that never wrote one
/// did not finish.
pub(crate) fn read_result(path: &Path) -> Result<ResultFile> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ResultFile::Incomplete(format!(
                "{} does not exist",
                path.display()
            )));
        }
        Err(source) => {
            return Err(PrimitiveError::Io {
                path: path.into(),
                source,
            });
        }
    };
    let doc: ResultDoc = match serde_json::from_slice(&bytes) {
        Ok(doc) => doc,
        Err(err) => {
            return Ok(ResultFile::Unparseable(super::flatten_line(
                &err.to_string(),
            )));
        }
    };
    if let Some(problem) = doc
        .findings
        .iter()
        .enumerate()
        .find_map(|(i, f)| malformed(i, f))
    {
        return Ok(ResultFile::Unparseable(problem));
    }
    if !doc.complete {
        return Ok(ResultFile::Incomplete("`complete` is not true".to_string()));
    }
    Ok(ResultFile::Complete(doc.findings))
}

/// What is wrong with a finding the schema admits: an empty or multi-line
/// `path` or `text`, or an edit with an empty `path` or `old`. An empty `old`
/// would match everywhere, and a new file is never a prescription.
fn malformed(index: usize, finding: &ReReadFinding) -> Option<String> {
    let line = |value: &str| !value.is_empty() && !value.chars().any(super::is_line_hazard);
    if !line(&finding.path) {
        return Some(format!(
            "finding [{index}]: `path` must be one non-empty line"
        ));
    }
    if !line(&finding.text) {
        return Some(format!(
            "finding [{index}]: `text` must be one non-empty line"
        ));
    }
    finding.edits.iter().enumerate().find_map(|(e, edit)| {
        if !line(&edit.path) {
            Some(format!(
                "finding [{index}] edit [{e}]: `path` must be one non-empty line"
            ))
        } else if edit.old.is_empty() {
            Some(format!("finding [{index}] edit [{e}]: `old` is empty"))
        } else {
            None
        }
    })
}

/// The `[review] re-reads-off` reason from the resolved config file, flattened
/// to one line, or `None` when the key is absent or empty and the loop runs.
///
/// An empty value, trimmed to nothing, counts as absent, as `CFG-ENV-001` has
/// it for an optional value with no default (spec 078, task 17). Any other
/// reason is held to the length `[[review.disabled-rule-files]]` requires
/// of its own, since both are the audit trail for switching part of a review
/// off. Any other value halts the caller rather than running or skipping the
/// loop on a guess (`CFG-ENV-008`), as does a `review` that is not a table.
///
/// # Errors
///
/// [`PrimitiveError::InvalidReReadsOff`] for a value that is not a string, or
/// one shorter than [`MIN_REASON_LEN`] once trimmed but not empty, and for a `review` that
/// is not a table, each naming the config file; [`PrimitiveError::Toml`] when
/// the file does not parse; [`PrimitiveError::Io`] when it cannot be read.
pub(crate) fn re_reads_off(repo: &Path) -> Result<Option<String>> {
    let (path, _) = paths::resolve_config(repo);
    super::contained_file(repo, &path)?;
    if super::is_missing(&path) {
        return Ok(None);
    }
    let content = super::read_text(&path)?;
    let config: toml::Table = toml::from_str(&content).map_err(|source| PrimitiveError::Toml {
        path: path.clone(),
        source,
    })?;
    let invalid = |problem: String| PrimitiveError::InvalidReReadsOff {
        path: path.clone(),
        problem,
    };
    let review = match config.get("review") {
        None => return Ok(None),
        Some(toml::Value::Table(review)) => review,
        Some(other) => {
            return Err(invalid(format!(
                "`review` is {} ({}), not a table",
                toml_type_name(other),
                rendered(other)
            )));
        }
    };
    let reason = match review.get(RE_READS_OFF) {
        None => return Ok(None),
        Some(toml::Value::String(reason)) => reason,
        Some(other) => {
            return Err(invalid(format!(
                "the value is {} ({}), not a string",
                toml_type_name(other),
                rendered(other)
            )));
        }
    };
    let length = reason.trim().chars().count();
    if length == 0 {
        return Ok(None);
    }
    if length < MIN_REASON_LEN {
        return Err(invalid(format!(
            "the reason {} is {length} characters once trimmed, under the minimum of {MIN_REASON_LEN}",
            rendered(&toml::Value::String(reason.clone()))
        )));
    }
    Ok(Some(super::collapse_whitespace(&super::flatten_line(
        reason,
    ))))
}

/// Record that the loop starts `now` in the feature's round directory `dir`
/// (spec 078, AC17), which [`clear_rounds`] has just emptied.
///
/// # Errors
///
/// [`PrimitiveError::Io`] when the file cannot be written.
pub(crate) fn record_start(dir: &Path, now: SystemTime) -> Result<()> {
    let record = StartRecord {
        started_at: crate::session::iso8601_utc(now),
    };
    let path = dir.join(START_FILE);
    // A struct of one string has no unrepresentable value, so this error is
    // never raised; it is the write's, should it be.
    let text = toml::to_string(&record).map_err(|err| PrimitiveError::Io {
        path: path.clone(),
        source: std::io::Error::other(err),
    })?;
    // Create-only: `clear_rounds` has just emptied `dir`, so a start already
    // there is a concurrent run's, whose own start stands (`BE-RACE-003`).
    super::write_new_atomic(&path, &text).map(|_| ())
}

/// What the round directory says about the run's loop so far (spec 078,
/// AC17), counted from the directory and never from the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LoopFigures {
    /// Round directories holding a `round.toml`: the rounds briefed so far.
    pub(crate) rounds: usize,
    /// Rounds whose `result.json` is a complete re-read holding a MUST or
    /// SHOULD on a path of the round.
    pub(crate) re_reads_with_findings: usize,
    /// Whole seconds from the recorded start to `now`, or why there is none:
    /// no readable `start.toml`, or a clock reading earlier than the start.
    /// Never zero for an absent start.
    pub(crate) elapsed: std::result::Result<u64, String>,
}

/// Count the loop's figures from the feature's round directory `dir`, at `now`.
///
/// A round counts as a re-read with findings as `read-re-read` reads it: the
/// result is complete, and a MUST or SHOULD outside the round's `round.toml`
/// paths is a NOTE. A result that is absent, incomplete, unparseable, or
/// whose `round.toml` cannot be read counts as none, never as a finding.
///
/// # Errors
///
/// [`PrimitiveError::Io`] when the directory or a round's file exists but
/// cannot be read.
pub(crate) fn loop_figures(dir: &Path, now: SystemTime) -> Result<LoopFigures> {
    let mut rounds = 0;
    let mut re_reads_with_findings = 0;
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => Some(entries),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(source) => {
            return Err(PrimitiveError::Io {
                path: dir.into(),
                source,
            });
        }
    };
    for entry in entries.into_iter().flatten() {
        let entry = entry.map_err(|source| PrimitiveError::Io {
            path: dir.into(),
            source,
        })?;
        let is_dir = entry
            .file_type()
            .map_err(|source| PrimitiveError::Io {
                path: entry.path(),
                source,
            })?
            .is_dir();
        if !is_dir || !entry.path().join(ROUND_FILE).is_file() {
            continue;
        }
        rounds += 1;
        let round = entry.path();
        let ResultFile::Complete(mut findings) = read_result(&round.join(RESULT_FILE))? else {
            continue;
        };
        let Ok(record) = read_round_record(&round)? else {
            continue;
        };
        demote_out_of_round(&mut findings, &record.paths);
        if findings.iter().any(|f| f.severity != ReReadSeverity::Note) {
            re_reads_with_findings += 1;
        }
    }
    Ok(LoopFigures {
        rounds,
        re_reads_with_findings,
        elapsed: elapsed_since_start(dir, now)?,
    })
}

/// Whole seconds from `dir`'s recorded start to `now`, or the reason there are
/// none.
fn elapsed_since_start(dir: &Path, now: SystemTime) -> Result<std::result::Result<u64, String>> {
    let path = dir.join(START_FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Err(format!(
                "{} does not exist: the rounds were started before start-fix-rounds recorded a start",
                path.display()
            )));
        }
        Err(source) => return Err(PrimitiveError::Io { path, source }),
    };
    let Ok(record) = toml::from_str::<StartRecord>(&text) else {
        return Ok(Err(format!("{} does not parse", path.display())));
    };
    let Some(started) = crate::session::parse_iso8601_utc(&record.started_at) else {
        return Ok(Err(format!(
            "{}'s started-at is not a UTC timestamp",
            path.display()
        )));
    };
    Ok(now
        .duration_since(started)
        .map(|elapsed| elapsed.as_secs())
        .map_err(|_| {
            format!(
                "the clock reads earlier than the start {} records",
                path.display()
            )
        }))
}

/// The identity a snapshot commit is made under, so a snapshot needs no
/// `user.name` or `user.email` from the operator's git config.
const SNAPSHOT_NAME: &str = "ductus";
/// See [`SNAPSHOT_NAME`].
const SNAPSHOT_EMAIL: &str = "ductus@localhost";
/// The snapshot commit's message. Nothing reads it; it says what the object is
/// to anyone who finds it with `git cat-file`.
const SNAPSHOT_MESSAGE: &str = "ductus fix-round snapshot\n";

/// Screen a loop primitive's `feature` argument and name the round's subject.
/// A feature is a feature directory name by the runtime's allowlist
/// (`validate_session_feature`, `BE-INPUT-002`), then contained in the project
/// and present under the spec root: the name names the directory
/// [`clear_rounds`] empties and is rendered into the brief, so `.` or a nested
/// path is refused before either. With no `feature` the subject is the project
/// (spec 084), whose spec root is checked to resolve inside the project.
///
/// # Errors
///
/// [`PrimitiveError::InvalidArgument`] for a name outside the allowlist, an
/// empty one among them, [`PrimitiveError::InvalidPath`] for one that would
/// leave the spec root or a spec root that leaves the project, and
/// [`PrimitiveError::FeatureNotFound`] when its directory is absent.
pub(crate) fn validate_subject<'a>(
    primitive: &str,
    repo: &Path,
    specs_root: &str,
    feature: Option<&'a str>,
) -> Result<ReviewSubject<'a>> {
    let Some(feature) = feature else {
        super::validate_contained(repo, specs_root)?;
        return Ok(ReviewSubject::Project);
    };
    super::validate_session_feature(primitive, "feature", feature)?;
    super::validate_feature_argument(repo, specs_root, feature)?;
    if !repo.join(specs_root).join(feature).is_dir() {
        return Err(PrimitiveError::FeatureNotFound {
            root: specs_root.to_string(),
            feature: feature.to_string(),
        });
    }
    Ok(ReviewSubject::Feature(feature))
}

/// The subject's round directory, checked to resolve inside the project, with
/// the rounds directory's own `.gitignore` in place.
///
/// The `.gitignore` holds `*`, so nothing under the rounds directory ever
/// enters a snapshot or a `modified-since` list, whatever the repository's own
/// `.gitignore` says — the reason `.ductus/sessions/` ignores itself too.
/// `subject` is one [`validate_subject`] returned.
///
/// # Errors
///
/// [`PrimitiveError::InvalidPath`] when the directory, or a link on the way to
/// it, resolves outside the project; [`PrimitiveError::Io`] when the
/// `.gitignore` cannot be written.
pub(crate) fn subject_rounds_dir(repo: &Path, subject: ReviewSubject<'_>) -> Result<PathBuf> {
    let rel = format!("{ROUNDS_DIR}/{}", subject.name());
    super::validate_contained(repo, &rel)?;
    ignore_everything(&repo.join(ROUNDS_DIR))?;
    Ok(repo.join(rel))
}

/// Write `dir/.gitignore` containing `*` unless it exists. Shared with the
/// results directory list files are written to (`bounded_lists`).
///
/// Created with `create_new`, so two first writers cannot replace one
/// another's file: the second finds it present and leaves it. A rename-based
/// write raced on Windows (*Access is denied*, os error 5), so the session
/// lock directories' identical file (`crate::session`, `lock_file_waiting`)
/// is created through this too, since the locks there do not exclude each
/// other.
pub(crate) fn ignore_everything(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir).map_err(|source| PrimitiveError::Io {
        path: dir.into(),
        source,
    })?;
    let path = dir.join(".gitignore");
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(mut file) => file
            .write_all(b"*\n")
            .map_err(|source| PrimitiveError::Io { path, source }),
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(source) => Err(PrimitiveError::Io { path, source }),
    }
}

/// Remove every earlier round of the subject, leaving its directory empty:
/// a review run starts from no rounds (spec 078, *The budget*).
///
/// `dir` comes from [`subject_rounds_dir`], which judged where it resolves.
/// `remove_dir_all` removes a link in its way rather than following it.
///
/// # Errors
///
/// [`PrimitiveError::Io`] when the directory cannot be removed or recreated.
pub(crate) fn clear_rounds(dir: &Path) -> Result<()> {
    match std::fs::remove_dir_all(dir) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => {
            return Err(PrimitiveError::Io {
                path: dir.into(),
                source,
            });
        }
    }
    std::fs::create_dir_all(dir).map_err(|source| PrimitiveError::Io {
        path: dir.into(),
        source,
    })
}

/// A snapshot of the whole working tree: a commit object whose tree holds
/// every tracked file as it is on disk, every untracked file that is not
/// ignored, and no deleted one, with `HEAD` as its parent (none on an unborn
/// `HEAD`). Returns the commit's sha and the number of files its tree holds.
///
/// It moves no ref and writes no index file. The tree is built in the
/// repository's index **in memory** — loaded, updated from the working tree,
/// and written out as tree objects only — and the index is never written
/// back, so the file on disk keeps its bytes. The commit is created with no
/// ref to update, so `HEAD`, every branch and every reflog stay as they were.
/// Nothing references the object; git keeps an unreferenced object for
/// `gc.pruneExpire`, two weeks by default, which outlives a review run.
///
/// The whole work tree, not only the project directory: the diff a round's
/// paths come from is bounded to the project already, and a pathspec here
/// would treat a project path holding a glob character as a pattern.
///
/// # Errors
///
/// [`PrimitiveError::Git`] for any libgit2 failure — an index holding
/// unresolved conflicts, which cannot be written as a tree, among them.
pub(crate) fn snapshot(project: &ProjectRepository) -> Result<(String, usize)> {
    let repository = &project.repository;
    let mut index = repository.index()?;
    // libgit2's `add_all` applies the working tree's whole diff to the index:
    // it adds new and modified files, skips ignored ones, and drops the entry
    // of a file deleted from disk (`the_snapshot_is_the_working_tree` holds
    // all three).
    index.add_all(["*"], IndexAddOption::DEFAULT, None)?;
    let files = index.len();
    let tree = repository.find_tree(index.write_tree()?)?;
    let parent = match repository.head() {
        Ok(head) => Some(head.peel_to_commit()?),
        Err(err) if err.code() == git2::ErrorCode::UnbornBranch => None,
        Err(err) => return Err(err.into()),
    };
    let parents: Vec<&git2::Commit<'_>> = parent.iter().collect();
    let signature = Signature::now(SNAPSHOT_NAME, SNAPSHOT_EMAIL)?;
    let commit = repository.commit(
        None,
        &signature,
        &signature,
        SNAPSHOT_MESSAGE,
        &tree,
        &parents,
    )?;
    Ok((commit.to_string(), files))
}

/// What a round's snapshots say changed, divided.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RoundPaths {
    /// The paths that belong to the round.
    pub(crate) paths: Vec<String>,
    /// The paths only commits another review reads changed (spec 079, AC3):
    /// another spec's, or for the project subject any spec's (spec 084).
    pub(crate) excluded: Vec<String>,
    /// The round's paths whose names are not UTF-8, by their lossy spellings in
    /// the order of their bytes (spec 083, AC31): changed in the round, owed a
    /// re-read and never opened. One only another review's commits changed is set
    /// apart from them as a decoded path is, by its bytes, and named with
    /// `excluded`.
    pub(crate) unreadable: Vec<String>,
}

/// Whose review a round belongs to, and where its project keeps its specs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RoundSubject<'a> {
    /// The project root.
    pub(crate) repo: &'a Path,
    /// The spec root, from the project root.
    pub(crate) specs_root: &'a str,
    /// The feature directory's name, or none for the project's review of the
    /// code no spec claims (spec 084).
    pub(crate) feature: Option<&'a str>,
}

/// A round's paths: [`changed_between`] its base and snapshot, less the
/// review's own record, a feature's `review.md` (spec 078, scenario
/// `a-reviews-own-record-is-no-fix-round`) or the project's
/// `{specs-root}/review.md` (spec 084, AC14), and with what only another
/// review's commits changed set apart. The record is the command's own output,
/// regenerated whole on every run, so a round never re-reads it, whoever wrote
/// it, and a run that fixed and deferred nothing has no round.
///
/// # Errors
///
/// As [`changed_between`]; the errors [`Attributor::new`] and
/// [`Attributor::plan_of`] return, [`PrimitiveError::InvalidCommitTag`] for a
/// malformed `[review] commit-tag` in the working tree's configuration among
/// them; and [`PrimitiveError::Git`] when the commits between the two snapshots
/// cannot be read.
pub(crate) fn round_paths(
    project: &ProjectRepository,
    subject: RoundSubject<'_>,
    base: &str,
    snapshot: &str,
) -> Result<RoundPaths> {
    let record = ReviewSubject::of(subject.feature).record_rel(subject.specs_root);
    let (others, others_undecodable) =
        changed_only_by_other_specs(project, subject, base, snapshot)?;
    let ChangedPaths {
        decoded,
        undecodable,
    } = changed_between(project, base, snapshot)?;
    let (mut excluded, paths): (Vec<String>, Vec<String>) = decoded
        .into_iter()
        .filter(|path| *path != record)
        .partition(|path| others.contains(path));
    let (apart, unreadable): (Vec<PathBytes>, Vec<PathBytes>) = undecodable
        .into_iter()
        .partition(|path| others_undecodable.contains(path));
    excluded.extend(apart.into_iter().map(|path| path.name));
    Ok(RoundPaths {
        paths,
        excluded,
        unreadable: unreadable.into_iter().map(|path| path.name).collect(),
    })
}

/// The paths a commit between the round's two snapshots changed for another
/// review, with nothing else behind the change.
///
/// Each snapshot's parent is `HEAD` at its time, so those commits are knowable
/// with nothing reported by the agent. A path qualifies when a commit left it to
/// another spec, or to the project's review when no spec claims the commit, by the
/// rule the review's scope applies ([`SpecShare`]), no commit gave it to this spec, and its
/// entry at each snapshot, blob and mode, equals its entry in the tree `HEAD`
/// held then (no tree, for a snapshot taken on an unborn branch), so no
/// uncommitted edit sits on top. Another session's uncommitted edits cannot be
/// told apart from the run's own, so they stay in the round.
fn changed_only_by_other_specs(
    project: &ProjectRepository,
    subject: RoundSubject<'_>,
    base: &str,
    snapshot: &str,
) -> Result<(BTreeSet<String>, BTreeSet<PathBytes>)> {
    // The project subject comes first: it has no directory name to parse, and
    // a feature whose name parses as none can be claimed by no commit.
    let form = match subject.feature.map(parse_feature_dir) {
        Some(None) => return Ok(Default::default()),
        Some(Some(form)) => Some(form),
        None => None,
    };
    let repository = &project.repository;
    let base = repository.find_commit(Oid::from_str(base)?)?;
    let snapshot = repository.find_commit(Oid::from_str(snapshot)?)?;
    let (base_head, snapshot_head) = (head_under(&base), head_under(&snapshot));
    if base_head.id() == snapshot_head.id() {
        return Ok(Default::default());
    }

    let attributor = Attributor::new(project, subject.repo, subject.specs_root)?;
    let own_plan = match subject.feature {
        Some(feature) => attributor.plan_of(feature)?,
        None => PlanEntries::new(&[]),
    };
    let mut share = form
        .as_ref()
        .zip(subject.feature)
        .map(|(form, feature)| SpecShare::new(&attributor, form, feature, &own_plan));
    let mut walk = repository.revwalk()?;
    walk.push(snapshot_head.id())?;
    walk.hide(base_head.id())?;
    let mut others: BTreeSet<String> = BTreeSet::new();
    let mut own: BTreeSet<String> = BTreeSet::new();
    let mut others_undecodable: BTreeSet<PathBytes> = BTreeSet::new();
    let mut own_undecodable: BTreeSet<PathBytes> = BTreeSet::new();
    for oid in walk {
        let claims = attributor.claims(&repository.find_commit(oid?)?)?;
        let undecodable = claims.undecodable.clone();
        // The project's share is a spec's inverted: unclaimed is its own.
        let Share {
            own: mine,
            others: left,
            unreadable,
        } = match share.as_mut() {
            Some(share) => share.split(claims)?,
            None => project_share(claims),
        };
        own.extend(mine);
        others.extend(left);
        // A path whose name is not UTF-8 the share does not owe is another review's.
        others_undecodable.extend(
            undecodable
                .into_iter()
                .filter(|path| !unreadable.contains(path)),
        );
        own_undecodable.extend(unreadable);
    }

    let (base_tree, base_head_tree) = (base.tree()?, head_tree(&base, &base_head)?);
    let (snapshot_tree, snapshot_head_tree) =
        (snapshot.tree()?, head_tree(&snapshot, &snapshot_head)?);
    let unedited = |git_path: &Path| {
        tree_entry(Some(&base_tree), git_path) == tree_entry(base_head_tree.as_ref(), git_path)
            && tree_entry(Some(&snapshot_tree), git_path)
                == tree_entry(snapshot_head_tree.as_ref(), git_path)
    };
    let mut left = BTreeSet::new();
    for path in others.into_iter().filter(|path| !own.contains(path)) {
        if unedited(Path::new(&project.to_git(&path))) {
            left.insert(path);
        }
    }
    let prefix = project.to_git("");
    let mut left_undecodable = BTreeSet::new();
    for path in others_undecodable
        .into_iter()
        .filter(|path| !own_undecodable.contains(path))
    {
        let git_path = PathBytes::new(&[prefix.as_bytes(), &path.bytes].concat());
        if unedited(git_path.as_path()) {
            left_undecodable.insert(path);
        }
    }
    Ok((left, left_undecodable))
}

/// The commit `HEAD` named when `commit` was taken: a snapshot's parent, and
/// any other commit a caller names as a base is that commit itself. A snapshot
/// taken on an unborn branch has no parent, and is itself the start.
fn head_under<'r>(commit: &git2::Commit<'r>) -> git2::Commit<'r> {
    if is_snapshot(commit)
        && let Ok(parent) = commit.parent(0)
    {
        return parent;
    }
    commit.clone()
}

/// Whether `commit` is a snapshot this module took.
fn is_snapshot(commit: &git2::Commit<'_>) -> bool {
    commit.message().ok() == Some(SNAPSHOT_MESSAGE)
        && commit.author().name().ok() == Some(SNAPSHOT_NAME)
}

/// The tree `HEAD` held when `commit` was taken, `head` being [`head_under`]'s
/// answer for it: none for a snapshot taken on an unborn branch, which had no
/// `HEAD` and so no committed file. Its own tree in that place would read every
/// file untracked there as committed, and so as unedited (spec 079, AC3).
fn head_tree<'r>(
    commit: &git2::Commit<'r>,
    head: &git2::Commit<'r>,
) -> Result<Option<git2::Tree<'r>>> {
    if head.id() == commit.id() && is_snapshot(commit) {
        return Ok(None);
    }
    Ok(Some(head.tree()?))
}

/// A path's entry in `tree` as git stores it, its blob and its mode, so a mode
/// change is an edit as a content change is; none when there is no tree or it
/// does not hold the path.
fn tree_entry(tree: Option<&git2::Tree<'_>>, git_path: &Path) -> Option<(Oid, i32)> {
    tree?
        .get_path(git_path)
        .ok()
        .map(|entry| (entry.id(), entry.filemode()))
}

/// The files inside the project that differ between two snapshots, from the
/// project root and sorted: what a round's paths are drawn from.
///
/// Tree to tree, because both are whole working-tree snapshots. A diff from a
/// snapshot to the working tree through the index — `compute-review-scope`'s
/// `modified-since` — reports every unstaged edit as changed, since the
/// snapshot holds it and the index does not, so every round would re-list
/// every earlier round's unstaged fixes (spec 078, the round's base).
///
/// # Errors
///
/// [`PrimitiveError::Git`] when either sha names no commit, or the diff fails.
pub(crate) fn changed_between(
    project: &ProjectRepository,
    base: &str,
    snapshot: &str,
) -> Result<ChangedPaths> {
    let repository = &project.repository;
    let tree = |sha: &str| -> Result<git2::Tree<'_>> {
        Ok(repository.find_commit(Oid::from_str(sha)?)?.tree()?)
    };
    let mut opts = project_diff_options(project);
    let diff = repository.diff_tree_to_tree(
        Some(&tree(base)?),
        Some(&tree(snapshot)?),
        Some(&mut opts),
    )?;
    project_paths(project, &diff)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::primitives::git_fixture::write;

    /// A dangling `.ductus/config.toml` is reported naming the file, never
    /// read as an absent config.
    #[cfg(unix)]
    #[test]
    fn a_dangling_config_is_reported_not_read_as_absent() {
        let repo = crate::primitives::dangling_config_project();
        let err = re_reads_off(repo.path()).unwrap_err();
        assert!(err.to_string().contains("config.toml"), "{err}");
    }

    const REASON: &str = "Reviews here run on a host without subagents.";

    fn config(body: &str) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        write(&tmp.path().join(".ductus/config.toml"), body);
        tmp
    }

    fn problem(err: &PrimitiveError) -> String {
        match err {
            PrimitiveError::InvalidReReadsOff { problem, .. } => problem.clone(),
            other => panic!("not InvalidReReadsOff: {other:?}"),
        }
    }

    /// Only an absent `feature` names the project: an empty one is refused, so a
    /// loop primitive that clears a round directory never clears the project's on a
    /// name that failed to arrive (spec 084).
    #[test]
    fn only_an_absent_feature_is_the_project_subject() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("specs/001-x")).unwrap();
        let subject = |feature| validate_subject("start-fix-rounds", tmp.path(), "specs", feature);
        assert_eq!(subject(None).unwrap(), ReviewSubject::Project);
        assert_eq!(
            subject(Some("001-x")).unwrap(),
            ReviewSubject::Feature("001-x")
        );
        for refused in ["", "project", ".", "001-x/.."] {
            let err = subject(Some(refused)).unwrap_err();
            assert!(
                matches!(err, PrimitiveError::InvalidArgument { .. }),
                "{refused:?}: {err}"
            );
        }
        assert_eq!(
            round_rel(ReviewSubject::Project, "abc"),
            ".ductus/review-rounds/project/abc"
        );
    }

    /// The elapsed time is the clock less the recorded start, whole seconds;
    /// a missing or unreadable start, or a clock before it, is absent with a
    /// reason, never zero (AC17, `QUAL-CLAIM-001`).
    #[test]
    fn elapsed_is_the_clock_less_the_recorded_start() {
        let tmp = tempfile::tempdir().unwrap();
        let start = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_800_000_000);
        let elapsed = |now| loop_figures(tmp.path(), now).unwrap().elapsed;
        let later = start + std::time::Duration::from_secs(5_400);

        assert!(elapsed(later).unwrap_err().contains("does not exist"));
        record_start(tmp.path(), start).unwrap();
        assert_eq!(elapsed(later), Ok(5_400));
        let before = start - std::time::Duration::from_secs(1);
        assert!(elapsed(before).unwrap_err().contains("earlier"));
        write(&tmp.path().join(START_FILE), "started-at = \"yesterday\"\n");
        assert!(elapsed(later).unwrap_err().contains("not a UTC timestamp"));
        write(&tmp.path().join(START_FILE), "not toml =\n");
        assert!(elapsed(later).unwrap_err().contains("does not parse"));
    }

    /// A finding on a round path spelled another way (`./`, a doubled
    /// separator, surrounding space) is in the round and keeps its severity;
    /// only a path the round did not change is demoted (AC4).
    #[test]
    fn a_round_path_spelled_another_way_is_not_demoted() {
        let finding = |severity, path: &str| ReReadFinding {
            severity,
            path: path.to_string(),
            text: "x".to_string(),
            edits: Vec::new(),
        };
        let mut findings = vec![
            finding(ReReadSeverity::Must, "./src/a.rs"),
            finding(ReReadSeverity::Should, " src//a.rs"),
            finding(ReReadSeverity::Must, "src/b.rs"),
        ];
        let demoted = demote_out_of_round(&mut findings, &["src/a.rs".to_string()]);
        assert_eq!(demoted, 1);
        let severities: Vec<_> = findings.iter().map(|f| f.severity).collect();
        assert_eq!(
            severities,
            [
                ReReadSeverity::Must,
                ReReadSeverity::Should,
                ReReadSeverity::Note
            ]
        );
    }

    #[test]
    fn an_absent_key_or_file_runs_the_loop() {
        assert_eq!(
            re_reads_off(tempfile::tempdir().unwrap().path()).unwrap(),
            None
        );
        assert_eq!(re_reads_off(config("").path()).unwrap(), None);
        assert_eq!(
            re_reads_off(config("[review]\ntech-stack-verified = true\n").path()).unwrap(),
            None
        );
    }

    /// An empty value, or one trimmed to nothing, counts as absent, so the loop
    /// runs (`CFG-ENV-001`), while one character still halts as too short.
    #[test]
    fn an_empty_value_counts_as_absent() {
        for value in ["\"\"", "\"   \""] {
            let tmp = config(&format!("[review]\nre-reads-off = {value}\n"));
            assert_eq!(re_reads_off(tmp.path()).unwrap(), None, "{value}");
        }
        let tmp = config("[review]\nre-reads-off = \"x\"\n");
        assert!(re_reads_off(tmp.path()).is_err());
    }

    /// A valid reason comes back on one line, its whitespace collapsed.
    #[test]
    fn a_valid_reason_switches_the_loop_off() {
        let tmp = config(&format!("[review]\nre-reads-off = \"{REASON}\"\n"));
        assert_eq!(re_reads_off(tmp.path()).unwrap().as_deref(), Some(REASON));
        let tmp = config(
            "[review]\nre-reads-off = \"\"\"\nReviews here run   on a host\nwithout subagents.\"\"\"\n",
        );
        assert_eq!(re_reads_off(tmp.path()).unwrap().as_deref(), Some(REASON));
    }

    /// A reason under the minimum halts, counting trimmed characters: the
    /// padding around thirteen characters does not lift them to sixteen.
    #[test]
    fn a_short_reason_halts() {
        let tmp = config("[review]\nre-reads-off = \"   fifteen chars  \"\n");
        let err = re_reads_off(tmp.path()).unwrap_err();
        assert!(
            problem(&err).contains("13 characters once trimmed"),
            "{err}"
        );
        let tmp = config("[review]\nre-reads-off = \"sixteen chars ok\"\n");
        assert!(re_reads_off(tmp.path()).unwrap().is_some());
    }

    #[test]
    fn a_value_that_is_not_a_string_halts() {
        let tmp = config("[review]\nre-reads-off = true\n");
        let err = re_reads_off(tmp.path()).unwrap_err();
        assert!(
            problem(&err).contains("a boolean (true), not a string"),
            "{err}"
        );
        let tmp = config("review = \"off\"\n");
        let err = re_reads_off(tmp.path()).unwrap_err();
        assert!(problem(&err).contains("`review` is a string"), "{err}");
    }

    /// The error names the file the value came from, on each tier of the
    /// config chain, and the setting.
    #[test]
    fn the_error_names_the_setting_and_each_config_file() {
        for file in paths::CONFIG_CHAIN {
            let tmp = tempfile::tempdir().unwrap();
            write(&tmp.path().join(file), "[review]\nre-reads-off = 1\n");
            let message = re_reads_off(tmp.path()).unwrap_err().to_string();
            assert!(message.contains(file), "{file}: {message}");
            assert!(message.contains("`[review] re-reads-off`"), "{message}");
        }
    }

    /// `the re-reads switch`'s config read refuses a `.ductus/config.toml` that is a link
    /// leaving the project, naming it, and reads nothing through it
    /// (`BE-INPUT-004`; 022 task 42).
    #[cfg(unix)]
    #[test]
    fn a_config_file_linked_outside_the_project_is_refused_unread() {
        let repo = tempfile::tempdir().unwrap();
        let _outside = crate::primitives::outward::file(
            repo.path(),
            ".ductus/config.toml",
            "[review]\nre-reads-off = \"a reason long enough\"\n",
        );
        assert!(crate::primitives::outward::refused(&re_reads_off(
            repo.path()
        )));
    }
}

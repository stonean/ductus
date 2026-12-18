//! What a spec's review record names disabled, and what of it the project's
//! configuration judges again since (spec 025, AC23).
//!
//! `write-review` records on a spec's record the rule files and rules the
//! derivation every reader of the entries shares
//! ([`discover_rule_files::disabled_set`]) stood down for the run.
//! `compute-review-scope` compares what the record at `HEAD` names with that
//! derivation now: a rule or rule file judged again since owes a review that
//! reads the spec's code against it.

use std::path::Path;

use git2::Oid;
use serde::Deserialize;

use crate::primitives::code_rule::config_in;
use crate::primitives::compute_review_scope::record_at;
use crate::primitives::discover_rule_files::{self, Disabled, reasoned_entry};
use crate::primitives::{ProjectRepository, Result};
use crate::schema::primitives::{ReEnabled, ReviewBlock};

/// The rule files and rules a review record names disabled, each sorted.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Recorded {
    /// Rule-file basenames.
    pub(crate) files: Vec<String>,
    /// Rule IDs.
    pub(crate) rules: Vec<String>,
    /// Why the files of a record written before `disabled-rule-files` existed
    /// could not be read; `None` when they were, or the record names them.
    pub(crate) reason: Option<String>,
}

/// The keys of a configuration committed at a record's `reviewed-against`
/// this reads; every other key is another reader's.
#[derive(Deserialize, Default)]
struct Committed {
    #[serde(default)]
    review: CommittedReview,
}

#[derive(Deserialize, Default)]
struct CommittedReview {
    #[serde(default, rename = "disabled-rule-files")]
    disabled_rule_files: Vec<toml::Value>,
}

/// What `record` names disabled. A record written before
/// `disabled-rule-files` existed takes its files from the configuration
/// committed at its `reviewed-against`, read leniently as a walked commit's
/// is (spec 081): each well-formed `[[review.disabled-rule-files]]` entry's
/// `file`, a malformed one skipped as the review that wrote the record
/// skipped it, and a tree holding no configuration disabling nothing. A
/// record naming no commit the repository holds, or whose configuration
/// there is not UTF-8 or does not parse, names no file, and `reason` says
/// so, so what it ran with is never read as nothing disabled silently
/// (`QUAL-CLAIM-001`).
///
/// # Errors
///
/// [`crate::primitives::PrimitiveError::Git`] when the commit, its tree or
/// the configuration's blob cannot be read for a reason other than the
/// commit's absence.
pub(crate) fn recorded(project: &ProjectRepository, record: &ReviewBlock) -> Result<Recorded> {
    let mut rules = record.disabled_rules.clone();
    rules.sort();
    rules.dedup();
    if let Some(files) = &record.disabled_rule_files {
        let mut files = files.clone();
        files.sort();
        files.dedup();
        return Ok(Recorded {
            files,
            rules,
            reason: None,
        });
    }
    let unknown = |why: String| Recorded {
        rules: rules.clone(),
        reason: Some(format!(
            "the review record predates `disabled-rule-files`, and {why}, so the rule files its run had disabled are unknown"
        )),
        ..Recorded::default()
    };
    let Some(sha) = record.reviewed_against.as_deref() else {
        return Ok(unknown("it names no `reviewed-against`".into()));
    };
    let shown = crate::primitives::flatten_line(sha);
    let Ok(oid) = Oid::from_str(sha) else {
        return Ok(unknown(format!(
            "its `reviewed-against` {shown} names no commit"
        )));
    };
    let commit = match project.repository.find_commit(oid) {
        Ok(commit) => commit,
        Err(error) if error.code() == git2::ErrorCode::NotFound => {
            return Ok(unknown(format!(
                "the repository does not hold its `reviewed-against` {shown}"
            )));
        }
        Err(error) => return Err(error.into()),
    };
    let tree = commit.tree()?;
    let Some((name, id)) = config_in(project, &tree)? else {
        return Ok(Recorded {
            rules,
            ..Recorded::default()
        });
    };
    let blob = project.repository.find_blob(id)?;
    let Some(config) = std::str::from_utf8(blob.content())
        .ok()
        .and_then(|text| toml::from_str::<Committed>(text).ok())
    else {
        return Ok(unknown(format!("{name} does not parse at {shown}")));
    };
    let mut files: Vec<String> = config
        .review
        .disabled_rule_files
        .iter()
        .filter_map(|entry| reasoned_entry(entry, "file").ok())
        .map(|(file, _)| file.to_owned())
        .collect();
    files.sort();
    files.dedup();
    Ok(Recorded {
        files,
        rules,
        reason: None,
    })
}

/// What the record at `HEAD`, `record`, names disabled that the project at
/// `repo` judges again: `None` when the record names no run, or nothing is
/// judged again and every read succeeded. The configuration is read only when
/// the record names something disabled, so a record naming nothing reads
/// nothing more.
///
/// # Errors
///
/// As [`recorded`]; and as [`discover_rule_files::disabled_set`], a malformed
/// entry halting the call (`CFG-ENV-008`), and [`Disabled::judged_again`].
pub(crate) fn since(
    project: &ProjectRepository,
    repo: &Path,
    record: Option<&ReviewBlock>,
) -> Result<Option<ReEnabled>> {
    let Some(record) = record.filter(|record| record.last_run.is_some()) else {
        return Ok(None);
    };
    let recorded = recorded(project, record)?;
    let mut block = ReEnabled {
        reason: recorded.reason,
        ..ReEnabled::default()
    };
    if !recorded.files.is_empty() || !recorded.rules.is_empty() {
        let current = discover_rule_files::disabled_set(repo)?;
        let (files, rules, unread) =
            current.judged_again(repo, &recorded.files, &recorded.rules)?;
        block.rule_files = files;
        block.rules = rules;
        if !unread.is_empty() {
            let why = format!(
                "rule file {} could not be read, so a rule it defines may be judged again",
                crate::primitives::flatten_line(&unread.join(", "))
            );
            block.reason = Some(match block.reason.take() {
                Some(earlier) => format!("{earlier}; {why}"),
                None => why,
            });
        }
    }
    Ok((block.owes() || block.reason.is_some()).then_some(block))
}

/// The sets a spec's review record names: `current`'s, the derivation the run
/// judged under, sorted; and on a run cut short, one that recorded a skipped
/// pass or a budget stop, their union with what the record at `HEAD` names,
/// so a run that may have skipped a re-enabled rule's pass never clears the
/// review it owes (spec 025, AC23). The record at `HEAD`, not the one on disk,
/// since at a fix-round loop's last write the record on disk is the run's own
/// first write (the agent's recommendation, adopted by the operator,
/// 2026-12-17). `record_rel` is the record's path from the project root. A
/// project no repository holds has no record at `HEAD`, as `ProjectRepository::discover`
/// names its no-repository case, and an unborn branch none either. `reason` is
/// the record at `HEAD`'s when what its run had disabled cannot be read, so the
/// union names only what this run judged under and the report says so
/// (`QUAL-CLAIM-001`); `None` when the record at `HEAD` is not read.
///
/// # Errors
///
/// [`crate::primitives::PrimitiveError::Git`] when a cut-short run's `HEAD`
/// or record cannot be read, and as [`recorded`].
pub(crate) fn to_record(
    repo: &Path,
    record_rel: &str,
    current: &Disabled,
    cut_short: bool,
) -> Result<Recorded> {
    let mut files = current.files.clone();
    let mut rules = current.rules.clone();
    let mut reason = None;
    if cut_short && let Ok(project) = ProjectRepository::discover(repo) {
        let head = match project.repository.head() {
            Ok(head) => Some(head.peel_to_commit()?.tree()?),
            Err(error) if error.code() == git2::ErrorCode::UnbornBranch => None,
            Err(error) => return Err(error.into()),
        };
        if let Some(tree) = head
            && let Some(record) =
                record_at(&project.repository, &tree, &project.to_git(record_rel))?
        {
            let before = recorded(&project, &record)?;
            files.extend(before.files);
            rules.extend(before.rules);
            reason = before.reason;
        }
    }
    files.sort();
    files.dedup();
    rules.sort();
    rules.dedup();
    Ok(Recorded {
        files,
        rules,
        reason,
    })
}

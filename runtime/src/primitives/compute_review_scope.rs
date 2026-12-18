//! `compute-review-scope` — deterministic scope resolution for `/ductus:review`. What
//! it resolves is `schema::descriptions::COMPUTE_REVIEW_SCOPE`.
//!
//! The window starts where the spec's last review ended, whether or not the spec reopened
//! since (spec 084, AC7): a finished review ends at the commit finishing it, one the gate
//! holds whose passes read their scope at the `reviewed-against` they read up to, and one
//! that stopped early ends nowhere, so stopping early leaves nothing permanently unread
//! (spec 079, AC5). With no such review, a `done` spec starts at the commit that set it
//! `done` or added it as `done`, and any other at the **parent** of the commit the spec
//! moved to `in-progress` at, found by the lookup shared with `check-stuck`, because the
//! reopen flow commits the back-edge flip together with the work it authorises — see
//! `specs/066-audit-records-and-the-completion-gate/scenarios/review-base-includes-the-transition-commit.md`.
//!
//! A spec's **first review** is one whose record at `HEAD` names no finished
//! run: none, or one that recorded a skipped pass or a budget stop, which left
//! what it did not read unread. It alone keeps the plan's unchanged entries and
//! reads each file the spec's attributed commits changed, but for a later review a
//! rule or rule file re-enabled since the record at `HEAD` makes read the same code
//! (spec 025, AC23).
//!
//! The review reads the working tree, so the files modified since the base are the
//! diff from the base to the working tree, and with no review to start from an
//! uncommitted transition starts the window at `HEAD`. Answered from commits alone, a review run before its work was
//! committed — the pipeline's natural order — was scoped away from every file the work
//! touched
//! (`specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`).
//!
//! The project need not sit at its git repository's root: history is read by each path
//! from the work tree, and the files modified since the base are reported from the
//! project root, as the plan names them.
//!
//! Defined by
//! `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use git2::{Commit, DiffOptions, Oid, Repository, Tree};
use regex::Regex;

use crate::primitives::analyze_subjects::review_freshness;
use crate::primitives::check_review_gate::holds_done_until_reviewed;
use crate::primitives::check_stuck::{
    feature_entry_in_tree, feature_file_in_tree, find_done_commit, find_in_progress_commit_at,
    history_of, leaves_done, reopening_is_open, spec_root_listing,
};
use crate::primitives::code_rule::{CodeRule, CommitRules, LeftOut, PathClass};
use crate::primitives::commit_attribution::{
    Attributor, CommitClaims, Share, SpecPlace, SpecShare, spec_place,
};
use crate::primitives::re_enabled;
use crate::primitives::spec_ownership::{self, Ownership};
use crate::primitives::{
    ChangedPaths, FeatureForm, PathBytes, PrimitiveError, ProjectRepository, REVIEW_RECORD_FILE,
    Result, blob_text, check_unreviewed_code, frontmatter_status, is_project_artifact,
    load_review_record, parse_affected_files, parse_feature_dir, split_frontmatter,
};
use crate::schema::paths;
use crate::schema::primitives::{
    BaseSource, ComputeReviewScopeArgs, ComputeReviewScopeResult, Frontmatter, ListsForm, OwedAt,
    OwnershipState, ReEnabled, RecordFreshness, ReviewBlock,
};

/// Execute the `compute-review-scope` primitive: [`compute`], returned inline
/// while it fits `[artifacts] read-size-bytes`, and past it with its lists in
/// the file it names and only their counts inline (`bounded_lists::place`).
///
/// # Errors
///
/// Every error [`compute`] returns, and those `bounded_lists::place` returns
/// for a malformed read size or a list file that cannot be written.
pub fn run(args: &ComputeReviewScopeArgs, repo: &Path) -> Result<ComputeReviewScopeResult> {
    let scope = compute(args, repo)?;
    let excluded: Vec<String> = scope.excluded.iter().cloned().collect();
    let exempt_paths = scope.left_out.exempt_counts();
    let mut result = ComputeReviewScopeResult {
        diff_base: scope.diff_base.clone(),
        base_source: scope.base_source,
        head: scope.head.clone(),
        review_owed: scope.review_owed,
        owed_at: scope.owed_at,
        form: ListsForm::Inline,
        scope_count: scope.scope.len(),
        modified_since_count: scope.modified_since.len(),
        plan_affected_count: scope.plan_affected.len(),
        deleted_count: scope.deleted.len(),
        excluded_count: excluded.len(),
        installed_path_count: scope.left_out.installed.len(),
        exempt_paths_count: exempt_paths.len(),
        exempt_paths: Some(exempt_paths.clone()),
        commits_examined: scope.commits.map(|commits| commits.examined),
        commits_unclaimed: scope.commits.map(|commits| commits.unclaimed),
        ownership: scope.ownership,
        ownership_reason: scope.ownership_reason.clone(),
        criteria_owing_count: scope.criteria_owing.len(),
        criteria_owing: scope.criteria_owing.clone(),
        re_enabled: scope.re_enabled.clone(),
        unreadable_count: scope.unreadable.len(),
        unreadable: scope.unreadable.clone(),
        scope: Some(scope.scope.clone()),
        modified_since: Some(scope.modified_since.clone()),
        plan_affected: Some(scope.plan_affected.clone()),
        deleted: Some(scope.deleted.clone()),
        excluded: Some(excluded.clone()),
        lists_file: None,
    };
    let mut lists = serde_json::json!({
        "diff-base": scope.diff_base,
        "scope": scope.scope,
        "modified-since": scope.modified_since,
        "plan-affected": scope.plan_affected,
        "deleted": scope.deleted,
        "excluded": excluded,
        "criteria-owing": scope.criteria_owing,
        "exempt-paths": exempt_paths,
    });
    super::bounded_lists::add_unreadable(&mut lists, &scope.unreadable);
    if let (Some(block), serde_json::Value::Object(object)) = (&scope.re_enabled, &mut lists) {
        object.insert("re-enabled".into(), serde_json::json!(block));
    }
    if let Some(file) =
        super::bounded_lists::place(repo, "compute-review-scope", &args.feature, &result, &lists)?
    {
        result.form = ListsForm::File;
        result.scope = None;
        result.modified_since = None;
        result.plan_affected = None;
        result.deleted = None;
        result.excluded = None;
        result.criteria_owing = Vec::new();
        result.unreadable = Vec::new();
        result.exempt_paths = None;
        result.re_enabled = None;
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// A review's diff base and its path lists, whole: what
/// `compute-review-scope` resolves, before its result is bounded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReviewScope {
    /// See [`ComputeReviewScopeResult::diff_base`].
    pub(crate) diff_base: String,
    /// See [`ComputeReviewScopeResult::base_source`].
    pub(crate) base_source: BaseSource,
    /// See [`ComputeReviewScopeResult::head`].
    pub(crate) head: String,
    /// See [`ComputeReviewScopeResult::review_owed`].
    pub(crate) review_owed: bool,
    /// See [`ComputeReviewScopeResult::owed_at`].
    pub(crate) owed_at: Option<OwedAt>,
    /// The changed paths, and those the last review left open, that make a review
    /// owed, which `check-review-gate` names.
    pub(crate) owed_by: Vec<String>,
    /// See [`ComputeReviewScopeResult::criteria_owing`].
    pub(crate) criteria_owing: Vec<String>,
    /// See [`ComputeReviewScopeResult::re_enabled`].
    pub(crate) re_enabled: Option<ReEnabled>,
    /// See [`ComputeReviewScopeResult::unreadable`]: each path's name, in the order
    /// of its bytes.
    pub(crate) unreadable: Vec<String>,
    /// See [`ComputeReviewScopeResult::scope`].
    pub(crate) scope: Vec<String>,
    /// See [`ComputeReviewScopeResult::modified_since`].
    pub(crate) modified_since: Vec<String>,
    /// See [`ComputeReviewScopeResult::plan_affected`].
    pub(crate) plan_affected: Vec<String>,
    /// See [`ComputeReviewScopeResult::deleted`].
    pub(crate) deleted: Vec<String>,
    /// Each path `modified_since` holds that the scope left out.
    pub(crate) excluded: BTreeSet<String>,
    /// The window's commit counts; `None` when there is no window to walk.
    pub(crate) commits: Option<WindowCommits>,
    /// See [`ComputeReviewScopeResult::ownership`].
    pub(crate) ownership: Option<OwnershipState>,
    /// See [`ComputeReviewScopeResult::ownership_reason`].
    pub(crate) ownership_reason: Option<String>,
    /// The paths the scope left out by AC15 and AC16 (spec 081): a window's
    /// changed paths, which `excluded` lists too, and a brought path, a held
    /// file or a plan entry, which it does not, all of which
    /// [`ComputeReviewScopeResult::installed_path_count`] and
    /// [`ComputeReviewScopeResult::exempt_paths`] count.
    pub(crate) left_out: LeftOut,
}

/// How many commits a window's walk examined, and how many of them no spec
/// claimed although they changed a path in the project (spec 083). The count
/// measures attribution: such a commit's paths leave the scope, for the project
/// record's review (spec 084, AC6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WindowCommits {
    /// See [`ComputeReviewScopeResult::commits_examined`].
    pub(crate) examined: usize,
    /// See [`ComputeReviewScopeResult::commits_unclaimed`].
    pub(crate) unclaimed: usize,
}

impl WindowCommits {
    /// Count `commits` as the walk attributed them. A clean merge changed no path
    /// itself, so it is examined and never unclaimed.
    pub(crate) fn of(commits: &[(Oid, CommitClaims)]) -> Self {
        Self {
            examined: commits.len(),
            unclaimed: commits
                .iter()
                .filter(|(_, claims)| claims.is_unclaimed())
                .count(),
        }
    }
}

/// Resolve the review's diff base and scope, every list whole. `write-review`
/// derives its denominator from this, never from the bounded result.
///
/// # Errors
///
/// Returns [`PrimitiveError::InvalidPath`] when `feature` would leave the spec
/// root, or when the feature directory, or a link inside it, resolves outside
/// the project, [`PrimitiveError::FeatureNotFound`] when the feature directory is
/// absent, [`PrimitiveError::Io`] when `plan.md` exists but cannot be read,
/// [`PrimitiveError::Git`] for any libgit2 failure (repo discovery,
/// including a project no work tree contains, revparse of `--since`,
/// tree/diff lookup), [`PrimitiveError::ShallowHistory`] when a shallow
/// clone's history cannot place the window or a fold's commits, the errors
/// [`CodeRule::working_tree`] returns for the working tree's configuration, and
/// the error `criterion_verdicts::owing_in` returns for a `spec.md` it cannot
/// read, and the errors `re_enabled::since` returns: a malformed disabled-rule
/// or disabled-rule-file entry once the record names something disabled, an
/// unlistable rule-file directory, and a configuration that does not parse.
pub(crate) fn compute(args: &ComputeReviewScopeArgs, repo: &Path) -> Result<ReviewScope> {
    let layout = paths::Paths::load(repo)?;
    super::validate_feature_argument(repo, &layout.specs_root, &args.feature)?;
    let feature_dir = repo.join(&layout.specs_root).join(&args.feature);
    if !feature_dir.is_dir() {
        return Err(PrimitiveError::FeatureNotFound {
            root: layout.specs_root.clone(),
            feature: args.feature.clone(),
        });
    }
    // History names every path from the git work tree, and a project need not
    // sit at its repository's root. Asked by the path from the project root, a
    // project in a subdirectory found no transition and reviewed nothing.
    let project = ProjectRepository::discover(repo)?;
    let repository = &project.repository;
    // The working tree is where this primitive ends, so its configuration alone
    // halts it; each walked commit's is read leniently (spec 081).
    let working = CodeRule::working_tree(repo)?;
    let rules = CommitRules::new(&project, repo);
    let record_rel = format!(
        "{}/{}/{REVIEW_RECORD_FILE}",
        layout.specs_root, args.feature
    );

    let (diff_base, base_source, carried) =
        resolve_base(args, &project, &layout.specs_root, &feature_dir)?;

    // A changed path whose name is not UTF-8 is apart, never in `scope` (spec 083, AC31).
    let (modified_since, undecodable) = changed_since(&project, &diff_base)?;

    let plan_affected = read_plan_affected(&feature_dir)?;

    // A path the window deleted cannot be read, so it leaves the scope a
    // review's `examined` is measured against, and stays named in
    // `modified-since` and `deleted` (066 scenario
    // `review-scope-reads-every-cell-path-and-sets-deleted-files-apart`).
    // The working tree decides, as the review reads it: a file deleted and
    // recreated, or removed from the index alone, is present. Only a path the
    // tree says is not there is deleted: one present but unreadable (permission
    // denied) stays in the scope, since a review owes it a read the same as any
    // other; a path under a parent that became a file cannot exist, so it is gone.
    // A path that leaves the project through a link, the link entry itself included
    // and as one under a directory since replaced by a committed link to elsewhere
    // does, is in `deleted` too, and is never probed (BE-INPUT-004; `still_on_disk`
    // reads it the same way).
    let deleted = deleted_paths(repo, &modified_since);

    // Uncommitted work has no commit to attribute, so it joins whole, even on a path
    // another spec's commit also changed, but for one in another spec's directory or one
    // another open spec's plan holds (spec 084, AC23). An untracked or staged file is part
    // of it, as `modified_since` takes them.
    let (window, uncommitted, elsewhere) = window_and_uncommitted(
        &project,
        repo,
        (&layout, &args.feature),
        &diff_base,
        &plan_affected,
        &rules,
    )?;

    let (mut scope, mut excluded, mut left_out, not_its_own) = divide(
        &layout.specs_root,
        (&modified_since, &deleted),
        (&window, &uncommitted, &elsewhere),
        &working,
    );

    // A spec's first review reads what belongs to it beyond the window, and a later one
    // only what changed. The record at `HEAD` decides, so a run's own uncommitted record
    // does not change the answer between its two writes, and one naming no finished
    // run (`last-run: null`, or a run that recorded a skipped pass or a budget stop) records no
    // review.
    let head_commit = repository.head()?.peel_to_commit()?;
    let head_tree = head_commit.tree()?;
    let (ownership, re_enabled) = reads_beyond_the_window(
        &project,
        repo,
        (&layout.specs_root, &args.feature, &record_rel),
        &head_tree,
        (&plan_affected, &deleted),
        (&mut scope, &mut excluded),
        (&working, &mut left_out),
    )?;

    // What the record at `HEAD` leaves open is read again wherever the window starts,
    // or a re-run would clear a finding with its file unread, and so is what the record
    // the window starts at hands on, which a later run passed over need not list again.
    // A path either names that is gone, or that leaves the project, has nothing to read.
    let rel_dir = format!("{}/{}", layout.specs_root, args.feature);
    let (left_open, unread) = records_hand_on(
        &project,
        repo,
        (&head_tree, &record_rel, &rel_dir),
        carried,
        (&mut scope, &mut excluded),
    )?;

    let owned = ownership.as_ref().map(|(_, _, owned)| owned);
    let unreadable = owed_unreadable(&window, &undecodable, &modified_since, &uncommitted, owned);
    let mut owed_by = paths_owing_a_review(
        &layout.specs_root,
        (&scope, &deleted, &not_its_own),
        &window,
        &uncommitted,
        left_open,
    );
    owed_by.extend(unreadable.iter().cloned());
    // Taken after `owed_by`, so only a change or an open finding owes a review, and
    // the code a re-enabled rule reads is not named as changed (spec 025, AC23).
    join_unread(&unread, &plan_affected, repo, (&mut scope, &mut excluded));
    let re_enabled = re_enabled.join(&mut scope, &mut excluded);
    let record = load_review_record(&feature_dir);
    let run = record
        .as_present()
        .filter(|record| record.last_run.is_some());
    // A stale digest no longer holds the record: a changed contract owes an
    // analysis, and a review only for code (spec 081) or a criterion (066 task 27).
    let criteria_owing = super::criterion_verdicts::owing_in(repo, &rel_dir, record.as_present())?;
    let owing = (owed_by.as_slice(), re_enabled.as_ref());
    let review_owed = owes_a_review(run, owing, &criteria_owing);
    let owed_at = review_owed.then(|| owed_at(is_done(&feature_dir), run, owing));
    // A path the record leaves open or unread was held in scope: it is read, not left out.
    left_out.forget(|path| scope.contains(path));
    left_out.prefer(&working, &layout.specs_root);

    Ok(ReviewScope {
        diff_base,
        base_source,
        head: head_commit.id().to_string(),
        review_owed,
        owed_at,
        owed_by,
        criteria_owing,
        re_enabled,
        unreadable,
        scope: scope.into_iter().collect(),
        modified_since,
        plan_affected,
        deleted: deleted.into_iter().collect(),
        excluded,
        commits: window.commits,
        ownership: ownership.as_ref().map(|(state, _, _)| *state),
        ownership_reason: ownership.and_then(|(_, reason, _)| reason),
        left_out,
    })
}

/// What the records hand a review, wherever its window starts (spec 079): each path the
/// record at `HEAD` leaves open, with what the record the window starts at, `carried`,
/// hands on, and each contract the `HEAD` record's digest says changed, held in scope;
/// and the entries either left unread, which join the scope after the owed rule. Returns
/// the paths left open and the entries left unread.
///
/// # Errors
///
/// [`PrimitiveError::Git`] when the record at `HEAD` cannot be read.
fn records_hand_on(
    project: &ProjectRepository,
    repo: &Path,
    (head_tree, record_rel, rel_dir): (&Tree<'_>, &str, &str),
    carried: Carried,
    (scope, excluded): (&mut BTreeSet<String>, &mut BTreeSet<String>),
) -> Result<(Vec<String>, Vec<String>)> {
    let at_head = record_at(&project.repository, head_tree, &project.to_git(record_rel))?;
    let changed_contracts = contracts_against_digest(at_head.as_ref(), repo, rel_dir);
    let (mut left_open, mut unread) = at_head.map_or_else(Default::default, |record| {
        (record.open_findings, record.unread.unwrap_or_default())
    });
    add_new(&mut left_open, carried.open_findings);
    add_new(&mut unread, carried.unread);
    let held = left_open.iter().chain(&changed_contracts);
    hold_in_scope(held, repo, scope, excluded);
    Ok((left_open, unread))
}

/// The window's changed paths divided between a review's scope and `excluded`, with what
/// the rule left out, noted as [`leave_out`] notes it, and the changed paths that are not
/// this spec's to owe a review for: `elsewhere`, and each, deletions among them, that left
/// the scope by the rule.
type Divided = (
    BTreeSet<String>,
    BTreeSet<String>,
    LeftOut,
    BTreeSet<String>,
);

/// The changed paths divided as [`split_changes`] divides them, less what the rule
/// leaves out ([`leave_out`]), with what a staging spec folded into this one brought,
/// judged by the rules of the commits that brought it ([`FoldTest::brought`]).
fn divide(
    specs_root: &str,
    (modified_since, deleted): (&[String], &BTreeSet<String>),
    (window, uncommitted, elsewhere): (&WindowClaims, &BTreeSet<String>, &BTreeSet<String>),
    working: &CodeRule,
) -> Divided {
    let (mut scope, mut excluded) =
        split_changes(modified_since, deleted, window, uncommitted, elsewhere);
    let mut left_out = LeftOut::ordered_by(working);
    let leaving = leave_out(
        specs_root,
        modified_since,
        (window, uncommitted),
        working,
        (&mut scope, &mut excluded),
        &mut left_out,
    );
    for path in &window.folded_in {
        excluded.remove(path);
        scope.insert(path.clone());
    }
    left_out.join(window.folded_left_out.clone());
    let not_its_own = elsewhere.union(&leaving).cloned().collect();
    (scope, excluded, left_out, not_its_own)
}

/// Move out of `scope`, into `excluded`, each changed path that every commit giving it
/// to this spec left out by its own tree's rule (spec 081, AC15 and AC16), unless it is
/// uncommitted code by the working tree's rule, and each uncommitted path the working
/// tree's rule leaves out that no commit gave as code. Each is noted in `left_out`, a
/// committed one under the giving commit's entry. Returns every changed path, deletions
/// among them, that so leaves, which then owes no review.
fn leave_out(
    specs_root: &str,
    changed: &[String],
    (window, uncommitted): (&WindowClaims, &BTreeSet<String>),
    working: &CodeRule,
    (scope, excluded): (&mut BTreeSet<String>, &mut BTreeSet<String>),
    left_out: &mut LeftOut,
) -> BTreeSet<String> {
    let mut leaving = BTreeSet::new();
    let mut committed = window.left_out.clone();
    for path in changed.iter().filter(|path| !window.kept.contains(*path)) {
        let given_left_out = window.left_out.holds(path);
        let leaves = if uncommitted.contains(path) {
            match working.classify(path, specs_root) {
                PathClass::Code | PathClass::Artifact => false,
                PathClass::Installed | PathClass::Exempt(_) => {
                    if !given_left_out {
                        left_out.leaves_out(working, path, specs_root);
                    }
                    true
                }
            }
        } else {
            given_left_out
        };
        if leaves {
            if scope.remove(path) {
                excluded.insert(path.clone());
            }
            leaving.insert(path.clone());
        }
    }
    committed.retain(|path| leaving.contains(path));
    left_out.join(committed);
    leaving
}

/// What a spec's first review reads beyond its window (spec 086, AC6): each plan entry
/// the window left unchanged, which may mean missing work, unless it is deleted or only
/// another spec's commit changed it; and each file a commit attributed to the spec
/// changed, anywhere in `HEAD`'s history, still on disk and inside the project, whoever
/// else changed it, so the files a first review reads are derived rather than kept by
/// hand. A history that cannot be read whole, as in a shallow clone, adds no such file,
/// and the returned `ownership` says why (`QUAL-CLAIM-001`). A later review that a
/// re-enabled rule or rule file owes reads the same, into a scope of its own
/// ([`reads_beyond_the_window`]).
fn first_review_reads(
    project: &ProjectRepository,
    repo: &Path,
    (specs_root, feature): (&str, &str),
    (plan_affected, deleted): (&[String], &BTreeSet<String>),
    (scope, excluded): (&mut BTreeSet<String>, &mut BTreeSet<String>),
    (working, left_out): (&CodeRule, &mut LeftOut),
) -> (OwnershipState, Option<String>, BTreeSet<PathBytes>) {
    // A plan entry comes with no commit, so the working tree's rule judges it, and what
    // that rule leaves out is not read (spec 081). An entry that leaves the project is
    // not read either: it is built from committed text (spec 022 plan §Path arguments).
    for path in plan_affected.iter().filter(|path| {
        !deleted.contains(*path) && !excluded.contains(*path) && !super::leaves_project(repo, path)
    }) {
        if !left_out.leaves_out(working, path, specs_root) {
            scope.insert(path.clone());
        }
    }
    // A file the spec changed is judged by the trees of the commits that changed it, so
    // a later pin, unpin or entry reclassifies none of them (spec 081, AC15): one some
    // such commit held as code is read, and one every such commit left out is not.
    // One whose name is not UTF-8 is owed and never read, named whether or not it is
    // still on disk, since nothing probes it (spec 083, AC31).
    let ownership = spec_ownership::of_spec_or_why(project, repo, specs_root, feature);
    let mut unreadable = BTreeSet::new();
    if let Ownership::Examined(owned) = &ownership {
        hold_in_scope(owned.kept().iter(), repo, scope, excluded);
        left_out.join(owned.left_out().clone());
        unreadable.extend(owned.unreadable_paths().iter().cloned());
    }
    let (state, reason) = ownership.state();
    (state, reason, unreadable)
}

/// What a first review's ownership read returns: whether the spec's files could be
/// told, why not, and the owned paths no review can read ([`first_review_reads`]).
type FirstReads = (OwnershipState, Option<String>, BTreeSet<PathBytes>);

/// What the record at `HEAD`, at `record_rel`, makes a review read beyond its window:
/// on a first review, one whose record names no finished run, the spec's code, which
/// joins `scope` here ([`first_review_reads`]); and what of the rule files and rules
/// that record names disabled is judged again since (spec 025, AC23). On a later review
/// a re-enable reads the same code, into a scope of its own, which [`ReEnabledReads::join`]
/// adds after `owed_by` is taken, so the code is not named as changed.
///
/// # Errors
///
/// As [`recorded_run`], [`record_at`] and [`re_enabled::since`].
fn reads_beyond_the_window(
    project: &ProjectRepository,
    repo: &Path,
    (specs_root, feature, record_rel): (&str, &str, &str),
    head_tree: &Tree<'_>,
    (plan_affected, deleted): (&[String], &BTreeSet<String>),
    (scope, excluded): (&mut BTreeSet<String>, &mut BTreeSet<String>),
    (working, left_out): (&CodeRule, &mut LeftOut),
) -> Result<(Option<FirstReads>, ReEnabledReads)> {
    let git_path = project.to_git(record_rel);
    let first =
        recorded_run(&project.repository, head_tree, &git_path)?.is_none_or(|run| run.cut_short);
    let record = record_at(&project.repository, head_tree, &git_path)?;
    let block = re_enabled::since(project, repo, record.as_ref())?;
    let mut reads: BTreeSet<String> = BTreeSet::new();
    let ownership = if first {
        Some(first_review_reads(
            project,
            repo,
            (specs_root, feature),
            (plan_affected, deleted),
            (scope, excluded),
            (working, left_out),
        ))
    } else if block.as_ref().is_some_and(ReEnabled::owes) {
        let mut dropped = excluded.clone();
        let owned = first_review_reads(
            project,
            repo,
            (specs_root, feature),
            (plan_affected, deleted),
            (&mut reads, &mut dropped),
            (working, left_out),
        );
        // A re-enabled rule judges code, so the spec's own artifacts, an analysis's
        // subject (spec 081), are not read for it.
        reads.retain(|path| !is_project_artifact(path, specs_root));
        Some(owned)
    } else {
        None
    };
    Ok((ownership, ReEnabledReads { block, reads }))
}

/// A re-enable's block and the code it reads on a later review, kept apart from the
/// scope until `owed_by` is taken ([`reads_beyond_the_window`]).
struct ReEnabledReads {
    /// See [`ComputeReviewScopeResult::re_enabled`].
    block: Option<ReEnabled>,
    /// The spec's code as a first review reads it; empty on a first review, whose
    /// scope already holds it, and when nothing is re-enabled.
    reads: BTreeSet<String>,
}

impl ReEnabledReads {
    /// The block, its `paths` each entry of the code read that `scope` does not hold
    /// already, which joins `scope` and leaves `excluded`.
    fn join(
        self,
        scope: &mut BTreeSet<String>,
        excluded: &mut BTreeSet<String>,
    ) -> Option<ReEnabled> {
        let mut block = self.block?;
        block.paths = self
            .reads
            .into_iter()
            .filter(|path| !scope.contains(path))
            .collect();
        for path in &block.paths {
            excluded.remove(path);
            scope.insert(path.clone());
        }
        Some(block)
    }
}

/// The paths of `modified_since` the working tree reports not found, or under a
/// parent that is now a file, and each that leaves the project through a link, the
/// link entry itself included, which is judged before and never probed (see the
/// comment in [`compute`]).
fn deleted_paths(repo: &Path, modified_since: &[String]) -> BTreeSet<String> {
    modified_since
        .iter()
        .filter(|path| {
            super::leaves_project(repo, path)
                || matches!(
                    std::fs::symlink_metadata(repo.join(path)),
                    Err(error) if matches!(
                        error.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                    )
                )
        })
        .cloned()
        .collect()
}

/// What the spec owes and cannot read (spec 083, AC31), by name in the order of the
/// paths' bytes: each path a commit gave it as such that still differs from the window's
/// start, a decoded one a commit also gave it to read or that is uncommitted aside; each
/// uncommitted one in no other spec's directory; and each a fold or a first review's
/// ownership names, wherever the window starts. Each owes a review, which names it.
fn owed_unreadable(
    window: &WindowClaims,
    changed_undecodable: &[PathBytes],
    modified_since: &[String],
    uncommitted: &BTreeSet<String>,
    owned: Option<&BTreeSet<PathBytes>>,
) -> Vec<String> {
    let mut unreadable: BTreeSet<PathBytes> = window
        .unreadable
        .iter()
        .filter(|path| match std::str::from_utf8(&path.bytes) {
            Ok(text) => {
                modified_since
                    .binary_search_by(|changed| changed.as_str().cmp(text))
                    .is_ok()
                    && !window.own.contains(text)
                    && !uncommitted.contains(text)
            }
            Err(_) => changed_undecodable.binary_search(path).is_ok(),
        })
        .cloned()
        .collect();
    unreadable.extend(window.uncommitted_unreadable.iter().cloned());
    unreadable.extend(window.folded_unreadable.iter().cloned());
    unreadable.extend(owned.into_iter().flatten().cloned());
    unreadable.into_iter().map(|path| path.name).collect()
}

/// Whether a review is owed: no run recorded, or one holding what only a review
/// clears, a path that owes one, a rule or rule file re-enabled since the record at
/// `HEAD` ran (spec 025, AC23), or a criterion no review judged met with its current
/// text (066 task 27).
fn owes_a_review(
    run: Option<&ReviewBlock>,
    (owed_by, re_enabled): (&[String], Option<&ReEnabled>),
    criteria_owing: &[String],
) -> bool {
    run.is_none_or(holds_done_until_reviewed)
        || !owed_by.is_empty()
        || re_enabled.is_some_and(ReEnabled::owes)
        || !criteria_owing.is_empty()
}

/// When a review [`owes_a_review`] found owed runs (084 scenario
/// `review-owed-on-a-done-spec`): before `done` below it, and on a `done` spec at its
/// next reopening when the owing criteria alone owe it, since an edit that does not
/// reopen a `done` spec owes nothing while it is `done`, and now when a path or a
/// re-enabled rule or rule file owes it, as code does whatever the spec's status (spec
/// 025, AC23), or the record is absent or holds what only a review clears.
fn owed_at(
    done: bool,
    run: Option<&ReviewBlock>,
    (owed_by, re_enabled): (&[String], Option<&ReEnabled>),
) -> OwedAt {
    if !done {
        OwedAt::BeforeDone
    } else if owed_by.is_empty()
        && !re_enabled.is_some_and(ReEnabled::owes)
        && run.is_some_and(|run| !holds_done_until_reviewed(run))
    {
        OwedAt::NextReopening
    } else {
        OwedAt::Now
    }
}

/// Whether the spec's `spec.md` on disk states exactly `done`, as `check-review-gate`'s
/// already-done test reads it. An absent `spec.md`, or one whose status does not parse,
/// is not `done`; one that cannot be read has already failed the call, through
/// `criterion_verdicts::owing_in`.
fn is_done(feature_dir: &Path) -> bool {
    let spec = feature_dir.join("spec.md");
    std::fs::read_to_string(&spec)
        .ok()
        .and_then(|content| frontmatter_status(&content, &spec))
        .as_deref()
        == Some("done")
}

/// The paths that make a review owed, whatever else the record holds: each in scope, or
/// deleted and this spec's by the scope's own rule, that is code rather than one of the
/// project's artifacts, and each the record at `HEAD` leaves open. A review reads code
/// and an analysis the artifacts (spec 081), so an edit to this spec's own scenarios or
/// data model, or to another spec's directory, owes this spec no review.
fn paths_owing_a_review(
    specs_root: &str,
    (scope, deleted, elsewhere): (&BTreeSet<String>, &BTreeSet<String>, &BTreeSet<String>),
    window: &WindowClaims,
    uncommitted: &BTreeSet<String>,
    left_open: Vec<String>,
) -> Vec<String> {
    // An uncommitted deletion in another spec's directory or another open spec's plan
    // holds is that spec's, as in the scope (AC23), and so, for this, is one the rule
    // leaves out (spec 081), which `elsewhere` holds too.
    let deleted: BTreeSet<String> = deleted.difference(elsewhere).cloned().collect();
    let its_own_deletions = deleted.iter().filter(|path| {
        window.own.contains(*path) || uncommitted.contains(*path) || !window.others.contains(*path)
    });
    let mut owed_by: Vec<String> = scope
        .iter()
        .chain(its_own_deletions)
        .filter(|path| !is_project_artifact(path, specs_root))
        .cloned()
        .collect();
    for path in left_open {
        if !owed_by.contains(&path) {
            owed_by.push(path);
        }
    }
    owed_by
}

/// Each of `more` that `list` does not already hold, appended in order.
fn add_new(list: &mut Vec<String>, more: Vec<String>) {
    for path in more {
        if !list.contains(&path) {
            list.push(path);
        }
    }
}

/// What the record a review's window starts at hands the next scope, beside what the
/// record at `HEAD` hands it: what it leaves open, which owes a review (spec 079, AC5),
/// and what its passes left unread, which only joins one (AC30).
#[derive(Default)]
pub(crate) struct Carried {
    pub(crate) open_findings: Vec<String>,
    pub(crate) unread: Vec<String>,
}

/// Where the review's window starts, why, and what the record the start comes from
/// hands on: a `--since` override used verbatim, and otherwise where
/// [`base_at`] puts it at `HEAD`, with the disk read for a move into `in-progress`
/// not yet committed.
fn resolve_base(
    args: &ComputeReviewScopeArgs,
    project: &ProjectRepository,
    specs_root: &str,
    feature_dir: &Path,
) -> Result<(String, BaseSource, Carried)> {
    let repository = &project.repository;
    // An explicit base is used verbatim. No parent walk: an operator naming
    // a commit means that commit, and quietly reviewing one more than they
    // asked for would be its own scope surprise.
    if let Some(reference) = &args.since {
        return Ok((
            repository
                .revparse_single(reference)?
                .peel_to_commit()?
                .id()
                .to_string(),
            BaseSource::Since,
            Carried::default(),
        ));
    }
    let tip = repository.head()?.peel_to_commit()?;
    base_at(project, specs_root, &args.feature, &tip, Some(feature_dir))
}

/// Where the window of the spec `feature` starts as the commit `at` and its history
/// hold it, why, and what the record the start comes from hands on: where the spec's
/// last review that read its scope ended, whatever reopened the spec since, the parent
/// of the commit finishing it when that commit is also the reopen, or, with no such
/// review, where [`unreviewed_base`] puts it.
///
/// `on_disk` is the spec's directory for a caller reviewing the working tree, whose
/// move into `in-progress` may not be committed yet, and `None` for one that reads
/// the commit alone (`check-unreviewed-code`, spec 084): nothing is then read from
/// the disk or from `HEAD`.
///
/// # Errors
///
/// [`PrimitiveError::ShallowHistory`] when a shallow clone cannot place the start,
/// and any libgit2 failure.
pub(crate) fn base_at(
    project: &ProjectRepository,
    specs_root: &str,
    feature: &str,
    at: &Commit<'_>,
    on_disk: Option<&Path>,
) -> Result<(String, BaseSource, Carried)> {
    let repository = &project.repository;
    let spec_rel = project.to_git(&format!("{specs_root}/{feature}/spec.md"));
    let record_rel = format!("{specs_root}/{feature}/{REVIEW_RECORD_FILE}");
    let last = last_review_commit(project, at, &record_rel, Some(&spec_rel))?;
    Ok(match last.end {
        Some(ReviewEnd::Finished { commit, unread }) => (
            // A record committed with the reopen is of a run from before it, and the
            // reopen flow commits the back-edge flip together with the work it
            // authorises, which that run did not read: the commit stays in the window
            // (owner, 2026-11-24).
            if leaves_done(repository, &spec_rel, Oid::from_str(&commit)?)? {
                transition_parent(repository, &commit)?
            } else {
                commit
            },
            BaseSource::LastReview,
            Carried {
                open_findings: Vec::new(),
                unread,
            },
        ),
        Some(ReviewEnd::Held(held)) => (
            held.against.to_string(),
            BaseSource::HeldReview,
            Carried {
                open_findings: held.open_findings,
                unread: Vec::new(),
            },
        ),
        None => {
            let (base, source) =
                unreviewed_base(project, specs_root, feature, at, on_disk, last.passed_over)?;
            (base, source, Carried::default())
        }
    })
}

/// Where the window of a spec with no review that read its scope starts, as the
/// commit `at` holds it.
///
/// `at` itself while the spec's move into `in-progress` is uncommitted, which only a
/// caller reading the working tree (`on_disk`) can find: the transition that opened
/// this window is not in history yet, and history's newest is an earlier window's —
/// on a reopened spec, its first, months back.
///
/// For a spec `done` at `at`, the commit that set it `done` or added it as `done`
/// (spec 084, AC7), unless a run was passed over for not reading its scope, which
/// keeps the reopening's start below so that what it left unread stays in the window.
///
/// Otherwise the **parent** of the commit its reopening started at. The transition
/// commit is the *boundary* of the work window, and a boundary belongs inside the
/// window it bounds. `base..HEAD` excludes the base's own changes, which is harmless
/// when `/ductus:implement` flips `planned -> in-progress` in a commit holding only
/// the status line, and silently fatal in the reopen flow: `/ductus:amend`'s
/// `done -> in-progress` back-edge is naturally committed together with the work it
/// authorises, so the window started after the work and contained none of it. Two
/// specs recorded 0 MUST / 0 SHOULD over an empty subject that way on 2026-08-27
/// before the operator caught it (scenario
/// `review-base-includes-the-transition-commit`).
fn unreviewed_base(
    project: &ProjectRepository,
    specs_root: &str,
    feature: &str,
    at: &Commit<'_>,
    on_disk: Option<&Path>,
    passed_over: bool,
) -> Result<(String, BaseSource)> {
    let repository = &project.repository;
    let spec_rel = project.to_git(&format!("{specs_root}/{feature}/spec.md"));
    let head = at.id();
    if let Some(feature_dir) = on_disk
        && transition_is_uncommitted(project, specs_root, feature, feature_dir)?
    {
        return Ok((head.to_string(), BaseSource::UncommittedTransition));
    }
    let done = find_done_commit(repository, &spec_rel, head)?;
    if let Some(done) = done.as_ref().filter(|_| !passed_over) {
        return Ok((done.clone(), BaseSource::ReachedDone));
    }
    Ok(
        match find_in_progress_commit_at(repository, &spec_rel, head)? {
            Some(sha) => (
                transition_parent(repository, &sha)?,
                if passed_over {
                    BaseSource::ReopenPastPartialReview
                } else {
                    BaseSource::Reopen
                },
            ),
            None => match done {
                Some(done) => (done, BaseSource::ReachedDone),
                None => (String::new(), BaseSource::None),
            },
        },
    )
}

/// Divide the paths changed since the base between the scope and `excluded`.
/// Only a path a commit in the walk left to another spec leaves the scope. A
/// path the walk never met, as when `--since` names a commit off to the side of
/// `HEAD`, was left to no other spec, so it stays and no path goes unread. An uncommitted
/// path in another spec's directory or another open spec's plan holds, `elsewhere`, leaves
/// too (spec 084, AC23).
fn split_changes(
    modified_since: &[String],
    deleted: &BTreeSet<String>,
    window: &WindowClaims,
    uncommitted: &BTreeSet<String>,
    elsewhere: &BTreeSet<String>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut scope = BTreeSet::new();
    let mut excluded = BTreeSet::new();
    for path in modified_since
        .iter()
        .filter(|path| !deleted.contains(*path))
    {
        let committed_elsewhere = !window.own.contains(path) && !uncommitted.contains(path);
        if committed_elsewhere && window.others.contains(path) {
            excluded.insert(path.clone());
        } else if committed_elsewhere
            && window.unreadable.contains(&PathBytes::new(path.as_bytes()))
        {
            // Owed and not readable as this spec's (spec 083, AC31): in `unreadable`.
        } else {
            scope.insert(path.clone());
        }
    }
    for path in elsewhere {
        if scope.remove(path) {
            excluded.insert(path.clone());
        }
    }
    (scope, excluded)
}

/// What the spec `feature` has of the window from `diff_base`: the paths its commits
/// give it and leave to others ([`attribute_window`]), the paths changed from `HEAD` to
/// the working tree, and of them those in another spec's directory
/// ([`in_other_spec_directories`]) or another open spec's plan holds ([`held_elsewhere`]),
/// with the window's claims holding the uncommitted paths whose names are not UTF-8 in no
/// other spec's directory (spec 083, AC31). All are empty when there is no window.
fn window_and_uncommitted(
    project: &ProjectRepository,
    repo: &Path,
    (layout, feature): (&paths::Paths, &str),
    diff_base: &str,
    plan_affected: &[String],
    rules: &CommitRules<'_>,
) -> Result<(WindowClaims, BTreeSet<String>, BTreeSet<String>)> {
    if diff_base.is_empty() {
        return Ok(Default::default());
    }
    let specs_root = &layout.specs_root;
    let mut window = attribute_window(
        project,
        repo,
        (specs_root, feature),
        (diff_base, plan_affected),
        rules,
    )?;
    let head = project
        .repository
        .head()?
        .peel_to_commit()?
        .id()
        .to_string();
    let ChangedPaths {
        decoded,
        undecodable,
    } = diff_since(project, &head)?;
    let uncommitted: BTreeSet<String> = decoded.into_iter().collect();
    let mut elsewhere =
        held_elsewhere(project, repo, layout, plan_affected, &uncommitted, &window)?;
    elsewhere.extend(in_other_spec_directories(specs_root, feature, &uncommitted));
    // An uncommitted path whose name is not UTF-8 is this spec's to owe unless it lies
    // in another spec's directory, read by its bytes; no plan can name one (AC31).
    let own = parse_feature_dir(feature);
    window.uncommitted_unreadable = undecodable
        .into_iter()
        .filter(|path| match spec_place(path, specs_root) {
            SpecPlace::Decoded(form) => own.as_ref().is_none_or(|own| *own == form),
            SpecPlace::Unnamed(_) => false,
            SpecPlace::Elsewhere => true,
        })
        .collect();
    Ok((window, uncommitted, elsewhere))
}

/// The uncommitted paths under another spec's directory, which leave the spec `feature`'s
/// scope as the same paths committed are that spec's by the directory rule
/// ([`SpecShare::split`]; spec 084, scenario `uncommitted-paths-in-another-specs-directory`):
/// another session's work on its own spec, or this spec's own edit there, such as a
/// signpost, which is an artifact that spec's next analysis reads. It holds whatever this
/// spec's plan or its commits in the window say, and at any status of the other spec,
/// though a first review still reads a file there this spec's own commits changed
/// ([`first_review_reads`]; spec 086, AC6). A directory is a spec's when
/// [`parse_feature_dir`] recognizes it, a branch-scoped one included, and one carrying
/// this spec's number is this spec under another slug. A path under the spec root
/// outside every feature directory is no spec's, so [`held_elsewhere`] decides it; and
/// a spec whose own directory is unrecognized leaves nothing to another spec, as
/// [`attribute_window`] does.
fn in_other_spec_directories(
    specs_root: &str,
    feature: &str,
    uncommitted: &BTreeSet<String>,
) -> BTreeSet<String> {
    let Some(own) = parse_feature_dir(feature) else {
        return BTreeSet::new();
    };
    uncommitted
        .iter()
        .filter(|path| {
            path.strip_prefix(specs_root)
                .and_then(|rest| rest.strip_prefix('/'))
                .and_then(|rest| rest.split_once('/'))
                .and_then(|(directory, _)| parse_feature_dir(directory))
                .is_some_and(|form| form != own)
        })
        .cloned()
        .collect()
}

/// The uncommitted paths another open spec's plan holds, which leave this spec's scope and
/// owe it no review (spec 084, AC23): another session's work on its own spec, in the same
/// tree. Another spec is open at `planned` or `in-progress`, read from disk as the work is,
/// and holds a path by name or by a pattern of its plan's Affected Files. A path this spec's
/// own plan holds, or its own commits in the window changed, stays this spec's, so its own
/// change is never left unread, and its plan, read among the others, holds none of what is
/// left. Doubt keeps a path: a
/// spec whose status does not read, or whose `spec.md` or plan cannot be read or leaves the
/// project, holds nothing (`BE-INPUT-004`).
fn held_elsewhere(
    project: &ProjectRepository,
    repo: &Path,
    layout: &paths::Paths,
    plan_affected: &[String],
    uncommitted: &BTreeSet<String>,
    window: &WindowClaims,
) -> Result<BTreeSet<String>> {
    let specs_root = layout.specs_root.as_str();
    let own_plan = PlanEntries::new(plan_affected);
    let candidates: Vec<&String> = uncommitted
        .iter()
        .filter(|path| !window.own.contains(*path) && !own_plan.names(path))
        .collect();
    if candidates.is_empty() {
        return Ok(BTreeSet::new());
    }
    let attributor = Attributor::new(project, repo, specs_root)?;
    let mut plans = Vec::new();
    for (_, directory) in attributor.specs() {
        let spec = format!("{specs_root}/{directory}/spec.md");
        if super::leaves_project(repo, &spec) {
            continue;
        }
        let status = std::fs::read_to_string(repo.join(&spec))
            .ok()
            .and_then(|content| frontmatter_status(&content, Path::new(&spec)));
        if matches!(status.as_deref(), Some("planned" | "in-progress"))
            && let Ok(plan) = attributor.plan_of(directory)
        {
            plans.push(plan);
        }
    }
    Ok(candidates
        .into_iter()
        .filter(|path| plans.iter().any(|plan| plan.names(path)))
        .cloned()
        .collect())
}

/// A review run as a committed record states it.
#[derive(Clone)]
struct RecordedRun {
    last_run: String,
    /// The run did not read its scope, or does not say it did: it recorded a skipped
    /// pass or a budget stop, or the gate holds its record until a review runs and it
    /// states no empty `unread`, or no `reviewed-against` naming a commit this
    /// repository holds. What it did not read stays in the next window, which then
    /// starts no later than an earlier run that did.
    stopped_early: bool,
    /// The run recorded a skipped pass or a budget stop: it is not a finished run, so the
    /// spec's next review is a first review again (spec 079, AC5 and AC6).
    cut_short: bool,
    /// The gate holds the record until a review runs, and its passes read their scope.
    held: Option<HeldRun>,
    /// The record's `unread`, empty when it states none.
    unread: Vec<String>,
    /// The fix-round loop was still open at this write.
    loop_open: bool,
}

/// A run whose record the gate holds until a review runs, its passes having read their
/// scope: the next window starts where they read up to, so the fixes its open loop or
/// an unwaived round left unread stay in it, and what it leaves open joins the scope
/// wherever that is (spec 079, AC5).
#[derive(Clone)]
pub(crate) struct HeldRun {
    /// The record's `reviewed-against`.
    pub(crate) against: Oid,
    /// The record's `open-findings`.
    pub(crate) open_findings: Vec<String>,
}

/// The review run the record at `git_path` in `tree` states: `None` when the
/// tree holds no record, or one that does not parse or names no run.
fn recorded_run(
    repository: &Repository,
    tree: &Tree<'_>,
    git_path: &str,
) -> Result<Option<RecordedRun>> {
    let Some(record) = record_at(repository, tree, git_path)? else {
        return Ok(None);
    };
    let gate_holds = holds_done_until_reviewed(&record);
    let Some(last_run) = record.last_run else {
        return Ok(None);
    };
    // A `reviewed-against` naming no commit here, as after a rebase, says nothing
    // of where the passes read up to, and a window cannot start at it.
    let against = record
        .reviewed_against
        .as_deref()
        .and_then(|sha| Oid::from_str(sha).ok())
        .filter(|oid| repository.find_commit(*oid).is_ok());
    let read_its_scope = record.unread.as_ref().is_some_and(Vec::is_empty);
    let unread = record.unread.unwrap_or_default();
    let held = match against {
        Some(against) if gate_holds && read_its_scope => Some(HeldRun {
            against,
            open_findings: record.open_findings,
        }),
        _ => None,
    };
    let cut_short = record.budget_stop == Some(true) || !record.skipped_passes.is_empty();
    Ok(Some(RecordedRun {
        last_run,
        stopped_early: (gate_holds && held.is_none()) || cut_short,
        cut_short,
        held,
        unread,
        loop_open: record.fix_rounds_open == Some(true),
    }))
}

/// Hold each path in scope whoever changed it, unless it is gone or leaves the project,
/// which leaves nothing to read.
fn hold_in_scope<'a>(
    paths: impl Iterator<Item = &'a String>,
    repo: &Path,
    scope: &mut BTreeSet<String>,
    excluded: &mut BTreeSet<String>,
) {
    // A path that leaves the project, by a `..`, an absolute form or a link,
    // is not probed: it stays where it was (`BE-INPUT-004`).
    for path in paths.filter(|path| still_on_disk(repo, path)) {
        excluded.remove(path);
        scope.insert(path.clone());
    }
}

/// Hold in scope each entry a review left unread, wherever the window starts: it joins
/// the scope of the next review that runs and owes no review of its own, as a changed
/// contract does (spec 079, AC30). A path joins as [`hold_in_scope`] holds one, so one
/// gone from disk does not, a directory's `dir/` entry among them, and a plan entry
/// that is a glob as the entry it is, since a glob names no path on disk.
fn join_unread(
    unread: &[String],
    plan_affected: &[String],
    repo: &Path,
    (scope, excluded): (&mut BTreeSet<String>, &mut BTreeSet<String>),
) {
    hold_in_scope(unread.iter(), repo, scope, excluded);
    for entry in unread.iter().filter(|entry| {
        plan_affected.contains(*entry) && is_glob(entry) && !super::leaves_project(repo, entry)
    }) {
        excluded.remove(entry);
        scope.insert(entry.clone());
    }
}

/// Each contract the record's digest says changed, read wherever the window starts, so a
/// review owed for code reads the contracts that changed beside it. A changed contract
/// owes no review of its own (spec 081); it only joins the scope of one that runs.
fn contracts_against_digest(
    record: Option<&ReviewBlock>,
    repo: &Path,
    rel_dir: &str,
) -> Vec<String> {
    match record.map(|record| review_freshness(repo, rel_dir, Some(record))) {
        Some(RecordFreshness::Stale { paths, .. }) => paths,
        _ => Vec::new(),
    }
}

/// The record at `git_path` in `tree`: none when the tree holds no record, or one that
/// does not parse.
pub(crate) fn record_at(
    repository: &Repository,
    tree: &Tree<'_>,
    git_path: &str,
) -> Result<Option<ReviewBlock>> {
    let Some(found) = feature_file_in_tree(repository, tree, git_path) else {
        return Ok(None);
    };
    let Some(text) = blob_text(repository, tree, &found)? else {
        return Ok(None);
    };
    let Ok((frontmatter, _)) = split_frontmatter(&text, Path::new(&found)) else {
        return Ok(None);
    };
    Ok(serde_norway::from_str::<ReviewBlock>(frontmatter).ok())
}

/// What a review run reads, for a caller weighing a stored finding that did not fire:
/// a file the run never opened says nothing about whether it still would (spec 079).
pub(crate) enum RunScope {
    /// The entries the run's scope holds. Each is the path it is, and only those the
    /// plan's Affected Files gave it are also the patterns they may be, a plan's pattern
    /// among them on a first review: a changed path holding `*`, `?` or `{` names itself
    /// and no other file, which [`PlanEntries`], parsing every entry it is given as a
    /// possible pattern, would not keep (QUAL-DELEG-001).
    Known {
        /// Every scope entry, matched as the text it is.
        read: BTreeSet<String>,
        /// The scope's entries that are plan entries, matched as [`PlanEntries`] does.
        plan: PlanEntries,
    },
    /// The window could not be resolved, so nothing is known to have been read.
    Unreadable,
}

impl RunScope {
    /// The scope of a run over `feature`'s window, or its `--since` when it took one,
    /// and with no feature the project's review of the code no spec claims (spec 084).
    pub(crate) fn resolve(feature: Option<&str>, since: Option<&str>, repo: &Path) -> Self {
        let Some(feature) = feature else {
            return match check_unreviewed_code::project_scope(repo, since) {
                Ok(Ok(scope)) => Self::of(scope.scope, &[]),
                // A window that cannot be placed leaves nothing known to be read.
                Ok(Err(_)) | Err(_) => Self::Unreadable,
            };
        };
        let args = ComputeReviewScopeArgs {
            feature: feature.to_string(),
            since: since.map(str::to_string),
        };
        compute(&args, repo).map_or(Self::Unreadable, |scope| {
            Self::of(scope.scope, &scope.plan_affected)
        })
    }

    /// The scope a run resolved: its `entries`, of which those `plan_affected` lists
    /// are also the plan entries they may be, so a caller holding a resolved scope tests
    /// the scope it counts with no second derivation (spec 086).
    pub(crate) fn of(entries: impl IntoIterator<Item = String>, plan_affected: &[String]) -> Self {
        let read: BTreeSet<String> = entries.into_iter().collect();
        let planned: Vec<String> = read
            .iter()
            .filter(|entry| plan_affected.contains(entry))
            .cloned()
            .collect();
        Self::Known {
            plan: PlanEntries::new(&planned),
            read,
        }
    }

    /// Whether the run's scope holds `path`: a scope entry, or a file the plan names.
    /// A scope that could not be resolved holds nothing.
    pub(crate) fn holds(&self, path: &str) -> bool {
        match self {
            Self::Unreadable => false,
            Self::Known { read, plan } => read.contains(path) || plan.names(path),
        }
    }

    /// Why this run says nothing about a finding at `path`, when it says nothing. A
    /// file gone from disk has nothing left to fire on, so its finding is over whatever
    /// the scope holds.
    pub(crate) fn why_unread(&self, path: &str, repo: &Path) -> Option<String> {
        match self {
            Self::Unreadable => Some("this run's scope could not be read".to_string()),
            Self::Known { .. } => (!self.holds(path) && still_on_disk(repo, path))
                .then(|| format!("this run did not read `{path}`")),
        }
    }
}

/// Whether `path`, from the project root, names something on disk, a link that stays
/// inside the project counting as itself, its target there or not: a stored entry on such
/// a file says nothing about its finding while the file is there, and its finding is over
/// once it is gone. [`RunScope::why_unread`]
/// and `prune-review` share it, so a prune drops what an unrestricted review would (spec
/// 086, AC4). The path is drawn from a record's committed text, so one that leaves the
/// project, by a `..`, an absolute form or a link, is never probed and reads as gone, the
/// missing subject 022's plan §Path arguments names (`BE-INPUT-004`), as [`hold_in_scope`]
/// keeps one out of the scope.
pub(crate) fn still_on_disk(repo: &Path, path: &str) -> bool {
    !super::leaves_project(repo, path) && repo.join(path).symlink_metadata().is_ok()
}

/// The `last-run` a pre-057 `spec.md` states in its `review:` frontmatter block,
/// which `relocate-audit-records` moves into `review.md`.
fn run_in_spec_block(
    repository: &Repository,
    tree: &Tree<'_>,
    spec_git_path: &str,
) -> Result<Option<String>> {
    let Some(path) = feature_file_in_tree(repository, tree, spec_git_path) else {
        return Ok(None);
    };
    let Some(text) = blob_text(repository, tree, &path)? else {
        return Ok(None);
    };
    let Ok((frontmatter, _)) = split_frontmatter(&text, Path::new(spec_git_path)) else {
        return Ok(None);
    };
    let Ok(value) = serde_norway::from_str::<serde_norway::Value>(frontmatter) else {
        return Ok(None);
    };
    Ok(value
        .get("review")
        .and_then(|block| block.get("last-run"))
        .and_then(serde_norway::Value::as_str)
        .map(str::to_string))
}

/// Where a review run ended, as [`last_review_commit`] finds it.
pub(crate) enum ReviewEnd {
    /// The commit finishing a run whose record the gate does not hold, which also holds
    /// that run's fixes, already re-read by its fix rounds, with its record's `unread`.
    Finished { commit: String, unread: Vec<String> },
    /// A run whose record the gate holds and whose passes read their scope.
    Held(HeldRun),
}

/// What [`last_review_commit`] found: where the newest run that read its scope
/// ended, and whether it passed over a run that did not.
pub(crate) struct LastReview {
    pub(crate) end: Option<ReviewEnd>,
    /// A run newer than `end`, or every run when `end` is `None`, stopped early.
    pub(crate) passed_over: bool,
}

/// The review runs the records in a walk's trees state, each record parsed once: the
/// record's blob is the same in nearly every commit, and the walk reads all of history.
struct RecordedRuns<'a> {
    repository: &'a Repository,
    git_path: &'a str,
    by_blob: HashMap<Oid, Option<RecordedRun>>,
}

impl RecordedRuns<'_> {
    /// [`recorded_run`] for the record in `tree`.
    fn at(&mut self, tree: &Tree<'_>) -> Result<Option<RecordedRun>> {
        let Some((_, blob)) = feature_entry_in_tree(self.repository, tree, self.git_path) else {
            return Ok(None);
        };
        if let Some(run) = self.by_blob.get(&blob) {
            return Ok(run.clone());
        }
        let run = recorded_run(self.repository, tree, self.git_path)?;
        self.by_blob.insert(blob, run.clone());
        Ok(run)
    }
}

/// Where the newest review run the record at `record_rel` states ended, as the
/// commit `at` and its history hold it, a run that did not stop early: the
/// commit finishing it, or, when the gate holds its record, the `reviewed-against`
/// its passes read up to. All of history is walked, so a run from before the spec's
/// last reopen counts as one since it does (spec 084, AC7). The record is a
/// spec's, whose `spec.md` is at `spec_git_path`, or the project's, which has none
/// and reads the same way (spec 084, AC6).
///
/// A commit finishes a run when no parent's record already holds that run with its
/// loop closed: a run's two writes share one `last-run`, and the fixes committed
/// between them are the ones its fix rounds re-read. Every parent, since a merge
/// carrying the record in finishes nothing, or what was committed after the run on
/// that branch would leave the window unread. A commit that only moves a run's record
/// out of `spec.md`'s frontmatter finishes nothing either, or an adopter's upgrade
/// would leave what was committed before it unread.
///
/// # Errors
///
/// [`PrimitiveError::ShallowHistory`] when a shallow clone's history stops at a commit
/// already holding a run and no later commit ends one, so the run's end may lie
/// before the cut; and any libgit2 failure.
pub(crate) fn last_review_commit(
    project: &ProjectRepository,
    at: &Commit<'_>,
    record_rel: &str,
    spec_git_path: Option<&str>,
) -> Result<LastReview> {
    let none = |passed_over| LastReview {
        end: None,
        passed_over,
    };
    let repository = &project.repository;
    let git_path = project.to_git(record_rel);
    // A record reverted away leaves no earlier review, whatever history once held. One
    // whose `last-run` a fold's invalidation nulled still stands: its window keeps its
    // start, and what the fold brought joins by its own rule.
    if feature_file_in_tree(repository, &at.tree()?, &git_path).is_none() {
        return Ok(none(false));
    }
    let commits = history_of(repository, at.id())?;
    let shallow = repository.is_shallow();
    let mut runs = RecordedRuns {
        repository,
        git_path: &git_path,
        by_blob: HashMap::new(),
    };
    // A record restored by a revert or a checkout carries a run an older commit already
    // finished, and what lay between has no standing: the window starts at that run.
    let mut restored: Option<String> = None;
    let mut passed_over = false;
    for (index, oid) in commits.iter().enumerate() {
        let commit = repository.find_commit(*oid)?;
        let Some(run) = runs.at(&commit.tree()?)? else {
            continue;
        };
        if shallow && commit.parent_count() == 0 {
            return Err(PrimitiveError::ShallowHistory {
                spec: spec_git_path.unwrap_or(&git_path).to_string(),
            });
        }
        if run.stopped_early {
            passed_over = true;
            continue;
        }
        if restored
            .as_ref()
            .is_some_and(|stamp| *stamp != run.last_run)
        {
            continue;
        }
        let mut finishes_a_run = true;
        for parent in commit.parents() {
            let tree = parent.tree()?;
            let holds_it = runs
                .at(&tree)?
                .is_some_and(|prior| prior.last_run == run.last_run && !prior.loop_open);
            // Read only when the record does not already answer: it parses the
            // parent's whole `spec.md`, at every commit a run stands in.
            let moved_from_spec = !holds_it
                && match spec_git_path {
                    Some(spec) => {
                        run_in_spec_block(repository, &tree, spec)?.as_ref() == Some(&run.last_run)
                    }
                    None => false,
                };
            if holds_it || moved_from_spec {
                finishes_a_run = false;
                break;
            }
        }
        if !finishes_a_run {
            continue;
        }
        let mut finished_earlier = false;
        for older in &commits[index + 1..] {
            let tree = repository.find_commit(*older)?.tree()?;
            if runs
                .at(&tree)?
                .is_some_and(|prior| prior.last_run == run.last_run && !prior.loop_open)
            {
                finished_earlier = true;
                break;
            }
        }
        if !finished_earlier {
            let end = match run.held {
                Some(held) => ReviewEnd::Held(held),
                None => ReviewEnd::Finished {
                    commit: commit.id().to_string(),
                    unread: run.unread,
                },
            };
            return Ok(LastReview {
                end: Some(end),
                passed_over,
            });
        }
        restored = Some(run.last_run);
    }
    Ok(none(passed_over))
}

/// What the commits in a window leave one spec's review.
#[derive(Default)]
struct WindowClaims {
    /// Paths a commit gave this spec.
    own: BTreeSet<String>,
    /// Paths a commit left to other specs, or, when no spec claims the commit, to
    /// the project record's review (spec 084, AC6).
    others: BTreeSet<String>,
    /// Paths a staging spec folded into this one below `done` brought, wherever
    /// the window starts, since no review has read them: each some bringing
    /// commit's own tree's rule did not leave out.
    folded_in: BTreeSet<String>,
    /// Paths a fold brought that every bringing commit's rule left out.
    folded_left_out: LeftOut,
    /// The walk's commit counts; `None` when no window was walked.
    commits: Option<WindowCommits>,
    /// Paths of `own` some giving commit's rule did not leave out: code or an artifact.
    kept: BTreeSet<String>,
    /// Paths of `own` a giving commit's rule left out (spec 081, AC15 and AC16).
    left_out: LeftOut,
    /// Paths a commit or a fold gave this spec that its review owes and cannot read
    /// (spec 083, AC31; [`Share::unreadable`]).
    unreadable: BTreeSet<PathBytes>,
    /// Those a fold brought, named wherever the window starts ([`Brought::unreadable`]).
    folded_unreadable: BTreeSet<PathBytes>,
    /// The uncommitted paths whose names are not UTF-8 in no other spec's directory,
    /// which no commit attributes ([`window_and_uncommitted`]).
    uncommitted_unreadable: BTreeSet<PathBytes>,
}

/// Walk `base..HEAD` and give each commit's paths to this spec or to the others, as
/// [`SpecShare`] divides them, each path this spec is given judged by the giving
/// commit's own tree's rule (spec 081). A feature directory
/// [`parse_feature_dir`] does not recognize can be claimed by no commit, so
/// nothing is left to another spec and every changed path stays in scope.
fn attribute_window(
    project: &ProjectRepository,
    repo: &Path,
    (specs_root, feature): (&str, &str),
    (base, plan_affected): (&str, &[String]),
    rules: &CommitRules<'_>,
) -> Result<WindowClaims> {
    let mut window = WindowClaims::default();
    let repository = &project.repository;
    let mut walk = repository.revwalk()?;
    walk.push_head()?;
    walk.hide(Oid::from_str(base)?)?;
    let attributor = Attributor::new(project, repo, specs_root)?;
    let commits: Vec<(Oid, CommitClaims)> = walk
        .map(|oid| -> Result<(Oid, CommitClaims)> {
            let oid = oid?;
            Ok((oid, attributor.claims(&repository.find_commit(oid)?)?))
        })
        .collect::<Result<_>>()?;
    // Counted before the spec is placed, so a window the walk could attribute to no
    // spec still says what it held.
    window.commits = Some(WindowCommits::of(&commits));
    let Some(form) = parse_feature_dir(feature) else {
        return Ok(window);
    };
    let own_plan = PlanEntries::new(plan_affected);
    let mut share = SpecShare::new(&attributor, &form, feature, &own_plan);
    let fold = FoldTest {
        project,
        specs_root,
        attributor: &attributor,
        target: &form,
    };
    let mut folded = fold.uncommitted()?;

    for (oid, claims) in commits {
        let commit = repository.find_commit(oid)?;
        folded.extend(fold.committed(&commit, &claims.paths)?);
        let Share {
            own,
            others,
            unreadable,
        } = share.split(claims)?;
        window.unreadable.extend(unreadable);
        if !own.is_empty() {
            let rule = rules.of(&commit.tree()?)?;
            for path in &own {
                if !window.left_out.leaves_out(&rule, path, specs_root) {
                    window.kept.insert(path.clone());
                }
            }
        }
        window.own.extend(own);
        window.others.extend(others);
    }
    let head = repository.head()?.peel_to_commit()?.id();
    let on_disk = |path: &str| still_on_disk(repo, path);
    let brought = fold.brought(head, &on_disk, &folded, rules)?;
    window.folded_in = brought.kept;
    window.folded_left_out = brought.left_out;
    window.folded_unreadable = brought.unreadable;
    Ok(window)
}

/// Whether a spec was folded into one target below `done`, and what that brought.
/// `done` says the staging spec's own review read its code, so a fold from there
/// brings nothing a review has not read, and its commits stay any other spec's. A
/// fold from below it does, and a target reopened by the fold starts its window
/// after them, so no claim on a commit in the window could reach them (spec 051's
/// AC24, spec 079's AC6). A spec whose frontmatter does not parse declares no target.
pub(crate) struct FoldTest<'a> {
    pub(crate) project: &'a ProjectRepository,
    pub(crate) specs_root: &'a str,
    /// Lists the specs still there: on disk for a review, in a commit's tree for
    /// `check-unreviewed-code`.
    pub(crate) attributor: &'a Attributor<'a>,
    pub(crate) target: &'a FeatureForm,
}

impl FoldTest<'_> {
    /// Each spec `commit` removed, read at its parent, that this target received.
    pub(crate) fn committed(&self, commit: &Commit<'_>, paths: &[String]) -> Result<Vec<String>> {
        let mut folded = Vec::new();
        for path in paths {
            let Some(directory) = path
                .strip_prefix(self.specs_root)
                .and_then(|rest| rest.strip_prefix('/'))
                .and_then(|rest| rest.strip_suffix("/spec.md"))
            else {
                continue;
            };
            let git_path = self.project.to_git(path);
            // By its number, since a rename is no removal: the spec is still there.
            if feature_file_in_tree(&self.project.repository, &commit.tree()?, &git_path).is_some()
            {
                continue;
            }
            let parent = commit.parent(0)?.tree()?;
            if self.was_folded(&parent, directory)? {
                folded.push(directory.to_string());
            }
        }
        Ok(folded)
    }

    /// Whether `commit` removed a branch-scoped spec its first parent held, which
    /// [`Self::committed`] can only then call a fold: a caller walking many
    /// commits skips the diff of one that did not.
    pub(crate) fn may_have_folded(&self, commit: &Commit<'_>) -> Result<bool> {
        let repository = &self.project.repository;
        let root = self.project.to_git(self.specs_root);
        let Ok(parent) = commit.parent(0) else {
            return Ok(false);
        };
        let Some(before) = spec_root_listing(repository, &parent.tree()?, &root) else {
            return Ok(false);
        };
        let own = spec_root_listing(repository, &commit.tree()?, &root);
        if own.as_ref().is_some_and(|own| own.id == before.id) {
            return Ok(false);
        }
        Ok(before.features.iter().any(|(form, _, _)| {
            matches!(form, FeatureForm::BranchScoped { .. })
                && !own
                    .as_ref()
                    .is_some_and(|own| own.features.iter().any(|(held, _, _)| held == form))
        }))
    }

    /// Each spec `HEAD` holds and the disk does not, a fold not yet committed. A run
    /// reading it now commits its record with the fold, which then lies at or before
    /// the next window's start.
    fn uncommitted(&self) -> Result<Vec<String>> {
        let repository = &self.project.repository;
        let head = repository.head()?.peel_to_commit()?.tree()?;
        let Ok(root) = head.get_path(Path::new(&self.project.to_git(self.specs_root))) else {
            return Ok(Vec::new());
        };
        let Ok(specs) = root.to_object(repository)?.into_tree() else {
            return Ok(Vec::new());
        };
        let mut folded = Vec::new();
        for directory in specs
            .iter()
            .filter_map(|entry| entry.name().ok().map(str::to_string))
        {
            if self.was_folded(&head, &directory)? {
                folded.push(directory);
            }
        }
        Ok(folded)
    }

    /// Whether `directory`, as `tree` holds it, is a branch-scoped spec below `done`
    /// declaring this target, with no spec of its number left on disk. A number
    /// still there is a rename, not a retirement.
    fn was_folded(&self, tree: &Tree<'_>, directory: &str) -> Result<bool> {
        let Some(staging @ FeatureForm::BranchScoped { .. }) = parse_feature_dir(directory) else {
            return Ok(false);
        };
        if self.attributor.directory_of(&staging).is_some() {
            return Ok(false);
        }
        let git_path = self
            .project
            .to_git(&format!("{}/{directory}/spec.md", self.specs_root));
        let Some(text) = blob_text(&self.project.repository, tree, &git_path)? else {
            return Ok(false);
        };
        let Ok((frontmatter, _)) = split_frontmatter(&text, Path::new(&git_path)) else {
            return Ok(false);
        };
        let Ok(declared) = serde_norway::from_str::<Frontmatter>(frontmatter) else {
            return Ok(false);
        };
        let names_target = declared
            .folds_into
            .as_deref()
            .and_then(parse_feature_dir)
            .is_some_and(|form| form == *self.target);
        Ok(names_target && declared.status != "done")
    }

    /// The paths of every commit each spec in `folded` claimed, by touching its
    /// directory, from all of `tip`'s history, and of every other
    /// commit there, each path the spec's plan alone gave it, as the commit's own
    /// tree held the plans, or the commit's tag naming the spec gave it (spec 083,
    /// AC18, AC19 and AC28), since a project review run
    /// while the spec held such a path left it out. Each path is outside the spec
    /// root, which is the artifacts' text, and still there by `holds`, the disk for
    /// a review, since it reads a file, and a commit's tree for a caller reading the
    /// commit alone. A path a commit several specs claimed comes whole, the safe side
    /// of a rule that reads plans a retired spec no longer has. Each path is judged
    /// by the commit's own tree's rule (spec 081, AC15 and AC16), as a review's window
    /// judges a commit's paths, so a later pin, unpin or entry reclassifies none: one
    /// some bringing commit held as code or an artifact is kept, and one every bringing
    /// commit left out is in `left_out`. The commits come with them: those that brought
    /// a path their rule held as code.
    pub(crate) fn brought(
        &self,
        tip: Oid,
        holds: &dyn Fn(&str) -> bool,
        folded: &[String],
        rules: &CommitRules<'_>,
    ) -> Result<Brought> {
        let mut brought = Brought::default();
        let staging: Vec<FeatureForm> = folded
            .iter()
            .filter_map(|directory| parse_feature_dir(directory))
            .collect();
        if staging.is_empty() {
            return Ok(brought);
        }
        let repository = &self.project.repository;
        if repository.is_shallow() {
            return Err(PrimitiveError::ShallowHistory {
                spec: folded.join(", "),
            });
        }
        let specs_prefix = format!("{}/", self.specs_root);
        let mut walk = repository.revwalk()?;
        walk.push(tip)?;
        for oid in walk {
            let commit = repository.find_commit(oid?)?;
            let mut belongs = false;
            for form in &staging {
                belongs = belongs || self.attributor.belongs_to(&commit, form)?;
            }
            let mut paths: Vec<String> = Vec::new();
            if belongs {
                let claims = self.attributor.claims(&commit)?;
                brought.unreadable.extend(
                    claims
                        .undecodable
                        .into_iter()
                        .filter(|path| !path.is_under(&specs_prefix)),
                );
                paths = claims.paths;
            } else {
                // The diff is read only for a commit that may give a staging spec a
                // path by its plan or its tag (spec 083, AC18 and AC28).
                let may_claim = self.attributor.may_claim(&commit)?;
                let mut gives = false;
                for form in &staging {
                    gives = gives || self.attributor.may_give(&commit, &may_claim, form)?;
                }
                if gives {
                    let claims = self.attributor.claims(&commit)?;
                    brought.unreadable.extend(
                        claims
                            .undecodable
                            .iter()
                            .filter(|path| {
                                !path.is_under(&specs_prefix)
                                    && staging.iter().any(|form| {
                                        claims.gives_undecodable(form, path, self.specs_root)
                                    })
                            })
                            .cloned(),
                    );
                    paths = claims
                        .paths
                        .iter()
                        .filter(|path| {
                            staging
                                .iter()
                                .any(|form| claims.gives_path(form, path, self.specs_root))
                        })
                        .cloned()
                        .collect();
                }
            }
            paths.retain(|path| !path.starts_with(&specs_prefix) && holds(path));
            if paths.is_empty() {
                continue;
            }
            let bringing = rules.of(&commit.tree()?)?;
            for path in paths {
                match bringing.classify(&path, self.specs_root) {
                    PathClass::Installed | PathClass::Exempt(_) => {
                        brought
                            .left_out
                            .leaves_out(&bringing, &path, self.specs_root);
                    }
                    PathClass::Artifact => {
                        brought.kept.insert(path);
                    }
                    PathClass::Code => {
                        brought.commits.insert(commit.id());
                        brought.kept.insert(path);
                    }
                }
            }
        }
        let kept = &brought.kept;
        brought.left_out.retain(|path| !kept.contains(path));
        Ok(brought)
    }
}

/// What a fold brought its target ([`FoldTest::brought`]).
#[derive(Default)]
pub(crate) struct Brought {
    /// Each path some bringing commit's own tree's rule held as code or an artifact.
    pub(crate) kept: BTreeSet<String>,
    /// Each path every bringing commit's rule left out.
    pub(crate) left_out: LeftOut,
    /// The commits that brought a path their rule held as code.
    pub(crate) commits: BTreeSet<Oid>,
    /// Each path whose name is not UTF-8 a bringing commit gave a staging spec,
    /// outside the spec root, which the target owes and cannot read (spec 083,
    /// AC31): named whether or not it is still on disk, since nothing probes it.
    pub(crate) unreadable: BTreeSet<PathBytes>,
}

/// A plan's `Affected Files` entries, as a test of whether one names a path. An
/// entry may be a literal path, a directory ending in `/`, or a pattern with
/// `*`, `?`, `**` or `{a, b}`, as the corpus's plans write them. Every entry it
/// is given is read as a possible pattern, so give it a plan's entries alone: a
/// path a diff reports is the path it is ([`RunScope`], QUAL-DELEG-001).
#[derive(Clone)]
pub(crate) struct PlanEntries {
    literal: BTreeSet<String>,
    patterns: Vec<Regex>,
}

impl PlanEntries {
    pub(crate) fn new(entries: &[String]) -> Self {
        let mut literal = BTreeSet::new();
        let mut patterns = Vec::new();
        for entry in entries {
            match entry_pattern(entry) {
                Some(pattern) => patterns.push(pattern),
                None => {
                    literal.insert(entry.clone());
                }
            }
        }
        Self { literal, patterns }
    }

    pub(crate) fn names(&self, path: &str) -> bool {
        self.literal.contains(path) || self.patterns.iter().any(|pattern| pattern.is_match(path))
    }
}

/// Whether a plan entry is a glob, naming files by `*`, `?` or `{`, rather than a path.
fn is_glob(entry: &str) -> bool {
    entry.contains(['*', '?', '{'])
}

/// The regular expression an entry stands for: `None` for a literal path, and
/// for a pattern too malformed to compile, such as an unclosed `{`, which is
/// then matched only as the text it is. `derive-routing-candidates`' path-claim
/// source reads a plan's claims through it too, so both agree on what a plan's
/// entry names.
pub(crate) fn entry_pattern(entry: &str) -> Option<Regex> {
    checked_entry_pattern(entry).ok().flatten()
}

/// As [`entry_pattern`], for an entry a configuration declares, where a pattern
/// that does not compile is malformed rather than literal text: `Ok(None)` for a
/// literal path, `Ok(Some)` for a pattern, and the compile error for one that
/// does not compile, which a `[[review.exempt-paths]]` entry halts on (spec 081,
/// AC16).
pub(crate) fn checked_entry_pattern(
    entry: &str,
) -> std::result::Result<Option<Regex>, regex::Error> {
    if !entry.ends_with('/') && !is_glob(entry) {
        return Ok(None);
    }
    let mut pattern = String::from("^");
    let mut chars = entry.chars().peekable();
    let mut depth = 0_usize;
    while let Some(c) = chars.next() {
        match c {
            '*' if chars.peek() == Some(&'*') => {
                chars.next();
                pattern.push_str(".*");
            }
            '*' => pattern.push_str("[^/]*"),
            '?' => pattern.push_str("[^/]"),
            '{' => {
                depth += 1;
                pattern.push_str("(?:");
            }
            '}' if depth > 0 => {
                depth -= 1;
                pattern.push(')');
            }
            ',' if depth > 0 => pattern.push('|'),
            ' ' if depth > 0 => {}
            other => pattern.push_str(&regex::escape(&other.to_string())),
        }
    }
    if entry.ends_with('/') {
        pattern.push_str(".*");
    }
    pattern.push('$');
    Regex::new(&pattern).map(Some)
}

/// Whether the spec's move into `in-progress` is still uncommitted: `spec.md`
/// on disk reads `in-progress` and the spec at `HEAD` does not — `done`,
/// `planned`, any other status, or no spec at all — and no reopening is open at
/// `HEAD`, since a return from a trip through `draft` starts nothing new.
///
/// Keyed on the on-disk status being `in-progress`, not on the two statuses
/// differing: an uncommitted `in-progress -> done` flip also differs, and
/// moving that review's base to `HEAD` would drop the committed work from its
/// window. An on-disk spec whose status cannot be read is no evidence of an
/// uncommitted transition, so the base resolves from history; the diff to the
/// working tree keeps the change in scope either way, so the cost is a wider
/// window, never a missed change.
///
/// # Errors
///
/// [`PrimitiveError::Git`] when `HEAD`'s copy of the spec cannot be read —
/// an unborn `HEAD` among them.
pub(crate) fn transition_is_uncommitted(
    project: &ProjectRepository,
    specs_root: &str,
    feature: &str,
    feature_dir: &Path,
) -> Result<bool> {
    let on_disk = feature_dir.join("spec.md");
    let disk_status = std::fs::read_to_string(&on_disk)
        .ok()
        .and_then(|content| frontmatter_status(&content, &on_disk));
    if disk_status.as_deref() != Some("in-progress") {
        return Ok(false);
    }
    let rel = format!("{specs_root}/{feature}/spec.md");
    let head_status = project
        .read_at_head(&rel)?
        .and_then(|content| frontmatter_status(&content, Path::new(&rel)));
    if head_status.as_deref() == Some("in-progress") {
        return Ok(false);
    }
    // Back from a trip through `draft`, the reopening's start is already in history.
    Ok(!reopening_is_open(
        &project.repository,
        &project.to_git(&rel),
    )?)
}

/// The first parent of the status-transition commit `sha`, or `sha` itself
/// when it has no parent.
///
/// A root transition commit has nothing earlier to diff from, so it stays as
/// it resolves today rather than erroring — an unusual history is not a defect
/// to halt a review on.
///
/// Deliberately applied here rather than inside `find_in_progress_commit`:
/// `check-stuck` shares that lookup and counts `tasks.md` commits *since* the
/// transition, where the transition commit itself is correctly the origin. A
/// shared helper returning different commits to its callers would be the
/// drift this placement keeps out.
pub(crate) fn transition_parent(repository: &Repository, sha: &str) -> Result<String> {
    let commit = repository.find_commit(Oid::from_str(sha)?)?;
    Ok(match commit.parent(0) {
        Ok(parent) => parent.id().to_string(),
        Err(_) => sha.to_string(),
    })
}

/// Diff `base_sha` to the working tree: the sorted set of changed file paths
/// inside the project, named from the project root as the plan names them.
/// Committed, staged and unstaged changes and untracked files all count, and
/// ignored files do not. A change outside the project directory is another
/// project's work and is left out.
///
/// The working tree, because that is what the review reads. A `..HEAD` diff
/// left out every uncommitted change, which in the pipeline's natural order —
/// review before the one commit at the end — is the whole change.
fn diff_since(project: &ProjectRepository, base_sha: &str) -> Result<ChangedPaths> {
    let repo = &project.repository;
    let base_tree = repo.find_commit(Oid::from_str(base_sha)?)?.tree()?;

    // One diff, base tree → index → working tree, so committed, staged and
    // unstaged changes arrive together; untracked files surface too, as
    // `diff-cross-spec` takes them.
    let mut opts = project_diff_options(project);
    opts.include_untracked(true).recurse_untracked_dirs(true);
    let diff = repo.diff_tree_to_workdir_with_index(Some(&base_tree), Some(&mut opts))?;
    project_paths(project, &diff)
}

/// [`diff_since`] the window's start, the paths that are UTF-8 apart from those that are
/// not, both empty when there is no window.
///
/// # Errors
///
/// As [`diff_since`].
fn changed_since(project: &ProjectRepository, base: &str) -> Result<(Vec<String>, Vec<PathBytes>)> {
    if base.is_empty() {
        return Ok(Default::default());
    }
    let ChangedPaths {
        decoded,
        undecodable,
    } = diff_since(project, base)?;
    Ok((decoded, undecodable))
}

/// Diff options bounded to the project directory, so a project in a
/// subdirectory does not walk its neighbours' trees. Literal, because that
/// path may hold `*`, `?` or `[`, which as a glob would match no file and
/// report no change (QUAL-CLAIM-001). Shared with `brief-re-read`'s
/// tree-to-tree diff and `commit_attribution`'s per-commit diff, so all three
/// bound a project alike.
pub(crate) fn project_diff_options(project: &ProjectRepository) -> DiffOptions {
    let mut opts = DiffOptions::new();
    let project_dir = project.to_git("");
    let project_dir = project_dir.trim_end_matches('/');
    if !project_dir.is_empty() {
        opts.pathspec(project_dir).disable_pathspec_match(true);
    }
    opts
}

/// Every path `diff` changes inside the project, named from the project root
/// and sorted, those that are not UTF-8 apart and by their bytes (spec 083,
/// AC31): a lossy spelling would name another file or a spec of its number. Each
/// is read by its bytes, placed in the project as one that is UTF-8 is. A change
/// outside the project directory is another project's work and is left out.
pub(crate) fn project_paths(
    project: &ProjectRepository,
    diff: &git2::Diff<'_>,
) -> Result<ChangedPaths> {
    let mut decoded: BTreeSet<String> = BTreeSet::new();
    let mut undecodable: BTreeSet<PathBytes> = BTreeSet::new();
    diff.foreach(
        &mut |delta, _| {
            let path = delta
                .new_file()
                .path_bytes()
                .or_else(|| delta.old_file().path_bytes());
            if let Some(inside) = path.and_then(|path| project.to_project_bytes(path)) {
                match std::str::from_utf8(inside) {
                    Ok(text) => {
                        decoded.insert(text.to_string());
                    }
                    Err(_) => {
                        undecodable.insert(PathBytes::new(inside));
                    }
                }
            }
            true
        },
        None,
        None,
        None,
    )?;
    Ok(ChangedPaths {
        decoded: decoded.into_iter().collect(),
        undecodable: undecodable.into_iter().collect(),
    })
}

/// Parse a feature's `plan.md` `## Affected Files` section into a list of file
/// paths, using the shared canonical-table parser (`parse_affected_files`) so
/// `compute-review-scope` and the writeCode plan reader agree on one format.
/// Returns an empty list when `plan.md` is absent or has no such section.
///
/// # Errors
///
/// Returns [`PrimitiveError::Io`] when `plan.md` exists but cannot be read:
/// the same empty list there would read as a plan naming no files, and the
/// review scope would shrink to the diff without saying why (QUAL-CLAIM-001).
pub(crate) fn read_plan_affected(feature_dir: &Path) -> Result<Vec<String>> {
    let path = feature_dir.join("plan.md");
    match std::fs::read_to_string(&path) {
        Ok(content) => Ok(parse_affected_files(&content)),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(source) => Err(PrimitiveError::Io { path, source }),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::primitives::git_fixture::{self, write};
    use git2::Repository;
    use std::fs;

    /// Stage everything and commit; returns the new commit's sha.
    fn commit_all(repo: &Repository, message: &str) -> String {
        git_fixture::commit_all(repo, message).to_string()
    }

    fn spec(status: &str) -> String {
        format!("---\nstatus: {status}\ndependencies: []\n---\n\n# X\n")
    }

    fn args(feature: &str, since: Option<&str>) -> ComputeReviewScopeArgs {
        ComputeReviewScopeArgs {
            feature: feature.to_string(),
            since: since.map(str::to_string),
        }
    }

    /// A repo where 001-x goes planned → in-progress, then two source files
    /// are added after the transition. Returns (tempdir, in-progress sha).
    fn repo_with_progress() -> (tempfile::TempDir, String) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let spec_path = tmp.path().join("specs/001-x/spec.md");
        write(&spec_path, &spec("planned"));
        commit_all(&repo, "feat: plan");
        write(&spec_path, &spec("in-progress"));
        let sha = commit_all(&repo, "chore: begin");
        write(&tmp.path().join("src/a.rs"), "fn a() {}\n");
        write(&tmp.path().join("src/b.rs"), "fn b() {}\n");
        // The commit is 001-x's by its directory: it touches that directory (spec 083, AC20).
        write(
            &tmp.path().join("specs/001-x/tasks.md"),
            "- [x] implement\n",
        );
        commit_all(&repo, "feat(001): implement");
        (tmp, sha)
    }

    /// A `plan.md` that exists but cannot be read is an error, not a plan
    /// naming no files: the empty list would shrink the scope to the diff
    /// without saying why (QUAL-CLAIM-001). An absent plan stays empty.
    #[test]
    fn an_unreadable_plan_is_an_error_not_an_empty_plan() {
        let (tmp, _) = repo_with_progress();
        assert!(compute(&args("001-x", None), tmp.path()).is_ok());
        fs::write(
            tmp.path().join("specs/001-x/plan.md"),
            b"\xff\xfe not UTF-8",
        )
        .unwrap();
        let err = compute(&args("001-x", None), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::Io { .. }), "{err:?}");
    }

    #[test]
    fn diff_base_is_the_transition_commits_parent_and_scope_lists_modified_files() {
        let (tmp, sha) = repo_with_progress();
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        // The base is the parent of the transition, so the transition commit
        // is inside the window rather than excluded from it.
        let parent = Repository::discover(tmp.path())
            .unwrap()
            .find_commit(Oid::from_str(&sha).unwrap())
            .unwrap()
            .parent(0)
            .unwrap()
            .id()
            .to_string();
        assert_eq!(result.diff_base, parent);
        assert!(result.modified_since.contains(&"src/a.rs".to_string()));
        assert!(result.modified_since.contains(&"src/b.rs".to_string()));
        // Widening by the transition commit adds only its status-line change.
        assert!(
            result
                .modified_since
                .contains(&"specs/001-x/spec.md".to_string()),
            "{:?}",
            result.modified_since
        );
    }

    /// The 017/020 shape: `/ductus:amend`'s back-edge flip committed together
    /// with the work it authorises. A base *at* that commit excludes the work,
    /// so the review examines nothing and still reports clean.
    #[test]
    fn work_committed_with_the_back_edge_flip_is_inside_the_window() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let spec_path = tmp.path().join("specs/001-x/spec.md");
        write(&spec_path, &spec("done"));
        write(&tmp.path().join("src/old.rs"), "fn old() {}\n");
        commit_all(&repo, "feat: ship it");

        // One commit: the reopen and the deliverable together.
        write(&spec_path, &spec("in-progress"));
        write(&tmp.path().join("src/new.rs"), "fn new() {}\n");
        commit_all(&repo, "fix: reopen and implement");

        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert!(
            result.modified_since.contains(&"src/new.rs".to_string()),
            "the reviewed deliverable fell outside the window: {:?}",
            result.modified_since
        );
        assert!(
            result.scope.contains(&"src/new.rs".to_string()),
            "{:?}",
            result.scope
        );
    }

    /// A transition commit with no parent has nothing earlier to diff from.
    #[test]
    fn a_root_transition_commit_falls_back_to_itself() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        let sha = commit_all(&repo, "feat: root");
        write(&tmp.path().join("src/a.rs"), "fn a() {}\n");
        commit_all(&repo, "feat: more");

        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.diff_base, sha, "root commit should be its own base");
    }

    #[test]
    fn since_override_replaces_the_derived_base() {
        let (tmp, _sha) = repo_with_progress();
        // Override to HEAD → no files modified since HEAD.
        let result = compute(&args("001-x", Some("HEAD")), tmp.path()).unwrap();
        let head = Repository::discover(tmp.path())
            .unwrap()
            .head()
            .unwrap()
            .peel_to_commit()
            .unwrap()
            .id()
            .to_string();
        assert_eq!(result.diff_base, head);
        assert_eq!(result.modified_since, [] as [String; 0]);
    }

    /// `head` is the commit the scope's committed part was resolved against,
    /// `HEAD` when the call ran, never the base: a review records it as
    /// `reviewed-against`, which `write-review` guards (066 scenario
    /// `a-commit-after-the-scope-was-resolved-refuses-the-write`).
    #[test]
    fn head_is_the_commit_the_scope_was_resolved_against_not_the_base() {
        let (tmp, _sha) = repo_with_progress();
        let head = head_sha(&Repository::discover(tmp.path()).unwrap());
        let result = run(&args("001-x", None), tmp.path()).unwrap();
        assert_ne!(result.diff_base, head, "the fixture's base is not its HEAD");
        assert_eq!(result.head, head);
        // Uncommitted work is in the scope and does not move the head.
        write(&tmp.path().join("src/c.rs"), "fn c() {}\n");
        let result = run(&args("001-x", None), tmp.path()).unwrap();
        assert!(
            result
                .scope
                .as_ref()
                .is_some_and(|scope| scope.contains(&"src/c.rs".to_string())),
            "{result:?}"
        );
        assert_eq!(result.head, head);
    }

    #[test]
    fn since_is_used_verbatim_with_no_parent_walk() {
        // An operator naming a commit means that commit. Passing the
        // transition sha explicitly must resolve to it, not to its parent.
        let (tmp, sha) = repo_with_progress();
        let result = compute(&args("001-x", Some(&sha)), tmp.path()).unwrap();
        assert_eq!(result.diff_base, sha);
    }

    #[test]
    fn scope_unions_plan_affected_with_modified_since() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let spec_path = tmp.path().join("specs/001-x/spec.md");
        write(&spec_path, &spec("planned"));
        commit_all(&repo, "feat: plan");
        write(&spec_path, &spec("in-progress"));
        commit_all(&repo, "chore: begin");
        // Only one file modified since; plan lists three.
        write(&tmp.path().join("src/only.rs"), "fn only() {}\n");
        write(
            &tmp.path().join("specs/001-x/plan.md"),
            "# Plan\n\n## Affected Files\n\n\
             | File | Action | Purpose |\n\
             | --- | --- | --- |\n\
             | `src/one.rs` | Edit | one |\n\
             | `src/two.rs` | Edit | the second |\n\
             | `src/three.rs` | Edit | three |\n",
        );
        commit_all(&repo, "feat: implement");
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(
            result.plan_affected,
            vec!["src/one.rs", "src/two.rs", "src/three.rs"]
        );
        // The regression this guards: plan_affected (3) outnumbers
        // modified_since (2: only.rs + plan.md), so the old larger-of rule
        // returned the plan set alone and `src/only.rs` — the only source file
        // the work actually touched — was never reviewed.
        assert!(
            result.scope.contains(&"src/only.rs".to_string()),
            "the file the work touched must be in scope, not dropped for being \
             in the smaller set: {:?}",
            result.scope
        );
        for f in &result.plan_affected {
            assert!(result.scope.contains(f), "plan-affected {f} missing");
        }
        for f in &result.modified_since {
            assert!(result.scope.contains(f), "modified-since {f} missing");
        }
        // Union, deduplicated and sorted.
        let mut expected: Vec<String> = result
            .plan_affected
            .iter()
            .chain(result.modified_since.iter())
            .cloned()
            .collect();
        expected.sort();
        expected.dedup();
        assert_eq!(result.scope, expected);
    }

    /// No window, and a first review still reads what the spec's commits changed (spec
    /// 086, AC6).
    #[test]
    fn no_in_progress_and_no_since_yields_an_empty_window() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("planned"));
        commit_all(&repo, "feat: plan");
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.diff_base, "");
        assert_eq!(result.base_source, BaseSource::None);
        assert_eq!(result.modified_since, [] as [String; 0]);
        assert_eq!(result.scope, ["specs/001-x/spec.md"]);
    }

    /// A project need not sit at its repository's root. History names its
    /// spec by the path from the work tree, so reading it by the path from the
    /// project root found no transition and returned an empty base and scope.
    /// The files modified since are reported from the project root, as the
    /// plan names them; a change outside the project is not its work.
    #[test]
    fn a_project_in_a_repository_subdirectory_resolves_its_base() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let (repo, project) = git_fixture::subdirectory_project(tmp.path());
        let spec_path = project.join("specs/001-x/spec.md");
        write(&spec_path, &spec("planned"));
        git_fixture::commit_all(&repo, "feat: plan");
        write(&spec_path, &spec("in-progress"));
        let sha = git_fixture::commit_all(&repo, "chore: begin");
        write(&project.join("src/a.rs"), "fn a() {}\n");
        write(&tmp.path().join("other/x.rs"), "fn x() {}\n");
        git_fixture::commit_all(&repo, "feat: implement");

        let result = compute(&args("001-x", None), &project).unwrap();
        let parent = repo
            .find_commit(sha)
            .unwrap()
            .parent(0)
            .unwrap()
            .id()
            .to_string();
        assert_eq!(result.diff_base, parent);
        assert_eq!(
            result.modified_since,
            vec!["specs/001-x/spec.md".to_string(), "src/a.rs".to_string()]
        );
    }

    /// A repo where 001-x went planned → in-progress with `src/old.rs`
    /// committed before the transition, so nothing has touched it since the
    /// base. Returns (tempdir, repository, the transition's parent).
    fn repo_in_progress_with_an_untouched_file() -> (tempfile::TempDir, Repository, String) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let spec_path = tmp.path().join("specs/001-x/spec.md");
        write(&spec_path, &spec("planned"));
        write(&tmp.path().join("src/old.rs"), "fn old() {}\n");
        write(&tmp.path().join(".gitignore"), "target/\n");
        let parent = commit_all(&repo, "feat: plan");
        write(&spec_path, &spec("in-progress"));
        commit_all(&repo, "chore: begin");
        (tmp, repo, parent)
    }

    /// A plan cell naming two paths puts both in `plan-affected`. A file
    /// deleted since the base, in a commit or only on disk, stays in
    /// `modified-since`, is named in `deleted` and leaves `scope`, even when
    /// the plan names it; a file deleted and recreated is present, so in
    /// scope (066 scenario
    /// `review-scope-reads-every-cell-path-and-sets-deleted-files-apart`).
    #[test]
    fn a_two_path_cell_and_a_deleted_file_resolve_as_the_scenario_says() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let spec_path = tmp.path().join("specs/001-x/spec.md");
        write(&spec_path, &spec("planned"));
        write(
            &tmp.path().join("specs/001-x/plan.md"),
            "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n\
             | `src/gone.rs` / `src/kept.rs` | Edit |\n",
        );
        for name in ["gone", "unstaged", "back", "kept"] {
            write(&tmp.path().join(format!("src/{name}.rs")), "fn f() {}\n");
        }
        commit_all(&repo, "feat: plan");
        write(&spec_path, &spec("in-progress"));
        commit_all(&repo, "chore: begin");

        fs::remove_file(tmp.path().join("src/gone.rs")).unwrap();
        let mut index = repo.index().unwrap();
        index.remove_path(Path::new("src/gone.rs")).unwrap();
        index.write().unwrap();
        fs::remove_file(tmp.path().join("src/back.rs")).unwrap();
        commit_all(&repo, "fix: drop gone and back");
        write(&tmp.path().join("src/back.rs"), "fn back() {}\n");
        fs::remove_file(tmp.path().join("src/unstaged.rs")).unwrap();

        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.plan_affected, ["src/gone.rs", "src/kept.rs"]);
        assert_eq!(result.deleted, ["src/gone.rs", "src/unstaged.rs"]);
        for path in &result.deleted {
            assert!(result.modified_since.contains(path), "{path}");
            assert!(!result.scope.contains(path), "{path} in scope");
        }
        for path in ["src/back.rs", "src/kept.rs"] {
            assert!(result.scope.contains(&path.to_string()), "{path}");
        }
    }

    /// A path under a directory the review cannot search is present, not deleted:
    /// the working tree answers permission denied, not not-found, so it stays in
    /// `scope` and out of `deleted`. A path whose parent became a file cannot exist,
    /// so it is deleted.
    #[cfg(unix)]
    #[test]
    fn an_unreadable_path_is_not_deleted() {
        use std::os::unix::fs::PermissionsExt;
        let (tmp, _repo, _parent) = repo_in_progress_with_an_untouched_file();
        let locked = tmp.path().join("src");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        // A test that cannot make its subject must fail, never pass unrun.
        let unsearchable = fs::symlink_metadata(locked.join("old.rs")).is_err();
        let result = compute(&args("001-x", None), tmp.path());
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(
            unsearchable,
            "permissions do not bind (running as root?): no path can be made unreadable"
        );
        let result = result.unwrap();
        assert!(
            result.modified_since.contains(&"src/old.rs".to_string()),
            "{:?}",
            result.modified_since
        );
        assert!(
            result.scope.contains(&"src/old.rs".to_string()),
            "{result:?}"
        );
        assert!(result.deleted.is_empty(), "{:?}", result.deleted);
    }

    /// A path under a directory since replaced by a committed link to a directory
    /// outside the project is deleted, never probed through the link: it stays out
    /// of `scope` though the outside directory holds a file of that name
    /// (BE-INPUT-004).
    #[cfg(unix)]
    #[test]
    fn a_path_through_a_link_leaving_the_project_is_deleted() {
        let (tmp, repo, _parent) = repo_in_progress_with_an_untouched_file();
        let outside = tempfile::tempdir().unwrap();
        write(&outside.path().join("old.rs"), "fn outside() {}\n");
        fs::remove_dir_all(tmp.path().join("src")).unwrap();
        std::os::unix::fs::symlink(outside.path(), tmp.path().join("src")).unwrap();
        commit_all(&repo, "feat: src becomes a link");
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert!(
            result.modified_since.contains(&"src/old.rs".to_string()),
            "{:?}",
            result.modified_since
        );
        assert!(
            result.deleted.contains(&"src/old.rs".to_string()),
            "{:?}",
            result.deleted
        );
        assert!(
            !result.scope.contains(&"src/old.rs".to_string()),
            "{:?}",
            result.scope
        );
        assert!(
            result.deleted.contains(&"src".to_string()),
            "the link entry: {:?}",
            result.deleted
        );
        assert!(
            !result.scope.contains(&"src".to_string()),
            "{:?}",
            result.scope
        );
    }

    /// A path a fold brings under a directory since replaced by a committed link to
    /// elsewhere is not read through the link, though the outside directory holds a
    /// file of that name (BE-INPUT-004).
    #[cfg(unix)]
    #[test]
    fn a_fold_brings_no_path_through_a_link_leaving_the_project() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        remove_staging(&tmp, true);
        let outside = tempfile::tempdir().unwrap();
        write(&outside.path().join("s.rs"), "fn outside() {}\n");
        fs::remove_dir_all(tmp.path().join("src")).unwrap();
        std::os::unix::fs::symlink(outside.path(), tmp.path().join("src")).unwrap();
        commit_all(&repo, "fold(1234.1): into 001-x");

        let scope = x(&tmp);
        assert!(!has(&scope, "src/s.rs"), "{:?}", scope.scope);
    }

    /// A path whose parent directory is now a file can no longer exist, so it is
    /// deleted, though the working tree answers not-a-directory.
    #[cfg(unix)]
    #[test]
    fn a_path_under_a_file_is_deleted() {
        let (tmp, _repo, _parent) = repo_in_progress_with_an_untouched_file();
        fs::remove_dir_all(tmp.path().join("src")).unwrap();
        write(&tmp.path().join("src"), "not a directory\n");
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.deleted, ["src/old.rs"]);
        assert!(!result.scope.contains(&"src/old.rs".to_string()));
    }

    fn head_sha(repo: &Repository) -> String {
        repo.head()
            .unwrap()
            .peel_to_commit()
            .unwrap()
            .id()
            .to_string()
    }

    /// The review reads the working tree, so an edit nobody has committed is
    /// part of what it must read. A `..HEAD` diff left it out.
    #[test]
    fn an_unstaged_edit_is_in_scope() {
        let (tmp, _repo, parent) = repo_in_progress_with_an_untouched_file();
        write(&tmp.path().join("src/old.rs"), "fn old() { edited(); }\n");
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.diff_base, parent);
        assert!(
            result.scope.contains(&"src/old.rs".to_string()),
            "{:?}",
            result.scope
        );
    }

    #[test]
    fn a_staged_edit_is_in_scope() {
        let (tmp, repo, _) = repo_in_progress_with_an_untouched_file();
        write(&tmp.path().join("src/old.rs"), "fn old() { staged(); }\n");
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("src/old.rs")).unwrap();
        index.write().unwrap();
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert!(
            result.modified_since.contains(&"src/old.rs".to_string()),
            "{:?}",
            result.modified_since
        );
    }

    #[test]
    fn an_untracked_file_is_in_scope_and_an_ignored_one_is_not() {
        let (tmp, _repo, _) = repo_in_progress_with_an_untouched_file();
        write(&tmp.path().join("tests/new_test.rs"), "#[test] fn t() {}\n");
        write(&tmp.path().join("target/debug/out.o"), "build output\n");
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert!(
            result
                .modified_since
                .contains(&"tests/new_test.rs".to_string()),
            "{:?}",
            result.modified_since
        );
        assert!(
            !result.scope.iter().any(|f| f.starts_with("target/")),
            "an ignored file entered the scope: {:?}",
            result.scope
        );
    }

    /// `--since=HEAD` used to name an empty window however much work sat
    /// uncommitted on top of it.
    #[test]
    fn since_head_yields_exactly_the_uncommitted_work() {
        let (tmp, repo, _) = repo_in_progress_with_an_untouched_file();
        write(&tmp.path().join("src/old.rs"), "fn old() { edited(); }\n");
        write(&tmp.path().join("src/new.rs"), "fn new() {}\n");
        let result = compute(&args("001-x", Some("HEAD")), tmp.path()).unwrap();
        assert_eq!(result.diff_base, head_sha(&repo));
        assert_eq!(result.modified_since, vec!["src/new.rs", "src/old.rs"]);
    }

    /// The reported shape: a `done` spec reopened by `/ductus:amend` and
    /// worked on, nothing committed. History's newest transition is the
    /// spec's first, so the base reached back to it and the window spanned
    /// every file since; the uncommitted transition starts the window at
    /// `HEAD` instead.
    #[test]
    fn an_uncommitted_reopen_puts_the_base_at_head() {
        let (tmp, repo, _) = repo_in_progress_with_an_untouched_file();
        write(&tmp.path().join("src/first_window.rs"), "fn w() {}\n");
        commit_all(&repo, "feat: implement");
        let spec_path = tmp.path().join("specs/001-x/spec.md");
        write(&spec_path, &spec("done"));
        commit_all(&repo, "chore: done");

        write(&spec_path, &spec("in-progress"));
        write(&tmp.path().join("src/old.rs"), "fn old() { fixed(); }\n");
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.diff_base, head_sha(&repo));
        assert_eq!(result.base_source, BaseSource::UncommittedTransition);
        assert_eq!(
            result.modified_since,
            vec!["specs/001-x/spec.md", "src/old.rs"],
            "the window is the reopen's work, not every file since the first transition"
        );
    }

    /// `/ductus:implement` starting a `planned` spec, nothing committed yet.
    /// History holds no transition, so the base was empty and the scope the
    /// plan's alone.
    #[test]
    fn an_uncommitted_start_puts_the_base_at_head() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let spec_path = tmp.path().join("specs/001-x/spec.md");
        write(&spec_path, &spec("planned"));
        commit_all(&repo, "feat: plan");

        write(&spec_path, &spec("in-progress"));
        write(&tmp.path().join("src/a.rs"), "fn a() {}\n");
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.diff_base, head_sha(&repo));
        assert_eq!(
            result.modified_since,
            vec!["specs/001-x/spec.md", "src/a.rs"]
        );
    }

    /// An uncommitted `in-progress → done` flip differs from `HEAD` too, but
    /// it opens no window: the base stays the committed transition's parent,
    /// so the committed work stays in the window.
    #[test]
    fn an_uncommitted_completion_leaves_the_base_alone() {
        let (tmp, repo, parent) = repo_in_progress_with_an_untouched_file();
        write(&tmp.path().join("src/a.rs"), "fn a() {}\n");
        commit_all(&repo, "feat: implement");
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.diff_base, parent);
        assert!(
            result.modified_since.contains(&"src/a.rs".to_string()),
            "{:?}",
            result.modified_since
        );
    }

    /// The working-tree diff is bounded to the project: an untracked file
    /// beside it is another project's work.
    #[test]
    fn untracked_files_outside_a_subdirectory_project_are_left_out() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let (repo, project) = git_fixture::subdirectory_project(tmp.path());
        let spec_path = project.join("specs/001-x/spec.md");
        write(&spec_path, &spec("planned"));
        git_fixture::commit_all(&repo, "feat: plan");
        write(&spec_path, &spec("in-progress"));
        git_fixture::commit_all(&repo, "chore: begin");

        write(&project.join("src/inside.rs"), "fn i() {}\n");
        write(&tmp.path().join("other/outside.rs"), "fn o() {}\n");
        let result = compute(&args("001-x", None), &project).unwrap();
        assert_eq!(
            result.modified_since,
            vec!["specs/001-x/spec.md", "src/inside.rs"]
        );
    }

    /// A project whose path from the work tree holds a glob character. As a
    /// glob the diff's pathspec matches no file, so the window would read as
    /// empty with the work on disk (QUAL-CLAIM-001); it is literal. The test
    /// above cannot tell the two apart, because `proj` matches either way.
    #[test]
    fn a_project_path_with_a_glob_character_is_matched_literally() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let project = tmp.path().join("app[v2]");
        let spec_path = project.join("specs/001-x/spec.md");
        write(&spec_path, &spec("planned"));
        write(&project.join("src/old.rs"), "fn old() {}\n");
        commit_all(&repo, "feat: plan");
        write(&spec_path, &spec("in-progress"));
        commit_all(&repo, "chore: begin");

        write(&project.join("src/old.rs"), "fn old() { edited(); }\n");
        write(&project.join("src/new.rs"), "fn new() {}\n");
        let result = compute(&args("001-x", None), &project).unwrap();
        assert_eq!(
            result.modified_since,
            vec!["specs/001-x/spec.md", "src/new.rs", "src/old.rs"]
        );
    }

    #[test]
    fn missing_feature_is_operational_error() {
        let tmp = tempfile::tempdir().unwrap();
        Repository::init(tmp.path()).unwrap();
        let err = compute(&args("999-nope", None), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::FeatureNotFound { .. }));
    }

    #[test]
    fn plan_absent_falls_back_to_modified_since() {
        let (tmp, _sha) = repo_with_progress();
        // No plan.md written → plan_affected empty → scope = modified_since.
        let result = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.plan_affected, [] as [String; 0]);
        assert_eq!(result.scope, result.modified_since);
        assert_ne!(result.scope, [] as [String; 0]);
    }

    fn read_size(tmp: &tempfile::TempDir, bytes: u64) {
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            format!("[artifacts]\nread-size-bytes = {bytes}\n"),
        )
        .unwrap();
    }

    /// A result that fits is inline, with its counts. Past `[artifacts]
    /// read-size-bytes`, every list moves whole to the file the result names,
    /// none of them inline, and the counts still say how many; the list file
    /// joins no later scope (066 scenario `scope-results-have-a-bounded-size`).
    #[test]
    fn a_result_past_the_read_size_names_a_file_holding_every_list() {
        let (tmp, _, _) = repo_in_progress_with_an_untouched_file();
        fs::remove_file(tmp.path().join("src/old.rs")).unwrap();
        read_size(&tmp, 1_000_000);
        let whole = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(whole.deleted, ["src/old.rs"]);
        let inline = run(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(inline.form, ListsForm::Inline);
        assert_eq!(inline.scope.as_deref(), Some(whole.scope.as_slice()));
        assert_eq!(inline.scope_count, whole.scope.len());
        assert_eq!(inline.deleted.as_deref(), Some(whole.deleted.as_slice()));
        assert_eq!(inline.deleted_count, 1);
        assert_eq!(inline.lists_file, None);

        read_size(&tmp, 10);
        let bounded = run(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(bounded.form, ListsForm::File);
        assert_eq!(
            (
                &bounded.scope,
                &bounded.modified_since,
                &bounded.plan_affected,
                &bounded.deleted
            ),
            (&None, &None, &None, &None)
        );
        assert_eq!(bounded.excluded, None);
        assert_eq!(bounded.deleted_count, whole.deleted.len());
        assert_eq!(bounded.excluded_count, whole.excluded.len());
        assert_eq!(
            (
                bounded.scope_count,
                bounded.modified_since_count,
                bounded.plan_affected_count
            ),
            (
                whole.scope.len(),
                whole.modified_since.len(),
                whole.plan_affected.len()
            )
        );
        let file: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(tmp.path().join(bounded.lists_file.unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(file["diff-base"], serde_json::json!(whole.diff_base));
        assert_eq!(
            file["excluded"],
            serde_json::json!(whole.excluded.iter().collect::<Vec<_>>())
        );
        assert_eq!(file["scope"], serde_json::json!(whole.scope));
        assert_eq!(
            file["modified-since"],
            serde_json::json!(whole.modified_since)
        );
        assert_eq!(
            file["plan-affected"],
            serde_json::json!(whole.plan_affected)
        );
        assert_eq!(file["deleted"], serde_json::json!(whole.deleted));
        assert_eq!(compute(&args("001-x", None), tmp.path()).unwrap(), whole);
    }

    // -- spec 079: the window, the scope, `excluded` and `review-owed` -------

    /// Specs 001-x and 002-y, with 001-x in `in-progress` at a committed
    /// transition and 002-y in `in-progress` since the first commit. `plan_x` and
    /// `plan_y` are the entries each spec's `plan.md` starts with.
    fn two_specs(plan_x: &[&str], plan_y: &[&str]) -> (tempfile::TempDir, Repository, String) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let plan = |entries: &[&str]| {
            let rows: Vec<String> = entries
                .iter()
                .map(|entry| format!("| `{entry}` | Edit |"))
                .collect();
            format!(
                "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n{}\n",
                rows.join("\n")
            )
        };
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("planned"));
        write(&tmp.path().join("specs/001-x/plan.md"), &plan(plan_x));
        write(
            &tmp.path().join("specs/002-y/spec.md"),
            &spec("in-progress"),
        );
        write(&tmp.path().join("specs/002-y/plan.md"), &plan(plan_y));
        write(&tmp.path().join("src/old.rs"), "fn old() {}\n");
        let parent = commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): planned -> in-progress");
        (tmp, repo, parent)
    }

    fn record(extra: &str, last_run: &str) -> String {
        format!(
            "---\nspec: 001-x\nlast-run: {last_run}\nmust-violations: 0\nblocking: false\n{extra}---\n\n# Review\n"
        )
    }

    /// Commit a review record for 001-x; returns the commit.
    fn commit_record(tmp: &tempfile::TempDir, repo: &Repository, extra: &str, run: &str) -> String {
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(extra, run),
        );
        commit_all(repo, "review(001)")
    }

    fn change(tmp: &tempfile::TempDir, repo: &Repository, file: &str, subject: &str) -> String {
        write(&tmp.path().join(file), &format!("{subject}\n"));
        commit_all(repo, subject)
    }

    /// A commit of `file` that also appends a checked box to `specs/{dir}/tasks.md`,
    /// as `/ductus:implement` commits a task's code with its tick. The commit is
    /// `dir`'s by its directory whatever its subject says (spec 083, AC20); the
    /// box is added already checked, so it marks nothing and owes nothing.
    fn change_with_tick(
        tmp: &tempfile::TempDir,
        repo: &Repository,
        dir: &str,
        file: &str,
        subject: &str,
    ) -> String {
        write(&tmp.path().join(file), &format!("{subject}\n"));
        let tasks = tmp.path().join(format!("specs/{dir}/tasks.md"));
        let held = fs::read_to_string(&tasks).unwrap_or_default();
        write(&tasks, &format!("{held}- [x] {subject}\n"));
        commit_all(repo, subject)
    }

    fn x(tmp: &tempfile::TempDir) -> ReviewScope {
        compute(&args("001-x", None), tmp.path()).unwrap()
    }

    fn y(tmp: &tempfile::TempDir) -> ReviewScope {
        compute(&args("002-y", None), tmp.path()).unwrap()
    }

    fn has(scope: &ReviewScope, path: &str) -> bool {
        scope.scope.iter().any(|entry| entry == path)
    }

    #[test]
    fn with_no_earlier_review_the_window_starts_at_the_reopen_and_a_review_is_owed() {
        let (tmp, _repo, parent) = two_specs(&[], &[]);
        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::Reopen);
        assert!(scope.review_owed);
    }

    #[test]
    fn a_review_in_the_reopening_moves_the_start_to_its_commit() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/before.rs",
            "feat(001): before the review",
        );
        let review = commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/after.rs",
            "feat(001): after the review",
        );

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, review);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert_eq!(
            scope.modified_since,
            ["specs/001-x/tasks.md", "src/after.rs"]
        );
        assert_eq!(scope.scope, ["specs/001-x/tasks.md", "src/after.rs"]);
    }

    #[test]
    fn the_result_names_where_the_window_starts_and_whether_a_review_is_owed() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        let result = run(&args("001-x", None), tmp.path()).unwrap();
        let json = serde_json::to_value(&result).unwrap();
        assert_eq!(json["base-source"], "last-review");
        assert_eq!(json["review-owed"], false);
        assert_eq!(json["excluded-count"], 0);
    }

    /// 001-x reviewed, set `done`, and its code changed while `done` by a commit
    /// touching no other spec's directory. Returns the commit finishing the review.
    fn changed_while_done() -> (tempfile::TempDir, Repository, String) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): start");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/read.rs",
            "feat(001): before the review",
        );
        let review = commit_record(&tmp, &repo, DISPOSITIONS, "2026-10-01T00:00:00Z");
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        commit_all(&repo, "status(001): done");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/while_done.rs",
            "fix(001): while done",
        );
        (tmp, repo, review)
    }

    /// AC7 (spec 084): a reopen does not move the window past code committed while
    /// the spec was `done`, which no review read. The window starts where the last
    /// review ended, so the next review's scope holds that code and owes a review.
    #[test]
    fn a_reopen_keeps_the_code_committed_while_done_in_the_window() {
        let (tmp, repo, review) = changed_while_done();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): reopen");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/new.rs",
            "feat(001): after the reopen",
        );

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, review);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(has(&scope, "src/while_done.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/new.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "src/read.rs"), "{:?}", scope.scope);
        assert!(scope.owed_by.iter().any(|path| path == "src/while_done.rs"));
    }

    /// The same before the reopen is committed: `HEAD` is where the window starts
    /// only for a spec with no review to start from.
    #[test]
    fn an_uncommitted_reopen_keeps_the_code_committed_while_done_in_the_window() {
        let (tmp, _repo, review) = changed_while_done();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, review);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(has(&scope, "src/while_done.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "src/read.rs"), "{:?}", scope.scope);
    }

    /// And with no reopen at all: a `done` spec's window starts where its last review
    /// ended, so the code changed since owes its review.
    #[test]
    fn a_done_specs_window_starts_where_its_last_review_ended() {
        let (tmp, _repo, review) = changed_while_done();

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, review);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert_eq!(scope.owed_by, ["src/while_done.rs"]);
    }

    /// AC7 (spec 084): a `done` spec no review has recorded starts its window at the
    /// commit that set it `done`, so the code changed after it is in scope and the
    /// code before it, the commit's own included, is not.
    #[test]
    fn an_unreviewed_done_spec_starts_at_the_commit_that_set_it_done() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let spec_path = tmp.path().join("specs/001-x/spec.md");
        write(&spec_path, &spec("in-progress"));
        commit_all(&repo, "status(001): start");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/before.rs",
            "feat(001): before done",
        );
        write(&spec_path, &spec("done"));
        write(&tmp.path().join("src/with.rs"), "fn with() {}\n");
        let done = commit_all(&repo, "feat(001): done, with its last code");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "docs/note.md",
            "docs(001): still done",
        );
        change_with_tick(&tmp, &repo, "001-x", "src/after.rs", "fix(001): after done");

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, done);
        assert_eq!(scope.base_source, BaseSource::ReachedDone);
        assert_eq!(
            scope.modified_since,
            ["docs/note.md", "specs/001-x/tasks.md", "src/after.rs"]
        );
        assert!(scope.owed_by.iter().any(|path| path == "src/after.rs"));
    }

    /// The same for a spec added as `done`, which never was `in-progress`: its base
    /// was empty, so its code changed and no review was owed.
    #[test]
    fn an_unreviewed_spec_added_as_done_starts_at_the_commit_that_added_it() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("src/before.rs"), "fn before() {}\n");
        commit_all(&repo, "chore: seed");
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        write(&tmp.path().join("src/with.rs"), "fn with() {}\n");
        let added = commit_all(&repo, "spec(001): imported as done");
        change(&tmp, &repo, "src/after.rs", "fix(001): after it was added");

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, added);
        assert_eq!(scope.base_source, BaseSource::ReachedDone);
        assert_eq!(scope.modified_since, ["src/after.rs"]);
        assert!(scope.review_owed);
    }

    /// Added as `done` with a run that stopped early: there is no reopening to fall
    /// back to, so the window starts at the commit that added it.
    #[test]
    fn a_spec_added_as_done_whose_only_run_stopped_early_starts_where_it_was_added() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        let added = commit_all(&repo, "spec(001): imported as done");
        let stopped = format!("{DISPOSITIONS}budget-stop: true\n");
        commit_record(&tmp, &repo, &stopped, "2026-11-01T00:00:00Z");

        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base, scope.base_source),
            (added, BaseSource::ReachedDone)
        );
    }

    /// A `done` spec whose only run was passed over keeps the reopening's start, so
    /// what that run left unread stays in the window (spec 079, AC5).
    #[test]
    fn a_done_spec_whose_only_run_stopped_early_keeps_the_reopenings_start() {
        let (tmp, repo, parent) = two_specs(&[], &[]);
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): the code");
        let stopped = format!("{DISPOSITIONS}budget-stop: true\n");
        commit_record(&tmp, &repo, &stopped, "2026-11-01T00:00:00Z");
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        commit_all(&repo, "status(001): done");

        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base.as_str(), scope.base_source),
            (parent.as_str(), BaseSource::ReopenPastPartialReview)
        );
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
    }

    /// A review recorded in the same commit as the reopen ran before it, so
    /// the work committed with that reopen stays in the window.
    #[test]
    fn a_record_in_the_reopen_commit_starts_the_window_at_its_parent() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        let parent = commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(DISPOSITIONS, "2026-11-01T00:00:00Z"),
        );
        write(&tmp.path().join("src/fix.rs"), "fn fix() {}\n");
        commit_all(&repo, "fix(001): reopen with its work");

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(has(&scope, "src/fix.rs"));
    }

    /// A run that stopped early, by any of its three signs, leaves what it did
    /// not read in the next window and says it passed the run over, and a record
    /// that does not parse names no run at all.
    #[test]
    fn a_run_that_stopped_early_or_does_not_parse_does_not_move_the_start() {
        for (extra, source) in [
            (
                "skipped-passes: [quality]\n",
                BaseSource::ReopenPastPartialReview,
            ),
            ("budget-stop: true\n", BaseSource::ReopenPastPartialReview),
            (
                "fix-rounds-open: true\n",
                BaseSource::ReopenPastPartialReview,
            ),
            ("skipped-passes: {not: a list}\n", BaseSource::Reopen),
        ] {
            let (tmp, repo, parent) = two_specs(&[], &[]);
            let fields = format!("{DISPOSITIONS}{extra}");
            commit_record(&tmp, &repo, &fields, "2026-11-01T00:00:00Z");
            let scope = x(&tmp);
            assert_eq!(scope.diff_base, parent, "{extra}");
            assert_eq!(scope.base_source, source, "{extra}");
        }
    }

    /// A record the gate holds, with the code it read committed before it.
    fn reviewed_with(fields: &str) -> (ReviewScope, String) {
        let (tmp, repo, parent) = two_specs(&[], &[]);
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): the code");
        commit_record(&tmp, &repo, fields, "2026-11-01T00:00:00Z");
        (x(&tmp), parent)
    }

    /// Each of what the gate holds a record for, on a record that does not state its
    /// passes read their scope, leaves the file it read in the next run's scope, so
    /// that run reads it again. Moving the start here gave an empty scope, whose
    /// record says 0 findings over a MUST on an unchanged file.
    #[test]
    fn a_record_the_gate_holds_that_states_no_empty_unread_does_not_move_the_start() {
        for held in [
            "should-violations: 1\n",
            "not-re-read: 1\n",
            "not-re-read: 2\nround-waivers:\n  - {round: 1, reason: the owner chose, waived-by: o, waived-at: 2026-11-01T00:00:00Z}\n",
            "open-findings:\n  - src/a.rs\n",
        ] {
            let (scope, parent) = reviewed_with(&format!("{DISPOSITIONS}{held}"));
            assert_eq!(scope.diff_base, parent, "{held}");
            assert_eq!(
                scope.base_source,
                BaseSource::ReopenPastPartialReview,
                "{held}"
            );
            assert!(has(&scope, "src/a.rs"), "{held}: {:?}", scope.scope);
        }
        // A record with no dispositions map, and one counting a MUST.
        let (scope, parent) = reviewed_with("");
        assert_eq!(
            (scope.diff_base, scope.base_source),
            (parent, BaseSource::ReopenPastPartialReview)
        );
        // A record counting a MUST, and one blocking on a criterion not met, each
        // written whole, since `record` states `blocking: false` and a second
        // `blocking` key would not parse.
        for counts in [
            "must-violations: 1\nblocking: false\n",
            "must-violations: 0\nblocking: true\n",
        ] {
            let held = format!(
                "---\nspec: 001-x\nlast-run: 2026-11-01T00:00:00Z\n{counts}{DISPOSITIONS}---\n"
            );
            let (tmp, repo, parent) = two_specs(&[], &[]);
            change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): the code");
            write(&tmp.path().join("specs/001-x/review.md"), &held);
            commit_all(&repo, "review(001)");
            let scope = x(&tmp);
            assert_eq!(
                (scope.diff_base.as_str(), scope.base_source),
                (parent.as_str(), BaseSource::ReopenPastPartialReview),
                "{counts}"
            );
            assert!(has(&scope, "src/a.rs"), "{counts}: {:?}", scope.scope);
        }
    }

    /// A review record of 001-x stating `fields`, its passes having read the window up
    /// to `against`.
    fn record_against(against: &str, fields: &str) -> String {
        format!(
            "---\nspec: 001-x\nlast-run: 2026-11-01T00:00:00Z\nreviewed-against: {against}\nmust-violations: 0\n{fields}{DISPOSITIONS}---\n\n# Review\n"
        )
    }

    /// A reopening whose review, stating `fields`, read the window up to the returned
    /// `against`: `src/read.rs` and `src/finding.rs` before it, `src/fix.rs` committed
    /// with the record, and `src/task.rs` after it. Returns the reopen's base too.
    fn reviewed_against(fields: &str) -> (tempfile::TempDir, Repository, String, String) {
        let (tmp, repo, parent) = two_specs(&[], &[]);
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/read.rs",
            "feat(001): read cleanly",
        );
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/finding.rs",
            "feat(001): holds the finding",
        );
        let against = head_sha(&repo);
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&against, fields),
        );
        write(&tmp.path().join("src/fix.rs"), "fn fix() {}\n");
        commit_all(&repo, "review(001)");
        change_with_tick(&tmp, &repo, "001-x", "src/task.rs", "feat(001): task 1");
        (tmp, repo, parent, against)
    }

    const LEFT_OPEN: &str = "open-findings:\n  - src/finding.rs\n";

    /// The reopening an adopter reported on 0.64.0: its first review is held by the open
    /// mark, a SHOULD, a contract break deferred to its own task and a criterion not met,
    /// and task commits follow. Its passes read their scope, so the next window starts
    /// where they read up to: what they read cleanly leaves it, and what the record
    /// leaves open, the fixes committed with it and the task commits stay (spec 079, AC5).
    #[test]
    fn a_held_review_that_read_its_scope_starts_the_next_window_where_it_read_up_to() {
        let holds = format!(
            "should-violations: 1\ncontract-breaks: 1\nblocking: true\nfix-rounds-open: true\ncriteria-not-met:\n  - AC3\nunread: []\n{LEFT_OPEN}"
        );
        let (tmp, _repo, _, against) = reviewed_against(&holds);

        let json = serde_json::to_value(run(&args("001-x", None), tmp.path()).unwrap()).unwrap();
        assert_eq!(json["base-source"], "held-review");
        assert_eq!(json["diff-base"], against.as_str());
        let scope = x(&tmp);
        for kept in ["src/finding.rs", "src/fix.rs", "src/task.rs"] {
            assert!(has(&scope, kept), "{kept}: {:?}", scope.scope);
        }
        assert!(!has(&scope, "src/read.rs"), "{:?}", scope.scope);
        assert!(scope.review_owed);
    }

    /// Each hold alone, on a record whose passes read their scope, starts the next window
    /// at its `reviewed-against`: the fixes committed with the record and what came after
    /// stay, and the file a finding names stays only because the record lists it.
    #[test]
    fn each_hold_on_a_record_that_read_its_scope_starts_at_its_reviewed_against() {
        for holds in [
            "should-violations: 1\n".to_string(),
            LEFT_OPEN.to_string(),
            format!("contract-breaks: 1\n{LEFT_OPEN}"),
            "blocking: true\ncriteria-not-met:\n  - AC3\n".to_string(),
            "fix-rounds-open: true\n".to_string(),
            "not-re-read: 1\n".to_string(),
        ] {
            let (tmp, _repo, _, against) = reviewed_against(&format!("{holds}unread: []\n"));
            let scope = x(&tmp);
            assert_eq!(
                (scope.diff_base.as_str(), scope.base_source),
                (against.as_str(), BaseSource::HeldReview),
                "{holds}"
            );
            assert!(has(&scope, "src/fix.rs"), "{holds}: {:?}", scope.scope);
            assert!(has(&scope, "src/task.rs"), "{holds}: {:?}", scope.scope);
            assert!(!has(&scope, "src/read.rs"), "{holds}: {:?}", scope.scope);
            assert_eq!(
                has(&scope, "src/finding.rs"),
                holds.contains("open-findings"),
                "{holds}: {:?}",
                scope.scope
            );
        }
    }

    /// A held record that does not say its passes read their scope, or that stopped
    /// early, moves no start, and the result says a run was passed over.
    #[test]
    fn a_held_record_that_did_not_read_its_scope_leaves_the_window_at_the_reopen() {
        for fields in [
            format!("should-violations: 1\n{LEFT_OPEN}"),
            format!("should-violations: 1\nunread:\n  - src/read.rs\n{LEFT_OPEN}"),
            format!("should-violations: 1\nunread: []\nskipped-passes: [quality]\n{LEFT_OPEN}"),
            format!("should-violations: 1\nunread: []\nbudget-stop: true\n{LEFT_OPEN}"),
        ] {
            let (tmp, _repo, parent, _) = reviewed_against(&fields);
            let scope = x(&tmp);
            assert_eq!(
                (scope.diff_base.as_str(), scope.base_source),
                (parent.as_str(), BaseSource::ReopenPastPartialReview),
                "{fields}"
            );
            assert!(has(&scope, "src/read.rs"), "{fields}: {:?}", scope.scope);
        }
        // One with no `reviewed-against` cannot say where its passes read up to.
        let (tmp, repo, parent) = two_specs(&[], &[]);
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/read.rs",
            "feat(001): read cleanly",
        );
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(
                "",
                &format!("should-violations: 1\nunread: []\n{LEFT_OPEN}"),
            ),
        );
        commit_all(&repo, "review(001)");
        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base, scope.base_source),
            (parent, BaseSource::ReopenPastPartialReview)
        );
    }

    /// A later run passed over need not list what the held run it falls back to left
    /// open: that run's open findings join the scope too, and owe the review.
    #[test]
    fn a_held_start_keeps_what_its_record_leaves_open_past_a_later_partial_run() {
        let (tmp, repo, _, against) =
            reviewed_against(&format!("should-violations: 1\nunread: []\n{LEFT_OPEN}"));
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&head_sha(&repo), "skipped-passes: [quality]\nunread: []\n")
                .replace("2026-11-01", "2026-11-02"),
        );
        commit_all(&repo, "review(001)");
        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base.as_str(), scope.base_source),
            (against.as_str(), BaseSource::HeldReview)
        );
        assert!(has(&scope, "src/finding.rs"), "{:?}", scope.scope);
        assert!(scope.owed_by.iter().any(|path| path == "src/finding.rs"));
    }

    /// A held run whose passes read from before the reopen, as one run while the spec
    /// was `done` does, starts the window where they read up to, whatever reopened the
    /// spec since (spec 084, AC7).
    #[test]
    fn a_held_start_may_lie_before_the_reopen() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("planned"));
        let before = commit_all(&repo, "chore: before");
        write(&tmp.path().join("src/finding.rs"), "fn f() {}\n");
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): planned -> in-progress");
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(
                &before,
                &format!("should-violations: 1\nunread: []\n{LEFT_OPEN}"),
            ),
        );
        commit_all(&repo, "review(001)");
        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base.as_str(), scope.base_source),
            (before.as_str(), BaseSource::HeldReview)
        );
        assert!(has(&scope, "src/finding.rs"), "{:?}", scope.scope);
    }

    /// A held record whose `reviewed-against` names no commit this repository holds,
    /// as after a rebase, cannot say where its passes read up to: it is passed over.
    #[test]
    fn a_held_record_read_up_to_a_commit_that_is_gone_moves_no_start() {
        let (tmp, repo, parent) = two_specs(&[], &[]);
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/read.rs",
            "feat(001): read cleanly",
        );
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(
                "1111111111111111111111111111111111111111",
                &format!("should-violations: 1\nunread: []\n{LEFT_OPEN}"),
            ),
        );
        commit_all(&repo, "review(001)");
        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base.as_str(), scope.base_source),
            (parent.as_str(), BaseSource::ReopenPastPartialReview)
        );
        assert!(has(&scope, "src/read.rs"), "{:?}", scope.scope);
    }

    /// A clean record keeps the commit finishing it, `reviewed-against` or not, since
    /// that commit's fixes were re-read by the run's own rounds.
    #[test]
    fn a_clean_record_that_read_its_scope_keeps_the_commit_finishing_it() {
        let (tmp, repo, _, _) = reviewed_against("unread: []\n");
        let finished = repo
            .head()
            .unwrap()
            .peel_to_commit()
            .unwrap()
            .parent(0)
            .unwrap()
            .id()
            .to_string();
        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base, scope.base_source),
            (finished, BaseSource::LastReview)
        );
        assert_eq!(scope.scope, ["specs/001-x/tasks.md", "src/task.rs"]);
    }

    /// What a clean record left unread joins the next review's scope, though the window
    /// starts after it, and owes no review of its own (spec 079, AC30).
    #[test]
    fn what_a_clean_record_left_unread_joins_the_next_scope_and_owes_no_review() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change(
            &tmp,
            &repo,
            "src/read.rs",
            "feat(001): skipped by the passes",
        );
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&head_sha(&repo), "unread:\n  - src/read.rs\n"),
        );
        let finished = commit_all(&repo, "review(001)");
        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base.as_str(), scope.base_source),
            (finished.as_str(), BaseSource::LastReview)
        );
        assert_eq!(scope.scope, ["src/read.rs"]);
        assert!(scope.owed_by.is_empty(), "{:?}", scope.owed_by);
        assert!(!scope.review_owed);
    }

    /// What the record the window starts at left unread joins too, past a later run
    /// passed over that does not list it again.
    /// The commit changing it names no spec, since the passed-over run leaves the next
    /// review a first review, which reads each file a commit attributed to the spec
    /// changed and would owe this one by that alone.
    #[test]
    fn what_the_start_record_left_unread_joins_past_a_later_partial_run() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change(&tmp, &repo, "src/read.rs", "chore: skipped by the passes");
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&head_sha(&repo), "unread:\n  - src/read.rs\n"),
        );
        let finished = commit_all(&repo, "review(001)");
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&head_sha(&repo), "skipped-passes: [quality]\nunread: []\n")
                .replace("2026-11-01", "2026-11-02"),
        );
        commit_all(&repo, "review(001)");
        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base.as_str(), scope.base_source),
            (finished.as_str(), BaseSource::LastReview)
        );
        assert!(has(&scope, "src/read.rs"), "{:?}", scope.scope);
        assert!(!scope.owed_by.iter().any(|path| path == "src/read.rs"));
    }

    /// An unread entry gone from disk, or leaving the project, has nothing to read, a
    /// plan entry naming a plain path among them, and a plan entry that is a pattern
    /// joins as the entry it is, since a pattern is no path.
    #[test]
    fn an_unread_entry_gone_or_leaving_the_project_does_not_join_and_a_plan_entry_does() {
        let (tmp, repo, _) = two_specs(
            &["src/*.rs", "../outside/*.rs", "src/planned.rs", "src/gone/"],
            &[],
        );
        let unread = "unread:\n  - src/gone.rs\n  - src/../src/old.rs\n  - src/*.rs\n  - ../outside/*.rs\n  - src/planned.rs\n  - src/gone/\n";
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&head_sha(&repo), unread),
        );
        commit_all(&repo, "review(001)");
        let scope = x(&tmp);
        assert!(!has(&scope, "src/gone.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "src/../src/old.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/*.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "../outside/*.rs"), "{:?}", scope.scope);
        // A plan entry naming a plain path or a directory never created is gone too.
        assert!(!has(&scope, "src/planned.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "src/gone/"), "{:?}", scope.scope);
    }

    /// A record leaving `src/old.rs` open, the file committed before the window opens,
    /// so no window holds it and no later plan entry brings it back.
    fn left_open(extra: &str) -> (tempfile::TempDir, Repository, String) {
        let (tmp, repo, parent) = two_specs(&["src/old.rs"], &[]);
        change(&tmp, &repo, "src/a.rs", "feat(001): the code");
        let fields = format!("{DISPOSITIONS}open-findings:\n  - src/old.rs\n{extra}");
        commit_record(&tmp, &repo, &fields, "2026-11-01T00:00:00Z");
        (tmp, repo, parent)
    }

    /// A finding on a file the window left unchanged stays readable, or a clean re-run
    /// would clear it with the file unread: the scope drops a plan entry once a record
    /// names a run, and `--since=HEAD` has no window at all.
    #[test]
    fn what_the_record_leaves_open_joins_the_scope_wherever_the_window_starts() {
        let (tmp, _repo, parent) = left_open("");
        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert!(has(&scope, "src/old.rs"), "{:?}", scope.scope);
        let since_head = compute(&args("001-x", Some("HEAD")), tmp.path()).unwrap();
        assert_eq!(since_head.scope, ["src/old.rs"]);
    }

    /// With no transition there is no window, and the file is still read.
    #[test]
    fn what_the_record_leaves_open_joins_a_scope_with_no_transition() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("planned"));
        write(&tmp.path().join("src/old.rs"), "fn old() {}\n");
        commit_all(&repo, "feat: plan");
        let fields = format!("{DISPOSITIONS}open-findings:\n  - src/old.rs\n");
        commit_record(&tmp, &repo, &fields, "2026-11-01T00:00:00Z");
        let scope = x(&tmp);
        assert_eq!(scope.base_source, BaseSource::None);
        assert_eq!(scope.scope, ["src/old.rs"]);
    }

    /// A path another spec's commit alone changed leaves the scope, unless a finding
    /// names it: the finding is this spec's, whoever last touched the file.
    #[test]
    fn a_path_left_open_comes_back_from_excluded() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change(&tmp, &repo, "src/theirs.rs", "feat(002): theirs");
        assert!(x(&tmp).excluded.contains("src/theirs.rs"));
        let fields = format!("{DISPOSITIONS}open-findings:\n  - src/theirs.rs\n");
        commit_record(&tmp, &repo, &fields, "2026-11-01T00:00:00Z");
        let scope = x(&tmp);
        assert!(has(&scope, "src/theirs.rs"), "{:?}", scope.scope);
        assert!(!scope.excluded.contains("src/theirs.rs"));
    }

    /// A file gone has nothing to read, and a named path leaving the project is not
    /// followed, though it resolves to a file that exists.
    #[test]
    fn a_path_left_open_that_is_gone_or_leaves_the_project_is_not_read() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let fields =
            format!("{DISPOSITIONS}open-findings:\n  - src/gone.rs\n  - src/../src/old.rs\n");
        commit_record(&tmp, &repo, &fields, "2026-11-01T00:00:00Z");
        let scope = x(&tmp);
        assert!(!has(&scope, "src/gone.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "src/../src/old.rs"), "{:?}", scope.scope);
    }

    /// The record at `HEAD` decides, so a run's own uncommitted write does not change
    /// the scope between its two writes, and `check-review-gate` can name what it left
    /// open even when the path lies in another spec's directory.
    #[test]
    fn a_path_left_open_comes_from_head_and_is_named_as_owing_a_review() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let theirs = "specs/002-y/plan.md";
        let fields = format!("{DISPOSITIONS}open-findings:\n  - src/old.rs\n  - {theirs}\n");
        commit_record(&tmp, &repo, &fields, "2026-11-01T00:00:00Z");
        let scope = x(&tmp);
        assert!(scope.review_owed);
        assert!(scope.owed_by.iter().any(|path| path == theirs));

        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(DISPOSITIONS, "2026-11-02T00:00:00Z"),
        );
        let scope = x(&tmp);
        assert!(has(&scope, "src/old.rs"), "{:?}", scope.scope);
        assert!(scope.review_owed, "clears once the record is committed");
    }

    /// The other direction: what the gate stopped holding moves the start again, a
    /// round waived with its reason among them, and a blank reason waives nothing.
    #[test]
    fn a_record_the_gate_does_not_hold_moves_the_start() {
        let waived = format!(
            "{DISPOSITIONS}not-re-read: 1\nround-waivers:\n  - {{round: 1, reason: the owner chose, waived-by: o, waived-at: 2026-11-01T00:00:00Z}}\n"
        );
        let (scope, _) = reviewed_with(&waived);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(!has(&scope, "src/a.rs"), "{:?}", scope.scope);

        let blank = waived.replace("the owner chose", "\"  \"");
        let (scope, parent) = reviewed_with(&blank);
        assert_eq!(
            (scope.diff_base, scope.base_source),
            (parent, BaseSource::ReopenPastPartialReview)
        );
    }

    /// A run fixing what the last one held finishes, so the fixes leave the window.
    #[test]
    fn the_run_after_a_held_one_moves_the_start_to_itself() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let held = format!("{DISPOSITIONS}should-violations: 1\n");
        commit_record(&tmp, &repo, &held, "2026-11-01T00:00:00Z");
        change(&tmp, &repo, "src/fix.rs", "fix(001): the finding");
        let finished = commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-02T00:00:00Z");
        let scope = x(&tmp);
        assert_eq!(
            (scope.diff_base, scope.base_source),
            (finished, BaseSource::LastReview)
        );
    }

    /// A held run falls back to the last finished one, not all the way to the reopen.
    #[test]
    fn a_held_run_falls_back_to_the_last_finished_one() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let finished = commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/a.rs",
            "feat(001): between the runs",
        );
        let held = format!("{DISPOSITIONS}should-violations: 1\n");
        commit_record(&tmp, &repo, &held, "2026-11-02T00:00:00Z");
        let scope = x(&tmp);
        assert_eq!(scope.diff_base, finished);
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
    }

    /// A hand edit clearing a held record's count keeps its `last-run`, so it is no
    /// run: the window stays where it was, reading more rather than less.
    #[test]
    fn clearing_a_held_count_by_hand_is_no_run() {
        let (tmp, repo, parent) = two_specs(&[], &[]);
        let run_at = "2026-11-01T00:00:00Z";
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): the code");
        let held = format!("{DISPOSITIONS}should-violations: 1\n");
        commit_record(&tmp, &repo, &held, run_at);
        commit_record(&tmp, &repo, DISPOSITIONS, run_at);
        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::ReopenPastPartialReview);
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
    }

    /// A spec reopened with code, then taken back through `draft`, with a review
    /// recorded before the reopen when `reviewed`.
    fn back_through_draft(tmp: &tempfile::TempDir, repo: &Repository, reviewed: bool) -> String {
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        if reviewed {
            write(
                &tmp.path().join("specs/001-x/review.md"),
                &record(DISPOSITIONS, "2026-10-01T00:00:00Z"),
            );
        }
        let reopen_parent = commit_all(repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(repo, "status(001): reopen");
        change_with_tick(tmp, repo, "001-x", "src/a.rs", "feat(001): the code");
        for status in ["draft", "clarified", "planned"] {
            write(&tmp.path().join("specs/001-x/spec.md"), &spec(status));
            commit_all(repo, "status(001): back");
        }
        reopen_parent
    }

    /// A trip through `draft` never reaches `done` and holds no review, so its earlier
    /// code stays in the window, which starts at the last review, and a review stays owed.
    #[test]
    fn a_trip_through_draft_keeps_its_earlier_code_in_the_window() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let reopen_parent = back_through_draft(&tmp, &repo, true);
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): back in progress");
        let scope = x(&tmp);
        assert_eq!(scope.diff_base, reopen_parent);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
        assert!(scope.review_owed);
    }

    /// The return not yet committed is the same reopening, not a new transition: with
    /// no review to start from, the window stays at the reopen and not at `HEAD`.
    #[test]
    fn an_uncommitted_return_from_draft_keeps_the_window() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let reopen_parent = back_through_draft(&tmp, &repo, false);
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        let scope = x(&tmp);
        assert_eq!(scope.diff_base, reopen_parent);
        assert_eq!(scope.base_source, BaseSource::Reopen);
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
    }

    #[test]
    fn a_stopped_run_falls_back_to_the_last_finished_one() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let finished = commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/a.rs",
            "feat(001): between the runs",
        );
        let stopped = format!("{DISPOSITIONS}budget-stop: true\n");
        commit_record(&tmp, &repo, &stopped, "2026-11-02T00:00:00Z");

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, finished);
        assert!(has(&scope, "src/a.rs"));
    }

    #[test]
    fn an_uncommitted_record_does_not_move_the_start() {
        let (tmp, _repo, parent) = two_specs(&[], &[]);
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(DISPOSITIONS, "2026-11-01T00:00:00Z"),
        );
        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::Reopen);
    }

    /// A run's two writes carry one `last-run`. The one clearing the open mark
    /// finishes it, and the fixes committed between them leave the window.
    #[test]
    fn the_write_clearing_the_open_mark_finishes_the_run() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let run_at = "2026-11-01T00:00:00Z";
        let open = format!("{DISPOSITIONS}fix-rounds-open: true\n");
        commit_record(&tmp, &repo, &open, run_at);
        change(&tmp, &repo, "src/fix.rs", "fix(001): a round's fix");
        let closed = commit_record(&tmp, &repo, DISPOSITIONS, run_at);

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, closed);
        assert_eq!(scope.base_source, BaseSource::LastReview);
    }

    /// An upgrade moving a pre-057 record out of `spec.md` is no review, so what
    /// was committed between that run and the upgrade stays in the window.
    #[test]
    fn a_record_relocated_out_of_spec_md_does_not_move_the_start() {
        let (tmp, repo, parent) = two_specs(&[], &[]);
        let run_at = "2026-10-01T00:00:00Z";
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &format!(
                "---\nstatus: in-progress\ndependencies: []\nreview:\n  last-run: {run_at}\n---\n\n# X\n"
            ),
        );
        commit_all(&repo, "review(001)");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/after.rs",
            "feat(001): after that run",
        );
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_record(&tmp, &repo, DISPOSITIONS, run_at);

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::Reopen);
        assert!(has(&scope, "src/after.rs"), "{:?}", scope.scope);
    }

    /// A run recorded in the shape a relocation leaves is still a run once its
    /// `last-run` is not the one `spec.md` stated.
    #[test]
    fn a_new_run_after_a_relocation_moves_the_start() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            "---\nstatus: in-progress\ndependencies: []\nreview:\n  last-run: 2026-10-01T00:00:00Z\n---\n\n# X\n",
        );
        commit_all(&repo, "review(001)");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        let review = commit_record(&tmp, &repo, DISPOSITIONS, "2026-10-02T00:00:00Z");

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, review);
        assert_eq!(scope.base_source, BaseSource::LastReview);
    }

    /// A merge carrying a finished run in is no review, so what was committed after
    /// that run on the branch stays in the window.
    #[test]
    fn a_merge_carrying_a_finished_run_does_not_move_the_start() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let main_tip = repo.head().unwrap().peel_to_commit().unwrap();
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): the work");
        let review = commit_record(&tmp, &repo, DISPOSITIONS, "2026-10-01T00:00:00Z");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/b.rs",
            "fix(001): after the review",
        );
        let branch_tip = repo.head().unwrap().peel_to_commit().unwrap();
        let signature = git2::Signature::now("Test", "test@example.com").unwrap();
        let merge = repo
            .commit(
                None,
                &signature,
                &signature,
                "Merge branch 'story'",
                &branch_tip.tree().unwrap(),
                &[&main_tip, &branch_tip],
            )
            .unwrap();
        repo.set_head_detached(merge).unwrap();

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, review);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(has(&scope, "src/b.rs"), "{:?}", scope.scope);
    }

    /// A merge can be what moves a branch's record out of `spec.md`, and its first parent
    /// holds no such block, so only reading every parent tells it from a review.
    #[test]
    fn a_merge_relocating_a_branchs_record_does_not_move_the_start() {
        let (tmp, repo, parent) = two_specs(&[], &[]);
        let main_tip = repo.head().unwrap().peel_to_commit().unwrap();
        let run_at = "2026-10-01T00:00:00Z";
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &format!(
                "---\nstatus: in-progress\ndependencies: []\nreview:\n  last-run: {run_at}\n---\n\n# X\n"
            ),
        );
        commit_all(&repo, "review(001)");
        let branch_tip = repo.head().unwrap().peel_to_commit().unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(DISPOSITIONS, run_at),
        );
        let mut index = repo.index().unwrap();
        index
            .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
        let signature = git2::Signature::now("Test", "test@example.com").unwrap();
        let merge = repo
            .commit(
                None,
                &signature,
                &signature,
                "Merge branch 'story'",
                &tree,
                &[&main_tip, &branch_tip],
            )
            .unwrap();
        repo.set_head_detached(merge).unwrap();

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::Reopen);
    }

    /// A later commit carrying the same finished run, such as a re-commit of its
    /// record, finishes nothing, so the window still starts at the run's commit.
    #[test]
    fn a_later_commit_of_a_finished_run_does_not_move_the_start_again() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let run_at = "2026-11-01T00:00:00Z";
        let finished = commit_record(&tmp, &repo, DISPOSITIONS, run_at);
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): after the run");
        let edited = format!("{DISPOSITIONS}low-confidence: 1\n");
        commit_record(&tmp, &repo, &edited, run_at);

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, finished);
        assert!(has(&scope, "src/a.rs"));
    }

    #[test]
    fn another_specs_commit_leaves_the_scope_and_is_listed_in_excluded() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change(&tmp, &repo, "src/other.rs", "feat(002): its work");
        change(&tmp, &repo, "specs/002-y/tasks.md", "tasks(002): its tasks");
        // Claimed by its directory alone, with a subject naming no spec, so it
        // is no several-specs commit whose unplanned path could come here.
        write(&tmp.path().join("specs/002-y/notes.md"), "n\n");
        write(&tmp.path().join("src/by_directory.rs"), "fn d() {}\n");
        commit_all(&repo, "chore: touches only 002's directory");

        let scope = x(&tmp);
        assert!(!has(&scope, "src/other.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "specs/002-y/tasks.md"), "{:?}", scope.scope);
        assert!(scope.excluded.contains("src/other.rs"));
        assert!(scope.excluded.contains("specs/002-y/tasks.md"));
        assert!(scope.excluded.contains("src/by_directory.rs"));
        // `modified-since` keeps its meaning: every path changed since the base.
        assert!(scope.modified_since.contains(&"src/other.rs".to_string()));
    }

    /// 001-x under a new slug, the rename committed.
    fn rename_x(tmp: &tempfile::TempDir, repo: &Repository) -> String {
        fs::rename(
            tmp.path().join("specs/001-x"),
            tmp.path().join("specs/001-renamed"),
        )
        .unwrap();
        commit_all(repo, "spec(001): a new slug")
    }

    /// A rename in a reopening keeps its window, so the code before it stays in scope.
    #[test]
    fn a_rename_keeps_the_window_and_the_code_before_it() {
        let (tmp, repo, parent) = two_specs(&[], &[]);
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/a.rs",
            "feat(001): before the rename",
        );
        rename_x(&tmp, &repo);

        let scope = compute(&args("001-renamed", None), tmp.path()).unwrap();
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::Reopen);
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
    }

    /// The record it moved was finished by a commit before, not by the rename, which
    /// here edits the record too, so the record under the old slug is a blob the walk
    /// has not read and must find by the spec's number.
    #[test]
    fn a_rename_after_a_review_does_not_move_the_start() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): reviewed");
        let run_at = "2026-11-01T00:00:00Z";
        let review = commit_record(&tmp, &repo, DISPOSITIONS, run_at);
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/b.rs",
            "feat(001): after the review",
        );
        fs::rename(
            tmp.path().join("specs/001-x"),
            tmp.path().join("specs/001-renamed"),
        )
        .unwrap();
        write(
            &tmp.path().join("specs/001-renamed/review.md"),
            &record(&format!("{DISPOSITIONS}low-confidence: 1\n"), run_at),
        );
        commit_all(&repo, "spec(001): a new slug");

        let scope = compute(&args("001-renamed", None), tmp.path()).unwrap();
        assert_eq!(scope.diff_base, review);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(has(&scope, "src/b.rs"), "{:?}", scope.scope);
    }

    /// Reverting a review's commit restores a run an older commit finished, and what the
    /// reverted run read has no standing, so the window goes back to the restored run.
    #[test]
    fn a_restored_record_starts_the_window_at_the_run_it_restores() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let first_run = "2026-11-01T00:00:00Z";
        let first = commit_record(&tmp, &repo, DISPOSITIONS, first_run);
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/between.rs",
            "feat(001): between the runs",
        );
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-02T00:00:00Z");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/after.rs",
            "feat(001): after the second run",
        );
        commit_record(&tmp, &repo, DISPOSITIONS, first_run);

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, first);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(has(&scope, "src/between.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/after.rs"), "{:?}", scope.scope);
    }

    /// 001-x done with `extra` in its record, then reopened, the record unchanged.
    fn record_from_before_the_reopening(
        extra: &str,
        run: &str,
    ) -> (tempfile::TempDir, Repository, String) {
        let (tmp, repo) = done_upstream();
        commit_record(&tmp, &repo, extra, run);
        let parent = repo
            .head()
            .unwrap()
            .peel_to_commit()
            .unwrap()
            .id()
            .to_string();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): reopen");
        (tmp, repo, parent)
    }

    /// A later commit of a run finished before the reopening finishes nothing: the
    /// window starts at the commit that finished it, before the reopen.
    #[test]
    fn a_run_carried_across_the_reopening_does_not_move_the_start() {
        let run = "2026-11-01T00:00:00Z";
        let (tmp, repo, parent) = record_from_before_the_reopening(DISPOSITIONS, run);
        let edited = format!("{DISPOSITIONS}low-confidence: 1\n");
        commit_record(&tmp, &repo, &edited, run);

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::LastReview);
    }

    /// Editing a held count away by hand is no run, whichever side of the reopening the
    /// held record lies on.
    #[test]
    fn clearing_a_held_record_from_before_the_reopening_finishes_nothing() {
        let run = "2026-11-01T00:00:00Z";
        let held = format!("{DISPOSITIONS}should-violations: 1\n");
        let (tmp, repo, parent) = record_from_before_the_reopening(&held, run);
        commit_record(&tmp, &repo, DISPOSITIONS, run);

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::ReopenPastPartialReview);
    }

    /// A branch left at a record from before the reopening and merged back after it,
    /// while the reopening's own record had moved on to a later run: the merge carries
    /// the branch's run in, and only the merge's branch parent can say it was finished
    /// before. Returns the commit finishing the later run, the last one on `HEAD`'s line.
    fn merged_from_before_the_reopening(
        branch: &str,
        merged: &str,
    ) -> (tempfile::TempDir, Repository, String) {
        let run = "2026-11-01T00:00:00Z";
        let (tmp, repo) = done_upstream();
        let branch_tip = commit_record(&tmp, &repo, branch, run);
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-02T00:00:00Z");
        let parent = repo
            .head()
            .unwrap()
            .peel_to_commit()
            .unwrap()
            .id()
            .to_string();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): reopen");
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(merged, run),
        );
        {
            let mut index = repo.index().unwrap();
            index
                .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
                .unwrap();
            index.write().unwrap();
            let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
            let head = repo.head().unwrap().peel_to_commit().unwrap();
            let branch_commit = repo
                .find_commit(Oid::from_str(&branch_tip).unwrap())
                .unwrap();
            let signature = git2::Signature::now("Test", "test@example.com").unwrap();
            repo.commit(
                Some("HEAD"),
                &signature,
                &signature,
                "Merge branch 'story'",
                &tree,
                &[&head, &branch_commit],
            )
            .unwrap();
        }
        (tmp, repo, parent)
    }

    /// A merge carrying in a run finished before the reopening is no review: the
    /// window stays at the last run finished before it.
    #[test]
    fn a_merge_carrying_in_a_run_from_before_the_reopening_does_not_move_the_start() {
        let (tmp, _repo, parent) = merged_from_before_the_reopening(DISPOSITIONS, DISPOSITIONS);

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::LastReview);
    }

    /// A merge that clears by hand the held count of a run from before the reopening
    /// finishes nothing either: the held record still carries the run.
    #[test]
    fn a_merge_clearing_a_held_record_from_before_the_reopening_finishes_nothing() {
        let held = format!("{DISPOSITIONS}should-violations: 1\n");
        let (tmp, _repo, parent) = merged_from_before_the_reopening(&held, DISPOSITIONS);

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::LastReview);
    }

    /// A later run after the restore finishes as any run does.
    #[test]
    fn a_new_run_after_a_restored_record_moves_the_start() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let first_run = "2026-11-01T00:00:00Z";
        commit_record(&tmp, &repo, DISPOSITIONS, first_run);
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-02T00:00:00Z");
        commit_record(&tmp, &repo, DISPOSITIONS, first_run);
        let newest = commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-03T00:00:00Z");

        assert_eq!(x(&tmp).diff_base, newest);
    }

    /// A window that cannot be placed is an error, never an empty scope a run would
    /// record as clean.
    #[test]
    fn a_shallow_history_inside_a_reopening_is_an_error() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let head = change(&tmp, &repo, "src/a.rs", "feat(001): the work");
        fs::write(tmp.path().join(".git/shallow"), format!("{head}\n")).unwrap();

        let result = compute(&args("001-x", None), tmp.path());
        assert!(
            matches!(result, Err(PrimitiveError::ShallowHistory { .. })),
            "{:?}",
            result.map(|scope| scope.scope)
        );
    }

    /// A record a shallow history's first commit already holds was finished before
    /// the cut, by a commit that may lie well before it: no window can be placed.
    /// Taking the cut as the finish would leave what lay between unread.
    #[test]
    fn a_shallow_history_cutting_off_the_last_review_is_an_error() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change(&tmp, &repo, "src/unread.rs", "feat(001): after the review");
        let cut = change(&tmp, &repo, "src/a.rs", "feat(001): the work");
        change(&tmp, &repo, "src/b.rs", "feat(001): more work");
        fs::write(tmp.path().join(".git/shallow"), format!("{cut}\n")).unwrap();

        let result = compute(&args("001-x", None), tmp.path());
        assert!(
            matches!(result, Err(PrimitiveError::ShallowHistory { .. })),
            "{:?}",
            result.map(|scope| (scope.diff_base, scope.base_source))
        );
    }

    /// A review finished after the cut is in view, so the depth does not matter.
    #[test]
    fn a_shallow_history_holding_the_last_review_places_the_window() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let cut = change(&tmp, &repo, "src/a.rs", "feat(001): the work");
        let review = commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change(&tmp, &repo, "src/b.rs", "feat(001): more work");
        fs::write(tmp.path().join(".git/shallow"), format!("{cut}\n")).unwrap();

        let scope = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(
            (scope.diff_base, scope.base_source),
            (review, BaseSource::LastReview)
        );
    }

    /// A `done` spec no review recorded, in a history cut after the commit that set
    /// it `done`, cannot place its window either.
    #[test]
    fn a_shallow_history_cutting_off_the_done_commit_is_an_error() {
        let (tmp, repo) = done_upstream();
        let cut = change(&tmp, &repo, "src/a.rs", "fix(001): while done");
        change(&tmp, &repo, "src/b.rs", "fix(001): more");
        fs::write(tmp.path().join(".git/shallow"), format!("{cut}\n")).unwrap();

        let result = compute(&args("001-x", None), tmp.path());
        assert!(
            matches!(result, Err(PrimitiveError::ShallowHistory { .. })),
            "{:?}",
            result.map(|scope| (scope.diff_base, scope.base_source))
        );
    }

    /// A fold's commits lie through all of history, so part of it cannot say what it
    /// brought. The start of a `done` upstream's reopening is the fold itself, in view.
    #[test]
    fn a_fold_in_a_shallow_history_is_an_error() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        remove_staging(&tmp, true);
        let fold = commit_all(&repo, "fold(1234.1): into 001-x");
        let parent = repo
            .find_commit(Oid::from_str(&fold).unwrap())
            .unwrap()
            .parent(0)
            .unwrap()
            .id();
        fs::write(tmp.path().join(".git/shallow"), format!("{parent}\n")).unwrap();

        let result = compute(&args("001-x", None), tmp.path());
        assert!(
            matches!(result, Err(PrimitiveError::ShallowHistory { .. })),
            "{:?}",
            result.map(|scope| scope.scope)
        );
    }

    /// A staging spec's frontmatter, declaring `target` when it has one.
    fn staging_spec(status: &str, target: Option<&str>) -> String {
        let declared = target.map_or(String::new(), |target| format!("folds-into: {target}\n"));
        format!("---\nstatus: {status}\ndependencies: []\n{declared}---\n\n# Staged\n")
    }

    /// Commit a staging spec at `status` declaring `target`, with `src/s.rs` in a
    /// commit touching its directory, and `src/t.rs` in another that appends a ticked
    /// line to its `tasks.md`, as `claims` then sees each once it is gone.
    fn stage(tmp: &tempfile::TempDir, repo: &Repository, status: &str, target: Option<&str>) {
        let staged = tmp.path().join("specs/1234.1-foo/spec.md");
        write(&staged, &staging_spec("in-progress", target));
        commit_all(repo, "spec: staging");
        write(&tmp.path().join("specs/1234.1-foo/tasks.md"), "- [x] t\n");
        write(&tmp.path().join("src/s.rs"), "fn s() {}\n");
        commit_all(repo, "feat: its directory and its code");
        change_with_tick(
            tmp,
            repo,
            "1234.1-foo",
            "src/t.rs",
            "feat(1234.1): its code alone",
        );
        if status != "in-progress" {
            write(&staged, &staging_spec(status, target));
            commit_all(repo, "status(1234.1)");
        }
    }

    /// Remove the staging spec, reopening 001-x from `done` when it is there.
    fn remove_staging(tmp: &tempfile::TempDir, reopen: bool) {
        fs::remove_dir_all(tmp.path().join("specs/1234.1-foo")).unwrap();
        if reopen {
            write(
                &tmp.path().join("specs/001-x/spec.md"),
                &spec("in-progress"),
            );
        }
    }

    /// 001-x `done`: a fold that reopens it starts its window at the fold.
    fn done_upstream() -> (tempfile::TempDir, Repository) {
        let (tmp, repo, _) = two_specs(&[], &[]);
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        commit_all(&repo, "status(001): done");
        (tmp, repo)
    }

    /// `src/u.rs` lands beside the staging spec with no claim on it: only what the
    /// staging spec's commits changed comes along. `src/old.rs`, which the seed both
    /// specs claim gave 001-x, predates the staging spec, and joins as 001-x's own on
    /// its first review (spec 086, AC6), not by the fold.
    #[test]
    fn a_fold_below_done_brings_its_code_into_a_window_starting_at_the_fold() {
        let (tmp, repo) = done_upstream();
        change(&tmp, &repo, "src/u.rs", "feat: nobody's");
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        remove_staging(&tmp, true);
        let fold = commit_all(&repo, "fold(1234.1): into 001-x");

        let scope = x(&tmp);
        let parent = repo
            .find_commit(Oid::from_str(&fold).unwrap())
            .unwrap()
            .parent(0)
            .unwrap()
            .id()
            .to_string();
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::Reopen);
        assert!(has(&scope, "src/s.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/t.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "src/u.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/old.rs"), "{:?}", scope.scope);
        assert!(scope.owed_by.iter().any(|path| path == "src/s.rs"));
    }

    /// A path whose name is not UTF-8 a staging spec's commit changed, by its directory
    /// or by a tag naming it, is brought to its target below `done` as unreadable, owing
    /// a review, never in the scope (spec 083, AC31). The files are on disk, so no
    /// uncommitted deletion names them: Linux alone accepts such a name.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_fold_below_done_brings_an_undecodable_path_as_unreadable() {
        use crate::primitives::git_fixture::write_bytes_path;
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        write(
            &tmp.path().join("specs/1234.1-foo/tasks.md"),
            "- [x] t\n- [x] odd\n",
        );
        write_bytes_path(tmp.path(), b"src/caf\xe9.rs", "fn c() {}\n");
        commit_all(&repo, "feat(1234.1): an odd name");
        // A commit no spec directory claims, its tag naming the staging spec (AC28).
        write_bytes_path(tmp.path(), b"src/tag\xe9.rs", "fn t() {}\n");
        commit_all(&repo, "fix(1234.1): tagged");
        remove_staging(&tmp, true);
        commit_all(&repo, "fold(1234.1): into 001-x");

        let scope = x(&tmp);
        assert_eq!(
            scope.unreadable,
            ["src/caf\u{FFFD}.rs", "src/tag\u{FFFD}.rs"]
        );
        assert!(scope.review_owed);
        assert!(
            scope
                .owed_by
                .iter()
                .any(|path| path == "src/caf\u{FFFD}.rs")
        );
        assert!(has(&scope, "src/s.rs"), "{:?}", scope.scope);
    }

    /// `done` says its own review read the code, so the fold brings nothing, and the
    /// window starting at the fold holds neither file.
    #[test]
    fn a_fold_from_done_brings_nothing_into_a_window_starting_at_the_fold() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "done", Some("001-x"));
        remove_staging(&tmp, true);
        commit_all(&repo, "fold(1234.1): into 001-x");

        let scope = x(&tmp);
        assert!(!has(&scope, "src/s.rs") && !has(&scope, "src/t.rs"));
        assert!(scope.excluded.is_empty(), "{:?}", scope.excluded);
    }

    /// A claim on a commit in the window would leave `src/s.rs` to a directory gone.
    #[test]
    fn a_fold_below_done_lifts_the_exclusion_in_a_window_spanning_its_commits() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        assert!(x(&tmp).excluded.contains("src/s.rs"));
        remove_staging(&tmp, false);
        commit_all(&repo, "fold(1234.1): into 001-x");

        let scope = x(&tmp);
        assert!(has(&scope, "src/s.rs"), "{:?}", scope.scope);
        assert!(!scope.excluded.contains("src/s.rs"));
    }

    /// The flip to `done` lies in this window and changed the staging spec's
    /// `spec.md` from below `done`, so only the commit removing it may count as a fold.
    /// `src/t.rs`'s commit touches no spec directory but the staging one, gone from disk,
    /// so it reads as no spec's, and leaves the scope too (spec 084, AC6).
    #[test]
    fn a_fold_from_done_leaves_a_window_spanning_its_commits_excluding_them() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        stage(&tmp, &repo, "done", Some("001-x"));
        remove_staging(&tmp, false);
        commit_all(&repo, "fold(1234.1): into 001-x");

        let scope = x(&tmp);
        assert!(scope.excluded.contains("src/s.rs"));
        assert!(scope.excluded.contains("src/t.rs"), "{:?}", scope.scope);
    }

    /// A plan's `Affected Files` listing `entries`.
    fn plan_listing(entries: &[&str]) -> String {
        let rows: Vec<String> = entries
            .iter()
            .map(|entry| format!("| `{entry}` | Edit |"))
            .collect();
        format!(
            "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n{}\n",
            rows.join("\n")
        )
    }

    /// A staging spec folding into the `done` 001-x, its plan listing `src/p.rs` and
    /// `src/early.rs`, beside 002-y's listing `src/y.rs`. A commit touching no spec
    /// directory changes `src/early.rs` before the staging spec is there, and another changes
    /// `src/p.rs`, `src/y.rs` and `src/tagged.rs`, which no plan lists, while it is;
    /// then a project review, the staging spec set to `status`, and the fold,
    /// committed when `commit_fold`. 001-x's scope after it.
    fn fold_with_a_planned_commit(status: &str, commit_fold: bool, message: &str) -> ReviewScope {
        let (tmp, repo, _) = two_specs(&[], &["src/y.rs"]);
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        commit_all(&repo, "status(001): done");
        crate::primitives::write_review::run(
            &crate::schema::primitives::WriteReviewArgs {
                seed: true,
                ..Default::default()
            },
            tmp.path(),
        )
        .unwrap();
        let seed = commit_all(&repo, "chore: seed the project record");
        change(&tmp, &repo, "src/early.rs", message);
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        write(
            &tmp.path().join("specs/1234.1-foo/plan.md"),
            &plan_listing(&["src/p.rs", "src/early.rs"]),
        );
        commit_all(&repo, "plan: staging");
        write(&tmp.path().join("src/p.rs"), "fn p() {}\n");
        write(&tmp.path().join("src/y.rs"), "fn y() {}\n");
        write(&tmp.path().join("src/tagged.rs"), "fn t() {}\n");
        let planned = commit_all(&repo, message);
        crate::primitives::write_review::run(
            &crate::schema::primitives::WriteReviewArgs {
                reviewed_at: "2026-11-24T00:00:00Z".into(),
                reviewed_against: planned,
                diff_base: seed,
                unread: Some(Vec::new()),
                ..Default::default()
            },
            tmp.path(),
        )
        .unwrap();
        commit_all(&repo, "review: the project");
        if status != "in-progress" {
            write(
                &tmp.path().join("specs/1234.1-foo/spec.md"),
                &staging_spec(status, Some("001-x")),
            );
            commit_all(&repo, "status(1234.1)");
        }
        remove_staging(&tmp, true);
        if commit_fold {
            commit_all(&repo, "fold(1234.1): into 001-x");
        }
        x(&tmp)
    }

    /// A fold below `done` brings the path its staging plan alone gave a commit
    /// touching no spec directory, which the project review between it and the fold left out,
    /// as that commit's tree held the plans: not a path another open plan gave, and
    /// not one changed before the staging spec was there, which no plan gave then
    /// and the project review read, its tag naming no spec that commit's tree held
    /// (spec 083, AC18 and AC19). It brings the path no plan lists that the commit's
    /// tag naming the staging spec gave it, and not one an untagged commit left to the
    /// project review (AC28).
    #[test]
    fn a_fold_below_done_brings_the_paths_its_staging_plan_gave() {
        for (commit_fold, message) in [
            (true, "chore: a change"),
            (false, "chore: a change"),
            (true, "feat(1234.1): a change"),
            (false, "feat(1234.1): a change"),
        ] {
            let scope = fold_with_a_planned_commit("in-progress", commit_fold, message);
            for path in ["src/p.rs", "src/s.rs"] {
                assert!(has(&scope, path), "{commit_fold} {path}: {:?}", scope.scope);
            }
            for path in ["src/y.rs", "src/early.rs"] {
                assert!(
                    !has(&scope, path),
                    "{commit_fold} {path}: {:?}",
                    scope.scope
                );
            }
            assert_eq!(
                has(&scope, "src/tagged.rs"),
                message.starts_with("feat(1234.1)"),
                "{commit_fold} {message}: {:?}",
                scope.scope
            );
        }
    }

    /// From `done` the staging spec's own review read what its plan gave, so the
    /// fold brings none of it.
    #[test]
    fn a_fold_from_done_brings_no_path_its_staging_plan_gave() {
        for message in ["chore: a change", "feat(1234.1): a change"] {
            let scope = fold_with_a_planned_commit("done", true, message);
            for path in ["src/p.rs", "src/early.rs", "src/s.rs", "src/tagged.rs"] {
                assert!(!has(&scope, path), "{message} {path}: {:?}", scope.scope);
            }
        }
    }

    /// A fold names one target, so another spec's window keeps leaving the commit
    /// touching the directory to the spec it belonged to.
    #[test]
    fn a_fold_brings_nothing_to_a_spec_it_does_not_name() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        stage(&tmp, &repo, "in-progress", Some("002-y"));
        remove_staging(&tmp, false);
        commit_all(&repo, "fold(1234.1): into 002-y");

        let scope = x(&tmp);
        assert!(scope.excluded.contains("src/s.rs"));
        let target = compute(&args("002-y", None), tmp.path()).unwrap();
        assert!(has(&target, "src/s.rs"), "{:?}", target.scope);
    }

    /// `folds-into` is read by number, so a target whose slug changed still receives.
    #[test]
    fn a_fold_finds_a_renamed_target_by_its_number() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", Some("001-old-slug"));
        remove_staging(&tmp, true);
        commit_all(&repo, "fold(1234.1): into 001-x");

        assert!(has(&x(&tmp), "src/s.rs"));
    }

    /// The working tree decides, as a review reads it, so a run before the fold's
    /// commit reads the code, and the record it commits with the fold ends the claim.
    #[test]
    fn an_uncommitted_fold_brings_its_code() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        remove_staging(&tmp, true);

        let scope = x(&tmp);
        assert_eq!(scope.base_source, BaseSource::UncommittedTransition);
        assert!(has(&scope, "src/s.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/t.rs"), "{:?}", scope.scope);
    }

    /// In flight, a staging spec is its own review's, and its target owes it nothing.
    #[test]
    fn a_staging_spec_still_on_disk_brings_nothing() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        stage(&tmp, &repo, "in-progress", Some("001-x"));

        let scope = x(&tmp);
        assert!(!has(&scope, "src/s.rs"), "{:?}", scope.scope);
    }

    /// A slug change removes `spec.md` under the old name and leaves the number on disk.
    #[test]
    fn a_renamed_staging_spec_is_no_fold() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        fs::rename(
            tmp.path().join("specs/1234.1-foo"),
            tmp.path().join("specs/1234.1-bar"),
        )
        .unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "spec(1234.1): a new slug");

        assert!(!has(&x(&tmp), "src/s.rs"));
    }

    /// With nothing declared there is no target, so nothing says this spec received it.
    #[test]
    fn a_removed_spec_declaring_no_target_brings_nothing() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", None);
        remove_staging(&tmp, true);
        commit_all(&repo, "chore: remove a staging spec");

        assert!(!has(&x(&tmp), "src/s.rs"));
    }

    /// Only the temporary form folds, so a sequential spec's removal is a consolidation.
    #[test]
    fn a_sequential_spec_removed_is_no_fold() {
        let (tmp, repo) = done_upstream();
        let gone = tmp.path().join("specs/003-gone/spec.md");
        write(&gone, &staging_spec("in-progress", Some("001-x")));
        write(&tmp.path().join("src/g.rs"), "fn g() {}\n");
        commit_all(&repo, "feat(003): its directory and its code");
        fs::remove_dir_all(tmp.path().join("specs/003-gone")).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "consolidate(003): into 001");

        assert!(!has(&x(&tmp), "src/g.rs"));
    }

    /// A file a later commit removed cannot be read, and another spec's text is that
    /// spec's, so a staging commit carrying either brings its code alone.
    #[test]
    fn a_fold_brings_no_path_gone_from_disk_or_in_a_spec() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        write(&tmp.path().join("specs/002-y/notes.md"), "a note\n");
        commit_all(&repo, "docs(1234.1): a note on another spec");
        fs::remove_file(tmp.path().join("src/t.rs")).unwrap();
        commit_all(&repo, "fix(1234.1): drop t");
        remove_staging(&tmp, true);
        commit_all(&repo, "fold(1234.1): into 001-x");

        let scope = x(&tmp);
        assert!(has(&scope, "src/s.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "src/t.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "specs/002-y/notes.md"), "{:?}", scope.scope);
    }

    /// The upstream's review read the fold's code, so its commit ends the claim.
    #[test]
    fn the_review_after_a_fold_ends_what_it_brought() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        remove_staging(&tmp, true);
        commit_all(&repo, "fold(1234.1): into 001-x");
        assert!(has(&x(&tmp), "src/s.rs"));

        let review = commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-06T00:00:00Z");
        let scope = x(&tmp);
        assert_eq!(scope.diff_base, review);
        assert!(!has(&scope, "src/s.rs"), "{:?}", scope.scope);
        assert!(scope.owed_by.is_empty(), "{:?}", scope.owed_by);
    }

    /// History and the tree name paths from the work tree, and a project need not sit
    /// at its root.
    #[test]
    fn a_fold_in_a_repository_subdirectory_brings_its_code() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let (repo, project) = git_fixture::subdirectory_project(tmp.path());
        let upstream = project.join("specs/001-x/spec.md");
        write(&upstream, &spec("in-progress"));
        git_fixture::commit_all(&repo, "status(001): in-progress");
        write(&upstream, &spec("done"));
        git_fixture::commit_all(&repo, "status(001): done");
        write(
            &project.join("specs/1234.1-foo/spec.md"),
            &staging_spec("in-progress", Some("001-x")),
        );
        write(&project.join("src/s.rs"), "fn s() {}\n");
        git_fixture::commit_all(&repo, "feat: its directory and its code");
        write(&project.join("src/t.rs"), "fn t() {}\n");
        write(&project.join("specs/1234.1-foo/tasks.md"), "- [x] t\n");
        git_fixture::commit_all(&repo, "feat(1234.1): its code alone");
        fs::remove_dir_all(project.join("specs/1234.1-foo")).unwrap();
        write(&upstream, &spec("in-progress"));
        git_fixture::commit_all(&repo, "fold(1234.1): into 001-x");

        let scope = compute(&args("001-x", None), &project).unwrap();
        assert!(
            scope.scope.iter().any(|path| path == "src/s.rs"),
            "{:?}",
            scope.scope
        );
        assert!(
            scope.scope.iter().any(|path| path == "src/t.rs"),
            "{:?}",
            scope.scope
        );
    }

    /// The commit flipping the staging spec to `done` changed its `spec.md` from below
    /// `done`, and read by the wrong path it would look removed.
    #[test]
    fn a_fold_from_done_in_a_repository_subdirectory_brings_nothing() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let (repo, project) = git_fixture::subdirectory_project(tmp.path());
        write(&project.join("specs/001-x/spec.md"), &spec("in-progress"));
        git_fixture::commit_all(&repo, "status(001): in-progress");
        let staged = project.join("specs/1234.1-foo/spec.md");
        write(&staged, &staging_spec("in-progress", Some("001-x")));
        write(&project.join("src/s.rs"), "fn s() {}\n");
        git_fixture::commit_all(&repo, "feat: its directory and its code");
        write(&staged, &staging_spec("done", Some("001-x")));
        git_fixture::commit_all(&repo, "status(1234.1): done");
        fs::remove_dir_all(project.join("specs/1234.1-foo")).unwrap();
        git_fixture::commit_all(&repo, "fold(1234.1): into 001-x");

        let scope = compute(&args("001-x", None), &project).unwrap();
        assert!(
            !scope.scope.iter().any(|path| path == "src/s.rs"),
            "{:?}",
            scope.scope
        );
        assert!(scope.excluded.contains("src/s.rs"));
    }

    /// The tree is read by the path from the work tree too.
    #[test]
    fn an_uncommitted_fold_in_a_repository_subdirectory_brings_its_code() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let (repo, project) = git_fixture::subdirectory_project(tmp.path());
        let upstream = project.join("specs/001-x/spec.md");
        write(&upstream, &spec("in-progress"));
        git_fixture::commit_all(&repo, "status(001): in-progress");
        write(
            &project.join("specs/1234.1-foo/spec.md"),
            &staging_spec("in-progress", Some("001-x")),
        );
        write(&project.join("src/s.rs"), "fn s() {}\n");
        git_fixture::commit_all(&repo, "feat: its directory and its code");
        fs::remove_dir_all(project.join("specs/1234.1-foo")).unwrap();

        let scope = compute(&args("001-x", None), &project).unwrap();
        assert!(
            scope.scope.iter().any(|path| path == "src/s.rs"),
            "{:?}",
            scope.scope
        );
    }

    /// A review is recorded at `HEAD`, so the path stays by the window's own rule and
    /// not because a first review reads the files the spec's commits changed.
    #[test]
    fn a_path_another_specs_commit_also_changed_stays_in_scope() {
        let (tmp, repo) = reviewed_beside(&[], &[]);
        change_with_tick(
            &tmp,
            &repo,
            "002-y",
            "src/shared.rs",
            "feat(002): its change",
        );
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/shared.rs",
            "feat(001): this spec's change",
        );

        let scope = x(&tmp);
        assert!(scope.ownership.is_none(), "a later review");
        assert!(has(&scope, "src/shared.rs"));
        assert!(!scope.excluded.contains("src/shared.rs"));
    }

    /// A commit no spec claims and no tag gives, one tagged a number no spec has
    /// among them, so carrying no tag (spec 083, AC24), leaves every open spec's
    /// scope for the project record's review (spec 084, AC6).
    #[test]
    fn an_unclaimed_commit_leaves_every_window() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change(&tmp, &repo, "src/unclaimed.rs", "chore: lint cleanup");
        change(&tmp, &repo, "src/nine.rs", "fix(999): a number no spec has");

        for scope in [x(&tmp), y(&tmp)] {
            for path in ["src/unclaimed.rs", "src/nine.rs"] {
                assert!(!has(&scope, path), "{path}: {:?}", scope.scope);
                assert!(
                    scope.excluded.contains(path),
                    "{path}: {:?}",
                    scope.excluded
                );
                // The seed both specs claim gives each `src/old.rs`, which a first
                // review reads as its own (spec 086, AC6), so only these owe nothing.
                assert!(
                    !scope.owed_by.iter().any(|owed| owed == path),
                    "{path}: {:?}",
                    scope.owed_by
                );
            }
        }
    }

    /// The window counts every commit it walked and those that left a path to no spec, and the
    /// result carries both (spec 083, AC13).
    #[test]
    fn the_window_counts_its_commits_and_those_no_spec_claimed() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change(&tmp, &repo, "src/unclaimed.rs", "chore: lint cleanup");
        change_with_tick(&tmp, &repo, "001-x", "src/named.rs", "fix(001): a bug");
        change(&tmp, &repo, "specs/002-y/notes.md", "chore: y's notes");

        // The reopening's status commit, the chore, the ticked fix and 002-y's own.
        let counts = WindowCommits {
            examined: 4,
            unclaimed: 1,
        };
        let scope = x(&tmp);
        assert_eq!(scope.commits, Some(counts));
        // The chore's path left the scope and its commit is still counted (spec 084).
        assert!(scope.excluded.contains("src/unclaimed.rs"));
        let result = serde_json::to_value(run(&args("001-x", None), tmp.path()).unwrap()).unwrap();
        assert_eq!(result["commits-examined"], 4);
        assert_eq!(result["commits-unclaimed"], 1);
    }

    /// A window every commit of which a spec claimed reports zero beside the count it
    /// examined, never an absent count (spec 083, AC13).
    #[test]
    fn a_window_whose_commits_are_all_claimed_reports_zero_unclaimed() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change_with_tick(&tmp, &repo, "001-x", "src/named.rs", "fix(001): a bug");

        let counts = WindowCommits {
            examined: 2,
            unclaimed: 0,
        };
        assert_eq!(x(&tmp).commits, Some(counts));
    }

    /// A code-only commit no spec claims gives each path exactly one plan lists to
    /// that plan's spec's scope whatever its tag, and leaves a path no plan lists, and
    /// one both plans list, to the project record's review, so the commit is counted,
    /// or under `feat(002)` to 002's scope, so it is not; a commit whose every path one
    /// plan alone lists, by a pattern here, is not (spec 083, AC17 and AC27).
    #[test]
    fn a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects() {
        for message in ["chore: a change", "feat(002): a change"] {
            a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects_under(message);
        }
    }

    /// The fixture of [`a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects`], its commits made under `message`.
    fn a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects_under(message: &str) {
        let (tmp, repo, _) =
            two_specs(&["src/one.rs", "src/both.rs", "src/x/**"], &["src/both.rs"]);
        for file in ["src/one.rs", "src/none.rs", "src/both.rs"] {
            write(&tmp.path().join(file), "fn changed() {}\n");
        }
        commit_all(&repo, message);

        let tagged = message.starts_with("feat(002)");
        let (scope_x, scope_y) = (x(&tmp), y(&tmp));
        assert!(has(&scope_x, "src/one.rs"), "{:?}", scope_x.scope);
        assert!(!scope_x.excluded.contains("src/one.rs"));
        assert!(!has(&scope_y, "src/one.rs"), "{:?}", scope_y.scope);
        assert!(scope_y.excluded.contains("src/one.rs"));
        for path in ["src/none.rs", "src/both.rs"] {
            assert!(!has(&scope_x, path), "{path}: {:?}", scope_x.scope);
            assert!(scope_x.excluded.contains(path), "{path}");
            assert_eq!(has(&scope_y, path), tagged, "{path}: {:?}", scope_y.scope);
            assert_eq!(scope_y.excluded.contains(path), !tagged, "{path}");
        }
        // The reopening's status commit and this one, which left two paths to no spec
        // when untagged.
        let counts = WindowCommits {
            examined: 2,
            unclaimed: usize::from(!tagged),
        };
        assert_eq!(scope_x.commits, Some(counts));

        write(&tmp.path().join("src/x/deep.rs"), "fn x() {}\n");
        commit_all(&repo, message);
        let scope_x = x(&tmp);
        assert!(has(&scope_x, "src/x/deep.rs"), "{:?}", scope_x.scope);
        let counts = WindowCommits {
            examined: 3,
            unclaimed: usize::from(!tagged),
        };
        assert_eq!(scope_x.commits, Some(counts));
        assert!(!has(&y(&tmp), "src/x/deep.rs"));
    }

    /// A clean merge changed no path itself, so it is examined and never unclaimed
    /// (spec 083, AC13).
    #[test]
    fn a_clean_merge_is_examined_and_never_unclaimed() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        let main_ref = repo.head().unwrap().name().unwrap().to_string();
        let base = repo.head().unwrap().target().unwrap();
        let branch = Oid::from_str(&change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/a.rs",
            "fix(001): on a branch",
        ))
        .unwrap();
        let mut checkout = git2::build::CheckoutBuilder::new();
        checkout.force().remove_untracked(true);
        repo.set_head_detached(base).unwrap();
        repo.checkout_head(Some(&mut checkout)).unwrap();
        repo.reference(&main_ref, base, true, "rewind main")
            .unwrap();
        repo.set_head(&main_ref).unwrap();
        change_with_tick(&tmp, &repo, "001-x", "src/b.rs", "fix(001): on main");
        write(&tmp.path().join("src/a.rs"), "fix(001): on a branch\n");
        let mut index = repo.index().unwrap();
        index
            .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        let other = repo.find_commit(branch).unwrap();
        let signature = git2::Signature::now("Test", "test@example.com").unwrap();
        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            "Merge branch 'story'",
            &tree,
            &[&head, &other],
        )
        .unwrap();

        // The status commit, the branch's commit, main's commit and the merge.
        let counts = WindowCommits {
            examined: 4,
            unclaimed: 0,
        };
        assert_eq!(x(&tmp).commits, Some(counts));
    }

    /// A spec with no window, an empty diff base, reports neither count, so a window
    /// that held no unclaimed commit is never mistaken for one never walked (spec 083).
    #[test]
    fn a_spec_with_no_window_reports_neither_commit_count() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/003-z/spec.md"), &spec("planned"));
        write(&tmp.path().join("src/z.rs"), "fn z() {}\n");
        commit_all(&repo, "chore: seed");

        let scope = compute(&args("003-z", None), tmp.path()).unwrap();
        assert!(scope.diff_base.is_empty(), "{}", scope.diff_base);
        assert_eq!(scope.commits, None);
        let result = serde_json::to_value(run(&args("003-z", None), tmp.path()).unwrap()).unwrap();
        assert!(result.get("commits-examined").is_none(), "{result}");
        assert!(result.get("commits-unclaimed").is_none(), "{result}");
    }

    /// Specs 022-a and 034-b, both reopened by one committed transition, each with a
    /// `tasks.md` holding one unticked task; `src/lib.rs` is code neither has changed,
    /// added by a commit no spec claims.
    fn two_open_specs() -> (tempfile::TempDir, Repository) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("src/lib.rs"), "fn old() {}\n");
        commit_all(&repo, "chore: the code");
        for dir in ["022-a", "034-b"] {
            write(
                &tmp.path().join(format!("specs/{dir}/spec.md")),
                &spec("planned"),
            );
            write(
                &tmp.path().join(format!("specs/{dir}/tasks.md")),
                "## 1. Work\n\n- [ ] do it\n",
            );
        }
        commit_all(&repo, "chore: seed");
        for dir in ["022-a", "034-b"] {
            write(
                &tmp.path().join(format!("specs/{dir}/spec.md")),
                &spec("in-progress"),
            );
        }
        commit_all(&repo, "chore: start both");
        (tmp, repo)
    }

    /// A commit holding a code change and a tick in 022's `tasks.md`, under a subject in
    /// a work-item form no parser reads, is 022's to review and no other spec's
    /// (spec 083, AC11).
    #[test]
    fn a_ticked_commit_is_its_specs_whatever_its_subject() {
        let (tmp, repo) = two_open_specs();
        write(&tmp.path().join("src/lib.rs"), "fn new() {}\n");
        write(
            &tmp.path().join("specs/022-a/tasks.md"),
            "## 1. Work\n\n- [x] do it\n",
        );
        commit_all(&repo, "123 - 022: x");

        let own = compute(&args("022-a", None), tmp.path()).unwrap();
        let other = compute(&args("034-b", None), tmp.path()).unwrap();
        for path in ["src/lib.rs", "specs/022-a/tasks.md"] {
            assert!(has(&own, path), "{path}: {:?}", own.scope);
            assert!(!has(&other, path), "{path}: {:?}", other.scope);
        }
        assert!(other.excluded.contains("src/lib.rs"));
    }

    /// The same code change committed with no tick carries no tag, the default
    /// template reading a leading `kind(scope)` alone, touches no spec directory and
    /// is listed by no plan, so no spec claims it (spec 083, AC12 and AC24) and it
    /// leaves every open spec's scope (spec 084, AC6).
    #[test]
    fn an_unticked_commit_under_the_same_subject_leaves_every_window() {
        let (tmp, repo) = two_open_specs();
        write(&tmp.path().join("src/lib.rs"), "fn new() {}\n");
        commit_all(&repo, "123 - 022: x");

        for feature in ["022-a", "034-b"] {
            let scope = compute(&args(feature, None), tmp.path()).unwrap();
            assert!(!has(&scope, "src/lib.rs"), "{feature}: {:?}", scope.scope);
            assert!(scope.excluded.contains("src/lib.rs"), "{feature}");
        }
    }

    /// A commit checking a box in each of two specs gives each of them a code path
    /// neither plan lists (spec 083, AC20).
    #[test]
    fn a_commit_checking_a_box_in_two_specs_gives_each_its_code() {
        let (tmp, repo) = two_open_specs();
        write(&tmp.path().join("src/lib.rs"), "fn new() {}\n");
        for dir in ["022-a", "034-b"] {
            write(
                &tmp.path().join(format!("specs/{dir}/tasks.md")),
                "## 1. Work\n\n- [x] do it\n",
            );
        }
        commit_all(&repo, "chore: x");

        for feature in ["022-a", "034-b"] {
            let scope = compute(&args(feature, None), tmp.path()).unwrap();
            assert!(has(&scope, "src/lib.rs"), "{feature}: {:?}", scope.scope);
        }
    }

    /// Of a commit checking a box of 022 and touching 034's directory, 034 reviews
    /// only its directory's files, whatever the message names (spec 083, AC20).
    #[test]
    fn a_claimant_whose_box_a_commit_does_not_check_takes_only_its_directory() {
        for message in ["chore: x", "fix(034): x"] {
            let (tmp, repo) = two_open_specs();
            write(&tmp.path().join("src/lib.rs"), "fn new() {}\n");
            write(
                &tmp.path().join("specs/022-a/tasks.md"),
                "## 1. Work\n\n- [x] do it\n",
            );
            write(&tmp.path().join("specs/034-b/notes.md"), "a reference\n");
            commit_all(&repo, message);

            let own = compute(&args("022-a", None), tmp.path()).unwrap();
            let other = compute(&args("034-b", None), tmp.path()).unwrap();
            assert!(has(&own, "src/lib.rs"), "{message}: {:?}", own.scope);
            assert!(!has(&own, "specs/034-b/notes.md"), "{message}");
            assert!(!has(&other, "src/lib.rs"), "{message}: {:?}", other.scope);
            assert!(other.excluded.contains("src/lib.rs"), "{message}");
            assert!(has(&other, "specs/034-b/notes.md"), "{message}");
        }
    }

    /// A code-only commit touching no spec directory gives the spec whose plan lists a
    /// path that path, and the spec its tag names a path no plan lists, so an
    /// untagged one leaves that path to the project record's review and a tagged one
    /// gives it to the tag's spec (spec 083, AC17 and AC27).
    #[test]
    fn a_tag_gives_its_spec_a_path_no_plan_lists() {
        for (message, tagged) in [("chore: x", false), ("feat(001): x", true)] {
            let (tmp, repo, _) = two_specs(&["src/listed.rs"], &[]);
            write(&tmp.path().join("src/listed.rs"), "fn l() {}\n");
            write(&tmp.path().join("src/other.rs"), "fn o() {}\n");
            commit_all(&repo, message);

            let scope = x(&tmp);
            assert!(has(&scope, "src/listed.rs"), "{message}: {:?}", scope.scope);
            assert_eq!(has(&scope, "src/other.rs"), tagged, "{message}");
            assert_eq!(
                scope.excluded.contains("src/other.rs"),
                !tagged,
                "{message}"
            );
            assert_eq!(
                scope.commits,
                Some(WindowCommits {
                    examined: 2,
                    unclaimed: usize::from(!tagged)
                }),
                "{message}"
            );
        }
    }

    /// With no box checked, 079's plan rule stands: a path one claimant's plan lists
    /// is that claimant's, and the other claimant's scope leaves it out.
    #[test]
    fn a_planned_path_of_an_unnamed_multi_spec_commit_goes_to_the_plan_naming_it() {
        let (tmp, repo, _) = two_specs(&["src/x.rs"], &[]);
        write(&tmp.path().join("specs/001-x/notes.md"), "x\n");
        write(&tmp.path().join("specs/002-y/notes.md"), "y\n");
        write(&tmp.path().join("src/x.rs"), "fn x() {}\n");
        commit_all(&repo, "chore: touches both specs and names neither");

        let (scope_x, scope_y) = (x(&tmp), y(&tmp));
        assert!(has(&scope_x, "src/x.rs"), "{:?}", scope_x.scope);
        assert!(!has(&scope_y, "src/x.rs"), "{:?}", scope_y.scope);
        assert!(scope_y.excluded.contains("src/x.rs"));
    }

    /// Commit an unchecked box in each `dirs` spec's `tasks.md`, so a later commit can
    /// check it.
    fn seed_open_boxes(tmp: &tempfile::TempDir, repo: &Repository, dirs: &[&str]) {
        for dir in dirs {
            write(
                &tmp.path().join(format!("specs/{dir}/tasks.md")),
                "- [ ] do it\n",
            );
        }
        commit_all(repo, "tasks: open boxes");
    }

    /// A spec whose box the commit does not check reviews only its own directory's
    /// files, even a code path its own plan lists, when another claimant's box is
    /// checked, whatever the subject names (spec 083, AC20).
    #[test]
    fn a_claimant_whose_box_a_commit_does_not_check_reviews_only_its_directory_whatever_its_plan_lists()
     {
        let (tmp, repo, _) = two_specs(&["src/code.rs"], &[]);
        seed_open_boxes(&tmp, &repo, &["002-y"]);
        write(&tmp.path().join("specs/001-x/notes.md"), "x\n");
        write(&tmp.path().join("specs/002-y/tasks.md"), "- [x] do it\n");
        write(&tmp.path().join("src/code.rs"), "fn c() {}\n");
        commit_all(&repo, "fix(001): touches 001's notes");

        let (scope_x, scope_y) = (x(&tmp), y(&tmp));
        assert!(has(&scope_x, "specs/001-x/notes.md"), "{:?}", scope_x.scope);
        assert!(!has(&scope_x, "src/code.rs"), "{:?}", scope_x.scope);
        assert!(scope_x.excluded.contains("src/code.rs"));
        assert!(has(&scope_y, "src/code.rs"), "{:?}", scope_y.scope);
    }

    #[test]
    fn an_unplanned_path_of_a_multi_spec_commit_naming_none_goes_to_every_claimant() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        write(&tmp.path().join("specs/001-x/notes.md"), "x\n");
        write(&tmp.path().join("specs/002-y/notes.md"), "y\n");
        write(&tmp.path().join("src/unplanned.rs"), "fn u() {}\n");
        commit_all(&repo, "chore: touches both specs and names neither");

        for scope in [x(&tmp), y(&tmp)] {
            assert!(has(&scope, "src/unplanned.rs"), "{:?}", scope.scope);
            assert!(!scope.excluded.contains("src/unplanned.rs"));
        }
    }

    /// A path in another claimant's directory is that claimant's alone, as a groom
    /// commit routing scenarios to several specs has it, whatever the subject names
    /// (spec 081).
    #[test]
    fn a_subject_naming_none_leaves_each_claimants_directory_to_it() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        write(&tmp.path().join("specs/001-x/scenarios/a.md"), "x\n");
        write(&tmp.path().join("specs/002-y/scenarios/b.md"), "y\n");
        write(&tmp.path().join("src/unplanned.rs"), "fn u() {}\n");
        commit_all(&repo, "groom: route two items");

        let (scope_x, scope_y) = (x(&tmp), y(&tmp));
        assert!(
            has(&scope_x, "specs/001-x/scenarios/a.md"),
            "{:?}",
            scope_x.scope
        );
        assert!(
            !has(&scope_x, "specs/002-y/scenarios/b.md"),
            "{:?}",
            scope_x.scope
        );
        assert!(scope_x.excluded.contains("specs/002-y/scenarios/b.md"));
        assert!(
            has(&scope_y, "specs/002-y/scenarios/b.md"),
            "{:?}",
            scope_y.scope
        );
        assert!(scope_y.excluded.contains("specs/001-x/scenarios/a.md"));
        for scope in [&scope_x, &scope_y] {
            assert!(has(scope, "src/unplanned.rs"), "{:?}", scope.scope);
        }

        write(&tmp.path().join("specs/002-y/scenarios/c.md"), "y\n");
        commit_all(&repo, "feat(001, 002): both named");
        let scope_x = x(&tmp);
        assert!(
            !has(&scope_x, "specs/002-y/scenarios/c.md"),
            "{:?}",
            scope_x.scope
        );
        assert!(scope_x.excluded.contains("specs/002-y/scenarios/c.md"));
    }

    /// A commit checking a box in each of two specs gives each the commit's code
    /// whichever plan lists it, outside the other's directory (spec 083, AC20).
    #[test]
    fn a_commit_checking_a_box_in_two_specs_gives_each_its_code_whatever_the_plans_list() {
        let (tmp, repo, _) = two_specs(&["src/x.rs"], &["src/y.rs"]);
        seed_open_boxes(&tmp, &repo, &["001-x", "002-y"]);
        for dir in ["001-x", "002-y"] {
            write(
                &tmp.path().join(format!("specs/{dir}/tasks.md")),
                "- [x] do it\n",
            );
        }
        write(&tmp.path().join("src/x.rs"), "fn x() {}\n");
        write(&tmp.path().join("src/y.rs"), "fn y() {}\n");
        commit_all(&repo, "chore: both");

        for scope in [x(&tmp), y(&tmp)] {
            assert!(has(&scope, "src/x.rs"), "{:?}", scope.scope);
            assert!(has(&scope, "src/y.rs"), "{:?}", scope.scope);
        }
    }

    /// The spec's own directory is its own, whatever its subject names and in what order.
    #[test]
    fn a_multi_spec_commit_gives_each_spec_its_own_directory() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        write(&tmp.path().join("specs/001-x/tasks.md"), "x\n");
        write(&tmp.path().join("specs/002-y/tasks.md"), "y\n");
        commit_all(&repo, "tasks(002, 001): both");

        let scope = x(&tmp);
        assert!(has(&scope, "specs/001-x/tasks.md"), "{:?}", scope.scope);
        assert!(scope.excluded.contains("specs/002-y/tasks.md"));
    }

    /// On a later review, so a first review's own files (spec 086, AC6) do not join.
    #[test]
    fn since_moves_only_the_start_and_the_scope_rule_still_applies() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        let start = change_with_tick(&tmp, &repo, "001-x", "src/before.rs", "feat(001): before");
        change_with_tick(&tmp, &repo, "002-y", "src/other.rs", "feat(002): its work");
        change_with_tick(&tmp, &repo, "001-x", "src/mine.rs", "feat(001): this spec");

        let scope = compute(&args("001-x", Some(&start)), tmp.path()).unwrap();
        assert_eq!(scope.diff_base, start);
        assert_eq!(scope.base_source, BaseSource::Since);
        assert!(has(&scope, "src/mine.rs"));
        assert!(scope.excluded.contains("src/other.rs"));
        assert!(!has(&scope, "src/before.rs"));
    }

    /// `--since` naming a commit off to the side of `HEAD`: a path only that
    /// side changed differs from the base, and no walked commit names it, so it
    /// has no claimant to leave it to and stays in scope. A review is recorded at
    /// `HEAD`, so no first review's owned files put the path back.
    #[test]
    fn a_changed_path_no_walked_commit_names_stays_in_scope() {
        let (tmp, repo) = reviewed_beside(&[], &[]);
        let main_tip = repo.head().unwrap().target().unwrap();
        let main_ref = repo.head().unwrap().name().unwrap().to_string();
        let side = change(&tmp, &repo, "src/old.rs", "feat(002): on a side branch");

        let mut checkout = git2::build::CheckoutBuilder::new();
        checkout.force().remove_untracked(true);
        repo.set_head_detached(main_tip).unwrap();
        repo.checkout_head(Some(&mut checkout)).unwrap();
        repo.reference(&main_ref, main_tip, true, "rewind").unwrap();
        repo.set_head(&main_ref).unwrap();

        let scope = compute(&args("001-x", Some(&side)), tmp.path()).unwrap();
        assert!(scope.ownership.is_none(), "a later review");
        assert_eq!(scope.modified_since, ["src/old.rs"]);
        assert!(has(&scope, "src/old.rs"), "{:?}", scope.scope);
        assert!(scope.excluded.is_empty(), "{:?}", scope.excluded);
    }

    #[test]
    fn uncommitted_work_joins_whole_even_on_another_specs_path() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change(&tmp, &repo, "src/other.rs", "feat(002): its work");
        write(&tmp.path().join("src/other.rs"), "fn edited() {}\n");
        write(&tmp.path().join("src/untracked.rs"), "fn new() {}\n");

        let scope = x(&tmp);
        assert!(has(&scope, "src/other.rs"), "{:?}", scope.scope);
        assert!(!scope.excluded.contains("src/other.rs"));
        assert!(has(&scope, "src/untracked.rs"), "{:?}", scope.scope);
    }

    /// 001-x with a clean review committed at `HEAD`, so only what changes after it
    /// can owe a review, and 002-y open with `plan_y`.
    fn reviewed_beside(plan_x: &[&str], plan_y: &[&str]) -> (tempfile::TempDir, Repository) {
        let (tmp, repo, _) = two_specs(plan_x, plan_y);
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&head_sha(&repo), "unread: []\n"),
        );
        commit_all(&repo, "review(001)");
        (tmp, repo)
    }

    /// Another session's uncommitted work on a path another open spec's plan holds, by
    /// name or by a pattern, leaves this spec's scope and owes it no review (spec 084,
    /// AC23), and stays in the scope of the spec whose plan holds it.
    #[test]
    fn an_uncommitted_path_another_open_plan_holds_leaves_the_scope_and_owes_no_review() {
        let (tmp, _repo) = reviewed_beside(&[], &["src/theirs.rs", "src/gen/*.rs"]);
        write(&tmp.path().join("src/theirs.rs"), "fn theirs() {}\n");
        write(&tmp.path().join("src/gen/a.rs"), "fn a() {}\n");

        let scope = x(&tmp);
        for path in ["src/theirs.rs", "src/gen/a.rs"] {
            assert!(!has(&scope, path), "{path}: {:?}", scope.scope);
            assert!(
                scope.excluded.contains(path),
                "{path}: {:?}",
                scope.excluded
            );
        }
        assert!(scope.owed_by.is_empty(), "{:?}", scope.owed_by);
        assert!(!scope.review_owed);

        let theirs = y(&tmp);
        assert!(has(&theirs, "src/theirs.rs"), "{:?}", theirs.scope);
        assert!(has(&theirs, "src/gen/a.rs"), "{:?}", theirs.scope);
    }

    /// Every other uncommitted path outside another spec's directory joins whole (066's
    /// scenario `review-scope-includes-uncommitted-work`): one no plan holds, one this
    /// spec's own plan holds too, and one only a `done` spec's plan holds.
    #[test]
    fn an_uncommitted_path_no_other_open_plan_holds_alone_joins_and_owes_a_review() {
        let (tmp, repo) = reviewed_beside(&["src/shared.rs"], &["src/shared.rs", "src/theirs.rs"]);
        write(&tmp.path().join("specs/002-y/spec.md"), &spec("done"));
        commit_all(&repo, "status(002): done");
        for path in ["src/unplanned.rs", "src/shared.rs", "src/theirs.rs"] {
            write(&tmp.path().join(path), "fn edited() {}\n");
        }

        let scope = x(&tmp);
        for path in ["src/unplanned.rs", "src/shared.rs", "src/theirs.rs"] {
            assert!(has(&scope, path), "{path}: {:?}", scope.scope);
            assert!(
                !scope.excluded.contains(path),
                "{path}: {:?}",
                scope.excluded
            );
            assert!(
                scope.owed_by.iter().any(|owed| owed == path),
                "{path}: {:?}",
                scope.owed_by
            );
        }
        assert!(scope.review_owed);
    }

    /// A `planned` spec's plan holds a path as an `in-progress` one's does.
    #[test]
    fn a_planned_specs_plan_holds_an_uncommitted_path_too() {
        let (tmp, repo) = reviewed_beside(&[], &["src/theirs.rs"]);
        write(&tmp.path().join("specs/002-y/spec.md"), &spec("planned"));
        commit_all(&repo, "status(002): back to planned");
        write(&tmp.path().join("src/theirs.rs"), "fn theirs() {}\n");

        let scope = x(&tmp);
        assert!(
            scope.excluded.contains("src/theirs.rs"),
            "{:?}",
            scope.excluded
        );
        assert!(!scope.review_owed);
    }

    /// A path this spec's own commit in the window changed stays in its scope though
    /// another open plan holds it and its uncommitted edit is another session's, or
    /// that commit's change would be read by no review (owner, 2026-11-25).
    #[test]
    fn an_uncommitted_edit_to_a_path_this_specs_commit_changed_stays_in_scope() {
        let (tmp, repo) = reviewed_beside(&[], &["src/shared.rs"]);
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/shared.rs",
            "feat(001): its own change",
        );
        write(&tmp.path().join("src/shared.rs"), "fn edited() {}\n");

        let scope = x(&tmp);
        assert!(has(&scope, "src/shared.rs"), "{:?}", scope.scope);
        assert!(!scope.excluded.contains("src/shared.rs"));
        assert!(scope.review_owed);
    }

    /// An uncommitted path under another spec's directory leaves this spec's scope for
    /// `excluded`, as the same path committed is that spec's by the directory rule (spec
    /// 084, scenario `uncommitted-paths-in-another-specs-directory`): under a `done` spec,
    /// which no plan rule reaches, one this spec's own plan names, an edit on top of that
    /// spec's committed change, a new file, and a branch-scoped spec's. This spec's own
    /// directory, and a spec-root file in no feature directory, still join.
    #[test]
    fn an_uncommitted_path_in_another_specs_directory_leaves_the_scope() {
        let (tmp, repo) = reviewed_beside(&["specs/002-y/plan.md"], &[]);
        write(&tmp.path().join("specs/002-y/spec.md"), &spec("done"));
        commit_all(&repo, "status(002): done");
        change(
            &tmp,
            &repo,
            "specs/002-y/tasks.md",
            "tasks(002): its own work",
        );
        write(
            &tmp.path().join("specs/002-y/spec.md"),
            &format!("{}\nEdited.\n", spec("done")),
        );
        write(&tmp.path().join("specs/abc.1-z/spec.md"), &spec("draft"));
        let theirs = [
            "specs/002-y/spec.md",
            "specs/002-y/plan.md",
            "specs/002-y/tasks.md",
            "specs/002-y/scenarios/new.md",
            "specs/abc.1-z/spec.md",
        ];
        for path in &theirs[1..4] {
            write(&tmp.path().join(path), "Edited.\n");
        }
        let ours = ["specs/001-x/tasks.md", "specs/inbox.md"];
        for path in ours {
            write(&tmp.path().join(path), "Edited.\n");
        }

        let scope = x(&tmp);
        for path in theirs {
            assert!(!has(&scope, path), "{path}: {:?}", scope.scope);
            assert!(
                scope.excluded.contains(path),
                "{path}: {:?}",
                scope.excluded
            );
        }
        for path in ours {
            assert!(has(&scope, path), "{path}: {:?}", scope.scope);
            assert!(
                !scope.excluded.contains(path),
                "{path}: {:?}",
                scope.excluded
            );
        }
        assert!(!scope.review_owed, "{:?}", scope.owed_by);
    }

    /// A first review, which also reads its plan's entries beyond the window, still leaves
    /// out an uncommitted path in another spec's directory its plan names. A file there
    /// this spec's own commit changed, the seed, which names no spec and gives 001 what its
    /// plan lists, is still read, as a first review reads each file its commits changed
    /// (spec 086, AC6).
    #[test]
    fn a_first_review_leaves_out_an_uncommitted_path_in_another_specs_directory() {
        let (tmp, _repo, _) = two_specs(&["specs/002-y/plan.md", "specs/002-y/tasks.md"], &[]);
        let (owned, theirs) = ("specs/002-y/plan.md", "specs/002-y/tasks.md");
        for path in [owned, theirs] {
            write(&tmp.path().join(path), "Edited.\n");
        }

        let scope = x(&tmp);
        assert!(scope.ownership.is_some(), "a first review");
        assert!(!has(&scope, theirs), "{:?}", scope.scope);
        assert!(scope.excluded.contains(theirs), "{:?}", scope.excluded);
        assert!(has(&scope, owned), "{:?}", scope.scope);
    }

    /// A directory carrying this spec's number is this spec under another slug, so its
    /// uncommitted work joins: the form decides, never the slug.
    #[test]
    fn an_uncommitted_path_under_this_specs_number_and_another_slug_joins() {
        let (tmp, _repo) = reviewed_beside(&[], &[]);
        write(&tmp.path().join("specs/001-renamed/notes.md"), "Notes.\n");

        let scope = x(&tmp);
        assert!(
            has(&scope, "specs/001-renamed/notes.md"),
            "{:?}",
            scope.scope
        );
        assert!(scope.excluded.is_empty(), "{:?}", scope.excluded);
    }

    /// A spec whose directory `parse_feature_dir` does not recognize leaves nothing to
    /// another spec, its uncommitted work included, as `attribute_window` leaves it nothing.
    #[test]
    fn an_unrecognized_specs_uncommitted_work_in_another_specs_directory_joins() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        write(&tmp.path().join("specs/notes/spec.md"), &spec("planned"));
        commit_all(&repo, "chore: notes planned");
        write(
            &tmp.path().join("specs/notes/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "chore: notes in progress");
        write(&tmp.path().join("specs/002-y/tasks.md"), "Edited.\n");

        let scope = compute(&args("notes", None), tmp.path()).unwrap();
        assert!(!scope.diff_base.is_empty(), "a window");
        assert!(has(&scope, "specs/002-y/tasks.md"), "{:?}", scope.scope);
        assert!(scope.excluded.is_empty(), "{:?}", scope.excluded);
    }

    /// A `spec.md` that is a link leaving the project is never read, so its spec holds
    /// nothing and the path stays (`BE-INPUT-004`).
    #[cfg(unix)]
    #[test]
    fn a_spec_whose_spec_md_leaves_the_project_holds_no_uncommitted_path() {
        let (tmp, _repo) = reviewed_beside(&[], &["src/theirs.rs"]);
        let outside = tempfile::tempdir().unwrap();
        write(&outside.path().join("spec.md"), &spec("in-progress"));
        let link = tmp.path().join("specs/002-y/spec.md");
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(outside.path().join("spec.md"), &link).unwrap();
        write(&tmp.path().join("src/theirs.rs"), "fn theirs() {}\n");

        let scope = x(&tmp);
        assert!(has(&scope, "src/theirs.rs"), "{:?}", scope.scope);
        assert!(!scope.excluded.contains("src/theirs.rs"));
    }

    /// An uncommitted deletion another open plan holds owes this spec no review, and one
    /// no other open plan holds still does (owner, 2026-11-25).
    #[test]
    fn an_uncommitted_deletion_owes_a_review_only_when_no_other_open_plan_holds_it() {
        let (tmp, _repo) = reviewed_beside(&[], &["src/old.rs"]);
        fs::remove_file(tmp.path().join("src/old.rs")).unwrap();
        let scope = x(&tmp);
        assert_eq!(scope.deleted, ["src/old.rs"]);
        assert!(scope.owed_by.is_empty(), "{:?}", scope.owed_by);
        assert!(!scope.review_owed);

        let (tmp, _repo) = reviewed_beside(&[], &[]);
        fs::remove_file(tmp.path().join("src/old.rs")).unwrap();
        let scope = x(&tmp);
        assert_eq!(scope.deleted, ["src/old.rs"]);
        assert_eq!(scope.owed_by, ["src/old.rs"]);
        assert!(scope.review_owed);
    }

    #[test]
    fn an_unchanged_plan_entry_stays_only_on_the_first_review() {
        let (tmp, repo, _) = two_specs(&["src/planned.rs", "src/touched.rs"], &[]);
        assert!(has(&x(&tmp), "src/planned.rs"));

        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change(&tmp, &repo, "src/touched.rs", "feat(001): the second pass");
        let scope = x(&tmp);
        assert!(!has(&scope, "src/planned.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/touched.rs"), "{:?}", scope.scope);
        assert_eq!(
            scope.plan_affected,
            ["src/planned.rs", "src/touched.rs"],
            "plan-affected keeps its meaning"
        );
    }

    /// A run that recorded a skipped pass or a budget stop is not a finished run: the
    /// next review is a first review again and keeps the plan entry the pass never read
    /// (spec 079, AC5, AC6).
    #[test]
    fn a_run_that_stopped_early_leaves_the_next_review_a_first_review() {
        for stopped in ["budget-stop: true\n", "skipped-passes: [quality]\n"] {
            let (tmp, repo, _) = two_specs(&["src/planned.rs", "src/touched.rs"], &[]);
            commit_record(
                &tmp,
                &repo,
                &format!("{DISPOSITIONS}{stopped}"),
                "2026-11-01T00:00:00Z",
            );
            change(&tmp, &repo, "src/touched.rs", "feat(001): the second pass");
            let scope = x(&tmp);
            assert!(
                has(&scope, "src/planned.rs"),
                "{stopped}: {:?}",
                scope.scope
            );
            assert_eq!(scope.ownership, Some(OwnershipState::Examined), "{stopped}");
        }
    }

    /// A finished run is followed by a review that drops the unchanged plan entry,
    /// and names no ownership.
    #[test]
    fn a_finished_run_leaves_the_next_review_a_later_one() {
        let (tmp, repo, _) = two_specs(&["src/planned.rs", "src/touched.rs"], &[]);
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change(&tmp, &repo, "src/touched.rs", "feat(001): the second pass");
        let scope = x(&tmp);
        assert!(!has(&scope, "src/planned.rs"), "{:?}", scope.scope);
        assert_eq!(scope.ownership, None);
    }

    /// A record naming no run records no review, as the gate reads it.
    #[test]
    fn a_record_with_no_run_is_a_first_review_and_owes_one() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        write(
            &tmp.path().join("specs/001-x/plan.md"),
            "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n\
             | `src/planned.rs` | Edit |\n",
        );
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &format!(
                "---\nspec: 001-x\nlast-run: null\nmust-violations: 0\nblocking: false\n{DISPOSITIONS}---\n"
            ),
        );
        commit_all(&repo, "chore: seed");

        let scope = x(&tmp);
        assert!(has(&scope, "src/planned.rs"), "{:?}", scope.scope);
        assert!(scope.review_owed);

        // With nothing outside the spec's directory, the record is all that
        // could say no review is owed, and it names no run.
        write(&tmp.path().join("specs/001-x/plan.md"), "# Plan\n");
        commit_all(&repo, "docs(001): a plan with no files");
        let scope = x(&tmp);
        assert_eq!(
            scope.scope,
            [
                "specs/001-x/plan.md",
                "specs/001-x/review.md",
                "specs/001-x/spec.md"
            ]
        );
        assert!(scope.review_owed);
    }

    /// After a first commit no spec claims, 001-x planning `src/planned.rs`, whose own
    /// commits before its move into `in-progress` added `src/early.rs` and
    /// `src/shared.rs` and added then removed `src/gone.rs`, beside 002-y's commit
    /// adding `src/theirs.rs`; 002-y's plan holds `plan_y`. Returns that first commit,
    /// which holds neither spec.
    fn owned_before_the_window(plan_y: &[&str]) -> (tempfile::TempDir, Repository, String) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("README.md"), "# Project\n");
        let first = commit_all(&repo, "chore: the project");
        let plan = |entries: &[&str]| {
            let rows: Vec<String> = entries
                .iter()
                .map(|entry| format!("| `{entry}` | Edit |\n"))
                .collect();
            format!(
                "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n{}",
                rows.concat()
            )
        };
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("planned"));
        write(
            &tmp.path().join("specs/001-x/plan.md"),
            &plan(&["src/planned.rs"]),
        );
        commit_all(&repo, "docs(001): the spec");
        write(
            &tmp.path().join("specs/002-y/spec.md"),
            &spec("in-progress"),
        );
        write(&tmp.path().join("specs/002-y/plan.md"), &plan(plan_y));
        commit_all(&repo, "docs(002): the spec");
        for file in ["src/early.rs", "src/shared.rs", "src/gone.rs"] {
            write(&tmp.path().join(file), "fn early() {}\n");
        }
        write(
            &tmp.path().join("specs/001-x/tasks.md"),
            "- [x] early work\n",
        );
        commit_all(&repo, "feat(001): early work");
        change_with_tick(&tmp, &repo, "002-y", "src/theirs.rs", "feat(002): its work");
        fs::remove_file(tmp.path().join("src/gone.rs")).unwrap();
        write(
            &tmp.path().join("specs/001-x/tasks.md"),
            "- [x] early work\n- [x] drop gone\n",
        );
        commit_all(&repo, "fix(001): drop gone");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): planned -> in-progress");
        (tmp, repo, first)
    }

    /// A spec's first review reads each file its own commits changed, outside the window
    /// and its plan too, whoever else changed it since, and nothing another spec's commit
    /// alone changed or that is gone (spec 086, AC6). A later review reads what changed.
    #[test]
    fn a_first_review_reads_each_file_the_specs_commits_changed() {
        let (tmp, repo, _) = owned_before_the_window(&[]);
        change_with_tick(
            &tmp,
            &repo,
            "002-y",
            "src/shared.rs",
            "feat(002): its change",
        );

        let scope = x(&tmp);
        for path in ["src/early.rs", "src/shared.rs", "src/planned.rs"] {
            assert!(has(&scope, path), "{path}: {:?}", scope.scope);
        }
        assert!(
            !scope.excluded.contains("src/shared.rs"),
            "{:?}",
            scope.excluded
        );
        assert!(!has(&scope, "src/theirs.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "src/gone.rs"), "{:?}", scope.scope);
        assert!(
            !scope.modified_since.contains(&"src/early.rs".to_string()),
            "the file must predate the window: {:?}",
            scope.modified_since
        );
        assert_eq!(
            (scope.ownership, scope.ownership_reason),
            (Some(OwnershipState::Examined), None)
        );
        let result = run(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.ownership, Some(OwnershipState::Examined));
        assert!(
            result
                .scope
                .is_some_and(|scope| scope.contains(&"src/early.rs".to_string()))
        );

        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/later.rs",
            "feat(001): the second pass",
        );
        let scope = x(&tmp);
        assert!(!has(&scope, "src/early.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/later.rs"), "{:?}", scope.scope);
        assert_eq!((scope.ownership, scope.ownership_reason), (None, None));
        assert_eq!(
            run(&args("001-x", None), tmp.path()).unwrap().ownership,
            None
        );
    }

    /// A history cut short, as in a shallow clone, cannot say what the spec's commits
    /// changed: a first review then holds its plan's entries and window alone, and says
    /// why, never reading as a complete scope (spec 086, AC6).
    #[test]
    fn a_cut_history_gives_a_first_review_its_plan_alone_and_says_so() {
        let (tmp, _repo, first) = owned_before_the_window(&[]);
        assert!(has(&x(&tmp), "src/early.rs"));
        fs::write(tmp.path().join(".git/shallow"), format!("{first}\n")).unwrap();

        let scope = x(&tmp);
        assert_eq!(
            scope.base_source,
            BaseSource::Reopen,
            "the window is placed"
        );
        assert!(has(&scope, "src/planned.rs"), "{:?}", scope.scope);
        assert!(!has(&scope, "src/early.rs"), "{:?}", scope.scope);
        assert_eq!(scope.ownership, Some(OwnershipState::NotExamined));
        let reason = scope.ownership_reason.unwrap();
        assert!(reason.contains("--unshallow"), "{reason}");
    }

    /// An owned file another open spec's plan holds, with uncommitted edits, is read on
    /// the first review, as a file its own commit in the window changed would be (spec
    /// 084, AC23).
    #[test]
    fn a_first_review_reads_an_owned_file_another_open_plan_holds() {
        let (tmp, _repo, _) = owned_before_the_window(&["src/early.rs"]);
        write(&tmp.path().join("src/early.rs"), "fn edited() {}\n");

        let scope = x(&tmp);
        assert!(has(&scope, "src/early.rs"), "{:?}", scope.scope);
        assert!(
            !scope.excluded.contains("src/early.rs"),
            "{:?}",
            scope.excluded
        );
    }

    /// A run's own uncommitted record does not make its second write a later
    /// review, or a run's two denominators would disagree.
    #[test]
    fn an_uncommitted_record_keeps_a_first_review_a_first_review() {
        let (tmp, _repo, _) = two_specs(&["src/planned.rs"], &[]);
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(DISPOSITIONS, "2026-11-01T00:00:00Z"),
        );
        assert!(has(&x(&tmp), "src/planned.rs"));
    }

    #[test]
    fn a_plan_file_only_another_specs_commit_changed_moves_to_that_spec() {
        let (tmp, repo, _) = two_specs(&["src/planned.rs"], &[]);
        change_with_tick(
            &tmp,
            &repo,
            "002-y",
            "src/planned.rs",
            "feat(002): its change",
        );

        let scope = x(&tmp);
        assert!(!has(&scope, "src/planned.rs"), "{:?}", scope.scope);
        assert!(scope.excluded.contains("src/planned.rs"));
    }

    const DISPOSITIONS: &str =
        "dispositions:\n  fixed: 0\n  deferred: 0\n  waived: 0\n  undispositioned: 0\n";

    /// A spec reopened by `edit`, with a clean review record from before the reopen.
    fn reopened_with_a_record(edit: &str) -> ReviewScope {
        reopened_with(DISPOSITIONS, edit)
    }

    /// A spec whose Acceptance Criteria section is `criteria`, reopened by a plan
    /// edit alone, under a clean review record carrying `fields` (066 task 27).
    fn reopened_with_criteria(criteria: &str, fields: &str) -> ReviewScope {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let with = |status: &str| format!("{}\n## Acceptance Criteria\n\n{criteria}", spec(status));
        write(&tmp.path().join("specs/001-x/spec.md"), &with("done"));
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(&format!("{DISPOSITIONS}{fields}"), "2026-10-01T00:00:00Z"),
        );
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &with("in-progress"),
        );
        write(&tmp.path().join("specs/001-x/plan.md"), "edited\n");
        commit_all(&repo, "docs(001): the reopening's edit");
        x(&tmp)
    }

    /// A record's `criteria-verdicts` holding each of `texts` judged met.
    fn verdicts_for(texts: &[(&str, Option<&str>)]) -> String {
        let mut rows = String::from("criteria-verdicts:\n");
        for (text, label) in texts {
            let criterion = crate::schema::primitives::AcceptanceCriterion {
                checked: true,
                text: (*text).to_string(),
                label: label.map(str::to_string),
            };
            let digest = crate::primitives::criterion_verdicts::digest(&criterion);
            rows.push_str("  - digest: ");
            rows.push_str(&digest);
            rows.push('\n');
        }
        rows
    }

    /// A window of artifacts alone owes no review while each criterion is ticked and
    /// judged met with its current text, and owes one while any is unticked, reworded
    /// since its verdict, or under a record from before the field, naming each.
    #[test]
    fn an_artifact_only_window_owes_a_review_while_a_criterion_is_unjudged() {
        let judged = verdicts_for(&[("AC1: One holds.", Some("AC1"))]);
        let clean = reopened_with_criteria("- [x] AC1: One holds.\n", &judged);
        assert!(!clean.review_owed, "{:?}", clean.owed_by);
        assert_eq!(clean.criteria_owing, Vec::<String>::new());
        for (criteria, fields, owing) in [
            (
                "- [x] AC1: One holds.\n- [ ] AC2: Two holds.\n",
                judged.as_str(),
                "AC2",
            ),
            ("- [x] AC1: One holds now.\n", judged.as_str(), "AC1"),
            ("- [x] AC1: One holds.\n", "", "AC1"),
        ] {
            let scope = reopened_with_criteria(criteria, fields);
            assert!(scope.review_owed, "{criteria}");
            assert_eq!(scope.criteria_owing, [owing], "{criteria}");
            assert!(scope.owed_by.is_empty(), "{:?}", scope.owed_by);
        }
    }

    /// The result names each owing criterion and its count, and leaves both out when
    /// none owes a review.
    #[test]
    fn the_result_names_each_criterion_owing_a_review() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &format!(
                "{}\n## Acceptance Criteria\n\n- [ ] AC1: One.\n",
                spec("in-progress")
            ),
        );
        commit_all(&repo, "chore: seed");
        let value = serde_json::to_value(run(&args("001-x", None), tmp.path()).unwrap()).unwrap();
        assert_eq!(value["criteria-owing"], serde_json::json!(["AC1"]));
        assert_eq!(value["criteria-owing-count"], 1);
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        let value = serde_json::to_value(run(&args("001-x", None), tmp.path()).unwrap()).unwrap();
        assert!(value.get("criteria-owing").is_none(), "{value}");
        assert!(value.get("criteria-owing-count").is_none(), "{value}");
    }

    /// Past the read size the owing criteria move to the lists file with the other
    /// lists, their count staying inline (066 task 27).
    #[test]
    fn past_the_read_size_the_owing_criteria_are_in_the_lists_file() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &format!(
                "{}\n## Acceptance Criteria\n\n- [ ] AC1: One.\n",
                spec("in-progress")
            ),
        );
        commit_all(&repo, "chore: seed");
        read_size(&tmp, 10);
        let result = run(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        let value = serde_json::to_value(&result).unwrap();
        assert!(value.get("criteria-owing").is_none(), "{value}");
        assert_eq!(value["criteria-owing-count"], 1);
        let file: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(tmp.path().join(result.lists_file.unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(file["criteria-owing"], serde_json::json!(["AC1"]));
    }

    /// Where [`owed_at_with`] leaves code under the spec.
    #[derive(Clone, Copy, Debug)]
    enum Code {
        Absent,
        Committed,
        Uncommitted,
    }

    /// 001-x at `status` with `criteria`, its record carrying `fields` committed beside
    /// it unless `fields` is `None`, then `src/a.rs` written by a commit touching 001's
    /// `tasks.md` or left uncommitted, as `code` says (084 scenario `review-owed-on-a-done-spec`).
    fn owed_at_with(
        status: &str,
        criteria: &str,
        fields: Option<&str>,
        code: Code,
    ) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &format!("{}\n## Acceptance Criteria\n\n{criteria}", spec(status)),
        );
        if let Some(fields) = fields {
            write(
                &tmp.path().join("specs/001-x/review.md"),
                &record(fields, "2026-10-01T00:00:00Z"),
            );
        }
        commit_all(&repo, "chore: seed");
        if !matches!(code, Code::Absent) {
            write(&tmp.path().join("src/a.rs"), "fn a() {}\n");
        }
        if matches!(code, Code::Committed) {
            // The commit is 001-x's by its directory: it touches that directory (spec 083, AC20).
            write(&tmp.path().join("specs/001-x/tasks.md"), "- [x] the code\n");
            commit_all(&repo, "fix(001): the code");
        }
        tmp
    }

    /// `owed-at` says when an owed review runs: before `done` below it; at a `done`
    /// spec's next reopening when its owing criteria alone owe it, ticked or not; and
    /// now when code owes it, committed or not, or the record is absent or holds what
    /// only a review clears (084 scenario `review-owed-on-a-done-spec`).
    #[test]
    fn owed_at_says_when_the_owed_review_runs() {
        let verdicts = verdicts_for(&[("AC1: One holds.", Some("AC1"))]);
        let judged = format!("{DISPOSITIONS}{verdicts}");
        let (met, reworded) = ("- [x] AC1: One holds.\n", "- [x] AC1: One holds now.\n");
        let unticked = "- [x] AC1: One holds.\n- [ ] AC2: Two holds.\n";
        // `held` has no `dispositions:` map, so it holds `done` until a review runs.
        let (clean, held) = (Some(judged.as_str()), Some(verdicts.as_str()));
        let cases = [
            (
                "in-progress",
                reworded,
                clean,
                Code::Absent,
                OwedAt::BeforeDone,
            ),
            ("done", reworded, clean, Code::Absent, OwedAt::NextReopening),
            ("done", unticked, clean, Code::Absent, OwedAt::NextReopening),
            ("done", met, clean, Code::Committed, OwedAt::Now),
            ("done", reworded, clean, Code::Committed, OwedAt::Now),
            ("done", met, clean, Code::Uncommitted, OwedAt::Now),
            ("done", met, held, Code::Absent, OwedAt::Now),
            ("done", met, None, Code::Absent, OwedAt::Now),
        ];
        for (status, criteria, fields, code, expected) in cases {
            let scope = x(&owed_at_with(status, criteria, fields, code));
            let case = format!("{status} {criteria:?} {code:?} record {}", fields.is_some());
            assert!(scope.review_owed, "{case}");
            assert_eq!(scope.owed_at, Some(expected), "{case}");
        }
    }

    /// `owed-at` is absent while no review is owed, and inline past the read size while
    /// one is (084 scenario `review-owed-on-a-done-spec`).
    #[test]
    fn owed_at_is_absent_unless_a_review_is_owed_and_inline_in_either_form() {
        let verdicts = verdicts_for(&[("AC1: One holds.", Some("AC1"))]);
        let judged = format!("{DISPOSITIONS}{verdicts}");
        let met = "- [x] AC1: One holds.\n";
        let tmp = owed_at_with("done", met, Some(&judged), Code::Absent);
        let value = serde_json::to_value(run(&args("001-x", None), tmp.path()).unwrap()).unwrap();
        assert_eq!(value["review-owed"], false, "{value}");
        assert!(value.get("owed-at").is_none(), "{value}");
        let reworded = "- [x] AC1: One holds now.\n";
        let tmp = owed_at_with("done", reworded, Some(&judged), Code::Absent);
        read_size(&tmp, 10);
        let result = run(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        let value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["owed-at"], "next-reopening", "{value}");
    }

    /// The criterion a review judged met, before a sweep respells its path.
    const JUDGED: &str = "`docs/a.md` names the reference file.";
    /// [`JUDGED`] as the sweep `docs/a.md` → `docs/b/a.md` leaves it.
    const SWEPT: &str = "`docs/b/a.md` names the reference file.";

    /// 001-x `done`, its AC1 reading `judged` and judged met as [`JUDGED`] by a run
    /// whose record is committed with it, beside 002-y and 003-z naming `docs/a.md`;
    /// then one commit writing each of `after`, a path from the project root and its
    /// new text, the spec's own criterion by `after_ac1` (066 task 32).
    fn judged_then(judged: &str, after_ac1: &str, after: &[(&str, &str)]) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let with = |criterion: &str| {
            format!(
                "{}\n## Acceptance Criteria\n\n- [x] AC1: {criterion}\n",
                spec("done")
            )
        };
        write(&tmp.path().join("specs/001-x/spec.md"), &with(judged));
        for other in ["specs/002-y/spec.md", "specs/003-z/spec.md"] {
            write(
                &tmp.path().join(other),
                &format!("{}\nSee `docs/a.md`.\n", spec("done")),
            );
        }
        let verdict = verdicts_for(&[(&format!("AC1: {JUDGED}"), Some("AC1"))]);
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(&format!("{DISPOSITIONS}{verdict}"), "2026-10-01T00:00:00Z"),
        );
        commit_all(&repo, "review(001)");
        write(&tmp.path().join("specs/001-x/spec.md"), &with(after_ac1));
        for (path, text) in after {
            write(&tmp.path().join(path), text);
        }
        commit_all(&repo, "docs: a sweep");
        tmp
    }

    /// The other two specs as the sweep `docs/a.md` → `docs/b/a.md` leaves them.
    fn swept_elsewhere() -> Vec<(&'static str, String)> {
        ["specs/002-y/spec.md", "specs/003-z/spec.md"]
            .into_iter()
            .map(|path| (path, format!("{}\nSee `docs/b/a.md`.\n", spec("done"))))
            .collect()
    }

    /// A ticked criterion whose text a repo-wide sweep alone changed since the run that
    /// judged it keeps its verdict, so a window of artifacts owes no review; one
    /// reworded by a rewrite no other file carries owes one, and so does one whose
    /// sweep left its judged text unjudged (066 task 32).
    #[test]
    fn a_criterion_a_sweep_alone_changed_keeps_its_verdict() {
        let others = swept_elsewhere();
        let after: Vec<(&str, &str)> = others.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let swept = x(&judged_then(JUDGED, SWEPT, &after));
        assert_eq!(swept.criteria_owing, Vec::<String>::new());
        assert!(!swept.review_owed, "{:?}", swept.owed_by);

        // Same token count, but `reference` → `manifest` is rewritten in this file alone.
        let reworded = x(&judged_then(
            JUDGED,
            "`docs/a.md` names the manifest file.",
            &after,
        ));
        assert_eq!(reworded.criteria_owing, ["AC1"]);
        assert!(reworded.review_owed);

        // The text the run judged is not the one its record holds a verdict for.
        let unjudged = x(&judged_then(
            "`docs/a.md` names the reference files.",
            "`docs/b/a.md` names the reference files.",
            &after,
        ));
        assert_eq!(unjudged.criteria_owing, ["AC1"]);
    }

    /// A sweep's exemption is earned from what was committed: an edit left uncommitted
    /// over a committed sweep, a criterion with no label to find its judged text by,
    /// and a run whose record was never committed each owe a review (066 task 32).
    #[test]
    fn a_criterion_owes_a_review_where_the_sweep_cannot_vouch_for_it() {
        let others = swept_elsewhere();
        let after: Vec<(&str, &str)> = others.iter().map(|(p, t)| (*p, t.as_str())).collect();

        // The sweep committed elsewhere, its rewrite of AC1 left on disk alone.
        let tmp = judged_then(JUDGED, JUDGED, &after);
        let spec_path = spec_path_of(&tmp);
        let committed = fs::read_to_string(&spec_path).unwrap();
        write(&spec_path, &committed.replace(JUDGED, SWEPT));
        assert_eq!(x(&tmp).criteria_owing, ["AC1"]);

        let tmp = judged_then(JUDGED, SWEPT, &after);
        let unlabelled = fs::read_to_string(spec_path_of(&tmp))
            .unwrap()
            .replace("- [x] AC1: ", "- [x] ");
        write(&spec_path_of(&tmp), &unlabelled);
        let repo = Repository::open(tmp.path()).unwrap();
        commit_all(&repo, "docs: the label goes");
        assert_eq!(x(&tmp).criteria_owing, ["#0"]);

        // The record on disk only: no commit finishes the run that judged AC1.
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let with = |criterion: &str| {
            format!(
                "{}\n## Acceptance Criteria\n\n- [x] AC1: {criterion}\n",
                spec("done")
            )
        };
        write(&tmp.path().join("specs/001-x/spec.md"), &with(JUDGED));
        for (path, _) in &after {
            write(
                &tmp.path().join(path),
                &format!("{}\nSee `docs/a.md`.\n", spec("done")),
            );
        }
        commit_all(&repo, "chore: seed");
        write(&tmp.path().join("specs/001-x/spec.md"), &with(SWEPT));
        for (path, text) in &after {
            write(&tmp.path().join(path), text);
        }
        commit_all(&repo, "docs: a sweep");
        let verdict = verdicts_for(&[(&format!("AC1: {JUDGED}"), Some("AC1"))]);
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(&format!("{DISPOSITIONS}{verdict}"), "2026-10-01T00:00:00Z"),
        );
        assert_eq!(x(&tmp).criteria_owing, ["AC1"]);
    }

    /// A history cut short, as in a shallow clone, cannot say which run judged a
    /// criterion, so a swept one owes a review rather than nothing (066 task 32).
    #[test]
    fn a_history_cut_short_leaves_a_swept_criterion_owing() {
        let others = swept_elsewhere();
        let after: Vec<(&str, &str)> = others.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let tmp = judged_then(JUDGED, SWEPT, &after);
        let record = load_review_record(&tmp.path().join("specs/001-x"));
        let full = super::super::criterion_verdicts::owing_in(
            tmp.path(),
            "specs/001-x",
            record.as_present(),
        )
        .unwrap();
        assert_eq!(full, Vec::<String>::new());
        let repo = Repository::open(tmp.path()).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap().id();
        fs::write(tmp.path().join(".git/shallow"), format!("{head}\n")).unwrap();
        let cut = super::super::criterion_verdicts::owing_in(
            tmp.path(),
            "specs/001-x",
            record.as_present(),
        )
        .unwrap();
        assert_eq!(cut, ["AC1"]);
    }

    /// A criterion a sweep alone changed keeps its verdict only while ticked: an
    /// unticked one owes a review whatever its verdict was (066 task 32, scenario
    /// `criteria-are-verified-in-review`).
    #[test]
    fn an_unticked_swept_criterion_still_owes() {
        let others = swept_elsewhere();
        let after: Vec<(&str, &str)> = others.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let tmp = judged_then(JUDGED, SWEPT, &after);
        let unticked = fs::read_to_string(spec_path_of(&tmp))
            .unwrap()
            .replace("- [x] AC1", "- [ ] AC1");
        write(&spec_path_of(&tmp), &unticked);
        let repo = Repository::open(tmp.path()).unwrap();
        commit_all(&repo, "docs: untick");
        assert_eq!(x(&tmp).criteria_owing, ["AC1"]);
    }

    fn spec_path_of(tmp: &tempfile::TempDir) -> std::path::PathBuf {
        tmp.path().join("specs/001-x/spec.md")
    }

    /// A spec reopened by `edit`, with a review record carrying `fields`.
    fn reopened_with(fields: &str, edit: &str) -> ReviewScope {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(fields, "2026-10-01T00:00:00Z"),
        );
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        write(&tmp.path().join(edit), "edited\n");
        commit_all(&repo, "docs(001): the reopening's edit");
        x(&tmp)
    }

    /// A contract edited after a run digested it and committed with that run's record:
    /// the window starts after the edit, so without this the next run refreshes the
    /// digest with the contract unread. The record
    /// at `HEAD` decides, so a run's two writes agree, and its commit clears it
    /// (spec 079).
    #[test]
    fn a_contract_changed_before_the_window_joins_the_scope() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let dir = tmp.path().join("specs/001-x");
        write(&dir.join("spec.md"), &spec("done"));
        write(&dir.join("scenarios/s.md"), "# S\n");
        let sha = commit_all(&repo, "chore: seed");
        let digest = |at: &str, sha: &str| {
            let contracts = crate::primitives::analyze_subjects::subject_digest(
                &dir,
                crate::primitives::analyze_subjects::is_review_contract,
            );
            let mut rows = String::new();
            for (path, value) in &contracts.digests {
                rows.extend(["  ", path, ": ", value, "\n"]);
            }
            record(
                &format!("{DISPOSITIONS}reviewed-against: {sha}\nreviewed-digest:\n{rows}"),
                at,
            )
        };
        write(
            &dir.join("review.md"),
            &digest("2026-10-01T00:00:00Z", &sha),
        );
        write(&dir.join("scenarios/s.md"), "# S, changed\n");
        commit_all(&repo, "review(001): the run, and an edit after it read");
        write(&dir.join("spec.md"), &spec("in-progress"));
        let reopen = commit_all(&repo, "status(001): reopen");

        let contract = "specs/001-x/scenarios/s.md";
        let scope = x(&tmp);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(has(&scope, contract), "{:?}", scope.scope);
        // It joins the scope of a review that runs, and owes none (spec 081).
        assert!(!scope.review_owed);
        assert!(!scope.modified_since.iter().any(|path| path == contract));

        write(
            &dir.join("review.md"),
            &digest("2026-11-01T00:00:00Z", &reopen),
        );
        assert!(
            has(&x(&tmp), contract),
            "the run's second write reads the same scope"
        );

        commit_all(&repo, "review(001): the next run");
        assert!(!has(&x(&tmp), contract));
    }

    /// A contract owes no review (spec 081), so a slug moving it owes none, and the
    /// moved contract stays in the scope of a review that runs.
    #[test]
    fn a_rename_alone_owes_no_review() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let dir = tmp.path().join("specs/001-x");
        write(&dir.join("spec.md"), &spec("done"));
        write(&dir.join("scenarios/s.md"), "# S\n");
        let sha = commit_all(&repo, "chore: seed");
        let contracts = crate::primitives::analyze_subjects::subject_digest(
            &dir,
            crate::primitives::analyze_subjects::is_review_contract,
        );
        let mut rows = String::new();
        for (path, value) in &contracts.digests {
            rows.extend(["  ", path, ": ", value, "\n"]);
        }
        write(
            &dir.join("review.md"),
            &record(
                &format!("{DISPOSITIONS}reviewed-against: {sha}\nreviewed-digest:\n{rows}"),
                "2026-10-01T00:00:00Z",
            ),
        );
        commit_all(&repo, "review(001): the run");
        write(&dir.join("spec.md"), &spec("in-progress"));
        commit_all(&repo, "status(001): reopen");
        rename_x(&tmp, &repo);
        let scope = compute(&args("001-renamed", None), tmp.path()).unwrap();
        assert!(
            scope
                .scope
                .iter()
                .any(|path| path == "specs/001-renamed/scenarios/s.md"),
            "{:?}",
            scope.scope
        );
        assert_eq!(scope.owed_by, Vec::<String>::new());
        assert!(!scope.review_owed, "{:?}", scope.scope);
    }

    /// The list is read from `HEAD`, under the slug `HEAD` holds, so a rename not yet
    /// committed keeps what a finding names in scope.
    #[test]
    fn a_path_left_open_survives_an_uncommitted_rename() {
        // A plan naming no file, and a finding on a file only 002's commit changed, so
        // only the record at `HEAD` can put it in scope: a record missed under the new
        // slug reads as a first review, which takes the plan's files and the spec's own
        // (spec 086, AC6), and `src/old.rs`, the seed's, is one of those.
        let (tmp, repo, _) = two_specs(&[], &[]);
        change(&tmp, &repo, "src/theirs.rs", "feat(002): its work");
        change(&tmp, &repo, "src/a.rs", "feat(001): the code");
        let fields = format!("{DISPOSITIONS}open-findings:\n  - src/theirs.rs\n");
        commit_record(&tmp, &repo, &fields, "2026-11-01T00:00:00Z");
        fs::rename(
            tmp.path().join("specs/001-x"),
            tmp.path().join("specs/001-renamed"),
        )
        .unwrap();
        let scope = compute(&args("001-renamed", None), tmp.path()).unwrap();
        assert!(scope.ownership.is_none(), "the record at `HEAD` was read");
        assert!(has(&scope, "src/theirs.rs"), "{:?}", scope.scope);
    }

    /// Reverting the run that replaced the one the reopening carried restores a run from
    /// before the reopen, so the window starts where that run ended.
    #[test]
    fn restoring_a_run_from_before_the_reopening_starts_where_it_ended() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let dir = tmp.path().join("specs/001-x");
        write(&dir.join("spec.md"), &spec("done"));
        let carried = "2026-10-01T00:00:00Z";
        write(&dir.join("review.md"), &record(DISPOSITIONS, carried));
        let parent = commit_all(&repo, "chore: seed");
        write(&dir.join("spec.md"), &spec("in-progress"));
        write(&tmp.path().join("src/a.rs"), "a\n");
        commit_all(&repo, "feat(001): code with the reopen");
        write(
            &dir.join("review.md"),
            &record(DISPOSITIONS, "2026-11-01T00:00:00Z"),
        );
        commit_all(&repo, "review(001): a run");
        write(&dir.join("review.md"), &record(DISPOSITIONS, carried));
        commit_all(&repo, "revert: the run");

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::LastReview);
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
        assert!(scope.review_owed);
    }

    /// A run the reopening carried in with its loop open, and finished here, is a finish
    /// here, so the window starts at the commit finishing it.
    #[test]
    fn a_run_carried_open_and_finished_here_moves_the_start() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let dir = tmp.path().join("specs/001-x");
        write(&dir.join("spec.md"), &spec("done"));
        let stamp = "2026-10-01T00:00:00Z";
        write(
            &dir.join("review.md"),
            &record(&format!("{DISPOSITIONS}fix-rounds-open: true\n"), stamp),
        );
        commit_all(&repo, "chore: seed");
        write(&dir.join("spec.md"), &spec("in-progress"));
        commit_all(&repo, "status(001): reopen");
        write(&dir.join("review.md"), &record(DISPOSITIONS, stamp));
        let finished = commit_all(&repo, "review(001): the run's last write");

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, finished);
        assert_eq!(scope.base_source, BaseSource::LastReview);
    }

    /// Reverting away the only run leaves no earlier review, whatever history once held.
    #[test]
    fn a_record_reverted_away_starts_at_the_reopen() {
        let (tmp, repo, parent) = two_specs(&[], &[]);
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): the work");
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        fs::remove_file(tmp.path().join("specs/001-x/review.md")).unwrap();
        commit_all(&repo, "revert: the run");

        let scope = x(&tmp);
        assert_eq!(scope.diff_base, parent);
        assert_eq!(scope.base_source, BaseSource::Reopen);
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
    }

    /// A staging spec renamed before its fold is still one spec, so what it committed
    /// under its old slug comes along.
    #[test]
    fn a_staging_spec_renamed_before_its_fold_brings_its_commits() {
        let (tmp, repo) = done_upstream();
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        fs::rename(
            tmp.path().join("specs/1234.1-foo"),
            tmp.path().join("specs/1234.1-bar"),
        )
        .unwrap();
        commit_all(&repo, "spec(1234.1): a new slug");
        fs::remove_dir_all(tmp.path().join("specs/1234.1-bar")).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "fold(1234.1): into 001");

        let scope = x(&tmp);
        assert!(has(&scope, "src/s.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/t.rs"), "{:?}", scope.scope);
    }

    /// A rename is no removal, so a staging spec renamed, then taken to `done`, then folded
    /// brings what the same fold with no rename does.
    #[test]
    fn a_staging_spec_renamed_then_done_is_a_spec_that_reached_done() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        stage(&tmp, &repo, "in-progress", Some("001-x"));
        fs::rename(
            tmp.path().join("specs/1234.1-foo"),
            tmp.path().join("specs/1234.1-bar"),
        )
        .unwrap();
        commit_all(&repo, "spec(1234.1): a new slug");
        write(
            &tmp.path().join("specs/1234.1-bar/spec.md"),
            &staging_spec("done", Some("001-x")),
        );
        commit_all(&repo, "status(1234.1): done");
        fs::remove_dir_all(tmp.path().join("specs/1234.1-bar")).unwrap();
        commit_all(&repo, "fold(1234.1): into 001");

        let scope = x(&tmp);
        assert!(!has(&scope, "src/s.rs"), "{:?}", scope.scope);
    }

    /// A plan's pattern in scope holds the file it matches, so a stored finding there
    /// did not go unread.
    #[test]
    fn a_file_under_a_scope_pattern_reads_as_read() {
        let tmp = tempfile::tempdir().unwrap();
        write(&tmp.path().join("src/b.rs"), "b\n");
        write(&tmp.path().join("lib/c.rs"), "c\n");
        let scope = RunScope::Known {
            read: BTreeSet::new(),
            plan: PlanEntries::new(&["src/*.rs".to_string()]),
        };
        assert_eq!(scope.why_unread("src/b.rs", tmp.path()), None);
        assert!(scope.why_unread("lib/c.rs", tmp.path()).is_some());
    }

    /// A stored entry's path is committed text, so one that leaves the project is never
    /// probed and reads as gone, whether it leaves by a `..`, an absolute form or a linked
    /// directory, while a file inside and a link that stays inside still read as on disk
    /// (`BE-INPUT-004`; 022's plan §Path arguments, *Paths drawn from committed text*).
    #[cfg(unix)]
    #[test]
    fn a_stored_path_leaving_the_project_is_never_probed() {
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("project");
        write(&project.join("src/a.rs"), "a\n");
        write(&tmp.path().join("outside/secret.txt"), "s\n");
        std::os::unix::fs::symlink(tmp.path().join("outside"), project.join("link")).unwrap();
        std::os::unix::fs::symlink("src/a.rs", project.join("inner.rs")).unwrap();
        let absolute = tmp.path().join("outside/secret.txt");

        for leaving in [
            "../outside/secret.txt",
            "link/secret.txt",
            absolute.to_str().unwrap(),
        ] {
            assert!(!still_on_disk(&project, leaving), "{leaving}");
        }
        assert!(still_on_disk(&project, "src/a.rs"));
        assert!(still_on_disk(&project, "inner.rs"));

        let scope = RunScope::Known {
            read: BTreeSet::new(),
            plan: PlanEntries::new(&[]),
        };
        assert_eq!(scope.why_unread("link/secret.txt", &project), None);
        assert!(scope.why_unread("src/a.rs", &project).is_some());
    }

    /// A changed path holding a pattern character is the path it is: only a plan's
    /// entries are read as patterns, so a window adding `src/{a}.rs` says nothing
    /// about `src/a.rs`, which no run read, and a stored finding there is kept
    /// (QUAL-DELEG-001).
    #[test]
    fn a_changed_path_holding_a_brace_names_only_itself() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/a.rs",
            "feat(001): before the review",
        );
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change_with_tick(
            &tmp,
            &repo,
            "001-x",
            "src/{a}.rs",
            "feat(001): after the review",
        );

        let scope = RunScope::resolve(Some("001-x"), None, tmp.path());
        assert_eq!(scope.why_unread("src/{a}.rs", tmp.path()), None);
        assert!(scope.why_unread("src/a.rs", tmp.path()).is_some());
    }

    #[test]
    fn a_reopening_that_changed_only_text_owes_no_review() {
        for edit in ["specs/001-x/plan.md", "specs/001-x/tasks.md"] {
            assert!(!reopened_with_a_record(edit).review_owed, "{edit}");
        }
    }

    /// The gate holds these until a review runs, so calling none owed would leave
    /// `/review` stopping on what the gate asks for.
    #[test]
    fn a_record_the_gate_holds_owes_a_review_whatever_the_window_holds() {
        let held = [
            String::new(),
            format!("{DISPOSITIONS}fix-rounds-open: true\n"),
            format!("{DISPOSITIONS}not-re-read: 1\n"),
            format!("{DISPOSITIONS}should-violations: 1\n"),
        ];
        for fields in &held {
            assert!(
                reopened_with(fields, "specs/001-x/plan.md").review_owed,
                "{fields}"
            );
        }
    }

    /// A spec with a clean review record, reopened by a commit deleting `gone`.
    fn reopened_deleting(gone: &str) -> ReviewScope {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        write(&tmp.path().join(gone), "there\n");
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(DISPOSITIONS, "2026-10-01T00:00:00Z"),
        );
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        std::fs::remove_file(tmp.path().join(gone)).unwrap();
        commit_all(&repo, "fix(001): the reopening deletes it");
        x(&tmp)
    }

    #[test]
    fn a_reopening_deleting_code_owes_a_review_and_deleting_a_contract_does_not() {
        let code = reopened_deleting("src/old.rs");
        assert_eq!(code.deleted, ["src/old.rs"]);
        assert!(code.review_owed);
        let contract = reopened_deleting("specs/001-x/scenarios/a.md");
        assert_eq!(contract.deleted, ["specs/001-x/scenarios/a.md"]);
        assert!(!contract.review_owed, "{:?}", contract.owed_by);
    }

    #[test]
    fn a_reopening_deleting_only_text_of_its_own_owes_no_review() {
        assert!(!reopened_deleting("specs/001-x/research.md").review_owed);
    }

    /// Another spec's deletion is that spec's change, as the scope's rule has it.
    #[test]
    fn another_specs_deletion_owes_this_spec_no_review() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        write(&tmp.path().join("src/theirs.rs"), "theirs\n");
        commit_all(&repo, "chore: seed theirs");
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-10-01T00:00:00Z");
        std::fs::remove_file(tmp.path().join("src/theirs.rs")).unwrap();
        write(&tmp.path().join("specs/002-y/notes.md"), "notes\n");
        commit_all(&repo, "fix(002): it deletes its file");
        let scope = x(&tmp);
        assert!(!scope.review_owed, "{:?}", scope.scope);
    }

    /// A contract changed before the flip lies outside the window, and the digest reads
    /// as stale, so the contract joins the scope; it owes no review (spec 081).
    #[test]
    fn a_stale_digest_puts_its_contract_in_scope_and_owes_no_review() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        write(&tmp.path().join("specs/001-x/scenarios/a.md"), "first\n");
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(
                &format!("{DISPOSITIONS}reviewed-digest:\n  scenarios/a.md: 0000\n"),
                "2026-10-01T00:00:00Z",
            ),
        );
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): reopen");
        let scope = x(&tmp);
        assert_eq!(
            scope.scope,
            ["specs/001-x/scenarios/a.md", "specs/001-x/spec.md"]
        );
        assert!(!scope.review_owed);
    }

    /// A contract gone before the flip is in neither the window nor the scope, and the
    /// digest reads as stale; a stale digest owes no review (spec 081).
    #[test]
    fn a_stale_digest_whose_contract_is_gone_owes_no_review() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(
                &format!("{DISPOSITIONS}reviewed-digest:\n  scenarios/gone.md: 0000\n"),
                "2026-10-01T00:00:00Z",
            ),
        );
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): reopen");
        let scope = x(&tmp);
        assert_eq!(scope.scope, ["specs/001-x/spec.md"]);
        assert!(scope.owed_by.is_empty(), "{:?}", scope.owed_by);
        assert!(!scope.review_owed);
    }

    /// A review reads code and an analysis the artifacts (spec 081): a reopening that
    /// changed code owes a review, and one that changed only a scenario or the data
    /// model owes none.
    #[test]
    fn a_reopening_that_changed_code_owes_a_review_and_a_contract_edit_does_not() {
        assert!(reopened_with_a_record("src/code.rs").review_owed);
        for edit in ["specs/001-x/scenarios/a.md", "specs/001-x/data-model.md"] {
            let scope = reopened_with_a_record(edit);
            assert!(!scope.review_owed, "{edit}: {:?}", scope.owed_by);
        }
    }

    /// `.ductus/`, `AGENTS.md` and `CLAUDE.md` are artifacts beside the spec root; a
    /// path that only resembles one is code (spec 081).
    #[test]
    fn an_artifact_outside_the_spec_root_owes_no_review_and_code_does() {
        for edit in [".ductus/reference/review.md", "AGENTS.md", "CLAUDE.md"] {
            assert!(!reopened_with_a_record(edit).review_owed, "{edit}");
        }
        for edit in ["docs/guide.md", "sub/AGENTS.md", "README.md"] {
            assert!(reopened_with_a_record(edit).review_owed, "{edit}");
        }
    }

    /// A configured spec root is the artifact set's root: its contents owe no review,
    /// and a `specs/` directory beside it is code (spec 081).
    #[test]
    fn a_configured_spec_root_is_the_artifact_root() {
        let reopened = |edit: &str| {
            let tmp = tempfile::tempdir().unwrap();
            let repo = Repository::init(tmp.path()).unwrap();
            write(
                &tmp.path().join(".ductus/config.toml"),
                "[paths]\nspecs-root = \"reqs\"\n",
            );
            write(&tmp.path().join("reqs/001-x/spec.md"), &spec("done"));
            write(
                &tmp.path().join("reqs/001-x/review.md"),
                &record(DISPOSITIONS, "2026-10-01T00:00:00Z"),
            );
            commit_all(&repo, "chore: seed");
            write(&tmp.path().join("reqs/001-x/spec.md"), &spec("in-progress"));
            write(&tmp.path().join(edit), "edited\n");
            commit_all(&repo, "docs(001): the reopening's edit");
            compute(&args("001-x", None), tmp.path()).unwrap()
        };
        assert!(!reopened("reqs/001-x/scenarios/a.md").review_owed);
        assert!(!reopened("reqs/rules/x.md").review_owed);
        assert!(reopened("specs/x.md").review_owed);
    }

    /// In a project inside a repository subdirectory the artifact set is read from the
    /// project root (spec 081).
    #[test]
    fn a_subdirectory_project_reads_its_artifacts_from_the_project_root() {
        let reopened = |edit: &str| {
            let tmp = tempfile::tempdir().unwrap();
            let (repo, project) = git_fixture::subdirectory_project(tmp.path());
            write(&project.join("specs/001-x/spec.md"), &spec("done"));
            write(
                &project.join("specs/001-x/review.md"),
                &record(DISPOSITIONS, "2026-10-01T00:00:00Z"),
            );
            commit_all(&repo, "chore: seed");
            write(&project.join("specs/001-x/spec.md"), &spec("in-progress"));
            write(&project.join(edit), "edited\n");
            commit_all(&repo, "docs(001): the reopening's edit");
            compute(&args("001-x", None), &project).unwrap()
        };
        assert!(!reopened("specs/001-x/scenarios/a.md").review_owed);
        assert!(!reopened("AGENTS.md").review_owed);
        assert!(reopened("src/code.rs").review_owed);
    }

    /// A code commit carrying no tag, touching no spec directory and listed by no
    /// open spec's plan leaves an open spec's scope and owes it no review: it is
    /// reviewed under the project record (spec 084, AC6; spec 083, AC27).
    /// The window still counts it.
    #[test]
    fn a_code_commit_naming_no_spec_leaves_an_open_specs_scope() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(DISPOSITIONS, "2026-10-01T00:00:00Z"),
        );
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): reopen");
        assert!(!x(&tmp).review_owed);
        write(&tmp.path().join("src/unnamed.rs"), "fn u() {}\n");
        commit_all(&repo, "feat: implement");
        let scope = x(&tmp);
        assert!(!has(&scope, "src/unnamed.rs"), "{:?}", scope.scope);
        assert!(scope.excluded.contains("src/unnamed.rs"));
        assert!(!scope.review_owed, "{:?}", scope.owed_by);
        assert_eq!(scope.commits.map(|commits| commits.unclaimed), Some(1));
    }

    /// No other spec's review record changes that, whatever it states it read or left
    /// unread: 081's crediting (its AC13 and AC14) is gone with the rule it served.
    #[test]
    fn another_specs_record_neither_keeps_nor_credits_an_unclaimed_path() {
        for extra in [
            "unread: []\n",
            "unread:\n  - src/x.rs\n",
            "",
            "unread: []\nskipped-passes: [security]\n",
        ] {
            let (tmp, repo, _) = two_specs(&[], &[]);
            let before = commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
            let chore = change(&tmp, &repo, "src/x.rs", "chore: pin a tool");
            write(
                &tmp.path().join("specs/002-y/review.md"),
                &format!(
                    "---\nspec: 002-y\nlast-run: 2026-11-02T00:00:00Z\nreviewed-against: {chore}\n\
                     diff-base: {before}\nmust-violations: 0\nblocking: false\n{DISPOSITIONS}{extra}---\n\n# Review\n"
                ),
            );
            commit_all(&repo, "review(002)");
            let scope = x(&tmp);
            assert!(!has(&scope, "src/x.rs"), "{extra:?}: {:?}", scope.scope);
            assert!(scope.excluded.contains("src/x.rs"), "{extra:?}");
            assert!(!scope.review_owed, "{extra:?}: {:?}", scope.owed_by);
        }
    }

    /// A path an unclaimed commit changed comes back once a commit of the spec's own
    /// changes it: what a commit gave the spec outweighs what one left to others.
    #[test]
    fn a_later_change_of_the_specs_own_brings_an_unclaimed_path_back() {
        let (tmp, repo, _) = two_specs(&[], &[]);
        commit_record(&tmp, &repo, DISPOSITIONS, "2026-11-01T00:00:00Z");
        change(&tmp, &repo, "src/x.rs", "chore: pin a tool");
        change_with_tick(&tmp, &repo, "001-x", "src/x.rs", "fix(001): pin it again");
        let scope = x(&tmp);
        assert!(has(&scope, "src/x.rs"), "{:?}", scope.scope);
        assert!(scope.review_owed);
    }

    /// Another spec's directory is that spec's change, whether a multi-spec commit
    /// or uncommitted work put it in the window: a multi-spec commit leaves the path to that
    /// spec's directory (spec 081), and uncommitted work there leaves too (spec 084, AC23).
    #[test]
    fn a_path_in_another_specs_directory_owes_no_review() {
        for edit in ["specs/002-y/analysis.md", "specs/002-y/scenarios/z.md"] {
            let scope = reopened_with_a_record(edit);
            assert!(scope.excluded.contains(edit), "{:?}", scope.scope);
            assert!(!scope.review_owed, "{edit}");
        }

        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(DISPOSITIONS, "2026-10-01T00:00:00Z"),
        );
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): reopen");
        write(&tmp.path().join("specs/002-y/spec.md"), "uncommitted\n");
        assert!(!x(&tmp).review_owed);
    }

    /// Everything under the spec root is an artifact, a rule file and the inbox
    /// included: it is what an analysis reads, and owes no review (spec 081).
    #[test]
    fn a_path_under_the_spec_root_that_is_in_no_spec_owes_no_review() {
        for edit in [
            "specs/rules/x.md",
            "specs/inbox.md",
            "specs/not-a-spec/x.md",
        ] {
            assert!(!reopened_with_a_record(edit).review_owed, "{edit}");
        }
    }

    #[test]
    fn a_review_is_owed_with_no_record_whatever_the_window_holds() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "status(001): reopen");
        assert!(x(&tmp).review_owed);
    }

    #[test]
    fn a_project_in_a_subdirectory_excludes_by_project_relative_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let (repo, project) = git_fixture::subdirectory_project(tmp.path());
        write(&project.join("specs/001-x/spec.md"), &spec("planned"));
        write(&project.join("specs/002-y/spec.md"), &spec("planned"));
        commit_all(&repo, "chore: seed");
        write(&project.join("specs/001-x/spec.md"), &spec("in-progress"));
        commit_all(&repo, "status(001): start");
        write(&project.join("specs/002-y/plan.md"), "plan\n");
        write(&project.join("src/theirs.rs"), "fn t() {}\n");
        write(&tmp.path().join("other/x.rs"), "fn x() {}\n");
        commit_all(&repo, "chore: touches 002 and the neighbour");

        let scope = compute(&args("001-x", None), &project).unwrap();
        assert!(scope.excluded.contains("specs/002-y/plan.md"));
        assert!(scope.excluded.contains("src/theirs.rs"));
        assert!(!scope.modified_since.iter().any(|p| p.contains("other/")));
    }

    #[test]
    fn a_plan_entry_names_a_path_as_the_corpus_writes_them() {
        let plan = PlanEntries::new(&[
            "src/exact.rs".to_string(),
            "runtime/tests/".to_string(),
            "framework/commands/*.md".to_string(),
            "docs/**".to_string(),
            "specs/065-x/{plan.md, tasks.md}".to_string(),
            "scripts/{a,b}-*.sh".to_string(),
            "file?.txt".to_string(),
            "src/{unclosed".to_string(),
        ]);
        for hit in [
            "src/exact.rs",
            "runtime/tests/deep/er.rs",
            "framework/commands/review.md",
            "docs/a/b.md",
            "specs/065-x/tasks.md",
            "scripts/b-lint.sh",
            "file1.txt",
            "src/{unclosed",
        ] {
            assert!(plan.names(hit), "{hit}");
        }
        for miss in [
            "src/exact.rs.bak",
            "src/exactXrs",
            "runtime/testsuite.rs",
            "framework/commands/sub/review.md",
            "specs/065-x/spec.md",
            "scripts/c-lint.sh",
            "file12.txt",
            "dir/file1.txt",
        ] {
            assert!(!plan.names(miss), "{miss}");
        }
    }

    /// A path held in scope is not probed through a link leaving the project:
    /// it stays where it was (`BE-INPUT-004`; 022 task 42).
    #[cfg(unix)]
    #[test]
    fn a_path_through_a_link_outside_the_project_is_not_held_in_scope() {
        let repo = tempfile::tempdir().unwrap();
        write(&repo.path().join("here.md"), "x\n");
        let _outside = crate::primitives::outward::dir(repo.path(), "linked", |dir| {
            std::fs::write(dir.join("there.md"), "y\n").unwrap();
        });
        let paths = ["here.md".to_string(), "linked/there.md".to_string()];
        let mut scope = BTreeSet::new();
        let mut excluded = BTreeSet::new();
        hold_in_scope(paths.iter(), repo.path(), &mut scope, &mut excluded);
        assert_eq!(scope.into_iter().collect::<Vec<_>>(), ["here.md"]);
    }

    /// Another claimant's `plan.md` that is a link leaving the project is not
    /// read to decide whose a path of a commit checking no box is: the path is
    /// unplanned there, and goes to every claimant (`BE-INPUT-004`; 022
    /// task 42).
    #[cfg(unix)]
    #[test]
    fn another_claimants_plan_linked_outside_the_project_is_not_read() {
        let (tmp, repo, _) = two_specs(&["src/x.rs"], &[]);
        let plan = fs::read_to_string(tmp.path().join("specs/001-x/plan.md")).unwrap();
        fs::remove_file(tmp.path().join("specs/001-x/plan.md")).unwrap();
        let _outside = crate::primitives::outward::file(tmp.path(), "specs/001-x/plan.md", &plan);
        write(&tmp.path().join("specs/001-x/notes.md"), "x\n");
        write(&tmp.path().join("specs/002-y/notes.md"), "y\n");
        write(&tmp.path().join("src/x.rs"), "fn x() {}\n");
        commit_all(&repo, "chore: touches both specs and names neither");

        let scope_y = y(&tmp);
        assert!(has(&scope_y, "src/x.rs"), "{:?}", scope_y.scope);
    }

    // -- spec 081, AC15 and AC16: what each commit's rule leaves out ------

    const ACME: &str = "[host]\nproject = \"acme\"\n";

    /// The code `scope` holds: its paths outside the project's artifacts, which stay
    /// in a scope beside the code they describe.
    fn code_in(scope: &ReviewScope) -> Vec<&str> {
        scope
            .scope
            .iter()
            .map(String::as_str)
            .filter(|path| !is_project_artifact(path, "specs"))
            .collect()
    }
    const GENERATED: &str = "[[review.exempt-paths]]\npath = \"src/generated/\"\nreason = \"generated by the build, never hand-edited\"\n";

    /// 001-x, `done` with a clean record carrying `fields`, reopened by `steps`: each
    /// a configuration after `[host] project = "acme"` and a path, written and
    /// committed with a checked box in 001's `tasks.md`.
    fn reopened_under(fields: &str, steps: &[(&str, &str)]) -> (tempfile::TempDir, ReviewScope) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record(fields, "2026-10-01T00:00:00Z"),
        );
        write(&tmp.path().join(".ductus/config.toml"), ACME);
        commit_all(&repo, "chore: seed");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        for (i, (config, path)) in steps.iter().enumerate() {
            write(
                &tmp.path().join(".ductus/config.toml"),
                &format!("{ACME}{config}"),
            );
            write(&tmp.path().join(path), &format!("edit {i}\n"));
            // Each step is 001-x's by its directory: it touches that directory (spec 083, AC20).
            let tasks = tmp.path().join("specs/001-x/tasks.md");
            let held = fs::read_to_string(&tasks).unwrap_or_default();
            write(&tasks, &format!("{held}- [x] step {i}\n"));
            commit_all(&repo, &format!("feat(001): step {i}"));
        }
        let scope = x(&tmp);
        (tmp, scope)
    }

    #[test]
    fn an_unpinned_installer_path_leaves_the_scope_and_a_pinned_one_owes_a_review() {
        let command = ".claude/commands/acme/review.md";
        let (_tmp, scope) = reopened_under(DISPOSITIONS, &[("", command)]);
        assert!(!scope.review_owed, "{:?}", scope.owed_by);
        assert!(!scope.scope.contains(&command.to_owned()));
        assert!(scope.excluded.contains(command));
        assert_eq!(scope.left_out.installed, [command.to_owned()].into());
        let pinned = format!("[pinned]\nfiles = [\"{command}\"]\n");
        let (_tmp, scope) = reopened_under(DISPOSITIONS, &[(&pinned, command)]);
        assert!(scope.review_owed);
        assert!(scope.scope.contains(&command.to_owned()));
        assert_eq!(scope.left_out.installed, BTreeSet::new());
    }

    #[test]
    fn an_exempt_entry_leaves_out_what_it_names_and_keeps_the_rest() {
        let (tmp, scope) = reopened_under(DISPOSITIONS, &[(GENERATED, "src/generated/a.rs")]);
        assert!(!scope.review_owed, "{:?}", scope.owed_by);
        assert!(scope.excluded.contains("src/generated/a.rs"));
        let result = run(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(
            result.exempt_paths,
            Some(vec![crate::schema::primitives::ExemptPathCount {
                path: "src/generated/".into(),
                count: 1,
            }])
        );
        assert_eq!(
            (result.exempt_paths_count, result.installed_path_count),
            (1, 0)
        );
        let (_tmp, scope) = reopened_under(
            DISPOSITIONS,
            &[(GENERATED, "src/generated/a.rs"), (GENERATED, "src/b.rs")],
        );
        assert!(scope.review_owed);
        assert_eq!(code_in(&scope), ["src/b.rs"]);
    }

    #[test]
    fn a_malformed_entry_in_the_working_tree_halts() {
        let (tmp, _) = reopened_under(DISPOSITIONS, &[("", "src/b.rs")]);
        write(
            &tmp.path().join(".ductus/config.toml"),
            &format!(
                "{ACME}[[review.exempt-paths]]\npath = \"src/{{a\"\nreason = \"an unclosed brace in this pattern\"\n"
            ),
        );
        let halted = compute(&args("001-x", None), tmp.path()).unwrap_err();
        assert!(
            matches!(halted, PrimitiveError::InvalidExemptPath { index: 0, .. }),
            "{halted}"
        );
    }

    #[test]
    fn a_path_one_commit_exempts_and_a_later_commits_tree_does_not_is_still_owed() {
        let (_tmp, scope) = reopened_under(
            DISPOSITIONS,
            &[
                (GENERATED, "src/generated/a.rs"),
                ("", "src/generated/a.rs"),
            ],
        );
        assert!(scope.review_owed);
        assert_eq!(code_in(&scope), ["src/generated/a.rs"]);
        assert_eq!(scope.left_out.exempt_counts(), []);
    }

    #[test]
    fn an_uncommitted_change_is_judged_by_the_working_trees_rule() {
        let (tmp, _) = reopened_under(DISPOSITIONS, &[("", "src/b.rs")]);
        write(
            &tmp.path().join(".ductus/config.toml"),
            &format!("{ACME}{GENERATED}"),
        );
        write(&tmp.path().join("src/generated/c.rs"), "uncommitted\n");
        let scope = x(&tmp);
        assert!(scope.excluded.contains("src/generated/c.rs"));
        assert_eq!(code_in(&scope), ["src/b.rs"]);
    }

    #[test]
    fn an_open_finding_on_an_exempt_path_is_held_in_scope() {
        let fields = format!("{DISPOSITIONS}open-findings:\n  - src/generated/a.rs\n");
        let (_tmp, scope) = reopened_under(&fields, &[(GENERATED, "src/generated/a.rs")]);
        assert!(scope.review_owed);
        assert!(scope.scope.contains(&"src/generated/a.rs".to_owned()));
        assert_eq!(scope.left_out.exempt_counts(), []);
    }

    /// A first review neither re-adds an installer-written or exempt plan entry, which
    /// the working tree's rule judges, nor a file the spec's commits changed that
    /// their trees left out (spec 081).
    #[test]
    fn a_first_reviews_held_files_re_add_no_installer_written_or_exempt_path() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(
            &tmp.path().join(".ductus/config.toml"),
            &format!("{ACME}{GENERATED}"),
        );
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("planned"));
        write(
            &tmp.path().join("specs/001-x/plan.md"),
            "# Plan\n\n## Affected Files\n\n| File | Action | Purpose |\n| --- | --- | --- |\n\
             | `src/generated/planned.rs` | Create | x |\n| `src/c.rs` | Create | x |\n",
        );
        commit_all(&repo, "plan(001): planned");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        write(&tmp.path().join("src/generated/b.rs"), "b\n");
        write(&tmp.path().join(".claude/commands/acme/x.md"), "x\n");
        write(&tmp.path().join("src/c.rs"), "c\n");
        commit_all(&repo, "feat(001): the work");
        let scope = x(&tmp);
        assert!(scope.ownership.is_some(), "a first review");
        assert_eq!(code_in(&scope), ["src/c.rs"], "{:?}", scope.excluded);
        assert_eq!(
            scope.left_out.installed,
            [".claude/commands/acme/x.md".to_owned()].into()
        );
        assert_eq!(
            scope.left_out.exempt_counts(),
            [crate::schema::primitives::ExemptPathCount {
                path: "src/generated/".into(),
                count: 2,
            }]
        );
    }

    /// A first review reads no plan entry that leaves the project, and `plan-affected`
    /// still reports it, since it says what the plan lists (spec 022 plan §Path arguments).
    #[test]
    fn a_first_review_keeps_a_plan_entry_that_leaves_the_project_out_of_scope() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("planned"));
        write(
            &tmp.path().join("specs/001-x/plan.md"),
            &plan_listing(&["../outside/a.rs", "src/c.rs"]),
        );
        commit_all(&repo, "plan(001): planned");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        write(&tmp.path().join("src/c.rs"), "c\n");
        commit_all(&repo, "feat(001): the work");
        let scope = x(&tmp);
        assert!(scope.ownership.is_some(), "a first review");
        assert!(!has(&scope, "../outside/a.rs"), "{:?}", scope.scope);
        assert!(has(&scope, "src/c.rs"), "{:?}", scope.scope);
        assert!(
            scope.plan_affected.contains(&"../outside/a.rs".to_owned()),
            "{:?}",
            scope.plan_affected
        );
    }

    /// A first review judges each file the spec's commits changed by those commits'
    /// own trees (spec 081, AC15): a later unpin or entry drops none an earlier
    /// commit held as code, and a later pin brings back none it left out. Each edit
    /// lies before the window, so only the first review's held files can read it.
    #[test]
    fn a_first_reviews_files_are_judged_by_the_trees_of_the_commits_that_changed_them() {
        let hook = ".githooks/ductus-pre-commit";
        let pin = format!("[pinned]\nfiles = [\"{hook}\"]\n");
        let first_review = |at_edit: &str, after: &str, path: &str| {
            let tmp = tempfile::tempdir().unwrap();
            let repo = Repository::init(tmp.path()).unwrap();
            write(
                &tmp.path().join(".ductus/config.toml"),
                &format!("{ACME}{at_edit}"),
            );
            write(&tmp.path().join("specs/001-x/spec.md"), &spec("planned"));
            write(&tmp.path().join(path), "edited\n");
            commit_all(&repo, "feat(001): an edit while planned");
            write(
                &tmp.path().join(".ductus/config.toml"),
                &format!("{ACME}{after}"),
            );
            write(
                &tmp.path().join("specs/001-x/spec.md"),
                &spec("in-progress"),
            );
            commit_all(&repo, "status(001): start");
            let scope = x(&tmp);
            assert!(scope.ownership.is_some(), "a first review");
            assert!(!scope.modified_since.contains(&path.to_owned()));
            (tmp, scope)
        };
        let (_tmp, unpinned) = first_review(&pin, "", hook);
        assert!(
            unpinned.scope.contains(&hook.to_owned()),
            "{:?}",
            unpinned.scope
        );
        assert_eq!(unpinned.left_out.installed, BTreeSet::new());
        let (_tmp, pinned) = first_review("", &pin, hook);
        assert!(
            !pinned.scope.contains(&hook.to_owned()),
            "{:?}",
            pinned.scope
        );
        assert_eq!(pinned.left_out.installed, [hook.to_owned()].into());
        let (_tmp, entry) = first_review("", GENERATED, "src/generated/a.rs");
        assert_eq!(code_in(&entry), ["src/generated/a.rs"]);
        assert_eq!(entry.left_out.exempt_counts(), []);
    }

    /// One path two commits' trees exempt under different entries is counted once,
    /// so the per-entry counts sum to the paths exempted (spec 081, Edge Cases),
    /// and so when the configuration the result ends at holds it to be code, which
    /// leaves it under the entry it was first met under rather than moving it.
    #[test]
    fn a_path_two_trees_exempt_under_different_entries_is_counted_once() {
        let glob = "[[review.exempt-paths]]\npath = \"src/generated/*.rs\"\nreason = \"rust sources this fixture exempts\"\n";
        let (_tmp, scope) = reopened_under(
            DISPOSITIONS,
            &[
                (GENERATED, "src/generated/a.rs"),
                (glob, "src/generated/a.rs"),
            ],
        );
        assert!(scope.excluded.contains("src/generated/a.rs"));
        let counts = scope.left_out.exempt_counts();
        assert_eq!(
            counts.iter().map(|entry| entry.count).sum::<usize>(),
            1,
            "{counts:?}"
        );
        let (_tmp, scope) = reopened_under(
            DISPOSITIONS,
            &[
                (GENERATED, "src/generated/a.rs"),
                (glob, "src/generated/a.rs"),
                ("", "specs/001-x/plan.md"),
            ],
        );
        assert!(scope.excluded.contains("src/generated/a.rs"));
        let counts = scope.left_out.exempt_counts();
        assert_eq!(
            counts.iter().map(|entry| entry.count).collect::<Vec<_>>(),
            [1],
            "ending at a configuration that holds the path to be code: {counts:?}"
        );
    }

    /// A path commits' trees exempt under different entries is counted under the
    /// entry of the configuration the result ends at when that configuration also
    /// exempts it, not under the newest commit's (spec 081, Edge Cases).
    #[test]
    fn a_path_trees_leave_out_differently_is_counted_under_the_ending_configurations_entry() {
        let glob = "[[review.exempt-paths]]\npath = \"src/generated/*.rs\"\nreason = \"rust sources this fixture exempts\"\n";
        let (_tmp, scope) = reopened_under(
            DISPOSITIONS,
            &[
                (GENERATED, "src/generated/a.rs"),
                (glob, "src/generated/a.rs"),
                (GENERATED, "specs/001-x/plan.md"),
            ],
        );
        assert!(scope.excluded.contains("src/generated/a.rs"));
        assert_eq!(
            scope.left_out.exempt_counts(),
            [crate::schema::primitives::ExemptPathCount {
                path: "src/generated/".into(),
                count: 1,
            }]
        );
    }

    /// What a fold brought is judged by the rule of the commit that brought it (spec
    /// 081, AC15): a hook pinned when the staging spec edited it stays code after a
    /// later unpin, and one unpinned then is left out after a later pin.
    #[test]
    fn a_folds_brought_paths_are_judged_by_the_commits_that_brought_them() {
        let hook = ".githooks/ductus-pre-commit";
        let pin = format!("[pinned]\nfiles = [\"{hook}\"]\n");
        let folded = |at_bringing: &str, after: &str| {
            let (tmp, repo) = done_upstream();
            write(
                &tmp.path().join(".ductus/config.toml"),
                &format!("{ACME}{at_bringing}"),
            );
            write(
                &tmp.path().join("specs/1234.1-foo/spec.md"),
                &staging_spec("in-progress", Some("001-x")),
            );
            commit_all(&repo, "spec: staging");
            change_with_tick(
                &tmp,
                &repo,
                "1234.1-foo",
                hook,
                "feat(1234.1): the hook edited",
            );
            write(
                &tmp.path().join(".ductus/config.toml"),
                &format!("{ACME}{after}"),
            );
            commit_all(&repo, "chore: configure");
            remove_staging(&tmp, true);
            commit_all(&repo, "fold(1234.1): into 001-x");
            let scope = x(&tmp);
            (tmp, scope)
        };
        let (_tmp, unpinned) = folded(&pin, "");
        assert!(has(&unpinned, hook), "{:?}", unpinned.scope);
        assert_eq!(unpinned.left_out.installed, BTreeSet::new());
        let (_tmp, pinned) = folded("", &pin);
        assert!(!has(&pinned, hook), "{:?}", pinned.scope);
        assert_eq!(pinned.left_out.installed, [hook.to_owned()].into());
    }

    /// A pin or an entry added after a commit reaches no path of that commit: the
    /// hook updated before the pin stays no code, and the file generated before the
    /// entry stays owed (spec 081, Edge Cases).
    #[test]
    fn a_pin_or_an_entry_added_after_a_commit_reaches_none_of_its_paths() {
        let hook = ".githooks/ductus-pre-commit";
        let pin = format!("[pinned]\nfiles = [\"{hook}\"]\n");
        let (_tmp, scope) =
            reopened_under(DISPOSITIONS, &[("", hook), (&pin, "specs/001-x/plan.md")]);
        assert!(!scope.review_owed, "{:?}", scope.owed_by);
        assert!(scope.excluded.contains(hook));
        let (_tmp, scope) = reopened_under(
            DISPOSITIONS,
            &[
                ("", "src/generated/a.rs"),
                (GENERATED, "specs/001-x/plan.md"),
            ],
        );
        assert!(scope.review_owed);
        assert_eq!(code_in(&scope), ["src/generated/a.rs"]);
    }

    /// A deletion the rule leaves out is no change this spec's review owes, and a
    /// deleted path it does not leave out is (spec 081, Edge Cases).
    #[test]
    fn a_deleted_installer_path_owes_no_review() {
        let deleted_in_reopening = |file: &str| {
            let tmp = tempfile::tempdir().unwrap();
            let repo = Repository::init(tmp.path()).unwrap();
            write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
            write(
                &tmp.path().join("specs/001-x/review.md"),
                &record(DISPOSITIONS, "2026-10-01T00:00:00Z"),
            );
            write(&tmp.path().join(".ductus/config.toml"), ACME);
            write(&tmp.path().join(file), "installed\n");
            commit_all(&repo, "chore: seed");
            write(
                &tmp.path().join("specs/001-x/spec.md"),
                &spec("in-progress"),
            );
            std::fs::remove_file(tmp.path().join(file)).unwrap();
            commit_all(&repo, "feat(001): the file removed");
            x(&tmp)
        };
        let command = ".claude/commands/acme/retired.md";
        let scope = deleted_in_reopening(command);
        assert!(scope.deleted.contains(&command.to_owned()));
        assert!(!scope.review_owed, "{:?}", scope.owed_by);
        assert!(deleted_in_reopening("src/retired.rs").review_owed);
    }

    /// A path whose name is not UTF-8 that a commit gives the spec, and one uncommitted in
    /// no other spec's directory, are named unreadable, out of the scope, and owe a review,
    /// which names them in its Summary; a spec directory whose name is not UTF-8 gives the
    /// decoded spec of its number none of its commit's code; and the review's committed
    /// record moves the window past them (spec 083, AC31).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_path_whose_name_is_not_utf8_is_unreadable_and_owes_one_review() {
        use crate::primitives::git_fixture::write_bytes_path;
        let (tmp, _) = repo_with_progress();
        let repo = Repository::open(tmp.path()).unwrap();
        write_bytes_path(tmp.path(), b"src/caf\xe9.rs", "fn c() {}\n");
        write(
            &tmp.path().join("specs/001-x/tasks.md"),
            "- [x] implement\n- [x] odd\n",
        );
        commit_all(&repo, "feat(001): odd");
        write_bytes_path(tmp.path(), b"specs/001-caf\xe9/notes.md", "n\n");
        write(&tmp.path().join("src/d.rs"), "fn d() {}\n");
        commit_all(&repo, "fix(001): an odd directory");
        // A commit 001-x shares with such a directory: its other paths' owner is unknown.
        write(
            &tmp.path().join("specs/001-x/tasks.md"),
            "- [x] implement\n- [x] odd\n- [x] shared\n",
        );
        write_bytes_path(tmp.path(), b"specs/056-caf\xe9/x.md", "x\n");
        write(&tmp.path().join("src/e.rs"), "fn e() {}\n");
        commit_all(&repo, "feat(001): shared");
        write_bytes_path(tmp.path(), b"src/th\xe9.rs", "fn t() {}\n");
        let scope = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(
            scope.unreadable,
            [
                "specs/056-caf\u{FFFD}/x.md",
                "src/caf\u{FFFD}.rs",
                "src/e.rs",
                "src/th\u{FFFD}.rs"
            ]
        );
        assert_eq!(scope.ownership, Some(OwnershipState::NotExamined));
        assert!(
            !scope
                .scope
                .iter()
                .any(|path| path.contains('\u{FFFD}') || path == "src/d.rs" || path == "src/e.rs"),
            "{:?}",
            scope.scope
        );
        assert!(scope.review_owed);
        assert!(scope.owed_by.contains(&"src/caf\u{FFFD}.rs".to_string()));
        let result = run(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(result.unreadable_count, 4);

        let head = repo
            .head()
            .unwrap()
            .peel_to_commit()
            .unwrap()
            .id()
            .to_string();
        crate::primitives::write_review::run(
            &crate::schema::primitives::WriteReviewArgs {
                feature: Some("001-x".into()),
                reviewed_at: "2026-12-05T00:00:00Z".into(),
                reviewed_against: head,
                diff_base: scope.diff_base.clone(),
                unread: Some(Vec::new()),
                ..Default::default()
            },
            tmp.path(),
        )
        .unwrap();
        let record = fs::read_to_string(tmp.path().join("specs/001-x/review.md")).unwrap();
        assert!(
            record.contains("could not be read") && record.contains("`src/th\u{FFFD}.rs`"),
            "{record}"
        );
        commit_all(&repo, "review(001): the window");
        let after = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(after.unreadable, [] as [&str; 0]);
        assert!(!after.review_owed, "{:?}", after.owed_by);
    }

    /// A first review's ownership names each file a commit attributed to the spec changed
    /// whose name is not UTF-8 as unreadable, wherever the window starts, and stays
    /// examined (spec 083, AC31; spec 086, AC6). The file is on disk, so no uncommitted
    /// deletion names it: Linux alone accepts such a name.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_first_review_names_an_owned_undecodable_file_unreadable() {
        use crate::primitives::git_fixture::write_bytes_path;
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/001-x/spec.md"), &spec("planned"));
        write(&tmp.path().join("specs/001-x/tasks.md"), "- [x] early\n");
        write_bytes_path(tmp.path(), b"src/early\xe9.rs", "fn e() {}\n");
        commit_all(&repo, "feat(001): early");
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        commit_all(&repo, "chore: begin");
        let scope = compute(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(scope.ownership, Some(OwnershipState::Examined));
        assert_eq!(scope.unreadable, ["src/early\u{FFFD}.rs"]);
        assert!(
            scope
                .owed_by
                .iter()
                .any(|path| path == "src/early\u{FFFD}.rs")
        );
        // Past the read size the list moves to the lists file, its count inline.
        read_size(&tmp, 1);
        let bounded = run(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(bounded.form, ListsForm::File);
        assert_eq!((bounded.unreadable_count, bounded.unreadable.len()), (1, 0));
        let lists: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(tmp.path().join(bounded.lists_file.as_deref().unwrap()))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            lists["unreadable"],
            serde_json::json!(["src/early\u{FFFD}.rs"])
        );
    }

    // -- A re-enabled rule or rule file owes a review (spec 025, AC23) ----------------

    const SECURITY_RULES: &str =
        "# Security\n\n### SEC-FIX-001\n\n> A secret MUST NOT be logged.\n";
    const QUALITY_RULES: &str = "# Quality\n\n### QUAL-FIX-001\n\n> A test MUST fail without its behavior.\n\n\
                                 ### QUAL-FIX-002\n\n> A name SHOULD say what it holds.\n";

    /// `.ductus/config.toml` disabling `files` and `rules`, each entry's reason long
    /// enough to stand.
    fn disabling(files: &[&str], rules: &[&str]) -> String {
        let reason = "reason = \"the project serves no such surface\"\n\n";
        files
            .iter()
            .map(|file| format!("[[review.disabled-rule-files]]\nfile = \"{file}\"\n{reason}"))
            .chain(
                rules
                    .iter()
                    .map(|rule| format!("[[review.disabled-rules]]\nrule = \"{rule}\"\n{reason}")),
            )
            .collect()
    }

    fn configure(tmp: &tempfile::TempDir, files: &[&str], rules: &[&str]) {
        write(
            &tmp.path().join(".ductus/config.toml"),
            &disabling(files, rules),
        );
    }

    /// 001-x in progress with two rule files, the configuration disabling `files` and
    /// `rules`, its code `src/a.rs` committed, and a clean review record stating `fields`
    /// committed after it, `reviewed-against` the code's commit. Returns that commit.
    fn reviewed_under(
        fields: &str,
        files: &[&str],
        rules: &[&str],
    ) -> (tempfile::TempDir, Repository, String) {
        let (tmp, repo, _) = two_specs(&[], &[]);
        write(
            &tmp.path().join("framework/rules/security-backend.md"),
            SECURITY_RULES,
        );
        write(
            &tmp.path().join("framework/rules/quality-cross.md"),
            QUALITY_RULES,
        );
        configure(&tmp, files, rules);
        commit_all(&repo, "chore: rules");
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): the code");
        let against = head_sha(&repo);
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&against, fields),
        );
        commit_all(&repo, "review(001)");
        (tmp, repo, against)
    }

    /// A rule file the last review ran with disabled owes a review once re-enabled:
    /// before `done` on an `in-progress` spec and now on a `done` one. The spec's code
    /// joins the scope for it, and is named in `paths` but not as changed. The debt
    /// clears once a review's committed record names what is disabled now.
    #[test]
    fn a_re_enabled_rule_file_owes_a_review_until_one_is_committed() {
        let (tmp, repo, _) = reviewed_under(
            "disabled-rule-files:\n  - security-backend.md\n",
            &["security-backend.md"],
            &[],
        );
        let scope = x(&tmp);
        assert!(!scope.review_owed, "{scope:?}");
        assert_eq!(scope.re_enabled, None);
        assert!(!has(&scope, "src/a.rs"), "{:?}", scope.scope);
        assert_eq!(scope.ownership, None);

        configure(&tmp, &[], &[]);
        let scope = x(&tmp);
        assert!(scope.review_owed, "{scope:?}");
        assert_eq!(scope.owed_at, Some(OwedAt::BeforeDone));
        let block = scope.re_enabled.clone().unwrap();
        assert_eq!(
            (&block.rule_files, &block.rules, &block.reason),
            (&vec!["security-backend.md".to_string()], &Vec::new(), &None)
        );
        // The spec's code as a first review reads it, held for the re-enable alone: the
        // seed's `src/old.rs` and `src/a.rs`, and none of its own artifacts.
        assert_eq!(block.paths, ["src/a.rs", "src/old.rs"]);
        assert!(block.paths.iter().all(|path| has(&scope, path)));
        assert!(!scope.excluded.contains("src/a.rs"));
        assert!(
            scope.owed_by.is_empty(),
            "the code a re-enable reads is not named as changed: {:?}",
            scope.owed_by
        );
        assert_eq!(scope.ownership, Some(OwnershipState::Examined));

        write(&tmp.path().join("specs/001-x/spec.md"), &spec("done"));
        let scope = x(&tmp);
        assert!(scope.review_owed);
        assert_eq!(scope.owed_at, Some(OwedAt::Now));

        write(
            &tmp.path().join("specs/001-x/spec.md"),
            &spec("in-progress"),
        );
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&head_sha(&repo), "disabled-rule-files: []\n"),
        );
        commit_all(&repo, "review(001): with the file judged");
        let scope = x(&tmp);
        assert_eq!(scope.re_enabled, None);
        assert!(!scope.review_owed, "{scope:?}");
        assert!(!has(&scope, "src/a.rs"), "{:?}", scope.scope);
    }

    /// A record naming no run, such as one an invalidation left, names nothing re-enabled,
    /// whatever sets it still states: the review it owes is a first review, which reads
    /// the spec's code in every pass.
    #[test]
    fn a_record_naming_no_run_names_nothing_re_enabled() {
        let (tmp, repo, _) = reviewed_under(
            "disabled-rule-files:\n  - security-backend.md\n",
            &["security-backend.md"],
            &[],
        );
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record("disabled-rule-files:\n  - security-backend.md\n", "null"),
        );
        commit_all(&repo, "review(001): invalidated");
        configure(&tmp, &[], &[]);
        let scope = x(&tmp);
        assert!(scope.review_owed, "{scope:?}");
        assert_eq!(scope.re_enabled, None);
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
    }

    /// The code a re-enable reads joins the scope and leaves `excluded`, here a path the
    /// spec owns that another spec's commit changed in the window; `paths` names only
    /// what nothing else holds in scope, so a path the window changed is named as changed
    /// and not in `paths`.
    #[test]
    fn a_re_enables_code_leaves_excluded_and_names_only_what_nothing_else_holds() {
        let (tmp, repo, _) = reviewed_under(
            "disabled-rule-files:\n  - security-backend.md\n",
            &["security-backend.md"],
            &[],
        );
        change_with_tick(&tmp, &repo, "002-y", "src/a.rs", "feat(002): shares a");
        change_with_tick(&tmp, &repo, "001-x", "src/b.rs", "feat(001): more");
        let scope = x(&tmp);
        assert!(scope.excluded.contains("src/a.rs"), "{:?}", scope.excluded);
        assert!(has(&scope, "src/b.rs"), "{:?}", scope.scope);

        configure(&tmp, &[], &[]);
        let scope = x(&tmp);
        let block = scope.re_enabled.clone().unwrap();
        assert!(has(&scope, "src/a.rs"), "{:?}", scope.scope);
        assert!(!scope.excluded.contains("src/a.rs"), "{:?}", scope.excluded);
        assert!(
            block.paths.contains(&"src/a.rs".to_string()),
            "{:?}",
            block.paths
        );
        assert!(
            !block.paths.contains(&"src/b.rs".to_string()),
            "{:?}",
            block.paths
        );
        assert_eq!(scope.owed_by, vec!["src/b.rs".to_string()]);
    }

    /// A finished run that leaves a code entry of its scope unread while a re-enable is
    /// owed has not read the spec's code against the re-enabled rules, so its record keeps
    /// what the record at `HEAD` names and the review stays owed once it is committed; one
    /// leaving only an artifact unread, or nothing, clears it (spec 025, AC23; the agent's
    /// recommendation, adopted by the operator, 2026-12-17).
    #[test]
    fn a_run_leaving_a_re_enables_code_unread_keeps_the_debt() {
        let review = |tmp: &tempfile::TempDir, repo: &Repository, unread: &[&str]| {
            let scope = x(tmp);
            crate::primitives::write_review::run(
                &crate::schema::primitives::WriteReviewArgs {
                    feature: Some("001-x".into()),
                    reviewed_at: "2026-11-02T00:00:00Z".into(),
                    reviewed_against: scope.head.clone(),
                    diff_base: scope.diff_base.clone(),
                    examined: Some(0),
                    unread: Some(unread.iter().map(|entry| (*entry).to_string()).collect()),
                    ..Default::default()
                },
                tmp.path(),
            )
            .unwrap();
            commit_all(repo, "review(001): again");
            x(tmp)
        };
        let fields = "disabled-rule-files:\n  - security-backend.md\n";
        let (tmp, repo, _) = reviewed_under(fields, &["security-backend.md"], &[]);
        configure(&tmp, &[], &[]);
        assert!(has(&x(&tmp), ".ductus/config.toml"));
        let after = review(&tmp, &repo, &["src/a.rs"]);
        assert!(after.review_owed, "{after:?}");
        assert_eq!(
            after.re_enabled.map(|block| block.rule_files),
            Some(vec!["security-backend.md".to_string()])
        );

        let (tmp, repo, _) = reviewed_under(fields, &["security-backend.md"], &[]);
        configure(&tmp, &[], &[]);
        let after = review(&tmp, &repo, &[".ductus/config.toml"]);
        assert_eq!(after.re_enabled, None, "{after:?}");

        let (tmp, repo, _) = reviewed_under(fields, &["security-backend.md"], &[]);
        configure(&tmp, &[], &[]);
        let after = review(&tmp, &repo, &[]);
        assert_eq!(after.re_enabled, None, "{after:?}");
        assert!(!after.review_owed, "{after:?}");
    }

    /// A rule re-enabled alone owes a review under its own ID; one whose file is
    /// re-enabled with it is counted under the file.
    #[test]
    fn a_rule_whose_file_is_also_re_enabled_is_counted_under_the_file() {
        let (tmp, _, _) = reviewed_under(
            "disabled-rule-files: []\ndisabled-rules:\n  - QUAL-FIX-001\n",
            &[],
            &["QUAL-FIX-001"],
        );
        assert_eq!(x(&tmp).re_enabled, None);
        configure(&tmp, &[], &[]);
        let block = x(&tmp).re_enabled.unwrap();
        assert_eq!(
            (block.rule_files, block.rules),
            (Vec::<String>::new(), vec!["QUAL-FIX-001".to_string()])
        );

        let (tmp, _, _) = reviewed_under(
            "disabled-rule-files:\n  - quality-cross.md\ndisabled-rules:\n  - QUAL-FIX-001\n",
            &["quality-cross.md"],
            &[],
        );
        configure(&tmp, &[], &[]);
        let block = x(&tmp).re_enabled.unwrap();
        assert_eq!(
            (block.rule_files, block.rules),
            (vec!["quality-cross.md".to_string()], Vec::<String>::new())
        );
    }

    /// A recorded rule nothing judges now, its own entry gone but its file disabled or
    /// its entry kept, and a recorded file or rule the rule-file directory no longer
    /// holds, are judged by no run, so none owes a review.
    #[test]
    fn what_no_run_judges_now_is_not_re_enabled() {
        let (tmp, _, _) = reviewed_under(
            "disabled-rule-files:\n  - gone-cross.md\ndisabled-rules:\n  - GONE-FIX-001\n  - QUAL-FIX-001\n",
            &[],
            &["QUAL-FIX-001"],
        );
        assert_eq!(x(&tmp).re_enabled, None);
        configure(&tmp, &["quality-cross.md"], &[]);
        let scope = x(&tmp);
        assert_eq!(scope.re_enabled, None, "{scope:?}");
        assert!(!scope.review_owed);
        configure(&tmp, &[], &["QUAL-FIX-001"]);
        assert_eq!(x(&tmp).re_enabled, None);
        configure(&tmp, &[], &[]);
        let block = x(&tmp).re_enabled.unwrap();
        assert_eq!(
            (block.rule_files, block.rules),
            (Vec::<String>::new(), vec!["QUAL-FIX-001".to_string()])
        );
    }

    /// A record from before `disabled-rule-files` existed takes its files from the
    /// configuration committed at its `reviewed-against`; one stating the field, `[]`
    /// included, reads nothing more, whatever that configuration said.
    #[test]
    fn a_record_from_before_the_field_reads_the_configuration_it_ran_under() {
        let (tmp, _, _) = reviewed_under("", &["security-backend.md"], &[]);
        assert_eq!(x(&tmp).re_enabled, None);
        configure(&tmp, &[], &[]);
        let scope = x(&tmp);
        assert!(scope.review_owed, "{scope:?}");
        let block = scope.re_enabled.unwrap();
        assert_eq!(block.rule_files, vec!["security-backend.md".to_string()]);
        assert_eq!(block.reason, None);

        let (tmp, _, _) =
            reviewed_under("disabled-rule-files: []\n", &["security-backend.md"], &[]);
        configure(&tmp, &[], &[]);
        let scope = x(&tmp);
        assert_eq!(scope.re_enabled, None);
        assert!(!scope.review_owed, "{scope:?}");
    }

    /// A record from before the field whose `reviewed-against` the repository lacks, or
    /// whose configuration there does not parse, names no file, and `reason` says which,
    /// so the read is never taken for nothing disabled; the reason alone owes nothing.
    #[test]
    fn a_legacy_read_that_fails_is_named_and_owes_nothing_by_itself() {
        let missing = "0123456789abcdef0123456789abcdef01234567";
        let (tmp, repo, _) = two_specs(&[], &[]);
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): the code");
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(missing, ""),
        );
        commit_all(&repo, "review(001)");
        let scope = x(&tmp);
        assert!(!scope.review_owed, "{scope:?}");
        let block = scope.re_enabled.unwrap();
        assert!(!block.owes());
        assert!(
            block
                .reason
                .as_deref()
                .is_some_and(|reason| reason.contains(&format!(
                    "the repository does not hold its `reviewed-against` {missing}"
                ))),
            "{block:?}"
        );

        let (tmp, repo, _) = two_specs(&[], &[]);
        write(&tmp.path().join(".ductus/config.toml"), "[review\n");
        change_with_tick(&tmp, &repo, "001-x", "src/a.rs", "feat(001): the code");
        let against = head_sha(&repo);
        write(&tmp.path().join(".ductus/config.toml"), "");
        write(
            &tmp.path().join("specs/001-x/review.md"),
            &record_against(&against, ""),
        );
        commit_all(&repo, "review(001)");
        let block = x(&tmp).re_enabled.unwrap();
        assert!(
            block.reason.as_deref().is_some_and(|reason| reason
                .contains(&format!(".ductus/config.toml does not parse at {against}"))),
            "{block:?}"
        );
    }

    /// A rule file that cannot be read while a recorded rule is looked for is named in
    /// `reason`, since a rule it defines may be judged again.
    #[test]
    fn a_rule_file_that_cannot_be_read_is_named_in_the_reason() {
        let (tmp, _, _) = reviewed_under(
            "disabled-rule-files: []\ndisabled-rules:\n  - QUAL-FIX-001\n",
            &[],
            &["QUAL-FIX-001"],
        );
        fs::write(
            tmp.path().join("framework/rules/broken-cross.md"),
            b"\xff\xfe not UTF-8",
        )
        .unwrap();
        configure(&tmp, &[], &[]);
        let block = x(&tmp).re_enabled.unwrap();
        assert_eq!(block.rules, vec!["QUAL-FIX-001".to_string()]);
        assert!(
            block.reason.as_deref().is_some_and(
                |reason| reason.contains("rule file broken-cross.md could not be read")
            ),
            "{block:?}"
        );
    }

    /// A malformed entry halts the call once the record at `HEAD` names something
    /// disabled, as it halts a review (`CFG-ENV-008`); a record naming nothing reads
    /// no entry.
    #[test]
    fn a_malformed_entry_halts_a_re_enable_read() {
        let (tmp, _, _) = reviewed_under(
            "disabled-rule-files:\n  - security-backend.md\n",
            &["security-backend.md"],
            &[],
        );
        write(
            &tmp.path().join(".ductus/config.toml"),
            "[[review.disabled-rules]]\nrule = \"QUAL-FIX-001\"\nreason = \"short\"\n",
        );
        let err = compute(&args("001-x", None), tmp.path()).unwrap_err();
        assert!(
            matches!(err, PrimitiveError::InvalidDisabledRule { index: 0, .. }),
            "{err:?}"
        );
        let (tmp, _, _) = reviewed_under("disabled-rule-files: []\n", &[], &[]);
        write(
            &tmp.path().join(".ductus/config.toml"),
            "[[review.disabled-rules]]\nrule = \"QUAL-FIX-001\"\nreason = \"short\"\n",
        );
        assert!(compute(&args("001-x", None), tmp.path()).is_ok());
    }

    /// Past the read size the `re-enabled` block moves whole to the list file with the
    /// other lists, absent inline.
    #[test]
    fn a_re_enabled_block_past_the_read_size_is_in_the_list_file() {
        let (tmp, _, _) = reviewed_under(
            "disabled-rule-files:\n  - security-backend.md\n",
            &["security-backend.md"],
            &[],
        );
        write(
            &tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 1000000\n",
        );
        let inline = run(&args("001-x", None), tmp.path()).unwrap();
        let block = inline.re_enabled.clone().unwrap();
        assert_eq!(block.rule_files, vec!["security-backend.md".to_string()]);
        write(
            &tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 10\n",
        );
        let bounded = run(&args("001-x", None), tmp.path()).unwrap();
        assert_eq!(bounded.form, ListsForm::File);
        assert_eq!(bounded.re_enabled, None);
        let file: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(tmp.path().join(bounded.lists_file.unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(file["re-enabled"], serde_json::json!(block));
    }
}

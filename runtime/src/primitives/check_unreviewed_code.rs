//! `check-unreviewed-code` — the code no review is going to read (spec 084,
//! AC4): code a `done` spec claims, or that no spec claims, changed by a commit
//! no committed review covers. Code an `in-progress` spec claims passes, since
//! that spec's gate reviews it before `done`.
//!
//! Everything is read from a commit and its history, never from the disk or
//! `HEAD`: a push carries commits, and the hook passes a pushed commit that need
//! not be `HEAD`. So the spec directories, each spec's status, each plan and
//! each review record come from that commit's tree, but for the plan that gives
//! a path of a commit no spec claims, read as that walked commit's own tree held
//! it (spec 083, AC19); and uncommitted work no spec claims stays with the open
//! specs' reviews (`compute_review_scope::split_changes`).
//!
//! What is code is each walked commit's own tree's rule
//! (`code_rule::CommitRules`; spec 081): no path among the project's artifacts,
//! no unpinned path the installer writes with `update` strategy (AC15), and no
//! path a `[[review.exempt-paths]]` entry names (AC16), its `[host] project`,
//! `[pinned] files` and entries read from that tree. The paths so left out are
//! counted, never reported. `at`'s configuration alone halts the check when it
//! does not parse or holds a malformed entry; an earlier commit's, under
//! `since` too, exempts nothing. A staging spec's brought paths are judged by
//! the rules of the commits that brought them.
//!
//! The other inputs are read from the working tree: `[paths] specs-root`, where
//! the spec directories are; `[review] unreviewed-push`, which says what the
//! caller does with the report; `[artifacts] read-size-bytes`, past which the
//! result's lists move to a file (`bound`); and the checkout directory's name,
//! which stands for `{project}` in a tree holding no `[host] project`.
//!
//! A `done` spec's window starts where `compute-review-scope` would start it at
//! that commit (`compute_review_scope::base_at`), and its share of each commit
//! is `commit_attribution::SpecShare`'s, so a review of what the check reports
//! clears it (`QUAL-DELEG-001`). The window for code no spec claims is the
//! project record's ([`project_window`]), and `write-review`'s project scope
//! reads the same functions.
//!
//! A subject whose window cannot be placed is named in `not-examined` with its
//! reason, never counted as holding nothing (`QUAL-CLAIM-001`).

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use git2::{Commit, Oid, Repository, Sort, Tree};

use crate::primitives::check_stuck::{TreeListings, commits_between, tree_entry_id};
use crate::primitives::code_rule::{CodeRule, CommitRules, LeftOut};
use crate::primitives::commit_attribution::{
    Attributor, CommitClaims, Share, SpecShare, project_share,
};
use crate::primitives::compute_review_scope::{
    FoldTest, PlanEntries, ReviewEnd, WindowCommits, base_at, last_review_commit, record_at,
};
use crate::primitives::review_subject::ReviewSubject;
use crate::primitives::{
    FeatureForm, PathBytes, PrimitiveError, ProjectRepository, REVIEW_RECORD_FILE, Result,
    blob_text, frontmatter_status, is_project_artifact, read_text,
};
use crate::schema::primitives::{
    CheckUnreviewedCodeArgs, CheckUnreviewedCodeResult, ListsForm, UnreviewedCodeCounts,
    UnreviewedDoneSpec, UnreviewedNotExamined, UnreviewedPushMode, UnreviewedState,
    UnreviewedUnclaimed,
};
use crate::schema::{config_keys, paths};

const PRIMITIVE: &str = "check-unreviewed-code";

/// The `[review]` key saying what unreviewed code does to a push.
pub(crate) const UNREVIEWED_PUSH: &str = "unreviewed-push";

/// The `not-examined` subject naming the code no spec claims, the project
/// record's `spec:` label.
const PROJECT: &str = "project";

/// Where the window for code no spec claims starts, and what the record it
/// starts from hands on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProjectWindow {
    /// The last commit the window leaves out.
    pub(crate) start: Oid,
    /// The paths the record the window starts from leaves open or left unread,
    /// which the next review reads wherever its window starts (spec 079).
    pub(crate) carried: Vec<String>,
}

/// Why the window for code no spec claims cannot be placed at a commit. Each
/// is a subject that could not be examined, never one with nothing owed
/// (`QUAL-CLAIM-001`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NotPlaced {
    /// The commit's tree holds no project record.
    NoRecord,
    /// A shallow clone's history stops at a commit already holding the record,
    /// so where its window starts may lie before the cut.
    Shallow,
}

impl NotPlaced {
    /// Why the project subject was not examined, for `not-examined`.
    fn reason(&self, specs_root: &str) -> String {
        let record = ReviewSubject::Project.record_rel(specs_root);
        match self {
            Self::NoRecord => format!(
                "the commit holds no `{record}`, so no window for the code no spec claims can \
                 be placed: seed it with `ductus write-review --seed`, commit it, and bring that \
                 commit into this branch"
            ),
            Self::Shallow => format!(
                "the history is shallow and stops at or before the start of `{record}`'s \
                 window: run `git fetch --unshallow`"
            ),
        }
    }
}

/// Where the project record at the commit `at` starts its window.
///
/// As a spec's window starts where its last review ended
/// (`compute_review_scope::last_review_commit`): after the commit finishing the
/// newest review that read its scope, which holds that run's fixes, or at the
/// `reviewed-against` of one whose record is held. With no such review the
/// window starts after the commit that added the record to history. That is a
/// seed's start, since the install or update that wrote it is committed with
/// it, hooks and command files included, and those are code naming no spec.
///
/// # Errors
///
/// [`PrimitiveError::Git`] for any libgit2 failure. A window that cannot be
/// placed is the `Err` of the inner result, not an error.
pub(crate) fn project_window(
    project: &ProjectRepository,
    specs_root: &str,
    at: &Commit<'_>,
) -> Result<std::result::Result<ProjectWindow, NotPlaced>> {
    let repository = &project.repository;
    let record_rel = ReviewSubject::Project.record_rel(specs_root);
    let record = project.to_git(&record_rel);
    let last = match last_review_commit(project, at, &record_rel, None) {
        Ok(last) => last,
        Err(PrimitiveError::ShallowHistory { .. }) => return Ok(Err(NotPlaced::Shallow)),
        Err(error) => return Err(error),
    };
    Ok(match last.end {
        Some(ReviewEnd::Finished { commit, unread }) => Ok(ProjectWindow {
            start: Oid::from_str(&commit)?,
            carried: unread,
        }),
        Some(ReviewEnd::Held(held)) => Ok(ProjectWindow {
            start: held.against,
            carried: held.open_findings,
        }),
        None => match record_added_commit(repository, &record, at.id())? {
            None => Err(NotPlaced::NoRecord),
            Some(start)
                if repository.is_shallow()
                    && repository.find_commit(start)?.parent_count() == 0 =>
            {
                Err(NotPlaced::Shallow)
            }
            Some(start) => Ok(ProjectWindow {
                start,
                carried: Vec::new(),
            }),
        },
    })
}

/// The commit that added the record `at` holds to history, or `None` when `at`
/// holds none.
///
/// Judged as `check_stuck::find_done_commit` judges a `done` pass: a commit
/// holding the record carries the start of a parent holding it, a merge taking
/// its first such parent's, and otherwise starts one itself, so a record removed
/// and added again starts afresh.
fn record_added_commit(repository: &Repository, record: &str, at: Oid) -> Result<Option<Oid>> {
    let mut walk = repository.revwalk()?;
    walk.push(at)?;
    walk.set_sorting(Sort::TOPOLOGICAL | Sort::REVERSE)?;

    let mut starts: HashMap<Oid, Oid> = HashMap::new();
    for oid in walk {
        let oid = oid?;
        let commit = repository.find_commit(oid)?;
        if commit.tree()?.get_path(Path::new(record)).is_err() {
            continue;
        }
        let carried = commit
            .parent_ids()
            .find_map(|parent| starts.get(&parent).copied());
        starts.insert(oid, carried.unwrap_or(oid));
    }
    Ok(starts.get(&at).copied())
}

/// The code no spec claims in a window, as the commit the window ends at holds it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct UnclaimedCode {
    /// Each code path no spec claims that a commit changed, which the end
    /// commit's tree holds: what a project review reads.
    pub(crate) paths: BTreeSet<String>,
    /// Each such path the end commit's tree no longer holds: a deletion is a
    /// change, as `compute_review_scope::paths_owing_a_review` counts a spec's
    /// own, with nothing left to read.
    pub(crate) deleted: BTreeSet<String>,
    /// The commits that left a code path to no spec.
    pub(crate) code_commits: usize,
    /// The walk's commit counts.
    pub(crate) commits: WindowCommits,
    /// The paths such commits changed that each one's own tree's rule left out
    /// (spec 081, AC15 and AC16).
    pub(crate) left_out: LeftOut,
    /// Each path no spec claims whose name is not UTF-8 (spec 083, AC31), which a
    /// project review owes and cannot read: no rule classifies it, since a lossy
    /// spelling matches no entry.
    pub(crate) unreadable: BTreeSet<PathBytes>,
}

/// The code no spec claims that the commits after `start`, up to `at`, changed.
///
/// A commit belongs to the project by [`project_share`], the rule a review's
/// scope leaves it out of an open spec by. A spec claims one by a directory it
/// touches, whatever its message says, a plan gives a path as the walked commit's
/// own tree holds it, and a tag a path the tree leaves open, so a tagged commit
/// gives the project none (spec 083, AC19, AC20 and AC27). Code is what the
/// walked commit's own tree's rule calls code ([`CommitRules`]): no path among
/// the project's artifacts, so the record itself is never among them, and no
/// unpinned path the installer writes or path an exempt entry names, which are
/// noted in `left_out` (spec 081). A path `at`'s tree no longer holds has
/// nothing to read, and is set apart in `deleted`.
///
/// # Errors
///
/// [`PrimitiveError::Git`] when the walk, a tree or a diff cannot be read, so
/// an unread history never reads as one holding no code.
pub(crate) fn unclaimed_code(
    project: &ProjectRepository,
    repo: &Path,
    specs_root: &str,
    start: Oid,
    at: &Commit<'_>,
    rules: &CommitRules<'_>,
) -> Result<UnclaimedCode> {
    let repository = &project.repository;
    let tree = at.tree()?;
    let attributor = Attributor::at_tree(project, repo, specs_root, &tree)?;
    let mut walk = repository.revwalk()?;
    walk.push(at.id())?;
    walk.hide(start)?;
    let commits: Vec<(Oid, CommitClaims)> = walk
        .map(|oid| -> Result<(Oid, CommitClaims)> {
            let oid = oid?;
            Ok((oid, attributor.claims(&repository.find_commit(oid)?)?))
        })
        .collect::<Result<_>>()?;
    let mut code = UnclaimedCode {
        commits: WindowCommits::of(&commits),
        ..UnclaimedCode::default()
    };
    for (oid, claims) in commits {
        let rule = rules.of(&repository.find_commit(oid)?.tree()?)?;
        let Share {
            own, unreadable, ..
        } = project_share(claims);
        let changed: Vec<String> = own
            .into_iter()
            .filter(|path| code.left_out.keeps(&rule, path, specs_root))
            .collect();
        code.code_commits += usize::from(!changed.is_empty() || !unreadable.is_empty());
        code.unreadable.extend(unreadable);
        for path in changed {
            if holds(project, &tree, &path) {
                code.paths.insert(path);
            } else {
                code.deleted.insert(path);
            }
        }
    }
    Ok(code)
}

/// Whether `tree` holds the project path `path`.
fn holds(project: &ProjectRepository, tree: &Tree<'_>, path: &str) -> bool {
    tree.get_path(Path::new(&project.to_git(path))).is_ok()
}

/// A project review's scope: what it reads, and the window it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProjectScope {
    /// The commit the window starts after.
    pub(crate) diff_base: String,
    /// `HEAD`, the commit the window ends at.
    pub(crate) head: String,
    /// The code no spec claims in the window, and each path a project record
    /// leaves open or left unread, as `HEAD`'s tree holds them.
    pub(crate) scope: BTreeSet<String>,
    /// Each code path no spec claims that a commit in the window changed and
    /// `HEAD`'s tree no longer holds, which the scope leaves out.
    pub(crate) deleted: BTreeSet<String>,
    /// The commits in the window that left a code path to no spec.
    pub(crate) code_commits: usize,
    /// The window's commit counts.
    pub(crate) commits: WindowCommits,
    /// The paths the window's commits left out by their own trees' rules.
    pub(crate) left_out: LeftOut,
    /// Each path no spec claims whose name is not UTF-8 that a commit in the window
    /// changed, which the project review owes and cannot read (spec 083, AC31).
    pub(crate) unreadable: BTreeSet<PathBytes>,
}

/// The scope of a project review at `HEAD`: the window [`project_window`]
/// places, or the one starting after `since` when the run names a commit, used
/// verbatim as a spec's `--since` is. The committed tree alone is read, so
/// uncommitted work joins no project scope.
///
/// What the record the window starts from hands on, and what the record at
/// `HEAD` leaves open or left unread, is held in scope wherever the window
/// starts, as a spec's is (spec 079), while `HEAD`'s tree still holds the path.
///
/// Each commit's paths are judged by its own tree's rule, and `HEAD`'s
/// configuration, where the scope ends, is read strictly, so a malformed one
/// halts while an earlier commit's exempts nothing (spec 081).
///
/// # Errors
///
/// [`PrimitiveError::Git`] for a project no work tree contains, a `since`
/// naming no commit, or any libgit2 failure, and whatever loading the project's
/// configuration, or `HEAD`'s ([`CodeRule::at_tree`]), returns. A window that
/// cannot be placed is the `Err` of the inner result.
pub(crate) fn project_scope(
    repo: &Path,
    since: Option<&str>,
) -> Result<std::result::Result<ProjectScope, NotPlaced>> {
    let specs_root = paths::Paths::load(repo)?.specs_root;
    let project = ProjectRepository::discover(repo)?;
    let head = project.repository.head()?.peel_to_commit()?;
    CodeRule::at_tree(&project, repo, &head.tree()?)?;
    let rules = CommitRules::new(&project, repo);
    project_scope_at(&project, repo, &specs_root, &head, since, &rules)
}

/// [`project_scope`] as the commit `at` holds it, for `check-unreviewed-code`,
/// which reports what a project review of that commit would read.
fn project_scope_at(
    project: &ProjectRepository,
    repo: &Path,
    specs_root: &str,
    head: &Commit<'_>,
    since: Option<&str>,
    rules: &CommitRules<'_>,
) -> Result<std::result::Result<ProjectScope, NotPlaced>> {
    let repository = &project.repository;
    let window = match since {
        Some(reference) => ProjectWindow {
            start: repository
                .revparse_single(reference)?
                .peel_to_commit()?
                .id(),
            carried: Vec::new(),
        },
        None => match project_window(project, specs_root, head)? {
            Ok(window) => window,
            Err(not_placed) => return Ok(Err(not_placed)),
        },
    };
    let code = unclaimed_code(project, repo, specs_root, window.start, head, rules)?;
    let tree = head.tree()?;
    let record = project.to_git(&ReviewSubject::Project.record_rel(specs_root));
    let at_head = record_at(repository, &tree, &record)?;
    let handed_on = at_head
        .into_iter()
        .flat_map(|record| {
            record
                .open_findings
                .into_iter()
                .chain(record.unread.unwrap_or_default())
        })
        .chain(window.carried)
        .filter(|path| holds(project, &tree, path));
    let mut scope = code.paths;
    scope.extend(handed_on);
    Ok(Ok(ProjectScope {
        diff_base: window.start.to_string(),
        head: head.id().to_string(),
        scope,
        deleted: code.deleted,
        code_commits: code.code_commits,
        commits: code.commits,
        left_out: code.left_out,
        unreadable: code.unreadable,
    }))
}

/// Read `[review] unreviewed-push` from the project's configuration: `block`
/// when the key, the `review` table or the file is absent (`CFG-ENV-001`).
///
/// # Errors
///
/// [`PrimitiveError::InvalidUnreviewedPush`] for any value but `"block"` or
/// `"warn"`, and for a `review` that is not a table, each naming the key and the
/// file, never falling back to a mode (`CFG-ENV-008`); [`PrimitiveError::Toml`]
/// when the file does not parse; [`PrimitiveError::Io`] when it cannot be read;
/// [`PrimitiveError::InvalidPath`] when it is a link leaving the project.
pub(crate) fn unreviewed_push(repo: &Path) -> Result<UnreviewedPushMode> {
    let (path, _) = paths::resolve_config(repo);
    super::contained_file(repo, &path)?;
    if super::is_missing(&path) {
        return Ok(UnreviewedPushMode::Block);
    }
    let content = read_text(&path)?;
    let config: toml::Table = toml::from_str(&content).map_err(|source| PrimitiveError::Toml {
        path: path.clone(),
        source,
    })?;
    config_keys::warn_unknown_keys(&path, &content, &["review"]);
    let invalid = |problem: String| PrimitiveError::InvalidUnreviewedPush {
        path: path.clone(),
        problem,
    };
    let review = match config.get("review") {
        None => return Ok(UnreviewedPushMode::Block),
        Some(toml::Value::Table(review)) => review,
        Some(other) => {
            return Err(invalid(format!(
                "`review` is {}, not a table",
                other.type_str()
            )));
        }
    };
    match review.get(UNREVIEWED_PUSH) {
        None => Ok(UnreviewedPushMode::Block),
        Some(toml::Value::String(mode)) if mode == "block" => Ok(UnreviewedPushMode::Block),
        Some(toml::Value::String(mode)) if mode == "warn" => Ok(UnreviewedPushMode::Warn),
        Some(other) => Err(invalid(format!("the value is {}", one_line(other)))),
    }
}

/// A TOML value on one line, cut to a length a message can carry.
fn one_line(value: &toml::Value) -> String {
    let text: String = value
        .to_string()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if text.chars().count() > 80 {
        format!("{}…", text.chars().take(80).collect::<String>())
    } else {
        text
    }
}

/// What the check found at one commit, every list whole.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Checked {
    /// Each `done` spec holding unreviewed code, in corpus order.
    pub done_specs: Vec<UnreviewedDoneSpec>,
    /// The code no spec claims, when there is any.
    pub unclaimed: Option<UnreviewedUnclaimed>,
    /// Each subject that could not be examined.
    pub not_examined: Vec<UnreviewedNotExamined>,
    /// The subjects examined.
    pub examined: usize,
    /// The paths the subjects' windows changed that the check left out of the
    /// code it reports (spec 081, AC15 and AC16).
    pub left_out: LeftOut,
}

impl Checked {
    /// The state the lists amount to: a subject not examined decides, whatever
    /// else was found.
    #[must_use]
    pub fn state(&self) -> UnreviewedState {
        if !self.not_examined.is_empty() {
            UnreviewedState::NotExamined
        } else if self.done_specs.is_empty() && self.unclaimed.is_none() {
            UnreviewedState::None
        } else {
            UnreviewedState::Found
        }
    }

    /// Every path reported, `deleted` ones among them.
    fn reported_paths(&self) -> usize {
        self.done_specs
            .iter()
            .map(|spec| spec.paths.len() + spec.deleted.len())
            .sum::<usize>()
            + self.unclaimed_paths()
    }

    fn unclaimed_paths(&self) -> usize {
        self.unclaimed
            .as_ref()
            .map_or(0, |code| code.paths.len() + code.deleted.len())
    }

    /// Forget from `left_out` each path reported: one some commit left out and
    /// another made code is reported, never left out.
    fn forget_reported(&mut self) {
        let reported: BTreeSet<&str> = self
            .done_specs
            .iter()
            .flat_map(|spec| spec.paths.iter().chain(&spec.deleted))
            .chain(
                self.unclaimed
                    .iter()
                    .flat_map(|code| code.paths.iter().chain(&code.deleted)),
            )
            .map(String::as_str)
            .collect();
        let mut left_out = std::mem::take(&mut self.left_out);
        left_out.forget(|path| reported.contains(path));
        self.left_out = left_out;
    }
}

/// The first-parent commits a `since` walk ran the check at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SinceCount {
    /// The commits walked, from `at` back to `since`, which is left out.
    pub walked: usize,
    /// Those at which the check's state is `found`.
    pub reporting: usize,
    /// Those at which it is `not-examined`.
    pub not_examined: usize,
}

/// `check-unreviewed-code`'s whole answer, before its result is bounded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreviewed {
    /// The commit read.
    pub at: String,
    /// `[review] unreviewed-push`.
    pub mode: UnreviewedPushMode,
    /// What the check found at `at`.
    pub checked: Checked,
    /// The `since` count, when the call asked for one.
    pub since: Option<SinceCount>,
}

/// Execute the `check-unreviewed-code` primitive, its result returned inline
/// while it fits `[artifacts] read-size-bytes` and past it with its lists in
/// the file `lists-file` names (`BE-PAYLOAD-001`).
///
/// # Errors
///
/// As [`compute`] and [`bound`].
pub fn run(args: &CheckUnreviewedCodeArgs, repo: &Path) -> Result<CheckUnreviewedCodeResult> {
    bound(repo, compute(args, repo)?)
}

/// The check at `HEAD` as `dashboard` carries it for `/{project}:status` (spec
/// 084): its counts, and on `not-examined` each subject not examined with why.
/// A check that failed is `not-examined` with its error, so it never reads as
/// no code owed.
pub(crate) fn counts(repo: &Path) -> UnreviewedCodeCounts {
    let args = CheckUnreviewedCodeArgs {
        at: None,
        since: None,
    };
    match compute(&args, repo) {
        Ok(found) => {
            let checked = &found.checked;
            let reason = (!checked.not_examined.is_empty()).then(|| {
                checked
                    .not_examined
                    .iter()
                    .map(|entry| format!("{}: {}", entry.subject, entry.reason))
                    .collect::<Vec<_>>()
                    .join("; ")
            });
            UnreviewedCodeCounts {
                state: checked.state(),
                done_spec_count: checked.done_specs.len(),
                path_count: checked.reported_paths(),
                unclaimed_path_count: checked.unclaimed_paths(),
                reason: reason.map(|text| super::flatten_line(&text)),
            }
        }
        Err(error) => UnreviewedCodeCounts {
            state: UnreviewedState::NotExamined,
            reason: Some(super::flatten_line(&error.to_string())),
            ..UnreviewedCodeCounts::default()
        },
    }
}

/// Run the check at `at`, and with `since` at each first-parent commit from
/// `at` back to it, every list whole. The CLI reports and gates on this, so a
/// list the bound moves to a file is still named and still blocks.
///
/// # Errors
///
/// [`unreviewed_push`]'s, before anything else is read; [`PrimitiveError::Git`]
/// for a project no work tree contains, an `at` or a `since` naming no commit, or
/// a tree, a walk or a diff that cannot be read; and whatever loading the
/// project's configuration returns. A subject whose window cannot be placed is
/// no error: it is named in `not-examined`.
pub fn compute(args: &CheckUnreviewedCodeArgs, repo: &Path) -> Result<Unreviewed> {
    let mode = unreviewed_push(repo)?;
    let specs_root = paths::Paths::load(repo)?.specs_root;
    let project = ProjectRepository::discover(repo)?;
    let repository = &project.repository;
    // Every `done` spec's window is placed by a walk of all of history.
    let _listings = TreeListings::open();
    let at = repository
        .revparse_single(args.at.as_deref().unwrap_or("HEAD"))?
        .peel_to_commit()?;
    // `at`'s configuration alone halts the check; every walked commit's,
    // under `since` too, is read leniently (spec 081).
    let end = CodeRule::at_tree(&project, repo, &at.tree()?)?;
    let rules = CommitRules::new(&project, repo);
    let mut memo = ClaimsMemo::default();
    let ends = Ends {
        end: &end,
        rules: &rules,
    };
    let checked = check_at(&project, repo, &specs_root, &at, ends, &mut memo)?;
    let since = match &args.since {
        None => None,
        Some(reference) => {
            let since = repository.revparse_single(reference)?.peel_to_commit()?;
            let mut walk = repository.revwalk()?;
            walk.push(at.id())?;
            walk.hide(since.id())?;
            walk.simplify_first_parent()?;
            let mut count = SinceCount::default();
            for oid in walk {
                let commit = repository.find_commit(oid?)?;
                let state = if commit.id() == at.id() {
                    checked.state()
                } else {
                    let end = rules.of(&commit.tree()?)?;
                    let ends = Ends {
                        end: &end,
                        rules: &rules,
                    };
                    check_at(&project, repo, &specs_root, &commit, ends, &mut memo)?.state()
                };
                count.walked += 1;
                count.reporting += usize::from(state == UnreviewedState::Found);
                count.not_examined += usize::from(state == UnreviewedState::NotExamined);
            }
            Some(count)
        }
    };
    Ok(Unreviewed {
        at: at.id().to_string(),
        mode,
        checked,
        since,
    })
}

/// Hold `found` to the read size: past it `done-specs`, `unclaimed`,
/// `not-examined` and `exempt-paths` go to the file the result names, with
/// their counts inline.
///
/// # Errors
///
/// Those `bounded_lists::place` returns.
pub fn bound(repo: &Path, found: Unreviewed) -> Result<CheckUnreviewedCodeResult> {
    let checked = found.checked;
    let exempt_paths = checked.left_out.exempt_counts();
    let lists = serde_json::json!({
        "done-specs": checked.done_specs,
        "unclaimed": checked.unclaimed,
        "not-examined": checked.not_examined,
        "exempt-paths": exempt_paths,
    });
    let mut result = CheckUnreviewedCodeResult {
        at: found.at,
        mode: found.mode,
        state: checked.state(),
        done_specs_count: checked.done_specs.len(),
        unclaimed_path_count: checked.unclaimed_paths(),
        not_examined_count: checked.not_examined.len(),
        examined_count: checked.examined,
        reported_path_count: checked.reported_paths(),
        installed_path_count: checked.left_out.installed.len(),
        exempt_paths_count: exempt_paths.len(),
        exempt_paths: Some(exempt_paths),
        done_specs: Some(checked.done_specs),
        unclaimed: checked.unclaimed,
        not_examined: Some(checked.not_examined),
        commits_walked: found.since.map(|count| count.walked),
        commits_reporting: found.since.map(|count| count.reporting),
        commits_not_examined: found.since.map(|count| count.not_examined),
        form: ListsForm::Inline,
        lists_file: None,
    };
    if let Some(file) = super::bounded_lists::place(repo, PRIMITIVE, PROJECT, &result, &lists)? {
        result.done_specs = None;
        result.unclaimed = None;
        result.not_examined = None;
        result.exempt_paths = None;
        result.form = ListsForm::File;
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// Each commit's claims, attributed once per walk of `since`: a `done` spec's
/// window and the project's overlap, and so do the windows of neighbouring
/// commits. A claim reads only the commit's own tree and its parent's, its
/// directories, checked boxes, `planned` and tag alike (spec 083, AC19, AC20 and
/// AC25), so
/// one memo serves every commit the walk checks at, whatever specs each holds.
#[derive(Default)]
struct ClaimsMemo {
    claims: HashMap<Oid, CommitClaims>,
    /// [`Attributor::may_claim`] by commit.
    may_claim: HashMap<Oid, std::rc::Rc<Vec<FeatureForm>>>,
}

impl ClaimsMemo {
    fn may_claim(
        &mut self,
        attributor: &Attributor<'_>,
        commit: &Commit<'_>,
    ) -> Result<std::rc::Rc<Vec<FeatureForm>>> {
        if let Some(forms) = self.may_claim.get(&commit.id()) {
            return Ok(std::rc::Rc::clone(forms));
        }
        let forms = std::rc::Rc::new(attributor.may_claim(commit)?);
        self.may_claim
            .insert(commit.id(), std::rc::Rc::clone(&forms));
        Ok(forms)
    }

    fn of(&mut self, attributor: &Attributor<'_>, commit: &Commit<'_>) -> Result<CommitClaims> {
        if let Some(claims) = self.claims.get(&commit.id()) {
            return Ok(claims.clone());
        }
        let claims = attributor.claims(commit)?;
        self.claims.insert(commit.id(), claims.clone());
        Ok(claims)
    }
}

/// One spec the commit's tree holds.
struct TreeSpec {
    form: FeatureForm,
    directory: String,
    /// `None` when the tree holds no `spec.md` for it, or one stating no status.
    status: Option<String>,
    plan: PlanEntries,
}

/// The rule of the commit a check ends at, and the walked commits' rules.
#[derive(Clone, Copy)]
struct Ends<'a> {
    /// The rule of the commit the check runs at, whose entries' file order the
    /// counts start in.
    end: &'a CodeRule,
    rules: &'a CommitRules<'a>,
}

/// Run the check at the commit `at`.
fn check_at(
    project: &ProjectRepository,
    repo: &Path,
    specs_root: &str,
    at: &Commit<'_>,
    ends: Ends<'_>,
    memo: &mut ClaimsMemo,
) -> Result<Checked> {
    let repository = &project.repository;
    let tree = at.tree()?;
    let attributor = Attributor::at_tree(project, repo, specs_root, &tree)?;
    let mut specs = Vec::new();
    for (form, directory) in attributor.specs() {
        let spec = project.to_git(&format!("{specs_root}/{directory}/spec.md"));
        let status = blob_text(repository, &tree, &spec)?
            .and_then(|text| frontmatter_status(&text, Path::new(&spec)));
        specs.push(TreeSpec {
            form: form.clone(),
            directory: directory.clone(),
            status,
            plan: attributor.plan_of(directory)?,
        });
    }
    let mut shares: Vec<SpecShare<'_>> = specs
        .iter()
        .map(|spec| SpecShare::new(&attributor, &spec.form, &spec.directory, &spec.plan))
        .collect();
    let mut checked = Checked {
        left_out: LeftOut::ordered_by(ends.end),
        ..Checked::default()
    };
    let subject = DoneSubject {
        project,
        specs_root,
        attributor: &attributor,
        at,
        tree: &tree,
        specs: &specs,
        ends,
    };
    checked
        .not_examined
        .extend(unnamed_not_examined(attributor.unnamed_specs()));
    for (index, spec) in specs.iter().enumerate() {
        match spec.status.as_deref() {
            Some("done") => {}
            Some(_) => continue,
            None => {
                checked.not_examined.push(UnreviewedNotExamined {
                    subject: spec.directory.clone(),
                    reason: "the commit holds no `spec.md` for it, or one stating no status, so \
                             whether it is `done` is unknown"
                        .into(),
                });
                continue;
            }
        }
        match subject.code(index, &mut shares, memo, &mut checked.left_out)? {
            Ok(DoneCode { found, unreadable }) => {
                checked.examined += 1;
                checked.done_specs.extend(found);
                note_unreadable(&mut checked.not_examined, &spec.directory, &unreadable);
            }
            Err(reason) => checked.not_examined.push(UnreviewedNotExamined {
                subject: spec.directory.clone(),
                reason,
            }),
        }
    }
    let record = project.to_git(&ReviewSubject::Project.record_rel(specs_root));
    let unparsed =
        tree_entry_id(&tree, &record).is_some() && record_at(repository, &tree, &record)?.is_none();
    let placed = if unparsed {
        Err(format!(
            "`{}` as the commit holds it does not parse, so where its window starts is unknown",
            ReviewSubject::Project.record_rel(specs_root)
        ))
    } else {
        project_scope_at(project, repo, specs_root, at, None, ends.rules)?
            .map_err(|not_placed| not_placed.reason(specs_root))
    };
    match placed {
        Ok(scope) => {
            checked.examined += 1;
            checked.left_out.join(scope.left_out);
            note_unreadable(&mut checked.not_examined, PROJECT, &scope.unreadable);
            if !scope.scope.is_empty() || !scope.deleted.is_empty() {
                checked.unclaimed = Some(UnreviewedUnclaimed {
                    window_start: scope.diff_base,
                    paths: scope.scope.into_iter().collect(),
                    deleted: scope.deleted.into_iter().collect(),
                    commits: scope.code_commits,
                });
            }
        }
        Err(reason) => checked.not_examined.push(UnreviewedNotExamined {
            subject: PROJECT.into(),
            reason,
        }),
    }
    checked.forget_reported();
    checked.left_out.prefer(ends.end, specs_root);
    Ok(checked)
}

/// What a `done` spec's code is read from: the commit, its tree and its specs.
struct DoneSubject<'a> {
    project: &'a ProjectRepository,
    specs_root: &'a str,
    attributor: &'a Attributor<'a>,
    at: &'a Commit<'a>,
    tree: &'a Tree<'a>,
    specs: &'a [TreeSpec],
    ends: Ends<'a>,
}

/// Why a `done` spec whose history is cut was not examined.
const SHALLOW: &str = "the history is shallow and stops at or before its window's start: run `git \
                       fetch --unshallow`";

impl DoneSubject<'_> {
    /// The commit the spec's window starts after, as `compute-review-scope`
    /// would place it at this commit, or why it cannot be placed.
    fn window_start(&self, spec: &TreeSpec) -> Result<std::result::Result<String, String>> {
        let repository = &self.project.repository;
        let record = self.project.to_git(&format!(
            "{}/{}/{REVIEW_RECORD_FILE}",
            self.specs_root, spec.directory
        ));
        if tree_entry_id(self.tree, &record).is_some()
            && record_at(repository, self.tree, &record)?.is_none()
        {
            return Ok(Err(format!(
                "its `{REVIEW_RECORD_FILE}` as the commit holds it does not parse, so where its \
                 window starts is unknown"
            )));
        }
        let start = match base_at(
            self.project,
            self.specs_root,
            &spec.directory,
            self.at,
            None,
        ) {
            Ok((start, _, _)) => start,
            Err(PrimitiveError::ShallowHistory { .. }) => return Ok(Err(SHALLOW.into())),
            Err(error) => return Err(error),
        };
        if start.is_empty() {
            return Ok(Err(
                "no commit sets it `done` or records a review of it, so its window has no start"
                    .into(),
            ));
        }
        Ok(Ok(start))
    }

    /// What the shares of `claims` held by the `in-progress` specs that claim it, beside
    /// the `done` spec at `index`, give them: the paths their gates review, and those they
    /// owe and cannot read (spec 083, AC31).
    ///
    /// # Errors
    ///
    /// As [`SpecShare::split`].
    fn in_hand(
        &self,
        index: usize,
        shares: &mut [SpecShare<'_>],
        claims: &CommitClaims,
    ) -> Result<(BTreeSet<String>, BTreeSet<PathBytes>)> {
        let mut in_hand = (BTreeSet::new(), BTreeSet::new());
        for (other, share) in shares.iter_mut().enumerate() {
            let candidate = &self.specs[other];
            if other != index
                && candidate.status.as_deref() == Some("in-progress")
                && claims.is_claimed_by(&candidate.form)
            {
                let Share {
                    own, unreadable, ..
                } = share.split(claims.clone())?;
                in_hand.0.extend(own);
                in_hand.1.extend(unreadable);
            }
        }
        Ok(in_hand)
    }

    /// The unreviewed code of the `done` spec at `index`: `None` when it holds
    /// none, and the reason as the inner `Err` when its window cannot be placed.
    ///
    /// The window is `compute-review-scope`'s at this commit, and each commit's
    /// share [`SpecShare`]'s, less any path an `in-progress` spec's share of the
    /// same commit holds, whose gate reviews it. A commit no spec claims gives the
    /// spec each path its plan alone listed as that commit's own tree held it, the
    /// spec below `done` then, so a path a review before that commit could not read
    /// is reported here once the spec is `done` (spec 083, AC19). What a staging
    /// spec folded into the spec below `done` brought joins wherever the window
    /// starts, as a review's scope takes it.
    fn code(
        &self,
        index: usize,
        shares: &mut [SpecShare<'_>],
        memo: &mut ClaimsMemo,
        left_out: &mut LeftOut,
    ) -> Result<std::result::Result<DoneCode, String>> {
        let repository = &self.project.repository;
        let spec = &self.specs[index];
        let start = match self.window_start(spec)? {
            Ok(start) => start,
            Err(reason) => return Ok(Err(reason)),
        };
        let fold = FoldTest {
            project: self.project,
            specs_root: self.specs_root,
            attributor: self.attributor,
            target: &spec.form,
        };
        let window = commits_between(repository, self.at.id(), Oid::from_str(&start)?)?;
        let mut changed: BTreeSet<String> = BTreeSet::new();
        let mut unreadable: BTreeSet<PathBytes> = BTreeSet::new();
        let mut folded = Vec::new();
        let mut giving: BTreeSet<Oid> = BTreeSet::new();
        for oid in window {
            let commit = repository.find_commit(oid)?;
            // The diff is read only for a commit that may give this spec a path,
            // or may have folded a staging spec: most of a long window is neither.
            let may_fold = fold.may_have_folded(&commit)?;
            if !may_fold
                && !self.attributor.may_give(
                    &commit,
                    &memo.may_claim(self.attributor, &commit)?,
                    &spec.form,
                )?
            {
                continue;
            }
            let claims = memo.of(self.attributor, &commit)?;
            if may_fold {
                folded.extend(fold.committed(&commit, &claims.paths)?);
            }
            if !claims.gives_to(&spec.form) {
                continue;
            }
            let (in_hand, unreadable_in_hand) = self.in_hand(index, shares, &claims)?;
            let rule = self.ends.rules.of(&commit.tree()?)?;
            let share = shares[index].split(claims)?;
            let own: Vec<String> = share
                .own
                .into_iter()
                .filter(|path| !in_hand.contains(path))
                .filter(|path| left_out.keeps(&rule, path, self.specs_root))
                .collect();
            let owed: Vec<PathBytes> = share
                .unreadable
                .into_iter()
                .filter(|path| !unreadable_in_hand.contains(path))
                .collect();
            if !own.is_empty() || !owed.is_empty() {
                giving.insert(oid);
            }
            changed.extend(own);
            unreadable.extend(owed);
        }
        let in_tree = |path: &str| holds(self.project, self.tree, path);
        // Each path a fold brought is judged by the rule of the commit that brought
        // it, as the window's are (spec 081, AC15). Code alone joins, so a staging
        // commit that brought only artifacts, or only paths its rule leaves out,
        // gives the spec no path and is not counted among the commits that did.
        let brought = match fold.brought(self.at.id(), &in_tree, &folded, self.ends.rules) {
            Ok(brought) => brought,
            Err(PrimitiveError::ShallowHistory { .. }) => return Ok(Err(SHALLOW.into())),
            Err(error) => return Err(error),
        };
        changed.extend(
            brought
                .kept
                .into_iter()
                .filter(|path| !is_project_artifact(path, self.specs_root)),
        );
        giving.extend(brought.commits);
        left_out.join(brought.left_out);
        unreadable.extend(brought.unreadable);
        if changed.is_empty() {
            return Ok(Ok(DoneCode {
                found: None,
                unreadable,
            }));
        }
        let (paths, deleted) = changed.into_iter().partition(|path| in_tree(path));
        Ok(Ok(DoneCode {
            found: Some(UnreviewedDoneSpec {
                feature: spec.directory.clone(),
                window_start: start,
                paths,
                deleted,
                commits: giving.len(),
            }),
            unreadable,
        }))
    }
}

/// What a `done` spec's window holds that no review has read ([`DoneSubject::code`]).
struct DoneCode {
    /// Its unreviewed code, `None` when there is none.
    found: Option<UnreviewedDoneSpec>,
    /// Each path its window owes it that no review can read (spec 083, AC31).
    unreadable: BTreeSet<PathBytes>,
}

/// Each spec directory a commit's tree holds whose name is not UTF-8, by its lossy
/// spelling, as a subject not examined: it is never opened, so whether it is `done` and
/// what it owes are unknown while the tree holds it (spec 083, AC31).
fn unnamed_not_examined(
    directories: &[String],
) -> impl Iterator<Item = UnreviewedNotExamined> + '_ {
    directories.iter().map(|directory| UnreviewedNotExamined {
        subject: directory.clone(),
        reason: "its name is not UTF-8, so it is never opened, and whether it is `done` and \
                 what code it owes are unknown"
            .into(),
    })
}

/// Note `subject` not examined when its window holds `unreadable`, paths no review can
/// read, beside the code reported for it (spec 083, AC31).
fn note_unreadable(
    not_examined: &mut Vec<UnreviewedNotExamined>,
    subject: &str,
    unreadable: &BTreeSet<PathBytes>,
) {
    if !unreadable.is_empty() {
        not_examined.push(UnreviewedNotExamined {
            subject: subject.to_string(),
            reason: unreadable_reason(unreadable),
        });
    }
}

/// The `not-examined` reason of a subject whose window holds `unreadable`, paths no
/// review can read (spec 083, AC31), each named by its lossy spelling, which no
/// reader opens.
fn unreadable_reason(unreadable: &BTreeSet<PathBytes>) -> String {
    let names: Vec<String> = unreadable
        .iter()
        .map(|path| format!("`{}`", path.name))
        .collect();
    format!(
        "its window holds {} path{} no review can read, its name not UTF-8 or its owner \
         unknown, which a review of it names and moves past: {}",
        names.len(),
        if names.len() == 1 { "" } else { "s" },
        names.join(", ")
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::primitives::git_fixture::{commit_all, subdirectory_project, write};
    use crate::primitives::write_review;

    /// A dangling `.ductus/config.toml` is reported naming the file, never
    /// read as an absent config.
    #[cfg(unix)]
    #[test]
    fn a_dangling_config_is_reported_not_read_as_absent() {
        let repo = crate::primitives::dangling_config_project();
        let err = unreviewed_push(repo.path()).unwrap_err();
        assert!(err.to_string().contains("config.toml"), "{err}");
    }

    use crate::schema::primitives::{ExemptPathCount, ReviewFinding, SeedOutcome, WriteReviewArgs};
    use crate::schema::severity::ReviewSeverity;

    /// A project with spec 001 on disk and in history.
    fn project_with_a_spec(root: &Path) -> Repository {
        let repository = Repository::init(root).unwrap();
        write(
            &root.join("specs/001-a/spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# A\n",
        );
        commit_all(&repository, "spec(001): add");
        repository
    }

    /// Write `file` and commit it under `subject`.
    fn change(root: &Path, repository: &Repository, file: &str, subject: &str) -> Oid {
        write(&root.join(file), &format!("{subject}\n"));
        commit_all(repository, subject)
    }

    /// Write `file` and commit it with a box checked in `specs/{dir}/tasks.md`, as
    /// `/ductus:implement` commits a task's code with its tick: the commit is that
    /// spec's by its directory, whatever `subject` says (spec 083, AC20).
    fn change_in(
        root: &Path,
        repository: &Repository,
        file: &str,
        dir: &str,
        subject: &str,
    ) -> Oid {
        let tasks = root.join(format!("specs/{dir}/tasks.md"));
        let held = std::fs::read_to_string(&tasks).unwrap_or_default();
        write(&tasks, &format!("{held}- [x] {subject}\n"));
        write(&root.join(file), &format!("{subject}\n"));
        commit_all(repository, subject)
    }

    /// Write `file` and commit it checking a box in the `tasks.md` of each of
    /// `dirs`, after a commit adding each box unchecked: the commit's code is each
    /// of those specs' (spec 083, AC20).
    fn change_checking(
        root: &Path,
        repository: &Repository,
        file: &str,
        dirs: &[&str],
        subject: &str,
    ) -> Oid {
        let tasks = |dir: &str| root.join(format!("specs/{dir}/tasks.md"));
        for dir in dirs {
            let held = std::fs::read_to_string(tasks(dir)).unwrap_or_default();
            write(&tasks(dir), &format!("{held}- [ ] {subject}\n"));
        }
        commit_all(repository, "tasks: a box to check");
        for dir in dirs {
            let held = std::fs::read_to_string(tasks(dir)).unwrap();
            let checked = format!("- [x] {subject}\n");
            write(
                &tasks(dir),
                &held.replace(&format!("- [ ] {subject}\n"), &checked),
            );
        }
        write(&root.join(file), &format!("{subject}\n"));
        commit_all(repository, subject)
    }

    /// Write `file` and commit it with a line added to `notes.md` in each of
    /// `dirs`, no box checked: the commit is each of those specs' by its
    /// directory, whatever `subject` says, and with no box it goes to the spec the
    /// tag `subject` carries names (spec 083, AC26), or with none is divided by the
    /// plans, a spec `done` before it keeping its own directory while one below
    /// `done` shares it (AC20 and AC21).
    fn change_touching(
        root: &Path,
        repository: &Repository,
        file: &str,
        dirs: &[&str],
        subject: &str,
    ) -> Oid {
        for dir in dirs {
            let notes = root.join(format!("specs/{dir}/notes.md"));
            let held = std::fs::read_to_string(&notes).unwrap_or_default();
            write(&notes, &format!("{held}{subject}\n"));
        }
        write(&root.join(file), &format!("{subject}\n"));
        commit_all(repository, subject)
    }

    /// Seed the project record and commit it with `hooks/pre-push`, as an
    /// install commits its seed with the files it brought.
    fn install(root: &Path, repository: &Repository) -> Oid {
        let seeded = write_review::run(
            &WriteReviewArgs {
                seed: true,
                ..WriteReviewArgs::default()
            },
            root,
        )
        .unwrap();
        assert_eq!(seeded.seed, Some(SeedOutcome::Written));
        change(root, repository, "hooks/pre-push", "chore: install")
    }

    fn window_at_head(
        root: &Path,
        repository: &Repository,
    ) -> std::result::Result<ProjectWindow, NotPlaced> {
        let project = ProjectRepository::discover(root).unwrap();
        let head = repository.head().unwrap().peel_to_commit().unwrap();
        project_window(&project, "specs", &head).unwrap()
    }

    fn scope_paths(root: &Path) -> Vec<String> {
        project_scope(root, None)
            .unwrap()
            .unwrap()
            .scope
            .into_iter()
            .collect()
    }

    /// Record a project review of the window after `base`, with `findings`.
    fn review(root: &Path, repository: &Repository, base: Oid, findings: Vec<ReviewFinding>) {
        let head = repository.head().unwrap().peel_to_commit().unwrap().id();
        write_review::run(
            &WriteReviewArgs {
                reviewed_at: "2026-11-24T00:00:00Z".into(),
                reviewed_against: head.to_string(),
                diff_base: base.to_string(),
                unread: Some(Vec::new()),
                findings,
                ..WriteReviewArgs::default()
            },
            root,
        )
        .unwrap();
    }

    #[test]
    fn a_commit_with_no_project_record_places_no_window() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        change(tmp.path(), &repository, "src/a.rs", "chore: tidy");
        assert_eq!(
            window_at_head(tmp.path(), &repository),
            Err(NotPlaced::NoRecord)
        );
        assert_eq!(
            project_scope(tmp.path(), None).unwrap(),
            Err(NotPlaced::NoRecord)
        );
        // An uncommitted seed is not in the commit either.
        write_review::run(
            &WriteReviewArgs {
                seed: true,
                ..WriteReviewArgs::default()
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(
            window_at_head(tmp.path(), &repository),
            Err(NotPlaced::NoRecord)
        );
    }

    /// A seed's window starts after the commit that added it, so the files that
    /// commit brought are outside it, and the code committed later is inside.
    #[test]
    fn a_seeds_window_starts_after_the_commit_that_added_it() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        change(
            tmp.path(),
            &repository,
            "src/before.rs",
            "chore: before the seed",
        );
        let added = install(tmp.path(), &repository);
        change(tmp.path(), &repository, "src/a.rs", "chore: tidy");
        let window = window_at_head(tmp.path(), &repository).unwrap();
        assert_eq!(
            window.start, added,
            "not the seed's reviewed-against, its parent"
        );
        assert_eq!(scope_paths(tmp.path()), ["src/a.rs"]);
    }

    /// Only committed code no spec claims is the project's: a claimed commit's
    /// code, an artifact, a deleted file and uncommitted work are not.
    #[test]
    fn the_scope_holds_only_committed_code_no_spec_claims() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        change(tmp.path(), &repository, "src/unclaimed.rs", "chore: tidy");
        change_in(
            tmp.path(),
            &repository,
            "src/claimed.rs",
            "001-a",
            "fix(001): a bug",
        );
        change(
            tmp.path(),
            &repository,
            "specs/001-a/plan.md",
            "plan the spec",
        );
        change(tmp.path(), &repository, "AGENTS.md", "docs: agents");
        change(
            tmp.path(),
            &repository,
            "specs/inbox.md",
            "chore: log an item",
        );
        change(tmp.path(), &repository, "src/gone.rs", "chore: add a file");
        std::fs::remove_file(tmp.path().join("src/gone.rs")).unwrap();
        commit_all(&repository, "chore: remove it");
        write(&tmp.path().join("src/uncommitted.rs"), "fn u() {}\n");
        let scope = project_scope(tmp.path(), None).unwrap().unwrap();
        assert_eq!(
            scope.scope.iter().map(String::as_str).collect::<Vec<_>>(),
            ["src/unclaimed.rs"]
        );
        assert_eq!(scope.commits.examined, 7);
        assert_eq!(
            scope.commits.unclaimed, 5,
            "tidy, agents, inbox, add and remove"
        );
    }

    /// The specs that may claim a commit are those the commit's tree holds: a
    /// spec directory on disk and not committed claims nothing.
    #[test]
    fn an_uncommitted_spec_directory_claims_no_commit() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        change(
            tmp.path(),
            &repository,
            "src/a.rs",
            "fix(002): named before its spec",
        );
        write(
            &tmp.path().join("specs/002-b/spec.md"),
            "---\nstatus: draft\n---\n",
        );
        assert_eq!(scope_paths(tmp.path()), ["src/a.rs"]);
    }

    /// A finished review's next window starts after the commit that committed
    /// its record, which holds its fixes, so they are not owed a second review.
    #[test]
    fn a_finished_reviews_window_starts_after_the_commit_finishing_it() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        let added = install(tmp.path(), &repository);
        change(tmp.path(), &repository, "src/a.rs", "chore: tidy");
        review(tmp.path(), &repository, added, Vec::new());
        // The review's fix rides in the commit that commits its record.
        let finishing = change(
            tmp.path(),
            &repository,
            "src/a.rs",
            "chore: review, with a fix",
        );
        let window = window_at_head(tmp.path(), &repository).unwrap();
        assert_eq!(window.start, finishing);
        assert_eq!(scope_paths(tmp.path()), [] as [&str; 0]);
        change(tmp.path(), &repository, "src/b.rs", "chore: later");
        assert_eq!(scope_paths(tmp.path()), ["src/b.rs"]);
    }

    /// A review whose record is held starts the next window at the
    /// `reviewed-against` it read up to, and hands on what it leaves open.
    #[test]
    fn a_held_reviews_window_starts_at_its_reviewed_against() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        let added = install(tmp.path(), &repository);
        let read_up_to = change(tmp.path(), &repository, "src/a.rs", "chore: tidy");
        let must = ReviewFinding {
            site: Some("walk".into()),
            rule: "BE-INPUT-001".into(),
            severity: ReviewSeverity::Must,
            file: "src/a.rs".into(),
            line_range: "1-1".into(),
            confidence: "high".into(),
            summary: "a summary".into(),
            finding: "a finding".into(),
            rule_text: "the rule".into(),
            auto_fixable: false,
            suggested_fix: String::new(),
            disposition: crate::schema::primitives::Disposition::default(),
            decision_key: None,
        };
        review(tmp.path(), &repository, added, vec![must]);
        change(
            tmp.path(),
            &repository,
            "src/fix.rs",
            "chore: review, with a fix",
        );
        let window = window_at_head(tmp.path(), &repository).unwrap();
        assert_eq!(window.start, read_up_to);
        assert_eq!(window.carried, ["src/a.rs"]);
        // The fix is after `reviewed-against`, and the open finding's file is
        // held although no commit in the window changed it.
        assert_eq!(scope_paths(tmp.path()), ["src/a.rs", "src/fix.rs"]);
    }

    /// `--since` is used verbatim, with no record needed to place it.
    #[test]
    fn a_named_start_is_used_verbatim() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        let first = change(tmp.path(), &repository, "src/a.rs", "chore: first");
        change(tmp.path(), &repository, "src/b.rs", "chore: second");
        let scope = project_scope(tmp.path(), Some(&first.to_string()))
            .unwrap()
            .unwrap();
        assert_eq!(scope.diff_base, first.to_string());
        assert_eq!(scope.scope.into_iter().collect::<Vec<_>>(), ["src/b.rs"]);
        assert!(project_scope(tmp.path(), Some("no-such-ref")).is_err());
    }

    /// The record is found by its path from the git work tree, so a project in
    /// a subdirectory places its window as one at the root does.
    #[test]
    fn a_project_in_a_subdirectory_places_its_window() {
        let tmp = tempfile::tempdir().unwrap();
        let (repository, project) = subdirectory_project(tmp.path());
        write(
            &project.join("specs/001-a/spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# A\n",
        );
        commit_all(&repository, "spec(001): add");
        let added = install(&project, &repository);
        change(&project, &repository, "src/a.rs", "chore: tidy");
        change(
            tmp.path(),
            &repository,
            "elsewhere/b.rs",
            "chore: another project",
        );
        assert_eq!(window_at_head(&project, &repository).unwrap().start, added);
        assert_eq!(scope_paths(&project), ["src/a.rs"]);
    }

    /// A shallow clone whose history stops at the commit holding the seed
    /// cannot say that commit added it.
    #[test]
    fn a_shallow_clone_cut_at_the_seed_places_no_window() {
        let tmp = tempfile::tempdir().unwrap();
        let origin = tmp.path().join("origin");
        let repository = project_with_a_spec(&origin);
        install(&origin, &repository);
        change(&origin, &repository, "src/a.rs", "chore: tidy");
        let clone = tmp.path().join("clone");
        let status = std::process::Command::new("git")
            .args(["clone", "--quiet", "--depth", "1"])
            .arg(format!("file://{}", origin.display()))
            .arg(&clone)
            .status()
            .unwrap();
        assert!(status.success());
        let cloned = Repository::open(&clone).unwrap();
        assert!(cloned.is_shallow());
        assert_eq!(window_at_head(&clone, &cloned), Err(NotPlaced::Shallow));
    }

    // -- `check-unreviewed-code` (spec 084, AC4 and AC17) --------------------

    fn spec(status: &str) -> String {
        format!("---\nstatus: {status}\ndependencies: []\n---\n\n# S\n")
    }

    /// A clean review record of a run at `stamp` that read its scope.
    fn clean_record(feature: &str, stamp: &str) -> String {
        format!(
            "---\nspec: {feature}\nlast-run: {stamp}\nmust-violations: 0\nshould-violations: 0\n\
             low-confidence: 0\nunread: []\nblocking: false\ndispositions:\n  fixed: 0\n  \
             deferred: 0\n  waived: 0\n  undispositioned: 0\n---\n\n# Review\n"
        )
    }

    /// Write `body` to `file` and commit it under `subject`.
    fn put(root: &Path, repository: &Repository, file: &str, body: &str, subject: &str) -> Oid {
        write(&root.join(file), body);
        commit_all(repository, subject)
    }

    /// Spec 002-b beside 001-a: started, its code committed, reviewed, and set
    /// `done`. Returns the commit finishing its review.
    fn a_done_spec(root: &Path, repository: &Repository) -> Oid {
        put(
            root,
            repository,
            "specs/002-b/spec.md",
            &spec("in-progress"),
            "status(002): start",
        );
        change_in(root, repository, "src/b.rs", "002-b", "feat(002): its code");
        let reviewed = put(
            root,
            repository,
            "specs/002-b/review.md",
            &clean_record("002-b", "2026-11-01T00:00:00Z"),
            "review(002): clean",
        );
        put(
            root,
            repository,
            "specs/002-b/spec.md",
            &spec("done"),
            "status(002): done",
        );
        reviewed
    }

    fn check(root: &Path) -> Checked {
        compute(&CheckUnreviewedCodeArgs::default(), root)
            .unwrap()
            .checked
    }

    fn check_at_rev(root: &Path, at: Oid) -> Checked {
        let args = CheckUnreviewedCodeArgs {
            at: Some(at.to_string()),
            since: None,
        };
        compute(&args, root).unwrap().checked
    }

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    /// AC4's three directions: a `done` spec's code and the code no spec claims
    /// are reported, each with its window, and an `in-progress` spec's is not.
    #[test]
    fn a_done_specs_code_and_unclaimed_code_are_reported_and_an_open_specs_is_not() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        let added = install(tmp.path(), &repository);
        let reviewed = a_done_spec(tmp.path(), &repository);
        assert_eq!(check(tmp.path()).state(), UnreviewedState::None);
        assert_eq!(check(tmp.path()).examined, 2, "002-b and the project");

        change_in(
            tmp.path(),
            &repository,
            "src/b2.rs",
            "002-b",
            "fix(002): while done",
        );
        change_in(
            tmp.path(),
            &repository,
            "src/a.rs",
            "001-a",
            "fix(001): in hand",
        );
        change(tmp.path(), &repository, "src/u.rs", "chore: nobody's");
        let found = check(tmp.path());
        assert_eq!(found.state(), UnreviewedState::Found);
        assert_eq!(
            found.done_specs,
            [UnreviewedDoneSpec {
                feature: "002-b".into(),
                window_start: reviewed.to_string(),
                paths: strings(&["src/b2.rs"]),
                deleted: Vec::new(),
                commits: 1,
            }]
        );
        assert_eq!(
            found.unclaimed,
            Some(UnreviewedUnclaimed {
                window_start: added.to_string(),
                paths: strings(&["src/u.rs"]),
                deleted: Vec::new(),
                commits: 1,
            })
        );
        assert_eq!(found.not_examined, []);
        assert_eq!(found.reported_paths(), 2);
    }

    /// What the check reports, a review clears: a record committed for the
    /// `done` spec, and one for the project, leave nothing reported.
    #[test]
    fn a_committed_review_of_what_is_reported_clears_it() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        let added = install(tmp.path(), &repository);
        a_done_spec(tmp.path(), &repository);
        change_in(
            tmp.path(),
            &repository,
            "src/b2.rs",
            "002-b",
            "fix(002): while done",
        );
        change(tmp.path(), &repository, "src/u.rs", "chore: nobody's");
        std::fs::remove_file(tmp.path().join("src/u.rs")).unwrap();
        commit_all(&repository, "chore: remove it");
        let found = check(tmp.path());
        // A window holding only a deletion is still reported, with nothing to read.
        let unclaimed = found.unclaimed.unwrap();
        assert_eq!(unclaimed.paths, [] as [&str; 0]);
        assert_eq!(unclaimed.deleted, ["src/u.rs"]);
        assert_eq!(unclaimed.commits, 2);

        put(
            tmp.path(),
            &repository,
            "specs/002-b/review.md",
            &clean_record("002-b", "2026-11-02T00:00:00Z"),
            "review(002): the code changed while done",
        );
        let after = check(tmp.path());
        assert!(after.done_specs.is_empty(), "{:?}", after.done_specs);
        assert!(after.unclaimed.is_some());

        review(tmp.path(), &repository, added, Vec::new());
        commit_all(&repository, "review: the project");
        assert_eq!(check(tmp.path()).state(), UnreviewedState::None);
    }

    /// AC7: a `done` spec no review has recorded starts its window at the commit
    /// that set it `done`, so its code changed after that commit is reported and
    /// none before.
    #[test]
    fn an_unreviewed_done_spec_reports_its_code_after_the_commit_that_set_it_done() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        put(
            tmp.path(),
            &repository,
            "specs/002-b/spec.md",
            &spec("in-progress"),
            "status(002): start",
        );
        change_in(
            tmp.path(),
            &repository,
            "src/before.rs",
            "002-b",
            "feat(002): before",
        );
        let done = put(
            tmp.path(),
            &repository,
            "specs/002-b/spec.md",
            &spec("done"),
            "status(002): done",
        );
        assert_eq!(check(tmp.path()).state(), UnreviewedState::None);
        change_in(
            tmp.path(),
            &repository,
            "src/after.rs",
            "002-b",
            "fix(002): after",
        );
        let found = check(tmp.path());
        assert_eq!(found.done_specs.len(), 1);
        assert_eq!(found.done_specs[0].window_start, done.to_string());
        assert_eq!(found.done_specs[0].paths, ["src/after.rs"]);
    }

    /// A `done` spec whose only run stopped early keeps its reopening's start, so
    /// what that run left unread stays reported, and the start is read at the
    /// commit asked, whatever reopened the spec after it.
    #[test]
    fn a_done_spec_whose_only_run_stopped_early_reports_from_its_reopenings_start() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        let before = repository.head().unwrap().target().unwrap();
        put(
            tmp.path(),
            &repository,
            "specs/002-b/spec.md",
            &spec("in-progress"),
            "status(002): start",
        );
        change_in(
            tmp.path(),
            &repository,
            "src/b.rs",
            "002-b",
            "feat(002): its code",
        );
        put(
            tmp.path(),
            &repository,
            "specs/002-b/review.md",
            &clean_record("002-b", "2026-11-01T00:00:00Z")
                .replace("unread: []\n", "unread: []\nbudget-stop: true\n"),
            "review(002): stopped early",
        );
        let done = put(
            tmp.path(),
            &repository,
            "specs/002-b/spec.md",
            &spec("done"),
            "status(002): done",
        );
        let at_done = check(tmp.path());
        assert_eq!(at_done.done_specs.len(), 1);
        assert_eq!(at_done.done_specs[0].window_start, before.to_string());
        assert_eq!(at_done.done_specs[0].paths, ["src/b.rs"]);
        put(
            tmp.path(),
            &repository,
            "specs/002-b/spec.md",
            &spec("in-progress"),
            "status(002): reopen",
        );
        change_in(
            tmp.path(),
            &repository,
            "src/b3.rs",
            "002-b",
            "feat(002): more",
        );
        put(
            tmp.path(),
            &repository,
            "specs/002-b/spec.md",
            &spec("done"),
            "status(002): done again",
        );
        assert_eq!(check_at_rev(tmp.path(), done), at_done);
    }

    /// A path both a `done` and an `in-progress` spec take, a commit checking a box
    /// of each, passes while that spec is `in-progress`, since its gate reviews it;
    /// one a `done` spec shares with a spec at any other status is reported, and so
    /// is one two `done` specs share, a commit checking no box of either, under each
    /// whose window holds the commit. The pass defers and discharges nothing: once
    /// the open spec is `done`, the path is the other's to review.
    #[test]
    fn a_path_an_in_progress_spec_also_claims_passes() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        a_done_spec(tmp.path(), &repository);
        put(
            tmp.path(),
            &repository,
            "specs/003-c/spec.md",
            &spec("planned"),
            "spec(003): add",
        );
        change_checking(
            tmp.path(),
            &repository,
            "src/open.rs",
            &["001-a", "002-b"],
            "fix(001, 002): both",
        );
        assert_eq!(check(tmp.path()).state(), UnreviewedState::None);
        change_checking(
            tmp.path(),
            &repository,
            "src/planned.rs",
            &["002-b", "003-c"],
            "fix(002, 003): both",
        );
        let found = check(tmp.path());
        assert_eq!(found.done_specs.len(), 1);
        assert_eq!(found.done_specs[0].paths, ["src/planned.rs"]);

        put(
            tmp.path(),
            &repository,
            "specs/001-a/spec.md",
            &spec("done"),
            "status(001): done",
        );
        // Untagged, since a tag would break the tie (spec 083, AC26).
        change_touching(
            tmp.path(),
            &repository,
            "src/two.rs",
            &["001-a", "002-b"],
            "chore: two done",
        );
        let found = check(tmp.path());
        let reported: Vec<(&str, &[String])> = found
            .done_specs
            .iter()
            .map(|spec| (spec.feature.as_str(), spec.paths.as_slice()))
            .collect();
        assert_eq!(
            reported,
            [
                ("001-a", &strings(&["src/two.rs"])[..]),
                (
                    "002-b",
                    &strings(&["src/open.rs", "src/planned.rs", "src/two.rs"])[..]
                ),
            ]
        );
    }

    /// A commit two open specs' directories claim, checking no box and tagged a
    /// `done` spec neither directory belongs to, gives that spec its code, so the
    /// check reports it under the `done` spec, whose walk reads the commit though it
    /// claims neither directory; untagged, the open specs share it and nothing is
    /// reported (spec 083, AC26).
    #[test]
    fn a_commit_two_open_directories_claim_tagged_a_done_spec_is_reported_under_it() {
        for (subject, reported) in [
            ("fix(002): a sweep tagged the done spec", true),
            ("chore: an untagged sweep", false),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let repository = project_with_a_spec(tmp.path());
            install(tmp.path(), &repository);
            a_done_spec(tmp.path(), &repository);
            put(
                tmp.path(),
                &repository,
                "specs/003-c/spec.md",
                &spec("planned"),
                "spec(003): add",
            );
            change_touching(
                tmp.path(),
                &repository,
                "src/swept.rs",
                &["001-a", "003-c"],
                subject,
            );
            let expected = if reported {
                vec![("002-b".to_string(), strings(&["src/swept.rs"]))]
            } else {
                Vec::new()
            };
            assert_eq!(reporters(&check(tmp.path())), expected, "{subject}");
        }
    }

    /// A commit editing the directories of an open spec and a `done` one, checking
    /// no box, gives the open spec the code, the path the `done` spec's plan lists
    /// among it, and the `done` spec only its own directory, so the check reports
    /// nothing for it (spec 083, AC21); a later commit touching only its directory
    /// is its own, and a deletion is reported apart.
    #[test]
    fn a_done_spec_a_commit_only_swept_keeps_its_directory_and_a_deletion_is_set_apart() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        a_done_spec(tmp.path(), &repository);
        put(
            tmp.path(),
            &repository,
            "specs/002-b/plan.md",
            "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n| `src/planned.rs` | Edit |\n",
            "plan(002): affected files",
        );
        // One commit checking no box, touching both specs' directories: 002 was
        // `done` before it, so the `in-progress` 001 takes every path outside
        // 002's directory, `src/planned.rs` though 002's plan lists it.
        write(&tmp.path().join("specs/001-a/notes.md"), "a\n");
        write(&tmp.path().join("specs/002-b/notes.md"), "b\n");
        write(&tmp.path().join("src/planned.rs"), "fn p() {}\n");
        write(&tmp.path().join("src/unplanned.rs"), "fn u() {}\n");
        commit_all(&repository, "both specs' notes and code");
        let found = check(tmp.path());
        assert_eq!(found.done_specs, []);
        assert_eq!(found.state(), UnreviewedState::None);
        let scope = scope_of_a(tmp.path());
        for path in ["src/planned.rs", "src/unplanned.rs"] {
            assert!(scope.iter().any(|held| held == path), "{path}: {scope:?}");
        }
        assert!(!scope.iter().any(|held| held == "specs/002-b/notes.md"));

        // A commit touching only 002's directory is 002's, whatever its plan lists.
        std::fs::remove_file(tmp.path().join("src/planned.rs")).unwrap();
        write(&tmp.path().join("specs/002-b/notes.md"), "removed\n");
        commit_all(&repository, "fix(002): remove it");
        let found = check(tmp.path());
        assert_eq!(found.done_specs[0].paths, [] as [&str; 0]);
        assert_eq!(found.done_specs[0].deleted, ["src/planned.rs"]);
        assert_eq!(found.done_specs[0].commits, 1, "the sweep gave it no path");
    }

    /// A code-only commit no spec claims gives a path the `in-progress` spec's plan
    /// alone lists to that spec, whose gate reviews it, so it is reported nowhere; a
    /// path only the `done` spec's plan lists, and one no plan lists, stay code no
    /// spec claims, the commit counted for them, or under `fix(002)` are the `done`
    /// spec's its tag names, reported under it and not as unclaimed; a commit whose
    /// only path the open spec's plan lists is not counted, nor read by its tag
    /// (spec 083, AC17 and AC27).
    #[test]
    fn a_path_an_open_specs_plan_alone_lists_is_not_unclaimed() {
        for message in ["chore: a change", "fix(002): a change"] {
            a_path_an_open_specs_plan_alone_lists_is_not_unclaimed_under(message);
        }
    }

    /// The fixture of [`a_path_an_open_specs_plan_alone_lists_is_not_unclaimed`], its commits made under `message`.
    fn a_path_an_open_specs_plan_alone_lists_is_not_unclaimed_under(message: &str) {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        let added = install(tmp.path(), &repository);
        a_done_spec(tmp.path(), &repository);
        let plan = |row: &str| {
            format!(
                "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n| `{row}` | Edit |\n"
            )
        };
        put(
            tmp.path(),
            &repository,
            "specs/001-a/plan.md",
            &plan("src/one.rs"),
            "plan(001): affected files",
        );
        put(
            tmp.path(),
            &repository,
            "specs/002-b/plan.md",
            &plan("src/done.rs"),
            "plan(002): affected files",
        );
        for file in ["src/one.rs", "src/done.rs", "src/none.rs"] {
            write(&tmp.path().join(file), "fn changed() {}\n");
        }
        commit_all(&repository, message);
        let tagged = message.starts_with("fix(002)");
        let unplanned = strings(&["src/done.rs", "src/none.rs"]);
        let unclaimed = (!tagged).then(|| UnreviewedUnclaimed {
            window_start: added.to_string(),
            paths: unplanned.clone(),
            deleted: Vec::new(),
            commits: 1,
        });
        let done = if tagged {
            vec![("002-b".to_string(), unplanned.clone())]
        } else {
            Vec::new()
        };
        let found = check(tmp.path());
        assert_eq!(found.unclaimed, unclaimed);
        assert_eq!(reporters(&found)[..found.done_specs.len()], done[..]);
        if tagged {
            assert_eq!(found.done_specs[0].commits, 1);
        }

        write(&tmp.path().join("src/one.rs"), "fn again() {}\n");
        commit_all(&repository, message);
        let found = check(tmp.path());
        assert_eq!(found.unclaimed, unclaimed);
        assert_eq!(reporters(&found)[..found.done_specs.len()], done[..]);
        if tagged {
            assert_eq!(
                found.done_specs[0].commits, 1,
                "a planned commit's tag gives nothing"
            );
        }
    }

    /// Spec 021, open with one task to do, and 030 and 040, each `done` after a
    /// review, with plans listing `src/code.rs`; then one commit checking 021's box,
    /// changing that code and editing the `spec.md` of 030 and 040, under `message`.
    fn a_tick_sweeping_two_done_specs(message: &str) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let (root, repository) = (tmp.path(), Repository::init(tmp.path()).unwrap());
        put(
            root,
            &repository,
            "specs/021-a/spec.md",
            &spec("in-progress"),
            "spec(021): start",
        );
        put(
            root,
            &repository,
            "specs/021-a/tasks.md",
            "## 1. Work\n\n- [ ] do it\n",
            "tasks(021)",
        );
        install(root, &repository);
        let plan = "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n| `src/code.rs` | Edit |\n";
        for feature in ["030-b", "040-c"] {
            write(
                &root.join(format!("specs/{feature}/spec.md")),
                &spec("in-progress"),
            );
            put(
                root,
                &repository,
                &format!("specs/{feature}/plan.md"),
                plan,
                "start",
            );
            change(root, &repository, "src/code.rs", "its code");
            put(
                root,
                &repository,
                &format!("specs/{feature}/review.md"),
                &clean_record(feature, "2026-11-01T00:00:00Z"),
                "review",
            );
            put(
                root,
                &repository,
                &format!("specs/{feature}/spec.md"),
                &spec("done"),
                "done",
            );
        }
        write(
            &root.join("specs/021-a/tasks.md"),
            "## 1. Work\n\n- [x] do it\n",
        );
        write(&root.join("src/code.rs"), "fn swept() {}\n");
        for feature in ["030-b", "040-c"] {
            write(
                &root.join(format!("specs/{feature}/spec.md")),
                &format!("{}A corrected reference.\n", spec("done")),
            );
        }
        commit_all(&repository, message);
        tmp
    }

    /// A commit checking a box of 021 gives 021 every path outside the other
    /// claimants' directories, and the two `done` specs it only swept their own
    /// directories, whatever its message names, so neither `done` spec owes a
    /// review of the code their plans list (spec 083, AC20).
    #[test]
    fn a_commit_checking_a_box_gives_its_spec_the_code_of_a_sweep_whatever_its_message() {
        for message in ["x", "feat(021): x", "fix(030): x"] {
            let tmp = a_tick_sweeping_two_done_specs(message);
            let args = crate::schema::primitives::ComputeReviewScopeArgs {
                feature: "021-a".into(),
                since: None,
            };
            let scope = crate::primitives::compute_review_scope::compute(&args, tmp.path())
                .unwrap()
                .scope;
            for path in ["src/code.rs", "specs/021-a/tasks.md"] {
                assert!(
                    scope.iter().any(|held| held == path),
                    "{message}: {path} {scope:?}"
                );
            }
            for path in ["specs/030-b/spec.md", "specs/040-c/spec.md"] {
                assert!(
                    !scope.iter().any(|held| held == path),
                    "{message}: {path} {scope:?}"
                );
            }
            let found = check(tmp.path());
            assert_eq!(found.examined, 3, "{message}: 030, 040 and the project");
            assert_eq!(found.done_specs, [], "{message}");
            assert_eq!(found.state(), UnreviewedState::None, "{message}");
        }
    }

    /// The check at a commit reads that commit alone: moving `HEAD` and the disk
    /// on every source it reads changes nothing it says there.
    #[test]
    fn the_check_at_a_commit_reads_nothing_from_head_or_the_disk() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        a_done_spec(tmp.path(), &repository);
        put(
            tmp.path(),
            &repository,
            "specs/002-b/plan.md",
            "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n| `src/planned.rs` | Edit |\n",
            "plan(002): affected files",
        );
        // Both specs `done` before the commit of both their notes, so the plans
        // `x`'s tree holds divide its code (spec 083, AC21).
        put(
            tmp.path(),
            &repository,
            "specs/001-a/spec.md",
            &spec("done"),
            "status(001): done",
        );
        write(&tmp.path().join("specs/001-a/notes.md"), "a\n");
        write(&tmp.path().join("specs/002-b/notes.md"), "b\n");
        write(&tmp.path().join("src/planned.rs"), "fn p() {}\n");
        commit_all(&repository, "both specs' notes and code");
        change_in(
            tmp.path(),
            &repository,
            "src/b2.rs",
            "002-b",
            "fix(002): while done",
        );
        let x = change(tmp.path(), &repository, "src/u.rs", "chore: nobody's");
        let at_x = check(tmp.path());
        assert_eq!(at_x.done_specs.len(), 1);
        assert_eq!(at_x.done_specs[0].paths, ["src/b2.rs", "src/planned.rs"]);
        assert!(at_x.unclaimed.is_some());

        // Each source moves after `x`: the spec's status, its plan and the other
        // claimant's, its record, the spec list, the project record, the code.
        put(
            tmp.path(),
            &repository,
            "specs/002-b/spec.md",
            &spec("in-progress"),
            "status(002): reopen",
        );
        put(
            tmp.path(),
            &repository,
            "specs/002-b/plan.md",
            "# Plan\n",
            "plan(002): names nothing",
        );
        put(
            tmp.path(),
            &repository,
            "specs/001-a/plan.md",
            "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n| `src/planned.rs` | Edit |\n",
            "plan(001): takes the path",
        );
        put(
            tmp.path(),
            &repository,
            "specs/002-b/review.md",
            &clean_record("002-b", "2026-11-03T00:00:00Z"),
            "review(002): again",
        );
        put(
            tmp.path(),
            &repository,
            "specs/004-d/spec.md",
            &spec("done"),
            "spec(004): add",
        );
        std::fs::remove_file(tmp.path().join("specs/review.md")).unwrap();
        std::fs::remove_file(tmp.path().join("src/b2.rs")).unwrap();
        commit_all(&repository, "chore: drop the project record and a file");
        assert_ne!(check(tmp.path()), at_x, "HEAD now reads differently");
        // And the disk moves past `HEAD`.
        std::fs::remove_dir_all(tmp.path().join("specs/002-b")).unwrap();
        write(&tmp.path().join("specs/001-a/spec.md"), &spec("done"));
        write(&tmp.path().join("src/u.rs"), "changed\n");

        assert_eq!(check_at_rev(tmp.path(), x), at_x);
    }

    /// A commit whose tree holds no project record places no window for the code
    /// no spec claims: the project is named as not examined, with the seed, and
    /// the state says so whatever else was found.
    #[test]
    fn a_tree_holding_no_project_record_is_not_examined_for_unclaimed_code() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        a_done_spec(tmp.path(), &repository);
        change_in(
            tmp.path(),
            &repository,
            "src/b2.rs",
            "002-b",
            "fix(002): while done",
        );
        change(tmp.path(), &repository, "src/u.rs", "chore: nobody's");
        let found = check(tmp.path());
        assert_eq!(found.state(), UnreviewedState::NotExamined);
        assert_eq!(found.done_specs.len(), 1, "the spec is still examined");
        assert_eq!(found.examined, 1);
        assert!(found.unclaimed.is_none());
        assert_eq!(found.not_examined.len(), 1);
        assert_eq!(found.not_examined[0].subject, "project");
        assert!(
            found.not_examined[0]
                .reason
                .contains("holds no `specs/review.md`")
                && found.not_examined[0].reason.contains("write-review --seed"),
            "{}",
            found.not_examined[0].reason
        );
    }

    /// A seed's adding commit may hold code, the hooks an install brings: the
    /// window starts after it, so none of it is reported.
    #[test]
    fn the_code_a_seeds_adding_commit_holds_is_not_reported() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        change(
            tmp.path(),
            &repository,
            "src/old.rs",
            "chore: before the seed",
        );
        install(tmp.path(), &repository);
        let found = check(tmp.path());
        assert_eq!(found.state(), UnreviewedState::None);
        assert_eq!(found.examined, 1);
    }

    /// A shallow history that stops before a window's start names each subject it
    /// cannot place, never as holding nothing.
    #[test]
    fn a_shallow_history_names_each_subject_it_cannot_place() {
        let tmp = tempfile::tempdir().unwrap();
        let origin = tmp.path().join("origin");
        let repository = project_with_a_spec(&origin);
        install(&origin, &repository);
        a_done_spec(&origin, &repository);
        change_in(
            &origin,
            &repository,
            "src/b2.rs",
            "002-b",
            "fix(002): while done",
        );
        let clone = tmp.path().join("clone");
        let status = std::process::Command::new("git")
            .args(["clone", "--quiet", "--depth", "1"])
            .arg(format!("file://{}", origin.display()))
            .arg(&clone)
            .status()
            .unwrap();
        assert!(status.success());
        let found = check(&clone);
        assert_eq!(found.state(), UnreviewedState::NotExamined);
        assert_eq!(found.examined, 0);
        assert_eq!(found.done_specs, []);
        let named: Vec<(&str, bool)> = found
            .not_examined
            .iter()
            .map(|skip| (skip.subject.as_str(), skip.reason.contains("shallow")))
            .collect();
        assert_eq!(named, [("002-b", true), ("project", true)]);
    }

    /// A spec whose status cannot be read, and a record that does not parse, are
    /// each named as not examined: neither is known to hold nothing.
    #[test]
    fn an_unreadable_status_or_record_is_not_examined() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        a_done_spec(tmp.path(), &repository);
        put(
            tmp.path(),
            &repository,
            "specs/003-c/spec.md",
            "# no frontmatter\n",
            "spec(003): damaged",
        );
        put(
            tmp.path(),
            &repository,
            "specs/004-d/notes.md",
            "no spec.md\n",
            "spec(004): notes alone",
        );
        put(
            tmp.path(),
            &repository,
            "specs/002-b/review.md",
            "---\nspec: 002-b\nreason: a: b: [\n---\n",
            "review(002): damaged",
        );
        put(
            tmp.path(),
            &repository,
            "specs/review.md",
            "---\nspec: project\nreason: a: b: [\n---\n",
            "review: damaged",
        );
        let found = check(tmp.path());
        assert_eq!(found.state(), UnreviewedState::NotExamined);
        assert_eq!(found.examined, 0);
        let named: Vec<(&str, &str)> = found
            .not_examined
            .iter()
            .map(|skip| {
                let why = if skip.reason.contains("does not parse") {
                    "record"
                } else if skip.reason.contains("status") {
                    "status"
                } else {
                    "other"
                };
                (skip.subject.as_str(), why)
            })
            .collect();
        assert_eq!(
            named,
            [
                ("002-b", "record"),
                ("003-c", "status"),
                ("004-d", "status"),
                ("project", "record"),
            ]
        );
    }

    /// A staging spec's frontmatter, folding into 002-b.
    fn staging(status: &str) -> String {
        format!("---\nstatus: {status}\ndependencies: []\nfolds-into: 002-b\n---\n\n# Staged\n")
    }

    /// Spec 084, AC19: code a staging spec folded into a `done` spec below `done`
    /// brought is reported under that spec, which stays `done`; a fold from `done` brings
    /// nothing, its own review having read its code.
    #[test]
    fn code_a_staging_spec_folded_below_done_brought_is_reported_under_its_upstream() {
        for (status, brought) in [("in-progress", true), ("done", false)] {
            let tmp = tempfile::tempdir().unwrap();
            let repository = project_with_a_spec(tmp.path());
            a_done_spec(tmp.path(), &repository);
            put(
                tmp.path(),
                &repository,
                "specs/1234.1-foo/spec.md",
                &staging("in-progress"),
                "spec: staging",
            );
            change_in(
                tmp.path(),
                &repository,
                "src/t.rs",
                "1234.1-foo",
                "feat(1234.1): its code",
            );
            // A staging commit that brought only a project artifact gives the
            // upstream spec no path, so it is not among the commits counted.
            change_in(
                tmp.path(),
                &repository,
                "AGENTS.md",
                "1234.1-foo",
                "docs(1234.1): a note",
            );
            if status != "in-progress" {
                put(
                    tmp.path(),
                    &repository,
                    "specs/1234.1-foo/spec.md",
                    &staging(status),
                    "status(1234.1)",
                );
            }
            install(tmp.path(), &repository);
            assert_eq!(check(tmp.path()).state(), UnreviewedState::None);
            // A body-edit fold: the staging directory goes, and 002-b stays `done`.
            std::fs::remove_dir_all(tmp.path().join("specs/1234.1-foo")).unwrap();
            let fold = commit_all(&repository, "fold 1234.1 into 002");
            let found = check(tmp.path());
            let paths: Vec<&[String]> = found
                .done_specs
                .iter()
                .map(|spec| spec.paths.as_slice())
                .collect();
            if brought {
                assert_eq!(paths, [&strings(&["src/t.rs"])[..]], "{status}");
                assert_eq!(found.done_specs[0].feature, "002-b");
                // One staging commit brought `src/t.rs` and one only `AGENTS.md`:
                // `commits` counts the commits that gave the spec a path, these
                // included, and not one that gave it none.
                assert_eq!(found.done_specs[0].commits, 1, "{status}");
            } else {
                assert!(paths.is_empty(), "{status}: {paths:?}");
            }
            // The review after the fold ends what it brought.
            put(
                tmp.path(),
                &repository,
                "specs/002-b/review.md",
                &clean_record("002-b", "2026-11-05T00:00:00Z"),
                "review(002): after the fold",
            );
            assert!(check(tmp.path()).done_specs.is_empty(), "{status}");
            assert_eq!(
                check_at_rev(tmp.path(), fold).done_specs.is_empty(),
                !brought,
                "the fold's own commit still reads as it did"
            );
        }
    }

    /// Who reports which path, `done` specs first and then the project's entry.
    fn reporters(found: &Checked) -> Vec<(String, Vec<String>)> {
        let mut by: Vec<(String, Vec<String>)> = found
            .done_specs
            .iter()
            .map(|spec| (spec.feature.clone(), spec.paths.clone()))
            .collect();
        if let Some(code) = &found.unclaimed {
            by.push(("unclaimed".into(), code.paths.clone()));
        }
        by
    }

    /// The seed, then a staging spec folding into the `done` 002-b at `status`
    /// with a commit touching its directory (`src/t.rs`), and from `done` one after
    /// its review (`src/while_done.rs`); then the fold, 002's review after it, and
    /// a commit tagged the staging spec alone (`src/late.rs`). Who
    /// reports what before the fold, after it, and after that last commit.
    fn fold_with_a_commit_naming_it_alone(status: &str) -> [Vec<(String, Vec<String>)>; 3] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        a_done_spec(root, &repository);
        install(root, &repository);
        let spec = "specs/1234.1-foo/spec.md";
        put(
            root,
            &repository,
            spec,
            &staging("in-progress"),
            "spec: staging",
        );
        change_in(
            root,
            &repository,
            "src/t.rs",
            "1234.1-foo",
            "feat(1234.1): its code",
        );
        if status == "done" {
            let record = clean_record("1234.1-foo", "2026-11-04T00:00:00Z");
            put(
                root,
                &repository,
                "specs/1234.1-foo/review.md",
                &record,
                "review(1234.1)",
            );
            put(root, &repository, spec, &staging(status), "status(1234.1)");
            change_in(
                root,
                &repository,
                "src/while_done.rs",
                "1234.1-foo",
                "fix(1234.1): after review",
            );
        }
        let before = reporters(&check(root));
        std::fs::remove_dir_all(root.join("specs/1234.1-foo")).unwrap();
        commit_all(&repository, "fold 1234.1 into 002");
        let after = reporters(&check(root));
        let record = clean_record("002-b", "2026-11-05T00:00:00Z");
        put(
            root,
            &repository,
            "specs/002-b/review.md",
            &record,
            "review(002): after",
        );
        change(
            root,
            &repository,
            "src/late.rs",
            "fix(1234.1): after the fold",
        );
        [before, after, reporters(&check(root))]
    }

    /// A commit touching no spec directory and tagged a staging spec its tree no
    /// longer holds carries no tag, so it is the project's to review (spec 083,
    /// AC24). So the project's entry reports `src/late.rs`, committed tagged the
    /// staging spec after the fold, beside what a fold below `done` brought its
    /// upstream, the code committed touching the staging directory.
    #[test]
    fn a_commit_naming_a_folded_staging_spec_but_not_its_directory_is_the_projects_to_review() {
        let entry = |who: &str, paths: &[&str]| (who.to_string(), strings(paths));
        let [before, after, late] = fold_with_a_commit_naming_it_alone("in-progress");
        assert_eq!(before, [], "before a fold below `done`");
        assert_eq!(
            after,
            [entry("002-b", &["src/t.rs"])],
            "after a fold below `done`: the commit touching its directory is brought"
        );
        assert_eq!(
            late,
            [entry("unclaimed", &["src/late.rs"])],
            "after 002's review and a commit naming the folded spec alone"
        );
        let [before, after, late] = fold_with_a_commit_naming_it_alone("done");
        assert_eq!(before, [entry("1234.1-foo", &["src/while_done.rs"])]);
        assert_eq!(after, [], "after a fold from `done`");
        assert_eq!(
            late,
            [entry("unclaimed", &["src/late.rs"])],
            "after 002's review and a commit naming the folded spec alone"
        );
    }

    /// A commit touching no spec directory changes `src/early.rs` before a staging spec folding
    /// into the `done` 002-b is there, and `src/p.rs` while it is, both listed by
    /// its plan alone, with `src/tagged.rs`, which no plan lists; a project review
    /// then reads the window, `src/early.rs`, which no plan gave when it changed, and
    /// `src/tagged.rs` unless the commit's tag names the staging spec, and not
    /// `src/p.rs`, the staging spec's, and the staging spec, its own review recorded
    /// first when `status` is `done`, is folded. Who reports what after the fold.
    fn fold_with_a_planned_commit(status: &str, message: &str) -> Vec<(String, Vec<String>)> {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        a_done_spec(root, &repository);
        let added = install(root, &repository);
        change(root, &repository, "src/early.rs", message);
        let spec = "specs/1234.1-foo/spec.md";
        put(
            root,
            &repository,
            spec,
            &staging("in-progress"),
            "spec: staging",
        );
        put(
            root,
            &repository,
            "specs/1234.1-foo/plan.md",
            "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n\
             | `src/p.rs` | Edit |\n| `src/early.rs` | Edit |\n",
            "plan: staging",
        );
        write(&root.join("src/tagged.rs"), "fn t() {}\n");
        change(root, &repository, "src/p.rs", message);
        let unplanned: &[&str] = if message.starts_with("feat(1234.1)") {
            &["src/early.rs"]
        } else {
            &["src/early.rs", "src/tagged.rs"]
        };
        assert_eq!(
            reporters(&check(root)),
            [("unclaimed".to_string(), strings(unplanned))],
            "before the project review: no plan gave `src/early.rs` when it changed, \
             nor its tag, naming no spec its tree held"
        );
        review(root, &repository, added, Vec::new());
        commit_all(&repository, "review: the project");
        if status == "done" {
            let record = clean_record("1234.1-foo", "2026-11-04T00:00:00Z");
            put(
                root,
                &repository,
                "specs/1234.1-foo/review.md",
                &record,
                "review(1234.1)",
            );
            put(root, &repository, spec, &staging(status), "status(1234.1)");
        }
        assert_eq!(reporters(&check(root)), [], "before the fold");
        std::fs::remove_dir_all(root.join("specs/1234.1-foo")).unwrap();
        commit_all(&repository, "fold 1234.1 into 002");
        reporters(&check(root))
    }

    /// A fold below `done` brings its upstream the path its staging plan alone gave
    /// a commit touching no spec directory, which the project review before the fold left out,
    /// so a `done` upstream reports it, and not the one changed before the staging
    /// spec was there, which the project review read; from `done`, the staging
    /// spec's own review read it, and the fold brings nothing (spec 083, AC18). So
    /// with the path no plan lists that the commit's tag naming the staging spec gave
    /// it (AC28).
    #[test]
    fn a_path_a_staging_plan_gave_is_reported_under_the_upstream_a_fold_below_done_reached() {
        for (message, brought) in [
            ("chore: a change", &["src/p.rs"][..]),
            ("feat(1234.1): a change", &["src/p.rs", "src/tagged.rs"][..]),
        ] {
            assert_eq!(
                fold_with_a_planned_commit("in-progress", message),
                [("002-b".to_string(), strings(brought))],
                "{message}"
            );
            assert_eq!(fold_with_a_planned_commit("done", message), [], "{message}");
        }
    }

    /// A plan's `Affected Files` listing `rows`.
    fn plan_listing(rows: &[&str]) -> String {
        let rows: Vec<String> = rows
            .iter()
            .map(|row| format!("| `{row}` | Edit |"))
            .collect();
        format!(
            "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n{}\n",
            rows.join("\n")
        )
    }

    /// 001-a's scope at `HEAD`.
    fn scope_of_a(root: &Path) -> Vec<String> {
        let args = crate::schema::primitives::ComputeReviewScopeArgs {
            feature: "001-a".into(),
            since: None,
        };
        crate::primitives::compute_review_scope::compute(&args, root)
            .unwrap()
            .scope
    }

    /// A commit touching no spec directory changes `src/p.rs`, and a project review reads the
    /// window; then `edit` changes the plans. Who reports what, and 001-a's scope.
    fn plan_edit_after_a_review(
        edit: &dyn Fn(&Path, &Repository),
        message: &str,
    ) -> (Vec<(String, Vec<String>)>, Vec<String>) {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        put(
            root,
            &repository,
            "specs/003-c/spec.md",
            &spec("in-progress"),
            "spec(003): add",
        );
        let added = install(root, &repository);
        put(
            root,
            &repository,
            "specs/001-a/plan.md",
            &plan_listing(&["src/p.rs"]),
            "plan(001): list p",
        );
        change(root, &repository, "src/p.rs", message);
        review(root, &repository, added, Vec::new());
        commit_all(&repository, "review: the project");
        edit(root, &repository);
        (reporters(&check(root)), scope_of_a(root))
    }

    /// A plan edit after a commit moves none of the commit's paths, since a commit
    /// is attributed as its own tree held the plans (spec 083, AC19). 001-a's plan
    /// dropping `src/p.rs`, and 003-c's starting to list it too, leave it 001-a's,
    /// in its scope for its review; 001-a, with a committed review, listing it after
    /// the commit leaves it the project's, which reported it before the project's
    /// review and is not owed it again.
    #[test]
    fn a_later_plan_edit_moves_no_path_of_an_earlier_commit() {
        for message in ["chore: a change", "feat(001): a change"] {
            a_later_plan_edit_moves_no_path_of_an_earlier_commit_under(message);
        }
    }

    /// The fixture of [`a_later_plan_edit_moves_no_path_of_an_earlier_commit`], its commits made under `message`.
    fn a_later_plan_edit_moves_no_path_of_an_earlier_commit_under(message: &str) {
        let has_p = |scope: &[String]| scope.iter().any(|path| path == "src/p.rs");
        let (reported, scope) = plan_edit_after_a_review(
            &|root, repository| {
                put(
                    root,
                    repository,
                    "specs/001-a/plan.md",
                    &plan_listing(&["src/other.rs"]),
                    "plan(001): drop p",
                );
            },
            message,
        );
        assert_eq!(reported, [], "the plan dropped it");
        assert!(has_p(&scope), "the plan dropped it: {scope:?}");
        let (reported, scope) = plan_edit_after_a_review(
            &|root, repository| {
                put(
                    root,
                    repository,
                    "specs/003-c/plan.md",
                    &plan_listing(&["src/p.rs"]),
                    "plan(003): list p too",
                );
            },
            message,
        );
        assert_eq!(reported, [], "a second plan lists it");
        assert!(has_p(&scope), "a second plan lists it: {scope:?}");

        // Untagged, a path no plan lists when committed is the project's; under
        // `feat(001)` its tag gives it to the open 001-a, so nothing reports it
        // (spec 083, AC27).
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        install(root, &repository);
        change(root, &repository, "src/p.rs", message);
        let unclaimed = reporters(&check(root));
        let expected = if message.starts_with("feat(001)") {
            Vec::new()
        } else {
            vec![("unclaimed".to_string(), strings(&["src/p.rs"]))]
        };
        assert_eq!(unclaimed, expected);
        put(
            root,
            &repository,
            "specs/001-a/review.md",
            &clean_record("001-a", "2026-11-04T00:00:00Z"),
            "review(001)",
        );
        put(
            root,
            &repository,
            "specs/001-a/plan.md",
            &plan_listing(&["src/p.rs"]),
            "plan(001): list p",
        );
        assert_eq!(
            reporters(&check(root)),
            unclaimed,
            "listed after the commit"
        );
    }

    /// 001-a's review is recorded and 001-a set `done`, and a code-only commit its
    /// plan lists is made while 001-a was below `done` but after that review: on one
    /// line of history, or on `main` while a branch reviewed 001-a and set it
    /// `done`, then merged. Who reports what, and 001-a's scope.
    fn done_after_a_planned_commit(
        merged: bool,
        message: &str,
    ) -> (Vec<(String, Vec<String>)>, Vec<String>) {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        install(root, &repository);
        put(
            root,
            &repository,
            "specs/001-a/plan.md",
            &plan_listing(&["src/p.rs"]),
            "plan(001): list p",
        );
        let review = clean_record("001-a", "2026-11-04T00:00:00Z");
        if !merged {
            put(
                root,
                &repository,
                "specs/001-a/review.md",
                &review,
                "review(001)",
            );
            change(root, &repository, "src/p.rs", message);
            put(
                root,
                &repository,
                "specs/001-a/spec.md",
                &spec("done"),
                "status(001): done",
            );
            return (reporters(&check(root)), scope_of_a(root));
        }
        let main_tip = repository.head().unwrap().target().unwrap();
        let main_ref = repository.head().unwrap().name().unwrap().to_string();
        put(
            root,
            &repository,
            "specs/001-a/review.md",
            &review,
            "review(001)",
        );
        let branch = put(
            root,
            &repository,
            "specs/001-a/spec.md",
            &spec("done"),
            "status(001): done",
        );
        let mut checkout = git2::build::CheckoutBuilder::new();
        checkout.force().remove_untracked(true);
        repository.set_head_detached(main_tip).unwrap();
        repository.checkout_head(Some(&mut checkout)).unwrap();
        repository
            .reference(&main_ref, main_tip, true, "rewind main")
            .unwrap();
        repository.set_head(&main_ref).unwrap();
        change(root, &repository, "src/p.rs", message);
        write(&root.join("specs/001-a/review.md"), &review);
        write(&root.join("specs/001-a/spec.md"), &spec("done"));
        let mut index = repository.index().unwrap();
        index
            .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree = repository.find_tree(index.write_tree().unwrap()).unwrap();
        let head = repository.head().unwrap().peel_to_commit().unwrap();
        let other = repository.find_commit(branch).unwrap();
        let signature = git2::Signature::now("Test", "test@example.com").unwrap();
        repository
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                "Merge branch 'story'",
                &tree,
                &[&head, &other],
            )
            .unwrap();
        (reporters(&check(root)), scope_of_a(root))
    }

    /// A path a plan gave a spec below `done`, by the commit's own tree, is that
    /// spec's once it is `done` too, so code its review never read is reported
    /// under it, never left to no report (spec 083, AC19).
    #[test]
    fn a_path_a_plan_gave_a_spec_done_since_is_reported_under_it() {
        for (merged, message) in [
            (false, "chore: a change"),
            (true, "chore: a change"),
            (false, "feat(001): a change"),
            (true, "feat(001): a change"),
        ] {
            let (reported, scope) = done_after_a_planned_commit(merged, message);
            assert_eq!(
                reported,
                [("001-a".to_string(), strings(&["src/p.rs"]))],
                "merged: {merged}, {message}"
            );
            assert!(
                scope.iter().any(|path| path == "src/p.rs"),
                "merged: {merged}, {message}: {scope:?}"
            );
        }
    }

    /// A project in a subdirectory of its repository is checked as one at the root.
    #[test]
    fn a_project_in_a_subdirectory_is_checked() {
        let tmp = tempfile::tempdir().unwrap();
        let (repository, project) = subdirectory_project(tmp.path());
        write(&project.join("specs/001-a/spec.md"), &spec("in-progress"));
        commit_all(&repository, "spec(001): add");
        let added = install(&project, &repository);
        let reviewed = a_done_spec(&project, &repository);
        change_in(
            &project,
            &repository,
            "src/b2.rs",
            "002-b",
            "fix(002): while done",
        );
        change(&project, &repository, "src/u.rs", "chore: nobody's");
        change(
            tmp.path(),
            &repository,
            "elsewhere/x.rs",
            "chore: a neighbour",
        );
        let found = check(&project);
        assert_eq!(found.done_specs[0].window_start, reviewed.to_string());
        assert_eq!(found.done_specs[0].paths, ["src/b2.rs"]);
        let unclaimed = found.unclaimed.unwrap();
        assert_eq!(unclaimed.window_start, added.to_string());
        assert_eq!(unclaimed.paths, ["src/u.rs"]);
    }

    /// What the check reports as unclaimed is what a project review's scope
    /// holds: one function answers both, the paths a record leaves open among them.
    #[test]
    fn the_unclaimed_paths_are_a_project_reviews_scope() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        let added = install(tmp.path(), &repository);
        change(tmp.path(), &repository, "src/a.rs", "chore: tidy");
        let must = ReviewFinding {
            site: Some("walk".into()),
            rule: "BE-INPUT-001".into(),
            severity: ReviewSeverity::Must,
            file: "src/a.rs".into(),
            line_range: "1-1".into(),
            confidence: "high".into(),
            summary: "a summary".into(),
            finding: "a finding".into(),
            rule_text: "the rule".into(),
            auto_fixable: false,
            suggested_fix: String::new(),
            disposition: crate::schema::primitives::Disposition::default(),
            decision_key: None,
        };
        review(tmp.path(), &repository, added, vec![must]);
        change(
            tmp.path(),
            &repository,
            "src/fix.rs",
            "chore: review, with a fix",
        );
        let scope = project_scope(tmp.path(), None).unwrap().unwrap();
        let unclaimed = check(tmp.path()).unclaimed.unwrap();
        assert_eq!(unclaimed.window_start, scope.diff_base);
        assert_eq!(unclaimed.paths, ["src/a.rs", "src/fix.rs"]);
        assert_eq!(unclaimed.paths, scope.scope.into_iter().collect::<Vec<_>>());
        assert_eq!(
            unclaimed.commits, 1,
            "the open finding's file is no commit's"
        );
    }

    /// AC17: with `since`, the check runs at each first-parent commit back to it
    /// and counts those reporting code, a branch's commits behind a merge left out.
    #[test]
    fn since_counts_the_first_parent_commits_reporting_code() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        let root = repository.head().unwrap().target().unwrap();
        change(
            tmp.path(),
            &repository,
            "src/old.rs",
            "chore: before the seed",
        );
        let added = install(tmp.path(), &repository);
        change(tmp.path(), &repository, "src/a.rs", "chore: first");
        review(tmp.path(), &repository, added, Vec::new());
        commit_all(&repository, "review: the project");
        // A branch of two commits, merged: its own commits are not first-parent.
        let main_tip = repository.head().unwrap().target().unwrap();
        let main_ref = repository.head().unwrap().name().unwrap().to_string();
        change(
            tmp.path(),
            &repository,
            "src/branch1.rs",
            "chore: on a branch",
        );
        let branch_tip = change(tmp.path(), &repository, "src/branch2.rs", "chore: again");
        repository
            .reference(&main_ref, main_tip, true, "rewind main")
            .unwrap();
        repository.set_head(&main_ref).unwrap();
        let signature = git2::Signature::now("Test", "test@example.com").unwrap();
        let tree = repository.find_commit(branch_tip).unwrap().tree().unwrap();
        let merged = repository
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                "merge the branch",
                &tree,
                &[
                    &repository.find_commit(main_tip).unwrap(),
                    &repository.find_commit(branch_tip).unwrap(),
                ],
            )
            .unwrap();
        let args = CheckUnreviewedCodeArgs {
            at: Some(merged.to_string()),
            since: Some(added.to_string()),
        };
        let found = compute(&args, tmp.path()).unwrap();
        assert_eq!(found.at, merged.to_string());
        assert_eq!(
            found.since,
            Some(SinceCount {
                walked: 3,
                reporting: 2,
                not_examined: 0,
            }),
            "`first` and the merge report code, and the review's commit none"
        );
        assert_eq!(found.checked.state(), UnreviewedState::Found);
        // `since` at the tip walks nothing, and a commit holding no record counts
        // apart from one reporting code.
        let none = compute(
            &CheckUnreviewedCodeArgs {
                at: Some(merged.to_string()),
                since: Some(merged.to_string()),
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(none.since, Some(SinceCount::default()));
        let cut = compute(
            &CheckUnreviewedCodeArgs {
                at: Some(added.to_string()),
                since: Some(root.to_string()),
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(
            cut.since,
            Some(SinceCount {
                walked: 2,
                reporting: 0,
                not_examined: 1,
            })
        );
    }

    fn config(root: &Path, body: &str) {
        write(&root.join(".ductus/config.toml"), body);
    }

    /// `[review] unreviewed-push`: `block` when absent, `warn` when set, and any
    /// other value an error naming the key and the file, never a fallback.
    #[test]
    fn the_mode_is_block_unless_the_key_says_warn_and_any_other_value_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(
            unreviewed_push(tmp.path()).unwrap(),
            UnreviewedPushMode::Block
        );
        for (body, mode) in [
            ("", UnreviewedPushMode::Block),
            (
                "[review]\ntech-stack-verified = true\n",
                UnreviewedPushMode::Block,
            ),
            (
                "[review]\nunreviewed-push = \"block\"\n",
                UnreviewedPushMode::Block,
            ),
            (
                "[review]\nunreviewed-push = \"warn\"\n",
                UnreviewedPushMode::Warn,
            ),
        ] {
            config(tmp.path(), body);
            assert_eq!(unreviewed_push(tmp.path()).unwrap(), mode, "{body}");
        }
        for (body, names) in [
            (
                "[review]\nunreviewed-push = \"Warn\"\n",
                "the value is \"Warn\"",
            ),
            ("[review]\nunreviewed-push = \"\"\n", "the value is \"\""),
            ("[review]\nunreviewed-push = true\n", "the value is true"),
            ("review = \"warn\"\n", "`review` is string, not a table"),
        ] {
            config(tmp.path(), body);
            let error = unreviewed_push(tmp.path()).unwrap_err();
            assert!(
                matches!(error, PrimitiveError::InvalidUnreviewedPush { .. }),
                "{body}: {error}"
            );
            let message = error.to_string();
            assert!(
                message.contains("`[review] unreviewed-push`")
                    && message.contains(".ductus/config.toml")
                    && message.contains(names),
                "{body}: {message}"
            );
        }
        config(tmp.path(), "[review\n");
        let error = unreviewed_push(tmp.path()).unwrap_err();
        assert!(matches!(error, PrimitiveError::Toml { .. }), "{error}");
        assert!(error.to_string().contains(".ductus/config.toml"));
    }

    /// A commit's tag is read by the template its own tree holds: one set after a
    /// commit leaves that commit read by the default, so `fix(002)` gives its code
    /// to the `done` 002-b, and a later `123 - 002: x` is read by the new one. A
    /// malformed template halts the check at a commit whose tree holds it, naming
    /// the setting, the value and the file, and in a walked commit's tree reads no
    /// tag, leaving that commit's code unclaimed, a `--since` walk included (spec
    /// 083, AC25).
    #[test]
    fn a_commits_tag_is_read_by_its_own_trees_template_and_a_malformed_one_halts_only_at_the_end() {
        let tmp = tempfile::tempdir().unwrap();
        let (root, repository) = (tmp.path(), project_with_a_spec(tmp.path()));
        let added = install(root, &repository);
        a_done_spec(root, &repository);
        change(
            root,
            &repository,
            "src/before.rs",
            "fix(002): before the template",
        );
        configure(
            root,
            &repository,
            "[review]\ncommit-tag = \"{id} - {spec}: {message}\"\n",
            "chore: the template",
        );
        change(
            root,
            &repository,
            "src/after.rs",
            "123 - 002: after the template",
        );
        change(
            root,
            &repository,
            "src/default.rs",
            "fix(002): the default form",
        );
        let found = check(root);
        assert_eq!(
            reporters(&found),
            [
                (
                    "002-b".to_string(),
                    strings(&["src/after.rs", "src/before.rs"])
                ),
                ("unclaimed".to_string(), strings(&["src/default.rs"]))
            ]
        );

        config(
            root,
            "[host]\nproject = \"acme\"\n[review]\ncommit-tag = \"{id}\"\n",
        );
        let bad = change(
            root,
            &repository,
            "src/bad.rs",
            "fix(002): under a malformed one",
        );
        let halted = compute(&CheckUnreviewedCodeArgs::default(), root)
            .map(|_| ())
            .unwrap_err();
        assert!(
            matches!(halted, PrimitiveError::InvalidCommitTag { .. }),
            "{halted}"
        );
        let message = halted.to_string();
        for named in ["`[review] commit-tag`", "\"{id}\"", ".ductus/config.toml"] {
            assert!(message.contains(named), "{named}: {message}");
        }
        configure(root, &repository, "", "chore: the template removed");
        let found = check(root);
        assert_eq!(
            reporters(&found).last().unwrap(),
            &(
                "unclaimed".to_string(),
                strings(&["src/bad.rs", "src/default.rs"])
            ),
            "the malformed template's commit reads no tag"
        );
        let walked = compute(
            &CheckUnreviewedCodeArgs {
                at: None,
                since: Some(added.to_string()),
            },
            root,
        )
        .unwrap();
        assert!(walked.since.unwrap().walked > 1);
        assert!(
            compute(
                &CheckUnreviewedCodeArgs {
                    at: Some(bad.to_string()),
                    since: None,
                },
                root,
            )
            .is_err(),
            "the check ends at the malformed template's commit"
        );
    }

    /// An invalid key halts the check before it reads anything, and a valid one is
    /// the result's `mode`.
    #[test]
    fn the_result_states_the_mode_and_an_invalid_key_halts_the_check() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        config(tmp.path(), "[review]\nunreviewed-push = \"warn\"\n");
        let result = run(&CheckUnreviewedCodeArgs::default(), tmp.path()).unwrap();
        assert_eq!(result.mode, UnreviewedPushMode::Warn);
        assert_eq!(result.state, UnreviewedState::None);
        assert_eq!((result.examined_count, result.reported_path_count), (1, 0));
        assert_eq!(result.commits_reporting, None);
        config(tmp.path(), "[review]\nunreviewed-push = \"off\"\n");
        let error = run(&CheckUnreviewedCodeArgs::default(), tmp.path()).unwrap_err();
        assert!(matches!(
            error,
            PrimitiveError::InvalidUnreviewedPush { .. }
        ));
    }

    /// Past the read size the four lists move to the file the result names, and
    /// the state and counts a gate reads stay inline.
    #[test]
    fn past_the_read_size_the_lists_move_to_a_file() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        install(tmp.path(), &repository);
        a_done_spec(tmp.path(), &repository);
        put(
            tmp.path(),
            &repository,
            "specs/003-c/spec.md",
            "# no frontmatter\n",
            "spec(003): damaged",
        );
        change_in(
            tmp.path(),
            &repository,
            "src/b2.rs",
            "002-b",
            "fix(002): while done",
        );
        change(tmp.path(), &repository, "src/u.rs", "chore: nobody's");
        let inline = run(&CheckUnreviewedCodeArgs::default(), tmp.path()).unwrap();
        assert_eq!(inline.form, ListsForm::Inline);
        assert_eq!(inline.done_specs.as_ref().map(Vec::len), Some(1));
        config(tmp.path(), "[artifacts]\nread-size-bytes = 100\n");
        let result = run(&CheckUnreviewedCodeArgs::default(), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        assert!(
            result.done_specs.is_none()
                && result.unclaimed.is_none()
                && result.not_examined.is_none()
                && result.exempt_paths.is_none()
        );
        assert_eq!(result.state, UnreviewedState::NotExamined);
        assert_eq!(
            (
                result.done_specs_count,
                result.unclaimed_path_count,
                result.not_examined_count,
                result.examined_count,
                result.reported_path_count,
            ),
            (1, 1, 1, 2, 2)
        );
        let shown = serde_json::to_value(&result).unwrap();
        let file = tmp.path().join(result.lists_file.unwrap());
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(lists["done-specs"][0]["feature"], "002-b");
        assert_eq!(lists["unclaimed"]["paths"][0], "src/u.rs");
        assert_eq!(lists["not-examined"][0]["subject"], "003-c");
        let mut counted =
            crate::primitives::bounded_lists::counted_lists(PRIMITIVE, shown.as_object().unwrap());
        counted.sort();
        assert_eq!(
            counted,
            ["done-specs", "exempt-paths", "not-examined", "unclaimed"]
        );
        for list in counted {
            assert!(lists.get(&list).is_some(), "{list}");
        }
    }

    // -- spec 081, AC15 and AC16: what each commit's rule leaves out ------

    /// A configuration naming the project `acme`, with `rest` after it.
    fn configure(root: &Path, repository: &Repository, rest: &str, subject: &str) -> Oid {
        put(
            root,
            repository,
            ".ductus/config.toml",
            &format!("[host]\nproject = \"acme\"\n{rest}"),
            subject,
        )
    }

    const GENERATED: &str = "[[review.exempt-paths]]\npath = \"src/generated/\"\nreason = \"generated by the build, never hand-edited\"\n";

    fn delete(root: &Path, repository: &Repository, file: &str, subject: &str) -> Oid {
        std::fs::remove_file(root.join(file)).unwrap();
        commit_all(repository, subject)
    }

    #[test]
    fn an_unpinned_installer_path_is_no_code_and_a_pinned_one_or_a_merge_destination_is() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        configure(
            root,
            &repository,
            "[pinned]\nfiles = [\".githooks/ductus-pre-push\"]\n",
            "chore: configure",
        );
        install(root, &repository);
        change(
            root,
            &repository,
            ".githooks/ductus-pre-commit",
            "chore: update",
        );
        change(
            root,
            &repository,
            ".claude/commands/acme/review.md",
            "chore: update",
        );
        change(
            root,
            &repository,
            ".githooks/ductus-pre-push",
            "chore: a pinned hook edited",
        );
        change(root, &repository, ".mcp.json", "chore: a merge destination");
        let found = check(root);
        assert_eq!(
            found.unclaimed.as_ref().map(|code| code.paths.clone()),
            Some(strings(&[".githooks/ductus-pre-push", ".mcp.json"]))
        );
        assert_eq!(
            found.left_out.installed,
            [
                ".claude/commands/acme/review.md",
                ".githooks/ductus-pre-commit"
            ]
            .map(String::from)
            .into()
        );
        let result = run(&CheckUnreviewedCodeArgs::default(), root).unwrap();
        assert_eq!(
            (result.installed_path_count, result.exempt_paths_count),
            (2, 0)
        );
    }

    #[test]
    fn a_pin_added_after_a_commit_leaves_that_commits_path_no_code() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        configure(root, &repository, "", "chore: configure");
        install(root, &repository);
        change(
            root,
            &repository,
            ".githooks/ductus-pre-commit",
            "chore: update",
        );
        configure(
            root,
            &repository,
            "[pinned]\nfiles = [\".githooks/ductus-pre-commit\"]\n",
            "chore: pin the hook",
        );
        assert_eq!(check(root).state(), UnreviewedState::None);
        change(
            root,
            &repository,
            ".githooks/ductus-pre-commit",
            "chore: a hand edit",
        );
        assert_eq!(
            check(root).unclaimed.map(|code| code.paths),
            Some(strings(&[".githooks/ductus-pre-commit"]))
        );
    }

    #[test]
    fn an_entry_leaves_out_what_it_names_and_reaches_no_commit_before_its_own() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        configure(root, &repository, "", "chore: configure");
        install(root, &repository);
        change(
            root,
            &repository,
            "src/generated/old.rs",
            "chore: before the entry",
        );
        configure(root, &repository, GENERATED, "chore: exempt generated code");
        change(
            root,
            &repository,
            "src/generated/new.rs",
            "chore: generated",
        );
        change(root, &repository, "src/b.rs", "chore: written by hand");
        // Exempt in this commit, code in the one before the entry: reported, so
        // never counted as left out.
        change(
            root,
            &repository,
            "src/generated/old.rs",
            "chore: regenerated",
        );
        let found = check(root);
        assert_eq!(
            found.unclaimed.as_ref().map(|code| code.paths.clone()),
            Some(strings(&["src/b.rs", "src/generated/old.rs"]))
        );
        let result = run(&CheckUnreviewedCodeArgs::default(), root).unwrap();
        assert_eq!(
            result.exempt_paths,
            Some(vec![ExemptPathCount {
                path: "src/generated/".into(),
                count: 1,
            }])
        );
        assert_eq!(result.exempt_paths_count, 1);
    }

    /// One path two commits' trees exempt under different entries is counted once,
    /// so the per-entry counts sum to the paths exempted (spec 081, Edge Cases),
    /// and so when `at`'s configuration holds it to be code, which leaves it under
    /// the entry it was first met under rather than moving it.
    #[test]
    fn a_path_two_trees_exempt_under_different_entries_is_counted_once() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        configure(root, &repository, GENERATED, "chore: configure");
        install(root, &repository);
        change(root, &repository, "src/generated/a.rs", "chore: generated");
        configure(
            root,
            &repository,
            "[[review.exempt-paths]]\npath = \"src/generated/*.rs\"\nreason = \"rust sources this fixture exempts\"\n",
            "chore: the entry narrowed",
        );
        change(
            root,
            &repository,
            "src/generated/a.rs",
            "chore: regenerated",
        );
        let result = run(&CheckUnreviewedCodeArgs::default(), root).unwrap();
        let counts = result.exempt_paths.unwrap();
        assert_eq!(counts.iter().map(|entry| entry.count).sum::<usize>(), 1);
        assert_eq!(result.exempt_paths_count, 1, "{counts:?}");
        configure(root, &repository, "", "chore: the entries dropped");
        let result = run(&CheckUnreviewedCodeArgs::default(), root).unwrap();
        let counts = result.exempt_paths.unwrap();
        assert_eq!(
            counts.iter().map(|entry| entry.count).collect::<Vec<_>>(),
            [1],
            "at a configuration that holds the path to be code: {counts:?}"
        );
        assert_eq!(result.exempt_paths_count, 1, "{counts:?}");
    }

    /// A path commits' trees exempt under different entries is counted under the
    /// entry of `at`'s configuration when it also exempts the path, not under the
    /// newest commit's (spec 081, Edge Cases).
    #[test]
    fn a_path_trees_leave_out_differently_is_counted_under_the_ending_configurations_entry() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        configure(root, &repository, GENERATED, "chore: configure");
        install(root, &repository);
        change(root, &repository, "src/generated/a.rs", "chore: generated");
        configure(
            root,
            &repository,
            "[[review.exempt-paths]]\npath = \"src/generated/*.rs\"\nreason = \"rust sources this fixture exempts\"\n",
            "chore: the entry narrowed",
        );
        change(
            root,
            &repository,
            "src/generated/a.rs",
            "chore: regenerated",
        );
        configure(
            root,
            &repository,
            GENERATED,
            "chore: the entry widened again",
        );
        let result = run(&CheckUnreviewedCodeArgs::default(), root).unwrap();
        assert_eq!(
            result.exempt_paths,
            Some(vec![ExemptPathCount {
                path: "src/generated/".into(),
                count: 1,
            }])
        );
    }

    /// What a staging spec's fold brought is judged by the rule of the commit that
    /// brought it (spec 081, AC15), as a window's paths are: an unpinned hook it
    /// brought is counted as left out, and one pinned when it was brought stays code
    /// after a later unpin, so the unpin carries no edit out of review.
    #[test]
    fn a_folds_brought_paths_are_judged_by_the_commits_that_brought_them() {
        let hook = ".githooks/ductus-pre-commit";
        for pinned_when_brought in [false, true] {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let repository = project_with_a_spec(root);
            let pin = format!("[pinned]\nfiles = [\"{hook}\"]\n");
            let at_bringing = if pinned_when_brought {
                pin.as_str()
            } else {
                ""
            };
            configure(root, &repository, at_bringing, "chore: configure");
            a_done_spec(root, &repository);
            put(
                root,
                &repository,
                "specs/1234.1-foo/spec.md",
                &staging("in-progress"),
                "spec: staging",
            );
            write(&root.join("specs/1234.1-foo/tasks.md"), "- [x] its code\n");
            write(&root.join("src/t.rs"), "fn t() {}\n");
            write(&root.join(hook), "x\n");
            commit_all(&repository, "feat(1234.1): its code");
            if pinned_when_brought {
                configure(root, &repository, "", "chore: unpin the hook");
            }
            std::fs::remove_dir_all(root.join("specs/1234.1-foo")).unwrap();
            commit_all(&repository, "fold 1234.1 into 002");
            install(root, &repository);
            let found = check(root);
            let reported: Vec<Vec<String>> = found
                .done_specs
                .iter()
                .map(|spec| spec.paths.clone())
                .collect();
            if pinned_when_brought {
                assert_eq!(reported, [strings(&[hook, "src/t.rs"])]);
                assert!(found.left_out.installed.is_empty());
            } else {
                assert_eq!(reported, [strings(&["src/t.rs"])]);
                assert_eq!(found.left_out.installed, [hook.to_owned()].into());
            }
        }
    }

    #[test]
    fn a_malformed_entry_at_the_end_halts_and_an_earlier_one_exempts_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        let malformed = "[[review.exempt-paths]]\npath = \"src/generated/\"\nreason = \"short\"\n";
        let first = configure(root, &repository, malformed, "chore: a short reason");
        install(root, &repository);
        let broken = change(root, &repository, "src/generated/a.rs", "chore: generated");
        let halted = compute(&CheckUnreviewedCodeArgs::default(), root).unwrap_err();
        assert!(
            matches!(halted, PrimitiveError::InvalidExemptPath { index: 0, .. }),
            "{halted}"
        );
        configure(root, &repository, GENERATED, "chore: the reason fixed");
        change(root, &repository, "src/generated/b.rs", "chore: generated");
        assert_eq!(
            check(root).unclaimed.map(|code| code.paths),
            Some(strings(&["src/generated/a.rs"]))
        );
        assert!(
            compute(
                &CheckUnreviewedCodeArgs {
                    at: Some(broken.to_string()),
                    since: None,
                },
                root
            )
            .is_err()
        );
        let since = compute(
            &CheckUnreviewedCodeArgs {
                at: None,
                since: Some(first.to_string()),
            },
            root,
        )
        .unwrap();
        assert!(since.since.is_some_and(|count| count.walked > 2));
    }

    #[test]
    fn a_pi_prompts_deletion_in_the_projects_namespace_is_left_out() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        configure(root, &repository, "", "chore: configure");
        write(&root.join(".pi/prompts/acme-retired.md"), "retired\n");
        write(&root.join(".pi/prompts/mine.md"), "mine\n");
        commit_all(&repository, "chore: prompts");
        install(root, &repository);
        delete(
            root,
            &repository,
            ".pi/prompts/acme-retired.md",
            "chore: update",
        );
        delete(
            root,
            &repository,
            ".pi/prompts/mine.md",
            "chore: my own prompt removed",
        );
        let found = check(root);
        assert_eq!(
            found.unclaimed.map(|code| code.deleted),
            Some(strings(&[".pi/prompts/mine.md"]))
        );
        assert_eq!(
            found.left_out.installed,
            [".pi/prompts/acme-retired.md".to_owned()].into()
        );
    }

    /// A `done` spec's share is judged as the unclaimed code is: by each giving
    /// commit's own tree's rule, so an entry reaches no commit before its own.
    #[test]
    fn a_done_specs_share_is_judged_by_each_commits_own_rule() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repository = project_with_a_spec(root);
        configure(root, &repository, "", "chore: configure");
        install(root, &repository);
        a_done_spec(root, &repository);
        change_in(
            root,
            &repository,
            "src/generated/old.rs",
            "002-b",
            "fix(002): before the entry",
        );
        change_in(
            root,
            &repository,
            ".claude/commands/acme/x.md",
            "002-b",
            "fix(002): a command copy",
        );
        configure(root, &repository, GENERATED, "chore: exempt generated code");
        change_in(
            root,
            &repository,
            "src/generated/new.rs",
            "002-b",
            "fix(002): generated",
        );
        let found = check(root);
        assert_eq!(
            found
                .done_specs
                .iter()
                .map(|spec| spec.paths.clone())
                .collect::<Vec<_>>(),
            [strings(&["src/generated/old.rs"])]
        );
        assert_eq!(
            found.left_out.installed,
            [".claude/commands/acme/x.md".to_owned()].into()
        );
        assert_eq!(found.left_out.exempt_counts().len(), 1);
    }

    /// No review can read a path whose name is not UTF-8, so a subject whose window owes
    /// one is not examined, beside the code reported for it, until a review of it moves
    /// its window past the path, and a spec directory whose name is not UTF-8 that the
    /// commit's tree holds is never examined (spec 083, AC31).
    #[test]
    fn a_window_owing_an_unreadable_path_and_an_undecodable_directory_are_not_examined() {
        use crate::primitives::git_fixture::{commit_all_keeping_bytes, track_bytes};
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_a_spec(tmp.path());
        let added = install(tmp.path(), &repository);
        a_done_spec(tmp.path(), &repository);
        // The tracked names have no file behind them, so each commit keeps them.
        let tasks = tmp.path().join("specs/002-b/tasks.md");
        let held = std::fs::read_to_string(&tasks).unwrap_or_default();
        write(&tasks, &format!("{held}- [x] while done\n"));
        write(&tmp.path().join("src/b3.rs"), "b\n");
        track_bytes(&repository, b"src/caf\xe9.rs");
        commit_all_keeping_bytes(&repository, "fix(002): while done");
        track_bytes(&repository, b"src/th\xe9.rs");
        commit_all_keeping_bytes(&repository, "chore: nobody's");
        let found = check(tmp.path());
        assert_eq!(found.state(), UnreviewedState::NotExamined);
        assert_eq!(found.examined, 2, "002-b and the project were read");
        assert_eq!(found.done_specs.len(), 1);
        assert_eq!(found.done_specs[0].paths, strings(&["src/b3.rs"]));
        let subjects: Vec<(&str, bool)> = found
            .not_examined
            .iter()
            .map(|entry| (entry.subject.as_str(), entry.reason.contains("not UTF-8")))
            .collect();
        assert_eq!(subjects, [("002-b", true), ("project", true)]);
        assert!(
            found.not_examined[0]
                .reason
                .contains("`src/caf\u{FFFD}.rs`")
        );
        assert!(found.not_examined[1].reason.contains("`src/th\u{FFFD}.rs`"));

        write(
            &tmp.path().join("specs/002-b/review.md"),
            &clean_record("002-b", "2026-11-02T00:00:00Z"),
        );
        commit_all_keeping_bytes(&repository, "review(002): the code changed while done");
        // A supplied Summary still names them, as the generated one does.
        let tip = repository.head().unwrap().peel_to_commit().unwrap().id();
        write_review::run(
            &WriteReviewArgs {
                reviewed_at: "2026-11-24T00:00:00Z".into(),
                reviewed_against: tip.to_string(),
                diff_base: added.to_string(),
                unread: Some(Vec::new()),
                summary: Some("Read the scope whole.".into()),
                ..WriteReviewArgs::default()
            },
            tmp.path(),
        )
        .unwrap();
        let record = std::fs::read_to_string(tmp.path().join("specs/review.md")).unwrap();
        assert!(
            record.contains("could not be read") && record.contains("`src/th\u{FFFD}.rs`"),
            "{record}"
        );
        commit_all_keeping_bytes(&repository, "review: the project");
        assert_eq!(check(tmp.path()).state(), UnreviewedState::None);

        track_bytes(&repository, b"specs/090-caf\xe9/spec.md");
        commit_all_keeping_bytes(&repository, "chore: an odd directory");
        let odd = check(tmp.path());
        assert_eq!(odd.state(), UnreviewedState::NotExamined);
        let subjects: Vec<&str> = odd
            .not_examined
            .iter()
            .map(|entry| entry.subject.as_str())
            .collect();
        assert_eq!(subjects, ["090-caf\u{FFFD}"]);
    }
}

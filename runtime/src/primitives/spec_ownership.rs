//! Which files belong to a spec (spec 086): each one its plan's Affected Files
//! name, by the match a review's scope applies to a plan entry
//! ([`PlanEntries::names`]), and each one a commit attributed to it changed, by
//! the per-path rule a review's window applies ([`SpecShare::split`]). This is
//! the only answer to that question: a review weighing a stored entry that did
//! not fire, `prune-review` and a first review's scope all read it, so no two of
//! them can disagree.
//!
//! One walk of `HEAD`'s history answers for any number of specs. A commit is
//! diffed only when [`Attributor::may_give`] passes it for a spec asked about:
//! [`Attributor::may_claim`] names the spec, or names no spec on disk, as a commit
//! with no claimant, which may give a path by a plan (spec 083, AC17), does, or the
//! commit's tag names the spec (AC26 and AC27).
//! `may_claim` names every spec [`Attributor::claims`] would, without a diff, so a
//! walk over one spec gives it what a walk over every spec does. [`Attributor::belongs_to`]
//! would not: it compares the spec directory's tree id, which a commit that only
//! renames the directory leaves unchanged.
//!
//! A history the walk cannot read whole, as in a shallow clone, a directory
//! [`parse_feature_dir`] does not recognize, and a spec that shares a commit with
//! a spec directory whose name is not UTF-8 are not examined, and never read as
//! owning nothing (`QUAL-CLAIM-001`).
//!
//! The walk also judges each path a commit gives a spec by that commit's own tree's
//! rule ([`CommitRules`]; spec 081, AC15 and AC16), for a first review, which reads
//! only what some giving commit held as code or an artifact. Whether a path belongs
//! is not that judgement: [`Owned::belongs`] answers for every path given, and a rule
//! that cannot be read leaves the path code, never unowned.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use git2::Oid;

use crate::primitives::check_stuck::{TreeListings, history_of};
use crate::primitives::code_rule::{CommitRules, LeftOut};
use crate::primitives::commit_attribution::{Attributor, Share, SpecShare};
use crate::primitives::compute_review_scope::PlanEntries;
use crate::primitives::{FeatureForm, PathBytes, ProjectRepository, Result, parse_feature_dir};
use crate::schema::paths;
use crate::schema::primitives::OwnershipState;

/// The files one spec owns.
pub(crate) struct Owned {
    /// The spec's plan's Affected Files entries, read from disk.
    plan: PlanEntries,
    /// Each path a commit attributed to the spec gave it, from the project root,
    /// whether or not it is still on disk.
    changed: BTreeSet<String>,
    /// Each path of `changed` some giving commit's own tree's rule did not leave
    /// out: code or an artifact (spec 081).
    kept: BTreeSet<String>,
    /// Each path of `changed` every giving commit's own tree's rule left out, under
    /// the class or entry it was first met under.
    left_out: LeftOut,
    /// Each path a commit attributed to the spec gave it whose name is not UTF-8,
    /// by its bytes (spec 083, AC31). None can be a record entry's, which is text,
    /// so it decides no verdict, and a result names it unreadable.
    unreadable: BTreeSet<PathBytes>,
}

impl Owned {
    /// The names of [`Self::unreadable`], in the order of their bytes.
    pub(crate) fn unreadable(&self) -> Vec<String> {
        self.unreadable
            .iter()
            .map(|path| path.name.clone())
            .collect()
    }

    /// Each path a commit attributed to the spec gave it whose name is not UTF-8.
    pub(crate) fn unreadable_paths(&self) -> &BTreeSet<PathBytes> {
        &self.unreadable
    }

    /// Whether `path`, from the project root, belongs to the spec: a plan entry
    /// names it, or a commit attributed to the spec changed it.
    pub(crate) fn belongs(&self, path: &str) -> bool {
        self.plan.names(path) || self.changed.contains(path)
    }

    /// Each path a commit attributed to the spec changed, sorted, whether or not
    /// it is still on disk.
    #[cfg(test)]
    pub(crate) fn changed(&self) -> &BTreeSet<String> {
        &self.changed
    }

    /// Each path of [`Self::changed`] some giving commit's own tree held as code or
    /// an artifact, so a later pin, unpin or entry reclassifies no commit already
    /// made (spec 081, AC15).
    pub(crate) fn kept(&self) -> &BTreeSet<String> {
        &self.kept
    }

    /// Each path of [`Self::changed`] every giving commit's own tree left out.
    pub(crate) fn left_out(&self) -> &LeftOut {
        &self.left_out
    }
}

/// What the walk gathers for one spec asked about.
#[derive(Clone, Default)]
struct Gathered {
    changed: BTreeSet<String>,
    kept: BTreeSet<String>,
    left_out: LeftOut,
    unreadable: BTreeSet<PathBytes>,
    /// Why the spec's files cannot be told, when a commit it shares with a spec
    /// directory whose name is not UTF-8 leaves the owner of its other paths
    /// unknown (spec 083, AC31).
    unknown: Option<String>,
}

impl Gathered {
    /// The spec's ownership, from its plan and what the walk gathered.
    fn ownership(mut self, plan: PlanEntries) -> Ownership {
        if let Some(reason) = self.unknown {
            return Ownership::NotExamined { reason };
        }
        let kept = &self.kept;
        self.left_out.retain(|path| !kept.contains(path));
        Ownership::Examined(Owned {
            plan,
            changed: self.changed,
            kept: self.kept,
            left_out: self.left_out,
            unreadable: self.unreadable,
        })
    }
}

/// Whether a spec's files could be told, and which they are.
pub(crate) enum Ownership {
    /// The plan and the whole of `HEAD`'s history were read.
    Examined(Owned),
    /// Nothing is known to belong, so no file may be judged not to.
    NotExamined {
        /// Why, worded for the operator.
        reason: String,
    },
}

impl Ownership {
    /// A result's `unreadable`: each file the spec owns whose name is not UTF-8, by its
    /// lossy spelling (spec 083, AC31), and none when not examined.
    pub(crate) fn unreadable(&self) -> Vec<String> {
        match self {
            Self::Examined(owned) => owned.unreadable(),
            Self::NotExamined { .. } => Vec::new(),
        }
    }

    /// A result's `ownership` and `ownership-reason`, the reason present only when not
    /// examined.
    pub(crate) fn state(&self) -> (OwnershipState, Option<String>) {
        match self {
            Self::Examined(_) => (OwnershipState::Examined, None),
            Self::NotExamined { reason } => (OwnershipState::NotExamined, Some(reason.clone())),
        }
    }
}

/// One spec's ownership, resolved the first time a caller asks, as a run's scope is: a
/// classifier asks only for a stored entry that did not fire on a file outside the scope,
/// so a run with none walks no history.
pub(crate) struct LazyOwnership<'a> {
    repo: &'a Path,
    feature: &'a str,
    cell: OnceCell<Ownership>,
}

impl<'a> LazyOwnership<'a> {
    /// The ownership of the spec directory `feature` in the project at `repo`, not yet
    /// resolved.
    pub(crate) fn new(repo: &'a Path, feature: &'a str) -> Self {
        Self {
            repo,
            feature,
            cell: OnceCell::new(),
        }
    }

    /// Whether `path`, from the project root, belongs to the spec, or why that is not
    /// known. A failure to read the project or its history is not examined, never a
    /// file that does not belong.
    pub(crate) fn belongs(&self, path: &str) -> std::result::Result<bool, &str> {
        match self.cell.get_or_init(|| self.resolve()) {
            Ownership::Examined(owned) => Ok(owned.belongs(path)),
            Ownership::NotExamined { reason } => Err(reason),
        }
    }

    /// A result's `unreadable` ([`Ownership::unreadable`]): none when no caller asked.
    pub(crate) fn unreadable(&self) -> Vec<String> {
        self.cell.get().map_or_else(Vec::new, Ownership::unreadable)
    }

    /// A result's `ownership` and `ownership-reason`: both absent when no caller asked.
    pub(crate) fn state(&self) -> (Option<OwnershipState>, Option<String>) {
        self.cell.get().map_or((None, None), |ownership| {
            let (state, reason) = ownership.state();
            (Some(state), reason)
        })
    }

    fn resolve(&self) -> Ownership {
        match paths::Paths::load(self.repo) {
            Ok(layout) => of_spec_at(self.repo, &layout.specs_root, self.feature),
            Err(error) => not_examined("the project's configuration", &error),
        }
    }
}

/// [`of_spec_or_why`] for the project at `repo`, a repository that cannot be opened not
/// examined.
pub(crate) fn of_spec_at(repo: &Path, specs_root: &str, feature: &str) -> Ownership {
    match ProjectRepository::discover(repo) {
        Ok(project) => of_spec_or_why(&project, repo, specs_root, feature),
        Err(error) => not_examined("the repository", &error),
    }
}

/// [`of_specs_or_why`] for the project at `repo`, a repository that cannot be opened not
/// examined for every spec asked about.
pub(crate) fn of_specs_at(
    repo: &Path,
    specs_root: &str,
    features: &[&str],
) -> BTreeMap<String, Ownership> {
    match ProjectRepository::discover(repo) {
        Ok(project) => of_specs_or_why(&project, repo, specs_root, features),
        Err(error) => every_not_examined(features, &unread("the repository", &error)),
    }
}

/// [`of_spec`], with a history that could not be read reported as not examined, never as
/// a spec owning nothing.
pub(crate) fn of_spec_or_why(
    project: &ProjectRepository,
    repo: &Path,
    specs_root: &str,
    feature: &str,
) -> Ownership {
    of_spec(project, repo, specs_root, feature)
        .unwrap_or_else(|error| not_examined("the history", &error))
}

/// [`of_specs`], with a history that could not be read reported as not examined for every
/// spec asked about, never as specs owning nothing.
pub(crate) fn of_specs_or_why(
    project: &ProjectRepository,
    repo: &Path,
    specs_root: &str,
    features: &[&str],
) -> BTreeMap<String, Ownership> {
    of_specs(project, repo, specs_root, features)
        .unwrap_or_else(|error| every_not_examined(features, &unread("the history", &error)))
}

/// Each of `features` not examined, for `reason`.
fn every_not_examined(features: &[&str], reason: &str) -> BTreeMap<String, Ownership> {
    features
        .iter()
        .map(|feature| {
            (
                (*feature).to_string(),
                Ownership::NotExamined {
                    reason: reason.to_string(),
                },
            )
        })
        .collect()
}

/// Not examined, because `what` could not be read.
fn not_examined(what: &str, error: &dyn std::fmt::Display) -> Ownership {
    Ownership::NotExamined {
        reason: unread(what, error),
    }
}

/// Why ownership was not examined when `what` could not be read.
fn unread(what: &str, error: &dyn std::fmt::Display) -> String {
    format!("{what} could not be read ({error})")
}

/// What the spec directory `feature`, under `specs_root`, owns: [`of_specs`] for
/// one spec.
///
/// # Errors
///
/// As [`of_specs`].
pub(crate) fn of_spec(
    project: &ProjectRepository,
    repo: &Path,
    specs_root: &str,
    feature: &str,
) -> Result<Ownership> {
    let Some(form) = parse_feature_dir(feature) else {
        return Ok(unrecognized(feature));
    };
    let _listings = TreeListings::open();
    let attributor = Attributor::new(project, repo, specs_root)?;
    let asked = [(feature, form, attributor.plan_of(feature)?)];
    let mut gathered = [Gathered::default()];
    let rules = CommitRules::new(project, repo);
    if let Some(reason) = walk(
        project,
        (&attributor, &rules, specs_root),
        &asked,
        &mut gathered,
    )? {
        return Ok(Ownership::NotExamined { reason });
    }
    let [(_, _, plan)] = asked;
    let [gathered] = gathered;
    Ok(gathered.ownership(plan))
}

/// What each spec directory in `features`, under `specs_root`, owns, keyed by its
/// name, from one walk of `HEAD`'s history. A spec with no commit yet owns its
/// plan's files alone, and so does every spec in a repository with no commit.
///
/// # Errors
///
/// [`crate::primitives::PrimitiveError::InvalidPath`] when the spec root runs
/// through a symbolic link leaving the project, as [`Attributor::new`] refuses it,
/// and the errors [`Attributor::new`] returns for the working tree's
/// configuration, [`crate::primitives::PrimitiveError::Toml`] when it does not
/// parse and [`crate::primitives::PrimitiveError::InvalidCommitTag`] for a
/// malformed `[review] commit-tag` among them;
/// [`crate::primitives::PrimitiveError::Io`] when the spec root exists and
/// cannot be listed, as [`Attributor::new`] answers it, or a plan exists and
/// cannot be read; and [`crate::primitives::PrimitiveError::Git`] for any libgit2 failure,
/// so a commit that could not be attributed never reads as one that gave nothing.
pub(crate) fn of_specs(
    project: &ProjectRepository,
    repo: &Path,
    specs_root: &str,
    features: &[&str],
) -> Result<BTreeMap<String, Ownership>> {
    let _listings = TreeListings::open();
    let attributor = Attributor::new(project, repo, specs_root)?;
    let mut owners = BTreeMap::new();
    let mut asked: Vec<(&str, FeatureForm, PlanEntries)> = Vec::new();
    for &feature in features {
        match parse_feature_dir(feature) {
            Some(form) => asked.push((feature, form, attributor.plan_of(feature)?)),
            None => {
                owners.insert(feature.to_string(), unrecognized(feature));
            }
        }
    }
    if asked.is_empty() {
        return Ok(owners);
    }
    let mut gathered = vec![Gathered::default(); asked.len()];
    let rules = CommitRules::new(project, repo);
    let cut = walk(
        project,
        (&attributor, &rules, specs_root),
        &asked,
        &mut gathered,
    )?;
    for ((feature, _, plan), gathered) in asked.into_iter().zip(gathered) {
        let ownership = match &cut {
            Some(reason) => Ownership::NotExamined {
                reason: reason.clone(),
            },
            None => gathered.ownership(plan),
        };
        owners.insert(feature.to_string(), ownership);
    }
    Ok(owners)
}

/// A directory [`parse_feature_dir`] does not recognize, which no commit can be
/// attributed to.
fn unrecognized(feature: &str) -> Ownership {
    Ownership::NotExamined {
        reason: format!(
            "`{feature}` is no feature directory's name, so no commit can be attributed to it"
        ),
    }
}

/// Walk every commit `HEAD` reaches once, adding to `gathered`, one per asked spec
/// in the order asked, the paths [`SpecShare::split`] gives that spec of each commit
/// that gives it a path (`CommitClaims::gives_to`), each judged by that commit's own
/// tree's rule under `specs_root`. Returns why the history could not be read whole,
/// when it could not: a repository with no commit has nothing to read and is whole.
fn walk(
    project: &ProjectRepository,
    (attributor, rules, specs_root): (&Attributor<'_>, &CommitRules<'_>, &str),
    asked: &[(&str, FeatureForm, PlanEntries)],
    gathered: &mut [Gathered],
) -> Result<Option<String>> {
    let repository = &project.repository;
    #[cfg(test)]
    WALKS.with(|walks| walks.set(walks.get() + 1));
    let head = match repository.head() {
        Ok(head) => head.peel_to_commit()?.id(),
        Err(err) if err.code() == git2::ErrorCode::UnbornBranch => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    let commits = history_of(repository, head)?;
    // A shallow clone's boundary commits read as parentless, the cut `check-stuck`
    // reads, so what lay before one is unknown.
    if repository.is_shallow() {
        for &oid in commits.as_slice() {
            if repository.find_commit(oid)?.parent_count() == 0 {
                return Ok(Some(format!(
                    "the history stops at `{}`, where a shallow clone is cut: \
                     `git fetch --unshallow` reads it whole",
                    short(oid)
                )));
            }
        }
    }
    let mut shares: Vec<SpecShare<'_>> = asked
        .iter()
        .map(|(feature, form, plan)| SpecShare::new(attributor, form, feature, plan))
        .collect();
    for &oid in commits.as_slice() {
        let commit = repository.find_commit(oid)?;
        let may = attributor.may_claim(&commit)?;
        let mut gives = false;
        for (_, form, _) in asked {
            gives = gives || attributor.may_give(&commit, &may, form)?;
        }
        if !gives {
            continue;
        }
        let claims = attributor.claims(&commit)?;
        for (index, (_, form, _)) in asked.iter().enumerate() {
            if claims.gives_to(form) {
                let unnamed = claims
                    .unnamed
                    .first()
                    .map(|directory| directory.name.clone());
                let Share {
                    own, unreadable, ..
                } = shares[index].split(claims.clone())?;
                // A rule that cannot be read leaves each path code, so it can only
                // add to what a first review reads.
                let rule = commit.tree().ok().and_then(|tree| rules.of(&tree).ok());
                let spec = &mut gathered[index];
                for path in &own {
                    let left = rule
                        .as_ref()
                        .is_some_and(|rule| spec.left_out.leaves_out(rule, path, specs_root));
                    if !left {
                        spec.kept.insert(path.clone());
                    }
                }
                spec.changed.extend(own);
                match unnamed {
                    Some(directory) if spec.unknown.is_none() => {
                        spec.unknown = Some(format!(
                            "`{}` shares commit `{}` with the spec directory `{directory}`, \
                             whose name is not UTF-8, so who owns its other paths is unknown",
                            asked[index].0,
                            short(oid)
                        ));
                    }
                    Some(_) => {}
                    None => spec.unreadable.extend(unreadable),
                }
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
thread_local! {
    /// How many history walks this thread has made, so a test can see that one call walks
    /// once whatever the number of specs it asks about.
    pub(crate) static WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The first eight hex digits of `oid`, as a commit is named in a message.
fn short(oid: Oid) -> String {
    oid.to_string().chars().take(8).collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::primitives::git_fixture::{commit_all, write};
    use git2::{Repository, Signature};

    const PLAN: &str = "## Affected Files\n\n| File | Action | Purpose |\n| --- | --- | --- |\n\
                        | `src/planned.rs` | Modify | p |\n| `docs/*.md` | Modify | p |\n";

    /// A repository at the project root with specs 012 and 034 on disk, 034's plan
    /// naming `src/theirs.rs`.
    fn two_specs(root: &Path) -> Repository {
        let repository = Repository::init(root).unwrap();
        write(&root.join("specs/012-a/spec.md"), "a\n");
        write(&root.join("specs/034-b/spec.md"), "b\n");
        write(
            &root.join("specs/034-b/plan.md"),
            "## Affected Files\n\n| File | Action | Purpose |\n| --- | --- | --- |\n\
             | `src/theirs.rs` | Modify | p |\n",
        );
        commit_all(&repository, "chore: seed");
        repository
    }

    fn change(root: &Path, repository: &Repository, file: &str, subject: &str) -> Oid {
        write(&root.join(file), &format!("{subject}\n"));
        commit_all(repository, subject)
    }

    /// A commit that is `feature`'s by its directory (spec 083, AC20): it writes
    /// `file` and adds a checked box to the spec's `tasks.md`, as
    /// `/ductus:implement` commits a task's code with its tick.
    fn change_with_tick(
        root: &Path,
        repository: &Repository,
        feature: &str,
        file: &str,
        subject: &str,
    ) -> Oid {
        let tasks = root.join("specs").join(feature).join("tasks.md");
        let held = std::fs::read_to_string(&tasks).unwrap_or_default();
        write(&tasks, &format!("{held}- [x] {subject}\n"));
        change(root, repository, file, subject)
    }

    fn owned(root: &Path, feature: &str) -> Owned {
        let project = ProjectRepository::discover(root).unwrap();
        match of_spec(&project, root, "specs", feature).unwrap() {
            Ownership::Examined(owned) => owned,
            Ownership::NotExamined { reason } => panic!("not examined: {reason}"),
        }
    }

    fn not_examined(root: &Path, feature: &str) -> String {
        let project = ProjectRepository::discover(root).unwrap();
        match of_spec(&project, root, "specs", feature).unwrap() {
            Ownership::Examined(owned) => panic!("examined: {:?}", owned.changed()),
            Ownership::NotExamined { reason } => reason,
        }
    }

    /// A file a plan entry names belongs, as a literal path and by a pattern, in
    /// a repository with no commit, where the plan's files are all the spec owns.
    #[test]
    fn a_file_a_plan_entry_names_belongs() {
        let tmp = tempfile::tempdir().unwrap();
        Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/012-a/spec.md"), "a\n");
        write(&tmp.path().join("specs/012-a/plan.md"), PLAN);
        let owned = owned(tmp.path(), "012-a");
        assert!(owned.belongs("src/planned.rs"));
        assert!(owned.belongs("docs/guide.md"));
        assert!(!owned.belongs("src/other.rs"));
        assert!(owned.changed().is_empty());
    }

    /// A file a commit attributed to the spec changed belongs: by the commit
    /// touching the spec's directory, or by a commit touching no spec directory
    /// whose tag names the spec, for a path no plan alone lists (spec 083, AC27); a
    /// commit tagged another spec, or carrying no tag, gives it nothing.
    #[test]
    fn a_file_a_commit_attributed_to_the_spec_changed_belongs() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs(tmp.path());
        change_with_tick(
            tmp.path(),
            &repository,
            "012-a",
            "src/named.rs",
            "fix(012): named",
        );
        change(
            tmp.path(),
            &repository,
            "src/message_only.rs",
            "fix(012): names the spec only",
        );
        change(
            tmp.path(),
            &repository,
            "src/another.rs",
            "fix(034): names another spec",
        );
        change(
            tmp.path(),
            &repository,
            "src/untagged.rs",
            "chore: names none",
        );
        write(&tmp.path().join("specs/012-a/notes.md"), "n\n");
        change(
            tmp.path(),
            &repository,
            "src/touched.rs",
            "touches 012 alone",
        );
        let owned = owned(tmp.path(), "012-a");
        assert!(owned.belongs("src/named.rs"), "{:?}", owned.changed());
        assert!(owned.belongs("src/touched.rs"), "{:?}", owned.changed());
        assert!(owned.belongs("specs/012-a/notes.md"));
        assert!(
            owned.belongs("src/message_only.rs"),
            "its tag names the spec: {:?}",
            owned.changed()
        );
        assert!(!owned.belongs("src/another.rs"), "{:?}", owned.changed());
        assert!(!owned.belongs("src/untagged.rs"), "{:?}", owned.changed());
    }

    /// A file only an unclaimed commit changed does not belong, nor one only
    /// another spec's share of a commit both specs claim.
    #[test]
    fn a_file_only_an_unclaimed_commit_or_another_specs_share_changed_does_not_belong() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs(tmp.path());
        change(tmp.path(), &repository, "src/tidy.rs", "chore: tidy");
        change(tmp.path(), &repository, "src/other.rs", "fix(034): theirs");
        write(&tmp.path().join("specs/012-a/notes.md"), "n\n");
        write(&tmp.path().join("specs/034-b/notes.md"), "n\n");
        write(&tmp.path().join("src/unplanned.rs"), "u\n");
        change(tmp.path(), &repository, "src/theirs.rs", "touches both");
        let owned = owned(tmp.path(), "012-a");
        assert!(!owned.belongs("src/tidy.rs"), "an unclaimed commit's");
        assert!(
            !owned.belongs("src/other.rs"),
            "a commit tagged 034 touching no spec directory, 034's"
        );
        assert!(!owned.belongs("src/theirs.rs"), "034's plan's share");
        assert!(
            !owned.belongs("specs/034-b/notes.md"),
            "034's directory's share"
        );
        assert!(owned.belongs("src/unplanned.rs"), "{:?}", owned.changed());
        assert!(owned.belongs("specs/012-a/notes.md"));
    }

    /// A file a commit no spec claims changed is the spec's when the spec, below
    /// `done`, is the only one whose plan names it, here by a pattern, and not when
    /// no plan does (spec 083, AC17).
    #[test]
    fn a_file_the_specs_plan_alone_names_is_its_when_no_spec_claims_the_commit() {
        for message in ["chore: a change", "feat(034): a change"] {
            a_file_the_specs_plan_alone_names_is_its_when_no_spec_claims_the_commit_under(message);
        }
    }

    /// The fixture of [`a_file_the_specs_plan_alone_names_is_its_when_no_spec_claims_the_commit`], its commits made under `message`.
    fn a_file_the_specs_plan_alone_names_is_its_when_no_spec_claims_the_commit_under(
        message: &str,
    ) {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs(tmp.path());
        write(
            &tmp.path().join("specs/012-a/spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# A\n",
        );
        write(&tmp.path().join("specs/012-a/plan.md"), PLAN);
        commit_all(&repository, "plan(012): affected files");
        write(&tmp.path().join("docs/guide.md"), "g\n");
        write(&tmp.path().join("src/none.rs"), "n\n");
        commit_all(&repository, message);
        let owned = owned(tmp.path(), "012-a");
        assert!(
            owned.changed().contains("docs/guide.md"),
            "{:?}",
            owned.changed()
        );
        assert!(!owned.belongs("src/none.rs"), "{:?}", owned.changed());
    }

    /// A merge changing the spec's directory and a file itself gives the spec
    /// neither, since a merge claims nothing; the branch's own commit still gives
    /// it its paths.
    #[test]
    fn a_merge_touching_the_specs_directory_gives_it_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs(tmp.path());
        let main_tip = repository.head().unwrap().target().unwrap();
        let main_ref = repository.head().unwrap().name().unwrap().to_string();
        let branch = change_with_tick(
            tmp.path(),
            &repository,
            "012-a",
            "src/branch.rs",
            "feat(012): branch",
        );
        let mut checkout = git2::build::CheckoutBuilder::new();
        checkout.force().remove_untracked(true);
        repository.set_head_detached(main_tip).unwrap();
        repository.checkout_head(Some(&mut checkout)).unwrap();
        repository
            .reference(&main_ref, main_tip, true, "rewind main")
            .unwrap();
        repository.set_head(&main_ref).unwrap();
        change(tmp.path(), &repository, "src/main.rs", "feat(034): main");
        write(&tmp.path().join("src/branch.rs"), "feat(012): branch\n");
        write(&tmp.path().join("specs/012-a/merged.md"), "m\n");
        write(&tmp.path().join("src/merged.rs"), "m\n");
        let mut index = repository.index().unwrap();
        index
            .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree = repository.find_tree(index.write_tree().unwrap()).unwrap();
        let head = repository.head().unwrap().peel_to_commit().unwrap();
        let other = repository.find_commit(branch).unwrap();
        let signature = Signature::now("Test", "test@example.com").unwrap();
        repository
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                "merge(012): the branch",
                &tree,
                &[&head, &other],
            )
            .unwrap();
        let owned = owned(tmp.path(), "012-a");
        assert!(!owned.belongs("src/merged.rs"), "{:?}", owned.changed());
        assert!(!owned.belongs("specs/012-a/merged.md"));
        assert!(owned.belongs("src/branch.rs"), "{:?}", owned.changed());
    }

    /// A commit that only renames the spec's directory gives the spec the paths it
    /// changed, as a walk over every spec does: the directory's tree id is the
    /// same on both sides, which is why the walk asks `may_claim`.
    #[test]
    fn a_commit_only_renaming_the_specs_directory_gives_it_the_new_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs(tmp.path());
        std::fs::rename(
            tmp.path().join("specs/012-a"),
            tmp.path().join("specs/012-renamed"),
        )
        .unwrap();
        let mut index = repository.index().unwrap();
        index.remove_dir(Path::new("specs/012-a"), 0).unwrap();
        index.write().unwrap();
        commit_all(&repository, "renames a spec");
        let owned = owned(tmp.path(), "012-renamed");
        assert!(
            owned.belongs("specs/012-renamed/spec.md"),
            "{:?}",
            owned.changed()
        );
    }

    /// A shallow history and a directory that is no feature's are not examined,
    /// each with its reason, never read as owning nothing.
    #[test]
    fn a_shallow_history_and_an_unrecognized_directory_are_not_examined() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs(tmp.path());
        let cut = change_with_tick(tmp.path(), &repository, "012-a", "src/a.rs", "fix(012): a");
        change_with_tick(tmp.path(), &repository, "012-a", "src/b.rs", "fix(012): b");
        assert!(owned(tmp.path(), "012-a").belongs("src/b.rs"));
        std::fs::write(tmp.path().join(".git/shallow"), format!("{cut}\n")).unwrap();
        let reason = not_examined(tmp.path(), "012-a");
        assert!(reason.contains("--unshallow"), "{reason}");
        assert!(reason.contains(&short(cut)), "{reason}");
        std::fs::remove_file(tmp.path().join(".git/shallow")).unwrap();
        write(&tmp.path().join("specs/notes/spec.md"), "n\n");
        let reason = not_examined(tmp.path(), "notes");
        assert!(reason.contains("`notes`"), "{reason}");
    }

    /// One walk over two specs gives each the answer a walk over it alone gives,
    /// with a commit both claim divided between them.
    #[test]
    fn one_walk_over_two_specs_gives_each_its_own_answer() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs(tmp.path());
        change_with_tick(
            tmp.path(),
            &repository,
            "012-a",
            "src/mine.rs",
            "fix(012): mine",
        );
        change_with_tick(
            tmp.path(),
            &repository,
            "034-b",
            "src/other.rs",
            "fix(034): theirs",
        );
        write(&tmp.path().join("specs/012-a/both.md"), "b\n");
        write(&tmp.path().join("specs/034-b/both.md"), "b\n");
        change(tmp.path(), &repository, "src/both.rs", "touches both first");
        write(&tmp.path().join("specs/012-a/notes.md"), "n\n");
        write(&tmp.path().join("specs/034-b/notes.md"), "n\n");
        change(tmp.path(), &repository, "src/theirs.rs", "touches both");
        let project = ProjectRepository::discover(tmp.path()).unwrap();
        let both = of_specs(&project, tmp.path(), "specs", &["012-a", "034-b"]).unwrap();
        assert_eq!(both.len(), 2);
        for (feature, ownership) in both {
            let Ownership::Examined(together) = ownership else {
                panic!("{feature} not examined");
            };
            let alone = owned(tmp.path(), &feature);
            assert_eq!(together.changed(), alone.changed(), "{feature}");
            assert!(together.belongs("src/both.rs"), "{feature}");
        }
        assert!(!owned(tmp.path(), "012-a").belongs("src/theirs.rs"));
        assert!(owned(tmp.path(), "034-b").belongs("src/theirs.rs"));
        assert!(!owned(tmp.path(), "034-b").belongs("src/mine.rs"));
    }

    /// A file a commit attributed to the spec changed whose name is not UTF-8 is named
    /// unreadable and leaves the spec's ownership examined, since no record entry can
    /// name it; a commit the spec shares with a spec directory whose name is not UTF-8
    /// leaves its ownership not examined, since who owns its other paths is unknown, and
    /// another spec's ownership examined (spec 083, AC31).
    #[test]
    fn an_owned_undecodable_file_is_named_and_a_shared_undecodable_directory_is_not_examined() {
        use crate::primitives::git_fixture::{commit_all_keeping_bytes, track_bytes};
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs(tmp.path());
        // The tracked names have no file behind them, so each commit keeps them.
        let tick = |file: &str, subject: &str| {
            let tasks = tmp.path().join("specs/012-a/tasks.md");
            let held = std::fs::read_to_string(&tasks).unwrap_or_default();
            write(&tasks, &format!("{held}- [x] {subject}\n"));
            write(&tmp.path().join(file), &format!("{subject}\n"));
            commit_all_keeping_bytes(&repository, subject);
        };
        track_bytes(&repository, b"src/caf\xe9.rs");
        tick("src/mine.rs", "feat(012): mine");
        let mine = owned(tmp.path(), "012-a");
        assert!(mine.belongs("src/mine.rs"));
        assert_eq!(mine.unreadable(), ["src/caf\u{FFFD}.rs"]);
        assert_eq!(owned(tmp.path(), "034-b").unreadable(), [] as [&str; 0]);

        track_bytes(&repository, b"specs/056-caf\xe9/notes.md");
        tick("src/shared.rs", "feat(012): shared");
        let reason = not_examined(tmp.path(), "012-a");
        assert!(reason.contains("`specs/056-caf\u{FFFD}`"), "{reason}");
        assert!(!owned(tmp.path(), "034-b").belongs("src/shared.rs"));
    }
}

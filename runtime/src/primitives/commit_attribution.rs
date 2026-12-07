//! Whose change a commit is: the one answer the review window and scope, a fix
//! round's paths and `diff-cross-spec` share (spec 079, AC6).
//!
//! A commit belongs to each spec whose directory it touches, whatever its message
//! says (spec 083, AC20). Of a commit several specs' directories claim, each spec
//! in whose `tasks.md` it checks a box, [`CommitClaims::marked`], takes its code.
//! With none checked, the spec its tag names, [`CommitClaims::tagged`], takes it
//! (AC26); with no tag, a claimant `done` in the commit's parent,
//! [`CommitClaims::done_before`], takes only its own directory while one below
//! `done` shares the commit, and each claimant below `done` takes its own plan's
//! paths and the unplanned ones (AC21); when every claimant was `done`, each takes
//! its own plan's paths and the unplanned ones. A commit no directory claims gives
//! each path the plan of exactly one spec below `done` names to that spec, path by
//! path (AC17), and the rest to the spec its tag names, else to no spec (AC27), the
//! specs, their statuses, their plans and the `[review] commit-tag` template the
//! tag is read by as the commit's own tree holds them, so a later edit to any moves
//! none of its paths (AC19 and AC25). The tag is read nowhere else: a commit its
//! tree decides is attributed whatever its tag names (`commit_tag`).
//!
//! A merge commit claims nothing, since its branch's commits are in the walk,
//! and its [`CommitClaims::paths`] are only what it changed itself: the paths
//! differing from every parent. So the branch's work does not arrive a second
//! time through the merge, as work no spec claims, which the project record's
//! review reads (spec 084).
//!
//! Each caller gains the same facts, from one diff and the plans of the specs
//! below `done` the commit held, and gives up nothing it enforced: none had an
//! attribution rule of its own before this one.
//! Feature identity is [`FeatureForm`], never the directory's name, so a spec
//! whose slug changed is still one spec, and every form is recognized by
//! [`parse_feature_dir`], the corpus's single membership rule. A commit touching
//! a spec's directory claims for it whether or not the spec is still on disk,
//! which is how a retired spec's commits stay its own.
//!
//! A name that is not UTF-8 is read on its bytes and never decoded (spec 083,
//! AC31): a spec directory whose name is not UTF-8, [`CommitClaims::unnamed`], is
//! a claimant no reader can name, so of a commit it claims each decoded claimant
//! takes only its own directory's paths and every other path is unreadable for
//! each of them, and a changed path whose name is not UTF-8,
//! [`CommitClaims::undecodable`], goes where a path no plan names goes, a reader
//! naming it unreadable ([`Share::unreadable`]) and never opening its lossy
//! spelling.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;

use git2::{Commit, Oid, Tree};

use crate::primitives::check_stuck::spec_root_listing;
use crate::primitives::code_rule::config_in;
use crate::primitives::commit_tag::{self, Template};
use crate::primitives::compute_review_scope::{
    PlanEntries, project_diff_options, project_paths, read_plan_affected,
};
use crate::primitives::read_tasks::checks_a_box;
use crate::primitives::{
    ChangedPaths, FeatureForm, PathBytes, ProjectRepository, Result, blob_text, frontmatter_status,
    is_feature_slug, leaves_project, list_feature_dirs, parse_affected_files, parse_feature_dir,
    parse_feature_entry, parse_feature_leaf, spec_feature_slug,
};

/// What one commit contributes to a window, and who it belongs to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CommitClaims {
    /// Each spec whose directory the commit touches, in path order. Empty for a
    /// merge and for a commit no spec claims.
    pub(crate) claimants: Vec<FeatureForm>,
    /// Of a commit with two or more claimants, each in whose `tasks.md` the commit
    /// checks a box, which reviews the commit's code (spec 083, AC20). Empty for a
    /// commit with one claimant or none, and for one checking no box.
    pub(crate) marked: Vec<FeatureForm>,
    /// Of a commit with two or more claimants that checks no box, each `done` in
    /// the commit's parent, which takes only its own directory's paths while a
    /// claimant below `done` there exists (spec 083, AC21). A claimant the parent
    /// does not hold, or holds with a status that cannot be read, is below `done`.
    pub(crate) done_before: Vec<FeatureForm>,
    /// Of such a commit with a claimant below `done` in its parent, each path the
    /// Affected Files of such a claimant's `plan.md` name, as the commit's own tree
    /// holds it, with those claimants, which review it; a path no such plan names
    /// is each such claimant's outside the other claimants' directories (AC21).
    pub(crate) listed: BTreeMap<String, Vec<FeatureForm>>,
    /// The paths the commit changed, from the project root and sorted: against
    /// its parent, against nothing for a root commit, and for a merge only
    /// those differing from every parent. A path outside the project is left
    /// out.
    pub(crate) paths: Vec<String>,
    /// For a commit with no claimant that touches no spec directory, each path
    /// whose Affected Files entry the plan of exactly one spec below `done` holds,
    /// as the commit's own tree holds the specs, with that spec, which reviews the
    /// path (spec 083, AC17 and AC19). A path no such plan or several name is not
    /// here. Empty for a commit with a claimant.
    pub(crate) planned: BTreeMap<String, FeatureForm>,
    /// Of a commit the tree leaves open, the spec its tag names, when the commit's
    /// own tree holds that spec's directory (spec 083, AC24 to AC27): a commit with
    /// two or more claimants that checks no box, or one touching no spec directory
    /// that changed a path no plan alone names, a merge's own paths among them. The
    /// tag acts as a checked box for the first and gives the second each such path.
    /// `None` for every other commit, whose tree decides it whatever its tag.
    pub(crate) tagged: Option<FeatureForm>,
    /// The paths the commit changed whose names are not UTF-8, as [`Self::paths`]
    /// holds the others, by their bytes (spec 083, AC31). None names a spec or is
    /// named by a plan, and each goes where a path no plan names goes.
    pub(crate) undecodable: Vec<PathBytes>,
    /// Each spec directory the commit touches whose name is not UTF-8, from the
    /// project root by its bytes: a claimant no reader can name, never parsed into
    /// a [`FeatureForm`], whose equality is by number (AC31). Of a commit it claims,
    /// no box, tag, status or plan is read, each of [`Self::claimants`] takes only its
    /// own directory's paths, and every other path is unreadable for each of them.
    /// Empty for a merge, which claims nothing.
    pub(crate) unnamed: Vec<PathBytes>,
}

impl CommitClaims {
    /// Whether `form` is one of the specs the commit belongs to, by a directory it
    /// touches.
    pub(crate) fn is_claimed_by(&self, form: &FeatureForm) -> bool {
        self.claimants.contains(form)
    }

    /// Whether the commit gives the spec `form` a path: it belongs to the spec,
    /// the spec's plan is the one naming a path of a commit with no claimant, or
    /// the commit's tag names the spec where its tree leaves it open.
    pub(crate) fn gives_to(&self, form: &FeatureForm) -> bool {
        self.is_claimed_by(form)
            || self.tagged.as_ref() == Some(form)
            || self.planned.values().any(|planned| planned == form)
    }

    /// Whether the commit gives the spec `form`, whose directory it does not
    /// touch, the path `path`: the spec's plan is the one naming the path of a
    /// commit with no claimant (spec 083, AC17), or the commit's tag names the spec
    /// and no plan alone names the path, which lies outside every claimant's
    /// directory (AC26 and AC27).
    pub(crate) fn gives_path(&self, form: &FeatureForm, path: &str, specs_root: &str) -> bool {
        if let Some(planned) = self.planned.get(path) {
            return planned == form;
        }
        self.tagged.as_ref() == Some(form)
            && !spec_feature_slug(path, specs_root)
                .and_then(|slug| parse_feature_dir(&slug))
                .is_some_and(|claimant| self.claimants.contains(&claimant))
    }

    /// Whether the commit leaves a path it changed to no spec: it has no
    /// claimant and no tag, and changed a path no plan alone names. A clean merge
    /// changed none itself, so it is never unclaimed. That path is the project
    /// record's to review (spec 084, AC6), and the count of such commits measures
    /// attribution path by path (spec 083).
    pub(crate) fn is_unclaimed(&self) -> bool {
        self.claimants.is_empty()
            && self.unnamed.is_empty()
            && self.tagged.is_none()
            && (!self.undecodable.is_empty()
                || self
                    .paths
                    .iter()
                    .any(|path| !self.planned.contains_key(path)))
    }

    /// Whether the commit gives the spec `form`, whose directory it does not
    /// touch, the path `path`, whose name is not UTF-8 (AC31): as a path no plan
    /// names, when the commit's tag names the spec and the path lies in no
    /// claimant's directory, read by its bytes. A commit an [`Self::unnamed`]
    /// directory claims reads no tag, so it gives none this way.
    pub(crate) fn gives_undecodable(
        &self,
        form: &FeatureForm,
        path: &PathBytes,
        specs_root: &str,
    ) -> bool {
        self.tagged.as_ref() == Some(form)
            && !matches!(
                spec_place(path, specs_root),
                SpecPlace::Decoded(claimant) if self.claimants.contains(&claimant)
            )
    }
}

/// Where a path lies under the spec root, read by its bytes (spec 083, AC31).
pub(crate) enum SpecPlace {
    /// In the feature directory of this spec, its name UTF-8.
    Decoded(FeatureForm),
    /// In a feature directory whose name is not UTF-8: the directory, from the
    /// project root.
    Unnamed(PathBytes),
    /// Outside every feature directory.
    Elsewhere,
}

/// [`SpecPlace`] of `path`: its first component under `specs_root`, a feature
/// directory when its name is UTF-8 and [`parse_feature_dir`] reads it, or when it
/// is not and its lossy spelling is one's, as `list_feature_dirs` lists it. A
/// component no `/` follows is the path's own name, which may be a file at the
/// spec root, so it is read by [`parse_feature_leaf`] (`specs/001-notes.md` lies
/// in no spec's directory; spec 051 task 40).
pub(crate) fn spec_place(path: &PathBytes, specs_root: &str) -> SpecPlace {
    let Some(rest) = path
        .bytes
        .strip_prefix(specs_root.as_bytes())
        .and_then(|rest| rest.strip_prefix(b"/"))
    else {
        return SpecPlace::Elsewhere;
    };
    let component = rest.split(|byte| *byte == b'/').next().unwrap_or_default();
    let parse = if component.len() < rest.len() {
        parse_feature_dir
    } else {
        parse_feature_leaf
    };
    match std::str::from_utf8(component) {
        Ok(name) => parse(name).map_or(SpecPlace::Elsewhere, SpecPlace::Decoded),
        Err(_) if parse(&String::from_utf8_lossy(component)).is_some() => {
            let length = specs_root.len() + 1 + component.len();
            SpecPlace::Unnamed(PathBytes::new(&path.bytes[..length]))
        }
        Err(_) => SpecPlace::Elsewhere,
    }
}

/// A recipient's share of a commit, each path the commit changed landing in one
/// of its lists or in another recipient's ([`SpecShare::split`], [`project_share`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Share {
    /// The paths its review reads.
    pub(crate) own: Vec<String>,
    /// The paths it leaves to another review.
    pub(crate) others: Vec<String>,
    /// The paths its review owes and cannot read (spec 083, AC31): each whose
    /// name is not UTF-8 that it would be given, and of a commit a spec directory
    /// whose name is not UTF-8 claims, each it shares with that directory outside
    /// its own, whose owner no reader can tell. In path-byte order.
    pub(crate) unreadable: Vec<PathBytes>,
}

/// The project record's share of a commit: [`SpecShare`]'s rule inverted (spec
/// 084, AC6). Of a commit no spec claims and no tag names a spec, every path no
/// plan alone names is the project's, a path whose name is not UTF-8 among them
/// as one it owes and cannot read (spec 083, AC31), and one any spec claims or a
/// tag gives gives the project nothing, since that spec's review reads it.
pub(crate) fn project_share(claims: CommitClaims) -> Share {
    if !claims.claimants.is_empty() || !claims.unnamed.is_empty() || claims.tagged.is_some() {
        return Share {
            others: claims.paths,
            ..Share::default()
        };
    }
    let planned = claims.planned;
    let (own, others) = claims
        .paths
        .into_iter()
        .partition(|path| !planned.contains_key(path));
    Share {
        own,
        others,
        unreadable: claims.undecodable,
    }
}

/// Attributes commits for one project. Built once per walk, since it lists the
/// spec root, and [`Self::claims`] then runs once per commit.
pub(crate) struct Attributor<'a> {
    project: &'a ProjectRepository,
    /// The project root, which the spec directories and their plans are read from.
    repo: &'a Path,
    specs_root: &'a str,
    /// The specs its source holds with their directories: where another
    /// claimant's files lie, and which specs a staging spec's fold left.
    known: Vec<(FeatureForm, String)>,
    /// For [`Self::at_tree`], each directory under the tree's spec root whose name
    /// is not UTF-8 and whose lossy spelling is a feature directory's, by that
    /// spelling, in byte order (spec 083, AC31). A commit's own such directory is
    /// met through its paths ([`CommitClaims::unnamed`]), so the disk's listing
    /// keeps none.
    unnamed: Vec<String>,
    /// The commit's tree the specs and their plans are read from, or `None` for
    /// the working tree.
    tree: Option<Tree<'a>>,
    /// The plans of the specs below `done` a spec root's tree holds, by that
    /// tree's id, and each spec directory's plan, or `None` when the spec is not
    /// below `done`, by the directory's tree id: read once per version, when a
    /// commit with no claimant first needs them (spec 083, AC19).
    plans: RefCell<OpenPlans>,
    /// The templates commits held and the tags they read (spec 083, AC25).
    tags: RefCell<TagReads>,
}

/// [`Attributor`]'s reads of commits' tags: each template by the blob id of the
/// configuration it was read from, `None` for a tree holding none, as
/// `CommitRules` keys its rules, and each commit's tag by its id.
#[derive(Default)]
struct TagReads {
    /// `None` for a configuration that reads no tag: one that does not parse, is
    /// no UTF-8 text, or holds a malformed `[review] commit-tag`.
    templates: HashMap<Option<Oid>, Option<Rc<Template>>>,
    commits: HashMap<Oid, Option<FeatureForm>>,
}

/// Of a commit several specs claim that checks no box, the claimants `done` in its
/// parent, and each path the plans of those below `done` list, with those claimants.
type Division = (Vec<FeatureForm>, BTreeMap<String, Vec<FeatureForm>>);

/// The plan of each spec below `done` one spec root's tree holds.
type SpecPlans = Rc<Vec<(FeatureForm, Rc<PlanEntries>)>>;

/// [`Attributor`]'s reads of the plans commits held, kept by tree id.
#[derive(Default)]
struct OpenPlans {
    roots: HashMap<Oid, SpecPlans>,
    directories: HashMap<Oid, Option<Rc<PlanEntries>>>,
    /// Each spec directory's status, by the directory's tree id.
    statuses: HashMap<Oid, Option<String>>,
    /// Each spec directory's plan whatever its status, by the directory's tree id.
    any: HashMap<Oid, Rc<PlanEntries>>,
}

impl<'a> Attributor<'a> {
    /// An attributor for the project at `repo`, whose spec root is `specs_root`.
    /// The working tree's `[review] commit-tag` is read strictly, since a caller
    /// building one ends at the working tree (spec 083, AC25); each walked commit's
    /// is read leniently by [`Self::tag_of`].
    ///
    /// # Errors
    ///
    /// [`crate::primitives::PrimitiveError::InvalidPath`] when the spec root is
    /// or runs through a symbolic link leaving the project: the listing is
    /// refused, never followed (`BE-INPUT-004`);
    /// [`crate::primitives::PrimitiveError::Io`], naming the root, when it exists
    /// and cannot be listed, as [`list_feature_dirs`] answers it; and as
    /// [`commit_tag::working_tree`] for the working tree's configuration.
    pub(crate) fn new(
        project: &'a ProjectRepository,
        repo: &'a Path,
        specs_root: &'a str,
    ) -> Result<Self> {
        commit_tag::working_tree(repo)?;
        // Only the decoded names, which name a claimant's directory: a lossy one
        // would collide with a decoded spec of its number, and a commit's own
        // directory whose name is not UTF-8 is met through its paths (AC31).
        let known = list_feature_dirs(repo, specs_root)?
            .decoded
            .into_iter()
            .filter_map(|name| parse_feature_dir(&name).map(|form| (form, name)))
            .collect();
        Ok(Self {
            project,
            repo,
            specs_root,
            known,
            unnamed: Vec::new(),
            tree: None,
            plans: RefCell::default(),
            tags: RefCell::default(),
        })
    }

    /// An attributor whose specs are the directories `tree` holds under the spec
    /// root, for a walk that reads a commit and never the disk: an uncommitted
    /// spec directory can claim nothing there, and one deleted from disk and
    /// not yet committed still claims (spec 084). [`Self::plan_of`] reads each
    /// plan from the same tree.
    ///
    /// # Errors
    ///
    /// [`crate::primitives::PrimitiveError::Git`] when the spec root's tree
    /// cannot be read. A tree holding no spec root holds no spec.
    pub(crate) fn at_tree(
        project: &'a ProjectRepository,
        repo: &'a Path,
        specs_root: &'a str,
        tree: &Tree<'a>,
    ) -> Result<Self> {
        let root = project.to_git(specs_root);
        let mut known = Vec::new();
        let mut unnamed: Vec<(Vec<u8>, String)> = Vec::new();
        match tree.get_path(Path::new(&root)) {
            Ok(entry) => {
                let listing = entry.to_object(&project.repository)?.peel_to_tree()?;
                for entry in listing
                    .iter()
                    .filter(|entry| entry.kind() == Some(git2::ObjectType::Tree))
                {
                    if let Ok(name) = std::str::from_utf8(entry.name_bytes()) {
                        if let Some(form) = parse_feature_dir(name) {
                            known.push((form, name.to_string()));
                        }
                    } else {
                        let lossy = String::from_utf8_lossy(entry.name_bytes()).into_owned();
                        if is_feature_slug(&lossy) {
                            unnamed.push((entry.name_bytes().to_vec(), lossy));
                        }
                    }
                }
            }
            Err(err) if err.code() == git2::ErrorCode::NotFound => {}
            Err(err) => return Err(err.into()),
        }
        unnamed.sort();
        Ok(Self {
            project,
            repo,
            specs_root,
            known,
            unnamed: unnamed.into_iter().map(|(_, lossy)| lossy).collect(),
            tree: Some(tree.clone()),
            plans: RefCell::default(),
            tags: RefCell::default(),
        })
    }

    /// Each spec the attributor's source holds, with its directory.
    pub(crate) fn specs(&self) -> &[(FeatureForm, String)] {
        &self.known
    }

    /// Each directory [`Self::at_tree`]'s tree holds under the spec root whose name is
    /// not UTF-8 but whose lossy spelling is a feature directory's, by that spelling.
    pub(crate) fn unnamed_specs(&self) -> &[String] {
        &self.unnamed
    }

    /// The Affected Files entries of the plan the spec directory `directory` holds,
    /// in the attributor's source: the commit's tree for [`Self::at_tree`], where a
    /// plan the tree does not hold, or holds as no UTF-8 text, names no path, and
    /// otherwise the disk. A plan on disk that is, or lies under, a link leaving
    /// the project is unread, and names no path (`BE-INPUT-004`).
    ///
    /// # Errors
    ///
    /// [`crate::primitives::PrimitiveError::Io`] when `plan.md` exists on disk and
    /// cannot be read, and [`crate::primitives::PrimitiveError::Git`] when the
    /// tree cannot be searched.
    pub(crate) fn plan_of(&self, directory: &str) -> Result<PlanEntries> {
        let dir = format!("{}/{directory}", self.specs_root);
        if let Some(tree) = &self.tree {
            let plan = self.project.to_git(&format!("{dir}/plan.md"));
            let text = blob_text(&self.project.repository, tree, &plan)?;
            return Ok(PlanEntries::new(&parse_affected_files(
                &text.unwrap_or_default(),
            )));
        }
        if leaves_project(self.repo, &format!("{dir}/plan.md")) {
            return Ok(PlanEntries::new(&[]));
        }
        Ok(PlanEntries::new(&read_plan_affected(&self.repo.join(dir))?))
    }

    /// The plan of each spec below `done` that `commit`'s own tree holds, each
    /// spec directory read once per version. A `done` spec's plan records
    /// delivered work, so it gives no path, and neither does a spec whose status
    /// cannot be read, which is not known to be below `done` (spec 083, AC17; the
    /// operator, 2026-12-01). A plan the tree holds as no UTF-8 text names no path.
    /// The commit's tree, not the attributor's source, so an edit to a plan after
    /// the commit moves none of its paths (AC19).
    ///
    /// # Errors
    ///
    /// [`crate::primitives::PrimitiveError::Git`] when a tree cannot be read.
    fn open_plans_at(&self, commit: &Commit<'_>) -> Result<SpecPlans> {
        let repository = &self.project.repository;
        let root = self.project.to_git(self.specs_root);
        let Some(listing) = spec_root_listing(repository, &commit.tree()?, &root) else {
            return Ok(Rc::default());
        };
        if let Some(plans) = self.plans.borrow().roots.get(&listing.id) {
            return Ok(Rc::clone(plans));
        }
        let mut plans = Vec::new();
        for (form, _, id) in &listing.features {
            let known = self.plans.borrow().directories.get(id).cloned();
            let plan = if let Some(plan) = known {
                plan
            } else {
                let plan = Self::open_plan(repository, *id)?;
                self.plans
                    .borrow_mut()
                    .directories
                    .insert(*id, plan.clone());
                plan
            };
            if let Some(plan) = plan {
                plans.push((form.clone(), plan));
            }
        }
        let plans = Rc::new(plans);
        self.plans
            .borrow_mut()
            .roots
            .insert(listing.id, Rc::clone(&plans));
        Ok(plans)
    }

    /// The plan of the spec directory whose tree is `id`, when its `spec.md`
    /// states a status below `done`; `None` otherwise, a directory that is no
    /// tree included.
    fn open_plan(repository: &git2::Repository, id: Oid) -> Result<Option<Rc<PlanEntries>>> {
        let Ok(directory) = repository.find_tree(id) else {
            return Ok(None);
        };
        let text =
            |name: &str| -> Result<Option<String>> { blob_text(repository, &directory, name) };
        let status =
            text("spec.md")?.and_then(|spec| frontmatter_status(&spec, Path::new("spec.md")));
        if status.is_none_or(|status| status == "done") {
            return Ok(None);
        }
        Ok(Some(Rc::new(PlanEntries::new(&parse_affected_files(
            &text("plan.md")?.unwrap_or_default(),
        )))))
    }

    /// Each of `paths` the plan of exactly one spec below `done` that `commit`
    /// held names, with that spec: what a commit with no claimant gives a spec
    /// (spec 083, AC17 and AC19). A spec whose number two directories carry is
    /// one spec, so its two plans name a path once.
    fn planned(
        &self,
        commit: &Commit<'_>,
        paths: &[String],
    ) -> Result<BTreeMap<String, FeatureForm>> {
        let mut planned = BTreeMap::new();
        if paths.is_empty() {
            return Ok(planned);
        }
        let plans = self.open_plans_at(commit)?;
        for path in paths {
            let mut naming: Vec<&FeatureForm> = Vec::new();
            for (form, plan) in plans.iter() {
                if plan.names(path) && !naming.contains(&form) {
                    naming.push(form);
                }
            }
            if let [form] = naming.as_slice() {
                planned.insert(path.clone(), (*form).clone());
            }
        }
        Ok(planned)
    }

    /// The directory of the spec `form`, when the attributor's source holds it.
    pub(crate) fn directory_of(&self, form: &FeatureForm) -> Option<&str> {
        self.known
            .iter()
            .find(|(known, _)| known == form)
            .map(|(_, directory)| directory.as_str())
    }

    /// Who `commit` belongs to, and the paths it contributes: each spec whose
    /// directory it touches, whatever its message says, with those in whose
    /// `tasks.md` it checks a box when it touches two or more (spec 083, AC20),
    /// and, for a commit touching none, each path one plan alone names, as the
    /// commit's own tree holds the plans, which is that plan's spec's (AC17 and
    /// AC19). Where the tree leaves the commit open, two or more claimants and no
    /// box checked, or a path of a commit touching none that no plan alone names,
    /// its tag is read ([`Self::tag_of`]; AC26 and AC27). A merge claims nothing,
    /// and gives a path by a plan or its tag only when it touches no spec directory.
    ///
    /// # Errors
    ///
    /// [`crate::primitives::PrimitiveError::Git`] when a tree or a diff cannot
    /// be read, so a commit that could not be attributed never reads as one no
    /// spec claims or one checking no box.
    pub(crate) fn claims(&self, commit: &Commit<'_>) -> Result<CommitClaims> {
        let ChangedPaths {
            decoded: paths,
            undecodable,
        } = self.own_paths(commit)?;
        let mut touched: Vec<FeatureForm> = Vec::new();
        for form in paths
            .iter()
            .filter_map(|path| spec_feature_slug(path, self.specs_root))
            .filter_map(|slug| parse_feature_dir(&slug))
        {
            if !touched.contains(&form) {
                touched.push(form);
            }
        }
        // A path whose name is not UTF-8 is placed by its bytes: in a decoded
        // directory it claims for that spec, and in an undecodable one for a spec no
        // reader can name (AC31).
        let mut unnamed: Vec<PathBytes> = Vec::new();
        for path in &undecodable {
            match spec_place(path, self.specs_root) {
                SpecPlace::Decoded(form) if !touched.contains(&form) => touched.push(form),
                SpecPlace::Unnamed(directory) if !unnamed.contains(&directory) => {
                    unnamed.push(directory);
                }
                _ => {}
            }
        }
        unnamed.sort();
        let claimed = !touched.is_empty() || !unnamed.is_empty();
        let planned = if claimed {
            BTreeMap::new()
        } else {
            self.planned(commit, &paths)?
        };
        // A path of a commit touching no spec directory that no plan alone names is
        // left open by the tree, as is one whose name is not UTF-8, which no plan names.
        let unplanned = !claimed
            && (!undecodable.is_empty() || paths.iter().any(|path| !planned.contains_key(path)));
        if commit.parent_count() > 1 {
            let tagged = if unplanned {
                self.tag_of(commit)?
            } else {
                None
            };
            return Ok(CommitClaims {
                paths,
                planned,
                tagged,
                undecodable,
                ..CommitClaims::default()
            });
        }
        // A claimant no reader can name leaves the division unknowable: no box, tag,
        // status or plan is read, and [`SpecShare::split`] gives each decoded
        // claimant only its own directory's paths (AC31).
        if !unnamed.is_empty() {
            return Ok(CommitClaims {
                claimants: touched,
                paths,
                undecodable,
                unnamed,
                ..CommitClaims::default()
            });
        }
        // One claimant takes every path, whatever it checks.
        let marked = if touched.len() > 1 {
            self.marked(commit, &paths)?
        } else {
            Vec::new()
        };
        let tied = touched.len() > 1 && marked.is_empty();
        let tagged = if tied || unplanned {
            self.tag_of(commit)?
        } else {
            None
        };
        let (done_before, listed) = if tied && tagged.is_none() {
            self.unmarked_division(commit, &touched, &paths)?
        } else {
            (Vec::new(), BTreeMap::new())
        };
        Ok(CommitClaims {
            claimants: touched,
            marked,
            done_before,
            listed,
            paths,
            planned,
            tagged,
            undecodable,
            unnamed,
        })
    }

    /// The spec `commit`'s tag names, read once per commit: the spec the first
    /// comma-separated piece of the text `{spec}` matches in the commit's summary
    /// names, by the `[review] commit-tag` template the commit's own tree holds, the
    /// default when it holds none, so a change to the key after the commit moves
    /// none of its paths (spec 083, AC24 and AC25). `None` when the summary is no
    /// UTF-8 text, the template does not match it, its configuration reads no tag,
    /// or the commit's tree holds no directory of that spec, so a tag never names a
    /// spec through the disk.
    ///
    /// # Errors
    ///
    /// [`crate::primitives::PrimitiveError::Git`] when a tree or a blob cannot be
    /// read, so an unread configuration never reads as one carrying no tag.
    pub(crate) fn tag_of(&self, commit: &Commit<'_>) -> Result<Option<FeatureForm>> {
        if let Some(tag) = self.tags.borrow().commits.get(&commit.id()) {
            return Ok(tag.clone());
        }
        let tag = self.read_tag(commit)?;
        self.tags
            .borrow_mut()
            .commits
            .insert(commit.id(), tag.clone());
        Ok(tag)
    }

    /// [`Self::tag_of`], unremembered.
    fn read_tag(&self, commit: &Commit<'_>) -> Result<Option<FeatureForm>> {
        let Some(summary) = commit
            .summary_bytes()
            .and_then(|bytes| std::str::from_utf8(bytes).ok())
        else {
            return Ok(None);
        };
        let tree = commit.tree()?;
        let Some(form) = self
            .template_in(&tree)?
            .and_then(|template| template.tag(summary))
        else {
            return Ok(None);
        };
        let repository = &self.project.repository;
        let root = self.project.to_git(self.specs_root);
        let held = spec_root_listing(repository, &tree, &root).is_some_and(|listing| {
            listing
                .features
                .iter()
                .any(|(held, _, id)| *held == form && repository.find_tree(*id).is_ok())
        });
        Ok(held.then_some(form))
    }

    /// The template the configuration `tree` holds states, read leniently once per
    /// configuration blob: the default for a tree holding none or one with no key,
    /// and `None`, reading no tag, for one that does not parse, is no UTF-8 text or
    /// holds a malformed template, as a walked commit's pins exempt nothing then.
    fn template_in(&self, tree: &Tree<'_>) -> Result<Option<Rc<Template>>> {
        let found = config_in(self.project, tree)?;
        let key = found.map(|(_, id)| id);
        if let Some(template) = self.tags.borrow().templates.get(&key) {
            return Ok(template.clone());
        }
        let template = match found {
            None => Template::default_template(),
            Some((_, id)) => {
                let blob = self.project.repository.find_blob(id)?;
                std::str::from_utf8(blob.content())
                    .ok()
                    .and_then(|text| toml::from_str::<toml::Table>(text).ok())
                    .and_then(|table| commit_tag::lenient(&table))
            }
        }
        .map(Rc::new);
        self.tags
            .borrow_mut()
            .templates
            .insert(key, template.clone());
        Ok(template)
    }

    /// For a commit `claimants` claim that checks no box: those `done` in the
    /// commit's parent, each by its number, so a slug the commit renames is the same
    /// spec, a spec of two directories `done` only when both are; and, when a
    /// claimant is below `done` there, each of `paths` the plan of such a claimant
    /// names as the commit's own tree holds it, with those claimants (spec 083, AC21).
    /// Status is read before the commit, so the commit that sets a spec `done` keeps
    /// that spec's share, and a spec the commit creates is below `done`.
    ///
    /// # Errors
    ///
    /// [`crate::primitives::PrimitiveError::Git`] when a tree or a blob cannot be
    /// read.
    fn unmarked_division(
        &self,
        commit: &Commit<'_>,
        claimants: &[FeatureForm],
        paths: &[String],
    ) -> Result<Division> {
        let repository = &self.project.repository;
        let root = self.project.to_git(self.specs_root);
        let ids = |listing: Option<&Rc<crate::primitives::check_stuck::Listing>>,
                   form: &FeatureForm|
         -> Vec<Oid> {
            listing
                .map(|listing| &listing.features[..])
                .unwrap_or_default()
                .iter()
                .filter(|(held, _, _)| held == form)
                .map(|(_, _, id)| *id)
                .collect()
        };
        let before = match commit.parents().next() {
            Some(parent) => spec_root_listing(repository, &parent.tree()?, &root),
            None => None,
        };
        let mut done_before = Vec::new();
        for form in claimants {
            let held = ids(before.as_ref(), form);
            let mut done = !held.is_empty();
            for id in held {
                done = done && self.status_of(id)?.as_deref() == Some("done");
            }
            if done {
                done_before.push(form.clone());
            }
        }
        let mut listed: BTreeMap<String, Vec<FeatureForm>> = BTreeMap::new();
        if done_before.len() < claimants.len() {
            let own = spec_root_listing(repository, &commit.tree()?, &root);
            for form in claimants.iter().filter(|form| !done_before.contains(form)) {
                for id in ids(own.as_ref(), form) {
                    let plan = self.plan_in(id)?;
                    for path in paths.iter().filter(|path| plan.names(path)) {
                        let naming = listed.entry(path.clone()).or_default();
                        if !naming.contains(form) {
                            naming.push(form.clone());
                        }
                    }
                }
            }
        }
        Ok((done_before, listed))
    }

    /// The status the `spec.md` of the spec directory whose tree is `id` states,
    /// read once per version; `None` when it states none, is no UTF-8 text, or the
    /// directory is no tree.
    fn status_of(&self, id: Oid) -> Result<Option<String>> {
        if let Some(status) = self.plans.borrow().statuses.get(&id) {
            return Ok(status.clone());
        }
        let repository = &self.project.repository;
        let status = match repository.find_tree(id) {
            Ok(directory) => blob_text(repository, &directory, "spec.md")?
                .and_then(|spec| frontmatter_status(&spec, Path::new("spec.md"))),
            Err(_) => None,
        };
        self.plans.borrow_mut().statuses.insert(id, status.clone());
        Ok(status)
    }

    /// The Affected Files of the `plan.md` the spec directory whose tree is `id`
    /// holds, whatever the spec's status, read once per version; none when it holds
    /// no plan, a plan that is no UTF-8 text, or is no tree.
    fn plan_in(&self, id: Oid) -> Result<Rc<PlanEntries>> {
        if let Some(plan) = self.plans.borrow().any.get(&id) {
            return Ok(Rc::clone(plan));
        }
        let repository = &self.project.repository;
        let text = match repository.find_tree(id) {
            Ok(directory) => blob_text(repository, &directory, "plan.md")?,
            Err(_) => None,
        };
        let plan = Rc::new(PlanEntries::new(&parse_affected_files(
            &text.unwrap_or_default(),
        )));
        self.plans.borrow_mut().any.insert(id, Rc::clone(&plan));
        Ok(plan)
    }

    /// Each spec in whose `tasks.md` `commit` checks a box, of the `tasks.md` files
    /// directly under a spec directory among its `paths`, each as the commit's
    /// parent's tree and its own hold it, a spec's directories counted together so
    /// a renamed slug is one spec (spec 083, AC20). A file a tree does not hold, or
    /// holds as no UTF-8 text, holds no box, so a root commit checks none.
    ///
    /// # Errors
    ///
    /// [`crate::primitives::PrimitiveError::Git`] when a tree or a blob cannot be
    /// read.
    fn marked(&self, commit: &Commit<'_>, paths: &[String]) -> Result<Vec<FeatureForm>> {
        let repository = &self.project.repository;
        let tree = commit.tree()?;
        let parent = commit
            .parents()
            .next()
            .map(|parent| parent.tree())
            .transpose()?;
        let mut tasks: Vec<(FeatureForm, Vec<String>, Vec<String>)> = Vec::new();
        for path in paths {
            let Some(slug) = spec_feature_slug(path, self.specs_root) else {
                continue;
            };
            let Some(form) = parse_feature_dir(&slug) else {
                continue;
            };
            if *path != format!("{}/{slug}/tasks.md", self.specs_root) {
                continue;
            }
            let git_path = self.project.to_git(path);
            let now = blob_text(repository, &tree, &git_path)?.unwrap_or_default();
            let before = match &parent {
                Some(parent) => blob_text(repository, parent, &git_path)?.unwrap_or_default(),
                None => String::new(),
            };
            match tasks.iter_mut().find(|(held, _, _)| *held == form) {
                Some((_, nows, befores)) => {
                    nows.push(now);
                    befores.push(before);
                }
                None => tasks.push((form, vec![now], vec![before])),
            }
        }
        Ok(tasks
            .into_iter()
            .filter(|(_, now, before)| checks_a_box(now, before))
            .map(|(form, _, _)| form)
            .collect())
    }

    /// Whether `commit`, for which [`Self::may_claim`] gave `may_claim`, may give
    /// the spec `form` a path: it may claim the spec, it may claim no spec the
    /// source holds, as a commit with no claimant, which may give a path by a plan
    /// (spec 083, AC17), does, or its tag names the spec (AC26 and AC27), whether
    /// or not its tree turns out to leave it open. A walk skips the diff of a commit
    /// this answers `false` for. The tag is read only when neither directory test
    /// admits the commit.
    ///
    /// # Errors
    ///
    /// As [`Self::tag_of`].
    pub(crate) fn may_give(
        &self,
        commit: &Commit<'_>,
        may_claim: &[FeatureForm],
        form: &FeatureForm,
    ) -> Result<bool> {
        if may_claim.contains(form)
            || !may_claim
                .iter()
                .any(|claimant| self.directory_of(claimant).is_some())
        {
            return Ok(true);
        }
        Ok(self.tag_of(commit)?.as_ref() == Some(form))
    }

    /// Every spec [`Self::claims`] could name a claimant of `commit`, found without
    /// a diff: each of whose directories the commit's tree and its parent's hold
    /// differently. A walk asking after one spec skips the diff of a commit this
    /// leaves it out of; a merge claims nothing.
    ///
    /// # Errors
    ///
    /// [`crate::primitives::PrimitiveError::Git`] when a tree cannot be read.
    pub(crate) fn may_claim(&self, commit: &Commit<'_>) -> Result<Vec<FeatureForm>> {
        if commit.parent_count() > 1 {
            return Ok(Vec::new());
        }
        let mut forms: Vec<FeatureForm> = Vec::new();
        let repository = &self.project.repository;
        let root = self.project.to_git(self.specs_root);
        let own = spec_root_listing(repository, &commit.tree()?, &root);
        let before = match commit.parent(0) {
            Ok(parent) => spec_root_listing(repository, &parent.tree()?, &root),
            Err(_) => None,
        };
        let (own, before) = (
            own.as_deref().map_or(&[][..], |listing| &listing.features),
            before
                .as_deref()
                .map_or(&[][..], |listing| &listing.features),
        );
        for (one, other) in [(own, before), (before, own)] {
            for (form, _, _) in one.iter().filter(|entry| !other.contains(entry)) {
                if !forms.contains(form) {
                    forms.push(form.clone());
                }
            }
        }
        Ok(forms)
    }

    /// Whether `commit` belongs to the spec `form`, whose directory may be gone from
    /// disk, or held another slug then: it touched that directory. The tree's entry
    /// answers without a diff, as a caller walks all of history.
    pub(crate) fn belongs_to(&self, commit: &Commit<'_>, form: &FeatureForm) -> Result<bool> {
        let root = self.project.to_git(self.specs_root);
        // By its number, since a spec whose slug changed is still one spec.
        let entry = |tree: &Tree<'_>| {
            tree.get_path(Path::new(&root))
                .ok()?
                .to_object(&self.project.repository)
                .ok()?
                .into_tree()
                .ok()?
                .iter()
                // A file beside the directories, such as `001-notes.md`, is no spec's.
                .filter(|entry| parse_feature_entry(entry).is_some())
                .find(|entry| entry.name().ok().and_then(parse_feature_dir).as_ref() == Some(form))
                .map(|entry| entry.id())
        };
        let parent = match commit.parent(0) {
            Ok(parent) => entry(&parent.tree()?),
            Err(_) => None,
        };
        Ok(entry(&commit.tree()?) != parent)
    }

    /// The paths `commit` changed itself: for a merge, only those differing
    /// from every parent, so a clean merge contributes none. Those that are not
    /// UTF-8 are apart, compared on their bytes.
    fn own_paths(&self, commit: &Commit<'_>) -> Result<ChangedPaths> {
        let tree = commit.tree()?;
        let mut parents = commit.parents();
        let Some(first) = parents.next() else {
            return self.paths_from(None, &tree);
        };
        let mut paths = self.paths_from(Some(&first.tree()?), &tree)?;
        for parent in parents {
            let others = self.paths_from(Some(&parent.tree()?), &tree)?;
            paths
                .decoded
                .retain(|path| others.decoded.binary_search(path).is_ok());
            paths
                .undecodable
                .retain(|path| others.undecodable.binary_search(path).is_ok());
        }
        Ok(paths)
    }

    /// The sorted project paths that differ between `old` and `new`.
    fn paths_from(&self, old: Option<&Tree<'_>>, new: &Tree<'_>) -> Result<ChangedPaths> {
        let mut options = project_diff_options(self.project);
        let diff = self
            .project
            .repository
            .diff_tree_to_tree(old, Some(new), Some(&mut options))?;
        project_paths(self.project, &diff)
    }
}

/// One spec's share of each commit in a walk: the per-path rule a review's scope
/// and its fix rounds share, so the two cannot disagree (spec 079, AC6; spec 081;
/// spec 084).
///
/// A commit no spec claims gives the spec only the paths its plan alone names among
/// the plans of the specs below `done` the commit's own tree holds, so a spec
/// `done` then is given none (spec 083, AC17 and AC19): the rest is reviewed under
/// the project record, never in an open spec's window (spec 084, AC6). A commit
/// only other specs claim gives it nothing unless its tag names it (AC26, below).
/// Of a commit the spec claims, alone or
/// with others, a path in another claimant's directory is that claimant's, whose
/// own review reads it: a groom commit routing scenarios to many specs would
/// otherwise put every one of them in each claimant's scope (owner, 2026-11-08).
/// Alone, every other path is this spec's. With other claimants, a commit checking
/// a box in some of their `tasks.md` gives its code to each spec it checks one of,
/// and a claimant it checks none of takes its directory's files and nothing else
/// (spec 083, AC20). A commit checking none gives the spec its tag names every
/// path outside the other claimants' directories, whether or not it is a claimant,
/// and each other claimant its directory's files (AC26). With no tag it gives a
/// claimant `done` in its parent only its own directory's files while one below
/// `done` there exists, and each claimant below `done` the paths its plan lists as
/// the commit's own tree holds it and the paths no such plan lists (AC21); when
/// every claimant was `done`, it keeps 079's rule, each taking its own plan's paths
/// and the unplanned ones. A commit no spec claims gives the spec its tag names
/// each path no plan alone names (AC27).
pub(crate) struct SpecShare<'a> {
    attributor: &'a Attributor<'a>,
    form: &'a FeatureForm,
    own_prefix: String,
    own_plan: &'a PlanEntries,
    /// Each other claimant's plan, read once from the attributor's source.
    plans: BTreeMap<String, PlanEntries>,
}

impl<'a> SpecShare<'a> {
    /// The share of the spec `form`, whose directory is `feature` and whose plan's
    /// Affected Files are `own_plan`.
    pub(crate) fn new(
        attributor: &'a Attributor<'a>,
        form: &'a FeatureForm,
        feature: &str,
        own_plan: &'a PlanEntries,
    ) -> Self {
        Self {
            attributor,
            form,
            own_prefix: format!("{}/{feature}/", attributor.specs_root),
            own_plan,
            plans: BTreeMap::new(),
        }
    }

    /// Divide a commit's paths: those the spec's review reads, those it leaves to
    /// another spec's review or the project's, and those it owes and cannot read
    /// (spec 083, AC31).
    ///
    /// # Errors
    ///
    /// As [`Attributor::plan_of`], for another claimant's plan.
    pub(crate) fn split(&mut self, claims: CommitClaims) -> Result<Share> {
        let specs_root = self.attributor.specs_root;
        if !claims.is_claimed_by(self.form) {
            let form = self.form;
            let (own, others) = claims
                .paths
                .iter()
                .cloned()
                .partition(|path| claims.gives_path(form, path, specs_root));
            let unreadable = claims
                .undecodable
                .iter()
                .filter(|path| claims.gives_undecodable(form, path, specs_root))
                .cloned()
                .collect();
            return Ok(Share {
                own,
                others,
                unreadable,
            });
        }
        let others_directories: Vec<String> = claims
            .claimants
            .iter()
            .filter(|claimant| *claimant != self.form)
            .filter_map(|claimant| self.attributor.directory_of(claimant))
            .map(|directory| format!("{specs_root}/{directory}/"))
            .collect();
        let anothers = |path: &PathBytes| {
            others_directories
                .iter()
                .any(|prefix| path.is_under(prefix))
        };
        if !claims.unnamed.is_empty() {
            return Ok(self.split_beside_unnamed(claims, &anothers));
        }
        let marked_here = claims.marked.contains(self.form);
        if claims.marked.is_empty() && claims.tagged.is_none() {
            for claimant in &claims.claimants {
                if let Some(directory) = self.attributor.directory_of(claimant)
                    && !self.plans.contains_key(directory)
                {
                    self.plans
                        .insert(directory.to_string(), self.attributor.plan_of(directory)?);
                }
            }
        }
        // A path whose name is not UTF-8 is placed as one no plan names, by its bytes.
        let unreadable = self.owed_undecodable(&claims, &anothers);
        let (mut own, mut others) = (Vec::new(), Vec::new());
        for path in claims.paths {
            let anothers = others_directories
                .iter()
                .any(|prefix| path.starts_with(prefix.as_str()));
            let below_done =
                claims.claimants.len() > 1 && claims.done_before.len() < claims.claimants.len();
            let by_share = if !claims.marked.is_empty() {
                marked_here && !anothers
            } else if let Some(tagged) = &claims.tagged {
                tagged == self.form && !anothers
            } else if below_done {
                !claims.done_before.contains(self.form)
                    && claims
                        .listed
                        .get(&path)
                        .map_or(!anothers, |naming| naming.contains(self.form))
            } else {
                let unplanned = !claims
                    .claimants
                    .iter()
                    .filter_map(|claimant| self.attributor.directory_of(claimant))
                    .filter_map(|directory| self.plans.get(directory))
                    .any(|plan| plan.names(&path));
                self.own_plan.names(&path) || (unplanned && !anothers)
            };
            if path.starts_with(&self.own_prefix) || by_share {
                own.push(path);
            } else {
                others.push(path);
            }
        }
        Ok(Share {
            own,
            others,
            unreadable,
        })
    }

    /// [`Self::split`] of a commit a spec directory whose name is not UTF-8 claims beside
    /// this spec (spec 083, AC31): no reader can name that claimant, so none can tell who
    /// takes what lies outside the decoded claimants' directories, and each of them owes
    /// it unread and reads only its own directory's files.
    fn split_beside_unnamed(
        &self,
        claims: CommitClaims,
        anothers: &dyn Fn(&PathBytes) -> bool,
    ) -> Share {
        let mut share = Share::default();
        for path in claims.paths {
            let bytes = PathBytes::new(path.as_bytes());
            if path.starts_with(&self.own_prefix) {
                share.own.push(path);
            } else if anothers(&bytes) {
                share.others.push(path);
            } else {
                share.unreadable.push(bytes);
            }
        }
        share.unreadable.extend(
            claims
                .undecodable
                .into_iter()
                .filter(|path| !anothers(path)),
        );
        share.unreadable.sort();
        share
    }

    /// Of a commit this spec claims and no undecodable directory does, each path whose
    /// name is not UTF-8 [`Self::split`] would give it, placed as a path no plan names,
    /// by its bytes (spec 083, AC31).
    fn owed_undecodable(
        &self,
        claims: &CommitClaims,
        anothers: &dyn Fn(&PathBytes) -> bool,
    ) -> Vec<PathBytes> {
        let below_done =
            claims.claimants.len() > 1 && claims.done_before.len() < claims.claimants.len();
        let marked_here = claims.marked.contains(self.form);
        claims
            .undecodable
            .iter()
            .filter(|path| {
                let outside = !anothers(path);
                let by_share = if !claims.marked.is_empty() {
                    marked_here && outside
                } else if let Some(tagged) = &claims.tagged {
                    tagged == self.form && outside
                } else if below_done {
                    !claims.done_before.contains(self.form) && outside
                } else {
                    outside
                };
                path.is_under(&self.own_prefix) || by_share
            })
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::primitives::git_fixture::{commit_all, subdirectory_project, write};
    use git2::{Oid, Repository, Signature};

    /// A share's read and left paths, asserting it owes none it cannot read.
    fn read_and_left(share: Share) -> (Vec<String>, Vec<String>) {
        assert_eq!(share.unreadable, Vec::new());
        (share.own, share.others)
    }

    fn seq(number: u32) -> FeatureForm {
        FeatureForm::Sequential { number }
    }

    /// A repository at the project root with specs 012 and 034 on disk.
    fn project_with_two_specs(root: &Path) -> Repository {
        let repository = Repository::init(root).unwrap();
        write(&root.join("specs/012-a/spec.md"), "a\n");
        write(&root.join("specs/034-b/spec.md"), "b\n");
        commit_all(&repository, "chore: seed");
        repository
    }

    /// Change `file`, commit it with `subject`, and attribute the commit.
    fn claims_for(root: &Path, repository: &Repository, file: &str, subject: &str) -> CommitClaims {
        write(&root.join(file), &format!("{subject}\n"));
        let oid = commit_all(repository, subject);
        attribute(root, oid)
    }

    fn attribute(project_root: &Path, oid: Oid) -> CommitClaims {
        let project = ProjectRepository::discover(project_root).unwrap();
        let commit = project.repository.find_commit(oid).unwrap();
        Attributor::new(&project, project_root, "specs")
            .unwrap()
            .claims(&commit)
            .unwrap()
    }

    /// The project's share is a spec's inverted (spec 084, AC6): a commit no spec
    /// claims is the project's whole, one a spec claims gives it nothing, and a
    /// commit that changed no path is neither.
    #[test]
    fn the_projects_share_is_the_commits_no_spec_claims() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let unclaimed = claims_for(tmp.path(), &repository, "src/lib.rs", "chore: tidy");
        assert!(unclaimed.is_unclaimed());
        assert_eq!(
            read_and_left(project_share(unclaimed)),
            (vec!["src/lib.rs".to_string()], Vec::new())
        );
        write(&tmp.path().join("specs/012-a/notes.md"), "n\n");
        let claimed = claims_for(tmp.path(), &repository, "src/lib.rs", "chore: claimed");
        assert!(!claimed.is_unclaimed());
        assert_eq!(
            read_and_left(project_share(claimed)),
            (
                Vec::new(),
                vec!["specs/012-a/notes.md".to_string(), "src/lib.rs".to_string()]
            )
        );
        let empty = CommitClaims::default();
        assert!(!empty.is_unclaimed());
        assert_eq!(
            read_and_left(project_share(empty)),
            (Vec::new(), Vec::new())
        );
    }

    /// A plan listing `entries` under Affected Files.
    fn plan(entries: &[&str]) -> String {
        let rows: Vec<String> = entries
            .iter()
            .map(|entry| format!("| `{entry}` | Edit |"))
            .collect();
        format!(
            "# Plan\n\n## Affected Files\n\n| File | Action |\n| --- | --- |\n{}\n",
            rows.join("\n")
        )
    }

    /// Write the spec `directory`'s `spec.md` stating `status`.
    fn status(root: &Path, directory: &str, status: &str) {
        write(
            &root.join(format!("specs/{directory}/spec.md")),
            &format!("---\nstatus: {status}\ndependencies: []\n---\n\n# S\n"),
        );
    }

    /// A code-only commit no spec claims gives a path the plan of one spec below
    /// `done` alone lists to that spec whatever its tag, and leaves a path no plan
    /// lists, one two open plans list, and one only a `done` spec's plan lists to
    /// the project, so it is unclaimed, untagged, or to the spec its tag names,
    /// `fix(034)` giving them to 034 (spec 083, AC17 and AC27); a commit a spec
    /// claims gives nothing by a plan.
    #[test]
    fn a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec() {
        for message in ["chore: a change", "fix(034): a change"] {
            a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec_under(message);
        }
    }

    /// The fixture of [`a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec`], its commits made under `message`.
    fn a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec_under(message: &str) {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        status(tmp.path(), "012-a", "in-progress");
        status(tmp.path(), "034-b", "planned");
        status(tmp.path(), "056-c", "done");
        write(
            &tmp.path().join("specs/056-c/plan.md"),
            &plan(&["src/none.rs"]),
        );
        // A spec whose status cannot be read is not known to be below `done`.
        write(&tmp.path().join("specs/078-d/spec.md"), "d\n");
        write(
            &tmp.path().join("specs/078-d/plan.md"),
            &plan(&["src/unread.rs"]),
        );
        write(
            &tmp.path().join("specs/012-a/plan.md"),
            &plan(&["src/one.rs", "src/both.rs"]),
        );
        write(
            &tmp.path().join("specs/034-b/plan.md"),
            &plan(&["src/both.rs"]),
        );
        commit_all(&repository, "chore: plans");
        for file in ["src/one.rs", "src/none.rs", "src/both.rs", "src/unread.rs"] {
            write(&tmp.path().join(file), "fn changed() {}\n");
        }
        let oid = commit_all(&repository, message);

        let claims = attribute(tmp.path(), oid);
        let tagged = message.starts_with("fix(034)");
        assert_eq!(claims.claimants, []);
        assert_eq!(
            claims.planned,
            BTreeMap::from([("src/one.rs".to_string(), seq(12))])
        );
        assert_eq!(claims.tagged, tagged.then(|| seq(34)));
        assert_eq!(claims.is_unclaimed(), !tagged);
        assert!(claims.gives_to(&seq(12)));
        assert_eq!(claims.gives_to(&seq(34)), tagged);
        let unplanned = strings(&["src/both.rs", "src/none.rs", "src/unread.rs"]);
        assert_eq!(
            shares(tmp.path(), oid, &[(12, "012-a"), (34, "034-b")]),
            [
                strings(&["src/one.rs"]),
                if tagged {
                    unplanned.clone()
                } else {
                    Vec::new()
                }
            ]
        );
        let project = read_and_left(project_share(claims));
        if tagged {
            assert_eq!(project.0, Vec::<String>::new());
        } else {
            assert_eq!(project, (unplanned, strings(&["src/one.rs"])));
        }

        // Every path one plan alone lists: the commit leaves none to no spec, and
        // its tag none to its spec.
        let only_planned = claims_for(tmp.path(), &repository, "src/one.rs", message);
        assert!(!only_planned.is_unclaimed());
        assert_eq!(only_planned.tagged, None);
        assert_eq!(project_share(only_planned).own, Vec::<String>::new());

        write(&tmp.path().join("specs/034-b/notes.md"), "n\n");
        let claimed = claims_for(tmp.path(), &repository, "src/one.rs", "fix(012): x");
        assert_eq!(claimed.planned, BTreeMap::new());
        assert!(!claimed.gives_to(&seq(12)));
    }

    /// A spec whose number two directories carry is one spec, so its two plans
    /// listing a path give that path to it once (spec 083, AC17).
    #[test]
    fn a_spec_two_directories_carry_is_given_a_path_both_its_plans_list() {
        for message in ["chore: a change", "fix(034): a change"] {
            a_spec_two_directories_carry_is_given_a_path_both_its_plans_list_under(message);
        }
    }

    /// The fixture of [`a_spec_two_directories_carry_is_given_a_path_both_its_plans_list`], its commits made under `message`.
    fn a_spec_two_directories_carry_is_given_a_path_both_its_plans_list_under(message: &str) {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        for directory in ["012-a", "012-renamed"] {
            status(tmp.path(), directory, "in-progress");
            write(
                &tmp.path().join(format!("specs/{directory}/plan.md")),
                &plan(&["src/p.rs"]),
            );
        }
        commit_all(&repository, "chore: plans");
        write(&tmp.path().join("src/p.rs"), "fn changed() {}\n");
        let oid = commit_all(&repository, message);

        let claims = attribute(tmp.path(), oid);
        assert_eq!(
            claims.planned,
            BTreeMap::from([("src/p.rs".to_string(), seq(12))])
        );
    }

    /// A sibling spec's `plan.md`, or a spec's `spec.md`, that the commit's tree
    /// holds as no UTF-8 text names no path and halts nothing, so another spec's
    /// plan still gives its path (spec 083, AC19).
    #[test]
    fn a_plan_or_spec_that_is_no_text_names_no_path_and_halts_nothing() {
        for message in ["chore: a change", "fix(034): a change"] {
            a_plan_or_spec_that_is_no_text_names_no_path_and_halts_nothing_under(message);
        }
    }

    /// The fixture of [`a_plan_or_spec_that_is_no_text_names_no_path_and_halts_nothing`], its commits made under `message`.
    fn a_plan_or_spec_that_is_no_text_names_no_path_and_halts_nothing_under(message: &str) {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        status(tmp.path(), "012-a", "in-progress");
        write(
            &tmp.path().join("specs/012-a/plan.md"),
            &plan(&["src/p.rs"]),
        );
        status(tmp.path(), "034-b", "in-progress");
        std::fs::write(
            tmp.path().join("specs/034-b/plan.md"),
            b"\xff\xfe`src/q.rs`",
        )
        .unwrap();
        std::fs::create_dir_all(tmp.path().join("specs/056-c")).unwrap();
        std::fs::write(tmp.path().join("specs/056-c/spec.md"), b"\xff\xfe").unwrap();
        write(
            &tmp.path().join("specs/056-c/plan.md"),
            &plan(&["src/q.rs"]),
        );
        commit_all(&repository, "chore: plans");
        for file in ["src/p.rs", "src/q.rs"] {
            write(&tmp.path().join(file), "fn changed() {}\n");
        }
        let oid = commit_all(&repository, message);

        let claims = attribute(tmp.path(), oid);
        assert_eq!(
            claims.planned,
            BTreeMap::from([("src/p.rs".to_string(), seq(12))])
        );
        // `src/q.rs` is the project's, or under `fix(034)` its tag's spec's, whose
        // plan is no text (spec 083, AC27).
        let tagged = message.starts_with("fix(034)");
        assert_eq!(claims.tagged, tagged.then(|| seq(34)));
        assert_eq!(claims.is_unclaimed(), !tagged);
    }

    /// A walk reads the diff of a commit `may_claim` names no spec on disk for,
    /// since it may give a path by a plan, and of one whose tag names the spec,
    /// since it may give a path its tree leaves open, and skips one naming only
    /// another spec, its tag naming none the commit's tree holds (spec 083, AC17,
    /// AC26 and AC27).
    #[test]
    fn may_give_reads_a_commit_naming_no_spec_on_disk() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let mut commits = Vec::new();
        for subject in [
            "chore: untagged",
            "fix(012): tagged",
            "fix(056): held by no tree",
        ] {
            write(&tmp.path().join("src/lib.rs"), subject);
            commits.push(commit_all(&repository, subject));
        }
        let project = ProjectRepository::discover(tmp.path()).unwrap();
        let attributor = Attributor::new(&project, tmp.path(), "specs").unwrap();
        let gives = |index: usize, may_claim: &[FeatureForm], form: u32| {
            let commit = project.repository.find_commit(commits[index]).unwrap();
            attributor.may_give(&commit, may_claim, &seq(form)).unwrap()
        };
        assert!(gives(0, &[], 12));
        assert!(gives(0, &[seq(999)], 12));
        assert!(gives(0, &[seq(12)], 12));
        assert!(!gives(0, &[seq(34)], 12));
        assert!(gives(1, &[seq(34)], 12), "the tag names 012");
        assert!(!gives(1, &[seq(34)], 56));
        assert!(!gives(2, &[seq(34)], 56), "the tree holds no 056");
    }

    /// `may_claim` names every claimant `claims` does, so a walk that skips the
    /// diff of a commit it leaves a spec out of loses none of that spec's: by a
    /// directory touched, added or removed, and for a root commit, whatever the
    /// message names; a merge and a commit touching no spec directory name none,
    /// one whose tag names a spec among them, since `may_give` admits a tag's spec
    /// and a named spec here would make a walk skip a path another spec's plan
    /// alone lists (spec 083, AC27).
    #[test]
    fn may_claim_names_every_claimant_without_a_diff() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let project = ProjectRepository::discover(tmp.path()).unwrap();
        let root = repository.head().unwrap().target().unwrap();
        let mut oids = vec![root];
        for (file, subject) in [
            ("src/lib.rs", "chore: tidy"),
            ("src/lib.rs", "fix(012): named alone"),
            ("specs/034-b/plan.md", "touched alone"),
            ("specs/056-c/spec.md", "feat(012): adds a spec"),
            ("src/lib.rs", "fix(999): names no spec on disk"),
        ] {
            write(&tmp.path().join(file), &format!("{subject}\n"));
            oids.push(commit_all(&repository, subject));
        }
        std::fs::remove_dir_all(tmp.path().join("specs/056-c")).unwrap();
        oids.push(commit_all(&repository, "removes a spec"));
        let attributor = Attributor::new(&project, tmp.path(), "specs").unwrap();
        let mut named: Vec<Vec<FeatureForm>> = Vec::new();
        for oid in &oids {
            let commit = project.repository.find_commit(*oid).unwrap();
            let may = attributor.may_claim(&commit).unwrap();
            let claims = attributor.claims(&commit).unwrap();
            for claimant in &claims.claimants {
                assert!(may.contains(claimant), "{oid}: {claimant:?} of {may:?}");
            }
            named.push(may);
        }
        assert_eq!(named[0], [seq(12), seq(34)], "the root commit adds both");
        assert!(named[1].is_empty(), "no spec directory");
        assert!(named[2].is_empty(), "a tag names no claimant");
        assert_eq!(named[3], [seq(34)]);
        assert_eq!(named[4], [seq(56)], "only the directory it adds");
        assert!(named[5].is_empty(), "a tag names no claimant");
        assert_eq!(named[6], [seq(56)]);
    }

    /// A merge claims nothing, so `may_claim` names nothing for one.
    #[test]
    fn may_claim_names_nothing_for_a_merge() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let branch = diverged_branch(tmp.path(), &repository);
        let merge = merge_commit(&repository, branch, "merge(012): the branch");
        let project = ProjectRepository::discover(tmp.path()).unwrap();
        let attributor = Attributor::new(&project, tmp.path(), "specs").unwrap();
        let commit = project.repository.find_commit(merge).unwrap();
        assert_eq!(attributor.may_claim(&commit).unwrap(), []);
        assert_eq!(attributor.claims(&commit).unwrap().claimants, []);
    }

    /// A tree's attributor knows the specs the tree holds and no other: a spec
    /// directory on disk alone claims nothing, one gone from disk still does, and a
    /// file under the spec root is no spec.
    #[test]
    fn a_trees_attributor_lists_the_specs_the_tree_holds() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        write(&tmp.path().join("specs/review.md"), "a record\n");
        write(
            &tmp.path().join("specs/078-notes"),
            "a file named as a spec is\n",
        );
        let oid = commit_all(&repository, "chore: files in the spec root");
        std::fs::remove_dir_all(tmp.path().join("specs/034-b")).unwrap();
        write(&tmp.path().join("specs/056-c/spec.md"), "c\n");
        let project = ProjectRepository::discover(tmp.path()).unwrap();
        let tree = project.repository.find_commit(oid).unwrap().tree().unwrap();
        let attributor = Attributor::at_tree(&project, tmp.path(), "specs", &tree).unwrap();
        assert_eq!(attributor.directory_of(&seq(12)), Some("012-a"));
        assert_eq!(attributor.directory_of(&seq(34)), Some("034-b"));
        assert_eq!(attributor.directory_of(&seq(56)), None);
        assert_eq!(attributor.directory_of(&seq(78)), None);
        assert_eq!(attributor.known.len(), 2);
        let on_disk = Attributor::new(&project, tmp.path(), "specs").unwrap();
        assert_eq!(on_disk.directory_of(&seq(34)), None);
        assert_eq!(on_disk.directory_of(&seq(56)), Some("056-c"));
    }

    #[test]
    fn a_directory_touch_claims() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let claims = claims_for(
            tmp.path(),
            &repository,
            "specs/012-a/plan.md",
            "chore: tidy",
        );
        assert_eq!(claims.claimants, vec![seq(12)]);
        assert_eq!(claims.paths, vec!["specs/012-a/plan.md".to_string()]);
    }

    /// A message claims nothing: a commit touching no spec directory has no
    /// claimant whatever it says (spec 083, AC20). Its tag, read by the default
    /// template, a leading `kind(scope)`'s first spec, names a spec the commit's
    /// tree holds, which takes its path, so the commit is not unclaimed (AC24 and
    /// AC27); a work-item form the default does not read, and a tag naming a spec
    /// the tree does not hold, with no reading on to a later one, name none.
    #[test]
    fn a_message_naming_a_spec_claims_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        for (subject, tag) in [
            ("fix(012): a bug", Some(seq(12))),
            ("fix(034, 012): both", Some(seq(34))),
            ("docs(agents, 012): x", Some(seq(12))),
            ("123 - 012: x", None),
            ("fix(999): a bug", None),
            ("fix(999, 012): x", None),
        ] {
            let claims = claims_for(tmp.path(), &repository, "src/lib.rs", subject);
            assert_eq!(claims.claimants, Vec::<FeatureForm>::new(), "{subject}");
            assert_eq!(claims.paths, vec!["src/lib.rs".to_string()], "{subject}");
            assert_eq!(claims.tagged, tag, "{subject}");
            assert_eq!(claims.is_unclaimed(), tag.is_none(), "{subject}");
        }
    }

    /// Each commit's tag is read by the template its own tree holds, so a template
    /// set after a commit leaves it read by the default, and one a commit's tree
    /// holds malformed reads no tag there; the working tree's malformed template
    /// halts an attributor built on the disk, naming the setting and the file, and
    /// none built on a commit's tree (spec 083, AC25).
    #[test]
    fn a_commits_tag_is_read_by_the_template_its_own_tree_holds() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let config = |body: &str| write(&tmp.path().join(".ductus/config.toml"), body);
        let commit = |subject: &str| {
            write(&tmp.path().join("src/lib.rs"), subject);
            commit_all(&repository, subject)
        };
        let before = commit("fix(012): before the template");
        config("[review]\ncommit-tag = \"{id} - {spec}: {m}\"\n");
        let after = commit("123 - 034: after the template");
        let default_form = commit("fix(012): the default form");
        config("[review]\ncommit-tag = \"{id}\"\n");
        let malformed = commit("fix(012): under a malformed template");
        let project = ProjectRepository::discover(tmp.path()).unwrap();
        let halted = Attributor::new(&project, tmp.path(), "specs")
            .map(|_| ())
            .unwrap_err();
        assert!(
            matches!(
                halted,
                crate::primitives::PrimitiveError::InvalidCommitTag { .. }
            ),
            "{halted}"
        );
        assert!(
            halted.to_string().contains(".ductus/config.toml"),
            "{halted}"
        );
        let tree = project
            .repository
            .find_commit(malformed)
            .unwrap()
            .tree()
            .unwrap();
        let on_tree = Attributor::at_tree(&project, tmp.path(), "specs", &tree).unwrap();
        let tag = |oid: Oid| {
            on_tree
                .tag_of(&project.repository.find_commit(oid).unwrap())
                .unwrap()
        };
        assert_eq!(tag(before), Some(seq(12)), "read by the default");
        assert_eq!(tag(after), Some(seq(34)));
        assert_eq!(tag(default_form), None);
        assert_eq!(tag(malformed), None, "a malformed template reads no tag");
        config("");
        assert_eq!(attribute(tmp.path(), before).tagged, Some(seq(12)));
        assert_eq!(attribute(tmp.path(), malformed).tagged, None);
    }

    /// A `[review] commit-tag` template reads a work-item form, `123 - 012: x`
    /// tagged 012 and `123 - x` carrying none, and a tag naming a spec held only
    /// as a file under the spec root names none (spec 083, AC24).
    #[test]
    fn a_template_tags_a_work_item_subject_with_a_spec_the_tree_holds() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        write(
            &tmp.path().join(".ductus/config.toml"),
            "[review]\ncommit-tag = \"{work item id} - {spec}: {message}\"\n",
        );
        write(&tmp.path().join("specs/056-a-file"), "no directory\n");
        commit_all(&repository, "chore: the template");
        for (subject, tag) in [
            ("123 - 012: x", Some(seq(12))),
            ("123 - x", None),
            ("fix(012): x", None),
            ("123 - 056: a file", None),
        ] {
            let claims = claims_for(tmp.path(), &repository, "src/lib.rs", subject);
            assert_eq!(claims.tagged, tag, "{subject}");
        }
    }

    /// A message naming one spec claims nothing beside the directory the commit
    /// touches, which claims alone (spec 083, AC20).
    #[test]
    fn a_directory_touch_claims_whatever_the_message_names() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let claims = claims_for(
            tmp.path(),
            &repository,
            "specs/034-b/plan.md",
            "fix(012): a bug",
        );
        assert_eq!(claims.claimants, vec![seq(34)]);
        assert!(claims.is_claimed_by(&seq(34)));
        assert!(!claims.is_claimed_by(&seq(12)));
    }

    #[test]
    fn a_spec_touched_twice_is_claimed_once() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        write(&tmp.path().join("specs/012-a/notes.md"), "n\n");
        let claims = claims_for(
            tmp.path(),
            &repository,
            "specs/012-a/plan.md",
            "chore: tidy",
        );
        assert_eq!(claims.claimants, vec![seq(12)]);
    }

    /// Write `tasks` to the spec `directory`'s `tasks.md`.
    fn tasks(root: &Path, directory: &str, tasks: &str) {
        write(&root.join(format!("specs/{directory}/tasks.md")), tasks);
    }

    /// Specs 012 and 034 on disk, each with a task of two boxes to do.
    fn two_specs_with_tasks(root: &Path) -> Repository {
        let repository = project_with_two_specs(root);
        for directory in ["012-a", "034-b"] {
            tasks(root, directory, "## 1. Work\n\n- [ ] one\n- [ ] two\n");
        }
        commit_all(&repository, "chore: tasks");
        repository
    }

    /// Of a commit two specs' directories claim, each in whose `tasks.md` it checks a
    /// box is marked, `[x]` and `[X]` alike, under any heading, and one whose
    /// directory it touches otherwise is not (spec 083, AC20).
    #[test]
    fn a_commit_two_specs_claim_marks_each_whose_box_it_checks() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs_with_tasks(tmp.path());
        tasks(tmp.path(), "012-a", "## 1. Work\n\n- [x] one\n- [ ] two\n");
        write(&tmp.path().join("specs/034-b/notes.md"), "n\n");
        let claims = claims_for(tmp.path(), &repository, "src/lib.rs", "fix(034): x");
        assert_eq!(claims.claimants, vec![seq(12), seq(34)]);
        assert_eq!(claims.marked, vec![seq(12)]);

        tasks(tmp.path(), "012-a", "## 1. Work\n\n- [x] one\n- [X] two\n");
        tasks(tmp.path(), "034-b", "# Notes\n\n- [x] one\n- [ ] two\n");
        let claims = claims_for(tmp.path(), &repository, "src/lib.rs", "chore: x");
        assert_eq!(claims.marked, vec![seq(12), seq(34)]);
    }

    /// A commit one spec's directory alone claims marks nothing, whatever it checks,
    /// since that spec takes every path (spec 083, AC20).
    #[test]
    fn a_commit_one_spec_claims_marks_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs_with_tasks(tmp.path());
        tasks(tmp.path(), "012-a", "## 1. Work\n\n- [x] one\n- [ ] two\n");
        let claims = claims_for(tmp.path(), &repository, "src/lib.rs", "chore: x");
        assert_eq!(claims.claimants, vec![seq(12)]);
        assert_eq!(claims.marked, Vec::<FeatureForm>::new());
    }

    /// A box added already checked beside its unchecked twin, one reworded as it is
    /// checked, one moved into a fenced block or an HTML comment as it is checked, a
    /// box unchecked, a criterion ticked in `spec.md`, and a `tasks.md` the commit
    /// holds as no UTF-8 text mark nothing (spec 083, AC20).
    #[test]
    fn a_box_added_checked_reworded_hidden_or_outside_tasks_marks_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        tasks(
            tmp.path(),
            "012-a",
            "## 1. Work\n\n- [ ] one\n- [ ] two\n- [ ] three\n- [x] done\n",
        );
        write(
            &tmp.path().join("specs/012-a/spec.md"),
            "## Acceptance Criteria\n\n- [ ] AC1: a criterion\n",
        );
        commit_all(&repository, "chore: tasks");
        let marks = |body: &str, subject: &str| {
            tasks(tmp.path(), "012-a", body);
            write(&tmp.path().join("specs/034-b/notes.md"), subject);
            claims_for(tmp.path(), &repository, "src/lib.rs", subject).marked
        };
        let none = Vec::<FeatureForm>::new();
        assert_eq!(
            marks(
                "## 1. Work\n\n- [ ] one\n- [x] one\n- [ ] two\n- [ ] three\n- [ ] done\n",
                "added checked beside its twin, one unchecked"
            ),
            none
        );
        assert_eq!(
            marks(
                "## 1. Work\n\n- [x] one, reworded\n- [ ] two\n- [ ] three\n- [ ] done\n",
                "reworded"
            ),
            none
        );
        assert_eq!(
            marks(
                "## 1. Work\n\n- [x] one, reworded\n- [ ] three\n- [ ] done\n\n```\n- [x] two\n```\n\n<!--\n- [x] done\n-->\n",
                "moved into a fence and a comment"
            ),
            none
        );
        write(
            &tmp.path().join("specs/012-a/spec.md"),
            "## Acceptance Criteria\n\n- [x] AC1: a criterion\n",
        );
        write(&tmp.path().join("specs/034-b/notes.md"), "a criterion");
        let ticked = claims_for(tmp.path(), &repository, "src/lib.rs", "a criterion ticked");
        assert_eq!(ticked.claimants, vec![seq(12), seq(34)]);
        assert_eq!(ticked.marked, none);
        std::fs::write(
            tmp.path().join("specs/012-a/tasks.md"),
            b"\xff\xfe\n- [x] three\n- [ ] done\n",
        )
        .unwrap();
        write(&tmp.path().join("specs/034-b/notes.md"), "no text");
        write(&tmp.path().join("src/lib.rs"), "no text");
        let oid = commit_all(&repository, "no text");
        assert_eq!(attribute(tmp.path(), oid).marked, none);
    }

    /// The share of commit `oid` each of `specs`' reviews reads, `(number,
    /// directory)`, each spec's plan read from the disk.
    fn shares(root: &Path, oid: Oid, specs: &[(u32, &str)]) -> Vec<Vec<String>> {
        let project = ProjectRepository::discover(root).unwrap();
        let attributor = Attributor::new(&project, root, "specs").unwrap();
        let commit = project.repository.find_commit(oid).unwrap();
        let claims = attributor.claims(&commit).unwrap();
        specs
            .iter()
            .map(|(number, directory)| {
                let form = seq(*number);
                let plan = attributor.plan_of(directory).unwrap();
                SpecShare::new(&attributor, &form, directory, &plan)
                    .split(claims.clone())
                    .unwrap()
                    .own
            })
            .collect()
    }

    fn strings(paths: &[&str]) -> Vec<String> {
        paths.iter().map(ToString::to_string).collect()
    }

    /// Of a commit an open spec's and a `done` spec's directories claim, checking no
    /// box, the `done` spec takes only its own directory and the open one every other
    /// path, one the `done` spec's plan lists among them; with both `done`, the spec
    /// whose plan lists a path takes it, and each the path no plan lists (spec 083,
    /// AC21).
    #[test]
    fn a_spec_done_before_a_commit_keeps_its_directory_while_an_open_one_shares_it() {
        for first in ["in-progress", "done"] {
            let tmp = tempfile::tempdir().unwrap();
            let repository = project_with_two_specs(tmp.path());
            status(tmp.path(), "012-a", first);
            status(tmp.path(), "034-b", "done");
            write(
                &tmp.path().join("specs/034-b/plan.md"),
                &plan(&["src/listed.rs"]),
            );
            commit_all(&repository, "chore: statuses");
            for file in ["specs/012-a/notes.md", "specs/034-b/notes.md"] {
                write(&tmp.path().join(file), "a reference\n");
            }
            for file in ["src/listed.rs", "src/other.rs"] {
                write(&tmp.path().join(file), "fn changed() {}\n");
            }
            // Untagged, since a tag would break the tie (spec 083, AC26).
            let oid = commit_all(&repository, "chore: a sweep");
            let claims = attribute(tmp.path(), oid);
            assert_eq!(claims.marked, Vec::<FeatureForm>::new());
            assert_eq!(claims.tagged, None);
            let shares = shares(tmp.path(), oid, &[(12, "012-a"), (34, "034-b")]);
            if first == "done" {
                assert_eq!(claims.done_before, [seq(12), seq(34)]);
                assert_eq!(
                    shares,
                    [
                        strings(&["specs/012-a/notes.md", "src/other.rs"]),
                        strings(&["specs/034-b/notes.md", "src/listed.rs", "src/other.rs"])
                    ]
                );
            } else {
                assert_eq!(claims.done_before, [seq(34)]);
                assert_eq!(
                    shares,
                    [
                        strings(&["specs/012-a/notes.md", "src/listed.rs", "src/other.rs"]),
                        strings(&["specs/034-b/notes.md"])
                    ]
                );
            }
        }
    }

    /// Of a commit an open spec's and a `done` spec's directories claim, checking no
    /// box, the spec its tag names takes every path outside each other claimant's
    /// directory: the `done` claimant it names, or a spec neither directory belongs
    /// to, each claimant then keeping its own directory; with a box checked in a
    /// claimant's `tasks.md`, that claimant takes the code whatever the tag names
    /// (spec 083, AC26).
    #[test]
    fn a_tag_breaks_the_tie_of_a_commit_several_directories_claim_and_none_marks() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        status(tmp.path(), "012-a", "in-progress");
        status(tmp.path(), "034-b", "done");
        status(tmp.path(), "056-c", "in-progress");
        write(
            &tmp.path().join("specs/034-b/plan.md"),
            &plan(&["src/listed.rs"]),
        );
        tasks(tmp.path(), "012-a", "## 1. Work\n\n- [ ] one\n");
        commit_all(&repository, "chore: statuses");
        let specs = [(12, "012-a"), (34, "034-b"), (56, "056-c")];
        let sweep = |subject: &str| {
            for file in ["specs/012-a/notes.md", "specs/034-b/notes.md"] {
                write(&tmp.path().join(file), subject);
            }
            for file in ["src/listed.rs", "src/other.rs"] {
                write(&tmp.path().join(file), subject);
            }
            commit_all(&repository, subject)
        };

        let oid = sweep("fix(034): the done claimant");
        let claims = attribute(tmp.path(), oid);
        assert_eq!(claims.tagged, Some(seq(34)));
        assert_eq!(claims.done_before, [], "a tag reads no status");
        assert_eq!(
            shares(tmp.path(), oid, &specs),
            [
                strings(&["specs/012-a/notes.md"]),
                strings(&["specs/034-b/notes.md", "src/listed.rs", "src/other.rs"]),
                Vec::new()
            ]
        );

        let oid = sweep("fix(056): a spec neither directory belongs to");
        let claims = attribute(tmp.path(), oid);
        assert_eq!(claims.tagged, Some(seq(56)));
        assert!(claims.gives_to(&seq(56)));
        assert_eq!(
            shares(tmp.path(), oid, &specs),
            [
                strings(&["specs/012-a/notes.md"]),
                strings(&["specs/034-b/notes.md"]),
                strings(&["src/listed.rs", "src/other.rs"])
            ]
        );
        assert_eq!(project_share(claims).own, Vec::<String>::new());

        tasks(tmp.path(), "012-a", "## 1. Work\n\n- [x] one\n");
        let oid = sweep("fix(034): a box checked in 012");
        let claims = attribute(tmp.path(), oid);
        assert_eq!(claims.marked, [seq(12)]);
        assert_eq!(claims.tagged, None, "the box decides");
        assert_eq!(
            shares(tmp.path(), oid, &specs),
            [
                strings(&[
                    "specs/012-a/notes.md",
                    "specs/012-a/tasks.md",
                    "src/listed.rs",
                    "src/other.rs"
                ]),
                strings(&["specs/034-b/notes.md"]),
                Vec::new()
            ]
        );
    }

    /// A code-only commit gives a path one open plan alone lists to that plan's
    /// spec whatever its tag names, and each other path, one no open plan lists or
    /// several do, to the spec its tag names, open or `done`, so the commit is not
    /// unclaimed; a commit one spec's directory alone claims goes to that spec
    /// whatever its tag (spec 083, AC27).
    #[test]
    fn a_tag_gives_each_path_of_a_code_only_commit_no_single_open_plan_lists() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        status(tmp.path(), "012-a", "in-progress");
        status(tmp.path(), "034-b", "done");
        status(tmp.path(), "056-c", "planned");
        write(
            &tmp.path().join("specs/012-a/plan.md"),
            &plan(&["src/one.rs", "src/both.rs"]),
        );
        write(
            &tmp.path().join("specs/056-c/plan.md"),
            &plan(&["src/both.rs"]),
        );
        commit_all(&repository, "chore: plans");
        let specs = [(12, "012-a"), (34, "034-b"), (56, "056-c")];
        let change = |subject: &str| {
            for file in ["src/one.rs", "src/both.rs", "src/none.rs"] {
                write(&tmp.path().join(file), subject);
            }
            commit_all(&repository, subject)
        };
        for (subject, tagged) in [
            ("fix(056): an open spec", 2),
            ("fix(034): a done spec", 1),
            ("fix(012): the spec whose plan lists a path", 0),
        ] {
            let oid = change(subject);
            let claims = attribute(tmp.path(), oid);
            assert!(!claims.is_unclaimed(), "{subject}");
            let mut expected = vec![strings(&["src/one.rs"]), Vec::new(), Vec::new()];
            expected[tagged].extend(strings(&["src/both.rs", "src/none.rs"]));
            expected[tagged].sort();
            assert_eq!(shares(tmp.path(), oid, &specs), expected, "{subject}");
        }

        write(&tmp.path().join("specs/056-c/notes.md"), "n\n");
        let oid = change("fix(034): one directory");
        assert_eq!(attribute(tmp.path(), oid).tagged, None);
        assert_eq!(
            shares(tmp.path(), oid, &specs)[2],
            strings(&[
                "specs/056-c/notes.md",
                "src/both.rs",
                "src/none.rs",
                "src/one.rs"
            ])
        );
    }

    /// Of a commit claimants all `done` before it share, checking no box, another
    /// claimant's `plan.md` on disk that is a link leaving the project is not read:
    /// the path it would list is unplanned there, and this spec's (`BE-INPUT-004`;
    /// 022 task 42; spec 083, AC21).
    #[cfg(unix)]
    #[test]
    fn a_done_claimants_plan_linked_outside_the_project_is_not_read() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        status(tmp.path(), "012-a", "done");
        status(tmp.path(), "034-b", "done");
        commit_all(&repository, "chore: statuses");
        let _outside = crate::primitives::outward::file(
            tmp.path(),
            "specs/012-a/plan.md",
            &plan(&["src/x.rs"]),
        );
        write(&tmp.path().join("specs/034-b/notes.md"), "b\n");
        write(&tmp.path().join("src/x.rs"), "fn x() {}\n");
        let oid = commit_all(&repository, "chore: a sweep");
        let shares = shares(tmp.path(), oid, &[(34, "034-b")]);
        assert!(
            shares[0].iter().any(|held| held == "src/x.rs"),
            "{shares:?}"
        );
    }

    /// A commit setting a spec `done` beside an open spec, checking no box, reads the
    /// status the spec had before it and its plan as the commit holds it, so the spec
    /// keeps the code the plan it commits lists, and the open spec the code no plan of
    /// theirs lists (spec 083, AC21).
    #[test]
    fn a_commit_setting_a_spec_done_beside_an_open_one_gives_it_the_code_its_plan_lists() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        status(tmp.path(), "012-a", "in-progress");
        status(tmp.path(), "034-b", "in-progress");
        write(&tmp.path().join("specs/034-b/plan.md"), &plan(&[]));
        commit_all(&repository, "chore: statuses");
        status(tmp.path(), "034-b", "done");
        write(
            &tmp.path().join("specs/034-b/plan.md"),
            &plan(&["src/listed.rs"]),
        );
        write(&tmp.path().join("specs/012-a/notes.md"), "a reference\n");
        for file in ["src/listed.rs", "src/other.rs"] {
            write(&tmp.path().join(file), "fn changed() {}\n");
        }
        let oid = commit_all(&repository, "status: 034 done, with a sweep");
        assert_eq!(attribute(tmp.path(), oid).done_before, []);
        assert_eq!(
            shares(tmp.path(), oid, &[(12, "012-a"), (34, "034-b")]),
            [
                strings(&["specs/012-a/notes.md", "src/other.rs"]),
                strings(&[
                    "specs/034-b/plan.md",
                    "specs/034-b/spec.md",
                    "src/listed.rs",
                    "src/other.rs"
                ])
            ]
        );
    }

    /// A claimant whose status the commit's parent holds unreadably, and a spec the
    /// commit creates, count as below `done`, so each takes its share and a `done`
    /// claimant beside it only its own directory (spec 083, AC21).
    #[test]
    fn a_claimant_of_unread_status_or_new_takes_its_share_beside_a_done_one() {
        for second in ["034-b", "056-c"] {
            let tmp = tempfile::tempdir().unwrap();
            let repository = project_with_two_specs(tmp.path());
            status(tmp.path(), "012-a", "done");
            write(
                &tmp.path().join("specs/012-a/plan.md"),
                &plan(&["src/a.rs"]),
            );
            // 034-b's `spec.md` holds no frontmatter, so its status is unread.
            write(
                &tmp.path().join("specs/034-b/plan.md"),
                &plan(&["src/b.rs"]),
            );
            commit_all(&repository, "chore: plans");
            if second == "056-c" {
                status(tmp.path(), "056-c", "in-progress");
                write(
                    &tmp.path().join("specs/056-c/plan.md"),
                    &plan(&["src/b.rs"]),
                );
            } else {
                write(&tmp.path().join("specs/034-b/notes.md"), "b\n");
            }
            write(&tmp.path().join("specs/012-a/notes.md"), "a\n");
            for file in ["src/a.rs", "src/b.rs", "src/c.rs"] {
                write(&tmp.path().join(file), "fn changed() {}\n");
            }
            let oid = commit_all(&repository, "chore: a sweep");
            let number = if second == "056-c" { 56 } else { 34 };
            let shares = shares(tmp.path(), oid, &[(12, "012-a"), (number, second)]);
            assert_eq!(shares[0], strings(&["specs/012-a/notes.md"]), "{second}");
            for path in ["src/a.rs", "src/b.rs", "src/c.rs"] {
                assert!(
                    shares[1].iter().any(|held| held == path),
                    "{second}: {path}"
                );
            }
        }
    }

    /// A spec whose slug a commit renames, checking a box as it moves, is one spec
    /// marked once; a root commit holds no box to check (spec 083, AC20).
    #[test]
    fn a_box_checked_across_a_rename_marks_its_spec_and_a_root_commit_marks_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs_with_tasks(tmp.path());
        std::fs::remove_dir_all(tmp.path().join("specs/012-a")).unwrap();
        write(&tmp.path().join("specs/012-renamed/spec.md"), "a\n");
        tasks(
            tmp.path(),
            "012-renamed",
            "## 1. Work\n\n- [x] one\n- [ ] two\n",
        );
        write(&tmp.path().join("specs/034-b/notes.md"), "n\n");
        let claims = claims_for(tmp.path(), &repository, "src/lib.rs", "chore: rename");
        assert_eq!(claims.claimants, vec![seq(12), seq(34)]);
        assert_eq!(claims.marked, vec![seq(12)]);

        let root = tempfile::tempdir().unwrap();
        let repository = Repository::init(root.path()).unwrap();
        for directory in ["012-a", "034-b"] {
            tasks(root.path(), directory, "- [x] one\n");
        }
        let oid = commit_all(&repository, "chore: first");
        let claims = attribute(root.path(), oid);
        assert_eq!(claims.claimants, vec![seq(12), seq(34)]);
        assert_eq!(claims.marked, Vec::<FeatureForm>::new());
    }

    fn belongs(root: &Path, oid: Oid, form: &FeatureForm) -> bool {
        let project = ProjectRepository::discover(root).unwrap();
        let commit = project.repository.find_commit(oid).unwrap();
        Attributor::new(&project, root, "specs")
            .unwrap()
            .belongs_to(&commit, form)
            .unwrap()
    }

    /// A caller naming a spec gone from disk, read from history, gets its answer by
    /// the directory alone: a message naming the spec makes no commit its own.
    #[test]
    fn a_commit_belongs_to_a_spec_gone_from_disk_by_its_directory_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let form = FeatureForm::BranchScoped {
            identifier: "1234".to_string(),
            n: 1,
        };
        write(&tmp.path().join("specs/1234.1-foo/spec.md"), "s\n");
        let touching = commit_all(&repository, "feat: naming nothing");
        write(&tmp.path().join("src/named.rs"), "n\n");
        let named = commit_all(&repository, "feat(1234.1): touching nothing of it");
        write(&tmp.path().join("src/other.rs"), "o\n");
        let neither = commit_all(&repository, "feat(012): another spec's");
        std::fs::remove_dir_all(tmp.path().join("specs/1234.1-foo")).unwrap();
        let removal = commit_all(&repository, "chore: naming nothing either");

        assert!(belongs(tmp.path(), touching, &form));
        assert!(!belongs(tmp.path(), named, &form));
        assert!(!belongs(tmp.path(), neither, &form));
        assert!(belongs(tmp.path(), removal, &form));
    }

    /// A file beside the spec directories whose name opens with a spec's number,
    /// and which sorts before that spec's directory, is neither in nor of the
    /// spec, while a directory whose slug holds a `.` is a spec's (spec 051 task
    /// 40).
    #[test]
    fn a_spec_root_file_is_no_specs_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let notes = claims_for(tmp.path(), &repository, "specs/012-0.md", "chore: notes");
        assert_eq!(notes.claimants, Vec::<FeatureForm>::new());
        let oid = repository.head().unwrap().target().unwrap();
        assert!(!belongs(tmp.path(), oid, &seq(12)));
        let plan = claims_for(
            tmp.path(),
            &repository,
            "specs/012-a/plan.md",
            "chore: plan",
        );
        assert_eq!(plan.claimants, vec![seq(12)]);
        let oid = repository.head().unwrap().target().unwrap();
        assert!(belongs(tmp.path(), oid, &seq(12)));

        let place = |bytes: &[u8]| spec_place(&PathBytes::new(bytes), "specs");
        assert!(matches!(place(b"specs/012-0.md"), SpecPlace::Elsewhere));
        assert!(matches!(place(b"specs/012-\xff.md"), SpecPlace::Elsewhere));
        assert!(matches!(
            place(b"specs/042-node-1.5/spec.md"),
            SpecPlace::Decoded(form) if form == seq(42)
        ));
        assert!(matches!(
            place(b"specs/042-\xff.5/spec.md"),
            SpecPlace::Unnamed(_)
        ));
        assert!(matches!(place(b"specs/012-a"), SpecPlace::Decoded(form) if form == seq(12)));
    }

    #[test]
    fn a_retired_specs_directory_still_claims() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        write(&tmp.path().join("specs/056-gone/spec.md"), "gone\n");
        let oid = commit_all(&repository, "chore: before it was retired");
        std::fs::remove_dir_all(tmp.path().join("specs/056-gone")).unwrap();

        let claims = attribute(tmp.path(), oid);
        assert_eq!(claims.claimants, vec![seq(56)]);
    }

    #[test]
    fn a_renamed_slug_is_the_same_spec() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let claims = claims_for(
            tmp.path(),
            &repository,
            "specs/012-old-name/notes.md",
            "chore: under its old name",
        );
        assert_eq!(claims.claimants, vec![seq(12)]);
    }

    #[test]
    fn a_spec_root_file_or_sibling_directory_claims_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        write(&tmp.path().join("specs/inbox.md"), "- a todo\n");
        write(&tmp.path().join("specs/rules/a-cross.md"), "rule\n");
        write(&tmp.path().join("specs/templates/plan.md"), "plan\n");
        let oid = commit_all(&repository, "chore: corpus housekeeping");
        let claims = attribute(tmp.path(), oid);
        assert_eq!(claims.claimants, Vec::<FeatureForm>::new());
        assert_eq!(
            claims.paths,
            vec![
                "specs/inbox.md".to_string(),
                "specs/rules/a-cross.md".to_string(),
                "specs/templates/plan.md".to_string(),
            ]
        );
    }

    /// Commit the work tree on the current `HEAD` with `extra` as a second
    /// parent.
    fn merge_commit(repository: &Repository, extra: Oid, subject: &str) -> Oid {
        let mut index = repository.index().unwrap();
        index
            .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree = repository.find_tree(index.write_tree().unwrap()).unwrap();
        let head = repository.head().unwrap().peel_to_commit().unwrap();
        let other = repository.find_commit(extra).unwrap();
        let signature = Signature::now("Test", "test@example.com").unwrap();
        repository
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                subject,
                &tree,
                &[&head, &other],
            )
            .unwrap()
    }

    /// A branch changing spec 012, and `main` changing spec 034, ready to merge
    /// with the branch's file in the work tree. Returns the branch's commit.
    fn diverged_branch(root: &Path, repository: &Repository) -> Oid {
        let main_tip = repository.head().unwrap().target().unwrap();
        let main_ref = repository.head().unwrap().name().unwrap().to_string();

        write(&root.join("specs/012-a/plan.md"), "branch\n");
        let branch_tip = commit_all(repository, "feat(012): on a branch");

        let mut checkout = git2::build::CheckoutBuilder::new();
        checkout.force().remove_untracked(true);
        repository.set_head_detached(main_tip).unwrap();
        repository.checkout_head(Some(&mut checkout)).unwrap();
        repository
            .reference(&main_ref, main_tip, true, "rewind main")
            .unwrap();
        repository.set_head(&main_ref).unwrap();

        write(&root.join("specs/034-b/plan.md"), "main\n");
        commit_all(repository, "feat(034): on main");
        write(&root.join("specs/012-a/plan.md"), "branch\n");
        branch_tip
    }

    #[test]
    fn a_clean_merge_claims_nothing_and_contributes_no_path() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let branch = diverged_branch(tmp.path(), &repository);
        let merge = merge_commit(&repository, branch, "fix(012): merge the branch");

        let claims = attribute(tmp.path(), merge);
        assert_eq!(claims, CommitClaims::default());
    }

    #[test]
    fn a_merge_contributes_only_what_it_changed_itself() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let branch = diverged_branch(tmp.path(), &repository);
        write(&tmp.path().join("src/evil.rs"), "only in the merge\n");
        let merge = merge_commit(&repository, branch, "Merge branch 'story'");

        let claims = attribute(tmp.path(), merge);
        assert_eq!(claims.claimants, Vec::<FeatureForm>::new());
        assert_eq!(claims.paths, vec!["src/evil.rs".to_string()]);
        assert_eq!(claims.planned, BTreeMap::new());
    }

    /// A merge touching no spec directory gives a path it changed itself that one
    /// plan alone lists, as the merge's tree holds the plans, to that plan's spec,
    /// as any commit no spec claims does (spec 083, AC17 and AC19).
    #[test]
    fn a_merges_own_path_one_plan_lists_is_that_specs() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let branch = diverged_branch(tmp.path(), &repository);
        status(tmp.path(), "034-b", "in-progress");
        write(
            &tmp.path().join("specs/034-b/plan.md"),
            &plan(&["src/evil.rs"]),
        );
        commit_all(&repository, "plan(034): list evil on main");
        write(&tmp.path().join("src/evil.rs"), "only in the merge\n");
        let merge = merge_commit(&repository, branch, "Merge branch 'story'");

        let claims = attribute(tmp.path(), merge);
        assert_eq!(
            claims.planned,
            BTreeMap::from([("src/evil.rs".to_string(), seq(34))])
        );
        assert!(!claims.is_unclaimed());
    }

    /// A merge that changed a spec directory itself gives no path by a plan, though
    /// the plan its tree holds lists the path, as AC17 reads only a commit touching
    /// none (spec 083, AC17 and AC19).
    #[test]
    fn a_merge_touching_a_spec_directory_gives_no_path_by_a_plan() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let branch = diverged_branch(tmp.path(), &repository);
        status(tmp.path(), "034-b", "in-progress");
        write(
            &tmp.path().join("specs/034-b/plan.md"),
            &plan(&["src/evil.rs"]),
        );
        commit_all(&repository, "plan(034): list evil on main");
        write(&tmp.path().join("src/evil.rs"), "only in the merge\n");
        write(
            &tmp.path().join("specs/012-a/notes.md"),
            "only in the merge\n",
        );
        let merge = merge_commit(&repository, branch, "Merge branch 'story'");

        let claims = attribute(tmp.path(), merge);
        assert_eq!(claims.claimants, Vec::<FeatureForm>::new());
        assert_eq!(claims.planned, BTreeMap::new());
        assert!(claims.is_unclaimed());
    }

    /// A merge touching no spec directory gives a path it changed itself that no
    /// plan alone lists to the spec its tag names, as any commit no spec claims does,
    /// so the merge is not unclaimed and the project record's review leaves the path
    /// to that spec's (spec 083, AC27; Edge Cases, *A squash merge on the host*).
    #[test]
    fn a_merges_own_path_no_plan_lists_goes_to_the_spec_its_tag_names() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let branch = diverged_branch(tmp.path(), &repository);
        write(&tmp.path().join("src/evil.rs"), "only in the merge\n");
        let merge = merge_commit(&repository, branch, "fix(012): merge the branch");

        let claims = attribute(tmp.path(), merge);
        assert_eq!(claims.claimants, Vec::<FeatureForm>::new());
        assert_eq!(claims.paths, vec!["src/evil.rs".to_string()]);
        assert_eq!(claims.planned, BTreeMap::new());
        assert_eq!(claims.tagged, Some(seq(12)));
        assert!(!claims.is_unclaimed());
        assert!(claims.gives_path(&seq(12), "src/evil.rs", "specs"));
        assert_eq!(
            read_and_left(project_share(claims)),
            (Vec::new(), vec!["src/evil.rs".to_string()])
        );
    }

    /// A merge that changed a spec directory itself reads no tag, as no plan may give
    /// its own paths, so they are the project record's to review even when its
    /// subject names the spec whose directory it changed (spec 083, AC27; Edge
    /// Cases, *A squash merge on the host*).
    #[test]
    fn a_merge_touching_a_spec_directory_reads_no_tag() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let branch = diverged_branch(tmp.path(), &repository);
        write(&tmp.path().join("src/evil.rs"), "only in the merge\n");
        write(
            &tmp.path().join("specs/012-a/notes.md"),
            "only in the merge\n",
        );
        let merge = merge_commit(&repository, branch, "fix(012): merge the branch");

        let claims = attribute(tmp.path(), merge);
        assert_eq!(claims.claimants, Vec::<FeatureForm>::new());
        assert_eq!(
            claims.paths,
            vec![
                "specs/012-a/notes.md".to_string(),
                "src/evil.rs".to_string()
            ]
        );
        assert_eq!(claims.tagged, None);
        assert!(claims.is_unclaimed());
    }

    #[test]
    fn a_root_commit_diffs_against_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = Repository::init(tmp.path()).unwrap();
        write(&tmp.path().join("specs/012-a/spec.md"), "a\n");
        write(&tmp.path().join("README.md"), "r\n");
        let oid = commit_all(&repository, "chore: first");

        let claims = attribute(tmp.path(), oid);
        assert_eq!(claims.claimants, vec![seq(12)]);
        assert_eq!(
            claims.paths,
            vec!["README.md".to_string(), "specs/012-a/spec.md".to_string()]
        );
    }

    #[test]
    fn a_branch_scoped_spec_claims_by_directory_and_not_by_a_message() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        write(&tmp.path().join("specs/1234.1-story/spec.md"), "s\n");
        commit_all(&repository, "chore: stage");
        let form = FeatureForm::BranchScoped {
            identifier: "1234".into(),
            n: 1,
        };

        let by_directory = claims_for(
            tmp.path(),
            &repository,
            "specs/1234.1-story/plan.md",
            "chore: tidy",
        );
        assert_eq!(by_directory.claimants, vec![form.clone()]);

        // A message claims nothing, and its tag gives the staging spec the path no
        // plan alone names (spec 083, AC24 and AC27).
        let by_message = claims_for(tmp.path(), &repository, "src/lib.rs", "feat(1234.1): work");
        assert_eq!(by_message.claimants, Vec::<FeatureForm>::new());
        assert_eq!(by_message.tagged, Some(form));
    }

    #[test]
    fn a_project_in_a_subdirectory_claims_only_its_own_spec_directories() {
        let tmp = tempfile::tempdir().unwrap();
        let (repository, project) = subdirectory_project(tmp.path());
        write(&project.join("specs/012-a/spec.md"), "a\n");
        write(&tmp.path().join("other/specs/034-b/spec.md"), "b\n");
        let oid = commit_all(&repository, "chore: both projects");

        let claims = attribute(&project, oid);
        assert_eq!(claims.claimants, vec![seq(12)]);
        assert_eq!(
            claims.paths,
            vec![
                ".ductus/config.toml".to_string(),
                "specs/012-a/spec.md".to_string()
            ]
        );
    }

    /// An attributor lists the spec root, so one that is a link out of the
    /// project is refused and the specs it holds are never known
    /// (`BE-INPUT-004`; 022 task 48).
    #[cfg(unix)]
    #[test]
    fn an_attributor_refuses_a_spec_root_linked_outside_the_project() {
        let tmp = tempfile::tempdir().unwrap();
        Repository::init(tmp.path()).unwrap();
        let _outside = crate::primitives::outward::dir(tmp.path(), "specs", |dir| {
            write(&dir.join("012-a/spec.md"), "a\n");
        });
        let project = ProjectRepository::discover(tmp.path()).unwrap();
        let attributor = Attributor::new(&project, tmp.path(), "specs");
        assert!(
            matches!(
                attributor,
                Err(crate::primitives::PrimitiveError::InvalidPath { .. })
            ),
            "the spec root was listed"
        );
    }

    /// Stage each of `paths`, bytes that need not be UTF-8, with no file behind it,
    /// commit them with whatever else the work tree holds under `subject`, and
    /// attribute the commit.
    fn claims_with_bytes(
        root: &Path,
        repository: &Repository,
        paths: &[&[u8]],
        subject: &str,
    ) -> CommitClaims {
        for path in paths {
            crate::primitives::git_fixture::track_bytes(repository, path);
        }
        let oid = crate::primitives::git_fixture::commit_all_keeping_bytes(repository, subject);
        attribute(root, oid)
    }

    /// The share of the spec numbered `number`, whose directory is `directory`, of
    /// `claims`, read from the disk's specs.
    fn share_of(root: &Path, number: u32, directory: &str, claims: &CommitClaims) -> Share {
        let project = ProjectRepository::discover(root).unwrap();
        let attributor = Attributor::new(&project, root, "specs").unwrap();
        let plan = PlanEntries::new(&[]);
        let form = seq(number);
        SpecShare::new(&attributor, &form, directory, &plan)
            .split(claims.clone())
            .unwrap()
    }

    /// A spec directory whose name is not UTF-8 claims nothing for the decoded spec of
    /// its number, whose lossy spelling it shares: it is a claimant no reader can name,
    /// so the code its commit changed is neither that spec's nor the project's, and its
    /// tag is not read (spec 083, AC31).
    #[test]
    fn an_undecodable_directory_claims_nothing_for_the_spec_of_its_number() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        write(&tmp.path().join("src/x.rs"), "x\n");
        let claims = claims_with_bytes(
            tmp.path(),
            &repository,
            &[b"specs/012-caf\xe9/spec.md"],
            "fix(012): x",
        );
        assert_eq!(claims.claimants, Vec::<FeatureForm>::new());
        assert_eq!(claims.unnamed, vec![PathBytes::new(b"specs/012-caf\xe9")]);
        assert_eq!(
            claims.undecodable,
            vec![PathBytes::new(b"specs/012-caf\xe9/spec.md")]
        );
        assert_eq!(claims.tagged, None);
        assert!(!claims.gives_to(&seq(12)));
        assert!(!claims.is_unclaimed());
        assert_eq!(
            share_of(tmp.path(), 12, "012-a", &claims),
            Share {
                others: strings(&["src/x.rs"]),
                ..Share::default()
            }
        );
        assert_eq!(
            project_share(claims),
            Share {
                others: strings(&["src/x.rs"]),
                ..Share::default()
            }
        );
    }

    /// A decoded spec directory claims a commit through a file inside it whose name is
    /// not UTF-8, which its review owes and cannot read, as it owes a code path of that
    /// commit whose name is not UTF-8 (spec 083, AC31).
    #[test]
    fn a_decoded_directory_claims_through_an_undecodable_file_inside_it() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let claims = claims_with_bytes(
            tmp.path(),
            &repository,
            &[b"specs/012-a/caf\xe9.md"],
            "chore: x",
        );
        assert_eq!(
            (claims.claimants.clone(), claims.unnamed.clone()),
            (vec![seq(12)], vec![])
        );
        assert_eq!(
            share_of(tmp.path(), 12, "012-a", &claims),
            Share {
                unreadable: vec![PathBytes::new(b"specs/012-a/caf\xe9.md")],
                ..Share::default()
            }
        );
        assert_eq!(share_of(tmp.path(), 34, "034-b", &claims), Share::default());

        write(&tmp.path().join("specs/012-a/notes.md"), "n\n");
        let claims = claims_with_bytes(tmp.path(), &repository, &[b"src/caf\xe9.rs"], "chore: y");
        assert_eq!(
            share_of(tmp.path(), 12, "012-a", &claims),
            Share {
                own: strings(&["specs/012-a/notes.md"]),
                unreadable: vec![PathBytes::new(b"src/caf\xe9.rs")],
                ..Share::default()
            }
        );
        assert_eq!(project_share(claims).unreadable, Vec::new());
    }

    /// Of a commit a spec directory whose name is not UTF-8 shares, no box is read and
    /// each decoded claimant takes only its own directory's paths: every other path is
    /// unreadable for it, its owner unknown (spec 083, AC31).
    #[test]
    fn a_commit_an_undecodable_directory_shares_leaves_its_other_paths_unreadable() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = two_specs_with_tasks(tmp.path());
        tasks(tmp.path(), "012-a", "## 1. Work\n\n- [x] one\n- [ ] two\n");
        write(&tmp.path().join("src/y.rs"), "y\n");
        let claims = claims_with_bytes(
            tmp.path(),
            &repository,
            &[b"specs/056-caf\xe9/notes.md"],
            "feat(012): y",
        );
        assert_eq!(claims.claimants, vec![seq(12)]);
        assert_eq!(claims.unnamed, vec![PathBytes::new(b"specs/056-caf\xe9")]);
        assert_eq!(
            (claims.marked.clone(), claims.tagged.clone()),
            (vec![], None)
        );
        assert_eq!(
            share_of(tmp.path(), 12, "012-a", &claims),
            Share {
                own: strings(&["specs/012-a/tasks.md"]),
                others: Vec::new(),
                unreadable: vec![
                    PathBytes::new(b"specs/056-caf\xe9/notes.md"),
                    PathBytes::new(b"src/y.rs"),
                ],
            }
        );
        assert_eq!(
            share_of(tmp.path(), 34, "034-b", &claims),
            Share {
                others: strings(&["specs/012-a/tasks.md", "src/y.rs"]),
                ..Share::default()
            }
        );

        // Two decoded claimants and no box: the tie its tag would break is not read.
        write(&tmp.path().join("specs/012-a/notes.md"), "n\n");
        write(&tmp.path().join("specs/034-b/notes.md"), "n\n");
        write(&tmp.path().join("src/z.rs"), "z\n");
        let tied = claims_with_bytes(
            tmp.path(),
            &repository,
            &[b"specs/056-caf\xe9/more.md"],
            "fix(034): z",
        );
        assert_eq!(tied.claimants, vec![seq(12), seq(34)]);
        assert_eq!((tied.tagged.clone(), tied.marked.clone()), (None, vec![]));
        assert!(!tied.gives_path(&seq(34), "src/z.rs", "specs"));
        assert_eq!(
            share_of(tmp.path(), 34, "034-b", &tied),
            Share {
                own: strings(&["specs/034-b/notes.md"]),
                others: strings(&["specs/012-a/notes.md"]),
                unreadable: vec![
                    PathBytes::new(b"specs/056-caf\xe9/more.md"),
                    PathBytes::new(b"src/z.rs"),
                ],
            }
        );
    }

    /// Of a commit two decoded spec directories claim, a code path whose name is not UTF-8
    /// goes to the claimant a decoded code path no plan lists goes to, whichever breaks
    /// the tie: the box it checks, the spec its tag names, or the claimant below `done`
    /// beside one `done` before it; the other claimant owes it nothing (spec 083, AC20,
    /// AC21, AC26 and AC31).
    #[test]
    fn an_undecodable_path_of_a_shared_commit_goes_where_a_decoded_one_goes() {
        for tie in ["marked", "tagged", "below-done"] {
            let tmp = tempfile::tempdir().unwrap();
            let repository = two_specs_with_tasks(tmp.path());
            let (to_spec, other_spec) = if tie == "marked" {
                tasks(tmp.path(), "012-a", "## 1. Work\n\n- [x] one\n- [ ] two\n");
                ((12, "012-a"), (34, "034-b"))
            } else {
                status(
                    tmp.path(),
                    "012-a",
                    if tie == "below-done" {
                        "done"
                    } else {
                        "in-progress"
                    },
                );
                status(tmp.path(), "034-b", "in-progress");
                commit_all(&repository, "chore: statuses");
                ((34, "034-b"), (12, "012-a"))
            };
            for file in ["specs/012-a/notes.md", "specs/034-b/notes.md", "src/x.rs"] {
                write(&tmp.path().join(file), "changed\n");
            }
            let subject = if tie == "tagged" {
                "fix(034): x"
            } else {
                "chore: x"
            };
            let claims = claims_with_bytes(tmp.path(), &repository, &[b"src/caf\xe9.rs"], subject);
            assert_eq!(claims.claimants, [seq(12), seq(34)], "{tie}");
            let to_share = share_of(tmp.path(), to_spec.0, to_spec.1, &claims);
            assert!(
                to_share.own.contains(&"src/x.rs".to_string()),
                "{tie}: {to_share:?}"
            );
            assert_eq!(
                to_share.unreadable,
                vec![PathBytes::new(b"src/caf\xe9.rs")],
                "{tie}"
            );
            let other_share = share_of(tmp.path(), other_spec.0, other_spec.1, &claims);
            assert!(
                other_share.others.contains(&"src/x.rs".to_string()),
                "{tie}: {other_share:?}"
            );
            assert_eq!(other_share.unreadable, Vec::<PathBytes>::new(), "{tie}");
        }
    }

    /// A path whose name is not UTF-8 goes where a path no plan names goes: of a commit
    /// no spec directory claims, to the project untagged, which counts the commit
    /// unclaimed, and to the spec a tag names (spec 083, AC27 and AC31).
    #[test]
    fn an_undecodable_path_goes_where_a_path_no_plan_names_goes() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        let untagged = claims_with_bytes(tmp.path(), &repository, &[b"src/caf\xe9.rs"], "chore: x");
        assert!(untagged.is_unclaimed());
        assert_eq!(
            share_of(tmp.path(), 34, "034-b", &untagged),
            Share::default()
        );
        assert_eq!(
            project_share(untagged),
            Share {
                unreadable: vec![PathBytes::new(b"src/caf\xe9.rs")],
                ..Share::default()
            }
        );

        let tagged = claims_with_bytes(tmp.path(), &repository, &[b"src/th\xe9.rs"], "fix(034): y");
        assert_eq!(tagged.tagged, Some(seq(34)));
        assert!(!tagged.is_unclaimed());
        assert_eq!(
            share_of(tmp.path(), 34, "034-b", &tagged).unreadable,
            vec![PathBytes::new(b"src/th\xe9.rs")]
        );
        assert_eq!(share_of(tmp.path(), 12, "012-a", &tagged), Share::default());
        assert_eq!(project_share(tagged), Share::default());
    }

    /// A tree's attributor names each spec directory the tree holds whose name is not
    /// UTF-8 and whose lossy spelling is a feature directory's, apart from the specs it
    /// knows (spec 083, AC31).
    #[test]
    fn a_trees_attributor_names_each_undecodable_spec_directory_it_holds() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = project_with_two_specs(tmp.path());
        for path in [&b"specs/056-caf\xe9/spec.md"[..], b"specs/caf\xe9/notes.md"] {
            crate::primitives::git_fixture::track_bytes(&repository, path);
        }
        let oid =
            crate::primitives::git_fixture::commit_all_keeping_bytes(&repository, "chore: names");
        let project = ProjectRepository::discover(tmp.path()).unwrap();
        let tree = project.repository.find_commit(oid).unwrap().tree().unwrap();
        let attributor = Attributor::at_tree(&project, tmp.path(), "specs", &tree).unwrap();
        assert_eq!(attributor.unnamed_specs(), ["056-caf\u{FFFD}"]);
        assert_eq!(
            attributor.specs(),
            [
                (seq(12), "012-a".to_string()),
                (seq(34), "034-b".to_string())
            ]
        );
    }
}

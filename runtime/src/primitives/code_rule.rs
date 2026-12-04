//! What is code, as one tree's configuration says (spec 081, AC15 and AC16).
//!
//! A path is code unless it is one of the project's artifacts
//! (`is_project_artifact`), a path the installer writes with `update` strategy
//! that `[pinned] files` does not list (`installed_paths`), or a path a
//! `[[review.exempt-paths]]` entry names, asked in that order so each path left
//! out is counted once ([`PathClass`]).
//!
//! A [`CodeRule`] is built from one configuration. The configuration a
//! primitive ends at is read strictly: one that does not parse, or holds a
//! malformed entry, halts it. A walked commit's is read leniently, through
//! [`CommitRules`]: either fault exempts nothing there, so every path outside
//! the artifacts is code, and only the configuration a primitive ends at halts
//! it. So a later pin, unpin or entry reclassifies no commit already made. The
//! spec root is read from the working tree whatever tree a rule comes from.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::rc::Rc;

use git2::{Oid, Tree};
use regex::Regex;
use serde::Deserialize;

use super::commit_tag;
use super::compute_review_scope::checked_entry_pattern;
use super::discover_rule_files::{reasoned_entry, rendered};
use super::installed_paths::is_installer_written;
use super::{
    PrimitiveError, ProjectRepository, Result, contained_file, is_project_artifact,
    read_text_if_present,
};
use crate::host;
use crate::schema::config_keys;
use crate::schema::paths::{self, CONFIG_CHAIN};
use crate::schema::primitives::ExemptPathCount;

/// The field of a `[[review.exempt-paths]]` entry naming the paths it leaves
/// out; the shared registry declares it with `reason` (spec 019).
const PATH: &str = "path";

/// The sections a rule reads, whose unknown keys a strict build names on
/// stderr, so a misspelt pin or entry field is never silently ignored
/// (`CFG-ENV-012`). A walked commit's lenient build names none: it is history,
/// which no edit can correct.
const RULE_SECTIONS: &[&str] = &["host", "pinned", "review"];

/// One `[[review.exempt-paths]]` entry: the paths it names owe no review.
#[derive(Clone, Debug)]
pub(crate) struct ExemptEntry {
    /// The entry's `path`, as written: what a report names it by.
    pub(crate) path: String,
    /// The pattern `path` stands for, or `None` when it is a literal path.
    pattern: Option<Regex>,
}

impl ExemptEntry {
    /// Whether the entry names `path`, as a plan's Affected Files entry names
    /// one (`compute_review_scope::PlanEntries`).
    pub(crate) fn names(&self, path: &str) -> bool {
        match &self.pattern {
            Some(pattern) => pattern.is_match(path),
            None => self.path == path,
        }
    }
}

/// Every `[[review.exempt-paths]]` entry, in file order, or the error naming
/// the first malformed one: one that is not a table, whose `path` or `reason`
/// is missing or not a string, whose `path` is a pattern that does not
/// compile, or whose `reason` is under the minimum once trimmed. `config` is
/// the file the entries were read from, named in the error. A malformed entry
/// halts, as a `[[review.disabled-rule-files]]` entry does, rather than
/// exempting nothing while the operator believes it exempts (`CFG-ENV-008`).
///
/// # Errors
///
/// [`PrimitiveError::InvalidExemptPath`] naming the entry's index, the field
/// and `config`.
pub(crate) fn exempt_entries(entries: &[toml::Value], config: &Path) -> Result<Vec<ExemptEntry>> {
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            exempt_entry(entry).map_err(|problem| PrimitiveError::InvalidExemptPath {
                path: config.to_path_buf(),
                index,
                problem,
            })
        })
        .collect()
}

/// One entry as an [`ExemptEntry`], or the problem naming the field that
/// failed and the offending value on one line.
fn exempt_entry(entry: &toml::Value) -> std::result::Result<ExemptEntry, String> {
    let (path, _) = reasoned_entry(entry, PATH)?;
    let pattern = checked_entry_pattern(path).map_err(|_| {
        format!(
            "`path` {} is a pattern that does not compile",
            rendered(&toml::Value::String(path.to_owned()))
        )
    })?;
    Ok(ExemptEntry {
        path: path.to_owned(),
        pattern,
    })
}

/// How one tree's rule classifies a path, in the order it asks: each path is
/// counted once, by the first that holds (spec 081, Edge Cases).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PathClass {
    /// One of the project's artifacts (`is_project_artifact`).
    Artifact,
    /// Written by the installer with `update` strategy and not pinned (AC15).
    Installed,
    /// Left out by the `[[review.exempt-paths]]` entry at this index of the
    /// rule's entries, the first in file order that names it (AC16).
    Exempt(usize),
    /// Code.
    Code,
}

/// What is code, as one configuration says: its `[host] project`, its
/// `[pinned] files` and its `[[review.exempt-paths]]` entries.
#[derive(Clone, Debug)]
pub(crate) struct CodeRule {
    /// The `{project}` and the pins AC15 reads, or `None` for a configuration
    /// that exempts nothing.
    installer: Option<(String, Vec<String>)>,
    /// The entries AC16 reads, in file order.
    exempt: Vec<ExemptEntry>,
}

/// The keys a rule reads. A key outside them is another reader's, and
/// `warn_unknown_keys` reports one no reader declares.
#[derive(Deserialize, Default)]
struct RuleConfig {
    #[serde(default)]
    host: RuleHost,
    #[serde(default)]
    pinned: RulePinned,
    #[serde(default)]
    review: RuleReview,
}

#[derive(Deserialize, Default)]
struct RuleHost {
    #[serde(default)]
    project: Option<String>,
}

#[derive(Deserialize, Default)]
struct RulePinned {
    #[serde(default)]
    files: Vec<String>,
}

#[derive(Deserialize, Default)]
struct RuleReview {
    #[serde(default, rename = "exempt-paths")]
    exempt_paths: Vec<toml::Value>,
    /// `[review] commit-tag`, checked where the configuration a primitive ends at
    /// is read (spec 083, AC25); `commit_attribution` reads each walked commit's.
    #[serde(default, rename = "commit-tag")]
    commit_tag: Option<toml::Value>,
}

impl CodeRule {
    /// The rule `text`, the configuration `file` holds, states for the project
    /// at `repo`; `text` is `None` for a tree holding no configuration, which
    /// pins nothing and exempts by AC15 alone. A configuration with no `[host]
    /// project` takes the checkout directory's name ([`host::default_project`]).
    ///
    /// # Errors
    ///
    /// [`PrimitiveError::Toml`] naming `file` when `text` does not parse into
    /// the keys a rule reads, [`PrimitiveError::InvalidExemptPath`] for a
    /// malformed entry, and [`PrimitiveError::InvalidCommitTag`] for a malformed
    /// `[review] commit-tag` (spec 083, AC25).
    pub(crate) fn strict(text: Option<&str>, file: &Path, repo: &Path) -> Result<Self> {
        let (rule, tag) = Self::read(text, file, repo)?;
        commit_tag::strict(tag.as_ref(), file)?;
        Ok(rule)
    }

    /// As [`Self::strict`], for a walked commit: a configuration that does not
    /// parse, or holds a malformed entry, exempts nothing. Its `[review]
    /// commit-tag` is no part of what is code, so a malformed one exempts as
    /// before; `commit_attribution` reads it apart.
    pub(crate) fn lenient(text: Option<&str>, file: &Path, repo: &Path) -> Self {
        Self::read(text, file, repo).map_or_else(|_| Self::exempting_nothing(), |(rule, _)| rule)
    }

    /// The rule `text` states, with its `[review] commit-tag` value unchecked.
    fn read(text: Option<&str>, file: &Path, repo: &Path) -> Result<(Self, Option<toml::Value>)> {
        let config: RuleConfig = match text {
            None => RuleConfig::default(),
            Some(text) => toml::from_str(text).map_err(|source| PrimitiveError::Toml {
                path: file.to_path_buf(),
                source,
            })?,
        };
        let project = config
            .host
            .project
            .unwrap_or_else(|| host::default_project(repo));
        Ok((
            Self {
                exempt: exempt_entries(&config.review.exempt_paths, file)?,
                installer: Some((project, config.pinned.files)),
            },
            config.review.commit_tag,
        ))
    }

    /// The rule under which every path outside the artifacts is code.
    fn exempting_nothing() -> Self {
        Self {
            installer: None,
            exempt: Vec::new(),
        }
    }

    /// The working tree's rule, read strictly, for uncommitted paths and for
    /// `compute-review-scope`, which ends at the working tree.
    ///
    /// # Errors
    ///
    /// As [`Self::strict`], and [`PrimitiveError::InvalidPath`] or
    /// [`PrimitiveError::Io`] when the configuration file leaves the project or
    /// cannot be read.
    pub(crate) fn working_tree(repo: &Path) -> Result<Self> {
        let (file, name) = paths::resolve_config(repo);
        contained_file(repo, &file)?;
        let text = read_text_if_present(&file)?;
        if let Some(text) = &text {
            config_keys::warn_unknown_keys(&file, text, RULE_SECTIONS);
        }
        Self::strict(text.as_deref(), Path::new(name), repo)
    }

    /// The rule `tree`, a commit's, states, read strictly, for the commit
    /// `check-unreviewed-code` runs at. The configuration is the first of the
    /// tiers [`paths::resolve_config`] resolves that the tree holds as a blob.
    ///
    /// # Errors
    ///
    /// As [`Self::strict`]; [`PrimitiveError::Io`] naming the file when its
    /// blob is not UTF-8, which no TOML file is; and [`PrimitiveError::Git`]
    /// when the tree or the blob cannot be read.
    pub(crate) fn at_tree(
        project: &ProjectRepository,
        repo: &Path,
        tree: &Tree<'_>,
    ) -> Result<Self> {
        let Some((name, id)) = config_in(project, tree)? else {
            return Self::strict(None, Path::new(CONFIG_CHAIN[0]), repo);
        };
        let blob = project.repository.find_blob(id)?;
        let text = std::str::from_utf8(blob.content()).map_err(|error| PrimitiveError::Io {
            path: name.into(),
            source: std::io::Error::new(std::io::ErrorKind::InvalidData, error),
        })?;
        // Named as the working tree's file is, so a key both hold is named once.
        config_keys::warn_unknown_keys(&repo.join(name), text, RULE_SECTIONS);
        Self::strict(Some(text), Path::new(name), repo)
    }

    /// How this rule classifies the project path `path` under the spec root
    /// `specs_root`.
    pub(crate) fn classify(&self, path: &str, specs_root: &str) -> PathClass {
        if is_project_artifact(path, specs_root) {
            return PathClass::Artifact;
        }
        if let Some((project, pinned)) = &self.installer
            && is_installer_written(path, project, pinned)
        {
            return PathClass::Installed;
        }
        match self.exempt.iter().position(|entry| entry.names(path)) {
            Some(index) => PathClass::Exempt(index),
            None => PathClass::Code,
        }
    }
}

/// The paths a result left out of the code it reports by AC15 and AC16, each
/// counted once: a path is noted under the first class or entry it is met
/// under, so trees that leave it out differently count it once, and the
/// per-entry counts sum to the paths exempted (spec 081, Edge Cases); then
/// [`Self::prefer`] moves each the ending configuration also leaves out under
/// the class or entry that configuration gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// Each path AC15 left out.
    pub installed: BTreeSet<String>,
    /// Each `[[review.exempt-paths]]` entry's `path` with the paths it left
    /// out: the entries of the rule the result ends at first, in file order,
    /// then any only an earlier commit's tree held, in the order met.
    pub exempt: Vec<(String, BTreeSet<String>)>,
}

impl LeftOut {
    /// An empty count whose entries start in `end`'s file order.
    pub(crate) fn ordered_by(end: &CodeRule) -> Self {
        Self {
            installed: BTreeSet::new(),
            exempt: end
                .exempt
                .iter()
                .map(|entry| (entry.path.clone(), BTreeSet::new()))
                .collect(),
        }
    }

    /// Whether `rule` holds the project path `path` to be code, noting it here
    /// when AC15 or an entry leaves it out. An artifact is neither code nor
    /// noted.
    pub(crate) fn keeps(&mut self, rule: &CodeRule, path: &str, specs_root: &str) -> bool {
        !is_project_artifact(path, specs_root) && !self.leaves_out(rule, path, specs_root)
    }

    /// Whether AC15 or an entry of `rule` leaves the project path `path` out,
    /// noting it here when one does and it is not noted already. An artifact
    /// and code are neither.
    pub(crate) fn leaves_out(&mut self, rule: &CodeRule, path: &str, specs_root: &str) -> bool {
        match rule.classify(path, specs_root) {
            PathClass::Code | PathClass::Artifact => false,
            PathClass::Installed => {
                if !self.holds(path) {
                    self.installed.insert(path.to_owned());
                }
                true
            }
            PathClass::Exempt(index) => {
                if !self.holds(path) {
                    self.entry(&rule.exempt[index].path).insert(path.to_owned());
                }
                true
            }
        }
    }

    /// Whether `path` is noted here.
    pub(crate) fn holds(&self, path: &str) -> bool {
        self.installed.contains(path) || self.exempt.iter().any(|(_, paths)| paths.contains(path))
    }

    /// Move each noted path that `end`, the rule of the configuration a result
    /// ends at, also leaves out under the class or entry `end` gives it, so a
    /// count names what that configuration holds; a path `end` holds to be code
    /// keeps the class it was first met under (spec 081, Edge Cases).
    pub(crate) fn prefer(&mut self, end: &CodeRule, specs_root: &str) {
        let noted: Vec<String> = self
            .installed
            .iter()
            .chain(self.exempt.iter().flat_map(|(_, paths)| paths))
            .cloned()
            .collect();
        for path in noted {
            match end.classify(&path, specs_root) {
                PathClass::Installed => {
                    self.unnote(&path);
                    self.installed.insert(path);
                }
                PathClass::Exempt(index) => {
                    self.unnote(&path);
                    self.entry(&end.exempt[index].path).insert(path);
                }
                PathClass::Code | PathClass::Artifact => {}
            }
        }
    }

    /// Note `path` nowhere.
    fn unnote(&mut self, path: &str) {
        self.installed.remove(path);
        for (_, paths) in &mut self.exempt {
            paths.remove(path);
        }
    }

    /// Keep only the paths `kept` allows.
    pub(crate) fn retain(&mut self, kept: impl Fn(&str) -> bool) {
        self.installed.retain(|path| kept(path));
        for (_, paths) in &mut self.exempt {
            paths.retain(|path| kept(path));
        }
    }

    /// The paths the entry `path` left out, added in the order met.
    fn entry(&mut self, path: &str) -> &mut BTreeSet<String> {
        let index = if let Some(index) = self.exempt.iter().position(|(entry, _)| entry == path) {
            index
        } else {
            self.exempt.push((path.to_owned(), BTreeSet::new()));
            self.exempt.len() - 1
        };
        &mut self.exempt[index].1
    }

    /// Join `other`'s paths to these, each path these already hold staying where
    /// it is.
    pub(crate) fn join(&mut self, other: Self) {
        for path in other.installed {
            if !self.holds(&path) {
                self.installed.insert(path);
            }
        }
        for (entry, paths) in other.exempt {
            let fresh: Vec<String> = paths.into_iter().filter(|path| !self.holds(path)).collect();
            self.entry(&entry).extend(fresh);
        }
    }

    /// Forget each path `reported` holds: one some commit left out and another
    /// made code is reported, never left out.
    pub(crate) fn forget(&mut self, reported: impl Fn(&str) -> bool) {
        self.retain(|path| !reported(path));
    }

    /// Each entry that left a path out, with how many, in order.
    #[must_use]
    pub fn exempt_counts(&self) -> Vec<ExemptPathCount> {
        self.exempt
            .iter()
            .filter(|(_, paths)| !paths.is_empty())
            .map(|(path, paths)| ExemptPathCount {
                path: path.clone(),
                count: paths.len(),
            })
            .collect()
    }
}

/// The configuration file `tree` holds, by the tiers [`paths::resolve_config`]
/// resolves, newest first: its name and its blob id, or `None` when the tree
/// holds none as a blob.
///
/// # Errors
///
/// [`PrimitiveError::Git`] when the lookup fails for any reason other than an
/// absent entry.
pub(crate) fn config_in(
    project: &ProjectRepository,
    tree: &Tree<'_>,
) -> Result<Option<(&'static str, Oid)>> {
    for name in CONFIG_CHAIN {
        match tree.get_path(Path::new(&project.to_git(name))) {
            Ok(entry) if entry.kind() == Some(git2::ObjectType::Blob) => {
                return Ok(Some((name, entry.id())));
            }
            Ok(_) => {}
            Err(error) if error.code() == git2::ErrorCode::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(None)
}

/// The lenient rule of each walked commit, read once per configuration blob,
/// as `commit_attribution::Attributor` reads each commit's plans once per
/// version.
pub(crate) struct CommitRules<'a> {
    project: &'a ProjectRepository,
    repo: &'a Path,
    /// Each rule built, by the blob id of the configuration it was read from,
    /// `None` for a tree holding none.
    rules: RefCell<HashMap<Option<Oid>, Rc<CodeRule>>>,
}

impl<'a> CommitRules<'a> {
    pub(crate) fn new(project: &'a ProjectRepository, repo: &'a Path) -> Self {
        Self {
            project,
            repo,
            rules: RefCell::default(),
        }
    }

    /// The rule `tree`, a walked commit's, states, read leniently: a
    /// configuration that does not parse, is not UTF-8 or holds a malformed
    /// entry exempts nothing.
    ///
    /// # Errors
    ///
    /// [`PrimitiveError::Git`] when the tree or the blob cannot be read, so an
    /// unread configuration never reads as one exempting nothing.
    pub(crate) fn of(&self, tree: &Tree<'_>) -> Result<Rc<CodeRule>> {
        let found = config_in(self.project, tree)?;
        let key = found.map(|(_, id)| id);
        if let Some(rule) = self.rules.borrow().get(&key) {
            return Ok(Rc::clone(rule));
        }
        let rule = Rc::new(match found {
            None => CodeRule::lenient(None, Path::new(CONFIG_CHAIN[0]), self.repo),
            Some((name, id)) => {
                let blob = self.project.repository.find_blob(id)?;
                match std::str::from_utf8(blob.content()) {
                    Ok(text) => CodeRule::lenient(Some(text), Path::new(name), self.repo),
                    Err(_) => CodeRule::exempting_nothing(),
                }
            }
        });
        self.rules.borrow_mut().insert(key, Rc::clone(&rule));
        Ok(rule)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    const FILE: &str = ".ductus/config.toml";

    /// The entries of `[review]` in `toml`, as the configuration holds them.
    fn entries(toml: &str) -> Vec<toml::Value> {
        let table: toml::Table = toml::from_str(toml).unwrap();
        table["review"]["exempt-paths"].as_array().unwrap().clone()
    }

    fn halt(toml: &str) -> String {
        exempt_entries(&entries(toml), Path::new(FILE))
            .unwrap_err()
            .to_string()
    }

    const REASON: &str = "reason = \"generated by the build, never hand-edited\"";

    #[test]
    fn each_malformed_entry_halts_naming_the_entry_the_field_and_the_file() {
        let cases = [
            (
                "[review]\nexempt-paths = [\"src/x.rs\"]\n",
                "[0]",
                "not a table",
            ),
            (
                &format!("[[review.exempt-paths]]\n{REASON}\n"),
                "[0]",
                "`path` is missing",
            ),
            (
                &format!("[[review.exempt-paths]]\npath = 3\n{REASON}\n"),
                "[0]",
                "`path` is an integer",
            ),
            (
                "[[review.exempt-paths]]\npath = \"src/x.rs\"\n",
                "[0]",
                "`reason` is missing",
            ),
            (
                "[[review.exempt-paths]]\npath = \"src/x.rs\"\nreason = [\"r\"]\n",
                "[0]",
                "`reason` is an array",
            ),
            (
                &format!("[[review.exempt-paths]]\npath = \"src/{{a,b\"\n{REASON}\n"),
                "[0]",
                "is a pattern that does not compile",
            ),
            (
                "[[review.exempt-paths]]\npath = \"src/x.rs\"\nreason = \"   too short     \"\n",
                "[0]",
                "under the minimum of 16",
            ),
            (
                &format!(
                    "[[review.exempt-paths]]\npath = \"src/x.rs\"\n{REASON}\n[[review.exempt-paths]]\n{REASON}\n"
                ),
                "[1]",
                "`path` is missing",
            ),
        ];
        for (toml, index, problem) in cases {
            let message = halt(toml);
            assert!(
                message.contains(&format!("[[review.exempt-paths]] entry {index} in {FILE}")),
                "{message}"
            );
            assert!(message.contains(problem), "{problem}: {message}");
        }
    }

    #[test]
    fn a_literal_path_a_directory_and_a_glob_are_accepted() {
        let toml = format!(
            "[[review.exempt-paths]]\npath = \"src/generated.rs\"\n{REASON}\n\
             [[review.exempt-paths]]\npath = \"vendor/\"\n{REASON}\n\
             [[review.exempt-paths]]\npath = \"docs/**/*.md\"\n{REASON}\n"
        );
        let found = exempt_entries(&entries(&toml), Path::new(FILE)).unwrap();
        let named = |path: &str| -> Vec<&str> {
            found
                .iter()
                .filter(|entry| entry.names(path))
                .map(|entry| entry.path.as_str())
                .collect()
        };
        assert_eq!(named("src/generated.rs"), ["src/generated.rs"]);
        assert_eq!(named("src/generated.rsx"), [] as [&str; 0]);
        assert_eq!(named("vendor/lib/a.c"), ["vendor/"]);
        assert_eq!(named("vendored/a.c"), [] as [&str; 0]);
        assert_eq!(named("docs/guide/setup.md"), ["docs/**/*.md"]);
        assert_eq!(named("docs/guide/setup.txt"), [] as [&str; 0]);
    }

    // -- one tree's rule (task 13) ----------------------------------------

    /// The shared registry declares every key a rule reads, so none of them
    /// is reported as unknown (spec 019).
    #[test]
    fn the_registry_recognizes_every_key_this_reader_reads() {
        use crate::schema::config_keys::{fields_of, unrecognized};
        assert_eq!(
            unrecognized(&[], fields_of::<RuleConfig>()),
            [] as [String; 0]
        );
        assert_eq!(
            unrecognized(&["host"], fields_of::<RuleHost>()),
            [] as [String; 0]
        );
        assert_eq!(
            unrecognized(&["pinned"], fields_of::<RulePinned>()),
            [] as [String; 0]
        );
        assert_eq!(
            unrecognized(&["review"], fields_of::<RuleReview>()),
            [] as [String; 0]
        );
        assert_eq!(
            unrecognized(&["review", "exempt-paths"], &[PATH, "reason"]),
            [] as [String; 0]
        );
    }

    use crate::primitives::git_fixture::{commit_all, subdirectory_project, write};

    const ENTRY: &str = "[[review.exempt-paths]]\npath = \"src/generated/\"\nreason = \"generated by the build, never hand-edited\"\n";

    fn rule(text: &str) -> CodeRule {
        CodeRule::strict(Some(text), Path::new(FILE), Path::new("/work/acme")).unwrap()
    }

    #[test]
    fn a_path_is_classified_artifact_then_installed_then_exempt_then_code() {
        let rule = rule(
            "[host]\nproject = \"acme\"\n\
             [[review.exempt-paths]]\npath = \"**\"\nreason = \"every path is exempt in this fixture\"\n",
        );
        assert_eq!(
            rule.classify("specs/001-a/spec.md", "specs"),
            PathClass::Artifact
        );
        assert_eq!(rule.classify("AGENTS.md", "specs"), PathClass::Artifact);
        assert_eq!(
            rule.classify(".claude/commands/acme/review.md", "specs"),
            PathClass::Installed
        );
        assert_eq!(rule.classify("src/lib.rs", "specs"), PathClass::Exempt(0));
        let none = CodeRule::strict(
            Some("[host]\nproject = \"acme\"\n"),
            Path::new(FILE),
            Path::new("/w"),
        )
        .unwrap();
        assert_eq!(none.classify("src/lib.rs", "specs"), PathClass::Code);
    }

    #[test]
    fn a_path_two_entries_name_is_counted_by_the_first_in_file_order() {
        let rule = rule(&format!(
            "{ENTRY}[[review.exempt-paths]]\npath = \"src/**/*.rs\"\nreason = \"rust sources this fixture exempts\"\n"
        ));
        assert_eq!(
            rule.classify("src/generated/a.rs", "specs"),
            PathClass::Exempt(0)
        );
        assert_eq!(rule.classify("src/lib/b.rs", "specs"), PathClass::Exempt(1));
        assert_eq!(rule.exempt[1].path, "src/**/*.rs");
    }

    /// A path two trees leave out under different entries, or as installer-written
    /// in one and exempt in another, is counted once, by the first it is met under,
    /// and a join keeps it there, so the per-entry counts sum to the paths
    /// exempted (spec 081, Edge Cases).
    #[test]
    fn a_path_two_trees_leave_out_differently_is_counted_once() {
        let first = rule(ENTRY);
        let second = rule(
            "[[review.exempt-paths]]\npath = \"src/generated/*.rs\"\nreason = \"rust sources this fixture exempts\"\n",
        );
        let count = |path: &str, count: usize| ExemptPathCount {
            path: path.into(),
            count,
        };
        let mut left_out = LeftOut::default();
        assert!(left_out.leaves_out(&first, "src/generated/a.rs", "specs"));
        assert!(left_out.leaves_out(&second, "src/generated/a.rs", "specs"));
        assert_eq!(left_out.exempt_counts(), [count("src/generated/", 1)]);

        let unpinned = rule("[host]\nproject = \"acme\"\n");
        let pinned_and_named = rule(
            "[host]\nproject = \"acme\"\n[pinned]\nfiles = [\".githooks/ductus-pre-commit\"]\n\
             [[review.exempt-paths]]\npath = \".githooks/\"\nreason = \"hooks this fixture exempts by hand\"\n",
        );
        let hook = ".githooks/ductus-pre-commit";
        let mut both = LeftOut::default();
        assert!(both.leaves_out(&unpinned, hook, "specs"));
        assert!(both.leaves_out(&pinned_and_named, hook, "specs"));
        assert_eq!(both.installed, [hook.to_owned()].into());
        assert_eq!(both.exempt_counts(), []);
        let mut reversed = LeftOut::default();
        assert!(reversed.leaves_out(&pinned_and_named, hook, "specs"));
        assert!(reversed.leaves_out(&unpinned, hook, "specs"));
        assert!(reversed.installed.is_empty());
        assert_eq!(reversed.exempt_counts(), [count(".githooks/", 1)]);
        reversed.join(both);
        assert!(reversed.installed.is_empty());

        let mut joined = LeftOut::default();
        joined.leaves_out(&first, "src/generated/a.rs", "specs");
        let mut other = LeftOut::default();
        other.leaves_out(&second, "src/generated/a.rs", "specs");
        other.leaves_out(&second, "src/generated/b.rs", "specs");
        joined.join(other);
        assert_eq!(
            joined.exempt_counts(),
            [count("src/generated/", 1), count("src/generated/*.rs", 1)]
        );
    }

    /// A noted path the ending rule also leaves out moves under the class or entry
    /// that rule gives it, and one the ending rule holds to be code keeps the class
    /// it was first met under (spec 081, Edge Cases).
    #[test]
    fn prefer_moves_a_path_to_the_ending_rules_class_or_entry() {
        let rust = rule(
            "[[review.exempt-paths]]\npath = \"src/**/*.rs\"\nreason = \"rust sources this fixture exempts\"\n",
        );
        let end = rule(&format!("[host]\nproject = \"acme\"\n{ENTRY}"));
        let hook = ".githooks/ductus-pre-commit";
        let hook_entry = rule(
            "[host]\nproject = \"acme\"\n[pinned]\nfiles = [\".githooks/ductus-pre-commit\"]\n\
             [[review.exempt-paths]]\npath = \".githooks/\"\nreason = \"hooks this fixture exempts by hand\"\n",
        );
        let mut left_out = LeftOut::ordered_by(&end);
        assert!(left_out.leaves_out(&rust, "src/generated/a.rs", "specs"));
        assert!(left_out.leaves_out(&rust, "src/lib/b.rs", "specs"));
        assert!(left_out.leaves_out(&hook_entry, hook, "specs"));
        left_out.prefer(&end, "specs");
        let count = |path: &str, count: usize| ExemptPathCount {
            path: path.into(),
            count,
        };
        assert_eq!(
            left_out.exempt_counts(),
            [count("src/generated/", 1), count("src/**/*.rs", 1)]
        );
        assert_eq!(left_out.installed, [hook.to_owned()].into());
    }

    #[test]
    fn a_pinned_path_an_entry_names_is_left_out_by_the_entry() {
        let pinned =
            "[host]\nproject = \"acme\"\n[pinned]\nfiles = [\".githooks/ductus-pre-commit\"]\n";
        let rule = rule(&format!(
            "{pinned}[[review.exempt-paths]]\npath = \".githooks/\"\nreason = \"hooks this fixture exempts by hand\"\n"
        ));
        assert_eq!(
            rule.classify(".githooks/ductus-pre-commit", "specs"),
            PathClass::Exempt(0)
        );
        let pinned_only = self::rule(pinned);
        assert_eq!(
            pinned_only.classify(".githooks/ductus-pre-commit", "specs"),
            PathClass::Code
        );
        assert_eq!(
            pinned_only.classify(".githooks/ductus-pre-push", "specs"),
            PathClass::Installed
        );
    }

    #[test]
    fn a_tree_with_no_configuration_applies_ac15_with_no_pins() {
        let rule = CodeRule::strict(None, Path::new(FILE), Path::new("/work/acme")).unwrap();
        assert_eq!(
            rule.classify(".claude/commands/acme/plan.md", "specs"),
            PathClass::Installed
        );
        assert_eq!(
            rule.classify(".githooks/ductus-pre-commit", "specs"),
            PathClass::Installed
        );
        assert_eq!(
            rule.classify(".claude/commands/other/plan.md", "specs"),
            PathClass::Code
        );
        assert_eq!(rule.classify("src/lib.rs", "specs"), PathClass::Code);
    }

    #[test]
    fn a_malformed_configuration_halts_strictly_and_exempts_nothing_leniently() {
        let malformed = [
            "[review\n".to_owned(),
            "[pinned]\nfiles = \"one\"\n".to_owned(),
            "[[review.exempt-paths]]\npath = \"src/\"\nreason = \"short\"\n".to_owned(),
        ];
        for text in &malformed {
            let halted = CodeRule::strict(Some(text), Path::new(FILE), Path::new("/w/acme"));
            assert!(
                halted
                    .as_ref()
                    .is_err_and(|error| error.to_string().contains(FILE)),
                "{text}: {:?}",
                halted.map(|_| ())
            );
            let lenient = CodeRule::lenient(Some(text), Path::new(FILE), Path::new("/w/acme"));
            assert_eq!(
                lenient.classify(".claude/commands/acme/plan.md", "specs"),
                PathClass::Code
            );
            assert_eq!(lenient.classify("src/a.rs", "specs"), PathClass::Code);
            assert_eq!(lenient.classify("specs/x.md", "specs"), PathClass::Artifact);
        }
    }

    /// A commit's rule is read from its own tree, through `to_git`, so a
    /// project in a subdirectory finds its configuration there; a later
    /// configuration does not reach it, and each blob is read once.
    #[test]
    fn a_subdirectory_projects_commit_is_read_through_its_own_tree() {
        let tmp = tempfile::TempDir::new().unwrap();
        let (repository, root) = subdirectory_project(tmp.path());
        write(&root.join("src/generated/a.rs"), "fn a() {}\n");
        let before = commit_all(&repository, "before the entry");
        write(
            &root.join(".ductus/config.toml"),
            &format!("[paths]\nspecs-root = \"specs\"\n{ENTRY}"),
        );
        let after = commit_all(&repository, "the entry");
        let project = ProjectRepository::discover(&root).unwrap();
        let rules = CommitRules::new(&project, &root);
        let tree = |oid| repository.find_commit(oid).unwrap().tree().unwrap();
        assert_eq!(
            rules
                .of(&tree(before))
                .unwrap()
                .classify("src/generated/a.rs", "specs"),
            PathClass::Code
        );
        assert_eq!(
            rules
                .of(&tree(after))
                .unwrap()
                .classify("src/generated/a.rs", "specs"),
            PathClass::Exempt(0)
        );
        assert!(Rc::ptr_eq(
            &rules.of(&tree(after)).unwrap(),
            &rules.of(&tree(after)).unwrap()
        ));
        let strict = CodeRule::at_tree(&project, &root, &tree(after)).unwrap();
        assert_eq!(
            strict.classify("src/generated/a.rs", "specs"),
            PathClass::Exempt(0)
        );
        // The project is the checkout directory's name, `proj`, with no `[host]`.
        assert_eq!(
            strict.classify(".claude/commands/proj/plan.md", "specs"),
            PathClass::Installed
        );
    }

    /// Under a configured spec root the artifacts are that root's, and a
    /// commit's configuration is still found and read.
    #[test]
    fn a_configured_spec_roots_commit_is_read_through_its_own_tree() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        let repository = git2::Repository::init(root).unwrap();
        write(
            &root.join(".ductus/config.toml"),
            &format!("[paths]\nspecs-root = \"docs-specs\"\n[host]\nproject = \"acme\"\n{ENTRY}"),
        );
        let at = commit_all(&repository, "configured");
        let project = ProjectRepository::discover(root).unwrap();
        let tree = repository.find_commit(at).unwrap().tree().unwrap();
        let rule = CommitRules::new(&project, root).of(&tree).unwrap();
        assert_eq!(
            rule.classify("docs-specs/001-a/spec.md", "docs-specs"),
            PathClass::Artifact
        );
        assert_eq!(
            rule.classify("specs/001-a/spec.md", "docs-specs"),
            PathClass::Code
        );
        assert_eq!(
            rule.classify("src/generated/x.rs", "docs-specs"),
            PathClass::Exempt(0)
        );
        assert_eq!(
            rule.classify(".pi/prompts/acme-plan.md", "docs-specs"),
            PathClass::Installed
        );
    }

    #[test]
    fn a_walked_commits_malformed_configuration_exempts_nothing_and_its_end_halts() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        let repository = git2::Repository::init(root).unwrap();
        write(&root.join(".ductus/config.toml"), "[review\n");
        let at = commit_all(&repository, "broken");
        let project = ProjectRepository::discover(root).unwrap();
        let tree = repository.find_commit(at).unwrap().tree().unwrap();
        let lenient = CommitRules::new(&project, root).of(&tree).unwrap();
        assert_eq!(
            lenient.classify(".githooks/ductus-pre-push", "specs"),
            PathClass::Code
        );
        let halted = CodeRule::at_tree(&project, root, &tree)
            .map(|_| ())
            .unwrap_err();
        assert!(
            halted.to_string().contains(".ductus/config.toml"),
            "{halted}"
        );
        assert!(CodeRule::working_tree(root).is_err());
    }
}

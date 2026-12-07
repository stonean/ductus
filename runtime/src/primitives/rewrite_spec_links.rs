//! `rewrite-spec-links` — re-point every inbound pointer to a retiring or
//! renamed feature directory at its fold target.
//!
//! Fold-back moves a branch-scoped spec's content into its upstream home and
//! then retires the directory (spec 051), and `/{project}:consolidate` removes
//! a directory whose content belongs with another (spec 052). Every pointer
//! that named the retiring directory has to move in the same action, or the
//! retirement strands them — which is the one failure
//! `check-orphaned-references` deliberately will not repair, because a
//! migration knows only its own hop and a rewrite that guessed wrong is worse
//! than a precise report. Both commands know both endpoints, so this rewrites
//! and the check confirms the result is clean (AC22).
//!
//! Three pointer kinds move together:
//!
//! - **Body links** in every markdown file under the spec root — any markdown
//!   link whose target carries the retiring directory as a whole path
//!   segment, at whatever depth the referring file sits (`../050-a/spec.md`
//!   from a sibling spec, `../../050-a/spec.md` from a scenario).
//!   An inline link and a reference definition (`[label]: path`) both count; a
//!   title and the `<...>` around a destination are kept as written, and a
//!   footnote definition or a bare `<path>`, which is no link, is left and
//!   listed in `mentions`.
//! - **Path references in the referrers `check-orphaned-references` reads**
//!   — `CLAUDE.md`, `AGENTS.md`, `README.md`, `.githooks/pre-commit` and the
//!   spec root's `system.md`, from that check's own `referrers` list rather
//!   than a copy. From those files a reference reads
//!   `{specs-root}/{from}/…` as a markdown link, a code span, prose or a shell
//!   argument, bare or behind a prefix that names the project root from that
//!   file (`./` or a leading `/` in a root markdown file, `./` in the hook,
//!   `../` or a leading `/` in `system.md`), so they are scanned with that
//!   check's own token scanner (`managed_path_spans`, given that check's
//!   `root_prefixes` for the file), anchored at the configured spec root, and
//!   a token is rewritten, its prefix kept, exactly when its first segment
//!   past the root is the retiring directory. Reusing the scanner is what keeps the two in step:
//!   every token the check would report as naming the retiring directory is
//!   re-pointed, and what it does not treat as a reference — a revision-
//!   qualified path (`git show abc1234:specs/{from}/spec.md`), a pattern, a
//!   URL — is not rewritten here either. A re-pointed token keeps its tail on
//!   a rename, as a body link does, so one naming a file the target does not
//!   hold still dangles, and the check still reports it; one naming a file
//!   the target holds under the same name resolves, and the check passes it
//!   (see *Kept tails* below). `system.md` sits under the spec root, so it
//!   takes both passes.
//! - **The `folds-into` frontmatter field** — included deliberately rather
//!   than left to a later pass. It is the one pointer whose whole job is to
//!   survive until the merge, so a rename that repaired body links and left
//!   it behind would break exactly the thing the field exists for (AC33).
//!
//! `dependencies:` and `references:` are **not** touched. They are derived
//! from body links, and `derive-dependencies` / `derive-references`
//! regenerate them from the rewritten bodies on the next commit through the
//! pre-commit hook, so hand-editing them here would be a second writer for a
//! value that already has one (AC23).
//!
//! **Every referrer is read before anything is written**, `system.md`
//! included, so a referrer that stops the run stops it with the tree
//! untouched. Each is classified first, and only a readable one is
//! rewritten — `system.md` by the spec-root walk, from the content read
//! here, and the rest after it:
//!
//! - **Absent** — not every project has every referrer — it is neither
//!   examined nor reported, as the check ignores it.
//! - **A symbolic link** is not followed. The atomic write replaces the file
//!   it is given, so writing through `CLAUDE.md` linked to `AGENTS.md` would
//!   turn the link into a copy. The file it names is rewritten in its own
//!   right when it is itself a referrer; the link is listed in `skipped`, so
//!   a reference reached only through it is reported unexamined rather than
//!   passed over, and `check-orphaned-references`, which reads through a link that stays
//!   inside the project, reports that reference once the directory is gone.
//! - **Reached through a directory that resolves outside the project** —
//!   `.githooks` linked to a shared hooks directory — it is listed in
//!   `skipped` and not written: the write would land in a file this project
//!   does not hold.
//! - **Not UTF-8 text** — listed in `skipped` with the reason the check
//!   gives when it skips the same file
//!   ([`check_orphaned_references::UNREADABLE_AS_TEXT`]), so the two agree on
//!   it.
//! - **Unreadable for any other reason, or not a regular file** — the run
//!   errors, before any write.
//!
//! **Every markdown file under the spec root is read before anything is
//! written, too** (051 scenario `the-spec-root-is-read-before-the-first-write`).
//! A referrer there that is listed in `skipped` is passed over, neither read
//! nor written; any other file that cannot be read as UTF-8 text stops the
//! run before any write, as a directory the walk cannot list does, since a
//! file the rewrite cannot read may hold a link it would leave dangling once
//! the directory is retired. The walk follows no symbolic link below the
//! spec root, which may itself be one and is followed: one named `*.md`, or
//! one to a directory, is listed in `skipped` and left as it is. Writing
//! through a link to a file would turn it into a copy, and following a
//! linked directory would write into the tree it names, while a reference in
//! either would otherwise dangle with nothing naming it; `check-corpus-links`,
//! which reads through both, reports such a reference once the directory is
//! gone.
//! Each file is rewritten from the content read, and a referrer
//! outside the spec root is never a file the walk writes, so its content
//! read beforehand is still its content when it is rewritten: the walk
//! writes markdown under the spec root, and a referrer outside it could
//! reach one only through a link — its own, which is skipped, or
//! `.githooks`, whose `pre-commit` is not markdown. A write that fails
//! part-way still leaves the files before it rewritten, and that run's
//! `kept-tails` are lost with it.
//!
//! **Each rewrite is guarded** (`BE-TXN-002`; spec 051 task 37). The window
//! between a file's read and its write spans the whole sweep, since every
//! file is read before the first is written, so each is read into a
//! [`ReadSnapshot`] and written through
//! [`ReadSnapshot::write_if_unchanged`]. A file that changed in between is
//! left as the other writer made it and named in `refused`, never counted
//! `rewritten`, and the sweep goes on to the rest (`BE-TXN-004`): the result
//! then says which files it wrote and which it refused, and the sweep did
//! not complete. Running it again reads each file as it now is and
//! re-points what still names the retiring directory, so a refusal costs a
//! re-run and nothing else; the `kept-tails` of the files the first run wrote
//! are not repeated by it, since nothing in them names the directory any more.
//! A writer that does not go through the guard takes no lock and can still land between the
//! guard's re-read and its rename (`ReadSnapshot`'s residual).
//!
//! **Kept tails.** A feature-only target keeps each reference's tail, which
//! is right for `spec.md`, where a body-edit fold writes, and for
//! `scenarios/{slug}.md`, since the fold carries each scenario across under
//! its own slug. Any other tail — `plan.md`, `tasks.md`, `data-model.md`,
//! `research.md` — lands on the upstream spec's own file of that name, which
//! the fold never wrote, and `check-orphaned-references` tests existence
//! only, so it stays clean. The design stays: such a reference is still
//! re-pointed, and listed in `kept-tails` with its file and line so the
//! caller can name it for the operator to judge. A scenario target keeps a
//! `scenarios/{name}` tail, fragment and all, since each of the retiring
//! directory's scenarios crosses over under its own slug on either route, and
//! replaces any other tail with the routed scenario. On either target a
//! `scenarios/{name}` tail the retiring directory does not hold, read before
//! anything is written, is listed as well: no fold carried that scenario, so
//! the reference lands on whatever the target holds under the name. The
//! exclusions are a fold's:
//! `/{project}:consolidate` carries no scenario across, so under it a kept
//! `scenarios/` tail resolves only where the target has a scenario of that
//! slug of its own, and is not listed either.
//!
//! Defined by `specs/051-branch-scoped-spec-numbering/spec.md` (AC6, AC22,
//! AC23, AC33).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::primitives::{
    PrimitiveError, ReadSnapshot, Result, check_orphaned_references, spec_links,
};
use crate::schema::paths;
use crate::schema::primitives::{
    KeptTail, ListsForm, ReferrerSkip, RewriteSpecLinksArgs, RewriteSpecLinksResult, RewrittenFile,
    SourceMention,
};

/// The `skipped` reason for a referrer that is a symbolic link.
const SKIP_LINK: &str = "symbolic link, not followed";

/// The `skipped` reason for a referrer reached through a directory that
/// resolves outside the project.
const SKIP_OUTSIDE: &str = "resolves outside the project through a linked directory, not written";

/// Where the pointers are being sent.
struct FoldTarget {
    /// The upstream feature directory name.
    feature: String,
    /// The scenario slug within it, when the fold routed the content into
    /// a scenario rather than the spec body.
    scenario: Option<String>,
    /// The file names under the retiring directory's `scenarios/`, read
    /// before anything is written, or `None` when the directory is already
    /// gone (a rename). A kept `scenarios/{name}` tail the directory does not
    /// hold names a scenario the fold could not carry — one renamed before
    /// the fold, or never there — so it is listed in `kept-tails` rather than
    /// landing silently on whatever the target holds under that name.
    retiring_scenarios: Option<BTreeSet<String>>,
}

impl FoldTarget {
    /// Parse `{feature}` or `{feature}/{scenario}`. Splitting on the first
    /// `/` is unambiguous: a feature directory name cannot contain one.
    fn parse(to: &str) -> Result<Self> {
        let (feature, scenario) = match to.split_once('/') {
            Some((feature, scenario)) => (feature, Some(scenario)),
            None => (to, None),
        };
        if feature.is_empty() || scenario.is_some_and(str::is_empty) {
            return Err(PrimitiveError::InvalidArgument {
                primitive: "rewrite-spec-links".into(),
                argument: "to".into(),
                reason: format!(
                    "{to:?} is not a fold target: expected `<feature>` or \
                     `<feature>/<scenario>` with both parts non-empty"
                ),
            });
        }
        Ok(Self {
            feature: feature.to_string(),
            scenario: scenario.map(ToString::to_string),
            retiring_scenarios: None,
        })
    }
}

/// Which pointer forms one file is rewritten for.
#[derive(Clone, Copy)]
enum Passes {
    /// Markdown under the spec root: body links and `folds-into`.
    Links,
    /// A referrer outside the spec root: path tokens behind the spec root.
    Tokens,
    /// A referrer under the spec root (`system.md`): both, links first, so a
    /// link the first pass re-pointed no longer names the retiring directory
    /// and is not counted again by the second.
    Both,
}

impl Passes {
    fn links(self) -> bool {
        matches!(self, Self::Links | Self::Both)
    }

    fn tokens(self) -> bool {
        matches!(self, Self::Tokens | Self::Both)
    }
}

/// A file read before anything is written — a referrer, or a markdown file
/// under the spec root — and the passes it takes.
struct PendingFile {
    path: PathBuf,
    /// The file as it was read, which its rewrite is guarded against
    /// (`BE-TXN-002`): taken before anything else reads the file, and
    /// UTF-8 text by the time a `PendingFile` exists.
    snapshot: ReadSnapshot,
    passes: Passes,
    /// The prefixes naming the project root from it, for the token pass
    /// ([`check_orphaned_references::root_prefixes`]).
    prefixes: &'static [&'static str],
}

/// One run's rewrite rule and what it has done so far.
struct Sweep<'a> {
    repo: &'a Path,
    /// The retiring or renamed directory.
    from: &'a str,
    target: FoldTarget,
    /// The configured spec root as a prefix, `specs/` by default — the one
    /// managed root a feature directory can be named behind.
    root: String,
    /// The spec root itself, which says whether a file sits inside the fold
    /// target's directory ([`depth_in_target`]).
    specs_dir: PathBuf,
    rewritten: Vec<RewrittenFile>,
    /// Files whose rewrite was refused because each changed since the sweep
    /// read it (`BE-TXN-002`), left as the other writer made them.
    refused: Vec<String>,
    examined: u32,
    skipped: Vec<ReferrerSkip>,
    kept_tails: Vec<KeptTail>,
    mentions: Vec<SourceMention>,
}

impl PendingFile {
    /// The text read, which [`Sweep::read_referrers`] and
    /// [`Sweep::read_spec_root`] checked as UTF-8 before building the file.
    fn text(&self) -> Result<&str> {
        self.snapshot.text()?.ok_or_else(|| PrimitiveError::Io {
            path: self.path.clone(),
            source: std::io::Error::from(std::io::ErrorKind::NotFound),
        })
    }
}

impl Sweep<'_> {
    /// Rewrite one file from the content read, recording it when anything in
    /// it moved, and record each line that still names `from` once it has.
    /// The write is guarded (`BE-TXN-002`): a file that changed since the sweep
    /// read it is left as the other writer made it and named in `refused`, and
    /// the sweep goes on to the next file. Any other write error stops it.
    fn rewrite(&mut self, file: &PendingFile) -> Result<()> {
        self.examined = self.examined.saturating_add(1);
        let content = file.text()?;
        let rewrite = rewrite_content(
            content,
            self.from,
            &self.target,
            &self.root,
            file.passes,
            file.prefixes,
            depth_in_target(&self.specs_dir, &file.path, &self.target.feature),
        );
        let shown = repo_relative(self.repo, &file.path);
        let written = if rewrite.count == 0 {
            false
        } else {
            match file.snapshot.write_if_unchanged(&rewrite.text) {
                Ok(()) => true,
                // The file changed since it was read: it stands as the other
                // writer left it, its mentions are those of the text the sweep
                // read, and the sweep did not complete (`BE-TXN-004`).
                Err(PrimitiveError::ChangedSinceRead { .. }) => {
                    self.refused.push(shown.clone());
                    false
                }
                Err(other) => return Err(other),
            }
        };
        let text = if written { &rewrite.text } else { content };
        self.mentions.extend(
            lines_naming(text, self.from)
                .into_iter()
                .map(|line| SourceMention {
                    path: shown.clone(),
                    line,
                }),
        );
        if !written {
            return Ok(());
        }
        self.kept_tails.extend(
            rewrite
                .kept_tails
                .into_iter()
                .map(|(line, reference)| KeptTail {
                    path: shown.clone(),
                    line,
                    reference,
                }),
        );
        self.rewritten.push(RewrittenFile {
            path: shown,
            count: rewrite.count,
        });
        Ok(())
    }

    /// Walk the spec root and read each markdown file outside the retiring
    /// directory, returning them in path order to be rewritten once all are
    /// read, so a file that stops the run stops it before anything is
    /// written (051 scenario `the-spec-root-is-read-before-the-first-write`).
    /// A referrer under the spec root is not read here: one in `pending` is
    /// taken out of it with the content read before, and one that is not
    /// there was listed in `skipped` and is passed over. Any other file that
    /// cannot be read as UTF-8 text, or a directory the walk cannot list,
    /// stops the run: a file the rewrite cannot read may hold a link it would
    /// leave dangling once the directory is retired. A symbolic link below
    /// the spec root named `*.md`, or one to a directory, is listed in
    /// `skipped` instead and left as it is: a link is a layout an adopter may
    /// choose, and naming it is what keeps a reference in it from dangling
    /// unreported. The spec root itself may be a link, and is followed.
    fn read_spec_root(
        &mut self,
        specs_dir: &Path,
        referrers: &[PathBuf],
        pending: &mut Vec<PendingFile>,
    ) -> Result<Vec<PendingFile>> {
        // Sorted so `rewritten` and `skipped` are in a stable path order
        // rather than whatever order the filesystem hands back — the same
        // reason `list_feature_dirs` sorts. The walk follows no symbolic
        // link below the root: `file_type` does not follow one, so it is not
        // `is_file`. walkdir follows a root that is a link, and still reports
        // that depth-0 entry as one, which is why the link branch below starts
        // at depth 1.
        let mut files = Vec::new();
        for entry in WalkDir::new(specs_dir).sort_by_file_name() {
            let entry = entry.map_err(|err| PrimitiveError::Io {
                path: err
                    .path()
                    .map_or_else(|| specs_dir.to_path_buf(), Path::to_path_buf),
                source: err
                    .into_io_error()
                    .unwrap_or_else(|| std::io::Error::other("the walk could not continue")),
            })?;
            let path = entry.path();
            // The retiring directory's own files are leaving with it.
            // Rewriting them would write into a tree about to be removed, and
            // counting them would overstate what was actually repaired. On a
            // rename the directory is already gone, so this skip is a no-op
            // there.
            if path
                .strip_prefix(specs_dir)
                .ok()
                .and_then(|rel| rel.components().next())
                .is_some_and(|first| first.as_os_str() == self.from)
            {
                continue;
            }
            // A symbolic link below the root is not rewritten: through a link
            // to a file the atomic write would turn it into a copy, and
            // following a linked directory would write into the tree it
            // names. One named `*.md`, or one to a directory — what
            // `check-corpus-links` reads through — is listed in `skipped`, so
            // a reference in it is named rather than left to dangle behind a
            // clean result. A referrer that is a link was listed when the
            // referrers were read.
            if entry.depth() > 0 && entry.file_type().is_symlink() {
                // A link leaving the project is judged before its target is
                // stat-ed, and listed without testing it (`BE-INPUT-004`).
                let holds_markdown = path.extension().is_some_and(|ext| ext == "md")
                    || super::leaves_project(self.repo, &repo_relative(self.repo, path))
                    || path.is_dir();
                if holds_markdown && !referrers.iter().any(|referrer| referrer == path) {
                    self.skip(&repo_relative(self.repo, path), SKIP_LINK);
                }
                continue;
            }
            if !entry.file_type().is_file() || path.extension().is_none_or(|ext| ext != "md") {
                continue;
            }
            if let Some(index) = pending.iter().position(|referrer| referrer.path == path) {
                let referrer = pending.remove(index);
                files.push(referrer);
            } else if !referrers.iter().any(|referrer| referrer == path) {
                // Not a referrer. One that is but is not pending was listed in
                // `skipped`, and is passed over unread.
                let (snapshot, not_text) = self.snapshot_of(path)?;
                if let Some(err) = not_text {
                    return Err(PrimitiveError::Io {
                        path: path.to_path_buf(),
                        source: std::io::Error::new(std::io::ErrorKind::InvalidData, err),
                    });
                }
                files.push(PendingFile {
                    path: path.to_path_buf(),
                    snapshot,
                    passes: Passes::Links,
                    prefixes: &[],
                });
            }
        }
        Ok(files)
    }

    /// Read every referrer, classifying each, before anything is written;
    /// return the ones read, in the order the check reads them — one under
    /// the spec root (`system.md`) to take both passes, the rest the token
    /// pass. See the module doc for the classes.
    ///
    /// The outside-project test is [`super::validate_contained`], the
    /// containment rule the primitives apply to a project-relative path they
    /// open, rather than a narrow check of its own: it resolves the project
    /// root and every link on the path (`resolve_symlinks`, so macOS's
    /// `/tmp` and `/private/tmp` compare alike) and compares them by
    /// component. What else it enforces by construction is vacuous here — its
    /// traversal screen (the referrer names are fixed), its refusal of a link
    /// that cannot be resolved (`symlink_metadata` has already reached the
    /// file through every one), and its judgment of a final-component link
    /// (one is skipped above before it runs). `host_config::check_destination`
    /// does not fit: it judges whether a destination is a host's
    /// configuration, and its module doc says a destination that resolves
    /// outside the project is not judged there.
    fn read_referrers(
        &mut self,
        referrers: &[String],
        specs_dir: &Path,
    ) -> Result<Vec<PendingFile>> {
        let mut pending = Vec::new();
        for shown in referrers {
            let path = self.repo.join(shown);
            // `symlink_metadata` judges the final component as given, which is
            // where the atomic write lands, and follows every directory link
            // before it. A missing directory on the path (`.githooks` absent,
            // or a file) is as absent as a missing file.
            let meta = match std::fs::symlink_metadata(&path) {
                Ok(meta) => meta,
                Err(err)
                    if matches!(
                        err.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                    ) =>
                {
                    continue;
                }
                Err(source) => return Err(PrimitiveError::Io { path, source }),
            };
            if meta.file_type().is_symlink() {
                self.skip(shown, SKIP_LINK);
                continue;
            }
            match super::validate_contained(self.repo, shown) {
                Ok(()) => {}
                Err(PrimitiveError::InvalidPath { .. }) => {
                    self.skip(shown, SKIP_OUTSIDE);
                    continue;
                }
                Err(other) => return Err(other),
            }
            // Refused before it is opened: a FIFO would block the read.
            if !meta.is_file() {
                return Err(PrimitiveError::Io {
                    path,
                    source: std::io::Error::other("exists but is not a regular file"),
                });
            }
            let (snapshot, not_text) = self.snapshot_of(&path)?;
            if not_text.is_some() {
                self.skip(shown, check_orphaned_references::UNREADABLE_AS_TEXT);
                continue;
            }
            // Under the spec root (`system.md`), the walk rewrites it, with
            // its body links as well as its path tokens.
            let passes = if path.starts_with(specs_dir) {
                Passes::Both
            } else {
                Passes::Tokens
            };
            pending.push(PendingFile {
                path,
                snapshot,
                passes,
                prefixes: check_orphaned_references::root_prefixes(shown),
            });
        }
        Ok(pending)
    }

    /// Read `path` for a rewrite: the snapshot its write is guarded against
    /// (`BE-TXN-002`), taken before anything else reads the file, and the
    /// error when it is not UTF-8 text. The caller decides what that means: a
    /// referrer is skipped, a spec-root file stops the run.
    fn snapshot_of(&self, path: &Path) -> Result<(ReadSnapshot, Option<std::str::Utf8Error>)> {
        let snapshot = ReadSnapshot::read(self.repo, &repo_relative(self.repo, path))?;
        let Some(bytes) = snapshot.bytes() else {
            return Err(PrimitiveError::Io {
                path: path.to_path_buf(),
                source: std::io::Error::from(std::io::ErrorKind::NotFound),
            });
        };
        let not_text = std::str::from_utf8(bytes).err();
        Ok((snapshot, not_text))
    }

    fn skip(&mut self, shown: &str, reason: &str) {
        self.skipped.push(ReferrerSkip {
            path: shown.to_string(),
            reason: reason.to_string(),
        });
    }
}

/// Execute the `rewrite-spec-links` primitive: [`compute`], returned inline
/// while it fits `[artifacts] read-size-bytes`, and past it with its five
/// lists in the file it names and only their counts inline
/// (`bounded_lists::place`; spec 080, AC7).
///
/// # Errors
///
/// [`PrimitiveError::InvalidReadSize`] for a malformed `[artifacts]
/// read-size-bytes`, before the sweep writes anything; every error
/// [`compute`] returns; and a list file that cannot be written, which
/// `bounded_lists::place` returns. The rewrite is on disk by then, so a list
/// file that cannot be written fails a run whose edits stand; a re-run
/// re-points nothing and lists the rest.
pub fn run(args: &RewriteSpecLinksArgs, repo: &Path) -> Result<RewriteSpecLinksResult> {
    // The read size bounds the result only once the sweep has written, so a
    // malformed one halts here, with nothing rewritten.
    super::check_artifact_size::resolve_threshold(repo)?;
    bounded(compute(args, repo)?, repo, &args.from)
}

/// [`Swept`] as the result: inline while it fits the read size, and past it
/// the five lists in the file `place` writes.
fn bounded(sweep: Swept, repo: &Path, from: &str) -> Result<RewriteSpecLinksResult> {
    let lists = serde_json::json!({
        "rewritten": sweep.rewritten,
        "refused": sweep.refused,
        "skipped": sweep.skipped,
        "kept-tails": sweep.kept_tails,
        "mentions": sweep.mentions,
    });
    let mut result = RewriteSpecLinksResult {
        rewritten_count: sweep.rewritten.len(),
        rewritten: Some(sweep.rewritten),
        refused_count: sweep.refused.len(),
        refused: Some(sweep.refused),
        examined: sweep.examined,
        skipped_count: sweep.skipped.len(),
        skipped: Some(sweep.skipped),
        kept_tails_count: sweep.kept_tails.len(),
        kept_tails: Some(sweep.kept_tails),
        mentions_count: sweep.mentions.len(),
        mentions: Some(sweep.mentions),
        form: ListsForm::Inline,
        lists_file: None,
    };
    if let Some(file) =
        super::bounded_lists::place(repo, "rewrite-spec-links", from, &result, &lists)?
    {
        result.form = ListsForm::File;
        result.rewritten = None;
        result.refused = None;
        result.skipped = None;
        result.kept_tails = None;
        result.mentions = None;
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// One sweep, whole: what `rewrite-spec-links` returns, before its result is
/// bounded. Each field is [`RewriteSpecLinksResult`]'s of the same name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Swept {
    pub(crate) rewritten: Vec<RewrittenFile>,
    pub(crate) refused: Vec<String>,
    pub(crate) examined: u32,
    pub(crate) skipped: Vec<ReferrerSkip>,
    pub(crate) kept_tails: Vec<KeptTail>,
    pub(crate) mentions: Vec<SourceMention>,
}

/// Re-point every inbound pointer, every list whole.
///
/// # Errors
///
/// Returns [`PrimitiveError::InvalidArgument`] when `from` is empty, or `to`
/// does not parse as a fold target, names no feature directory in visible
/// ASCII with no path separator, or names a scenario that is not a slug, [`PrimitiveError::InvalidPath`] when
/// either is absolute, climbs with `..`, or has a symbolic link on or under
/// its directory that resolves outside the project, and
/// [`PrimitiveError::FeatureNotFound`] when the target holds no `spec.md` —
/// each before anything is written. Returns [`PrimitiveError::Io`] when a
/// referrer, `system.md` included, cannot be examined for a reason other
/// than its absence or its encoding — its metadata or its bytes cannot be
/// read, or it is not a regular file — or a markdown file under the spec
/// root cannot be read as UTF-8 text, or a directory under it cannot be
/// listed, each before anything is written; or when a file cannot be
/// written, part-way through and so after the files before it were written.
/// A file that changed between the sweep's read and its write is not an
/// error: it is left as the other writer made it, named in `refused`, and
/// the sweep goes on to the next file (`BE-TXN-002`, `BE-TXN-004`).
/// A referrer that is not UTF-8 text is not an error: it is listed in
/// `skipped`, as a referrer resolving outside the project is, and as a
/// symbolic link is, whether a referrer or one below the spec root named
/// `*.md` or to a directory; a spec root that is itself a link is followed.
pub(crate) fn compute(args: &RewriteSpecLinksArgs, repo: &Path) -> Result<Swept> {
    plan(args, repo)?.write()
}

/// A sweep whose every file is read, the files to write held with the reads
/// their writes are guarded against (`BE-TXN-002`). Between [`plan`] and
/// [`Planned::write`] is the window the guard covers, which a test changes a
/// file in.
struct Planned<'a> {
    sweep: Sweep<'a>,
    /// The files to rewrite, in the order they are written: those under the
    /// spec root in path order, then the referrers outside it.
    files: Vec<PendingFile>,
}

impl Planned<'_> {
    /// Rewrite each file, then report. A file that changed since it was read is
    /// named in `refused` and the rest are still written ([`Sweep::rewrite`]).
    ///
    /// # Errors
    ///
    /// [`PrimitiveError::Io`] for a write that fails, part-way through and so
    /// after the files before it were written; the errors [`compute`] lists.
    fn write(mut self) -> Result<Swept> {
        for file in &self.files {
            self.sweep.rewrite(file)?;
        }
        let sweep = self.sweep;
        Ok(Swept {
            rewritten: sweep.rewritten,
            refused: sweep.refused,
            examined: sweep.examined,
            skipped: sweep.skipped,
            kept_tails: sweep.kept_tails,
            mentions: sweep.mentions,
        })
    }
}

/// Read the whole sweep: every argument checked, every referrer and every
/// markdown file under the spec root read, and nothing written. The errors
/// are [`compute`]'s that come before a write.
fn plan<'a>(args: &'a RewriteSpecLinksArgs, repo: &'a Path) -> Result<Planned<'a>> {
    if args.from.is_empty() {
        return Err(PrimitiveError::InvalidArgument {
            primitive: "rewrite-spec-links".into(),
            argument: "from".into(),
            reason: "must name the retiring or renamed feature directory".into(),
        });
    }
    // `from` is held to the feature-directory membership rule `to`'s feature
    // half is, before anything is read (`BE-INPUT-002`; spec 051, scenario
    // `a-fold-target-is-held-to-the-name-grammar`): it is matched against the
    // first path segment of every link in the corpus, so `.`, `spec.md` or a
    // name with a separator would re-point links that name no feature.
    super::validate_session_feature("rewrite-spec-links", "from", &args.from)?;
    // Both arguments reach a filesystem path below — `from` as a path
    // component to skip, `to` as the directory whose existence is checked —
    // so neither may carry a parent-directory escape (BE-INPUT-004).
    let layout = paths::Paths::load(repo)?;
    super::validate_feature_argument(repo, &layout.specs_root, &args.from)?;
    super::validate_feature_argument(repo, &layout.specs_root, &args.to)?;
    let mut target = FoldTarget::parse(&args.to)?;
    // `to` as one string names a scenario's file for a `{feature}/{slug}`
    // target, so that walk never lists the feature directory: walked on its
    // own, a link in it that leaves the project refuses the call before
    // `spec.md` is probed (`BE-INPUT-004`).
    super::validate_feature_argument(repo, &layout.specs_root, &target.feature)?;
    // Both halves of `to` are written into every referrer, the executable
    // hook and `CLAUDE.md`'s imports among them, so each is held to its
    // grammar rather than only kept from escaping (`BE-INPUT-002`; spec 051,
    // scenario `a-fold-target-is-held-to-the-name-grammar`): the checks
    // `retarget-sessions` applies to the same `{feature}/{scenario}`.
    super::validate_session_feature("rewrite-spec-links", "to", &target.feature)?;
    if let Some(slug) = &target.scenario {
        super::validate_session_scenario("rewrite-spec-links", "to", slug)?;
    }
    let specs_dir = repo.join(&layout.specs_root);
    target.retiring_scenarios = retiring_scenarios(&specs_dir.join(&args.from))?;

    // Refuse before writing anything when the destination does not exist.
    //
    // This primitive re-points pointers across the whole corpus, so a run
    // against a target that is not there leaves every inbound link naming a
    // spec nobody can open — and the rewrite is idempotent in the *wrong*
    // direction for recovery: once re-pointed, nothing names the original
    // any more, so a second run finds nothing to repair.
    //
    // The check belongs here rather than in the calling command.
    // `/{project}:fold` establishes the same fact one step earlier only when
    // the fold reopens the upstream spec, since `invalidate-review` errors on
    // a missing feature and runs only after a reopen (spec 084) — a side
    // effect of a step added for an unrelated reason (spec 051 task 21), not
    // a guarantee. A primitive that re-points links at a
    // destination is the thing that should refuse an absent one, on both
    // paths and however it is called.
    //
    // Same terms `retire-feature` enforces: a directory holding a `spec.md`,
    // not merely a directory — a directory with no spec is not a home
    // content can have landed in. The scenario half of a `{feature}/{slug}`
    // target is deliberately not checked, because the feature's existence is
    // what makes the link resolvable at all and the scenario is written by
    // an earlier step of the same fold.
    if !specs_dir.join(&target.feature).join("spec.md").is_file() {
        return Err(PrimitiveError::FeatureNotFound {
            root: layout.specs_root.clone(),
            feature: target.feature.clone(),
        });
    }

    // The files `check-orphaned-references` reads, from its own list: a
    // reference this leaves behind in one of them is a finding that check
    // reports the moment the directory is retired (AC22).
    let referrers = check_orphaned_references::referrers(&layout);
    let referrer_paths: Vec<PathBuf> = referrers
        .iter()
        .map(|referrer| repo.join(referrer))
        .collect();
    let mut sweep = Sweep {
        repo,
        from: &args.from,
        target,
        root: check_orphaned_references::spec_root_prefix(&layout),
        specs_dir: specs_dir.clone(),
        rewritten: Vec::new(),
        refused: Vec::new(),
        examined: 0,
        skipped: Vec::new(),
        kept_tails: Vec::new(),
        mentions: Vec::new(),
    };

    // Every referrer, then every markdown file under the spec root, is read
    // before anything is written, so a file that stops the run stops it with
    // the tree untouched. The spec-root read takes `system.md` out of
    // `pending` where it meets it. The spec root's files are rewritten in
    // path order, and what is left — the referrers outside the spec root, and
    // `system.md` only where the walk could not list the directory holding it
    // — after them, each with its own passes, in the order the check reads
    // them. A write that fails part-way leaves the files before it rewritten
    // and returns no `kept-tails`, and a re-run cannot report those files'
    // kept tails either, since nothing in them names `from` any more.
    let mut pending = sweep.read_referrers(&referrers, &specs_dir)?;
    let mut files = sweep.read_spec_root(&specs_dir, &referrer_paths, &mut pending)?;
    files.append(&mut pending);
    Ok(Planned { sweep, files })
}

/// `path` relative to the repo root, with forward slashes.
fn repo_relative(repo: &Path, path: &Path) -> String {
    path.strip_prefix(repo)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// One file's content with its pointers re-pointed.
struct FileRewrite {
    text: String,
    /// Pointers moved.
    count: u32,
    /// `(line, reference)` for each moved reference whose kept tail names a
    /// file the fold did not write ([`names_a_file_the_fold_did_not_write`])
    /// or a scenario the retiring directory does not hold
    /// ([`FoldTarget::does_not_hold_scenario`]), the line 1-based.
    kept_tails: Vec<(u32, String)>,
}

/// One re-pointed reference.
struct Moved {
    /// The reference as rewritten.
    text: String,
    /// Whether the kept tail names a file the fold did not write, on a
    /// feature-only target, or, on either target, a scenario the retiring
    /// directory does not hold.
    kept_tail: bool,
}

/// Rewrite one file's pointers.
///
/// The link pass walks the frontmatter block separately from the body: only
/// `folds-into` moves there, so `dependencies:` and `references:` are left
/// untouched for the generators that own them. The token pass reads every
/// line, frontmatter included, because `check-orphaned-references` does.
/// `in_target` is the file's depth inside the fold target's directory, when
/// it sits there ([`depth_in_target`]), so its links stay local to it.
fn rewrite_content(
    content: &str,
    from: &str,
    target: &FoldTarget,
    root: &str,
    passes: Passes,
    prefixes: &[&str],
    in_target: Option<usize>,
) -> FileRewrite {
    // The file's own ending, not a bare `\n`. `lines()` strips a trailing
    // `\r`, so re-joining with `\n` would convert a CRLF checkout's file to
    // LF as a side effect of re-pointing one link.
    let ending = crate::primitives::line_ending_of(content);
    let mut out = String::with_capacity(content.len());
    let mut count = 0;
    let mut kept_tails = Vec::new();
    // A trailing newline is not a line, and `lines()` drops it; re-add it
    // only if the input had one, so a file's final byte is preserved.
    let ends_with_newline = content.ends_with('\n');

    let mut in_frontmatter = false;
    for (index, line) in content.lines().enumerate() {
        let mut current = line.to_string();
        let mut kept = Vec::new();
        if passes.links() {
            let is_fence = spec_links::is_frontmatter_fence(line);
            if index == 0 && is_fence {
                in_frontmatter = true;
            } else if in_frontmatter && is_fence {
                in_frontmatter = false;
            } else {
                let (rewritten, moved) = if in_frontmatter {
                    rewrite_folds_into(line, from, &target.feature)
                } else {
                    rewrite_body_line(line, from, target, in_target, &mut kept)
                };
                count += moved;
                current = rewritten;
            }
        }
        if passes.tokens() {
            let (rewritten, moved) =
                rewrite_path_tokens(&current, from, target, root, prefixes, &mut kept);
            count += moved;
            current = rewritten;
        }
        let line_number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        kept_tails.extend(kept.into_iter().map(|reference| (line_number, reference)));
        push_line(&mut out, &current, ending);
    }

    if !ends_with_newline && out.len() >= ending.len() {
        // Drop the ending this loop added past the final line — the whole
        // ending, not one byte, or a CRLF file is left with a stray `\r`.
        out.truncate(out.len() - ending.len());
    }
    FileRewrite {
        text: out,
        count,
        kept_tails,
    }
}

/// Append `line` and a newline.
fn push_line(out: &mut String, line: &str, ending: &str) {
    out.push_str(line);
    out.push_str(ending);
}

/// Re-point a `folds-into:` line naming `from`, leaving every other
/// frontmatter key — `dependencies:` and `references:` included — alone.
///
/// A fold target is always a feature, never a scenario: `validate-frontmatter`
/// requires the sequential `NNN-slug` form, which is what forbids chaining one
/// staged spec into another. So the scenario half of the target is dropped
/// here even when the body links collapse onto it.
fn rewrite_folds_into(line: &str, from: &str, to_feature: &str) -> (String, u32) {
    let Some(value) = line.strip_prefix("folds-into:") else {
        return (line.to_string(), 0);
    };
    // Tolerate quoting and surrounding whitespace, since a hand-edited
    // frontmatter may carry either.
    let bare = value.trim().trim_matches(['"', '\'']);
    if bare != from {
        return (line.to_string(), 0);
    }
    (format!("folds-into: {to_feature}"), 1)
}

/// Re-point every markdown link on one body line whose target names `from`
/// as a whole path segment, pushing each kept-tail reference onto `kept`.
///
/// A line that is a reference-style definition ([`rewrite_definition`]) is
/// the whole line: it holds no inline link after the definition.
fn rewrite_body_line(
    line: &str,
    from: &str,
    target: &FoldTarget,
    in_target: Option<usize>,
    kept: &mut Vec<String>,
) -> (String, u32) {
    if let Some(done) = rewrite_definition(line, from, target, in_target, kept) {
        return done;
    }
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    let mut count = 0;

    while let Some(pos) = rest.find("](") {
        let (head, tail) = rest.split_at(pos + 2);
        out.push_str(head);
        // A link with no closing paren is not a link; emit the remainder as
        // written rather than scanning to end of line for one.
        let Some(close) = tail.find(')') else {
            rest = tail;
            break;
        };
        let (target_text, after) = tail.split_at(close);
        let (before, destination, title) = split_destination(target_text);
        match rewrite_link_target(destination, from, target, in_target) {
            Some(moved) => {
                out.push_str(before);
                out.push_str(&moved.text);
                out.push_str(title);
                if moved.kept_tail {
                    kept.push(moved.text);
                }
                count += 1;
            }
            None => out.push_str(target_text),
        }
        rest = after;
    }
    out.push_str(rest);
    (out, count)
}

/// A link reference definition (`[label]: destination "title"`) whose
/// destination names `from`, re-pointed as an inline link is, or `None` when
/// the line is not one or names something else. At most three spaces of
/// indent, and a label that is not empty and does not open with `^`: a
/// footnote definition is prose, not a link.
fn rewrite_definition(
    line: &str,
    from: &str,
    target: &FoldTarget,
    in_target: Option<usize>,
    kept: &mut Vec<String>,
) -> Option<(String, u32)> {
    let body = line.trim_start_matches(' ');
    if line.len() - body.len() > 3 {
        return None;
    }
    let label_and_rest = body.strip_prefix('[')?;
    let close = label_and_rest.find(']')?;
    let label = &label_and_rest[..close];
    if label.trim().is_empty() || label.starts_with('^') {
        return None;
    }
    let after = label_and_rest[close + 1..].strip_prefix(':')?;
    let (lead, destination, trail) = split_destination(after);
    let moved = rewrite_link_target(destination, from, target, in_target)?;
    let colon_end = line.len() - after.len();
    let text = format!("{}{lead}{}{trail}", &line[..colon_end], moved.text);
    if moved.kept_tail {
        kept.push(moved.text);
    }
    Some((text, 1))
}

/// A link target split into what precedes the destination (whitespace and an
/// opening `<`), the destination, and what follows it (a `>` and a title).
/// The title is never re-pointed and is no part of a kept-tail reference.
fn split_destination(text: &str) -> (&str, &str, &str) {
    let start = text.len() - text.trim_start().len();
    let rest = &text[start..];
    if let Some(inner) = rest.strip_prefix('<')
        && let Some(end) = inner.find('>')
    {
        return (&text[..=start], &inner[..end], &inner[end..]);
    }
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    (&text[..start], &rest[..end], &rest[end..])
}

/// Re-point every path token on one referrer line that names `from` as its
/// first segment past the spec root.
///
/// The tokens are the ones `check-orphaned-references` finds, by its own
/// scanner given the spec root as the only managed root and the referrer's
/// own `prefixes`, so this rewrites exactly what that check would report once
/// the directory is gone — the same reference written as a link, a code
/// span, prose or a shell argument, bare or behind a prefix naming the
/// project root. A span starts at the root, so a prefix is kept as written.
/// Each kept-tail reference is pushed onto `kept`.
fn rewrite_path_tokens(
    line: &str,
    from: &str,
    target: &FoldTarget,
    root: &str,
    prefixes: &[&str],
    kept: &mut Vec<String>,
) -> (String, u32) {
    let roots = [root.to_string()];
    let mut out = String::with_capacity(line.len());
    let mut copied = 0;
    let mut count = 0;
    for span in check_orphaned_references::managed_path_spans(line, &roots, prefixes) {
        // A span that starts inside the text the previous rewrite consumed.
        // A heading anchor's characters include none of `/`, so in
        // `spec.md#specs/{from}/plan.md` the first token takes `#specs`
        // along and ends inside the second, and splicing the second would
        // slice backwards. It is left as written. On a rename the kept
        // fragment restores the `specs` it took, so the token still names the
        // retiring directory; on a scenario target the fragment is dropped
        // when the first token collapses onto the routed scenario, joining the
        // rest to that scenario's path, which names no file, and kept when the
        // first token names a carried scenario, which restores the `specs` as
        // on a rename. Either way `check-orphaned-references` reports it once
        // the directory is gone.
        if span.start < copied {
            continue;
        }
        // `#` is not a path character, so a link's fragment sits just past
        // the token. It is taken along so that a fold into a scenario drops
        // it, as it drops a body link's.
        let end = span.end + fragment_len(&line[span.end..]);
        let Some(moved) = rewrite_root_token(&line[span.start..end], from, target) else {
            continue;
        };
        out.push_str(&line[copied..span.start]);
        out.push_str(&moved.text);
        if moved.kept_tail {
            kept.push(moved.text);
        }
        copied = end;
        count += 1;
    }
    out.push_str(&line[copied..]);
    (out, count)
}

/// The byte length of a `#fragment` opening `rest`, or zero when there is
/// none. A heading anchor is letters, digits, `-` and `_`; anything after it
/// is prose.
fn fragment_len(rest: &str) -> usize {
    let Some(anchor) = rest.strip_prefix('#') else {
        return 0;
    };
    1 + anchor
        .chars()
        .take_while(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
        .map(char::len_utf8)
        .sum::<usize>()
}

/// The rewritten form of one token that starts with the spec root, or `None`
/// when its first segment past the root is not `from`.
///
/// Anchored at that segment rather than searched for: `specs/050-a/x/{from}`
/// names something inside another spec, not the retiring directory.
fn rewrite_root_token(token: &str, from: &str, target: &FoldTarget) -> Option<Moved> {
    let (path, fragment) = split_fragment(token);
    let segments: Vec<&str> = path.split('/').collect();
    // `segments[0]` is the spec root itself: the scanner returns no token
    // that does not start with it, and the root is one segment, since
    // `validate_specs_root` refuses a nested one.
    (segments.get(1) == Some(&from)).then(|| rebuild(&segments, 1, fragment, target))
}

/// The rewritten form of one link target, or `None` when it does not name
/// `from`.
///
/// Matching is by **whole path segment**, so `1234.1-widget` never matches
/// inside `1234.1-widget-cache` — a prefix match here would silently re-point
/// a link at a different spec, which is worse than leaving it dangling where
/// the orphan check can see it.
///
/// A link in a file `in_target` directories inside the fold target's
/// directory that climbs to the spec root, one `..` per directory, and then
/// into `from` is written relative to that file: from `{target}/spec.md`,
/// `../{from}/scenarios/x.md` becomes `scenarios/x.md`, not
/// `../{target}/scenarios/x.md`. The second form is a link from a spec to
/// itself, which `derive-dependencies` records as a 1-cycle, so a target
/// that linked the retiring directory turned every consolidation into a
/// commit the pre-commit hook refuses. Any other form is rebuilt as written.
fn rewrite_link_target(
    link: &str,
    from: &str,
    target: &FoldTarget,
    in_target: Option<usize>,
) -> Option<Moved> {
    // A cross-service link names another repository's spec. Its resolution is
    // that repo's business and this rename says nothing about it (spec 030).
    if link.contains("://") {
        return None;
    }
    let (path, fragment) = split_fragment(link);
    let segments: Vec<&str> = path.split('/').collect();
    let index = segments.iter().position(|segment| *segment == from)?;
    let mut moved = rebuild(&segments, index, fragment, target);
    if let Some(depth) = in_target
        && index == depth + 1
        && segments[..index].iter().all(|segment| *segment == "..")
    {
        moved.text = localize(&moved.text, index, depth);
    }
    Some(moved)
}

/// `text`, a rebuilt link opening with `climb` `..` segments and the fold
/// target's directory, written from a file `depth` directories inside that
/// directory: those segments become `depth` `..` segments. A link naming the
/// target's directory itself from its top level becomes `./`.
fn localize(text: &str, climb: usize, depth: usize) -> String {
    let (path, fragment) = split_fragment(text);
    let tail = path.split('/').skip(climb + 1);
    let mut out = std::iter::repeat_n("..", depth)
        .chain(tail)
        .collect::<Vec<_>>()
        .join("/");
    if out.is_empty() {
        out.push_str("./");
    }
    if let Some(fragment) = fragment {
        out.push('#');
        out.push_str(fragment);
    }
    out
}

/// How many directories `path` sits below the fold target's directory — 0
/// for `{target}/spec.md`, 1 for `{target}/scenarios/{slug}.md` — or `None`
/// when it is not inside it.
fn depth_in_target(specs_dir: &Path, path: &Path, feature: &str) -> Option<usize> {
    let mut components = path.strip_prefix(specs_dir).ok()?.components();
    (components.next()?.as_os_str() == feature).then(|| components.count().saturating_sub(1))
}

/// The 1-based number of each line of `text` that still names `from` as a
/// whole token ([`names_token`]): by its directory name, or by the number a
/// reader cites it by — the `NNN` of a sequential directory, the
/// `{identifier}.{n}` of a branch-scoped one. A re-pointed link whose label
/// named `from` is one such line, and so is prose, a code span, or a
/// `cross-spec-impact:` entry. The frontmatter's `dependencies:` and
/// `references:` entries are passed over: they are derived from the body
/// links, and the pre-commit hook regenerates them from the rewritten ones.
fn lines_naming(text: &str, from: &str) -> Vec<u32> {
    let number = match super::parse_feature_dir(from) {
        Some(super::FeatureForm::Sequential { .. }) => {
            from.split_once('-').map(|(n, _)| n.to_string())
        }
        Some(super::FeatureForm::BranchScoped { identifier, n }) => {
            Some(format!("{identifier}.{n}"))
        }
        None => None,
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut in_frontmatter = false;
    let mut derived_key = false;
    for (index, line) in lines.iter().enumerate() {
        let is_fence = spec_links::is_frontmatter_fence(line);
        if index == 0 && is_fence {
            in_frontmatter = true;
            continue;
        }
        if in_frontmatter && is_fence {
            in_frontmatter = false;
            continue;
        }
        if in_frontmatter {
            if !spec_links::continues_key(&lines, index) {
                derived_key = line.starts_with("dependencies:") || line.starts_with("references:");
            }
            if derived_key {
                continue;
            }
        }
        if names_token(line, from) || number.as_deref().is_some_and(|n| names_token(line, n)) {
            out.push(u32::try_from(index + 1).unwrap_or(u32::MAX));
        }
    }
    out
}

/// Whether `line` holds `token` with nothing on either side that would make
/// it part of a longer name: no letter, digit or `_` either side, no `-`
/// either side (`050-alpha-cache` is another spec, `BE-ERR-001` a rule), and
/// no `.` before it (`0.050`).
fn names_token(line: &str, token: &str) -> bool {
    let joins = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-');
    line.match_indices(token).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + token.len()..].chars().next();
        before.is_none_or(|c| !joins(c) && c != '.') && after.is_none_or(|c| !joins(c))
    })
}

/// A link or token split at its first `#` into the path and the fragment.
fn split_fragment(link: &str) -> (&str, Option<&str>) {
    match link.split_once('#') {
        Some((path, fragment)) => (path, Some(fragment)),
        None => (link, None),
    }
}

/// `segments` re-pointed at the fold target, the one at `index` being the
/// retiring directory.
fn rebuild(segments: &[&str], index: usize, fragment: Option<&str>, target: &FoldTarget) -> Moved {
    let mut rebuilt: Vec<String> = segments[..index]
        .iter()
        .map(|segment| (*segment).to_string())
        .collect();
    rebuilt.push(target.feature.clone());
    let tail = &segments[index + 1..];

    match &target.scenario {
        // A fold into a scenario, and a tail naming no scenario of the
        // retiring directory: that file did not survive individually — its
        // content landed in the routed scenario — so the tail names nothing
        // and is replaced rather than carried. Any fragment goes with it,
        // because it named a heading in a file that no longer exists;
        // keeping it would produce a link that resolves to a file and lands
        // nowhere in it.
        Some(slug) if !names_a_scenario(tail) => {
            rebuilt.push("scenarios".to_string());
            rebuilt.push(format!("{slug}.md"));
            Moved {
                text: rebuilt.join("/"),
                kept_tail: false,
            }
        }
        // Otherwise the tail is kept, and any fragment naming a heading
        // inside it.
        //
        // On a scenario target the tail names a scenario. One the retiring
        // directory holds crosses over under its own slug on either route
        // (`/{project}:fold` step 7, which stops the fold when that slug is
        // already taken by a file the fold did not write), so it lands on the
        // carried scenario and is not a kept tail.
        //
        // On a feature-only target the directory's files map across one for
        // one on a rename; a body-edit fold writes only some of them and a
        // consolidation none, so a kept tail naming a file the target was not
        // given is flagged for `kept-tails`
        // (`names_a_file_the_fold_did_not_write`).
        //
        // On either target, a scenario tail the retiring directory does not
        // hold is flagged too: no fold carried that scenario, so the
        // reference lands on whatever the target holds under the name.
        _ => {
            rebuilt.extend(tail.iter().map(|s| (*s).to_string()));
            let mut out = rebuilt.join("/");
            if let Some(fragment) = fragment {
                out.push('#');
                out.push_str(fragment);
            }
            Moved {
                text: out,
                kept_tail: names_a_file_the_fold_did_not_write(tail)
                    || target.does_not_hold_scenario(tail),
            }
        }
    }
}

impl FoldTarget {
    /// Whether `tail` names a scenario the retiring directory, read before
    /// the run wrote anything, does not hold. Unknown when the directory was
    /// already gone, and then never flagged.
    fn does_not_hold_scenario(&self, tail: &[&str]) -> bool {
        match (tail, &self.retiring_scenarios) {
            (["scenarios", name, ..], Some(held)) if !name.is_empty() => !held.contains(*name),
            _ => false,
        }
    }
}

/// The file names under `dir/scenarios/`, or `None` when `dir` does not
/// exist. A `dir` with no `scenarios/` holds none.
///
/// # Errors
///
/// [`PrimitiveError::Io`] when `dir/scenarios/` exists and cannot be listed.
fn retiring_scenarios(dir: &Path) -> Result<Option<BTreeSet<String>>> {
    if !dir.is_dir() {
        return Ok(None);
    }
    let scenarios = dir.join("scenarios");
    let entries = match std::fs::read_dir(&scenarios) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Some(BTreeSet::new()));
        }
        Err(source) => {
            return Err(PrimitiveError::Io {
                path: scenarios,
                source,
            });
        }
    };
    let mut held = BTreeSet::new();
    for entry in entries {
        let entry = entry.map_err(|source| PrimitiveError::Io {
            path: scenarios.clone(),
            source,
        })?;
        held.insert(entry.file_name().to_string_lossy().into_owned());
    }
    Ok(Some(held))
}

/// Whether `tail`, the segments after the retiring directory, names one of
/// its scenarios: `scenarios/{name}` with a name. A reference to the
/// `scenarios` directory itself names none.
fn names_a_scenario(tail: &[&str]) -> bool {
    matches!(tail, ["scenarios", name, ..] if !name.is_empty())
}

/// Whether `tail`, the segments a feature-only target keeps after the
/// retiring directory, names a file the fold did not write in the target.
///
/// None does when it is empty — the directory itself — or `spec.md`, where a
/// body-edit fold writes, or under `scenarios/`, since the fold carries each
/// scenario across under its own slug (`/{project}:fold` step 7). Any other
/// file is the upstream spec's own of that name, so a reference to it
/// resolves to content the fold never wrote, and nothing else reports it:
/// `check-orphaned-references` tests existence only.
fn names_a_file_the_fold_did_not_write(tail: &[&str]) -> bool {
    !matches!(tail, [] | ["" | "spec.md"] | ["scenarios", ..])
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{SKIP_LINK, SKIP_OUTSIDE, Swept, bounded, compute, plan};
    use crate::primitives::{PrimitiveError, Result};
    use crate::schema::primitives::{ReferrerSkip, RewriteSpecLinksArgs};
    use std::fs;
    use std::path::Path;

    /// The tests read the whole sweep: [`super::compute`], which
    /// [`super::run`] bounds.
    fn run(args: &RewriteSpecLinksArgs, repo: &Path) -> Result<Swept> {
        compute(args, repo)
    }

    fn args(from: &str, to: &str) -> RewriteSpecLinksArgs {
        RewriteSpecLinksArgs {
            from: from.into(),
            to: to.into(),
        }
    }

    fn write(repo: &Path, rel: &str, content: &str) {
        let path = repo.join("specs").join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn read(repo: &Path, rel: &str) -> String {
        fs::read_to_string(repo.join("specs").join(rel)).unwrap()
    }

    /// Give the fold target a `spec.md`. The primitive refuses to re-point
    /// links at a destination that is not a home, so a fixture that omits
    /// this is exercising a state the fold cannot reach.
    fn seed_target(repo: &Path, feature: &str) {
        write(
            repo,
            &format!("{feature}/spec.md"),
            "---\nstatus: done\ndependencies: []\n---\n\n# target\n",
        );
    }

    /// A malformed read size halts the sweep before it rewrites anything,
    /// since the result is bounded only once the edits are on disk.
    #[test]
    fn a_malformed_read_size_halts_the_sweep_before_any_write() {
        let tmp = tempfile::tempdir().unwrap();
        let beta =
            "---\nstatus: done\ndependencies: []\n---\n\nSee [staged](../1234.1-staged/spec.md).\n";
        write(tmp.path(), "060-beta/spec.md", beta);
        write(
            tmp.path(),
            "1234.1-staged/spec.md",
            "---\nstatus: in-progress\ndependencies: []\nfolds-into: 050-alpha\n---\n\n# staged\n",
        );
        seed_target(tmp.path(), "050-alpha");
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 0\n",
        )
        .unwrap();
        let err = super::run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap_err();
        assert!(
            matches!(err, PrimitiveError::InvalidReadSize { .. }),
            "{err:?}"
        );
        assert_eq!(
            read(tmp.path(), "060-beta/spec.md"),
            beta,
            "nothing rewritten"
        );
    }

    const BETA: &str =
        "---\nstatus: done\ndependencies: []\n---\n\nSee [s](../1234.1-staged/spec.md).\n";
    const GAMMA: &str =
        "---\nstatus: done\ndependencies: []\n---\n\nSee [g](../1234.1-staged/spec.md).\n";

    fn seed_two_referrers(repo: &Path) {
        seed_target(repo, "050-alpha");
        write(repo, "060-beta/spec.md", BETA);
        write(repo, "070-gamma/spec.md", GAMMA);
        write_root(repo, "CLAUDE.md", "@specs/1234.1-staged/spec.md\n");
    }

    /// A file another writer changed after the sweep read it is kept as they
    /// left it and named in `refused`; the files the sweep did not lose a race
    /// on are still rewritten, and the result says which is which
    /// (`BE-TXN-002`, `BE-TXN-004`).
    #[test]
    fn a_file_changed_after_the_sweep_read_it_is_refused_and_the_others_are_written() {
        let tmp = tempfile::tempdir().unwrap();
        seed_two_referrers(tmp.path());
        let sweep_args = args("1234.1-staged", "050-alpha");
        let planned = plan(&sweep_args, tmp.path()).unwrap();
        let theirs = format!("{BETA}\nA line the other writer added about 1234.1-staged.\n");
        write(tmp.path(), "060-beta/spec.md", &theirs);

        let swept = planned.write().unwrap();

        assert_eq!(swept.refused, ["specs/060-beta/spec.md"]);
        assert_eq!(read(tmp.path(), "060-beta/spec.md"), theirs);
        assert_eq!(
            rewritten_paths(&swept),
            ["specs/070-gamma/spec.md", "CLAUDE.md"]
        );
        assert!(read(tmp.path(), "070-gamma/spec.md").contains("../050-alpha/spec.md"));
        assert_eq!(
            read_root(tmp.path(), "CLAUDE.md"),
            "@specs/050-alpha/spec.md\n"
        );
        // The refused file still names the directory, so it is among the
        // mentions, and the sweep counted it examined.
        assert!(
            swept
                .mentions
                .iter()
                .any(|mention| mention.path == "specs/060-beta/spec.md"),
            "{:?}",
            swept.mentions
        );
        assert_eq!(swept.examined, 4);
    }

    /// The re-run a refusal asks for reads the file as it now is and
    /// re-points it, so the sweep converges.
    #[test]
    fn running_the_sweep_again_after_a_refusal_rewrites_the_refused_file() {
        let tmp = tempfile::tempdir().unwrap();
        seed_two_referrers(tmp.path());
        let sweep_args = args("1234.1-staged", "050-alpha");
        let planned = plan(&sweep_args, tmp.path()).unwrap();
        let theirs = format!("{BETA}\nAdded meanwhile.\n");
        write(tmp.path(), "060-beta/spec.md", &theirs);
        assert_eq!(planned.write().unwrap().refused.len(), 1);

        let second = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert!(second.refused.is_empty(), "{:?}", second.refused);
        assert_eq!(rewritten_paths(&second), ["specs/060-beta/spec.md"]);
        let beta = read(tmp.path(), "060-beta/spec.md");
        assert!(beta.contains("../050-alpha/spec.md") && beta.contains("Added meanwhile."));
    }

    /// The same sweep with nothing changing in between refuses nothing.
    #[test]
    fn a_sweep_over_unchanged_files_refuses_none() {
        let tmp = tempfile::tempdir().unwrap();
        seed_two_referrers(tmp.path());
        let swept = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();
        assert!(swept.refused.is_empty(), "{:?}", swept.refused);
        assert_eq!(swept.rewritten.len(), 3);
    }

    /// A referrer outside the spec root is guarded as the ones under it are.
    #[test]
    fn a_referrer_outside_the_spec_root_changed_after_it_was_read_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        seed_two_referrers(tmp.path());
        let sweep_args = args("1234.1-staged", "050-alpha");
        let planned = plan(&sweep_args, tmp.path()).unwrap();
        let theirs = "@specs/1234.1-staged/spec.md\nAn import added meanwhile.\n";
        write_root(tmp.path(), "CLAUDE.md", theirs);

        let swept = planned.write().unwrap();

        assert_eq!(swept.refused, ["CLAUDE.md"]);
        assert_eq!(read_root(tmp.path(), "CLAUDE.md"), theirs);
        assert_eq!(swept.rewritten.len(), 2);
    }

    /// The refused files reach the result beside the rewritten ones, inline
    /// and with their count.
    #[test]
    fn the_result_names_each_refused_file_beside_the_rewritten_ones() {
        let tmp = tempfile::tempdir().unwrap();
        seed_two_referrers(tmp.path());
        let sweep_args = args("1234.1-staged", "050-alpha");
        let planned = plan(&sweep_args, tmp.path()).unwrap();
        write(
            tmp.path(),
            "070-gamma/spec.md",
            &format!("{GAMMA}\nMore.\n"),
        );

        let result = bounded(planned.write().unwrap(), tmp.path(), "1234.1-staged").unwrap();

        assert_eq!(result.refused_count, 1);
        assert_eq!(
            result.refused.as_deref(),
            Some(&["specs/070-gamma/spec.md".to_string()][..])
        );
        assert_eq!(result.rewritten_count, 2);
    }

    /// Past the read size the refused files move to the lists file with the
    /// others, their count staying inline.
    #[test]
    fn past_the_read_size_the_refused_files_move_to_the_lists_file() {
        let tmp = tempfile::tempdir().unwrap();
        seed_two_referrers(tmp.path());
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 100\n",
        )
        .unwrap();
        let sweep_args = args("1234.1-staged", "050-alpha");
        let planned = plan(&sweep_args, tmp.path()).unwrap();
        write(
            tmp.path(),
            "070-gamma/spec.md",
            &format!("{GAMMA}\nMore.\n"),
        );

        let result = bounded(planned.write().unwrap(), tmp.path(), "1234.1-staged").unwrap();

        assert_eq!(result.form, crate::schema::primitives::ListsForm::File);
        assert!(result.refused.is_none());
        assert_eq!(result.refused_count, 1);
        let lists = fs::read_to_string(tmp.path().join(result.lists_file.unwrap())).unwrap();
        let lists: serde_json::Value = serde_json::from_str(&lists).unwrap();
        assert_eq!(
            lists["refused"],
            serde_json::json!(["specs/070-gamma/spec.md"])
        );
    }

    #[test]
    fn sibling_links_are_re_pointed_at_the_fold_target() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n\
             See [staged](../1234.1-staged/spec.md) and [its plan](../1234.1-staged/plan.md).\n",
        );
        write(
            tmp.path(),
            "1234.1-staged/spec.md",
            "---\nstatus: in-progress\ndependencies: []\nfolds-into: 050-alpha\n---\n\n# staged\n",
        );
        seed_target(tmp.path(), "050-alpha");

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(result.rewritten.len(), 1);
        assert_eq!(result.rewritten[0].path, "specs/060-beta/spec.md");
        assert_eq!(result.rewritten[0].count, 2);
        // The retiring directory's own files are not examined: they leave
        // with it, so counting them would overstate the repair.
        assert_eq!(result.examined, 2);

        let beta = read(tmp.path(), "060-beta/spec.md");
        assert!(beta.contains("[staged](../050-alpha/spec.md)"), "{beta}");
        assert!(beta.contains("[its plan](../050-alpha/plan.md)"), "{beta}");
    }

    /// A scenario sits one level deeper, so its sibling links carry `../../`.
    /// Matching by path segment rather than by a fixed prefix is what makes
    /// that work without a second rule.
    #[test]
    fn a_link_from_a_scenario_is_re_pointed_at_its_own_depth() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "060-beta/scenarios/eviction.md",
            "---\nsection: Cache\n---\n\nPer [staged](../../1234.1-staged/spec.md).\n",
        );
        seed_target(tmp.path(), "050-alpha");

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(result.rewritten[0].count, 1);
        let scenario = read(tmp.path(), "060-beta/scenarios/eviction.md");
        assert!(
            scenario.contains("[staged](../../050-alpha/spec.md)"),
            "{scenario}"
        );
    }

    /// A target that routes the content into a scenario: a link to the
    /// spec or to any other file of the retiring directory collapses onto the
    /// routed scenario, because that file does not survive the fold, and so
    /// does one to its `scenarios` directory, which names no one scenario. A
    /// link naming a scenario *of* the retiring
    /// directory keeps its tail and fragment, because the fold carries that
    /// scenario across under its own slug on either route.
    #[test]
    fn a_scenario_target_collapses_the_rest_and_keeps_a_carried_scenario() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n\
             See [spec](../1234.1-staged/spec.md), [plan](../1234.1-staged/plan.md#steps), \
             [the scenarios](../1234.1-staged/scenarios/) and \
             [a scenario](../1234.1-staged/scenarios/inner.md#behavior).\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha/eviction"), tmp.path()).unwrap();

        assert_eq!(result.rewritten[0].count, 4);
        let alpha = read(tmp.path(), "060-beta/spec.md");
        assert!(
            alpha.contains("[spec](../050-alpha/scenarios/eviction.md)"),
            "{alpha}"
        );
        // The `scenarios` directory itself names no scenario, so it collapses
        // with the rest.
        assert!(
            alpha.contains("[the scenarios](../050-alpha/scenarios/eviction.md)"),
            "{alpha}"
        );
        // The fragment named a heading in a file that no longer exists, so it
        // goes with the tail rather than resolving to nothing.
        assert!(
            alpha.contains("[plan](../050-alpha/scenarios/eviction.md)"),
            "{alpha}"
        );
        assert!(!alpha.contains("#steps"), "{alpha}");
        assert!(
            alpha.contains("[a scenario](../050-alpha/scenarios/inner.md#behavior)"),
            "{alpha}"
        );
        assert!(result.kept_tails.is_empty(), "{:?}", result.kept_tails);
    }

    /// AC33: the frontmatter pointer moves in the same action as the body
    /// links, not after them.
    #[test]
    fn a_folds_into_naming_the_moved_directory_moves_with_the_links() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "1234.1-other/spec.md",
            "---\nstatus: draft\ndependencies: [050-alpha]\nfolds-into: 050-alpha\n---\n\n# other\n",
        );
        seed_target(tmp.path(), "060-beta");

        let result = run(&args("050-alpha", "060-beta"), tmp.path()).unwrap();

        assert_eq!(result.rewritten[0].count, 1);
        let other = read(tmp.path(), "1234.1-other/spec.md");
        assert!(other.contains("folds-into: 060-beta"), "{other}");
        // The derived index is left to the generators, which regenerate it
        // from body links on the next commit.
        assert!(other.contains("dependencies: [050-alpha]"), "{other}");
    }

    /// A fold target that names a scenario still sends `folds-into` to the
    /// feature: the field requires the sequential feature form, which is what
    /// forbids chaining one staged spec into another.
    #[test]
    fn folds_into_takes_the_feature_even_when_the_target_names_a_scenario() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "1234.1-other/spec.md",
            "---\nstatus: draft\ndependencies: []\nfolds-into: 050-alpha\n---\n\n# other\n",
        );
        seed_target(tmp.path(), "060-beta");

        run(&args("050-alpha", "060-beta/eviction"), tmp.path()).unwrap();

        let other = read(tmp.path(), "1234.1-other/spec.md");
        assert!(other.contains("folds-into: 060-beta"), "{other}");
    }

    /// AC29: the corpus is left untouched when the destination does not
    /// exist. Recovery is not available here — the rewrite is idempotent in
    /// the wrong direction, so once links are re-pointed nothing names the
    /// original and a second run finds nothing to repair.
    #[test]
    fn an_absent_fold_target_refuses_with_the_corpus_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        let before = "---\nstatus: draft\ndependencies: []\n---\n\nSee [staged](../1234.1-staged/spec.md).\n";
        write(tmp.path(), "060-beta/spec.md", before);

        let err = run(&args("1234.1-staged", "050-nowhere"), tmp.path()).unwrap_err();

        assert!(
            matches!(err, PrimitiveError::FeatureNotFound { ref feature, .. } if feature == "050-nowhere"),
            "unexpected error: {err:?}"
        );
        assert_eq!(
            read(tmp.path(), "060-beta/spec.md"),
            before,
            "the inbound link must not have moved"
        );
    }

    /// Same terms `retire-feature` enforces: a directory with no `spec.md` is
    /// not a home content can have landed in, so it does not satisfy the
    /// check merely by existing.
    #[test]
    fn a_target_directory_without_a_spec_is_not_a_home() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: draft\ndependencies: []\n---\n\n[x](../1234.1-staged/spec.md)\n",
        );
        fs::create_dir_all(tmp.path().join("specs/050-alpha")).unwrap();

        let err = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap_err();

        assert!(matches!(err, PrimitiveError::FeatureNotFound { .. }));
    }

    /// Scenario `a-fold-target-is-held-to-the-name-grammar`: both halves of
    /// `to` are written into every referrer, the executable hook included,
    /// so each is held to its grammar (`BE-INPUT-002`). Every target here
    /// holds a `spec.md`, so only the grammar refuses it, and the corpus is
    /// left byte-identical. Killed by M36 (feature) and M37 (scenario) in
    /// `scripts/mutation/rewrite-spec-links.py`.
    #[test]
    fn a_fold_target_outside_the_name_grammar_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let before = "---\nstatus: draft\ndependencies: []\n---\n\n[x](../1234.1-staged/plan.md)\n";
        write(tmp.path(), "060-beta/spec.md", before);
        seed_target(tmp.path(), "050-alpha");
        seed_target(tmp.path(), "templates");
        seed_target(tmp.path(), "1234.2-cache");

        for to in [
            "templates",
            "050-alpha/x y",
            "050-alpha/a/b",
            "050-alpha/x$(id)",
            "050-alpha/Upper",
        ] {
            let err = run(&args("1234.1-staged", to), tmp.path()).unwrap_err();
            assert!(
                matches!(&err, PrimitiveError::InvalidArgument { argument, .. } if argument == "to"),
                "{to:?}: {err:?}"
            );
            assert_eq!(
                read(tmp.path(), "060-beta/spec.md"),
                before,
                "{to:?} moved the link"
            );
        }

        // What a fold names passes: a branch-scoped feature, and a slug.
        run(&args("1234.1-staged", "1234.2-cache"), tmp.path()).unwrap();
        assert!(read(tmp.path(), "060-beta/spec.md").contains("../1234.2-cache/plan.md"));
        run(&args("1234.2-cache", "050-alpha/eviction"), tmp.path()).unwrap();
        assert!(
            read(tmp.path(), "060-beta/spec.md").contains("../050-alpha/scenarios/eviction.md")
        );
    }

    /// A scenario-targeted `to` is checked on its **feature** half — that is
    /// what makes the rewritten link resolvable, and the scenario is written
    /// by an earlier step of the same fold.
    #[test]
    fn a_scenario_target_is_checked_on_its_feature() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: draft\ndependencies: []\n---\n\n[x](../1234.1-staged/spec.md)\n",
        );

        // Feature absent: refused, scenario half notwithstanding.
        let err = run(&args("1234.1-staged", "050-alpha/eviction"), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::FeatureNotFound { .. }));

        // Feature present: accepted, without the scenario file existing yet.
        seed_target(tmp.path(), "050-alpha");
        let result = run(&args("1234.1-staged", "050-alpha/eviction"), tmp.path()).unwrap();
        assert_eq!(result.rewritten.len(), 1);
    }

    /// BE-INPUT-004: neither argument may escape the spec root, since both
    /// reach a filesystem path. `to` is refused by the path screen, and
    /// `from`, held to the feature-directory grammar before any path is
    /// built, as a name that is none.
    #[test]
    fn a_traversing_argument_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");

        let err = run(&args("../../etc", "050-alpha"), tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { argument, .. } if argument == "from"),
            "{err:?}"
        );
        let err = run(&args("1234.1-staged", "../../etc"), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err:?}");
    }

    #[test]
    fn a_corpus_with_no_inbound_pointers_is_examined_and_unchanged() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "050-alpha/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\nNo pointers here.\n",
        );
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\nNor here.\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            result.rewritten,
            [] as [crate::schema::primitives::RewrittenFile; 0]
        );
        // The distinction the count exists for.
        assert_eq!(result.examined, 2);
        assert!(read(tmp.path(), "050-alpha/spec.md").contains("No pointers here."));
    }

    /// A prefix match would silently re-point a link at a different spec,
    /// which is worse than leaving it where the orphan check can see it.
    #[test]
    fn a_directory_sharing_a_prefix_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "050-alpha/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n\
             See [longer](../1234.1-staged-cache/spec.md).\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            result.rewritten,
            [] as [crate::schema::primitives::RewrittenFile; 0]
        );
        assert!(read(tmp.path(), "050-alpha/spec.md").contains("../1234.1-staged-cache/spec.md"));
    }

    /// A cross-service link names another repository's spec; this rename
    /// says nothing about how it resolves there.
    #[test]
    fn a_cross_service_url_is_not_rewritten() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "050-alpha/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n\
             See [api](https://github.com/acme/api/blob/main/specs/1234.1-staged/spec.md).\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            result.rewritten,
            [] as [crate::schema::primitives::RewrittenFile; 0]
        );
        assert!(
            read(tmp.path(), "050-alpha/spec.md")
                .contains("acme/api/blob/main/specs/1234.1-staged")
        );
    }

    #[test]
    fn a_root_relative_link_is_re_pointed_too() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "050-alpha/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n\
             See [staged](specs/1234.1-staged/spec.md).\n",
        );

        run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert!(read(tmp.path(), "050-alpha/spec.md").contains("](specs/050-alpha/spec.md)"));
    }

    #[test]
    fn a_malformed_to_is_refused_before_anything_is_written() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "050-alpha/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n[x](../1234.1-staged/spec.md)\n",
        );

        assert!(run(&args("1234.1-staged", "050-alpha/"), tmp.path()).is_err());
        assert!(read(tmp.path(), "050-alpha/spec.md").contains("../1234.1-staged/spec.md"));
    }

    // -- referrers outside the spec root (spec 051 task 29) -------------------

    /// Write a file at a repo-relative path — a referrer, not a spec file.
    fn write_root(repo: &Path, rel: &str, content: &str) {
        let path = repo.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn read_root(repo: &Path, rel: &str) -> String {
        fs::read_to_string(repo.join(rel)).unwrap()
    }

    fn rewritten_paths(result: &Swept) -> Vec<&str> {
        result.rewritten.iter().map(|f| f.path.as_str()).collect()
    }

    /// AC6 and AC22: every file `check-orphaned-references` reads is
    /// re-pointed, in whichever form it names the retiring directory — an
    /// `@` import, a code span and bare prose, a markdown link, a shell
    /// argument — and `system.md`, which the spec-root walk already reached,
    /// gets its code span rewritten as well as its relative link.
    #[test]
    fn every_referrer_the_orphan_check_reads_is_re_pointed() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write_root(
            tmp.path(),
            "CLAUDE.md",
            "# CLAUDE.md\n\n@specs/1234.1-staged/spec.md\n",
        );
        write_root(
            tmp.path(),
            "AGENTS.md",
            "See `specs/1234.1-staged/plan.md` and specs/1234.1-staged.\n",
        );
        write_root(
            tmp.path(),
            "README.md",
            "Read [the staged spec](specs/1234.1-staged/spec.md).\n",
        );
        write_root(
            tmp.path(),
            ".githooks/pre-commit",
            "#!/usr/bin/env bash\nbash specs/1234.1-staged/check.sh --staged\n",
        );
        write(
            tmp.path(),
            "system.md",
            "# System\n\nSee [staged](1234.1-staged/spec.md) and `specs/1234.1-staged/plan.md`.\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        let rewritten: Vec<(&str, u32)> = result
            .rewritten
            .iter()
            .map(|f| (f.path.as_str(), f.count))
            .collect();
        assert_eq!(
            rewritten,
            vec![
                ("specs/system.md", 2),
                ("CLAUDE.md", 1),
                ("AGENTS.md", 2),
                ("README.md", 1),
                (".githooks/pre-commit", 1),
            ]
        );
        // The two spec-root files plus the four referrers outside it.
        assert_eq!(result.examined, 6);

        assert_eq!(
            read_root(tmp.path(), "CLAUDE.md"),
            "# CLAUDE.md\n\n@specs/050-alpha/spec.md\n"
        );
        assert_eq!(
            read_root(tmp.path(), "AGENTS.md"),
            "See `specs/050-alpha/plan.md` and specs/050-alpha.\n"
        );
        assert_eq!(
            read_root(tmp.path(), "README.md"),
            "Read [the staged spec](specs/050-alpha/spec.md).\n"
        );
        assert_eq!(
            read_root(tmp.path(), ".githooks/pre-commit"),
            "#!/usr/bin/env bash\nbash specs/050-alpha/check.sh --staged\n"
        );
        assert_eq!(
            read(tmp.path(), "system.md"),
            "# System\n\nSee [staged](050-alpha/spec.md) and `specs/050-alpha/plan.md`.\n"
        );
    }

    /// AC22 as the check states it: `check-orphaned-references` reports the
    /// references a retired directory left in every referrer, and after the
    /// rewrite it reports none. The retiring directory is absent, as it is
    /// once `retire-feature` has run, because the check tests existence.
    #[test]
    fn the_orphan_check_reports_clean_where_it_reported_before() {
        use crate::primitives::check_orphaned_references;

        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        for referrer in ["CLAUDE.md", "AGENTS.md", "README.md"] {
            write_root(
                tmp.path(),
                referrer,
                "See `specs/1234.1-staged/spec.md` and [it](specs/1234.1-staged).\n",
            );
        }
        write_root(
            tmp.path(),
            ".githooks/pre-commit",
            "#!/usr/bin/env bash\ngit add specs/1234.1-staged/spec.md\n",
        );
        write(
            tmp.path(),
            "system.md",
            "# System\n\nSee `specs/1234.1-staged/spec.md`.\n",
        );

        let before = check_orphaned_references::compute(tmp.path()).unwrap();
        let mut flagged: Vec<&str> = before
            .findings
            .iter()
            .map(|f| f.referrer.as_str())
            .collect();
        flagged.dedup();
        assert_eq!(
            flagged,
            vec![
                "CLAUDE.md",
                "AGENTS.md",
                "README.md",
                ".githooks/pre-commit",
                "specs/system.md"
            ],
            "the fixture must hold a finding in every referrer: {:?}",
            before.findings
        );

        run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        let after = check_orphaned_references::compute(tmp.path()).unwrap();
        assert!(after.findings.is_empty(), "{:?}", after.findings);
        assert_eq!(after.examined.len(), 5, "{:?}", after.examined);
    }

    /// Whole-segment matching holds outside the spec root too: a directory
    /// whose name merely starts with the retiring one is a different spec,
    /// and so is a directory of that name inside another spec — the match is
    /// anchored at the first segment past the root.
    #[test]
    fn a_referrer_naming_a_directory_sharing_the_prefix_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let line = "Not `specs/1234.1-staged-cache/spec.md`, nor specs/060-beta/1234.1-staged/x.md, \
                    but specs/1234.1-staged/spec.md.\n";
        write_root(tmp.path(), "README.md", line);

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(result.rewritten[0].count, 1, "{:?}", result.rewritten);
        assert_eq!(
            read_root(tmp.path(), "README.md"),
            "Not `specs/1234.1-staged-cache/spec.md`, nor specs/060-beta/1234.1-staged/x.md, \
             but specs/050-alpha/spec.md.\n"
        );
    }

    /// A URL naming another repository's spec is that repository's business,
    /// in a referrer as in a spec body.
    #[test]
    fn a_cross_repository_url_in_a_referrer_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let before =
            "See [api](https://github.com/acme/api/blob/main/specs/1234.1-staged/spec.md).\n";
        write_root(tmp.path(), "README.md", before);

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(rewritten_paths(&result), [] as [&str; 0]);
        assert_eq!(read_root(tmp.path(), "README.md"), before);
    }

    /// A revision-qualified path names a blob at that commit, where the
    /// directory still has its old name; the check does not report it, so
    /// rewriting it would falsify a record. The bare path beside it moves.
    #[test]
    fn a_revision_qualified_path_in_a_referrer_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write_root(
            tmp.path(),
            "AGENTS.md",
            "Recover it with `git show abc1234:specs/1234.1-staged/spec.md`.\n\
             Its home: specs/1234.1-staged/spec.md\n",
        );

        run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            read_root(tmp.path(), "AGENTS.md"),
            "Recover it with `git show abc1234:specs/1234.1-staged/spec.md`.\n\
             Its home: specs/050-alpha/spec.md\n"
        );
    }

    /// 051 task 30: a reference behind a prefix that names the project root
    /// from its referrer — `./` or a leading `/` in a root markdown file,
    /// `./` in the hook, `../` or a leading `/` in `system.md` — is the one
    /// the check reports, so it is re-pointed, and the prefix is kept.
    #[test]
    fn a_reference_behind_a_project_root_prefix_is_re_pointed_with_its_prefix() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write_root(
            tmp.path(),
            "README.md",
            "See [a](./specs/1234.1-staged/spec.md) and [b](/specs/1234.1-staged/spec.md).\n",
        );
        write_root(
            tmp.path(),
            ".githooks/pre-commit",
            "#!/usr/bin/env bash\ngit add ./specs/1234.1-staged/spec.md\n",
        );
        write(
            tmp.path(),
            "system.md",
            "# System\n\nSee `../specs/1234.1-staged/spec.md` and `/specs/1234.1-staged/spec.md`.\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        let rewritten: Vec<(&str, u32)> = result
            .rewritten
            .iter()
            .map(|f| (f.path.as_str(), f.count))
            .collect();
        assert_eq!(
            rewritten,
            vec![
                ("specs/system.md", 2),
                ("README.md", 2),
                (".githooks/pre-commit", 1),
            ]
        );
        assert_eq!(
            read_root(tmp.path(), "README.md"),
            "See [a](./specs/050-alpha/spec.md) and [b](/specs/050-alpha/spec.md).\n"
        );
        assert_eq!(
            read_root(tmp.path(), ".githooks/pre-commit"),
            "#!/usr/bin/env bash\ngit add ./specs/050-alpha/spec.md\n"
        );
        assert_eq!(
            read(tmp.path(), "system.md"),
            "# System\n\nSee `../specs/050-alpha/spec.md` and `/specs/050-alpha/spec.md`.\n"
        );
    }

    /// A reference behind a prefix is re-pointed wherever the same reference
    /// written bare is, with the prefix kept. Each line pairs the two
    /// spellings: in a root markdown file at a line's start, either one first,
    /// and after a table bar, an HTML tag, a typographic quote, emphasis
    /// around a code span and a closing parenthesis; in the hook at a line's
    /// start and after a redirection and `&&`. Every one names the target
    /// afterwards.
    #[test]
    fn a_prefixed_reference_is_re_pointed_wherever_the_bare_one_is() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let readme = "./specs/1234.1-staged/spec.md beside specs/1234.1-staged/spec.md\n\
                      specs/1234.1-staged/spec.md beside ./specs/1234.1-staged/spec.md\n\
                      |a|specs/1234.1-staged/spec.md|./specs/1234.1-staged/spec.md|\n\
                      <td>specs/1234.1-staged/spec.md</td><td>/specs/1234.1-staged/spec.md</td>\n\
                      \u{201c}specs/1234.1-staged/spec.md\u{201d} \u{201c}./specs/1234.1-staged/spec.md\u{201d}\n\
                      **`specs/1234.1-staged/spec.md`** **`./specs/1234.1-staged/spec.md`** \
                      _`/specs/1234.1-staged/spec.md`_\n\
                      (a)specs/1234.1-staged/spec.md (a)./specs/1234.1-staged/spec.md\n";
        let hook = "./specs/1234.1-staged/spec.md beside specs/1234.1-staged/spec.md\n\
                    specs/1234.1-staged/spec.md beside ./specs/1234.1-staged/spec.md\n\
                    git add 2>specs/1234.1-staged/spec.md 2>./specs/1234.1-staged/spec.md\
                    &&./specs/1234.1-staged/spec.md\n";
        write_root(tmp.path(), "README.md", readme);
        write_root(tmp.path(), ".githooks/pre-commit", hook);

        run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            read_root(tmp.path(), "README.md"),
            readme.replace("1234.1-staged", "050-alpha")
        );
        assert_eq!(
            read_root(tmp.path(), ".githooks/pre-commit"),
            hook.replace("1234.1-staged", "050-alpha")
        );
    }

    /// Spec 059: in a project below its repository's root a leading `/` is
    /// read from the project root, as `check-corpus-links` reads a
    /// root-absolute link, so it is re-pointed as `./` is.
    #[test]
    fn a_leading_slash_below_the_repository_root_is_re_pointed() {
        let tmp = tempfile::tempdir().unwrap();
        let (_repository, project) =
            crate::primitives::git_fixture::subdirectory_project(tmp.path());
        seed_target(&project, "050-alpha");
        write_root(
            &project,
            "README.md",
            "See [a](/specs/1234.1-staged/spec.md) and [b](./specs/1234.1-staged/spec.md).\n",
        );

        run(&args("1234.1-staged", "050-alpha"), &project).unwrap();

        assert_eq!(
            read_root(&project, "README.md"),
            "See [a](/specs/050-alpha/spec.md) and [b](./specs/050-alpha/spec.md).\n"
        );
    }

    /// Any other prefix keeps a path from being a reference to the spec root
    /// — `../` from a root file leaves the project, a leading `/` in the hook
    /// is an absolute file-system path, `./` in `system.md` names the spec
    /// root itself, and a word glued before one, or the end of a home or
    /// variable path, makes it part of another token — so the check does not
    /// report it and it is left as written.
    #[test]
    fn a_reference_behind_any_other_prefix_is_left_as_written() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let readme = "See ../specs/1234.1-staged/spec.md and docs/specs/1234.1-staged/spec.md.\n\
                      Not ~/specs/1234.1-staged/spec.md or ${HOME}/specs/1234.1-staged/spec.md, \
                      \"$HOME\"/specs/1234.1-staged/spec.md or $(pwd)/specs/1234.1-staged/spec.md.\n";
        let hook = "#!/usr/bin/env bash\ncat /specs/1234.1-staged/spec.md\n";
        let system = "# System\n\nSee `./specs/1234.1-staged/spec.md`.\n";
        write_root(tmp.path(), "README.md", readme);
        write_root(tmp.path(), ".githooks/pre-commit", hook);
        write(tmp.path(), "system.md", system);

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert!(result.rewritten.is_empty(), "{:?}", result.rewritten);
        // The target's spec, `system.md`, and the two referrers outside the
        // spec root.
        assert_eq!(result.examined, 4);
        assert_eq!(read_root(tmp.path(), "README.md"), readme);
        assert_eq!(read_root(tmp.path(), ".githooks/pre-commit"), hook);
        assert_eq!(read(tmp.path(), "system.md"), system);
    }

    /// A project without some referrers: the absent ones are neither an
    /// error nor examined, and the present one is still rewritten.
    #[test]
    fn an_absent_referrer_is_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write_root(tmp.path(), "AGENTS.md", "See specs/1234.1-staged/spec.md\n");

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(rewritten_paths(&result), vec!["AGENTS.md"]);
        // The target's `spec.md` and the one referrer that exists.
        assert_eq!(result.examined, 2);
    }

    /// A `.githooks` that is a regular file holds no `pre-commit`: the path
    /// names nothing, as when `.githooks` is absent, so it is neither an
    /// error nor examined nor skipped, and the rest is still rewritten. The
    /// check reads it the same way (`exists` is false through a file).
    #[test]
    fn a_referrer_under_a_file_where_its_directory_should_be_is_absent() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write_root(tmp.path(), ".githooks", "not a directory\n");
        write_root(tmp.path(), "AGENTS.md", "See specs/1234.1-staged/spec.md\n");

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(rewritten_paths(&result), vec!["AGENTS.md"]);
        assert_eq!(result.skipped, [] as [ReferrerSkip; 0]);
        assert_eq!(result.examined, 2);
        assert_eq!(read_root(tmp.path(), ".githooks"), "not a directory\n");
    }

    /// `[paths] specs-root` decides the prefix a referrer names a feature
    /// directory behind; `specs/` on a project that renamed its root is not
    /// a reference to one of its specs.
    #[test]
    fn a_referrer_is_matched_behind_the_configured_spec_root() {
        let tmp = tempfile::tempdir().unwrap();
        write_root(
            tmp.path(),
            ".ductus/config.toml",
            "[paths]\nspecs-root = \"governance\"\n",
        );
        write_root(
            tmp.path(),
            "governance/050-alpha/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n# target\n",
        );
        write_root(
            tmp.path(),
            "README.md",
            "See governance/1234.1-staged/spec.md, not specs/1234.1-staged/spec.md.\n",
        );

        run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            read_root(tmp.path(), "README.md"),
            "See governance/050-alpha/spec.md, not specs/1234.1-staged/spec.md.\n"
        );
    }

    /// A fold into a scenario collapses a referrer's reference onto it and
    /// drops the fragment, which named a heading in a file that is gone —
    /// the rule a body link follows. A rename keeps the fragment.
    #[test]
    fn a_referrer_fragment_follows_the_body_link_rule() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let before = "See [it](specs/1234.1-staged/spec.md#behavior).\n";
        write_root(tmp.path(), "README.md", before);

        run(&args("1234.1-staged", "050-alpha/eviction"), tmp.path()).unwrap();
        assert_eq!(
            read_root(tmp.path(), "README.md"),
            "See [it](specs/050-alpha/scenarios/eviction.md).\n"
        );

        write_root(tmp.path(), "README.md", before);
        run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();
        assert_eq!(
            read_root(tmp.path(), "README.md"),
            "See [it](specs/050-alpha/spec.md#behavior).\n"
        );
    }

    /// The hook is rewritten in place, not recreated: a hook that lost its
    /// executable bit is one git skips, which is a silent failure at the
    /// next commit rather than a loud one now.
    #[cfg(unix)]
    #[test]
    fn a_rewritten_hook_keeps_its_executable_bit() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write_root(
            tmp.path(),
            ".githooks/pre-commit",
            "#!/bin/sh\ngit add specs/1234.1-staged/spec.md\n",
        );
        let hook = tmp.path().join(".githooks/pre-commit");
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(rewritten_paths(&result), vec![".githooks/pre-commit"]);
        let mode = fs::metadata(&hook).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755);
    }

    /// `CLAUDE.md` linked to `AGENTS.md` is a layout an adopter may choose.
    /// The atomic write replaces the path it is given, so following the link
    /// would turn it into a copy; the file it names is rewritten once, in
    /// its own right.
    /// The link is listed in `skipped`, not passed over: a link to a file
    /// that is not itself a referrer would otherwise hide every reference in
    /// it behind a clean result.
    #[cfg(unix)]
    #[test]
    fn a_symlinked_referrer_stays_a_link() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write_root(tmp.path(), "AGENTS.md", "See specs/1234.1-staged/spec.md\n");
        std::os::unix::fs::symlink("AGENTS.md", tmp.path().join("CLAUDE.md")).unwrap();

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(rewritten_paths(&result), vec!["AGENTS.md"]);
        assert_eq!(
            result.skipped,
            vec![ReferrerSkip {
                path: "CLAUDE.md".into(),
                reason: SKIP_LINK.into(),
            }]
        );
        // The target's `spec.md` and `AGENTS.md`; the link is not counted.
        assert_eq!(result.examined, 2);
        let claude = fs::symlink_metadata(tmp.path().join("CLAUDE.md")).unwrap();
        assert!(
            claude.file_type().is_symlink(),
            "CLAUDE.md was replaced by a copy"
        );
        assert_eq!(
            read_root(tmp.path(), "CLAUDE.md"),
            "See specs/050-alpha/spec.md\n"
        );
    }

    // -- skipped referrers, kept tails, a fragment over the next token -------

    /// A referrer that is not UTF-8 text is reported, not raised: the rest
    /// is still rewritten, the spec root among it, and the file is named in
    /// the words `check-orphaned-references` uses when it skips the same
    /// one, so the two primitives agree about it. The reason is one shared
    /// constant, so the comparison holds the rest of that agreement: it
    /// fails if the rewrite stops skipping the file, spells its path
    /// differently, or gives a reason of its own.
    #[test]
    fn a_non_utf8_referrer_is_skipped_and_the_rest_is_still_rewritten() {
        use crate::primitives::check_orphaned_references;

        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\nSee [s](../1234.1-staged/spec.md).\n",
        );
        write_root(tmp.path(), "AGENTS.md", "See specs/1234.1-staged/spec.md\n");
        // Latin-1 `é` (0xE9) makes the file invalid UTF-8.
        let latin1: &[u8] = b"Caf\xe9 notes: specs/1234.1-staged/spec.md\n";
        fs::write(tmp.path().join("README.md"), latin1).unwrap();

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            rewritten_paths(&result),
            vec!["specs/060-beta/spec.md", "AGENTS.md"]
        );
        assert!(
            read(tmp.path(), "060-beta/spec.md").contains("[s](../050-alpha/spec.md)"),
            "the spec root was not rewritten"
        );
        assert_eq!(fs::read(tmp.path().join("README.md")).unwrap(), latin1);
        // The two spec-root files and `AGENTS.md`; `README.md` is listed in
        // `skipped`, not counted.
        assert_eq!(result.examined, 3);

        let check = check_orphaned_references::compute(tmp.path()).unwrap();
        let theirs: Vec<(&str, &str)> = check
            .skipped
            .iter()
            .map(|s| (s.path.as_str(), s.reason.as_str()))
            .collect();
        let ours: Vec<(&str, &str)> = result
            .skipped
            .iter()
            .map(|s| (s.path.as_str(), s.reason.as_str()))
            .collect();
        assert_eq!(ours, theirs);
        assert_eq!(
            ours.iter().map(|(p, _)| *p).collect::<Vec<_>>(),
            vec!["README.md"]
        );
    }

    /// A referrer that cannot be read for any reason but its encoding stops
    /// the run, and stops it before anything is written — the spec root, and
    /// a referrer read before it, alike — because every referrer is read
    /// before the walk. A directory where `AGENTS.md` should be is the
    /// portable unreadable file, and it is refused as not a regular file
    /// before it is opened, which is what keeps a FIFO from blocking the
    /// read; the error's text is what separates that refusal from the read
    /// error a directory would raise anyway.
    #[test]
    fn an_unreadable_referrer_stops_the_run_before_anything_is_written() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let beta =
            "---\nstatus: done\ndependencies: []\n---\n\nSee [s](../1234.1-staged/spec.md).\n";
        write(tmp.path(), "060-beta/spec.md", beta);
        let claude = "@specs/1234.1-staged/spec.md\n";
        write_root(tmp.path(), "CLAUDE.md", claude);
        fs::create_dir_all(tmp.path().join("AGENTS.md")).unwrap();

        let err = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap_err();

        assert!(
            matches!(
                err,
                PrimitiveError::Io { ref path, ref source }
                    if path.ends_with("AGENTS.md")
                        && source.to_string() == "exists but is not a regular file"
            ),
            "unexpected error: {err:?}"
        );
        assert_eq!(
            read(tmp.path(), "060-beta/spec.md"),
            beta,
            "the spec root was written before the error"
        );
        assert_eq!(read_root(tmp.path(), "CLAUDE.md"), claude);
    }

    /// `.githooks` linked to a directory outside the project: the hook there
    /// is not this project's file, so it is listed in `skipped` and left
    /// untouched. The same link to a directory inside the project is
    /// followed and the hook rewritten — the refusal asserted in both
    /// directions, which also proves the project root and the link are
    /// resolved alike (a fixture under macOS's `/var` resolves to
    /// `/private/var`).
    #[cfg(unix)]
    #[test]
    fn a_referrer_behind_a_directory_linked_outside_the_project_is_not_written() {
        let tmp = tempfile::tempdir().unwrap();
        let shared = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let hook = "#!/bin/sh\ntest -f specs/1234.1-staged/spec.md\n";
        fs::write(shared.path().join("pre-commit"), hook).unwrap();
        std::os::unix::fs::symlink(shared.path(), tmp.path().join(".githooks")).unwrap();

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            result.skipped,
            vec![ReferrerSkip {
                path: ".githooks/pre-commit".into(),
                reason: SKIP_OUTSIDE.into(),
            }]
        );
        assert_eq!(rewritten_paths(&result), [] as [&str; 0]);
        assert_eq!(
            fs::read_to_string(shared.path().join("pre-commit")).unwrap(),
            hook,
            "a file outside the project was written"
        );

        fs::remove_file(tmp.path().join(".githooks")).unwrap();
        write_root(tmp.path(), "tools/hooks/pre-commit", hook);
        std::os::unix::fs::symlink("tools/hooks", tmp.path().join(".githooks")).unwrap();

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(result.skipped, [] as [ReferrerSkip; 0]);
        assert_eq!(rewritten_paths(&result), vec![".githooks/pre-commit"]);
        assert_eq!(
            read_root(tmp.path(), "tools/hooks/pre-commit"),
            "#!/bin/sh\ntest -f specs/050-alpha/spec.md\n"
        );
    }

    /// A feature-only target keeps each tail. `spec.md`, a scenario and the
    /// directory itself land on what the fold wrote; `plan.md` and
    /// `research.md` land on the upstream spec's own files, which the fold
    /// never wrote and the orphan check, testing existence only, passes — so
    /// those are listed, with file and line, for body links and referrer
    /// tokens alike, and still re-pointed. A scenario target keeps only the
    /// scenario's tail, replaces the rest, and lists none.
    #[test]
    fn a_kept_tail_naming_a_file_the_fold_did_not_write_is_listed() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let beta = "---\nstatus: done\ndependencies: []\n---\n\n\
                    See [s](../1234.1-staged/spec.md), [d](../1234.1-staged),\n\
                    [x](../1234.1-staged/scenarios/x.md) and [p](../1234.1-staged/plan.md#steps).\n";
        write(tmp.path(), "060-beta/spec.md", beta);
        let agents =
            "Spec: specs/1234.1-staged/spec.md\nResearch: `specs/1234.1-staged/research.md`\n";
        write_root(tmp.path(), "AGENTS.md", agents);

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        let kept: Vec<(&str, u32, &str)> = result
            .kept_tails
            .iter()
            .map(|k| (k.path.as_str(), k.line, k.reference.as_str()))
            .collect();
        assert_eq!(
            kept,
            vec![
                ("specs/060-beta/spec.md", 7, "../050-alpha/plan.md#steps"),
                ("AGENTS.md", 2, "specs/050-alpha/research.md"),
            ]
        );
        assert!(
            read(tmp.path(), "060-beta/spec.md").contains("[p](../050-alpha/plan.md#steps)"),
            "a listed reference must still be re-pointed"
        );

        write(tmp.path(), "060-beta/spec.md", beta);
        write_root(tmp.path(), "AGENTS.md", agents);
        let result = run(&args("1234.1-staged", "050-alpha/eviction"), tmp.path()).unwrap();

        assert_eq!(
            rewritten_paths(&result),
            vec!["specs/060-beta/spec.md", "AGENTS.md"]
        );
        assert!(result.kept_tails.is_empty(), "{:?}", result.kept_tails);
    }

    /// A reference to a scenario the retiring directory does not hold — one
    /// renamed before the fold, or never there — is listed on either target,
    /// and still re-pointed, since no fold carried it and the target's file of
    /// that name is not its content. A scenario the directory holds is not.
    #[test]
    fn a_scenario_the_retiring_directory_does_not_hold_is_listed() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write(
            tmp.path(),
            "1234.1-staged/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n",
        );
        write(
            tmp.path(),
            "1234.1-staged/scenarios/inner.md",
            "---\nsection: x\n---\n",
        );
        let beta = "---\nstatus: done\ndependencies: []\n---\n\n\
                    [held](../1234.1-staged/scenarios/inner.md) and \
                    [gone](../1234.1-staged/scenarios/edge-cases.md#behavior)\n";
        let agents = "Old: `specs/1234.1-staged/scenarios/edge-cases.md`\n";

        for to in ["050-alpha", "050-alpha/eviction"] {
            write(tmp.path(), "060-beta/spec.md", beta);
            write_root(tmp.path(), "AGENTS.md", agents);

            let result = run(&args("1234.1-staged", to), tmp.path()).unwrap();

            let kept: Vec<(&str, &str)> = result
                .kept_tails
                .iter()
                .map(|k| (k.path.as_str(), k.reference.as_str()))
                .collect();
            assert_eq!(
                kept,
                vec![
                    (
                        "specs/060-beta/spec.md",
                        "../050-alpha/scenarios/edge-cases.md#behavior"
                    ),
                    ("AGENTS.md", "specs/050-alpha/scenarios/edge-cases.md"),
                ],
                "target {to}"
            );
            let beta_now = read(tmp.path(), "060-beta/spec.md");
            assert!(
                beta_now.contains("[held](../050-alpha/scenarios/inner.md)"),
                "{beta_now}"
            );
        }
    }

    /// A fragment that runs into a second spec-root token on one line
    /// (`#specs/…`): the first token takes `#specs` along and ends inside
    /// the second, which is left as written rather than spliced backwards —
    /// once a panic, raised after the spec root had been written. The token
    /// left behind still names the retiring directory, and the orphan check
    /// reports it; the retiring directory is absent here, as once retired.
    #[test]
    fn a_fragment_running_into_the_next_token_does_not_panic() {
        use crate::primitives::check_orphaned_references;

        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write_root(
            tmp.path(),
            "README.md",
            "odd: specs/1234.1-staged/spec.md#specs/1234.1-staged/plan.md\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(rewritten_paths(&result), vec!["README.md"]);
        assert_eq!(result.rewritten[0].count, 1);
        assert_eq!(
            read_root(tmp.path(), "README.md"),
            "odd: specs/050-alpha/spec.md#specs/1234.1-staged/plan.md\n"
        );

        let check = check_orphaned_references::compute(tmp.path()).unwrap();
        let targets: Vec<&str> = check.findings.iter().map(|f| f.target.as_str()).collect();
        assert_eq!(targets, vec!["specs/1234.1-staged/plan.md"]);
    }

    /// A spec root holding a sibling spec that names the retiring directory,
    /// for the `system.md` tests: `060-beta`'s link and `AGENTS.md`'s token
    /// are the rest that must still be rewritten.
    fn seed_beside_system_md(repo: &Path) {
        seed_target(repo, "050-alpha");
        write(
            repo,
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\nSee [s](../1234.1-staged/spec.md).\n",
        );
        write_root(repo, "AGENTS.md", "See specs/1234.1-staged/spec.md\n");
    }

    /// `system.md` is a referrer under the spec root, and is classified with
    /// the others before anything is written: as a symbolic link it is listed
    /// in `skipped` once, as a referrer and not again by the walk, the link
    /// stays a link, the file it names is untouched, and the rest is still
    /// rewritten.
    #[cfg(unix)]
    #[test]
    fn a_symlinked_system_md_is_skipped_and_the_rest_is_still_rewritten() {
        let tmp = tempfile::tempdir().unwrap();
        seed_beside_system_md(tmp.path());
        let system =
            "# System\n\nSee [staged](1234.1-staged/spec.md) and `specs/1234.1-staged/plan.md`.\n";
        write_root(tmp.path(), "docs/system.md", system);
        std::os::unix::fs::symlink("../docs/system.md", tmp.path().join("specs/system.md"))
            .unwrap();

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            result.skipped,
            vec![ReferrerSkip {
                path: "specs/system.md".into(),
                reason: SKIP_LINK.into(),
            }]
        );
        assert_eq!(
            rewritten_paths(&result),
            vec!["specs/060-beta/spec.md", "AGENTS.md"]
        );
        // The two spec files and `AGENTS.md`.
        assert_eq!(result.examined, 3);
        assert_eq!(read_root(tmp.path(), "docs/system.md"), system);
        assert!(
            fs::symlink_metadata(tmp.path().join("specs/system.md"))
                .unwrap()
                .file_type()
                .is_symlink(),
            "specs/system.md was replaced by a copy"
        );
    }

    /// A `system.md` that is not UTF-8 text is listed in `skipped` in the
    /// check's words, before anything is written, and the walk passes over
    /// it rather than reading it — which raised an error part-way through
    /// the walk, after the files before it had been written. Its bytes are
    /// unchanged and the rest is still rewritten.
    #[test]
    fn a_non_utf8_system_md_is_skipped_and_the_rest_is_still_rewritten() {
        use crate::primitives::check_orphaned_references;

        let tmp = tempfile::tempdir().unwrap();
        seed_beside_system_md(tmp.path());
        // Latin-1 `è` (0xE8) makes the file invalid UTF-8.
        let latin1: &[u8] =
            b"# Syst\xe8me\n\nSee [staged](1234.1-staged/spec.md) and `specs/1234.1-staged/plan.md`.\n";
        fs::write(tmp.path().join("specs/system.md"), latin1).unwrap();

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            result.skipped,
            vec![ReferrerSkip {
                path: "specs/system.md".into(),
                reason: check_orphaned_references::UNREADABLE_AS_TEXT.into(),
            }]
        );
        assert_eq!(
            rewritten_paths(&result),
            vec!["specs/060-beta/spec.md", "AGENTS.md"]
        );
        assert_eq!(result.examined, 3);
        assert_eq!(
            fs::read(tmp.path().join("specs/system.md")).unwrap(),
            latin1
        );

        let check = check_orphaned_references::compute(tmp.path()).unwrap();
        assert_eq!(check.skipped.len(), 1, "{:?}", check.skipped);
        assert_eq!(
            (
                check.skipped[0].path.as_str(),
                check.skipped[0].reason.as_str()
            ),
            (
                result.skipped[0].path.as_str(),
                result.skipped[0].reason.as_str()
            )
        );
    }

    /// 051 scenario `the-spec-root-is-read-before-the-first-write`: a
    /// markdown file under the spec root that is not UTF-8 text stops the run
    /// before anything is written, since the rewrite cannot judge whether it
    /// links to the retiring directory. It used to raise the error part-way
    /// through the walk, after the files before it were re-pointed, losing
    /// their `kept-tails`. Killed by M40 in
    /// `scripts/mutation/rewrite-spec-links.py`, which skips the file instead.
    #[test]
    fn a_non_utf8_spec_file_stops_the_run_before_any_write() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let linking = "---\nstatus: done\ndependencies: []\n---\n\n[p](../1234.1-staged/plan.md)\n";
        write(tmp.path(), "060-beta/spec.md", linking);
        write(tmp.path(), "080-delta/spec.md", linking);
        // Latin-1 `é` (0xE9) makes the file invalid UTF-8.
        let latin1: &[u8] = b"Caf\xe9 [s](../1234.1-staged/spec.md)\n";
        fs::create_dir_all(tmp.path().join("specs/070-gamma")).unwrap();
        fs::write(tmp.path().join("specs/070-gamma/notes.md"), latin1).unwrap();

        let err = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap_err();

        assert!(
            matches!(&err, PrimitiveError::Io { path, .. } if path.ends_with("specs/070-gamma/notes.md")),
            "{err:?}"
        );
        assert_eq!(
            read(tmp.path(), "060-beta/spec.md"),
            linking,
            "written before the stop"
        );
        assert_eq!(read(tmp.path(), "080-delta/spec.md"), linking);
        assert_eq!(
            fs::read(tmp.path().join("specs/070-gamma/notes.md")).unwrap(),
            latin1
        );
    }

    /// The same scenario: a `system.md` read ahead with the referrers is
    /// written with the rest of the spec root, not when the walk meets it, so
    /// a file after it in path order that stops the run leaves it untouched.
    /// Killed by M42, which writes it as it is met.
    #[test]
    fn a_pending_referrer_is_not_written_before_a_later_file_stops_the_run() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let system = "# System\n\nSee [staged](1234.1-staged/spec.md).\n";
        fs::create_dir_all(tmp.path().join("specs")).unwrap();
        fs::write(tmp.path().join("specs/system.md"), system).unwrap();
        // After `system.md` in path order, and not UTF-8.
        fs::write(tmp.path().join("specs/zz-notes.md"), b"Caf\xe9\n").unwrap();

        let err = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap_err();

        assert!(matches!(err, PrimitiveError::Io { .. }), "{err:?}");
        assert_eq!(
            fs::read_to_string(tmp.path().join("specs/system.md")).unwrap(),
            system,
            "system.md was written before the run stopped"
        );
    }

    /// The same scenario: a directory under the spec root the walk cannot
    /// list may hold a file linking to the retiring directory, so it stops
    /// the run before anything is written, as an unreadable file does, and
    /// the error names that directory. Killed by M41, which passes over it,
    /// and M45, which names the spec root instead.
    #[cfg(unix)]
    #[test]
    fn an_unlistable_spec_directory_stops_the_run_before_any_write() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let linking = "---\nstatus: done\ndependencies: []\n---\n\n[p](../1234.1-staged/plan.md)\n";
        write(tmp.path(), "060-beta/spec.md", linking);
        write(tmp.path(), "070-gamma/spec.md", linking);
        let locked = tmp.path().join("specs/070-gamma");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        // A test that cannot make its subject must fail, never pass unrun.
        if fs::read_dir(&locked).is_ok() {
            fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
            panic!(
                "permissions do not bind (running as root?): no directory can be made unlistable"
            );
        }

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path());
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();

        match &result {
            Err(PrimitiveError::Io { path, .. }) => assert!(
                path.ends_with("specs/070-gamma"),
                "the error names {}, not the directory it could not list",
                path.display()
            ),
            other => panic!("expected an Io error, got {other:?}"),
        }
        assert_eq!(
            read(tmp.path(), "060-beta/spec.md"),
            linking,
            "a file was written before the run stopped"
        );
    }

    /// The same scenario: a markdown file under the spec root that cannot be
    /// read at all stops the run before anything is written, so the file
    /// before it in path order is untouched rather than re-pointed by a run
    /// that then fails. Killed by M39, which writes each file as it is read.
    #[cfg(unix)]
    #[test]
    fn an_unreadable_spec_file_stops_the_run_before_any_write() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let linking = "---\nstatus: done\ndependencies: []\n---\n\n[p](../1234.1-staged/plan.md)\n";
        write(tmp.path(), "060-beta/spec.md", linking);
        write(tmp.path(), "070-gamma/spec.md", linking);
        let locked = tmp.path().join("specs/070-gamma/spec.md");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::File::open(&locked).is_ok() {
            fs::set_permissions(&locked, fs::Permissions::from_mode(0o644)).unwrap();
            panic!("permissions do not bind (running as root?): no file can be made unreadable");
        }

        let err = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap_err();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o644)).unwrap();

        assert!(matches!(err, PrimitiveError::Io { .. }), "{err:?}");
        assert_eq!(
            read(tmp.path(), "060-beta/spec.md"),
            linking,
            "a file was written before the run stopped"
        );
    }

    /// Re-read round 2 of 048's review: a symbolic link under the spec root,
    /// named `*.md` or to a directory, is listed in `skipped` rather
    /// than passed over, so a link in it to the retiring directory is named
    /// instead of dangling behind `skipped: []`. Neither link is followed or
    /// replaced, the files they name are untouched, and the rest is still
    /// rewritten. A link that can hold no markdown, and one inside the
    /// retiring directory, are not listed. Killed by M43, which passes over a
    /// link again, and M44, which follows it.
    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_under_the_spec_root_is_listed_and_left_as_it_is() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let linking = "---\nstatus: done\ndependencies: []\n---\n\n[p](../1234.1-staged/plan.md)\n";
        write(tmp.path(), "060-beta/spec.md", linking);
        write(tmp.path(), "1234.1-staged/spec.md", "# staged\n");
        let shared_note = "[s](../1234.1-staged/spec.md)\n";
        write_root(tmp.path(), "shared/note.md", shared_note);
        write_root(tmp.path(), "shared/specs/090-shared/spec.md", linking);
        write_root(tmp.path(), "shared/diagram.svg", "<svg/>\n");
        let link = |target: &str, at: &str| {
            std::os::unix::fs::symlink(target, tmp.path().join("specs").join(at)).unwrap();
        };
        link("../../shared/note.md", "060-beta/linked.md");
        link("../shared/specs/090-shared", "090-shared");
        link("../../shared/diagram.svg", "060-beta/diagram.svg");
        link("../../shared/note.md", "1234.1-staged/linked.md");

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(
            result.skipped,
            vec![
                ReferrerSkip {
                    path: "specs/060-beta/linked.md".into(),
                    reason: SKIP_LINK.into(),
                },
                ReferrerSkip {
                    path: "specs/090-shared".into(),
                    reason: SKIP_LINK.into(),
                },
            ]
        );
        assert_eq!(rewritten_paths(&result), vec!["specs/060-beta/spec.md"]);
        assert_eq!(read_root(tmp.path(), "shared/note.md"), shared_note);
        assert_eq!(
            read_root(tmp.path(), "shared/specs/090-shared/spec.md"),
            linking
        );
        for at in ["060-beta/linked.md", "090-shared"] {
            assert!(
                fs::symlink_metadata(tmp.path().join("specs").join(at))
                    .unwrap()
                    .file_type()
                    .is_symlink(),
                "specs/{at} was replaced"
            );
        }
    }

    /// A link inside the target that named the retiring directory by climbing
    /// to the spec root is written relative to its own file. Re-pointed
    /// through `../{target}/` it would be a link from the target to itself,
    /// which `derive-dependencies` records as a 1-cycle, so a target that
    /// linked the source made the consolidation a commit the pre-commit hook
    /// refuses (spec 051, scenario
    /// `a-link-inside-the-target-stays-inside-it`). A link from any other
    /// spec is re-pointed through the target as before.
    #[test]
    fn a_link_inside_the_target_is_written_relative_to_its_own_file() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "020-tgt/spec.md",
            "---\nstatus: done\ndependencies: [010-src]\n---\n\n\
             Absorbs [the source](../010-src/spec.md), its [eviction](../010-src/scenarios/eviction.md#edge) \
             and [directory](../010-src/).\n",
        );
        write(
            tmp.path(),
            "020-tgt/scenarios/merge.md",
            "---\nsection: Cache\n---\n\nPer [the source](../../010-src/spec.md) and \
             [eviction](../../010-src/scenarios/eviction.md).\n",
        );
        write(
            tmp.path(),
            "030-other/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\nSee [eviction](../010-src/scenarios/eviction.md).\n",
        );
        write(
            tmp.path(),
            "010-src/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n# src\n",
        );

        run(&args("010-src", "020-tgt"), tmp.path()).unwrap();

        let target = read(tmp.path(), "020-tgt/spec.md");
        assert!(target.contains("[the source](spec.md)"), "{target}");
        assert!(
            target.contains("[eviction](scenarios/eviction.md#edge)"),
            "{target}"
        );
        assert!(target.contains("[directory](./)"), "{target}");
        assert!(!target.contains("../020-tgt"), "{target}");
        let scenario = read(tmp.path(), "020-tgt/scenarios/merge.md");
        assert!(scenario.contains("[the source](../spec.md)"), "{scenario}");
        assert!(
            scenario.contains("[eviction](../scenarios/eviction.md)"),
            "{scenario}"
        );
        let other = read(tmp.path(), "030-other/spec.md");
        assert!(
            other.contains("[eviction](../020-tgt/scenarios/eviction.md)"),
            "{other}"
        );
    }

    /// On a scenario target the collapsed link is made local too, so an
    /// upstream spec linking the staging spec it receives does not come out of
    /// the fold linking itself.
    #[test]
    fn a_link_inside_a_scenario_target_collapses_to_a_local_path() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "050-alpha/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\nStaged in [the staging spec](../1234.1-staged/spec.md).\n",
        );
        write(
            tmp.path(),
            "050-alpha/scenarios/eviction.md",
            "---\nsection: Cache\n---\n\n# e\n",
        );

        run(&args("1234.1-staged", "050-alpha/eviction"), tmp.path()).unwrap();

        let alpha = read(tmp.path(), "050-alpha/spec.md");
        assert!(
            alpha.contains("[the staging spec](scenarios/eviction.md)"),
            "{alpha}"
        );
    }

    /// Only the form that climbs to the spec root is made local. A
    /// root-absolute link names no sibling `derive-dependencies` reads, so it
    /// is re-pointed as written.
    #[test]
    fn a_root_absolute_link_inside_the_target_is_re_pointed_as_written() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "020-tgt/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n[s](/specs/010-src/spec.md)\n",
        );

        run(&args("010-src", "020-tgt"), tmp.path()).unwrap();

        let target = read(tmp.path(), "020-tgt/spec.md");
        assert!(target.contains("[s](/specs/020-tgt/spec.md)"), "{target}");
    }

    /// Only a link that climbs exactly to the spec root, one `..` per
    /// directory between its file and the root, is made local. One that
    /// climbs too far or not far enough, or that names the retiring directory
    /// below another one, was broken before the run, and is re-pointed as
    /// written (scenario
    /// `a-link-inside-the-target-stays-inside-it`, Edge Cases). Killed by M54,
    /// which drops the depth comparison, and M55, which drops the `..` test.
    #[test]
    fn a_link_inside_the_target_at_the_wrong_depth_is_re_pointed_as_written() {
        let tmp = tempfile::tempdir().unwrap();
        write(
            tmp.path(),
            "020-tgt/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n\
             [far](../../010-src/spec.md) and [none](x/010-src/spec.md)\n",
        );
        write(
            tmp.path(),
            "020-tgt/scenarios/y.md",
            "---\nsection: Cache\n---\n\n[near](../010-src/spec.md)\n",
        );
        write(tmp.path(), "010-src/spec.md", "# src\n");

        run(&args("010-src", "020-tgt"), tmp.path()).unwrap();

        let target = read(tmp.path(), "020-tgt/spec.md");
        assert!(target.contains("[far](../../020-tgt/spec.md)"), "{target}");
        assert!(target.contains("[none](x/020-tgt/spec.md)"), "{target}");
        let scenario = read(tmp.path(), "020-tgt/scenarios/y.md");
        assert!(
            scenario.contains("[near](../020-tgt/spec.md)"),
            "{scenario}"
        );
    }

    /// Each line an examined file still names the retiring directory on, by
    /// its name or its number, is listed — a re-pointed link's label, prose, a
    /// code span, a `cross-spec-impact:` entry, in a file the run rewrote or
    /// one it only read — and a longer name, a rule ID, a version or the
    /// derived `dependencies:` entry is not.
    #[test]
    fn lines_still_naming_the_retiring_directory_are_listed_as_mentions() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "020-tgt");
        write(
            tmp.path(),
            "030-other/spec.md",
            "---\nstatus: done\ndependencies:\n  - 010-src\ncross-spec-impact: [010-src]\n---\n\n\
             See [010-src](../010-src/spec.md).\n\
             Spec 010 decided this.\n\
             Unrelated: `010-src-cache`, BE-ERR-010, version 0.010.\n\
             Named in `010-src` once.\n",
        );
        write(
            tmp.path(),
            "040-quiet/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\nAs 010's review found.\n",
        );

        let result = run(&args("010-src", "020-tgt"), tmp.path()).unwrap();

        let found: Vec<(&str, u32)> = result
            .mentions
            .iter()
            .map(|mention| (mention.path.as_str(), mention.line))
            .collect();
        assert_eq!(
            found,
            [
                ("specs/030-other/spec.md", 5),
                ("specs/030-other/spec.md", 8),
                ("specs/030-other/spec.md", 9),
                ("specs/030-other/spec.md", 11),
                ("specs/040-quiet/spec.md", 6),
            ],
            "{:#?}",
            result.mentions
        );
    }

    /// A branch-scoped directory is cited by `{identifier}.{n}`, and a longer
    /// counter is another directory.
    #[test]
    fn a_branch_scoped_directory_is_mentioned_by_its_identifier_and_counter() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\nStaged as 1234.1 first.\nThen 1234.12 replaced it.\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        let found: Vec<u32> = result.mentions.iter().map(|mention| mention.line).collect();
        assert_eq!(found, [6], "{:#?}", result.mentions);
    }

    /// Re-read round 3 of 048's review: the spec root may itself be a
    /// symbolic link. walkdir follows it and still reports that depth-0 entry
    /// as a link, so without the depth guard `skipped` named the spec root as
    /// "not followed" while the files under it were rewritten, and a run
    /// with nothing pointing at the retiring directory could never report
    /// *examined and nothing pointed here*. Killed by M53, which removes the
    /// guard.
    #[cfg(unix)]
    #[test]
    fn a_spec_root_that_is_a_link_is_followed_and_not_listed() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("real")).unwrap();
        std::os::unix::fs::symlink("real", tmp.path().join("specs")).unwrap();
        seed_target(tmp.path(), "050-alpha");
        write(tmp.path(), "1234.1-staged/spec.md", "# staged\n");
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n[s](../1234.1-staged/spec.md)\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert!(result.skipped.is_empty(), "{:?}", result.skipped);
        assert_eq!(result.rewritten.len(), 1, "{:?}", result.rewritten);
        assert_eq!(result.rewritten[0].path, "specs/060-beta/spec.md");
        assert!(
            read_root(tmp.path(), "real/060-beta/spec.md").contains("[s](../050-alpha/spec.md)")
        );

        let quiet = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();
        assert!(quiet.rewritten.is_empty(), "{:?}", quiet.rewritten);
        assert!(quiet.skipped.is_empty(), "{:?}", quiet.skipped);
        assert_eq!(quiet.examined, 2);
    }

    /// `from` is held to the feature-directory membership rule `to`'s feature
    /// half is, before anything is read: a dot, a file name, a name with a
    /// separator or a bare word names no feature, and would re-point every
    /// `./` link in the corpus, or every link to a file of that name
    /// (`BE-INPUT-002`; 022 task 42, F5).
    #[test]
    fn a_from_that_names_no_feature_directory_is_refused_with_the_corpus_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let beta =
            "---\nstatus: done\ndependencies: []\n---\n\nSee [x](./notes.md), [s](spec.md).\n";
        write(tmp.path(), "060-beta/spec.md", beta);
        for from in [".", "spec.md", "a/b", "notes", "..", "060-beta/spec.md"] {
            let err = run(&args(from, "050-alpha"), tmp.path()).unwrap_err();
            assert!(
                matches!(&err, PrimitiveError::InvalidArgument { argument, .. } if argument == "from")
                    || matches!(&err, PrimitiveError::InvalidPath { .. }),
                "{from}: {err:?}"
            );
            assert_eq!(read(tmp.path(), "060-beta/spec.md"), beta, "{from}");
        }
    }

    /// A scenario target's feature directory is walked for outward links as a
    /// feature target's is, so its `spec.md` is not probed through a link
    /// leaving the project (`BE-INPUT-004`; 022 task 42, F6).
    #[cfg(unix)]
    #[test]
    fn a_scenario_targets_spec_linked_outside_the_project_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        write(tmp.path(), "060-beta/spec.md", BETA);
        let _outside = crate::primitives::outward::file(
            tmp.path(),
            "specs/050-alpha/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n# target\n",
        );
        for to in ["050-alpha", "050-alpha/eviction"] {
            let err = run(&args("1234.1-staged", to), tmp.path()).unwrap_err();
            assert!(
                matches!(err, PrimitiveError::InvalidPath { .. }),
                "{to}: {err:?}"
            );
        }
        assert_eq!(read(tmp.path(), "060-beta/spec.md"), BETA);
    }

    /// A link below the spec root that leaves the project is listed as
    /// skipped without testing what it points at, so a link to an outside
    /// file is named as one to an outside directory is (`BE-INPUT-004`; 022
    /// task 42, F7).
    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_project_below_the_spec_root_is_listed_without_a_stat() {
        let tmp = tempfile::tempdir().unwrap();
        seed_two_referrers(tmp.path());
        let _outside = crate::primitives::outward::file(tmp.path(), "specs/notes", "outside\n");

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert!(
            result
                .skipped
                .iter()
                .any(|skip| skip.path == "specs/notes" && skip.reason == SKIP_LINK),
            "{:?}",
            result.skipped
        );
    }

    /// A reference-style definition in a spec-root file is re-pointed as an
    /// inline link is, its title and spacing kept
    /// (scenarios/a-definition-and-a-title-follow-the-link-grammar.md).
    #[test]
    fn a_reference_definition_is_re_pointed_like_an_inline_link() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n\
             [ref]: ../1234.1-staged/spec.md\n  [r2]: <../1234.1-staged/spec.md#a> \"Title\"\n",
        );
        write(
            tmp.path(),
            "060-beta/scenarios/x.md",
            "---\nsection: S\n---\n\n[ref]: ../../1234.1-staged/spec.md\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        let beta = read(tmp.path(), "060-beta/spec.md");
        assert!(beta.contains("\n[ref]: ../050-alpha/spec.md\n"), "{beta}");
        assert!(
            beta.contains("\n  [r2]: <../050-alpha/spec.md#a> \"Title\"\n"),
            "{beta}"
        );
        let scenario = read(tmp.path(), "060-beta/scenarios/x.md");
        assert!(
            scenario.contains("\n[ref]: ../../050-alpha/spec.md\n"),
            "{scenario}"
        );
        let counts: Vec<(&str, u32)> = result
            .rewritten
            .iter()
            .map(|file| (file.path.as_str(), file.count))
            .collect();
        assert_eq!(
            counts,
            [
                ("specs/060-beta/scenarios/x.md", 1),
                ("specs/060-beta/spec.md", 2)
            ]
        );
        assert!(result.mentions.is_empty(), "{:?}", result.mentions);
    }

    /// A footnote definition is prose and a bare `<path>` is raw HTML, not an
    /// autolink: neither is a link, so both stay as written, and `mentions`
    /// lists them.
    #[test]
    fn a_footnote_definition_and_a_bare_angle_path_are_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let beta = "---\nstatus: done\ndependencies: []\n---\n\n\
                    [^1]: 1234.1-staged\n<../1234.1-staged/spec.md>\n";
        write(tmp.path(), "060-beta/spec.md", beta);

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        assert_eq!(read(tmp.path(), "060-beta/spec.md"), beta);
        let found: Vec<u32> = result.mentions.iter().map(|m| m.line).collect();
        assert_eq!(found, [6, 7], "{:?}", result.mentions);
    }

    /// A link's title is not part of its destination: it is not re-pointed
    /// and it never reaches a kept-tail reference.
    #[test]
    fn a_link_title_is_not_part_of_the_path() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n\
             [t](../1234.1-staged/plan.md \"T (x)\")\n\
             [u](../1234.1-staged/spec.md 'x')\n\
             [v](../x.md \"see ../1234.1-staged/spec.md\")\n",
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        let beta = read(tmp.path(), "060-beta/spec.md");
        assert!(
            beta.contains("[t](../050-alpha/plan.md \"T (x)\")\n"),
            "{beta}"
        );
        assert!(beta.contains("[u](../050-alpha/spec.md 'x')\n"), "{beta}");
        assert!(
            beta.contains("[v](../x.md \"see ../1234.1-staged/spec.md\")\n"),
            "{beta}"
        );
        let kept: Vec<(u32, &str)> = result
            .kept_tails
            .iter()
            .map(|k| (k.line, k.reference.as_str()))
            .collect();
        assert_eq!(kept, [(6, "../050-alpha/plan.md")]);
    }

    /// A definition follows the grammar's edges: an angle destination with no
    /// fragment is re-pointed, a kept tail is reported, and an over-indented
    /// line, an empty label or a directory sharing the prefix is left alone
    /// (scenarios/a-definition-and-a-title-follow-the-link-grammar.md).
    #[test]
    fn a_definition_keeps_to_the_link_grammar_at_its_edges() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        let left = "    [x]: ../1234.1-staged/spec.md\n\
                    []: ../1234.1-staged/spec.md\n\
                    [p]: ../1234.1-staged-cache/spec.md\n";
        write(
            tmp.path(),
            "060-beta/spec.md",
            &format!(
                "---\nstatus: done\ndependencies: []\n---\n\n\
                 [a]: <../1234.1-staged/spec.md>\n\
                 [c]: ../1234.1-staged/plan.md\n{left}"
            ),
        );

        let result = run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        let beta = read(tmp.path(), "060-beta/spec.md");
        assert!(beta.contains("\n[a]: <../050-alpha/spec.md>\n"), "{beta}");
        assert!(beta.contains("\n[c]: ../050-alpha/plan.md\n"), "{beta}");
        assert!(beta.ends_with(left), "{beta}");
        let kept: Vec<(u32, &str)> = result
            .kept_tails
            .iter()
            .map(|k| (k.line, k.reference.as_str()))
            .collect();
        assert_eq!(kept, [(7, "../050-alpha/plan.md")]);
    }

    #[test]
    fn a_destination_with_leading_space_is_still_re_pointed_and_keeps_its_space() {
        let tmp = tempfile::tempdir().unwrap();
        seed_target(tmp.path(), "050-alpha");
        write(
            tmp.path(),
            "060-beta/spec.md",
            "---\nstatus: done\ndependencies: []\n---\n\n[s]( ../1234.1-staged/spec.md)\n",
        );

        run(&args("1234.1-staged", "050-alpha"), tmp.path()).unwrap();

        let beta = read(tmp.path(), "060-beta/spec.md");
        assert!(beta.contains("[s]( ../050-alpha/spec.md)\n"), "{beta}");
    }
}

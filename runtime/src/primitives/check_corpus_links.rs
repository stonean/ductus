//! `check-corpus-links` — relative markdown links in the spec corpus that
//! resolve to nothing.
//!
//! Three checks sit near this ground and none of them covers it.
//! `check-orphaned-references` scopes to the five adopter-owned bootstrap
//! referrers pointing into ductus-managed roots, so spec-to-spec links are
//! outside it by design. `/{project}:analyze` is bounded to one feature
//! directory plus its declared dependencies, so it cannot see the corpus.
//! `scripts/audit/broken-relative-links.sh` (Family 26) performs exactly the
//! right check and is **maintainer-only** — adopters never invoke
//! `/{project}:audit`.
//!
//! So an adopter who deletes or renames a spec directory dangles every inbound
//! pointer — sibling body links, scenario links one tier deeper, and the
//! `dependencies:` edges derived from them — and nothing reports it. The
//! failure is the silent kind: no error, no gate, and the damage surfaces only
//! when a reader follows a pointer to nothing. This primitive is what the
//! adopter's pre-commit hook runs, so a deletion fails at the commit that makes
//! it rather than at a reader's next traversal.
//!
//! Read-only but for the list file past the read size, and it **reports
//! rather than repairs**. The right fix depends on
//! why the target went missing — a depth error is re-pointed, a deliberate
//! removal is named in prose instead of linked — and a rewrite that guessed
//! wrong is worse than a report that is precise.
//!
//! A link is contained (`BE-INPUT-004`, spec 067 task 33) to the repository's
//! work tree when the project sits in a git repository, so a project in a
//! subdirectory still links up into its repository, else to the project root:
//! a target that leaves that base lexically, or passes through a symbolic link
//! resolving outside it, is reported broken and never probed, and a file or
//! directory that is or lies under such a link is never read or listed.
//!
//! Defined by `specs/067-analyze-and-audit-checks/scenarios/adopter-corpus-link-integrity.md`.

use std::ops::Range;
use std::path::{Component, Path, PathBuf};

use crate::host::AGENT_CONFIG_DIRS;
use crate::primitives::rule_sections::Fences;
use crate::primitives::spec_links::is_frontmatter_fence;
use crate::primitives::{Result, inline_code_spans, rel_path};
use crate::schema::paths;
use crate::schema::primitives::{
    BrokenCorpusLink, CheckCorpusLinksArgs, CheckCorpusLinksResult, CorpusLinkSkip, LinkScope,
    ListsForm,
};

/// Report every relative markdown link under the spec root whose target does
/// not exist: [`compute`], returned through [`bound`].
///
/// # Errors
///
/// Only those [`bound`] returns. Every condition that stops the scan is a
/// **domain outcome** carried in the result: an unreadable file lands in
/// `skipped`, and a spec root that could not be listed sets `guidance`.
/// Reporting either as an error would collapse *could not examine* into
/// *failed to run*, and the caller's whole job is to tell those apart from
/// *examined and clean*.
pub fn run(args: &CheckCorpusLinksArgs, repo: &Path) -> Result<CheckCorpusLinksResult> {
    bound(compute(args, repo)?, repo)
}

/// A link scan, whole: what `check-corpus-links` reports, before its result
/// is bounded. Each field is [`CheckCorpusLinksResult`]'s of the same name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CorpusLinks {
    /// See [`CheckCorpusLinksResult::broken`].
    pub broken: Vec<BrokenCorpusLink>,
    /// See [`CheckCorpusLinksResult::examined`].
    pub examined: Vec<String>,
    /// See [`CheckCorpusLinksResult::skipped`].
    pub skipped: Vec<CorpusLinkSkip>,
    /// See [`CheckCorpusLinksResult::excluded_by_construction`].
    pub excluded_by_construction: u32,
    /// See [`CheckCorpusLinksResult::shapes_skipped`].
    pub shapes_skipped: u32,
    /// See [`CheckCorpusLinksResult::specs_root`].
    pub specs_root: String,
    /// See [`CheckCorpusLinksResult::scope`].
    pub scope: LinkScope,
    /// See [`CheckCorpusLinksResult::guidance`].
    pub guidance: String,
}

/// `scan` as the primitive's result: inline while it fits `[artifacts]
/// read-size-bytes`, and past it with its three lists in the file it names
/// and only their counts inline (`bounded_lists::place`; spec 080, AC7). The
/// CLI reports the broken links from the whole scan before bounding it, so a
/// blocked commit names every one.
///
/// # Errors
///
/// Those `bounded_lists::place` returns for a malformed read size or a list
/// file that cannot be written.
pub fn bound(scan: CorpusLinks, repo: &Path) -> Result<CheckCorpusLinksResult> {
    let lists = serde_json::json!({
        "broken": scan.broken,
        "examined": scan.examined,
        "skipped": scan.skipped,
    });
    let segment = match scan.scope {
        LinkScope::SpecCorpus => super::bounded_lists::ALL_SPECS,
        LinkScope::Repository => "repository",
    };
    let mut result = CheckCorpusLinksResult {
        broken_count: scan.broken.len(),
        broken: Some(scan.broken),
        examined_count: scan.examined.len(),
        examined: Some(scan.examined),
        skipped_count: scan.skipped.len(),
        skipped: Some(scan.skipped),
        excluded_by_construction: scan.excluded_by_construction,
        shapes_skipped: scan.shapes_skipped,
        specs_root: scan.specs_root,
        scope: scan.scope,
        guidance: scan.guidance,
        form: ListsForm::Inline,
        lists_file: None,
    };
    if let Some(file) =
        super::bounded_lists::place(repo, "check-corpus-links", segment, &result, &lists)?
    {
        result.form = ListsForm::File;
        result.broken = None;
        result.examined = None;
        result.skipped = None;
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// Scan every relative markdown link in the scope, every list whole.
///
/// # Errors
///
/// Never returns `Err`; see [`run`].
pub fn compute(args: &CheckCorpusLinksArgs, repo: &Path) -> Result<CorpusLinks> {
    let specs_dir = paths::specs_dir(repo)?;
    let specs_root = rel_path(&specs_dir, repo);

    let mut result = CorpusLinks {
        specs_root: specs_root.clone(),
        scope: args.scope,
        ..CorpusLinks::default()
    };

    let containment = Containment::new(repo);
    let mut files = Vec::new();
    let mut undecodable = Vec::new();
    let mut walk_skips = Vec::new();
    let listed = match args.scope {
        // A spec root that is, or lies under, a link out of the base is not
        // listed either, before its entries are (`BE-INPUT-004`): the names
        // it holds are the neighbour's. One skip names the root, so the scan
        // reads as partially examined, never as a corpus with nothing broken.
        LinkScope::SpecCorpus if containment.leaves(&specs_dir) => {
            walk_skips.push(CorpusLinkSkip {
                path: specs_root.clone(),
                reason: OUTWARD_LINK.into(),
            });
            true
        }
        LinkScope::SpecCorpus => collect_markdown(
            &specs_dir,
            (repo, &containment),
            MAX_WALK_DEPTH,
            &mut std::collections::HashSet::new(),
            &mut files,
            &mut walk_skips,
        ),
        LinkScope::Repository => collect_tracked_markdown(repo, &mut files, &mut undecodable),
    };
    if !listed {
        // The subject could not be established. Reported rather than allowed
        // to look like a corpus with no broken links: the whole point is that
        // a silent zero and a real zero must not read alike.
        result.guidance = match args.scope {
            LinkScope::SpecCorpus => format!(
                "the spec root `{specs_root}` could not be listed, so no link was checked — this \
                 is not the same as finding no broken links"
            ),
            LinkScope::Repository => "no git repository contains the project, or its git index \
                 could not be read, so no link was checked — this is not the same as finding no \
                 broken links"
                .to_string(),
        };
        return Ok(result);
    }
    files.sort();
    result.skipped.append(&mut walk_skips);
    // A framework checkout carries the sources the `.ductus/reference/`
    // copies are generated from; anywhere else those files are installed.
    // The probe is of a fixed name, so it is judged first: a link leaving the
    // base is not stat-ed through (`BE-INPUT-004`).
    let reference_sources = repo.join(REFERENCE_SOURCES);
    let generates_references =
        !containment.leaves(&reference_sources) && reference_sources.is_dir();

    for relative in undecodable {
        if is_excluded(&relative, &specs_root, args.scope, generates_references) {
            result.excluded_by_construction += 1;
            continue;
        }
        result.skipped.push(CorpusLinkSkip {
            path: relative,
            reason: PATH_NOT_UTF8.into(),
        });
    }

    for path in files {
        let relative = rel_path(&path, repo);
        // Excluded **by construction**, because a link that does not resolve
        // here is the correct state. Counted, never silently dropped.
        if is_excluded(&relative, &specs_root, args.scope, generates_references) {
            result.excluded_by_construction += 1;
            continue;
        }
        // A file that is, or lies under, a link out of the base is never
        // read (`BE-INPUT-004`): what it holds is the checkout's neighbour's.
        if containment.leaves(&path) {
            result.skipped.push(CorpusLinkSkip {
                path: relative,
                reason: OUTWARD_LINK.into(),
            });
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            result.skipped.push(CorpusLinkSkip {
                path: relative,
                reason: "unreadable-or-not-utf8".into(),
            });
            continue;
        };
        result.examined.push(relative.clone());
        let here = path.parent().unwrap_or(repo).to_path_buf();
        scan_file(&text, &relative, (&here, repo, &containment), &mut result);
    }

    if result.examined.is_empty() && result.skipped.is_empty() {
        let subject = match args.scope {
            LinkScope::SpecCorpus => format!("under `{specs_root}`"),
            LinkScope::Repository => "among the project's tracked files".to_string(),
        };
        result.guidance = format!(
            "no markdown files were examined {subject} — the link scan found nothing because \
             it looked at nothing"
        );
    }
    Ok(result)
}

/// Every tracked `.md` file under the project root, from the **git index**,
/// through the same walk `list_tracked_specs` uses
/// ([`super::tracked_project_paths`]): an untracked draft is not yet part of
/// the corpus anyone is claiming about, and a worktree walk would descend
/// into `runtime/target`. Each one whose path is not UTF-8 goes to
/// `undecodable` instead, named lossily from the project root, for the caller
/// to report unread ([`super::ListedPaths`]). Returns `false` when there is
/// no index to read — no git repository contains the project, or its index
/// could not be read — so the repository scope has no subject at all, which
/// the caller turns into `guidance` rather than a clean verdict.
fn collect_tracked_markdown(
    repo: &Path,
    out: &mut Vec<PathBuf>,
    undecodable: &mut Vec<String>,
) -> bool {
    let Ok(Some(tracked)) = super::tracked_project_paths(repo) else {
        return false;
    };
    let markdown = |rel: &String| {
        Path::new(rel)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
    };
    out.extend(
        tracked
            .decoded
            .iter()
            .filter(|rel| markdown(rel))
            .map(|rel| repo.join(rel)),
    );
    undecodable.extend(tracked.undecodable.into_iter().filter(|rel| markdown(rel)));
    true
}

/// Whether `relative` is excluded by construction under `scope`.
///
/// Each entry is a path whose links are *correct* to not resolve from where
/// they sit, and each is counted rather than dropped so the verdict's scope
/// stays legible.
fn is_excluded(
    relative: &str,
    specs_root: &str,
    scope: LinkScope,
    generates_references: bool,
) -> bool {
    // Adopter-facing templates, on both scopes: their links resolve in a
    // scaffolded feature directory, not in the template's own.
    if relative.starts_with(&format!("{specs_root}/templates/")) {
        return true;
    }
    match scope {
        LinkScope::SpecCorpus => false,
        LinkScope::Repository => {
            // Generated command copies: the generator rewrites no relative
            // links when it changes the file's depth, so the copies' links
            // are broken by construction while the sources' are correct.
            // Auditing them would report the generator on every run. Every
            // registry agent's config dir, not only the session's: a
            // repository can commit more than one agent's copies, and a
            // session of one agent must not report another's.
            AGENT_CONFIG_DIRS
                .iter()
                .any(|dir| relative.strip_prefix(dir).is_some_and(|rest| rest.starts_with('/')))
                // Generated reference copies (spec 071), in a framework
                // checkout only: each command's reference,
                // written here from `framework/reference/`. Their
                // `../constitution.md` links resolve to the
                // `.ductus/constitution.md` `/ductus` installs beside them,
                // which a framework checkout does not have; the sources are
                // checked instead. Where there are no sources — an adopter,
                // or the audit's synthetic adopter tree — the files are the
                // installed ones, their links resolve, and they are checked.
                || (generates_references && relative.starts_with(".ductus/reference/"))
                // Project templates, whose links resolve in the adopter's
                // repo root after scaffolding rather than here.
                || relative.starts_with("framework/templates/project/")
                // Runtime test fixtures and goldens mirror arbitrary adopter
                // content. They are inputs to the test suite, not authored
                // documentation, and the markdown linter excludes them for
                // the same reason.
                || relative.starts_with("runtime/tests/")
        }
    }
}

/// Where a framework checkout keeps the sources of the `.ductus/reference/`
/// copies its generator writes.
const REFERENCE_SOURCES: &str = "framework/reference";

/// How deep the walk descends before recording a skip and stopping.
///
/// A spec corpus is three tiers at most (`{root}/{feature}/scenarios/`), so
/// this is far past any real tree. `is_dir()` follows symlinks, and a link to
/// an ancestor would loop; what bounds that, in depth and in work, is that
/// each directory is walked once, by its canonical path (see
/// [`collect_markdown`]). The cap is the backstop for a tree deeper than it:
/// it records a skip, the same answer this primitive gives everywhere else —
/// say what was not examined rather than die or, worse, return a
/// clean-looking partial result.
const MAX_WALK_DEPTH: u32 = 32;

/// Walk `dir` recursively, appending every `.md` file to `out`.
///
/// Returns `false` when the **root** itself could not be listed — the one
/// case that must not read as a clean scan, and the caller turns it into
/// `guidance`.
///
/// A directory is walked **once**: `visited` holds the canonical path of each
/// directory already entered, and one reached again, through a link to an
/// ancestor or to a sibling, is not descended into, so a file is examined, and
/// each broken link in it reported, once. Entries are visited in sorted name
/// order, so a file reachable by two routes is examined under the route that
/// sorts first, and link resolution and reports do not depend on the order the
/// filesystem lists. A link to a directory in the base not yet walked is still
/// followed, and a link leaving the base is judged before any of this.
///
/// A *subdirectory* that cannot be listed, and one deeper than
/// [`MAX_WALK_DEPTH`], each record a `skipped` entry instead. Letting either
/// contribute nothing silently would be this primitive committing the defect
/// it exists to catch: the files that directory holds would be absent from
/// `examined`, and no caller can notice a list that is one shorter than it
/// should be.
fn collect_markdown(
    dir: &Path,
    (repo, containment): (&Path, &Containment),
    depth_budget: u32,
    visited: &mut std::collections::HashSet<PathBuf>,
    out: &mut Vec<PathBuf>,
    skipped: &mut Vec<CorpusLinkSkip>,
) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let Ok(canonical) = dir.canonicalize() else {
        return false;
    };
    if !visited.insert(canonical) {
        return true;
    }
    let mut entries: Vec<_> = entries.filter_map(std::result::Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        // A link out of the base is judged before it is followed, so the type
        // of what it points at is not probed either (`BE-INPUT-004`): a
        // markdown file's skip is recorded where it is read, and anything
        // else, a directory not listed or a file of another kind, once here.
        // `DirEntry::file_type` does not follow a link, and nothing under a
        // directory the walk reached can leave the base but a link.
        let linked = entry.file_type().is_ok_and(|kind| kind.is_symlink());
        if linked && containment.leaves(&path) {
            if path.extension().is_some_and(|ext| ext == "md") {
                out.push(path);
            } else {
                skipped.push(CorpusLinkSkip {
                    path: rel_path(&path, repo),
                    reason: OUTWARD_LINK.into(),
                });
            }
            continue;
        }
        if path.is_dir() {
            if depth_budget == 0 {
                skipped.push(CorpusLinkSkip {
                    path: rel_path(&path, repo),
                    reason: "walk-depth-exceeded".into(),
                });
                continue;
            }
            if !collect_markdown(
                &path,
                (repo, containment),
                depth_budget - 1,
                visited,
                out,
                skipped,
            ) {
                skipped.push(CorpusLinkSkip {
                    path: rel_path(&path, repo),
                    reason: "directory-unreadable".into(),
                });
            }
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
    true
}

/// Scan one file's body for broken relative links, appending to `result`.
fn scan_file(
    text: &str,
    relative: &str,
    place: (&Path, &Path, &Containment),
    result: &mut CorpusLinks,
) {
    for (idx, range) in checked_lines(text) {
        for target in link_targets(&text[range]) {
            classify(target, (relative, idx + 1), place, result);
        }
    }
}

/// Each line of `text` whose links the scan checks, as its 0-based index and
/// its byte range in `text`, line ending excluded: every line but a leading
/// frontmatter block's and a fenced block's. Shared with `prune-project`'s
/// move, which rewrites the moved file's links over exactly these lines, so a
/// link it leaves alone is one this scan never checks (spec 087).
pub(crate) fn checked_lines(text: &str) -> Vec<(usize, Range<usize>)> {
    let mut out = Vec::new();
    let mut fm_seen = false;
    let mut in_fm = false;
    let mut fences = Fences::default();
    let mut start = 0;

    for (idx, raw) in text.split_inclusive('\n').enumerate() {
        let next = start + raw.len();
        // As `str::lines` splits, a `\n` or `\r\n` ending, and then one more
        // trailing `\r`, as the scan always stripped.
        let raw = match raw.strip_suffix('\n') {
            Some(body) => body.strip_suffix('\r').unwrap_or(body),
            None => raw,
        };
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let range = start..start + line.len();
        start = next;

        if is_frontmatter_fence(line) {
            if !fm_seen && idx == 0 {
                in_fm = true;
                fm_seen = true;
                continue;
            }
            if in_fm {
                in_fm = false;
                continue;
            }
        }
        if in_fm {
            continue;
        }

        // Fenced code, by the rule `SkipScanner` reads but not through it: a
        // link inside an HTML comment is still checked, and an unclosed `<!--`
        // must not hide the rest of the file. Skipped line by line rather than
        // stripped wholesale: deleting the block would shift every line number
        // after it, so a finding would cite the wrong line — further off the
        // deeper into the file it sits.
        if fences.holds(line.trim_start()) {
            continue;
        }

        // Blockquoted lines are **not** skipped. The blockquote exemption
        // belongs to `derive-dependencies`, where it decides whether a link
        // induces an edge; a link inside a sunset banner still has to resolve.
        out.push((idx, range));
    }
    out
}

/// Every `](target)` target on one line, with inline code spans removed first.
///
/// Stripping the spans is load-bearing rather than tidy: documentation that
/// discusses linking quotes link syntax constantly, always inside a span, and
/// Family 26 reports seven false positives on this corpus without it — every
/// one a doc correctly describing a link rather than making one.
pub(crate) fn link_targets(line: &str) -> Vec<&str> {
    link_target_ranges(line)
        .into_iter()
        .map(|range| &line[range])
        .collect()
}

/// [`link_targets`], as each target's byte range in `line`, so a caller can
/// rewrite a target in place.
pub(crate) fn link_target_ranges(line: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let spans = inline_code_spans(line);
    let mut cursor = 0;
    while let Some(pos) = line[cursor..].find("](") {
        let open = cursor + pos;
        // Always advance past the delimiter, so a non-matching link cannot
        // spin the loop.
        cursor = open + 2;
        if spans.iter().any(|s| s.contains(&open)) {
            continue;
        }
        let rest = &line[cursor..];
        let Some(target) = link_destination(rest) else {
            continue;
        };
        out.push(cursor..cursor + target.len());
    }
    out
}

/// The destination of the link whose text after `](` is `rest`: the run up to
/// the closing `)`, or — when whitespace follows it and what follows is a
/// `CommonMark` link title (`"…"`, `'…'` or `(…)`) closed by the link's `)` — the
/// run up to that whitespace. `None` for an empty destination and for a run
/// holding whitespace that is not destination-plus-title, which is not read as
/// a link.
fn link_destination(rest: &str) -> Option<&str> {
    let end = rest.find(|c: char| c == ')' || c.is_whitespace())?;
    let target = &rest[..end];
    if target.is_empty() {
        return None;
    }
    if rest[end..].starts_with(')') {
        return Some(target);
    }
    let title = rest[end..].trim_start();
    let closer = match title.chars().next()? {
        '"' => '"',
        '\'' => '\'',
        '(' => ')',
        _ => return None,
    };
    let inside = &title[1..];
    let close = inside.find(closer)?;
    inside[close + 1..]
        .trim_start()
        .starts_with(')')
        .then_some(target)
}

/// What a link target names on the filesystem: [`link_file_part`]'s answer.
pub(crate) enum LinkFilePart<'a> {
    /// A bare fragment, a scheme-bearing target or an empty file part:
    /// nothing on the filesystem answers for it.
    Elsewhere,
    /// A documentation shape (`*`, `NNN`, `{…}`), not a reference.
    Shape,
    /// The file part, with any fragment stripped.
    File(&'a str),
}

/// The file part of a link `target`, or why it has none. Shared by every
/// reader of a markdown link's target, so a fragment, a scheme and a shape
/// are judged once (`project_parts` reads project files' links through it).
pub(crate) fn link_file_part(target: &str) -> LinkFilePart<'_> {
    // Scheme-bearing targets and bare fragments are out of scope: nothing on
    // the filesystem answers for them.
    if target.starts_with('#') || has_scheme(target) {
        return LinkFilePart::Elsewhere;
    }
    // A fragment on a relative target is stripped and the file part checked.
    let rel = target.split('#').next().unwrap_or("");
    if rel.is_empty() {
        return LinkFilePart::Elsewhere;
    }
    // A pattern is not a reference. A candidate containing `*` or `NNN` is
    // documentation naming a shape, and testing it against the filesystem
    // would manufacture findings out of prose.
    if is_shape(rel) {
        return LinkFilePart::Shape;
    }
    LinkFilePart::File(rel)
}

/// The directory a link's file part `rel` resolves against: the project root
/// `repo` for a root-absolute target, else `here`, the citing file's own
/// directory.
///
/// A markdown renderer resolves a root-absolute target against the
/// repository root, which is the same directory only when the project is the
/// repository's root; in a project in a subdirectory of its repository the
/// two differ, and the runtime keeps the project's.
pub(crate) fn link_base<'a>(rel: &str, here: &'a Path, repo: &'a Path) -> &'a Path {
    if rel.starts_with('/') { repo } else { here }
}

/// Decide what one link target is, and record it when it is broken.
fn classify(
    target: &str,
    (relative, line): (&str, usize),
    (here, repo, containment): (&Path, &Path, &Containment),
    result: &mut CorpusLinks,
) {
    let rel = match link_file_part(target) {
        LinkFilePart::Elsewhere => return,
        LinkFilePart::Shape => {
            result.shapes_skipped += 1;
            return;
        }
        LinkFilePart::File(rel) => rel,
    };
    // Resolution is **lexical**, against [`link_base`]. Never canonicalized:
    // canonicalization would make the result depend on symlinks, so the same
    // corpus would answer differently in two checkouts. A target that leaves
    // the base, lexically or through a link out of it, is reported and never
    // probed (`BE-INPUT-004`): the answer would depend on what lies outside
    // the checkout.
    let base = link_base(rel, here, repo);
    let target_path = lexical_join(base, rel);
    let reach = containment.judge(&target_path);
    if matches!(reach, Reach::Inside) && target_path.exists() {
        return;
    }
    // The one-directory-up hint is meaningless for a root-absolute target:
    // its base is fixed, so there is no depth to have got wrong.
    let deeper = lexical_join(base, &format!("../{rel}"));
    let guidance = if let Some(refusal) = reach.guidance(containment.subject) {
        refusal
    } else if !rel.starts_with('/')
        && matches!(containment.judge(&deeper), Reach::Inside)
        && deeper.exists()
    {
        format!("the target resolves one directory up — write `../{rel}`")
    } else {
        "confirm the target still exists; if a later spec removed it, name it in prose instead of \
         linking it"
            .to_string()
    };
    result.broken.push(BrokenCorpusLink {
        path: relative.to_string(),
        line,
        target: target.to_string(),
        guidance,
    });
}

/// The skip reason for a file or directory that is, or lies under, a symbolic
/// link resolving outside the [`Containment`]: never read, never listed.
const OUTWARD_LINK: &str = "outward-link";

/// The skip reason for a tracked markdown file whose path is not UTF-8: it
/// has no spelling a read can open, so it is named lossily and never read
/// (022 task 77).
const PATH_NOT_UTF8: &str = "path-not-utf8";

/// What a link, or a file, may reach: the repository's work tree when the
/// project sits in a git repository, else the project root. A project in a
/// subdirectory (spec 059) links up into its repository and a renderer
/// resolves those links, so the project root would make each one broken.
struct Containment {
    /// The base, spelled as the project root is, so a lexically joined target
    /// compares with it by whole components.
    root: PathBuf,
    /// `root` resolved through the shared link check; `None` when it cannot be
    /// resolved, which counts as leaving, since nothing under it can be judged.
    canonical: Option<PathBuf>,
    /// What the base is called in a finding.
    subject: &'static str,
}

/// Where a path lies against a [`Containment`].
enum Reach {
    /// Inside the base, with no link on the way resolving outside it.
    Inside,
    /// Outside the base lexically.
    Leaves,
    /// Passes through a symbolic link resolving outside the base, as the
    /// shared link check words it.
    ThroughLink(String),
}

impl Reach {
    /// The guidance for a path that does not stay inside, `None` for one that
    /// does.
    fn guidance(&self, subject: &str) -> Option<String> {
        match self {
            Reach::Inside => None,
            Reach::Leaves => Some(format!(
                "the target leaves the {subject}, so it resolves nowhere a reader of the corpus \
                 can follow and is not probed"
            )),
            Reach::ThroughLink(reason) => Some(format!(
                "the target passes through a symbolic link that resolves outside the {subject}, \
                 so its answer would depend on what lies outside the checkout; it is not \
                 followed ({reason})"
            )),
        }
    }
}

impl Containment {
    fn new(repo: &Path) -> Self {
        let (root, subject) = match super::ProjectRepository::discover(repo) {
            Ok(repository) => (repository.work_tree_root(repo), "repository"),
            Err(_) => (repo.to_path_buf(), "project"),
        };
        let canonical = super::canonical_base(&root).ok();
        Self {
            root,
            canonical,
            subject,
        }
    }

    /// Judge `path`, a lexically resolved path under or beside the base.
    fn judge(&self, path: &Path) -> Reach {
        let Ok(inside) = path.strip_prefix(&self.root) else {
            return Reach::Leaves;
        };
        let Some(canonical) = &self.canonical else {
            return Reach::Leaves;
        };
        let rel = inside
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        match super::check_links_on(&self.root, canonical, &rel) {
            Ok(()) => Reach::Inside,
            Err(super::PrimitiveError::InvalidPath { reason, .. }) => Reach::ThroughLink(reason),
            Err(other) => Reach::ThroughLink(other.to_string()),
        }
    }

    /// Whether `path` stays out of reach: outside the base, or on a link out.
    fn leaves(&self, path: &Path) -> bool {
        !matches!(self.judge(path), Reach::Inside)
    }
}

/// Whether `target` carries a URL scheme (`https:`, `mailto:`, …).
///
/// Matched structurally rather than against a list, so a scheme nobody
/// enumerated is still recognized. A Windows-style drive letter cannot be
/// confused for one: a scheme is at least two characters before the colon.
fn has_scheme(target: &str) -> bool {
    let Some(colon) = target.find(':') else {
        return false;
    };
    if colon < 2 {
        return false;
    }
    let head = &target[..colon];
    head.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.')
        && head.starts_with(|c: char| c.is_ascii_alphabetic())
}

/// Whether `rel` is a documentation shape rather than a path.
fn is_shape(rel: &str) -> bool {
    rel.contains("NNN")
        || rel.contains('{')
        || rel.contains('}')
        || rel.contains('*')
        || rel == "..."
        || rel.ends_with("/...")
}

/// Join `rel` onto `base` and resolve `.` / `..` **textually**.
///
/// `Path::join` alone leaves `..` in the path, and the filesystem would then
/// resolve it through whatever symlinks it crosses. Doing it lexically is what
/// makes the answer a property of the text rather than of the checkout.
pub(crate) fn lexical_join(base: &Path, rel: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for component in Path::new(rel).components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            other @ Component::Normal(_) => out.push(other.as_os_str()),
            // `.` contributes nothing, and a root or prefix component is
            // dropped rather than pushed: `PathBuf::push` of an absolute path
            // *replaces* the buffer, so pushing it would resolve `/foo`
            // against the filesystem root — while the caller has already
            // chosen the project root as the base.
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::primitives::git_fixture::track_bytes;
    use std::fs;
    use tempfile::tempdir;

    fn write(repo: &Path, rel: &str, body: &str) {
        let path = repo.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, body).unwrap();
    }

    /// A generated command copy under the *default* host config dir,
    /// assembled rather than written literally: the audit's hardcoded-path
    /// family reads runtime source for that literal, and it is right to —
    /// a literal here would have been the defect, not just its fixture.
    const GENERATED_COPY: &str = concat!(".cla", "ude/commands/ductus/x.md");

    fn run_at(repo: &Path) -> CorpusLinks {
        compute(&CheckCorpusLinksArgs::default(), repo).unwrap()
    }

    #[test]
    fn a_link_to_a_missing_sibling_is_reported() {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\nSee [041](../041-gone/spec.md).\n",
        );
        let result = run_at(tmp.path());
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert_eq!(result.broken[0].path, "specs/042-demo/spec.md");
        assert_eq!(result.broken[0].line, 3);
        assert_eq!(result.broken[0].target, "../041-gone/spec.md");
        assert_eq!(result.guidance, "");
    }

    #[test]
    fn a_resolving_link_is_silent_and_the_file_is_named_as_examined() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/041-real/spec.md", "# Real\n");
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\nSee [041](../041-real/spec.md).\n",
        );
        let result = run_at(tmp.path());
        assert!(result.broken.is_empty(), "{:?}", result.broken);
        assert_eq!(result.skipped, [] as [CorpusLinkSkip; 0]);
        assert_eq!(result.examined.len(), 2);
    }

    #[test]
    fn a_depth_error_one_tier_deep_names_the_fix() {
        // The dominant class: a scenario lives one directory deeper than its
        // spec, so a sibling link written with one `../` too few renders fine
        // and resolves to nothing.
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/041-real/spec.md", "# Real\n");
        write(
            tmp.path(),
            "specs/042-demo/scenarios/thing.md",
            "# Thing\n\nSee [041](../041-real/spec.md).\n",
        );
        let result = run_at(tmp.path());
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert!(
            result.broken[0].guidance.contains("one directory up"),
            "{}",
            result.broken[0].guidance
        );
    }

    #[test]
    fn a_titled_link_is_examined_by_its_destination() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/041-real/spec.md", "# Real\n");
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\nSee [a](../041-real/spec.md \"t\") and [b](../041-gone/spec.md 'a)b') \
             and [c](../041-gone/other.md (t)).\n",
        );
        let result = run_at(tmp.path());
        let targets: Vec<&str> = result.broken.iter().map(|b| b.target.as_str()).collect();
        assert_eq!(
            targets,
            ["../041-gone/spec.md", "../041-gone/other.md"],
            "{:?}",
            result.broken
        );
    }

    #[test]
    fn link_targets_takes_the_destination_of_a_titled_link_only() {
        assert_eq!(link_targets("[a](x.md \"t\")"), ["x.md"]);
        assert_eq!(link_targets("[a](x.md 't' )"), ["x.md"]);
        assert_eq!(link_targets("[a](x.md (t))"), ["x.md"]);
        // Whitespace that is not destination-plus-title keeps being dropped.
        assert_eq!(link_targets("[a](x y)"), Vec::<&str>::new());
        assert_eq!(link_targets("[a](x.md \"unclosed)"), Vec::<&str>::new());
        assert_eq!(link_targets("[a](x.md \"t\" junk)"), Vec::<&str>::new());
    }

    #[test]
    fn a_link_quoted_in_an_inline_code_span_is_not_a_link() {
        // Load-bearing, not tidy: documentation that discusses linking quotes
        // link syntax constantly, always inside a span.
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\nWrite `[label](../NNN-slug/spec.md)` to cite a sibling.\n",
        );
        let result = run_at(tmp.path());
        assert!(result.broken.is_empty(), "{:?}", result.broken);
        // Stripped before matching, so it never reaches the shape counter
        // either — the span is the earlier of the two guards.
        assert_eq!(result.shapes_skipped, 0);
    }

    #[test]
    fn a_link_inside_a_fenced_block_is_not_checked() {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\n```text\n[gone](../041-gone/spec.md)\n```\n",
        );
        assert_eq!(run_at(tmp.path()).broken, [] as [BrokenCorpusLink; 0]);
    }

    #[test]
    fn a_link_inside_a_longer_fence_holding_a_shorter_one_is_not_checked() {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\n````md\n```text\n[gone](../041-gone/spec.md)\n```\n[also](../041-also/spec.md)\n````\n\n[after](../041-after/spec.md)\n",
        );
        let result = run_at(tmp.path());
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert_eq!(result.broken[0].target, "../041-after/spec.md");
    }

    #[test]
    fn a_blockquoted_broken_link_is_still_broken() {
        // The blockquote exemption belongs to derive-dependencies, where it
        // decides whether a link induces an *edge*. A sunset banner's link
        // still has to resolve, so this scanner must not inherit that skip.
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\n> **Sunset ([043](../043-gone/spec.md)):** removed.\n",
        );
        let result = run_at(tmp.path());
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert_eq!(result.broken[0].target, "../043-gone/spec.md");
    }

    #[test]
    fn frontmatter_is_skipped_and_line_numbers_still_count_from_the_top() {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "---\nstatus: done\n---\n\n# Demo\n\n[gone](../041-gone/spec.md)\n",
        );
        let result = run_at(tmp.path());
        assert_eq!(result.broken.len(), 1);
        assert_eq!(result.broken[0].line, 7);
    }

    #[test]
    fn an_absent_spec_root_is_guidance_not_a_clean_verdict() {
        // The QUAL-CLAIM-001 case: a check that could not run must never be
        // indistinguishable from one that passed.
        let tmp = tempdir().unwrap();
        let result = run_at(tmp.path());
        assert_eq!(result.broken, [] as [BrokenCorpusLink; 0]);
        assert_eq!(result.examined, [] as [String; 0]);
        assert!(
            result.guidance.contains("could not be listed"),
            "{}",
            result.guidance
        );
    }

    #[test]
    fn an_empty_spec_root_is_guidance_not_a_clean_verdict() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs")).unwrap();
        let result = run_at(tmp.path());
        assert_eq!(result.broken, [] as [BrokenCorpusLink; 0]);
        assert!(
            result.guidance.contains("looked at nothing"),
            "{}",
            result.guidance
        );
    }

    #[test]
    fn schemes_and_bare_fragments_are_out_of_scope() {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\n[a](https://example.com/x.md) [b](mailto:x@example.com) [c](#heading)\n",
        );
        let result = run_at(tmp.path());
        assert!(result.broken.is_empty(), "{:?}", result.broken);
    }

    #[test]
    fn a_fragment_on_a_relative_target_is_stripped_and_the_file_part_checked() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/041-real/spec.md", "# Real\n");
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\n[ok](../041-real/spec.md#motivation) [no](../041-gone/spec.md#x)\n",
        );
        let result = run_at(tmp.path());
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert_eq!(result.broken[0].target, "../041-gone/spec.md#x");
    }

    #[test]
    fn a_shape_is_counted_rather_than_tested() {
        // A pattern is not a reference; testing one against the filesystem
        // manufactures findings out of prose.
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\n[a](../NNN-slug/spec.md) [b](../{feature}/spec.md) [c](../*/spec.md)\n",
        );
        let result = run_at(tmp.path());
        assert!(result.broken.is_empty(), "{:?}", result.broken);
        assert_eq!(result.shapes_skipped, 3);
    }

    #[test]
    fn adopter_templates_are_excluded_by_construction_and_counted() {
        // A template's links resolve in a scaffolded feature directory, not in
        // the template's own, so a broken link there is the correct state.
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/templates/spec.md",
            "# {NNN}\n\n[plan](plan.md)\n",
        );
        let result = run_at(tmp.path());
        assert_eq!(result.broken, [] as [BrokenCorpusLink; 0]);
        assert_eq!(result.excluded_by_construction, 1);
        assert_eq!(result.examined, [] as [String; 0]);
        // A zero `examined-count` is not a clean corpus, and the result says so.
        assert_ne!(result.guidance, "");
    }

    #[test]
    fn resolution_is_lexical_so_a_parent_hop_is_textual() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/041-real/scenarios/x.md", "# X\n");
        write(
            tmp.path(),
            "specs/042-demo/scenarios/y.md",
            "# Y\n\n[x](../../041-real/scenarios/x.md)\n",
        );
        let result = run_at(tmp.path());
        assert!(result.broken.is_empty(), "{:?}", result.broken);
    }

    #[test]
    fn a_configured_spec_root_is_walked_rather_than_an_assumed_specs() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[paths]\nspecs-root = \"requirements\"\n",
        )
        .unwrap();
        write(
            tmp.path(),
            "requirements/042-demo/spec.md",
            "# Demo\n\n[gone](../041-gone/spec.md)\n",
        );
        let result = run_at(tmp.path());
        assert_eq!(result.specs_root, "requirements");
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
    }

    #[test]
    fn a_root_absolute_target_resolves_against_the_project_root() {
        // At the repository's root, what a markdown renderer does with
        // `/specs/...`. Resolving it against the *filesystem* root instead
        // would report every one of them broken, or — worse on a machine that
        // happens to have the path — report a link to somewhere outside the
        // repo as fine.
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/041-real/spec.md", "# Real\n");
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\n[ok](/specs/041-real/spec.md) [no](/specs/041-gone/spec.md)\n",
        );
        let result = run_at(tmp.path());
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert_eq!(result.broken[0].target, "/specs/041-gone/spec.md");
        // The depth hint is meaningless for a fixed base, so it is not given.
        assert!(
            !result.broken[0].guidance.contains("one directory up"),
            "{}",
            result.broken[0].guidance
        );
    }

    #[test]
    fn a_directory_below_the_depth_cap_is_recorded_as_skipped() {
        // Plain nesting reaches the cap, which bounds depth for any tree the
        // visited set does not (a loop is bounded by that set, not the cap): what matters is that the walk says
        // what it did not examine rather than dying, or quietly returning a
        // partial result that reads as clean.
        let tmp = tempdir().unwrap();
        let mut deep = String::from("specs");
        for _ in 0..(super::MAX_WALK_DEPTH + 2) {
            deep.push_str("/d");
        }
        write(tmp.path(), &format!("{deep}/spec.md"), "# Deep\n");
        let result = run_at(tmp.path());
        assert!(
            result
                .skipped
                .iter()
                .any(|s| s.reason == "walk-depth-exceeded"),
            "{:?}",
            result.skipped
        );
    }

    #[cfg(unix)]
    fn corpus_with_up_links(links: &[&str]) -> tempfile::TempDir {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\n[no](../041-gone/spec.md)\n",
        );
        for link in links {
            std::os::unix::fs::symlink("../", tmp.path().join("specs/042-demo").join(link))
                .unwrap();
        }
        tmp
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_an_ancestor_examines_a_file_once() {
        let tmp = corpus_with_up_links(&["up"]);
        let result = run_at(tmp.path());
        assert_eq!(result.examined.len(), 1, "{:?}", result.examined);
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
    }

    #[cfg(unix)]
    #[test]
    fn two_links_to_an_ancestor_finish_with_the_same_counts() {
        let tmp = corpus_with_up_links(&["up", "up2"]);
        let result = run_at(tmp.path());
        assert_eq!(result.examined.len(), 1, "{:?}", result.examined);
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_an_unwalked_directory_in_the_base_is_still_followed() {
        // `a-link` sorts before `z-real`, so the file is examined under the
        // link's route, once.
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", "# Demo\n");
        write(tmp.path(), "specs/z-real/note.md", "# N\n\n[no](gone.md)\n");
        std::os::unix::fs::symlink("z-real", tmp.path().join("specs/a-link")).unwrap();
        let result = run_at(tmp.path());
        assert_eq!(result.examined.len(), 2, "{:?}", result.examined);
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert_eq!(result.broken[0].path, "specs/a-link/note.md");
    }

    #[test]
    fn the_repository_scope_reaches_files_the_spec_corpus_scope_cannot() {
        // The consolidation hazard, pinned. Family 26 delegates to this
        // primitive, and the cheap way to implement that delegation is to
        // call it with the default scope — which would silently narrow the
        // family's subject from the repository to the spec corpus. A smaller
        // subject nobody stated is `QUAL-CLAIM-001` in its purest form, and
        // it would not fail anything: the family would go on exiting 0 over
        // a fraction of its files.
        let tmp = tempdir().unwrap();
        let repo = git2::Repository::init(tmp.path()).unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", "# Demo\n");
        write(
            tmp.path(),
            "framework/commands/thing.md",
            "# Thing\n\n[gone](../nowhere/x.md)\n",
        );
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("specs/042-demo/spec.md")).unwrap();
        index
            .add_path(Path::new("framework/commands/thing.md"))
            .unwrap();
        index.write().unwrap();

        let corpus = compute(&CheckCorpusLinksArgs::default(), tmp.path()).unwrap();
        assert_eq!(corpus.scope, LinkScope::SpecCorpus);
        assert!(
            corpus.broken.is_empty(),
            "the spec-corpus scope must not reach framework/: {:?}",
            corpus.broken
        );

        let repository = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(repository.scope, LinkScope::Repository);
        assert_eq!(repository.broken.len(), 1, "{:?}", repository.broken);
        assert_eq!(repository.broken[0].path, "framework/commands/thing.md");
        assert!(
            repository.examined.len() > corpus.examined.len(),
            "the repository scope must examine strictly more: {} vs {}",
            repository.examined.len(),
            corpus.examined.len()
        );
    }

    #[test]
    fn the_repository_scope_reads_the_index_not_the_worktree() {
        // An untracked draft is not part of the corpus anyone is claiming
        // about, and a worktree walk would descend into build output.
        let tmp = tempdir().unwrap();
        let repo = git2::Repository::init(tmp.path()).unwrap();
        write(tmp.path(), "tracked.md", "# Tracked\n");
        write(
            tmp.path(),
            "untracked.md",
            "# Untracked\n\n[gone](./no.md)\n",
        );
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("tracked.md")).unwrap();
        index.write().unwrap();

        let result = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            tmp.path(),
        )
        .unwrap();
        assert!(
            result.broken.is_empty(),
            "an untracked file must not be examined: {:?}",
            result.broken
        );
        assert_eq!(result.examined, vec!["tracked.md".to_string()]);
    }

    /// A tracked markdown file whose path is not UTF-8 is never read and is
    /// skipped, named lossily, as `path-not-utf8`, so the scan does not read
    /// as clean; one under a generated-copy directory is excluded by
    /// construction instead, and a tracked file that is not markdown is no
    /// subject (022 task 77).
    #[test]
    fn a_tracked_markdown_path_that_is_not_utf8_is_skipped_unread() {
        let tmp = tempdir().unwrap();
        let repo = git2::Repository::init(tmp.path()).unwrap();
        write(tmp.path(), "tracked.md", "# Tracked\n");
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("tracked.md")).unwrap();
        index.write().unwrap();
        track_bytes(&repo, b"n\xf6tes.md");
        track_bytes(&repo, &[GENERATED_COPY.as_bytes(), b"\xff.md"].concat());
        track_bytes(&repo, b"caf\xe9.txt");

        let result = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.examined, vec!["tracked.md".to_string()]);
        assert_eq!(
            result.skipped,
            vec![CorpusLinkSkip {
                path: "n\u{FFFD}tes.md".into(),
                reason: PATH_NOT_UTF8.into(),
            }]
        );
        assert_eq!(result.excluded_by_construction, 1);
    }

    /// A project in a subdirectory of its repository, beside another project
    /// carrying a broken link. The project root was opened as the repository,
    /// which it is not, so the scope could not run; and the index names every
    /// file from the work tree. The project's own files are examined by their
    /// names, and the other project's are not its subject (spec 059).
    #[test]
    fn the_repository_scope_of_a_subdirectory_project_is_its_own_files() {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let (repo, project) = git_fixture::subdirectory_project(tmp.path());
        write(
            &project,
            "README.md",
            "# Proj\n\n[spec](specs/042-demo/spec.md)\n",
        );
        write(&project, "specs/042-demo/spec.md", "# Demo\n");
        write(
            tmp.path(),
            "other/doc.md",
            "# Other\n\n[gone](./nowhere.md)\n",
        );
        git_fixture::commit_all(&repo, "base");

        let result = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            &project,
        )
        .unwrap();
        assert!(result.guidance.is_empty(), "{}", result.guidance);
        assert_eq!(
            result.examined,
            vec![
                "README.md".to_string(),
                "specs/042-demo/spec.md".to_string()
            ]
        );
        assert!(result.skipped.is_empty(), "{:?}", result.skipped);
        assert!(result.broken.is_empty(), "{:?}", result.broken);
    }

    /// A subdirectory project that tracks no markdown, beside another project
    /// that does. The guidance names the subject that was empty — the
    /// project's tracked files — rather than the spec root, which the
    /// repository scope never walked.
    #[test]
    fn an_empty_repository_scope_names_its_own_subject() {
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let (repo, project) = git_fixture::subdirectory_project(tmp.path());
        write(tmp.path(), "other/doc.md", "# Other\n");
        git_fixture::commit_all(&repo, "base");

        let result = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            &project,
        )
        .unwrap();
        assert!(result.examined.is_empty(), "{:?}", result.examined);
        assert!(
            result
                .guidance
                .contains("among the project's tracked files"),
            "{}",
            result.guidance
        );
    }

    #[test]
    fn the_repository_scope_outside_a_git_repo_is_guidance_not_a_clean_verdict() {
        let tmp = tempdir().unwrap();
        write(tmp.path(), "specs/042-demo/spec.md", "# Demo\n");
        let result = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.examined, [] as [String; 0]);
        assert!(result.guidance.contains("git index"), "{}", result.guidance);
    }

    #[test]
    fn generated_copies_and_fixtures_are_excluded_only_on_the_repository_scope() {
        let tmp = tempdir().unwrap();
        let repo = git2::Repository::init(tmp.path()).unwrap();
        for rel in [
            GENERATED_COPY,
            "framework/templates/project/y.md",
            "runtime/tests/golden/z.md",
        ] {
            write(tmp.path(), rel, "# X\n\n[gone](../nowhere.md)\n");
        }
        let mut index = repo.index().unwrap();
        for rel in [
            GENERATED_COPY,
            "framework/templates/project/y.md",
            "runtime/tests/golden/z.md",
        ] {
            index.add_path(Path::new(rel)).unwrap();
        }
        index.write().unwrap();

        let result = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            tmp.path(),
        )
        .unwrap();
        assert!(result.broken.is_empty(), "{:?}", result.broken);
        // Counted, never silently dropped — the count is what makes the
        // verdict's scope legible.
        assert_eq!(result.excluded_by_construction, 3);
    }

    #[test]
    fn generated_reference_copies_are_excluded_and_the_rest_of_ductus_dir_is_not() {
        // A reference copy's `../constitution.md` link resolves only in an
        // adopter, where `.ductus/constitution.md` is installed beside it;
        // any other file under `.ductus/` is not generated and stays checked.
        // The sources under `framework/reference/` are what is checked in the
        // copies' place, so a broken link there is reported.
        let tmp = tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join(REFERENCE_SOURCES)).unwrap();
        let repo = git2::Repository::init(tmp.path()).unwrap();
        let mut index = repo.index().unwrap();
        for rel in [".ductus/reference/analyze.md", ".ductus/notes.md"] {
            write(
                tmp.path(),
                rel,
                "# X\n\n[constitution](../constitution.md)\n",
            );
            index.add_path(Path::new(rel)).unwrap();
        }
        let source = "framework/reference/analyze.md";
        write(tmp.path(), source, "# X\n\n[gone](../nowhere.md)\n");
        index.add_path(Path::new(source)).unwrap();
        index.write().unwrap();

        let result = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            tmp.path(),
        )
        .unwrap();
        let broken: Vec<&str> = result.broken.iter().map(|b| b.path.as_str()).collect();
        assert_eq!(broken, [".ductus/notes.md", source]);
        assert_eq!(
            result.examined,
            [".ductus/notes.md".to_string(), source.to_string()]
        );
        assert_eq!(result.excluded_by_construction, 1);
    }

    /// Without the sources, as in an adopter or the audit's synthetic
    /// adopter tree, the files under `.ductus/reference/` are the installed
    /// ones, not generated copies, so their links are checked.
    #[test]
    fn installed_reference_files_are_checked_where_there_are_no_sources() {
        let tmp = tempdir().unwrap();
        let repo = git2::Repository::init(tmp.path()).unwrap();
        let mut index = repo.index().unwrap();
        write(
            tmp.path(),
            ".ductus/reference/analyze.md",
            "# X\n\n[gone](../nowhere.md)\n",
        );
        index
            .add_path(Path::new(".ductus/reference/analyze.md"))
            .unwrap();
        index.write().unwrap();

        let result = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            tmp.path(),
        )
        .unwrap();
        let broken: Vec<&str> = result.broken.iter().map(|b| b.path.as_str()).collect();
        assert_eq!(broken, [".ductus/reference/analyze.md"]);
        assert_eq!(result.excluded_by_construction, 0);
    }

    #[test]
    fn every_agents_generated_copies_are_excluded_whatever_the_sessions_agent() {
        // This repository commits Claude's and Pi's copies; a session of
        // either agent reported the other's links, broken by construction.
        let copies = [GENERATED_COPY, ".pi/prompts/ductus-x.md"];
        for session_dir in AGENT_CONFIG_DIRS {
            let tmp = tempdir().unwrap();
            let repo = git2::Repository::init(tmp.path()).unwrap();
            write(
                tmp.path(),
                ".ductus/session.toml",
                &format!("cli-config-dir = \"{session_dir}\"\n"),
            );
            let mut index = repo.index().unwrap();
            for rel in copies {
                write(tmp.path(), rel, "# X\n\n[gone](../nowhere.md)\n");
                index.add_path(Path::new(rel)).unwrap();
            }
            // A dot-directory no agent owns is not a generated copy.
            write(tmp.path(), ".github/x.md", "# X\n\n[gone](../nowhere.md)\n");
            index.add_path(Path::new(".github/x.md")).unwrap();
            index.write().unwrap();

            let result = compute(
                &CheckCorpusLinksArgs {
                    scope: LinkScope::Repository,
                },
                tmp.path(),
            )
            .unwrap();
            let broken: Vec<&str> = result.broken.iter().map(|b| b.path.as_str()).collect();
            assert_eq!(broken, [".github/x.md"], "session {session_dir}");
            assert_eq!(
                result.excluded_by_construction,
                u32::try_from(copies.len()).unwrap(),
                "session {session_dir}"
            );
        }
    }

    #[test]
    fn a_link_with_no_closing_paren_is_skipped_without_spinning() {
        let tmp = tempdir().unwrap();
        write(
            tmp.path(),
            "specs/042-demo/spec.md",
            "# Demo\n\n[unterminated](../041-gone/spec.md\n",
        );
        assert_eq!(run_at(tmp.path()).broken, [] as [BrokenCorpusLink; 0]);
    }

    /// A project `outer/project` beside `outer/x.md`, a file outside it.
    fn project_beside_a_file() -> (tempfile::TempDir, PathBuf) {
        let outer = tempdir().unwrap();
        let project = outer.path().join("project");
        fs::create_dir(&project).unwrap();
        write(outer.path(), "x.md", "# Outside\n");
        (outer, project)
    }

    #[test]
    fn a_target_that_leaves_the_project_lexically_is_broken_and_not_probed() {
        // `BE-INPUT-004`: `../../../x.md` from `specs/042-demo/` is the file
        // beside the project, which exists; it must not answer.
        let (_outer, project) = project_beside_a_file();
        write(
            &project,
            "specs/042-demo/spec.md",
            "# Demo\n\n[out](../../../x.md)\n",
        );
        let result = run_at(&project);
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert!(
            result.broken[0].guidance.contains("leaves the project"),
            "{}",
            result.broken[0].guidance
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_target_through_a_link_out_of_the_project_is_broken_and_not_followed() {
        let (outer, project) = project_beside_a_file();
        write(outer.path(), "shared/data.md", "# Data\n");
        std::os::unix::fs::symlink(outer.path().join("shared"), project.join("shared")).unwrap();
        write(
            &project,
            "specs/042-demo/spec.md",
            "# Demo\n\n[out](../../shared/data.md)\n",
        );
        let result = run_at(&project);
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert!(
            result.broken[0].guidance.contains("symbolic link")
                && result.broken[0].guidance.contains("`shared`"),
            "{}",
            result.broken[0].guidance
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_that_stays_inside_the_project_is_followed() {
        let (_outer, project) = project_beside_a_file();
        write(&project, "docs/real/data.md", "# Data\n");
        std::os::unix::fs::symlink(project.join("docs/real"), project.join("alias")).unwrap();
        write(
            &project,
            "specs/042-demo/spec.md",
            "# Demo\n\n[in](../../alias/data.md)\n",
        );
        let result = run_at(&project);
        assert!(result.broken.is_empty(), "{:?}", result.broken);
    }

    #[cfg(unix)]
    #[test]
    fn a_markdown_file_that_is_a_link_out_of_the_project_is_skipped_and_not_read() {
        // The file's own links are broken, and would be reported were it read.
        let (outer, project) = project_beside_a_file();
        write(outer.path(), "note.md", "# Note\n\n[gone](./nowhere.md)\n");
        write(&project, "specs/042-demo/spec.md", "# Demo\n");
        fs::create_dir_all(project.join("specs/043-linked")).unwrap();
        std::os::unix::fs::symlink(
            outer.path().join("note.md"),
            project.join("specs/043-linked/spec.md"),
        )
        .unwrap();
        let result = run_at(&project);
        assert_eq!(
            result.skipped,
            vec![CorpusLinkSkip {
                path: "specs/043-linked/spec.md".into(),
                reason: "outward-link".into(),
            }]
        );
        assert_eq!(result.examined, vec!["specs/042-demo/spec.md".to_string()]);
        assert!(result.broken.is_empty(), "{:?}", result.broken);
    }

    #[cfg(unix)]
    #[test]
    fn a_directory_that_is_a_link_out_of_the_project_is_skipped_and_not_listed() {
        let (outer, project) = project_beside_a_file();
        write(
            outer.path(),
            "linked/spec.md",
            "# Linked\n\n[gone](./nowhere.md)\n",
        );
        write(&project, "specs/042-demo/spec.md", "# Demo\n");
        std::os::unix::fs::symlink(
            outer.path().join("linked"),
            project.join("specs/043-linked"),
        )
        .unwrap();
        let result = run_at(&project);
        assert_eq!(
            result.skipped,
            vec![CorpusLinkSkip {
                path: "specs/043-linked".into(),
                reason: "outward-link".into(),
            }]
        );
        assert_eq!(result.examined, vec!["specs/042-demo/spec.md".to_string()]);
        assert!(result.broken.is_empty(), "{:?}", result.broken);
    }

    /// A spec root that is itself a link out of the project is not listed, so
    /// the names it holds are not recorded: one skip names the root, and the
    /// scan reads as partially examined, never as a corpus with nothing broken.
    #[cfg(unix)]
    #[test]
    fn a_spec_root_that_is_a_link_out_of_the_project_is_skipped_and_not_listed() {
        let (outer, project) = project_beside_a_file();
        write(
            outer.path(),
            "neighbour/001-a/spec.md",
            "# A\n\n[gone](./nowhere.md)\n",
        );
        write(outer.path(), "neighbour/index.md", "# Index\n");
        std::os::unix::fs::symlink(outer.path().join("neighbour"), project.join("specs")).unwrap();
        let result = run_at(&project);
        assert_eq!(
            result.skipped,
            vec![CorpusLinkSkip {
                path: "specs".into(),
                reason: "outward-link".into(),
            }],
            "no entry of the linked root is named"
        );
        assert!(result.examined.is_empty(), "{:?}", result.examined);
        assert!(result.broken.is_empty(), "{:?}", result.broken);
    }

    #[test]
    fn a_project_in_a_repository_subdirectory_resolves_a_link_into_its_repository() {
        // Spec 059: the base is the work tree's root, so a link up into the
        // repository resolves as a renderer resolves it, while one past the
        // repository is broken and says so.
        use crate::primitives::git_fixture;
        let tmp = tempdir().unwrap();
        let (_repo, project) = git_fixture::subdirectory_project(tmp.path());
        write(tmp.path(), "other/doc.md", "# Other\n");
        write(
            &project,
            "specs/042-demo/spec.md",
            "# Demo\n\n[in](../../../other/doc.md) [out](../../../../x.md)\n",
        );
        let result = run_at(&project);
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert_eq!(result.broken[0].target, "../../../../x.md");
        assert!(
            result.broken[0].guidance.contains("leaves the repository"),
            "{}",
            result.broken[0].guidance
        );
    }

    #[test]
    fn the_one_directory_up_hint_is_not_probed_outside_the_base() {
        // `x.md` beside the project exists, and `../x.md` from the project's
        // own README would find it: the hint must not be offered.
        let (_outer, project) = project_beside_a_file();
        let repo = git2::Repository::init(&project).unwrap();
        write(&project, "README.md", "# Proj\n\n[gone](x.md)\n");
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("README.md")).unwrap();
        index.write().unwrap();
        let result = compute(
            &CheckCorpusLinksArgs {
                scope: LinkScope::Repository,
            },
            &project,
        )
        .unwrap();
        assert_eq!(result.broken.len(), 1, "{:?}", result.broken);
        assert!(
            !result.broken[0].guidance.contains("one directory up"),
            "{}",
            result.broken[0].guidance
        );
    }

    /// The framework's reference sources are probed through no link leaving
    /// the base: a `framework/reference` that is one does not make this a
    /// framework checkout, so the installed references stay examined
    /// (`BE-INPUT-004`; 022 task 42).
    #[cfg(unix)]
    #[test]
    fn a_reference_sources_directory_linked_outside_is_not_probed() {
        let args = CheckCorpusLinksArgs {
            scope: LinkScope::Repository,
        };
        let installed = |tmp: &tempfile::TempDir| {
            std::fs::create_dir_all(tmp.path().join(".ductus/reference")).unwrap();
            std::fs::write(
                tmp.path().join(".ductus/reference/x.md"),
                "[gone](missing.md)\n",
            )
            .unwrap();
            let repository = git2::Repository::init(tmp.path()).unwrap();
            crate::primitives::git_fixture::commit_all(&repository, "seed");
        };

        let tmp = tempfile::TempDir::new().unwrap();
        std::fs::create_dir_all(tmp.path().join(REFERENCE_SOURCES)).unwrap();
        installed(&tmp);
        let result = compute(&args, tmp.path()).unwrap();
        assert_eq!(result.excluded_by_construction, 1, "{result:?}");

        let tmp = tempfile::TempDir::new().unwrap();
        let _outside = crate::primitives::outward::dir(tmp.path(), REFERENCE_SOURCES, |_| {});
        installed(&tmp);
        let result = compute(&args, tmp.path()).unwrap();
        assert_eq!(result.excluded_by_construction, 0, "{result:?}");
    }
}

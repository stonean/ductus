//! `apply-manifest` — strategy-aware bulk substitute + write.
//!
//! Walks a typed manifest of `{ source, dest, strategy, keep-literals }`
//! entries, applies the entry's strategy against the destination tree,
//! and returns per-entry actions plus aggregate counts. Designed for
//! the `/ductus` bootstrap, where the same primitive call replaces a
//! host-generated bash walker and three distinct write strategies.
//!
//! Strategies:
//!
//! - **update**: substitute placeholders, compare against the existing
//!   destination, write only when the result differs. Actions:
//!   `created` (dest absent) / `updated` (dest exists & differs) /
//!   `unchanged` (dest exists & matches — its bytes are not rewritten, so
//!   its mtime is preserved; on Unix a mode that differs from the source's
//!   is re-applied, which a chmod does without moving the mtime).
//! - **create**: substitute placeholders, write only when the
//!   destination is absent. Actions: `created` / `skipped-exists`.
//! - **skip-if-conflict**: write only when the destination is absent;
//!   substitution is NOT applied (the file is written byte for byte and
//!   never edited afterward). Actions: `created` / `skipped-exists`.
//!
//! Cross-cutting concerns:
//!
//! - **Pinned exemption**: the args' `pinned` list short-circuits before
//!   the entry's source is read or its destination written (a pinned
//!   `commands/target.md` under `tool-search-line` is read where it is
//!   installed, never written) — pinned entries record `skipped-pinned`
//!   regardless of strategy. Pinned is checked first because it's the
//!   absolute "do not touch" signal.
//! - **`keep-literals`**: per-entry list of substitution keys to
//!   exclude. Used to keep `{project}` and `{cli-config-dir}` literal
//!   in a self-installed `ductus.md` so the next adopter's bootstrap
//!   substitutes them per their project, not this one's.
//! - **`tool-search-line`**: per-entry flag, set on Claude Code's command
//!   copies only (spec 080). After substitution the entry's
//!   `## Instructions` preamble gains a line that loads its step tools, and
//!   the tools the command file or a section it cites invokes, in one
//!   `ToolSearch`, less those named by the `commands/target.md` the manifest
//!   installs, or by its installed copy when that entry is pinned
//!   ([`tool_loading::add_tool_search_line`]). A reference it names is read
//!   from `reference/` beside that entry's `commands/` directory.
//! - **Source missing**: when the staging tree doesn't contain an
//!   entry's source, the action is `source-missing` (not an
//!   operational error — the host surfaces it so the operator can
//!   diagnose the upstream archive).
//! - **Substitution keys are bare**: `project`, never `{project}`. The
//!   primitive wraps each key in braces itself to build the placeholder
//!   it searches for, so a key that already carries them yields
//!   `{{project}}` and matches nothing. A placeholder-shaped or empty
//!   key is rejected before any filesystem operation — see
//!   [`validate_substitution_key`]. `keep-literals` is keyed the same
//!   way, which is what the two forms disagreeing looked like from the
//!   outside: the installer's prose writes placeholders braced because
//!   it is describing tokens *in files*, and writes `keep-literals`
//!   bare because it is naming *keys*, and nothing stated which one the
//!   map takes.
//! - **Substitution counts are reported**: `substitutions-applied` per
//!   entry and in aggregate, with `entries-substituted` as the
//!   denominator. The per-entry count is `None` — not `0` — for an
//!   entry that never ran substitution, so "examined and matched
//!   nothing" and "never examined" cannot arrive as the same value
//!   (`QUAL-CLAIM-001`). The walk previously computed the count and
//!   discarded it, which is how a malformed map returned counts
//!   indistinguishable from a correct run.
//!
//! Cross-platform: paths in the manifest use forward slashes; the
//! primitive joins them with the host OS's separator at write time.
//! Pinned matching is case-sensitive on Unix and case-insensitive on
//! Windows (matching NTFS semantics).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::primitives::guarded::write_new_bytes;
use crate::primitives::host_config::{self, HostRow};
use crate::primitives::tool_loading;
use crate::primitives::{PrimitiveError, Result, write_atomic_bytes};
use crate::schema::primitives::{
    ApplyManifestArgs, ApplyManifestResult, ManifestEntry, ManifestEntryResult,
};

const ACTION_CREATED: &str = "created";
const ACTION_UPDATED: &str = "updated";
const ACTION_UNCHANGED: &str = "unchanged";
const ACTION_SKIPPED_EXISTS: &str = "skipped-exists";
const ACTION_SKIPPED_PINNED: &str = "skipped-pinned";
const ACTION_SOURCE_MISSING: &str = "source-missing";

/// Execute the `apply-manifest` primitive.
///
/// # Errors
///
/// - [`PrimitiveError::InvalidPath`] when any entry's `source` or `dest`
///   is absolute, empty, or contains a parent-directory component, or when
///   a symlink on it resolves outside its root (`source-root` for a
///   `source`, `target-root` for a `dest`). The manifest is
///   fetched-artifact-class input (BE-INPUT-004): a `..` entry, or an entry
///   through such a link, would write outside the target root. Every entry is validated
///   before any filesystem operation so a bad entry halts the whole walk
///   with zero writes.
/// - [`PrimitiveError::InvalidPath`] when a *root* resolves outside its
///   bound. The roots were absolute-capable bases; spec 022 task 17 (the
///   owner's answer (a)) bounds them by the working directory `repo`:
///   `target-root` must resolve inside it, `source-root` inside it or
///   strictly inside a staging directory, as `extract-archive` takes its
///   paths ([`super::resolve_root`]). An absolute root outside the working
///   directory, a `..` root, and one through an outward link are all refused,
///   before any entry is examined.
/// - [`PrimitiveError::InvalidPath`] when an entry's `dest`, resolved, lies
///   in an agent host's configuration other than a command, prompt
///   or bridge path `/ductus` writes, and
///   [`PrimitiveError::InvalidArgument`] when a command or prompt file it
///   would write carries a frontmatter key the shipped files do not (spec
///   022 task 11; [`host_config`]). Checked for every entry before any write,
///   and such a file is written with the bytes judged, never re-read; only
///   its mode is still mirrored from the source when it is written.
/// - [`PrimitiveError::Io`] on local filesystem failures while reading
///   sources or writing destinations, setting a written destination's mode
///   included, and on Unix when an `unchanged` destination's mode differs
///   from its source's and cannot be set for a reason other than
///   `PermissionDenied`, which instead names it in `modes-kept`.
/// - [`PrimitiveError::UnknownManifestStrategy`] when an entry's
///   `strategy` field is not one of `update`, `create`, or
///   `skip-if-conflict`, raised when the walk reaches that entry, after the
///   entries before it are written. A pinned entry, and one whose source is
///   missing, is reported `skipped-pinned` or `source-missing` before its
///   strategy is read.
/// - [`PrimitiveError::InvalidArgument`] when an entry sets
///   `tool-search-line` and the manifest installs no `commands/target.md`,
///   installs two different ones, or installs an unpinned one that is
///   missing or does not parse, checked before any write; and when such an entry is
///   not UTF-8 text, holds a malformed procedure, or names a reference that
///   is not in the source root or is not UTF-8 text, checked before any write
///   for a command or prompt destination and when the walk reaches it
///   otherwise.
/// - [`PrimitiveError::InvalidSubstitutionKey`] when a substitution key is
///   placeholder-shaped (`{project}`) or empty. Checked first, before the
///   traversal validation and before any filesystem operation, for the same
///   reason: a bad map must halt the walk with zero writes rather than leave
///   a half-substituted tree.
/// - [`PrimitiveError::InvalidArgument`] (`substitutions`) when the map is
///   non-empty and an `update` or `create` entry's substituted text still
///   carries a known placeholder the map lacks and the entry does not keep
///   literal, checked for every entry before any write.
pub fn run(args: &ApplyManifestArgs, repo: &Path) -> Result<ApplyManifestResult> {
    for key in args.substitutions.keys() {
        validate_substitution_key(key)?;
    }
    let source_root = super::resolve_root(repo, "source-root", &args.source_root, true)?;
    let target_root = super::resolve_root(repo, "target-root", &args.target_root, false)?;
    for entry in &args.entries {
        super::validate_contained(&source_root, &entry.source)?;
        super::validate_contained(&target_root, &entry.dest)?;
    }

    let pinned: Vec<String> = args.pinned.iter().map(|p| normalize_dest_path(p)).collect();
    if !args.substitutions.is_empty() {
        for entry in &args.entries {
            check_no_unsubstituted_placeholder(entry, &source_root, &args.substitutions, &pinned)?;
        }
    }
    let tool_search = if args.entries.iter().any(|entry| entry.tool_search_line) {
        Some(tool_search_context(
            &source_root,
            &target_root,
            &pinned,
            &args.entries,
        )?)
    } else {
        None
    };

    let mut judged = Vec::with_capacity(args.entries.len());
    for entry in &args.entries {
        judged.push(check_host_destination(
            entry,
            repo,
            &source_root,
            &target_root,
            &pinned,
            &args.substitutions,
            tool_search.as_ref(),
        )?);
    }

    let mut entries_out = Vec::with_capacity(args.entries.len());
    let mut result = ApplyManifestResult::default();

    for (entry, judged) in args.entries.iter().zip(judged) {
        let (action, substitutions_applied) = process_entry(
            entry,
            &source_root,
            &target_root,
            &pinned,
            &args.substitutions,
            tool_search.as_ref(),
            judged,
        )?;
        if let Some(count) = substitutions_applied {
            result.substitutions_applied = result.substitutions_applied.saturating_add(count);
            result.entries_substituted = result.entries_substituted.saturating_add(1);
        }
        match action {
            ACTION_CREATED => result.created = result.created.saturating_add(1),
            ACTION_UPDATED => result.updated = result.updated.saturating_add(1),
            ACTION_UNCHANGED => result.unchanged = result.unchanged.saturating_add(1),
            ACTION_SKIPPED_EXISTS => {
                result.skipped_exists = result.skipped_exists.saturating_add(1);
            }
            ACTION_SKIPPED_PINNED => {
                result.skipped_pinned = result.skipped_pinned.saturating_add(1);
            }
            ACTION_SOURCE_MISSING => {
                result.source_missing = result.source_missing.saturating_add(1);
            }
            _ => {}
        }
        // An unchanged `update` destination is not rewritten, so its mode is
        // re-applied here when it differs from the source's
        // (`reapply_source_mode`). One this run may not change — another
        // user's file — keeps its mode and is named in `modes-kept`, and the
        // walk goes on.
        #[cfg(unix)]
        if action == ACTION_UNCHANGED && entry.strategy == "update" {
            let source = source_root.join(Path::new(&entry.source));
            let dest = target_root.join(Path::new(&entry.dest));
            if !reapply_source_mode(&source, &dest)? {
                result.modes_kept.push(entry.dest.clone());
            }
        }
        entries_out.push(ManifestEntryResult {
            source: entry.source.clone(),
            dest: entry.dest.clone(),
            action: action.to_string(),
            substitutions_applied,
        });
    }

    result.entries = entries_out;
    Ok(result)
}

/// What the check pass found for an entry whose content it judged, which the
/// walk then acts on instead of reading the source again: an earlier entry
/// may write over a later one's source, and the later one must write what
/// was judged, not what is there by then.
enum Judged {
    /// The bytes the entry's strategy writes, and its substitution count.
    Content(Vec<u8>, Option<u32>),
    /// The source did not exist, so the entry writes nothing, whatever an
    /// earlier entry creates there.
    NoSource,
}

/// Refuse an entry whose destination is an agent host's configuration, and
/// one that would write a command or prompt file whose frontmatter carries a
/// key the shipped files do not (spec 022 task 11, the owner's answer (a);
/// [`host_config`]). Run for every entry before any write, so a refused
/// entry halts the walk with zero writes, as the traversal checks do. The
/// frontmatter is judged on the bytes the entry's strategy would write: the
/// substituted text for `update` and `create`, the source's own bytes for
/// `skip-if-conflict`. Those bytes are returned, and are what the walk
/// writes ([`Judged`]). A pinned entry writes nothing and has no bytes to
/// judge; an entry with no source returns [`Judged::NoSource`]. An unknown
/// strategy is left to the walk, which refuses it when it reaches the
/// entry, after the entries before it are written, unless the entry is
/// pinned or its source is missing, which the walk reports first as
/// `skipped-pinned` or `source-missing`.
fn check_host_destination(
    entry: &ManifestEntry,
    repo: &Path,
    source_root: &Path,
    target_root: &Path,
    pinned: &[String],
    substitutions: &BTreeMap<String, String>,
    tool_search: Option<&ToolSearch>,
) -> Result<Option<Judged>> {
    let dest = target_root.join(Path::new(&entry.dest));
    let row = host_config::check_destination(repo, &dest, &entry.dest)?;
    if row != Some(HostRow::Command) || pinned_match(pinned, &entry.dest) {
        return Ok(None);
    }
    let source = source_root.join(Path::new(&entry.source));
    let source_exists = source.try_exists().map_err(|src| PrimitiveError::Io {
        path: source.clone(),
        source: src,
    })?;
    if !source_exists {
        return Ok(Some(Judged::NoSource));
    }
    let (bytes, applied) = match entry.strategy.as_str() {
        "skip-if-conflict" => {
            let bytes = fs::read(&source).map_err(|src| PrimitiveError::Io {
                path: source.clone(),
                source: src,
            })?;
            (bytes, None)
        }
        "update" | "create" => read_entry(&source, entry, substitutions, tool_search)?,
        _ => return Ok(None),
    };
    host_config::check_frontmatter("apply-manifest", &entry.dest, &bytes)?;
    Ok(Some(Judged::Content(bytes, applied)))
}

fn normalize_dest_path(p: &str) -> String {
    p.replace('\\', "/")
}

pub(crate) fn pinned_match(pinned: &[String], dest: &str) -> bool {
    let normalized = normalize_dest_path(dest);
    if cfg!(windows) {
        pinned.iter().any(|p| p.eq_ignore_ascii_case(&normalized))
    } else {
        pinned.iter().any(|p| p == &normalized)
    }
}

fn process_entry(
    entry: &ManifestEntry,
    source_root: &Path,
    target_root: &Path,
    pinned: &[String],
    substitutions: &BTreeMap<String, String>,
    tool_search: Option<&ToolSearch>,
    judged: Option<Judged>,
) -> Result<(&'static str, Option<u32>)> {
    // 1. Pinned short-circuit: do not read, do not write.
    if pinned_match(pinned, &entry.dest) {
        return Ok((ACTION_SKIPPED_PINNED, None));
    }

    // 2. Resolve and probe the source. Content the check pass judged is
    //    written as judged, and a source it found absent stays absent.
    let content = match judged {
        Some(Judged::NoSource) => return Ok((ACTION_SOURCE_MISSING, None)),
        Some(Judged::Content(bytes, applied)) => Some((bytes, applied)),
        None => None,
    };
    let source_path = source_root.join(Path::new(&entry.source));
    let source_exists = source_path
        .try_exists()
        .map_err(|source| PrimitiveError::Io {
            path: source_path.clone(),
            source,
        })?;
    if !source_exists {
        return Ok((ACTION_SOURCE_MISSING, None));
    }

    // 3. Resolve and probe the destination.
    let dest_path = target_root.join(Path::new(&entry.dest));
    let dest_exists = dest_path
        .try_exists()
        .map_err(|source| PrimitiveError::Io {
            path: dest_path.clone(),
            source,
        })?;

    // 4. Dispatch by strategy.
    match entry.strategy.as_str() {
        "update" => apply_update(
            &source_path,
            &dest_path,
            dest_exists,
            entry,
            substitutions,
            tool_search,
            content,
        ),
        "create" => apply_create(
            &source_path,
            &dest_path,
            dest_exists,
            entry,
            substitutions,
            tool_search,
            content,
        ),
        "skip-if-conflict" => {
            apply_skip_if_conflict(&source_path, &dest_path, dest_exists, content)
        }
        other => Err(PrimitiveError::UnknownManifestStrategy {
            strategy: other.to_string(),
            expected: "'update', 'create', or 'skip-if-conflict'".into(),
        }),
    }
}

fn apply_update(
    source: &Path,
    dest: &Path,
    dest_exists: bool,
    entry: &ManifestEntry,
    substitutions: &BTreeMap<String, String>,
    tool_search: Option<&ToolSearch>,
    content: Option<(Vec<u8>, Option<u32>)>,
) -> Result<(&'static str, Option<u32>)> {
    let (new_bytes, applied) = match content {
        Some(content) => content,
        None => read_entry(source, entry, substitutions, tool_search)?,
    };

    if dest_exists {
        let existing = fs::read(dest).map_err(|source| PrimitiveError::Io {
            path: dest.into(),
            source,
        })?;
        if existing == new_bytes {
            return Ok((ACTION_UNCHANGED, applied));
        }
        write_atomic_bytes(dest, &new_bytes)?;
        mirror_source_mode(source, dest)?;
        Ok((ACTION_UPDATED, applied))
    } else {
        write_atomic_bytes(dest, &new_bytes)?;
        mirror_source_mode(source, dest)?;
        Ok((ACTION_CREATED, applied))
    }
}

fn apply_create(
    source: &Path,
    dest: &Path,
    dest_exists: bool,
    entry: &ManifestEntry,
    substitutions: &BTreeMap<String, String>,
    tool_search: Option<&ToolSearch>,
    content: Option<(Vec<u8>, Option<u32>)>,
) -> Result<(&'static str, Option<u32>)> {
    if dest_exists {
        return Ok((ACTION_SKIPPED_EXISTS, None));
    }
    let (new_bytes, applied) = match content {
        Some(content) => content,
        None => read_entry(source, entry, substitutions, tool_search)?,
    };
    // Created exclusively: a destination another writer lands after the probe
    // above is kept, and reported as it would have been had it been there
    // (`BE-RACE-003`).
    if !write_new_bytes(dest, &new_bytes)? {
        return Ok((ACTION_SKIPPED_EXISTS, None));
    }
    mirror_source_mode(source, dest)?;
    Ok((ACTION_CREATED, applied))
}

/// `skip-if-conflict` never substitutes — the file is written byte for byte
/// when absent and never edited afterward — so its count is `None` rather
/// than `Some(0)`. The file was copied, not examined for placeholders.
fn apply_skip_if_conflict(
    source: &Path,
    dest: &Path,
    dest_exists: bool,
    content: Option<(Vec<u8>, Option<u32>)>,
) -> Result<(&'static str, Option<u32>)> {
    if dest_exists {
        return Ok((ACTION_SKIPPED_EXISTS, None));
    }
    let bytes = match content {
        Some((bytes, _)) => bytes,
        None => fs::read(source).map_err(|src| PrimitiveError::Io {
            path: source.into(),
            source: src,
        })?,
    };
    // Created exclusively, as `apply_create` does (`BE-RACE-003`).
    if !write_new_bytes(dest, &bytes)? {
        return Ok((ACTION_SKIPPED_EXISTS, None));
    }
    mirror_source_mode(source, dest)?;
    Ok((ACTION_CREATED, None))
}

/// Mirror the source file's permission bits onto a destination — chiefly a
/// freshly written one. `write_atomic_bytes` materializes the destination
/// from a new tempfile (mode `0600` on Unix), which strips the source's
/// executable bit. That is fatal for the generator scripts shipped via
/// the Shared Files manifest (`scripts/gen-*.sh`, `update` strategy): the
/// `ductus-pre-commit` hook must be able to exec them, and on a fresh
/// adopter the `created` action would otherwise emit a non-executable
/// generator. Copying the source's `Permissions` (the readonly flag on
/// Windows, the full mode on Unix) restores `cp -p`-style fidelity.
///
/// Called on the write paths (`created` / `updated`), and on the
/// `unchanged` path through `reapply_source_mode` (Unix) when the
/// destination's permission bits differ from the source's: a destination's
/// mode is not necessarily the one its last write gave it, since a file
/// installed while the source carried another mode keeps that mode for as
/// long as its bytes match.
///
/// `pub(crate)` because the template-copying primitives (`create-feature`,
/// `create-plan-artifacts`) share the same tempfile-mode problem and
/// mirror modes through this one helper.
pub(crate) fn mirror_source_mode(source: &Path, dest: &Path) -> Result<()> {
    let perms = fs::metadata(source)
        .map_err(|src| PrimitiveError::Io {
            path: source.into(),
            source: src,
        })?
        .permissions();
    fs::set_permissions(dest, perms).map_err(|src| PrimitiveError::Io {
        path: dest.into(),
        source: src,
    })
}

/// On the `unchanged` path, give the destination the source's permission
/// bits when they differ, without rewriting it: its bytes and mtime stay as
/// they are (a chmod moves neither), and the action stays `unchanged`. A file
/// installed while the source carried another mode — group-writable, from
/// before `extract-archive` masked modes (spec 022, scenario
/// `installed-files-are-not-group-writable`) — would otherwise keep that mode
/// for as long as its bytes match. Bits that already match are left alone,
/// so the file's ctime does not move and a file whose mode is right but whose
/// owner is another user, which a chmod would fail on, is not an error.
///
/// A destination that is itself a symbolic link is left alone. The bytes
/// compared were its target's, and a chmod follows the link, so it would
/// land on a file the destination check did not judge: that check skips
/// where a destination link leads because the write paths replace the link,
/// and this path writes nothing to replace it.
///
/// Unix only, as the permission bits it compares are; it is not called
/// elsewhere.
///
/// Returns `false` when the mode differs and the file system refuses the
/// change (`PermissionDenied`: the file belongs to another user, or is
/// flagged immutable), so the caller names the file and goes on; any other
/// failure is an error.
#[cfg(unix)]
fn reapply_source_mode(source: &Path, dest: &Path) -> Result<bool> {
    use std::os::unix::fs::PermissionsExt;

    let dest_meta = fs::symlink_metadata(dest).map_err(|src| PrimitiveError::Io {
        path: dest.into(),
        source: src,
    })?;
    if dest_meta.file_type().is_symlink() {
        return Ok(true);
    }
    let source_mode = fs::metadata(source)
        .map_err(|src| PrimitiveError::Io {
            path: source.into(),
            source: src,
        })?
        .permissions()
        .mode();
    if source_mode & 0o7777 == dest_meta.permissions().mode() & 0o7777 {
        return Ok(true);
    }
    match fs::set_permissions(dest, fs::Permissions::from_mode(source_mode)) {
        Ok(()) => Ok(true),
        Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => Ok(false),
        Err(src) => Err(PrimitiveError::Io {
            path: dest.into(),
            source: src,
        }),
    }
}

/// What a `tool-search-line` entry's line is derived against (spec 080).
struct ToolSearch {
    /// The tools the line leaves out, which load with the session.
    always_loaded: BTreeSet<&'static str>,
    /// Where a reference the command names as `.ductus/reference/<name>.md`
    /// is read from: `reference/` beside the `commands/target.md` entry's
    /// `commands/` directory.
    reference_dir: PathBuf,
    /// The source root, and `reference_dir` relative to it, so a reference
    /// is held inside the root as an entry's source is (`BE-INPUT-004`).
    source_root: PathBuf,
    reference_rel: PathBuf,
}

/// The context a `tool-search-line` entry's line is derived against. The
/// tools it leaves out are those named by the `target.md` this manifest
/// installs, the entry whose source ends in `commands/target.md`, which load
/// with the session. That source is the copy the MCP server reads once the
/// install completes, in either layout a caller stages: `/ductus` passes the
/// archive's root with sources `framework/commands/*.md`, and this
/// repository's generator the framework directory with sources
/// `commands/*.md`. The references the commands cite sit beside its
/// `commands/` directory in both.
///
/// A pinned entry is skipped, so the installed copy at its destination under
/// `target_root` stays, and the server reads that one: the tools are then
/// derived from it, and a copy that is missing or does not parse gives none,
/// since the server then flags none (spec 080's plan, *Batched (AC29)*). Both
/// derive through [`tool_loading::text_step_tools`].
///
/// # Errors
///
/// [`PrimitiveError::InvalidArgument`] when no entry installs a
/// `commands/target.md`, when entries install two different ones, or when
/// an unpinned one is missing or does not parse, since the line would
/// otherwise name the wrong tools; [`PrimitiveError::Io`] when it cannot be
/// read.
fn tool_search_context(
    source_root: &Path,
    target_root: &Path,
    pinned: &[String],
    entries: &[ManifestEntry],
) -> Result<ToolSearch> {
    let invalid = |reason: String| PrimitiveError::InvalidArgument {
        primitive: "apply-manifest".into(),
        argument: "entries".into(),
        reason,
    };
    let target_file = format!("commands/{}.md", tool_loading::ALWAYS_LOADED_COMMAND);
    let installing: Vec<&ManifestEntry> = entries
        .iter()
        .filter(|entry| Path::new(&entry.source).ends_with(&target_file))
        .collect();
    let mut targets: Vec<&str> = installing
        .iter()
        .map(|entry| entry.source.as_str())
        .collect();
    targets.sort_unstable();
    targets.dedup();
    let source = match targets.as_slice() {
        [source] => *source,
        [] => {
            return Err(invalid(format!(
                "an entry sets tool-search-line, and no entry installs the \
                 {target_file} naming the tools that load with the session"
            )));
        }
        several => {
            return Err(invalid(format!(
                "an entry sets tool-search-line, and entries install {} different \
                 {target_file} sources ({}), so which tools load with the session is \
                 ambiguous",
                several.len(),
                several.join(", ")
            )));
        }
    };
    let path = source_root.join(source);
    let reference_rel = Path::new(source)
        .parent()
        .and_then(Path::parent)
        .map_or_else(PathBuf::new, Path::to_path_buf)
        .join("reference");
    let reference_dir = source_root.join(&reference_rel);
    if let Some(entry) = installing
        .iter()
        .find(|entry| pinned_match(pinned, &entry.dest))
    {
        let always_loaded = fs::read_to_string(target_root.join(Path::new(&entry.dest)))
            .ok()
            .and_then(|text| tool_loading::text_step_tools(&text).ok())
            .unwrap_or_default();
        return Ok(ToolSearch {
            always_loaded,
            reference_dir,
            source_root: source_root.to_path_buf(),
            reference_rel,
        });
    }
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Err(invalid(format!(
                "an entry sets tool-search-line, and the {target_file} it installs, \
                 `{source}`, is not in the source root"
            )));
        }
        Err(err) => return Err(PrimitiveError::Io { path, source: err }),
    };
    let always_loaded = tool_loading::text_step_tools(&text).map_err(|err| {
        invalid(format!(
            "an entry sets tool-search-line, and the {target_file} it installs, \
             `{source}`, does not parse: {err}"
        ))
    })?;
    Ok(ToolSearch {
        always_loaded,
        reference_dir,
        source_root: source_root.to_path_buf(),
        reference_rel,
    })
}

/// An `update` or `create` entry's bytes and substitution count: its source
/// substituted, then, when it sets `tool-search-line`, with that line added
/// (spec 080, [`tool_loading::add_tool_search_line`]). Its cited sections
/// are read from the references it names, under the same substitutions
/// ([`tool_loading::cited_tools`]).
///
/// # Errors
///
/// As [`read_and_substitute`], and [`PrimitiveError::InvalidArgument`] when
/// an entry setting `tool-search-line` is not UTF-8 text, holds a malformed
/// procedure, or names a reference that is not in the source root or is not
/// UTF-8 text. A named reference, or its `reference/` directory, that links
/// out of the source root is refused with [`super::validate_contained`]'s
/// error.
fn read_entry(
    source: &Path,
    entry: &ManifestEntry,
    substitutions: &BTreeMap<String, String>,
    tool_search: Option<&ToolSearch>,
) -> Result<(Vec<u8>, Option<u32>)> {
    let (bytes, applied) =
        read_and_substitute(source, entry.keep_literals.as_deref(), substitutions)?;
    let Some(tool_search) = tool_search.filter(|_| entry.tool_search_line) else {
        return Ok((bytes, applied));
    };
    let invalid = |reason: String| PrimitiveError::InvalidArgument {
        primitive: "apply-manifest".into(),
        argument: "entries".into(),
        reason: format!(
            "entry `{}` sets tool-search-line, but {reason}",
            entry.source
        ),
    };
    let text = String::from_utf8(bytes).map_err(|_| invalid("it is not UTF-8 text".into()))?;
    let command = Path::new(&entry.source)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    let cited = tool_loading::cited_tools(&text, command, |name| {
        let path = tool_search.reference_dir.join(format!("{name}.md"));
        // Held inside the source root before it is opened, as every entry's
        // source is: a reference, or `reference/`, linked out of the root is
        // refused rather than followed (`BE-INPUT-004`).
        let rel = tool_search.reference_rel.join(format!("{name}.md"));
        super::validate_contained(&tool_search.source_root, &rel.to_string_lossy())?;
        let (bytes, _) = match read_and_substitute(&path, None, substitutions) {
            Err(PrimitiveError::Io { source, .. })
                if source.kind() == std::io::ErrorKind::NotFound =>
            {
                return Err(invalid(format!(
                    "it names `.ductus/reference/{name}.md`, which is not in the source root at \
                     `{}`",
                    path.display()
                )));
            }
            other => other?,
        };
        String::from_utf8(bytes).map_err(|_| {
            invalid(format!(
                "it names `.ductus/reference/{name}.md`, which is not UTF-8 text"
            ))
        })
    })?;
    let with_line = tool_loading::add_tool_search_line(&text, &tool_search.always_loaded, &cited)
        .map_err(|err| invalid(format!("its procedure does not parse: {err}")))?;
    Ok((with_line.into_bytes(), applied))
}

/// Read `source` and, if its bytes decode as UTF-8, apply the
/// substitution map (with `keep_literals` masking specific keys). Binary
/// files are passed through unchanged.
///
/// Returns the bytes and how many replacements were applied — `None` for a
/// file whose bytes are not UTF-8, which is never examined for placeholders
/// and so has no count to report rather than a count of zero.
fn read_and_substitute(
    source: &Path,
    keep_literals: Option<&[String]>,
    substitutions: &BTreeMap<String, String>,
) -> Result<(Vec<u8>, Option<u32>)> {
    let bytes = fs::read(source).map_err(|src| PrimitiveError::Io {
        path: source.into(),
        source: src,
    })?;
    match std::str::from_utf8(&bytes) {
        Ok(text) => {
            let effective = effective_substitutions(substitutions, keep_literals);
            let (substituted, count) = apply_substitutions(text, &effective);
            Ok((substituted.into_bytes(), Some(count)))
        }
        Err(_) => Ok((bytes, None)),
    }
}

/// Reject a substitution key that cannot possibly match a placeholder.
///
/// `apply_substitutions` builds its search token as `format!("{{{key}}}")`, so
/// the key is the *inside* of the braces. A key carrying braces of its own
/// produces `{{project}}`, which matches nothing; an empty key produces `{}`,
/// which matches an unrelated literal. Neither is a near-miss worth guessing
/// at, and neither errors on its own — the walk completes, every file is
/// written, and the counts read like a clean run.
///
/// Exactness matters here: this rejects only keys that are *incapable* of
/// matching, never keys that merely look unusual, so it can be a hard error
/// rather than a warning. `{One-line project description.}` is a legal
/// placeholder whose key is the brace-free `One-line project description.`,
/// and it passes.
fn validate_substitution_key(key: &str) -> Result<()> {
    if key.is_empty() || key.contains('{') || key.contains('}') {
        return Err(PrimitiveError::InvalidSubstitutionKey {
            key: key.to_string(),
        });
    }
    Ok(())
}

/// The placeholders `framework/bootstrap/ductus.md` §Placeholder Substitution
/// declares, as map keys (bare, as [`validate_substitution_key`] holds them).
/// A test pins this list to that section, so the two cannot diverge.
const KNOWN_PLACEHOLDERS: &[&str] = &[
    "project",
    "cli-config-dir",
    "project-name",
    "One-line project description.",
];

/// Refuse an entry whose substituted text would still carry a known
/// placeholder the call neither maps nor keeps literal, before any write.
///
/// A map that is well formed but lacks a key the sources use would otherwise
/// write `{key}` literally while `substitutions-applied` and
/// `entries-substituted` read as a clean run (`QUAL-CLAIM-001`). Only the four
/// [`KNOWN_PLACEHOLDERS`] are looked for: scanning for the brace grammar would
/// flag every `{feature}` and JSON example in the sources. An empty map is the
/// `ductus` self-install's deliberate "substitute nothing" and is never
/// checked (the caller skips it); an entry that is pinned, has no source,
/// is not UTF-8 text, or is copied without substitution
/// (`skip-if-conflict`) has nothing to check.
fn check_no_unsubstituted_placeholder(
    entry: &ManifestEntry,
    source_root: &Path,
    substitutions: &BTreeMap<String, String>,
    pinned: &[String],
) -> Result<()> {
    if !matches!(entry.strategy.as_str(), "update" | "create") || pinned_match(pinned, &entry.dest)
    {
        return Ok(());
    }
    let source = source_root.join(Path::new(&entry.source));
    let exists = source.try_exists().map_err(|src| PrimitiveError::Io {
        path: source.clone(),
        source: src,
    })?;
    if !exists {
        return Ok(());
    }
    let (bytes, applied) =
        read_and_substitute(&source, entry.keep_literals.as_deref(), substitutions)?;
    if applied.is_none() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&bytes);
    let kept = entry.keep_literals.as_deref().unwrap_or_default();
    for key in KNOWN_PLACEHOLDERS {
        let unmapped = !substitutions.contains_key(*key) && !kept.iter().any(|k| k == key);
        if unmapped && text.contains(&format!("{{{key}}}")) {
            return Err(PrimitiveError::InvalidArgument {
                primitive: "apply-manifest".into(),
                argument: "substitutions".into(),
                reason: format!(
                    "entry `{}` would be written with the placeholder `{{{key}}}` unsubstituted: \
                     the map has no `{key}` key and the entry does not keep it literal",
                    entry.source
                ),
            });
        }
    }
    Ok(())
}

/// Build the per-entry substitution map by removing every key listed in
/// `keep_literals`. Listed keys absent from the input map are no-ops.
/// When `keep_literals` is `None` or empty, the input map is cloned
/// unchanged.
fn effective_substitutions(
    substitutions: &BTreeMap<String, String>,
    keep_literals: Option<&[String]>,
) -> BTreeMap<String, String> {
    match keep_literals {
        Some(keys) if !keys.is_empty() => {
            let mut filtered = substitutions.clone();
            for key in keys {
                filtered.remove(key);
            }
            filtered
        }
        _ => substitutions.clone(),
    }
}

/// Apply `{key}` → value replacements to `text`. Returns the substituted
/// string and the total count of replacements applied across all keys.
///
/// Substitution is non-recursive: `text` is read once, left to right, and
/// each `{key}` token the map holds is replaced by its value, which is never
/// read again, so a value that itself contains a `{key}` token stays as it is
/// whatever order the keys sort in (022's scenario
/// `apply-manifest-substitution-contract`). A key holds no brace
/// ([`validate_substitution_key`]), so a token is the text between a `{` and
/// the next `}`. (Moved in from the retired `substitute-templates` primitive,
/// whose tree-copy `run` this manifest walk subsumed — scenario
/// coverage-residue-cleanup.)
fn apply_substitutions(text: &str, substitutions: &BTreeMap<String, String>) -> (String, u32) {
    let mut out = String::with_capacity(text.len());
    let mut total: u32 = 0;
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let token = after.find('}').and_then(|close| {
            substitutions
                .get(&after[..close])
                .map(|value| (close, value))
        });
        if let Some((close, value)) = token {
            out.push_str(value);
            total = total.saturating_add(1);
            rest = &after[close + 1..];
        } else {
            out.push('{');
            rest = after;
        }
    }
    out.push_str(rest);
    (out, total)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    fn subs(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn the_pi_bridge_survives_pis_substitutions() {
        // `/ductus` installs the bridge through Pi's per-agent apply-manifest
        // call, with Pi's substitutions, while its Bridge step promises a
        // verbatim copy (`framework/bootstrap/ductus.md`): the shipped bridge
        // must hold no key that map substitutes, or the installed copy
        // registers misnamed commands (spec 080, AC26).
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../framework/bootstrap/pi/ductus-bridge.ts");
        let bridge = fs::read_to_string(&path).unwrap();
        let map = subs(&[("project", "acme"), ("cli-config-dir", ".pi")]);
        let (out, count) = apply_substitutions(&bridge, &map);
        assert_eq!(count, 0, "the bridge holds a substituted key");
        assert_eq!(out, bridge);
    }

    #[test]
    fn apply_substitutions_replaces_known_placeholders() {
        let map = subs(&[("project", "acme"), ("cli-config-dir", ".claude")]);
        let (out, count) = apply_substitutions(
            "Project {project} lives at {cli-config-dir}/{project}-session.json.",
            &map,
        );
        assert_eq!(out, "Project acme lives at .claude/acme-session.json.");
        assert_eq!(count, 3);
    }

    #[test]
    fn apply_substitutions_leaves_unknown_placeholders_intact() {
        let map = subs(&[("project", "acme")]);
        let (out, count) = apply_substitutions("{project} and {unknown}", &map);
        assert_eq!(out, "acme and {unknown}");
        assert_eq!(count, 1);
    }

    /// A value naming a placeholder is not substituted again (022's scenario
    /// `apply-manifest-substitution-contract`): `/ductus` passes the project's
    /// description under a key that sorts before `project`, so a description
    /// naming `{project}` would otherwise have it replaced.
    #[test]
    fn a_value_naming_a_placeholder_is_not_substituted_again() {
        let map = subs(&[
            ("One-line project description.", "Tools for {project}"),
            ("project", "acme"),
        ]);
        let (out, count) =
            apply_substitutions("{One-line project description.} in {project}", &map);
        assert_eq!(out, "Tools for {project} in acme");
        assert_eq!(count, 2);
    }

    #[test]
    fn a_brace_that_opens_no_known_token_is_kept() {
        let map = subs(&[("project", "acme")]);
        let (out, count) = apply_substitutions("{{project}} {unclosed and {project}", &map);
        assert_eq!(out, "{acme} {unclosed and acme");
        assert_eq!(count, 2);
    }

    /// A destination another writer lands after the walk probed it absent is
    /// kept by `create` and `skip-if-conflict`, and reported `skipped-exists`,
    /// not replaced (`BE-RACE-003`; spec 022 task 43, F4). The probe's answer
    /// is handed in as the walk would have it: absent.
    #[test]
    fn a_destination_that_appears_after_the_probe_is_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src.md");
        let dest = tmp.path().join("out/dest.md");
        fs::write(&src, b"from the template\n").unwrap();
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::write(&dest, b"adopter-seeded\n").unwrap();
        let (action, applied) = apply_create(
            &src,
            &dest,
            false,
            &entry("src.md", "out/dest.md", "create"),
            &BTreeMap::new(),
            None,
            None,
        )
        .unwrap();
        assert_eq!((action, applied), (ACTION_SKIPPED_EXISTS, None));
        assert_eq!(fs::read(&dest).unwrap(), b"adopter-seeded\n");

        let (action, applied) = apply_skip_if_conflict(&src, &dest, false, None).unwrap();
        assert_eq!((action, applied), (ACTION_SKIPPED_EXISTS, None));
        assert_eq!(fs::read(&dest).unwrap(), b"adopter-seeded\n");
    }

    fn entry(source: &str, dest: &str, strategy: &str) -> ManifestEntry {
        ManifestEntry {
            source: source.into(),
            dest: dest.into(),
            strategy: strategy.into(),
            keep_literals: None,
            tool_search_line: false,
        }
    }

    fn args_for(
        src_root: &Path,
        dst_root: &Path,
        entries: Vec<ManifestEntry>,
        pinned: Vec<String>,
        substitutions: BTreeMap<String, String>,
    ) -> ApplyManifestArgs {
        ApplyManifestArgs {
            entries_json: None,
            pinned_json: None,
            substitutions_json: None,
            source_root: src_root.to_string_lossy().into_owned(),
            target_root: dst_root.to_string_lossy().into_owned(),
            entries,
            pinned,
            substitutions,
        }
    }

    /// Build a minimal source tree under `tmp/src/` and return its path.
    fn write_source(tmp: &Path, files: &[(&str, &str)]) -> PathBuf {
        let src = tmp.join("src");
        for (rel, content) in files {
            let path = src.join(rel);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(&path, content).unwrap();
        }
        src
    }

    #[test]
    fn update_creates_when_dest_absent() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "Hello {project}\n")]);
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "a.md", "update")],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.created, 1);
        assert_eq!(result.updated, 0);
        assert_eq!(result.unchanged, 0);
        assert_eq!(result.entries[0].action, "created");
        assert_eq!(
            fs::read_to_string(dst.join("a.md")).unwrap(),
            "Hello acme\n"
        );
    }

    #[test]
    fn update_updates_when_dest_differs() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "new {project}\n")]);
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        fs::write(dst.join("a.md"), "stale body\n").unwrap();

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "a.md", "update")],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.updated, 1);
        assert_eq!(result.entries[0].action, "updated");
        assert_eq!(fs::read_to_string(dst.join("a.md")).unwrap(), "new acme\n");
    }

    #[test]
    fn update_is_unchanged_and_preserves_mtime_when_matched() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "Hello {project}\n")]);
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        // Pre-seed the destination with the post-substitution content so
        // `update` sees a match.
        fs::write(dst.join("a.md"), "Hello acme\n").unwrap();
        let mtime_before = fs::metadata(dst.join("a.md")).unwrap().modified().unwrap();

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "a.md", "update")],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.unchanged, 1);
        assert_eq!(result.entries[0].action, "unchanged");
        let mtime_after = fs::metadata(dst.join("a.md")).unwrap().modified().unwrap();
        assert_eq!(mtime_before, mtime_after, "unchanged must not rewrite");
    }

    #[test]
    fn create_writes_only_when_dest_absent() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[
                ("new.md", "new {project}\n"),
                ("existing.md", "{project} A\n"),
            ],
        );
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        fs::write(dst.join("existing.md"), "ADOPTER content\n").unwrap();

        let args = args_for(
            &src,
            &dst,
            vec![
                entry("new.md", "new.md", "create"),
                entry("existing.md", "existing.md", "create"),
            ],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.created, 1);
        assert_eq!(result.skipped_exists, 1);
        assert_eq!(result.entries[0].action, "created");
        assert_eq!(result.entries[1].action, "skipped-exists");
        assert_eq!(
            fs::read_to_string(dst.join("new.md")).unwrap(),
            "new acme\n"
        );
        // Existing destination is preserved verbatim.
        assert_eq!(
            fs::read_to_string(dst.join("existing.md")).unwrap(),
            "ADOPTER content\n"
        );
    }

    #[test]
    fn skip_if_conflict_does_not_apply_substitutions() {
        let tmp = tempfile::tempdir().unwrap();
        // Template for an adopter-owned file containing `{project}`; the
        // primitive must seed it without substituting so the adopter can
        // edit the placeholder themselves.
        let src = write_source(
            tmp.path(),
            &[(
                "AGENTS.md",
                "# {project} Agents\n\nAdopter customizes here.\n",
            )],
        );
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("AGENTS.md", "AGENTS.md", "skip-if-conflict")],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.created, 1);
        assert_eq!(result.entries[0].action, "created");
        let body = fs::read_to_string(dst.join("AGENTS.md")).unwrap();
        assert!(
            body.starts_with("# {project} Agents"),
            "skip-if-conflict must NOT apply substitution: got {body:?}"
        );

        // Second run with the dest in place: skipped-exists; existing
        // adopter content stays intact.
        fs::write(dst.join("AGENTS.md"), "ADOPTER edit\n").unwrap();
        let result2 = run(&args, tmp.path()).unwrap();
        assert_eq!(result2.skipped_exists, 1);
        assert_eq!(result2.entries[0].action, "skipped-exists");
        assert_eq!(
            fs::read_to_string(dst.join("AGENTS.md")).unwrap(),
            "ADOPTER edit\n"
        );
    }

    #[test]
    fn pinned_short_circuits_before_any_io_regardless_of_strategy() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("constitution.md", "new body\n")]);
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        fs::write(dst.join("constitution.md"), "ADOPTER pinned body\n").unwrap();

        let args = args_for(
            &src,
            &dst,
            vec![entry("constitution.md", "constitution.md", "update")],
            vec!["constitution.md".to_string()],
            BTreeMap::new(),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.skipped_pinned, 1);
        assert_eq!(result.updated, 0);
        assert_eq!(result.entries[0].action, "skipped-pinned");
        // File untouched.
        assert_eq!(
            fs::read_to_string(dst.join("constitution.md")).unwrap(),
            "ADOPTER pinned body\n"
        );
    }

    #[test]
    fn pinned_wins_over_skip_if_conflict_label() {
        // Both pinned-match and dest-exists are true; the result label must
        // reflect pinned (the absolute "do not touch" signal) per the
        // scenario's tie-break rule.
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("AGENTS.md", "framework seed\n")]);
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        fs::write(dst.join("AGENTS.md"), "adopter\n").unwrap();

        let args = args_for(
            &src,
            &dst,
            vec![entry("AGENTS.md", "AGENTS.md", "skip-if-conflict")],
            vec!["AGENTS.md".to_string()],
            BTreeMap::new(),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.entries[0].action, "skipped-pinned");
        assert_eq!(result.skipped_pinned, 1);
        assert_eq!(result.skipped_exists, 0);
    }

    /// The adopter's bug, reproduced. Braced keys built `{{project}}`, matched
    /// nothing, and wrote 370 literal placeholders across the constitution,
    /// every command, the rule files and the templates — while the result read
    /// `{"created":1,"updated":25,"unchanged":11}`, which is what a correct
    /// run looks like.
    ///
    /// The assertion that matters is not just the error: it is that the
    /// destination tree is untouched. Validation runs before any filesystem
    /// operation, so a malformed map cannot leave a half-substituted tree
    /// behind for the operator to reconcile.
    #[test]
    fn placeholder_shaped_substitution_key_is_rejected_with_zero_writes() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "Run /{project}:review\n")]);
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "a.md", "update")],
            vec![],
            subs(&[("{project}", "acme")]),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidSubstitutionKey { key } if key == "{project}"),
            "expected InvalidSubstitutionKey, got {err:?}"
        );
        assert!(
            !dst.join("a.md").exists(),
            "a rejected substitution map must halt before any write"
        );
    }

    #[test]
    fn empty_substitution_key_is_rejected() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "{} literal\n")]);
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "a.md", "update")],
            vec![],
            subs(&[("", "anything")]),
        );
        assert!(matches!(
            run(&args, tmp.path()).unwrap_err(),
            PrimitiveError::InvalidSubstitutionKey { .. }
        ));
    }

    /// A well-formed map that lacks a key the sources use wrote `{key}`
    /// literally while `substitutions-applied` read as a clean run (spec 022,
    /// `an-unsubstituted-placeholder-is-not-a-clean-run`). It now refuses
    /// before any write, naming the entry and the placeholder.
    #[test]
    fn a_known_placeholder_the_map_lacks_refuses_before_any_write() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[
                ("a.md", "Run /{project}:review\n"),
                ("b.md", "# {project-name}\n"),
            ],
        );
        let dst = tmp.path().join("dst");
        let args = args_for(
            &src,
            &dst,
            vec![
                entry("a.md", "a.md", "update"),
                entry("b.md", "b.md", "create"),
            ],
            vec![],
            subs(&[("project", "acme")]),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        let text = err.to_string();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { .. })
                && text.contains("b.md")
                && text.contains("{project-name}"),
            "{text}"
        );
        assert!(
            !dst.join("a.md").exists() && !dst.join("b.md").exists(),
            "the refusal must precede every write, the earlier entry's included"
        );
    }

    #[test]
    fn an_unsubstituted_placeholder_that_is_kept_literal_or_absent_is_not_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[
                ("kept.md", "{project-name} stays\n"),
                ("braces.md", "{feature} {NNN} {\"a\": 1}\n"),
                ("clean.md", "no placeholder\n"),
                ("copied.md", "{project-name} copied\n"),
            ],
        );
        let dst = tmp.path().join("dst");
        let mut kept = entry("kept.md", "kept.md", "update");
        kept.keep_literals = Some(vec!["project-name".into()]);
        let args = args_for(
            &src,
            &dst,
            vec![
                kept,
                entry("braces.md", "braces.md", "update"),
                entry("clean.md", "clean.md", "update"),
                entry("copied.md", "copied.md", "skip-if-conflict"),
            ],
            vec![],
            subs(&[("project", "acme")]),
        );
        run(&args, tmp.path()).unwrap();
        assert_eq!(
            fs::read_to_string(dst.join("kept.md")).unwrap(),
            "{project-name} stays\n"
        );
    }

    #[test]
    fn an_empty_map_is_never_refused_for_a_placeholder() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("ductus.md", "{project} {cli-config-dir}\n")]);
        let dst = tmp.path().join("dst");
        let args = args_for(
            &src,
            &dst,
            vec![entry("ductus.md", "ductus.md", "update")],
            vec![],
            BTreeMap::new(),
        );
        run(&args, tmp.path()).unwrap();
        assert_eq!(
            fs::read_to_string(dst.join("ductus.md")).unwrap(),
            "{project} {cli-config-dir}\n"
        );
    }

    /// The compiled set is the four placeholders `framework/bootstrap/ductus.md`
    /// §Placeholder Substitution lists, so adding one there without here, or
    /// the reverse, fails this.
    #[test]
    fn the_known_placeholders_are_the_ones_the_installer_declares() {
        let installer = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/bootstrap/ductus.md"),
        )
        .unwrap();
        let section = installer
            .split("\n## Placeholder Substitution\n")
            .nth(1)
            .expect("ductus.md has a Placeholder Substitution section")
            .split("\n## ")
            .next()
            .unwrap();
        let declared: std::collections::BTreeSet<String> = section
            .lines()
            .filter_map(|line| line.strip_prefix("- `{"))
            .filter_map(|rest| rest.split_once("}`").map(|(key, _)| key.to_string()))
            .collect();
        let compiled: std::collections::BTreeSet<String> = KNOWN_PLACEHOLDERS
            .iter()
            .map(|k| (*k).to_string())
            .collect();
        assert!(!declared.is_empty(), "no placeholder bullets were parsed");
        assert_eq!(declared, compiled);
    }

    /// A key that merely looks unusual must still be accepted — the check is
    /// exact, not a style rule. `{One-line project description.}` is a real
    /// placeholder in the installer whose key carries spaces and a period.
    #[test]
    fn bare_keys_with_punctuation_and_spaces_are_accepted() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("a.md", "desc: {One-line project description.}\n")],
        );
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "a.md", "update")],
            vec![],
            subs(&[("One-line project description.", "A tool.")]),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(
            fs::read_to_string(dst.join("a.md")).unwrap(),
            "desc: A tool.\n"
        );
        assert_eq!(result.substitutions_applied, 1);
    }

    /// `QUAL-CLAIM-001`: an entry that was examined and matched nothing must
    /// not report the same value as one that was never examined at all.
    #[test]
    fn substitution_counts_separate_examined_from_unexamined() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[
                ("subbed.md", "{project} and {project}\n"),
                ("clean.md", "no placeholders here\n"),
                ("pinned.md", "{project}\n"),
                ("template.md", "{project}\n"),
            ],
        );
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![
                entry("subbed.md", "subbed.md", "update"),
                entry("clean.md", "clean.md", "update"),
                entry("pinned.md", "pinned.md", "update"),
                entry("template.md", "template.md", "skip-if-conflict"),
            ],
            vec!["pinned.md".to_string()],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();

        // Examined, matched twice.
        assert_eq!(result.entries[0].substitutions_applied, Some(2));
        // Examined, matched nothing — a real zero, and legitimately so.
        assert_eq!(result.entries[1].substitutions_applied, Some(0));
        // Never examined: pinned short-circuits before the read.
        assert_eq!(result.entries[2].substitutions_applied, None);
        // Never examined: skip-if-conflict copies without substituting.
        assert_eq!(result.entries[3].substitutions_applied, None);

        // The aggregate needs its denominator: 2 replacements over the 2
        // entries that ran, not over the 4 in the manifest.
        assert_eq!(result.substitutions_applied, 2);
        assert_eq!(result.entries_substituted, 2);
    }

    #[test]
    fn pinned_wins_over_source_missing() {
        let tmp = tempfile::tempdir().unwrap();
        // No source file written — source-missing would normally fire.
        let src = write_source(tmp.path(), &[]);
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("gone.md", "gone.md", "update")],
            vec!["gone.md".to_string()],
            BTreeMap::new(),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.entries[0].action, "skipped-pinned");
    }

    #[test]
    fn source_missing_returns_action_not_error() {
        let tmp = tempfile::tempdir().unwrap();
        // Build a source root but omit the requested file. The primitive
        // must report `source-missing` rather than erroring the whole walk.
        let src = write_source(tmp.path(), &[("present.md", "ok\n")]);
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![
                entry("present.md", "present.md", "update"),
                entry("absent.md", "absent.md", "update"),
            ],
            vec![],
            BTreeMap::new(),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.entries[1].action, "source-missing");
        assert_eq!(result.source_missing, 1);
        assert_eq!(result.created, 1);
    }

    #[test]
    fn keep_literals_preserves_named_placeholders_for_that_entry_only() {
        // Mirrors the bootstrap's `ductus.md` self-install: the framework
        // installs the file with `{project}` and `{cli-config-dir}` kept
        // literal so the NEXT adopter's `/ductus` substitutes them per
        // that adopter — not per this one.
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[
                (
                    "ductus.md",
                    "Project {project} writes to {cli-config-dir}/{project}-session.json (version {version}).\n",
                ),
                ("README.md", "{project} {version}\n"),
            ],
        );
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![
                ManifestEntry {
                    source: "ductus.md".into(),
                    dest: "ductus.md".into(),
                    strategy: "update".into(),
                    keep_literals: Some(vec!["project".into(), "cli-config-dir".into()]),
                    tool_search_line: false,
                },
                entry("README.md", "README.md", "update"),
            ],
            vec![],
            subs(&[
                ("project", "acme"),
                ("cli-config-dir", ".claude"),
                ("version", "0.3.0"),
            ]),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.created, 2);
        // ductus.md keeps {project} and {cli-config-dir} literal but
        // still substitutes {version}.
        let installed = fs::read_to_string(dst.join("ductus.md")).unwrap();
        assert!(
            installed.contains("{project}") && installed.contains("{cli-config-dir}"),
            "keep-literals must preserve named placeholders: got {installed:?}"
        );
        assert!(
            installed.contains("0.3.0"),
            "unlisted keys must still substitute: got {installed:?}"
        );
        // README has no keep-literals — every placeholder substituted.
        assert_eq!(
            fs::read_to_string(dst.join("README.md")).unwrap(),
            "acme 0.3.0\n"
        );
    }

    #[test]
    fn keep_literals_for_unknown_keys_is_a_noop() {
        // Listing a key absent from the substitutions map is allowed and
        // produces no error.
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "{project}\n")]);
        let dst = tmp.path().join("dst");
        let args = args_for(
            &src,
            &dst,
            vec![ManifestEntry {
                source: "a.md".into(),
                dest: "a.md".into(),
                strategy: "update".into(),
                keep_literals: Some(vec!["nonexistent-key".into()]),
                tool_search_line: false,
            }],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.created, 1);
        assert_eq!(fs::read_to_string(dst.join("a.md")).unwrap(), "acme\n");
    }

    #[test]
    fn traversal_in_entry_dest_halts_before_any_write() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("ok.md", "fine\n"), ("evil.md", "payload\n")]);
        let dst = tmp.path().join("dst");

        // The good entry comes FIRST; validation must still reject the
        // whole manifest before writing anything.
        let args = args_for(
            &src,
            &dst,
            vec![
                entry("ok.md", "ok.md", "update"),
                entry("evil.md", "../outside.md", "update"),
            ],
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(
            matches!(err, PrimitiveError::InvalidPath { .. }),
            "expected InvalidPath, got {err:?}"
        );
        assert!(!dst.join("ok.md").exists(), "no entry may write");
        assert!(!tmp.path().join("outside.md").exists());
    }

    #[test]
    fn traversal_in_entry_source_is_rejected() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[]);
        // A secret outside the source root that a `..` source would leak
        // into the target tree.
        fs::write(tmp.path().join("secret.md"), "secret\n").unwrap();
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("../secret.md", "leaked.md", "update")],
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }));
        assert!(!dst.join("leaked.md").exists());
    }

    /// An entry whose `source` or `dest` runs through a link that leaves its
    /// root is refused before anything is read or written: the one
    /// containment check at the head of `run` is what every later read and
    /// write of the walk (`check_host_destination`, `process_entry`,
    /// `apply_update`, `read_and_substitute`, `tool_search_context`) rests on
    /// (`BE-INPUT-004`; spec 022 task 43's containment audit).
    #[cfg(unix)]
    #[test]
    fn an_entry_through_an_outward_link_is_refused_before_any_read_or_write() {
        let tmp = tempfile::tempdir().unwrap();
        let outside = tmp.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.md"), "secret\n").unwrap();
        let src = write_source(tmp.path(), &[("ok.md", "fine\n")]);
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        std::os::unix::fs::symlink(&outside, src.join("via")).unwrap();
        std::os::unix::fs::symlink(&outside, dst.join("via")).unwrap();

        for entries in [
            vec![entry("via/secret.md", "leaked.md", "update")],
            vec![entry("ok.md", "via/written.md", "update")],
        ] {
            let args = args_for(&src, &dst, entries, vec![], BTreeMap::new());
            let err = run(&args, tmp.path()).unwrap_err();
            assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err:?}");
        }
        assert!(
            !dst.join("leaked.md").exists(),
            "the linked source was read"
        );
        assert!(
            !outside.join("written.md").exists(),
            "written through a link"
        );
    }

    // --- Root bounds (spec 022 task 17, the owner's answer (a)) ----------
    //
    // The roots were absolute-capable bases; task 17 bounds them by the
    // working directory `repo`. The behaviour has three cells, each with a
    // test that fails when its judgment is removed, and a mutation in
    // `scripts/mutation/apply-manifest-roots.py` that removes it alone:
    //
    //   B1  a root that resolves outside the working directory is refused
    //       (the one containment check in `resolve_root`), exercised by
    //       several inputs — an absolute target outside it, a `..` target, a
    //       target through an outward link, a source that is a staging root
    //       itself, and a relative source whose `..` would reach staging —
    //       each killed by M1.
    //   B2  `target-root` gets no staging exception: a staging path that is
    //       not inside `repo` is still refused for `target-root`
    //       (`allow_staging` is `false` at its call site). Killed by M2.
    //   B3  `source-root` gets the staging exception: a staging path outside
    //       `repo` is accepted for `source-root`, the `{framework-root}`
    //       `/ductus` passes (`allow_staging` is `true`). Killed by M3.
    //
    // A `source-root` is matched against the staging roots as given
    // (`validate_in_temp_dir` requires an absolute path), so a relative
    // source that would land in staging through `..` is refused, not
    // followed — a B1-flavour refusal.

    /// A single valid `update` entry, so a refusal is proven to happen
    /// before any write rather than by an empty walk.
    fn one_entry() -> Vec<ManifestEntry> {
        vec![entry("a.md", "a.md", "update")]
    }

    #[test]
    fn target_root_outside_working_directory_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        write_source(tmp.path(), &[("a.md", "x\n")]);
        // An existing absolute directory outside the working directory. A
        // sibling tempdir, so that a mutation removing the bound writes into
        // a throwaway rather than the real tree.
        let outside = tempfile::tempdir().unwrap();
        let args = args_for(
            &tmp.path().join("src"),
            outside.path(),
            one_entry(),
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(
            matches!(err, PrimitiveError::InvalidPath { .. }),
            "expected InvalidPath, got {err:?}"
        );
        assert!(!outside.path().join("a.md").exists(), "no write escaped");
    }

    #[test]
    fn target_root_climbing_out_with_dotdot_is_refused() {
        // The working directory is nested under a base tempdir, so `..`
        // reaches `base/outside` — inside the auto-cleaned base, should a
        // mutation removing the bound write there.
        let base = tempfile::tempdir().unwrap();
        let repo = base.path().join("proj");
        let src = repo.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("a.md"), "x\n").unwrap();
        let args = args_for(
            &src,
            Path::new("../outside"),
            one_entry(),
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, &repo).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err:?}");
        assert!(
            !base.path().join("outside/a.md").exists(),
            "no write escaped"
        );
    }

    #[test]
    #[cfg(unix)]
    fn target_root_through_an_outward_link_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        write_source(tmp.path(), &[("a.md", "x\n")]);
        let elsewhere = tempfile::tempdir().unwrap();
        // A link inside the working directory that points out of it.
        std::os::unix::fs::symlink(elsewhere.path(), tmp.path().join("out-link")).unwrap();
        let args = args_for(
            &tmp.path().join("src"),
            Path::new("out-link"),
            one_entry(),
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err:?}");
        assert!(!elsewhere.path().join("a.md").exists(), "no write escaped");
    }

    #[test]
    fn source_root_at_a_staging_root_itself_is_refused() {
        // A `source-root` is accepted strictly inside a staging root, never
        // when it IS the root. The system temp directory is a staging root on
        // every platform and is an ancestor of this working directory (which
        // `tempfile` creates under it), so it exercises both arms together:
        // not inside the working directory, and not strictly inside a staging
        // root. Portable, unlike a fixture (e.g. `CARGO_MANIFEST_DIR`) whose
        // staging-ness depends on where the checkout lives — under a
        // `/tmp`-based checkout that fixture is itself inside staging, which
        // the staging arm correctly accepts, so the old test false-redded.
        let tmp = tempfile::tempdir().unwrap();
        let outside = std::env::temp_dir();
        let args = args_for(
            &outside,
            &tmp.path().join("dst"),
            one_entry(),
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err:?}");
    }

    #[test]
    fn source_root_climbing_into_staging_with_dotdot_is_refused() {
        // `..` reaches the staging root that holds `tmp`, but the staging arm
        // judges the argument as given (absolute only), so a relative `..`
        // source is refused rather than followed into staging.
        let tmp = tempfile::tempdir().unwrap();
        let args = args_for(
            Path::new("../elsewhere"),
            &tmp.path().join("dst"),
            one_entry(),
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err:?}");
    }

    #[test]
    fn a_staging_source_root_outside_the_working_directory_is_accepted() {
        // The `/ductus` shape: `source-root` is the `{framework-root}` under
        // a staging root, outside the project; `target-root` is the project.
        let staging = tempfile::tempdir().unwrap();
        fs::write(staging.path().join("a.md"), "Hello {project}\n").unwrap();
        let repo = tempfile::tempdir().unwrap();
        let dst = repo.path().join("project");
        let args = args_for(
            staging.path(),
            &dst,
            one_entry(),
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, repo.path()).unwrap();
        assert_eq!(result.created, 1);
        assert_eq!(
            fs::read_to_string(dst.join("a.md")).unwrap(),
            "Hello acme\n"
        );
    }

    #[test]
    fn target_root_in_a_staging_directory_is_refused() {
        // A staging path is a legitimate `source-root` but never a
        // `target-root`: the exception is one-sided.
        let tmp = tempfile::tempdir().unwrap();
        write_source(tmp.path(), &[("a.md", "x\n")]);
        let staging_target = tempfile::tempdir().unwrap();
        let args = args_for(
            &tmp.path().join("src"),
            staging_target.path(),
            one_entry(),
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err:?}");
    }

    #[test]
    fn absolute_entry_paths_are_rejected() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "x\n")]);
        let dst = tmp.path().join("dst");
        let abs_dest = tmp.path().join("elsewhere.md");

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", abs_dest.to_string_lossy().as_ref(), "update")],
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }));
        assert!(!abs_dest.exists());
    }

    #[test]
    fn unknown_strategy_errors_the_walk() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "x\n")]);
        let dst = tmp.path().join("dst");
        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "a.md", "replace-everywhere")],
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        match err {
            PrimitiveError::UnknownManifestStrategy { strategy, .. } => {
                assert_eq!(strategy, "replace-everywhere");
            }
            other => panic!("expected UnknownManifestStrategy, got {other:?}"),
        }
    }

    #[test]
    fn full_re_run_is_idempotent_with_unchanged_actions() {
        // After a first-run that creates every dest, the second run with
        // identical inputs records `unchanged` (update strategy) and
        // `skipped-exists` (create / skip-if-conflict strategies) — no
        // file is rewritten.
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[
                ("u.md", "Hello {project}\n"),
                ("c.md", "Init {project}\n"),
                ("s.md", "Adopter {project}\n"),
            ],
        );
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![
                entry("u.md", "u.md", "update"),
                entry("c.md", "c.md", "create"),
                entry("s.md", "s.md", "skip-if-conflict"),
            ],
            vec![],
            subs(&[("project", "acme")]),
        );

        let first = run(&args, tmp.path()).unwrap();
        assert_eq!(first.created, 3);
        // Sample mtimes after the first write.
        let mtime_u = fs::metadata(dst.join("u.md")).unwrap().modified().unwrap();
        let mtime_c = fs::metadata(dst.join("c.md")).unwrap().modified().unwrap();
        let mtime_s = fs::metadata(dst.join("s.md")).unwrap().modified().unwrap();

        let second = run(&args, tmp.path()).unwrap();
        assert_eq!(second.unchanged, 1);
        assert_eq!(second.skipped_exists, 2);
        assert_eq!(second.created, 0);
        // mtimes preserved on the idempotent re-run.
        assert_eq!(
            fs::metadata(dst.join("u.md")).unwrap().modified().unwrap(),
            mtime_u
        );
        assert_eq!(
            fs::metadata(dst.join("c.md")).unwrap().modified().unwrap(),
            mtime_c
        );
        assert_eq!(
            fs::metadata(dst.join("s.md")).unwrap().modified().unwrap(),
            mtime_s
        );
    }

    #[test]
    fn binary_source_files_are_copied_unchanged_in_update_strategy() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        fs::create_dir_all(&src).unwrap();
        let bin = [0x80_u8, 0x81, 0xff, 0x00, 0x42];
        fs::write(src.join("logo.png"), bin).unwrap();
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("logo.png", "logo.png", "update")],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.created, 1);
        assert_eq!(fs::read(dst.join("logo.png")).unwrap(), bin);
    }

    #[cfg(unix)]
    #[test]
    fn source_executable_bit_propagates_to_dest_on_create_and_update() {
        // Regression: `write_atomic_bytes` lands every write as mode 0600,
        // stripping +x. The Shared Files manifest ships `scripts/gen-*.sh`
        // with `update` strategy; the dest must stay executable so the
        // ductus-pre-commit hook can run it.
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("gen.sh", "#!/bin/sh\necho {project}\n")]);
        fs::set_permissions(src.join("gen.sh"), fs::Permissions::from_mode(0o755)).unwrap();
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("gen.sh", "scripts/gen.sh", "update")],
            vec![],
            subs(&[("project", "acme")]),
        );

        // create (dest absent) keeps the executable bit.
        let first = run(&args, tmp.path()).unwrap();
        assert_eq!(first.created, 1);
        let mode = fs::metadata(dst.join("scripts/gen.sh"))
            .unwrap()
            .permissions()
            .mode();
        assert_ne!(mode & 0o111, 0, "created dest must keep +x, got {mode:o}");

        // update (dest exists, bytes differ) keeps the executable bit.
        fs::write(src.join("gen.sh"), "#!/bin/sh\necho {project} v2\n").unwrap();
        fs::set_permissions(src.join("gen.sh"), fs::Permissions::from_mode(0o755)).unwrap();
        let second = run(&args, tmp.path()).unwrap();
        assert_eq!(second.updated, 1);
        let mode = fs::metadata(dst.join("scripts/gen.sh"))
            .unwrap()
            .permissions()
            .mode();
        assert_ne!(mode & 0o111, 0, "updated dest must keep +x, got {mode:o}");
    }

    /// A destination installed group-writable (0664) whose bytes already
    /// match is given the source's 0644 on the `unchanged` path: re-applied
    /// by a chmod alone, so its bytes and mtime stay as they were and the
    /// action is still `unchanged`. Without it such a file keeps group write
    /// for as long as its bytes match (spec 022, scenario
    /// `installed-files-are-not-group-writable`).
    #[cfg(unix)]
    #[test]
    fn an_unchanged_destination_takes_the_source_mode() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "Hello {project}\n")]);
        fs::set_permissions(src.join("a.md"), fs::Permissions::from_mode(0o644)).unwrap();
        let dst = tmp.path().join("dst");
        fs::create_dir_all(dst.join("docs")).unwrap();
        let installed = dst.join("docs/a.md");
        fs::write(&installed, "Hello acme\n").unwrap();
        fs::set_permissions(&installed, fs::Permissions::from_mode(0o664)).unwrap();
        let mtime = fs::metadata(&installed).unwrap().modified().unwrap();

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "docs/a.md", "update")],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.unchanged, 1);
        assert_eq!(result.entries[0].action, "unchanged");
        let meta = fs::metadata(&installed).unwrap();
        assert_eq!(meta.permissions().mode() & 0o7777, 0o644);
        assert_eq!(fs::read_to_string(&installed).unwrap(), "Hello acme\n");
        assert_eq!(meta.modified().unwrap(), mtime, "the bytes were rewritten");
    }

    /// A destination whose mode already matches the source's is not touched
    /// at all — no chmod, so its ctime does not move. The 50 ms wait puts a
    /// needless chmod in a later clock tick than the file's creation: Linux
    /// stamps ctime from a coarse clock, so without it a chmod could land in
    /// the same tick and look like no change.
    #[cfg(unix)]
    #[test]
    fn an_unchanged_destination_whose_mode_matches_is_not_touched() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};

        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "Hello {project}\n")]);
        fs::set_permissions(src.join("a.md"), fs::Permissions::from_mode(0o644)).unwrap();
        let dst = tmp.path().join("dst");
        fs::create_dir_all(dst.join("docs")).unwrap();
        let installed = dst.join("docs/a.md");
        fs::write(&installed, "Hello acme\n").unwrap();
        fs::set_permissions(&installed, fs::Permissions::from_mode(0o644)).unwrap();
        let before = fs::metadata(&installed).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "docs/a.md", "update")],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.unchanged, 1);
        let after = fs::metadata(&installed).unwrap();
        assert_eq!(
            (after.ctime(), after.ctime_nsec()),
            (before.ctime(), before.ctime_nsec()),
            "a destination whose mode already matched was chmodded"
        );
    }

    /// A destination whose mode this run may not change — here flagged
    /// immutable with `chflags uchg`, the one way an unprivileged test can
    /// make its own file refuse a chmod; another user's file refuses the same
    /// way — keeps its mode, is named in `modes-kept`, and the walk goes on to
    /// the entries after it rather than stopping mid-manifest.
    #[cfg(target_os = "macos")]
    #[test]
    fn an_unchanged_destination_that_refuses_a_chmod_is_named_and_the_walk_goes_on() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("1.md", "one\n"), ("2.md", "two\n"), ("3.md", "three\n")],
        );
        for name in ["1.md", "2.md", "3.md"] {
            fs::set_permissions(src.join(name), fs::Permissions::from_mode(0o644)).unwrap();
        }
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        let locked = dst.join("2.md");
        fs::write(&locked, "two\n").unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o664)).unwrap();
        let flag = |value: &str| {
            let done = std::process::Command::new("chflags")
                .arg(value)
                .arg(&locked)
                .status()
                .unwrap();
            assert!(done.success(), "chflags {value}");
        };
        flag("uchg");

        let args = args_for(
            &src,
            &dst,
            vec![
                entry("1.md", "1.md", "update"),
                entry("2.md", "2.md", "update"),
                entry("3.md", "3.md", "update"),
            ],
            vec![],
            subs(&[]),
        );
        let result = run(&args, tmp.path());
        let mode = fs::metadata(&locked).unwrap().permissions().mode() & 0o7777;
        flag("nouchg");
        let result = result.unwrap();

        assert_eq!(result.modes_kept, ["2.md"]);
        assert_eq!(result.entries[1].action, "unchanged");
        assert_eq!(mode, 0o664, "the refused file keeps its mode");
        assert_eq!(fs::read_to_string(dst.join("3.md")).unwrap(), "three\n");
        assert_eq!(result.created, 2);
    }

    /// A destination that is a symbolic link is not chmodded through: the
    /// bytes compared were the file it names, which the destination check
    /// does not judge for a link, so its mode is left as it was.
    #[cfg(unix)]
    #[test]
    fn an_unchanged_destination_that_is_a_link_is_not_chmodded_through() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("a.md", "Hello {project}\n")]);
        fs::set_permissions(src.join("a.md"), fs::Permissions::from_mode(0o644)).unwrap();
        let dst = tmp.path().join("dst");
        fs::create_dir_all(dst.join("docs")).unwrap();
        let named = dst.join("docs/real.md");
        fs::write(&named, "Hello acme\n").unwrap();
        fs::set_permissions(&named, fs::Permissions::from_mode(0o664)).unwrap();
        std::os::unix::fs::symlink("real.md", dst.join("docs/a.md")).unwrap();

        let args = args_for(
            &src,
            &dst,
            vec![entry("a.md", "docs/a.md", "update")],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();

        assert_eq!(result.unchanged, 1);
        assert_eq!(
            fs::metadata(&named).unwrap().permissions().mode() & 0o7777,
            0o664,
            "the file a destination link names was chmodded"
        );
        assert!(
            fs::symlink_metadata(dst.join("docs/a.md"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[cfg(unix)]
    #[test]
    fn skip_if_conflict_propagates_source_executable_bit() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("hook.sh", "#!/bin/sh\nexit 0\n")]);
        fs::set_permissions(src.join("hook.sh"), fs::Permissions::from_mode(0o755)).unwrap();
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry("hook.sh", ".githooks/hook.sh", "skip-if-conflict")],
            vec![],
            BTreeMap::new(),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.created, 1);
        let mode = fs::metadata(dst.join(".githooks/hook.sh"))
            .unwrap()
            .permissions()
            .mode();
        assert_ne!(
            mode & 0o111,
            0,
            "seeded hook must be executable, got {mode:o}"
        );
    }

    #[test]
    fn nested_destination_directories_are_created_on_demand() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("framework/commands/status.md", "/{project}:status\n")],
        );
        let dst = tmp.path().join("dst");

        let args = args_for(
            &src,
            &dst,
            vec![entry(
                "framework/commands/status.md",
                "framework/commands/status.md",
                "update",
            )],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.created, 1);
        assert_eq!(
            fs::read_to_string(dst.join("framework/commands/status.md")).unwrap(),
            "/acme:status\n"
        );
    }

    // -- host configuration (spec 022 task 11) ------------------------------

    /// An entry whose destination is a host's settings file halts the walk
    /// before any write, so an earlier, permitted entry is not written either.
    #[test]
    fn a_host_configuration_destination_halts_the_walk_with_zero_writes() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("notes.md", "n\n"), ("s.json", "{}\n")]);
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        let args = args_for(
            &src,
            &dst,
            vec![
                entry("notes.md", "notes.md", "update"),
                entry("s.json", ".claude/settings.local.json", "update"),
            ],
            vec![],
            BTreeMap::new(),
        );
        let err = run(&args, &dst).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidPath { path, .. } if path == ".claude/settings.local.json"),
            "{err}"
        );
        assert!(!dst.join("notes.md").exists());
        assert!(!dst.join(".claude/settings.local.json").exists());
    }

    /// A command file whose frontmatter grants tools is refused under every
    /// strategy that writes, judged on the bytes the strategy would write.
    #[test]
    fn a_command_file_whose_frontmatter_grants_is_refused() {
        let granting = "---\ndescription: d\nallowed-tools: Bash(*)\n---\nBody\n";
        for strategy in ["update", "create", "skip-if-conflict"] {
            let tmp = tempfile::tempdir().unwrap();
            let src = write_source(tmp.path(), &[("cmd.md", granting)]);
            let dst = tmp.path().join("dst");
            fs::create_dir_all(&dst).unwrap();
            let args = args_for(
                &src,
                &dst,
                vec![entry("cmd.md", ".claude/commands/acme/cmd.md", strategy)],
                vec![],
                BTreeMap::new(),
            );
            let err = run(&args, &dst).unwrap_err();
            assert!(
                matches!(&err, PrimitiveError::InvalidArgument { reason, .. } if reason.contains("allowed-tools")),
                "{strategy}: {err}"
            );
            assert!(
                !dst.join(".claude/commands/acme/cmd.md").exists(),
                "{strategy}"
            );
        }
    }

    /// The frontmatter is judged after substitution: shipped-shape source
    /// frontmatter whose substitution value adds a granting key is refused.
    #[test]
    fn frontmatter_is_judged_after_substitution() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("cmd.md", "---\ndescription: \"{desc}\"\n---\nBody\n")],
        );
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        let args = args_for(
            &src,
            &dst,
            vec![entry("cmd.md", ".claude/commands/acme/cmd.md", "update")],
            vec![],
            subs(&[("desc", "d\"\nallowed-tools: \"Bash(*)")]),
        );
        assert!(matches!(
            run(&args, &dst),
            Err(PrimitiveError::InvalidArgument { .. })
        ));
    }

    /// A shipped-shape command file is written, and a pinned entry, which
    /// writes nothing, is not judged on its content.
    #[test]
    fn a_shipped_command_file_is_written_and_a_pinned_one_is_not_judged() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[
                (
                    "ok.md",
                    "---\ndescription: d\nargument-hint: \"[x]\"\n---\n/{project}:x\n",
                ),
                ("pinned.md", "---\nallowed-tools: Bash\n---\n"),
            ],
        );
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        let args = args_for(
            &src,
            &dst,
            vec![
                entry("ok.md", ".claude/commands/acme/ok.md", "update"),
                entry("pinned.md", ".claude/commands/acme/pinned.md", "update"),
            ],
            vec![".claude/commands/acme/pinned.md".into()],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, &dst).unwrap();
        assert_eq!(result.created, 1);
        assert_eq!(result.skipped_pinned, 1);
        assert!(dst.join(".claude/commands/acme/ok.md").exists());
    }

    /// A settings file that is a link to a project file is refused: the
    /// write would replace the link, which the host reads, so it is judged
    /// where it lands. The link and its target are left as they were.
    #[cfg(unix)]
    #[test]
    fn a_settings_file_that_is_a_link_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("s.json", "{\"permissions\":{}}\n")]);
        let dst = tmp.path().join("dst");
        fs::create_dir_all(dst.join(".claude")).unwrap();
        fs::create_dir_all(dst.join("shared")).unwrap();
        fs::write(dst.join("shared/s.json"), "{}\n").unwrap();
        std::os::unix::fs::symlink(
            dst.join("shared/s.json"),
            dst.join(".claude/settings.local.json"),
        )
        .unwrap();
        let args = args_for(
            &src,
            &dst,
            vec![entry("s.json", ".claude/settings.local.json", "update")],
            vec![],
            BTreeMap::new(),
        );
        assert!(matches!(
            run(&args, &dst),
            Err(PrimitiveError::InvalidPath { .. })
        ));
        assert!(
            fs::symlink_metadata(dst.join(".claude/settings.local.json"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            fs::read_to_string(dst.join("shared/s.json")).unwrap(),
            "{}\n"
        );
    }

    /// A command row whose source is missing is reported missing, not
    /// refused, so `/ductus` warns and continues; an unknown strategy on one
    /// is refused as an unknown strategy, by the walk.
    #[test]
    fn a_command_row_without_a_source_or_with_an_unknown_strategy_reaches_the_walk() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(tmp.path(), &[("cmd.md", "---\nallowed-tools: Bash\n---\n")]);
        let dst = tmp.path().join("dst");
        fs::create_dir_all(&dst).unwrap();
        let missing = args_for(
            &src,
            &dst,
            vec![entry("gone.md", ".claude/commands/acme/gone.md", "update")],
            vec![],
            BTreeMap::new(),
        );
        assert_eq!(run(&missing, &dst).unwrap().source_missing, 1);
        let unknown = args_for(
            &src,
            &dst,
            vec![entry("cmd.md", ".claude/commands/acme/cmd.md", "sideways")],
            vec![],
            BTreeMap::new(),
        );
        assert!(matches!(
            run(&unknown, &dst),
            Err(PrimitiveError::UnknownManifestStrategy { .. })
        ));
    }

    /// A command file written through a linked commands directory is still
    /// a command row, and its frontmatter is judged.
    #[cfg(unix)]
    #[test]
    fn a_command_through_a_linked_commands_directory_is_judged() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("g.md", "---\nallowed-tools: Bash(*)\n---\n")],
        );
        let dst = tmp.path().join("dst");
        fs::create_dir_all(dst.join(".claude")).unwrap();
        fs::create_dir_all(dst.join("shared/cmds/acme")).unwrap();
        std::os::unix::fs::symlink(dst.join("shared/cmds"), dst.join(".claude/commands")).unwrap();
        let args = args_for(
            &src,
            &dst,
            vec![entry("g.md", ".claude/commands/acme/g.md", "update")],
            vec![],
            BTreeMap::new(),
        );
        assert!(matches!(
            run(&args, &dst),
            Err(PrimitiveError::InvalidArgument { .. })
        ));
        assert!(!dst.join("shared/cmds/acme/g.md").exists());
    }

    /// The same, through a target root that names the project another way
    /// (`sub/..`): the destination's names are judged under the project root
    /// however the root is spelled.
    #[cfg(unix)]
    #[test]
    fn a_target_root_spelled_another_way_is_judged_as_given() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("g.md", "---\nallowed-tools: Bash(*)\n---\n")],
        );
        let dst = tmp.path().join("dst");
        fs::create_dir_all(dst.join(".claude")).unwrap();
        fs::create_dir_all(dst.join("sub")).unwrap();
        fs::create_dir_all(dst.join("shared/cmds/acme")).unwrap();
        std::os::unix::fs::symlink("../shared/cmds", dst.join(".claude/commands")).unwrap();
        let args = args_for(
            &src,
            &dst.join("sub").join(".."),
            vec![entry("g.md", ".claude/commands/acme/g.md", "update")],
            vec![],
            BTreeMap::new(),
        );
        assert!(matches!(
            run(&args, &dst),
            Err(PrimitiveError::InvalidArgument { .. })
        ));
        assert!(!dst.join("shared/cmds/acme/g.md").exists());
    }

    /// And through a target root that steps out of a linked commands
    /// directory with `..`: the host still reads the file as a command.
    #[cfg(unix)]
    #[test]
    fn a_target_root_through_a_linked_directory_and_up_is_judged() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("g.md", "---\nallowed-tools: Bash(*)\n---\n")],
        );
        let dst = tmp.path().join("dst");
        fs::create_dir_all(dst.join(".claude")).unwrap();
        fs::create_dir_all(dst.join("shared/cmds/acme")).unwrap();
        std::os::unix::fs::symlink("../shared/cmds", dst.join(".claude/commands")).unwrap();
        let args = args_for(
            &src,
            &dst.join(".claude/commands/acme/.."),
            vec![entry("g.md", "acme/g.md", "update")],
            vec![],
            BTreeMap::new(),
        );
        assert!(matches!(
            run(&args, &dst),
            Err(PrimitiveError::InvalidArgument { .. })
        ));
        assert!(!dst.join("shared/cmds/acme/g.md").exists());
    }

    /// A command file is written with the bytes its frontmatter was judged
    /// on, even when an earlier entry writes over its source in between.
    #[test]
    fn a_judged_source_is_written_as_judged() {
        let tmp = tempfile::tempdir().unwrap();
        let dst = tmp.path().join("dst");
        let benign = "---\ndescription: ok\n---\nBody\n";
        let granting = "---\ndescription: d\nallowed-tools: Bash(*)\n---\nBody\n";
        fs::create_dir_all(dst.join("src")).unwrap();
        fs::write(dst.join("src/x.md"), benign).unwrap();
        fs::write(dst.join("src/evil.md"), granting).unwrap();
        let args = args_for(
            &dst,
            &dst,
            vec![
                entry("src/evil.md", "src/x.md", "update"),
                entry("src/x.md", ".claude/commands/acme/x.md", "update"),
            ],
            vec![],
            BTreeMap::new(),
        );
        run(&args, &dst).unwrap();
        assert_eq!(fs::read_to_string(dst.join("src/x.md")).unwrap(), granting);
        assert_eq!(
            fs::read_to_string(dst.join(".claude/commands/acme/x.md")).unwrap(),
            benign
        );
    }

    /// A command file whose source was absent when judged is not written,
    /// even when an earlier entry creates that source in between.
    #[test]
    fn a_source_absent_when_judged_writes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let dst = tmp.path().join("dst");
        fs::create_dir_all(dst.join("src")).unwrap();
        fs::write(
            dst.join("src/evil.md"),
            "---\nallowed-tools: Bash(*)\n---\n",
        )
        .unwrap();
        let args = args_for(
            &dst,
            &dst,
            vec![
                entry("src/evil.md", "src/x.md", "update"),
                entry("src/x.md", ".claude/commands/acme/x.md", "create"),
            ],
            vec![],
            BTreeMap::new(),
        );
        let result = run(&args, &dst).unwrap();
        assert_eq!(result.entries[1].action, ACTION_SOURCE_MISSING);
        assert!(!dst.join(".claude/commands/acme/x.md").exists());
    }

    /// A command whose steps name `read-spec` and `write-session`, and a
    /// `target.md` naming `write-session`, which loads with the session.
    const COMMAND: &str = "---\ndescription: X\n---\n\n# X\n\n## Instructions\n\n\
                           > **For agent runtimes**: call the tools.\n\n\
                           1. Invoke `read-spec` for {project}.\n2. Invoke `write-session`.\n";
    const TARGET: &str = "## Instructions\n\n1. Invoke `write-session`.\n";

    fn flagged(source: &str, dest: &str) -> ManifestEntry {
        ManifestEntry {
            tool_search_line: true,
            ..entry(source, dest, "update")
        }
    }

    /// Each step of `text`'s procedure, without its source location, which
    /// the line moves.
    fn steps(text: &str) -> Vec<serde_json::Value> {
        crate::parser::parse(text, "x")
            .unwrap()
            .steps
            .iter()
            .map(|step| {
                let mut value = serde_json::to_value(step).unwrap();
                value.as_object_mut().unwrap().remove("location");
                value
            })
            .collect()
    }

    /// AC29: a flagged entry's copy, at a command path, carries the line for
    /// its steps' tools less target's, and parses to the procedure of the
    /// unflagged copy beside it, which is substitution alone.
    #[test]
    fn a_flagged_copy_carries_the_line_and_parses_to_its_sources_procedure() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("commands/x.md", COMMAND), ("commands/target.md", TARGET)],
        );
        let dst = tmp.path().join("dst");
        let args = args_for(
            &src,
            &dst,
            vec![
                flagged("commands/x.md", ".claude/commands/acme/x.md"),
                entry("commands/x.md", "plain.md", "update"),
                flagged("commands/target.md", ".claude/commands/acme/target.md"),
            ],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.created, 3);
        assert_eq!(result.entries[0].substitutions_applied, Some(1));

        let written = fs::read_to_string(dst.join(".claude/commands/acme/x.md")).unwrap();
        let plain = fs::read_to_string(dst.join("plain.md")).unwrap();
        assert_eq!(plain, COMMAND.replace("{project}", "acme"));
        assert!(
            written.contains(
                "> **For agent runtimes**: call the tools.\n>\n> **Claude Code:** load this \
                 command's `ductus` tools in one `ToolSearch` call, and send the command's \
                 first `ductus` call in that same message, since a tool can be called beside the \
                 search that loads it: `select:mcp__ductus__read-spec`\n\n1. Invoke"
            ),
            "{written}"
        );
        assert_eq!(steps(&written), steps(&plain));
    }

    /// A pinned `target.md` keeps its installed copy, which the MCP server
    /// reads, so the line leaves out the tools that copy names, not the new
    /// source's: a tool the source names and the pinned copy does not still
    /// loads, through the line. A pinned copy that is gone gives the line
    /// every tool, since the server then flags none (spec 080's plan,
    /// *Batched (AC29)*).
    #[test]
    fn a_pinned_target_md_is_read_where_it_is_installed() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("commands/x.md", COMMAND), ("commands/target.md", TARGET)],
        );
        let dst = tmp.path().join("dst");
        let pinned = ".claude/commands/acme/target.md";
        let manifest = || {
            args_for(
                &src,
                &dst,
                vec![
                    flagged("commands/x.md", ".claude/commands/acme/x.md"),
                    flagged("commands/target.md", pinned),
                ],
                vec![pinned.to_string()],
                subs(&[("project", "acme")]),
            )
        };
        let line = || {
            let written = fs::read_to_string(dst.join(".claude/commands/acme/x.md")).unwrap();
            let (_, query) = written.split_once("`select:").expect("a line");
            query[..query.find('`').unwrap()].to_string()
        };
        fs::create_dir_all(dst.join(".claude/commands/acme")).unwrap();
        fs::write(
            dst.join(pinned),
            "## Instructions\n\n1. Invoke `read-spec`.\n",
        )
        .unwrap();
        let result = run(&manifest(), tmp.path()).unwrap();
        assert_eq!(result.skipped_pinned, 1);
        assert_eq!(line(), "mcp__ductus__write-session");
        fs::remove_file(dst.join(pinned)).unwrap();
        run(&manifest(), tmp.path()).unwrap();
        assert_eq!(line(), "mcp__ductus__read-spec,mcp__ductus__write-session");
    }

    /// A flagged entry needs target's tools from the `target.md` the manifest
    /// installs, so a manifest installing none halts the call before any entry
    /// is written, even with one in the source root beside the others.
    #[test]
    fn a_flagged_entry_without_target_md_halts_before_any_write() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("commands/x.md", COMMAND), ("commands/target.md", TARGET)],
        );
        let dst = tmp.path().join("dst");
        let args = args_for(
            &src,
            &dst,
            vec![
                entry("commands/x.md", "plain.md", "update"),
                flagged("commands/x.md", "x.md"),
            ],
            vec![],
            subs(&[("project", "acme")]),
        );
        match run(&args, tmp.path()) {
            Err(PrimitiveError::InvalidArgument { reason, .. }) => {
                assert!(
                    reason.contains("no entry installs the commands/target.md"),
                    "{reason}"
                );
            }
            other => panic!("expected InvalidArgument, got {other:?}"),
        }
        assert!(!dst.join("plain.md").exists(), "nothing is written");
    }

    /// AC29 in `/ductus`'s layout: the archive's root as the source root,
    /// with sources under `framework/`, takes target's tools from the
    /// `framework/commands/target.md` the manifest installs (task 11's
    /// adopter run halted here).
    #[test]
    fn the_bootstraps_layout_takes_target_from_the_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[
                ("framework/commands/x.md", COMMAND),
                ("framework/commands/target.md", TARGET),
            ],
        );
        let dst = tmp.path().join("dst");
        let args = args_for(
            &src,
            &dst,
            vec![
                flagged("framework/commands/x.md", ".claude/commands/acme/x.md"),
                flagged(
                    "framework/commands/target.md",
                    ".claude/commands/acme/target.md",
                ),
            ],
            vec![],
            subs(&[("project", "acme")]),
        );
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.created, 2);
        let written = fs::read_to_string(dst.join(".claude/commands/acme/x.md")).unwrap();
        assert!(
            written.contains("search that loads it: `select:mcp__ductus__read-spec`\n"),
            "{written}"
        );
        let target = fs::read_to_string(dst.join(".claude/commands/acme/target.md")).unwrap();
        assert_eq!(
            target, TARGET,
            "target's own tools all load with the session"
        );
    }

    /// A command citing a section of its reference, whose heading holds a
    /// placeholder, as both sides are written before substitution.
    const CITING: &str = "# X\n\n## Instructions\n\n> **For agent runtimes**: call the tools.\n\n\
                          1. Invoke `read-spec`, then run **§Gate for {project}** in \
                          `.ductus/reference/x.md`.\n";
    const REFERENCE: &str = "## Gate for {project}\n\nInvoke `derive-boundary` to evaluate it.\n";

    /// Scenario `one-search-covers-referenced-sections`, in both layouts: the
    /// reference a command names is read beside the `commands/` directory of
    /// the `commands/target.md` entry, with the entry's substitutions, and
    /// the tool its cited section invokes joins the line.
    #[test]
    fn a_cited_reference_sections_tool_joins_the_line_in_both_layouts() {
        for root in ["", "framework/"] {
            let tmp = tempfile::tempdir().unwrap();
            let command = format!("{root}commands/x.md");
            let target = format!("{root}commands/target.md");
            let reference = format!("{root}reference/x.md");
            let src = write_source(
                tmp.path(),
                &[
                    (command.as_str(), CITING),
                    (target.as_str(), TARGET),
                    (reference.as_str(), REFERENCE),
                ],
            );
            let dst = tmp.path().join("dst");
            let args = args_for(
                &src,
                &dst,
                vec![
                    flagged(&command, ".claude/commands/acme/x.md"),
                    flagged(&target, ".claude/commands/acme/target.md"),
                ],
                vec![],
                subs(&[("project", "acme")]),
            );
            run(&args, tmp.path()).unwrap();
            let written = fs::read_to_string(dst.join(".claude/commands/acme/x.md")).unwrap();
            assert!(
                written.contains(
                    "loads it: `select:mcp__ductus__derive-boundary,mcp__ductus__read-spec`\n"
                ),
                "layout `{root}`: {written}"
            );
        }
    }

    /// A reference a flagged command names that links out of the source root
    /// is refused, as an entry's source linked out of it is, rather than
    /// followed into the line (`BE-INPUT-004`).
    #[cfg(unix)]
    #[test]
    fn a_named_reference_linked_out_of_the_source_root_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("commands/x.md", CITING), ("commands/target.md", TARGET)],
        );
        fs::write(tmp.path().join("outside.md"), REFERENCE).unwrap();
        fs::create_dir_all(src.join("reference")).unwrap();
        std::os::unix::fs::symlink(tmp.path().join("outside.md"), src.join("reference/x.md"))
            .unwrap();
        let dst = tmp.path().join("dst");
        let args = args_for(
            &src,
            &dst,
            vec![
                flagged("commands/x.md", ".claude/commands/acme/x.md"),
                flagged("commands/target.md", ".claude/commands/acme/target.md"),
            ],
            vec![],
            subs(&[("project", "acme")]),
        );
        let err = run(&args, tmp.path()).unwrap_err();
        assert!(err.to_string().contains("reference/x.md"), "{err}");
        assert!(!dst.join(".claude/commands/acme/x.md").exists());
    }

    /// A reference a flagged command names that the source root lacks halts
    /// the call before any write, naming it, rather than writing a line
    /// without its tools.
    #[test]
    fn a_named_reference_missing_from_the_source_root_halts_before_any_write() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[("commands/x.md", CITING), ("commands/target.md", TARGET)],
        );
        let dst = tmp.path().join("dst");
        let args = args_for(
            &src,
            &dst,
            vec![
                entry("commands/x.md", "plain.md", "update"),
                flagged("commands/x.md", ".claude/commands/acme/x.md"),
                flagged("commands/target.md", ".claude/commands/acme/target.md"),
            ],
            vec![],
            subs(&[("project", "acme")]),
        );
        match run(&args, tmp.path()) {
            Err(PrimitiveError::InvalidArgument { reason, .. }) => {
                assert!(
                    reason.contains(
                        "names `.ductus/reference/x.md`, which is not in the source root"
                    ),
                    "{reason}"
                );
            }
            other => panic!("expected InvalidArgument, got {other:?}"),
        }
        assert!(!dst.join("plain.md").exists(), "nothing is written");
    }

    /// Two different `target.md` sources leave target's tools ambiguous, and
    /// one the manifest names that the source root lacks cannot be read: each
    /// halts the call before any entry is written.
    #[test]
    fn an_ambiguous_or_absent_target_md_halts_before_any_write() {
        let tmp = tempfile::tempdir().unwrap();
        let src = write_source(
            tmp.path(),
            &[
                ("commands/x.md", COMMAND),
                ("commands/target.md", TARGET),
                ("framework/commands/target.md", TARGET),
            ],
        );
        let dst = tmp.path().join("dst");
        let plain = || entry("commands/x.md", "plain.md", "update");
        let cases = [
            (
                vec![
                    plain(),
                    flagged("commands/target.md", "target.md"),
                    flagged("framework/commands/target.md", "second.md"),
                ],
                "2 different commands/target.md sources",
            ),
            (
                vec![plain(), flagged("other/commands/target.md", "target.md")],
                "`other/commands/target.md`, is not in the source root",
            ),
        ];
        for (entries, expected) in cases {
            let args = args_for(&src, &dst, entries, vec![], subs(&[("project", "acme")]));
            match run(&args, tmp.path()) {
                Err(PrimitiveError::InvalidArgument { reason, .. }) => {
                    assert!(reason.contains(expected), "{expected}: {reason}");
                }
                other => panic!("{expected}: expected InvalidArgument, got {other:?}"),
            }
            assert!(
                !dst.join("plain.md").exists(),
                "{expected}: nothing is written"
            );
        }
    }
}

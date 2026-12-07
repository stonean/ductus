//! `derive-references` — regenerate every spec's frontmatter `references:`
//! from the cross-service spec links in its body.
//!
//! The companion to [`super::derive_dependencies`], replacing
//! `.ductus/scripts/gen-cross-service-refs.sh`. Both harvest links out of the
//! same body region (the shared [`super::spec_links`] scanner); they differ in
//! what they match and what they write.
//!
//! ## Strictly distinct from `dependencies:`
//!
//! A reference is *informative cross-service navigation* and never enters the
//! blocking dependency graph (spec 030). This primitive never reads or writes
//! `dependencies:`, and sibling `../NNN-slug/` links are relative, never match
//! the absolute-URL predicate, and stay `derive-dependencies`' exclusive
//! domain.
//!
//! ## Absent when empty
//!
//! A spec with no cross-service links carries **no** `references:` key, and a
//! stale block is removed when its last link goes. This is deliberately unlike
//! `derive-dependencies`' `dependencies: []`. Unifying the two rules would
//! rewrite frontmatter across every spec in a corpus.
//!
//! ## One extra exclusion
//!
//! On top of the four the shared scanner applies, a link inside an
//! inline-code span is skipped: backticked text renders as literal, not as a
//! clickable link, so by the spec it is an illustrative example rather than a
//! reference. `derive-dependencies` has no such rule — the two generators
//! genuinely differ here, and the difference is load-bearing.
//!
//! ## The registry is a second input, and it changes what `--staged` means
//!
//! A `dependencies:` edge is a pure function of the spec body, so it can only
//! drift when that spec is edited — which stages it, which makes it visible to
//! a staged-mode run. A `references:` entry is **not**: it is a function of the
//! body *and* the `[services]` registry, because [`harvest`] resolves each
//! link's repo URL through that registry to produce the `service:` alias.
//!
//! So renaming a service alias drifts every spec referencing it while leaving
//! those specs untouched — and an untouched spec is never staged. An earlier
//! version narrowed the *enumeration* to the staged set under `--staged`,
//! which made that entire class structurally invisible: an adopter carried
//! dead references for nine commits while the pre-commit hook reported the
//! tree in sync every time.
//!
//! The walk therefore spans every tracked spec and `--staged` filters only the
//! write, with drifted-but-unstaged specs reported in `unwritten`. This
//! primitive needs the full walk *more* than `derive-dependencies` does, not
//! less — the opposite of what the original rationale concluded. See
//! `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`.
//!
//! ## The result is bounded
//!
//! Every list grows with the corpus — a service rename drifts every referencing
//! spec at once — so [`run`] holds the result to `[artifacts] read-size-bytes`
//! as `derive-dependencies` does: inline while it fits, and past it with the
//! lists in the file `lists-file` names and their counts inline
//! (`BE-PAYLOAD-001`; 067 scenario `derive-references-results-are-bounded`).
//! The CLI gates and reports on [`compute`]'s whole derivation, so an
//! unwritable spec the bound moves to a file still fails the run and is still
//! named on stderr.
//!
//! ## Root-aware matching
//!
//! The spec-root segment of a referenced URL is **not** hardcoded to `specs`:
//! a referenced service may rename its own root (spec 040). Two tiers:
//!
//! * **Checkout reachable** — the service is registered and its local `path`
//!   resolves, so the matcher reads that checkout's own `[paths] specs-root`.
//!   A link is aimed at one of its specs when its path, after the repo and
//!   any branch ref ([`link_service`]), begins with a feature-directory
//!   segment (`NNN-slug`) directly under that root, with any tail or none (a
//!   segment no `/` follows is read as a file's name may be, so a sequential
//!   name holding a `.` needs a tail or a trailing `/`, as `is_spec_slug`
//!   says), or
//!   under any one other segment with a `spec.md` or `spec-and-plan.md` tail.
//!   Such a link is harvested whatever it names, and resolves by its path
//!   (`resolve-references`): a wrong root segment, a mistyped file name and a
//!   scenario each get an outcome rather than dropping from the index. Its
//!   entry carries `target`, the link's path in the service's repo after the
//!   branch ref, unless the link is the spec's own `spec.md` or
//!   `spec-and-plan.md` under that root or a bare link to its directory, which
//!   stay `{service, spec}`. A link whose path begins otherwise is
//!   navigation and stays out (spec 030, scenario
//!   `malformed-and-scenario-links-are-reported`).
//! * **Checkout unreachable** — a registered service that is not checked out,
//!   or an unregistered repo, has an unknowable root, so any single
//!   `[A-Za-z0-9_-]` segment is accepted, and only before `/spec.md` or
//!   `/spec-and-plan.md`: at the start of a registered service's path, and
//!   anywhere in an unregistered repo's link, whose repo cannot be told from
//!   its path. A link derives no `target` there. The anchor is what
//!   keeps an `owner/repo` pair that looks like `NNN-slug` from false-matching.
//!
//! An unregistered repo is still harvested, with `service: null` — the
//! `unregistered` outcome surfaces later, at resolution time, rather than the
//! reference silently dropping from the index.
//!
//! ## The spec's own block is an input for a service not checked out
//!
//! A run that cannot read a registered service's checkout cannot tell a
//! scenario, a wrong root or a mistyped file from navigation, so the anchored
//! tier alone would remove every `target` entry a run with the checkout wrote,
//! and the index would depend on who runs it. For such a service the entries
//! the spec's `references:` block already holds are read too, as
//! `resolve-references` reads them, from the file the run rewrites (never
//! HEAD's), and each is kept as written while a link covers it ([`covers`]); a
//! link it covers adds no entry of its own, and the spec is named in
//! `not-examined` (spec 030, scenario `unreachable-services-keep-their-entries`).
//! Every other entry derives from the body and the registry alone. Every tier,
//! the kept entries and `not-examined` read a link's service through one step,
//! [`link_service`].

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::primitives::resolve_references::{
    SPEC_FILES, held_entries, load_services, usable_checkout,
};
use crate::primitives::spec_links::{
    continues_key, flow_value_end, frontmatter_parses, harvestable_lines,
    has_unterminated_frontmatter, is_frontmatter_fence,
};
use crate::primitives::write_review::yaml_string;
use crate::primitives::{PrimitiveError, ReadSnapshot, Result, inline_code_spans, resolve_path};
use crate::schema::paths;
use crate::schema::primitives::{
    DeriveReferencesArgs, DeriveReferencesResult, ListsForm, NotExamined,
};
use crate::schema::services;

/// One harvested reference: the resolved service alias (`None` for an
/// unregistered repo), the referenced `NNN-slug`, and the link's `target`, its
/// path in the service's repo, which only a link that is not the spec's own
/// file or directory carries (`None` otherwise).
type Reference = (Option<String>, String, Option<String>);

/// A registered service as the matcher needs it: alias, plus the spec-root
/// segment to require (`None` when the checkout is unreachable).
struct RegisteredService {
    alias: String,
    specs_root: Option<String>,
}

/// Execute the `derive-references` primitive: [`compute`], returned inline
/// while it fits `[artifacts] read-size-bytes`, and past it with its
/// lists in the file it names and only their counts inline ([`bound`]).
///
/// # Errors
///
/// Every error [`compute`] returns, and a list file that cannot be written,
/// which `bounded_lists::place` returns; a writing run has written by then.
pub fn run(args: &DeriveReferencesArgs, repo: &Path) -> Result<DeriveReferencesResult> {
    bound(repo, compute(args, repo)?)
}

/// One derivation, whole: what `derive-references` returns before its result
/// is bounded. Each field is [`DeriveReferencesResult`]'s of the same name.
/// The CLI gates and reports on this, so an unwritable spec the bound moves to
/// a file still blocks a commit and is still named on stderr.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derived {
    /// As [`DeriveReferencesResult`]'s `drift`, whole.
    pub drift: bool,
    /// As [`DeriveReferencesResult`]'s `updated`, whole.
    pub updated: Vec<String>,
    /// As [`DeriveReferencesResult`]'s `unwritten`, whole.
    pub unwritten: Vec<String>,
    /// As [`DeriveReferencesResult`]'s `examined`, whole.
    pub examined: u32,
    /// As [`DeriveReferencesResult`]'s `untracked-skipped`, whole.
    pub untracked_skipped: Vec<String>,
    /// As [`DeriveReferencesResult`]'s `registered-services`, whole.
    pub registered_services: u32,
    /// As [`DeriveReferencesResult`]'s `unparseable`, whole.
    pub unparseable: Vec<String>,
    /// As [`DeriveReferencesResult`]'s `unwritable`, whole.
    pub unwritable: Vec<String>,
    /// As [`DeriveReferencesResult`]'s `refused`, whole.
    pub refused: Vec<String>,
    /// As [`DeriveReferencesResult`]'s `absent`, whole.
    pub absent: Vec<String>,
    /// As [`DeriveReferencesResult`]'s `not-examined`, whole.
    pub not_examined: Vec<NotExamined>,
    /// As [`DeriveReferencesResult`]'s `specs-root`, whole.
    pub specs_root: String,
    /// As [`DeriveReferencesResult`]'s `wrote`, whole.
    pub wrote: bool,
}

/// `derived` held to `[artifacts] read-size-bytes`: past it, its lists go
/// to the file it names, with their counts inline (`bounded_lists::place`).
///
/// # Errors
///
/// What `bounded_lists::place` returns: a malformed read size, or a list file
/// that cannot be written.
pub fn bound(repo: &Path, derived: Derived) -> Result<DeriveReferencesResult> {
    let lists = serde_json::json!({
        "updated": derived.updated,
        "unwritten": derived.unwritten,
        "untracked-skipped": derived.untracked_skipped,
        "unparseable": derived.unparseable,
        "unwritable": derived.unwritable,
        "refused": derived.refused,
        "absent": derived.absent,
        "not-examined": derived.not_examined,
    });
    let mut result = DeriveReferencesResult {
        drift: derived.drift,
        updated_count: derived.updated.len(),
        updated: Some(derived.updated),
        unwritten_count: derived.unwritten.len(),
        unwritten: Some(derived.unwritten),
        examined: derived.examined,
        untracked_skipped_count: derived.untracked_skipped.len(),
        untracked_skipped: Some(derived.untracked_skipped),
        registered_services: derived.registered_services,
        unparseable_count: derived.unparseable.len(),
        unparseable: Some(derived.unparseable),
        // Absent when empty in the inline form too, so a result with nothing
        // unwritable reads as it did before the list existed.
        unwritable_count: derived.unwritable.len(),
        unwritable: Some(derived.unwritable).filter(|list| !list.is_empty()),
        // Absent when empty, as `unwritable` is.
        refused_count: derived.refused.len(),
        refused: Some(derived.refused).filter(|list| !list.is_empty()),
        absent_count: derived.absent.len(),
        absent: Some(derived.absent),
        // Absent when empty, as `unwritable` is, so a run that could read
        // every checkout reads as it did before the list existed.
        not_examined_count: derived.not_examined.len(),
        not_examined: Some(derived.not_examined).filter(|list| !list.is_empty()),
        specs_root: derived.specs_root,
        wrote: derived.wrote,
        form: ListsForm::Inline,
        lists_file: None,
    };
    if let Some(file) = super::bounded_lists::place(
        repo,
        "derive-references",
        super::bounded_lists::ALL_SPECS,
        &result,
        &lists,
    )? {
        result.form = ListsForm::File;
        result.updated = None;
        result.unwritten = None;
        result.untracked_skipped = None;
        result.unparseable = None;
        result.unwritable = None;
        result.refused = None;
        result.absent = None;
        result.not_examined = None;
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// Derive every tracked spec's `references:`, writing the rewrite under
/// `write`.
///
/// Each spec is read through a [`ReadSnapshot`] and written back only when it
/// is unchanged since (`BE-TXN-002`, `BE-TXN-004`): a spec another writer
/// changed in between is left as that writer made it, named in `refused`, and
/// never counted in `updated`; the walk goes on to the next spec. The
/// strategy, lock order and bounds are 022's plan §Compare before persist.
///
/// # Errors
///
/// Returns [`super::PrimitiveError::InvalidReadSize`] for a malformed
/// `[artifacts] read-size-bytes`, before any write, since the result is
/// bounded by it only once the rewrite is on disk;
/// [`super::PrimitiveError::Io`] when a spec or the project config
/// cannot be read or the rewrite cannot be persisted,
/// [`super::PrimitiveError::Toml`] when the config does not parse and
/// [`super::PrimitiveError::InvalidServiceEntry`] when a `[services.<alias>]`
/// entry's `repo` or `path` is absent or empty, both naming the file; a
/// reachable service checkout whose own project config cannot be read or
/// parsed, or whose `[paths] specs-root` is invalid, halts the call the same
/// way (`load_registry`); and
/// [`super::PrimitiveError::Git`] when a
/// repository contains the project but its index or status cannot be read —
/// the listing of which specs to derive then has no answer, and guessing one
/// would rewrite drafts or skip specs silently; and
/// [`super::PrimitiveError::InvalidPath`] when no repository contains the
/// project and its spec root is or runs through a link that leaves it.
pub fn compute(args: &DeriveReferencesArgs, repo: &Path) -> Result<Derived> {
    compute_between(args, repo, &mut |_| {})
}

/// [`compute`], calling `before_write` with each spec's path after it is read
/// and its rewrite computed and before it is written, which a test replaces to
/// change a file in that window.
fn compute_between(
    args: &DeriveReferencesArgs,
    repo: &Path,
    before_write: &mut dyn FnMut(&str),
) -> Result<Derived> {
    super::check_artifact_size::resolve_threshold(repo)?;
    let specs_root = paths::Paths::load(repo)?.specs_root;
    let registry = load_registry(repo)?;

    // Every tracked spec is enumerated, exactly as `derive-dependencies` does,
    // and `--staged` filters only the *write*. The enumeration is deliberately
    // NOT narrowed to the staged set: a reference is derived from the body
    // **and** the `[services]` registry, so renaming a service alias drifts
    // every spec that references it while leaving those specs untouched — and
    // an untouched spec is never staged. Narrowing the walk made that entire
    // class structurally invisible to the pre-commit hook, for any number of
    // commits (scenario `derive-references-unstaged-drift-is-reported`).
    let tracked = super::list_tracked_specs(repo, &specs_root)?;
    // As `derive-dependencies`: an untracked spec whose path is not UTF-8 is
    // named lossily after the decoded ones.
    let untracked = super::list_untracked_specs(repo, &specs_root)?;
    let untracked = [untracked.decoded, untracked.undecodable].concat();
    let staged = if args.staged {
        Some(super::list_staged_specs(repo, &specs_root)?)
    } else {
        None
    };

    let mut updated = Vec::new();
    let mut unwritten = Vec::new();
    let mut unparseable = Vec::new();
    let mut unwritable = Vec::new();
    let mut refused = Vec::new();
    let mut absent = Vec::new();
    let mut not_examined = Vec::new();
    let mut read_count: usize = 0;
    for spec in &tracked.decoded {
        let path = repo.join(spec);
        if super::leaves_project(repo, spec) {
            // As `derive-dependencies`: a tracked path whose link leaves the
            // project is never opened, or rewritten into a regular file
            // holding the outside content, and is named `unparseable` so it
            // does not read as examined (`BE-INPUT-004`).
            unparseable.push(spec.clone());
            continue;
        }
        if !path.is_file() {
            // Tracked in the index but not on disk — deleted without the
            // deletion being staged. Nothing can be derived from it, and it is
            // neither drift nor "in sync", so it is named rather than dropped:
            // counting it in `examined` would assert a subject that was never
            // read (`QUAL-CLAIM-001`).
            absent.push(spec.clone());
            continue;
        }
        // The snapshot is taken before the first read of the file, so any
        // change after it makes the write below refuse (`BE-TXN-002`).
        let snapshot = ReadSnapshot::read(repo, spec)?;
        let Some(content) = snapshot.text()? else {
            // Gone between the `is_file` check and the read: absent, as above.
            absent.push(spec.clone());
            continue;
        };
        read_count += 1;
        if has_unterminated_frontmatter(content) {
            unparseable.push(spec.clone());
            continue;
        }
        let harvested = harvest(content, &registry, &held_references(content));
        not_examined.extend(harvested.unread.into_iter().map(|service| NotExamined {
            spec: spec.clone(),
            service,
        }));
        let rewritten = splice_references(content, &harvested.records);
        if rewritten == content {
            continue;
        }
        if !frontmatter_parses(&rewritten) {
            // The splice's output is not YAML: a value shape its line rules
            // do not cover, or a block invalid before it. Never written, and
            // named `unwritable` before the staged filter, for
            // `derive-dependencies`' reason.
            unwritable.push(spec.clone());
            continue;
        }
        // Differs. Whether it is written depends on the staged filter.
        let is_target = staged.as_ref().is_none_or(|set| set.contains(spec));
        if !is_target {
            // Examined and found drifted, but deliberately left alone so
            // committing one spec never rewrites another. Reporting this as
            // "in sync" would assert the opposite of what was observed.
            unwritten.push(spec.clone());
            continue;
        }
        if args.write {
            before_write(spec);
            match snapshot.write_if_unchanged(&rewritten) {
                Ok(()) => {}
                // Another writer changed the spec since it was read: leave
                // it as they made it, name it, and go on (`BE-TXN-004`).
                Err(PrimitiveError::ChangedSinceRead { .. }) => {
                    refused.push(spec.clone());
                    continue;
                }
                Err(other) => return Err(other),
            }
        }
        updated.push(spec.clone());
    }
    // As `derive-dependencies`: a tracked spec whose path is not UTF-8 is
    // never opened, since its lossy name would read as absent (022 task 77).
    unparseable.extend(tracked.undecodable);

    Ok(Derived {
        drift: !updated.is_empty(),
        updated,
        unwritten,
        examined: u32::try_from(read_count).unwrap_or(u32::MAX),
        untracked_skipped: untracked,
        registered_services: u32::try_from(registry.len()).unwrap_or(u32::MAX),
        unparseable,
        unwritable,
        refused,
        absent,
        not_examined,
        specs_root,
        wrote: args.write,
    })
}

/// Build the repo→service registry, resolving each service's own spec-root
/// from its local checkout when that checkout is reachable.
///
/// The registry is `resolve-references`' own read of it, so an absent config
/// is an empty registry and one that does not parse, or names an entry with
/// no `repo` or `path`, halts naming the file (`CFG-ENV-003`, `CFG-ENV-008`).
/// Read as an empty registry, as it once was, a malformed config gave every
/// reference a null `service`, and `--write` committed that.
fn load_registry(repo: &Path) -> Result<BTreeMap<String, RegisteredService>> {
    let services = load_services(repo)?;
    let mut registry = BTreeMap::new();
    for (alias, entry) in services.0 {
        // A registered service's checkout lies outside the project by
        // contract (specs 030 and 040: a sibling directory), so its path is
        // not contained (`BE-INPUT-004`). The value is a committed `[services]`
        // entry an operator typed, as `validate_no_traversal` describes for
        // committed config, and only the fixed name `.ductus/config.toml` is
        // read from it, for its `specs-root`; a project base would defeat the
        // feature.
        // Reachable checkout, one holding the spec root its own config names,
        // as `resolve-references` decides it → require that root. Unreachable,
        // an empty directory included → `None`, the permissive tier.
        let specs_root = usable_checkout(&resolve_path(repo, &entry.path))?;
        registry.insert(
            services::normalize_repo(&entry.repo),
            RegisteredService { alias, specs_root },
        );
    }
    Ok(registry)
}

/// A link to a registered service, and where its path may begin.
struct LinkService<'r> {
    service: &'r RegisteredService,
    /// The `/` the link's path begins after: the one ending the repo, or,
    /// past a branch ref, the one ending the ref's first segment, after which
    /// any `/` may end the ref.
    path_from: usize,
    /// Whether a branch ref follows the repo.
    has_ref: bool,
}

impl LinkService<'_> {
    /// Whether the link's path may begin after the `/` at `idx`: right after
    /// the repo, or, past a branch ref, at any `/` beyond the ref's first
    /// segment, so a ref holding `/` ends where the spec shape begins.
    fn admits(&self, idx: usize) -> bool {
        if self.has_ref {
            idx >= self.path_from
        } else {
            idx == self.path_from
        }
    }
}

/// The registered service `url` is a link to, and where its path may begin:
/// the longest registered repo the link starts with, as
/// [`services::normalize_repo`] keys it, with or without a trailing `.git`,
/// ending at a segment boundary, so `…/api-docs` is not `…/api`. After it,
/// `/blob/`, `/tree/`, `/-/blob/` or `/-/tree/` opens a branch ref of any
/// number of segments (`release/1.2`); nothing guesses where the ref ends,
/// and no URL tells a ref holding `/` from a directory after a one-segment
/// ref. The one step the harvest's tiers, the entries it keeps and its
/// not-examined list read a link's service through, and the branch is never
/// part of a reference's identity.
fn link_service<'r>(
    url: &str,
    registry: &'r BTreeMap<String, RegisteredService>,
) -> Option<LinkService<'r>> {
    registry
        .iter()
        .filter_map(|(repo, service)| {
            let rest = url.strip_prefix(repo.as_str())?;
            let rest = rest.strip_prefix(".git").unwrap_or(rest);
            if !(rest.is_empty() || rest.starts_with(['/', '#', '?'])) {
                return None;
            }
            let at = url.len() - rest.len();
            let ref_start = ["/blob/", "/tree/", "/-/blob/", "/-/tree/"]
                .iter()
                .find(|marker| rest.starts_with(**marker))
                .map(|marker| at + marker.len());
            // The ref's text runs to an anchor or a query, and its first
            // segment ends at its first `/`; a ref with no `/` names no path.
            let ref_end = ref_start.map(|start| {
                url[start..]
                    .find(['#', '?'])
                    .map_or(url.len(), |end| start + end)
            });
            let link = match (ref_start, ref_end) {
                (Some(start), Some(end)) if end > start && !url[start..].starts_with('/') => {
                    LinkService {
                        service,
                        path_from: url[start..end]
                            .find('/')
                            .map_or(url.len(), |seg| start + seg),
                        has_ref: true,
                    }
                }
                _ => LinkService {
                    service,
                    path_from: at,
                    has_ref: false,
                },
            };
            Some((repo.len(), link))
        })
        .max_by_key(|(len, _)| *len)
        .map(|(_, link)| link)
}

/// Whether `slug` names a feature directory in either form spec 051
/// defines.
///
/// Delegates to [`super::parse_feature_dir`] rather than carrying a second
/// copy of the grammar. This was an independent re-derivation of the same
/// exactly-three-digits rule `derive_dependencies` carried, with the same
/// consequence: a cross-service reference to a branch-scoped or four-digit
/// spec was silently not harvested.
///
/// The charset test is kept local for the reason `leading_slug` documents
/// at length: the shared grammar deliberately leaves a sequential
/// directory's trailing slug unconstrained, because it recognizes
/// directories that exist on disk — while this value is parsed out of a
/// link target and rendered verbatim as `spec: {slug}` into frontmatter.
///
/// A slug no `/` follows (`directory` false) may name a file, as
/// `/specs/001-notes.md` does, so it is read by [`super::parse_feature_leaf`],
/// which takes no name holding a `.` for a sequential spec (spec 051 task 40).
fn is_spec_slug(slug: &str, directory: bool) -> bool {
    let form = if directory {
        super::parse_feature_dir(slug)
    } else {
        super::parse_feature_leaf(slug)
    };
    form.is_some() && slug.split('.').all(super::is_slug_grammar)
}

/// One `/<root>/NNN-slug` position in a link, where a feature-directory
/// segment follows a single well-formed segment.
struct SlugPosition<'u> {
    /// The `/` before the root segment, where the link's repo can end.
    idx: usize,
    /// The segment before the feature directory.
    root_seg: &'u str,
    /// The feature-directory segment.
    slug: &'u str,
    /// Whether a `spec.md` or `spec-and-plan.md` follows the slug.
    anchored: bool,
    /// The link's path from the root segment to the end of its file or
    /// directory, with any anchor or query dropped.
    path: &'u str,
}

/// Each `/<root>/NNN-slug` position in `url`'s path, left to right: the
/// positions every tier, and the entries the harvest keeps, read a link at.
/// The path ends at the link's first `?` or `#`, so a `/` in a query or an
/// anchor is no path segment.
fn slug_positions(url: &str) -> impl Iterator<Item = SlugPosition<'_>> {
    let path_end = url.find(['#', '?']).unwrap_or(url.len());
    url.char_indices()
        .filter(move |&(idx, c)| c == '/' && idx < path_end)
        .filter_map(move |(idx, _)| {
            let rest = &url[idx + 1..];
            // <root>/
            let root_end = rest.find('/')?;
            let root_seg = &rest[..root_end];
            if root_seg.is_empty()
                || !root_seg
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            {
                return None;
            }
            let after_root = &rest[root_end + 1..];
            // NNN-slug, ended by a `/`, an anchor, a query or the end of the link.
            let slug_end = after_root.find(['/', '#', '?']).unwrap_or(after_root.len());
            let slug = &after_root[..slug_end];
            let tail = &after_root[slug_end..];
            if !is_spec_slug(slug, tail.starts_with('/')) {
                return None;
            }
            let anchored = tail
                .strip_prefix('/')
                .is_some_and(|tail| SPEC_FILES.into_iter().any(|name| tail.starts_with(name)));
            let file_end = tail.find(['#', '?']).unwrap_or(tail.len());
            Some(SlugPosition {
                idx,
                root_seg,
                slug,
                anchored,
                path: &rest[..root_end + 1 + slug_end + file_end],
            })
        })
}

/// The reference a link target is, when it is one.
///
/// Walks the link's `/<root>/NNN-slug` positions left to right and returns the
/// first that is aimed at a spec. Where the link's repo is a registered
/// service whose checkout is reachable, that is a feature-directory segment
/// directly under the checkout's own spec root with any tail or none (but a
/// sequential name holding a `.` needs a tail or a trailing `/`, as
/// [`is_spec_slug`] says), or under
/// any other single segment with a `spec.md` or `spec-and-plan.md` tail; the
/// link then resolves by its path, so a wrong root, a mistyped file name and a
/// scenario each get an outcome, and carries a `target` unless it is the
/// spec's own file or directory. Anywhere else, only the `spec.md`-anchored
/// shape is aimed at a spec, since the spec root cannot be read. Content after
/// the file or directory (an anchor, a query) is permitted and ignored.
fn reference_of(url: &str, registry: &BTreeMap<String, RegisteredService>) -> Option<Reference> {
    let link = link_service(url, registry);
    for SlugPosition {
        idx,
        root_seg,
        slug,
        anchored,
        path,
    } in slug_positions(url)
    {
        // A registered service's link is read by its path from the repo: a
        // position inside the repo, or before a branch ref's first segment
        // ends, is not where that path begins.
        if link.as_ref().is_some_and(|link| !link.admits(idx)) {
            continue;
        }
        match link.as_ref().map(|link| link.service) {
            Some(RegisteredService {
                alias,
                specs_root: Some(root),
            }) if root_seg == root || anchored => {
                let target = (!is_own_spec(path, root, slug))
                    .then(|| path.trim_end_matches('/').to_string());
                return Some((Some(alias.clone()), slug.to_string(), target));
            }
            // Reachable, but neither under its root nor spec-anchored: a link
            // that is not aimed at one of its specs.
            Some(RegisteredService {
                specs_root: Some(_),
                ..
            }) => {}
            Some(entry) if anchored => {
                return Some((Some(entry.alias.clone()), slug.to_string(), None));
            }
            // Unregistered: root unknowable, accept any segment. Still
            // harvested, so it never silently drops from the index.
            None if anchored => return Some((None, slug.to_string(), None)),
            _ => {}
        }
    }
    None
}

/// Whether `path`, a link's path from its spec-root segment, is the spec's
/// own `spec.md` or `spec-and-plan.md` or a bare link to its directory, with
/// or without the trailing `/`.
fn is_own_spec(path: &str, root: &str, slug: &str) -> bool {
    path.trim_end_matches('/')
        .strip_prefix(root)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|rest| rest.strip_prefix(slug))
        .is_some_and(|rest| {
            rest.is_empty()
                || rest
                    .strip_prefix('/')
                    .is_some_and(|name| SPEC_FILES.contains(&name))
        })
}

/// Whether `entry`, held in the spec's `references:` block, covers `url`: the
/// entry names a registered service whose checkout the run cannot read, and
/// the link is to that service, its path after the branch ref holding the
/// entry's spec and equal to the entry's `target` or, with no `target`, that
/// spec's own `spec.md`, `spec-and-plan.md` or directory under any one
/// segment (scenario `unreachable-services-keep-their-entries`).
fn covers(url: &str, entry: &Reference, registry: &BTreeMap<String, RegisteredService>) -> bool {
    let (Some(alias), spec, target) = entry else {
        return false;
    };
    let Some(link) = link_service(url, registry) else {
        return false;
    };
    matches!(
        link.service,
        RegisteredService { alias: held, specs_root: None } if held == alias
    ) && slug_positions(url).any(|position| {
        link.admits(position.idx)
            && position.slug == spec
            && match target {
                Some(target) => position.path.trim_end_matches('/') == target,
                None => is_own_spec(position.path, position.root_seg, spec),
            }
    })
}

/// The registered service whose checkout the run cannot read that `url` is a
/// link to, whatever its path.
fn unread_service<'r>(
    url: &str,
    registry: &'r BTreeMap<String, RegisteredService>,
) -> Option<&'r str> {
    match link_service(url, registry)?.service {
        RegisteredService {
            alias,
            specs_root: None,
        } => Some(alias.as_str()),
        RegisteredService { .. } => None,
    }
}

/// What one spec's body derives: its references, sorted and deduplicated,
/// and each registered service whose checkout the run cannot read that one
/// of its links is to, so whose links the run did not examine against the
/// checkout.
struct Harvest {
    records: Vec<Reference>,
    unread: BTreeSet<String>,
}

/// Harvest the cross-service references from a body. `held` is the spec's
/// own `references:` block: an entry in it for a registered service whose
/// checkout the run cannot read is kept while a link covers it ([`covers`]),
/// and a link it covers adds no entry of its own, so a run without the
/// checkout leaves what one with it derived (scenario
/// `unreachable-services-keep-their-entries`). Every other entry is derived
/// from the links alone.
fn harvest(
    content: &str,
    registry: &BTreeMap<String, RegisteredService>,
    held: &[Reference],
) -> Harvest {
    let mut seen: BTreeSet<Reference> = BTreeSet::new();
    let mut unread = BTreeSet::new();
    for line in harvestable_lines(content) {
        let scrubbed = strip_inline_code(line.text);
        for url in absolute_link_urls(&scrubbed) {
            unread.extend(unread_service(url, registry).map(str::to_string));
            let mut kept = held
                .iter()
                .filter(|entry| covers(url, entry, registry))
                .peekable();
            if kept.peek().is_some() {
                seen.extend(kept.cloned());
            } else if let Some(reference) = reference_of(url, registry) {
                seen.insert(reference);
            }
        }
    }
    // Sort by slug, then service — the shell's ordering. The sort is stable
    // and the set's order is service, slug, then target, so entries equal on
    // those two keep target order, a spec's own entry (no target) first.
    let mut records: Vec<Reference> = seen.into_iter().collect();
    records.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    Harvest { records, unread }
}

/// The entries the spec's `references:` block holds, as `resolve-references`
/// reads them.
fn held_references(content: &str) -> Vec<Reference> {
    held_entries(content)
        .into_iter()
        .map(|entry| (entry.service, entry.spec, entry.target))
        .collect()
}

/// Blank out inline-code spans so a backticked link cannot be harvested,
/// preserving byte offsets so nothing else shifts.
///
/// Borrows on the common path: most body lines carry no code span, and this
/// runs over every harvestable line of every spec on every commit.
fn strip_inline_code(line: &str) -> Cow<'_, str> {
    let spans = inline_code_spans(line);
    if spans.is_empty() {
        return Cow::Borrowed(line);
    }
    let mut out = line.as_bytes().to_vec();
    for span in spans {
        for byte in &mut out[span] {
            *byte = b' ';
        }
    }
    String::from_utf8(out).map_or(Cow::Borrowed(line), Cow::Owned)
}

/// Every `](<absolute-url>)` target on a line.
fn absolute_link_urls(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut cursor = 0;
    while let Some(pos) = line[cursor..].find("](") {
        cursor += pos + 2;
        let rest = &line[cursor..];
        if !rest.starts_with("http://") && !rest.starts_with("https://") {
            continue;
        }
        // Run of non-`)`, non-whitespace characters, which must terminate at
        // a closing paren for the link to be well-formed.
        let end = rest
            .find(|c: char| c == ')' || c.is_whitespace())
            .unwrap_or(rest.len());
        if rest.as_bytes().get(end) == Some(&b')') && end > 0 {
            out.push(&rest[..end]);
        }
    }
    out
}

/// Render the `references:` block, or `None` when there is nothing to write.
fn build_block(records: &[Reference]) -> Option<Vec<String>> {
    if records.is_empty() {
        return None;
    }
    let mut lines = vec!["references:".to_string()];
    // Each value is quoted where a plain scalar would not read back as the
    // same string: an alias `null` or `42`, a `target` ending in `:`.
    for (service, slug, target) in records {
        match service {
            Some(alias) => lines.push(format!("  - service: {}", yaml_string(alias))),
            None => lines.push("  - service: null".to_string()),
        }
        lines.push(format!("    spec: {}", yaml_string(slug)));
        if let Some(target) = target {
            lines.push(format!("    target: {}", yaml_string(target)));
        }
    }
    Some(lines)
}

/// Strip any existing `references:` block from the frontmatter and re-insert
/// the desired one after the `dependencies:` entry, or before the closing
/// fence when there is no `dependencies:` line.
///
/// **After the entry, not after its key line.** A block-form value
/// (`dependencies:` then `  - 002-b`, or the indentless `- 002-b`) continues
/// on the lines below the key, and inserting straight after the key line put
/// `references:` between the key and its items: `dependencies:` became null
/// and each dependency an item of the references list, which still parses,
/// so nothing downstream noticed. The block goes before the first line that
/// is not a continuation ([`continues_key`], which counts a blank line an
/// entry follows as one), the same rule that decides where a stale
/// `references:` block ends.
///
/// A multi-line flow value on either key (`[`, entries, then `]` at column
/// zero) is skipped through its balancing bracket ([`flow_value_end`]) before
/// [`continues_key`] applies, so neither a stale block nor the `dependencies:`
/// entry is cut short.
///
/// Absent-when-empty: with no records the block is removed and not replaced.
fn splice_references(content: &str, records: &[Reference]) -> String {
    let block = build_block(records);
    let line_ending = super::line_ending_of(content);

    let mut out: Vec<String> = Vec::new();
    let mut fm_seen = false;
    let mut in_fm = false;
    let mut skipping = false;
    let mut inserted = false;
    // Inside the `dependencies:` entry, waiting for its last continuation
    // line to pass before the block goes in.
    let mut pending = false;
    // The last line of a multi-line flow value on the key being skipped or
    // waited out.
    let mut flow_end = 0;
    let lines: Vec<&str> = content
        .lines()
        .map(|raw| raw.strip_suffix('\r').unwrap_or(raw))
        .collect();

    for (idx, &line) in lines.iter().enumerate() {
        if is_frontmatter_fence(line) {
            if !fm_seen && idx == 0 {
                fm_seen = true;
                in_fm = true;
                out.push(line.to_string());
                continue;
            }
            if in_fm {
                // Closing fence: last chance to place the block.
                if let Some(block_lines) = &block
                    && !inserted
                {
                    out.extend(block_lines.iter().cloned());
                    inserted = true;
                }
                in_fm = false;
                skipping = false;
                pending = false;
                out.push(line.to_string());
                continue;
            }
            out.push(line.to_string());
            continue;
        }

        if in_fm {
            if skipping {
                if idx <= flow_end || continues_key(&lines, idx) {
                    continue;
                }
                skipping = false;
            }
            if pending {
                if idx <= flow_end || continues_key(&lines, idx) {
                    out.push(line.to_string());
                    continue;
                }
                // The `dependencies:` entry ended on the line above.
                if let Some(block_lines) = &block {
                    out.extend(block_lines.iter().cloned());
                }
                inserted = true;
                pending = false;
            }
            if line.starts_with("references:") {
                skipping = true;
                flow_end = flow_value_end(&lines, idx);
                continue;
            }
            if !inserted && block.is_some() && line.starts_with("dependencies:") {
                out.push(line.to_string());
                pending = true;
                flow_end = flow_value_end(&lines, idx);
                continue;
            }
        }
        out.push(line.to_string());
    }

    let mut joined = out.join(line_ending);
    if content.ends_with('\n') {
        joined.push_str(line_ending);
    }
    joined
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    const REFERENCE: &str =
        "[api](https://example.invalid/acme/api/blob/main/specs/003-user/spec.md)";

    fn registry(entries: &[(&str, &str, Option<&str>)]) -> BTreeMap<String, RegisteredService> {
        entries
            .iter()
            .map(|(repo, alias, root)| {
                (
                    services::normalize_repo(repo),
                    RegisteredService {
                        alias: (*alias).to_string(),
                        specs_root: root.map(str::to_string),
                    },
                )
            })
            .collect()
    }

    fn spec(body: &str) -> String {
        format!("---\nstatus: done\ndependencies: []\n---\n\n{body}\n")
    }

    /// A clean derivation of one spec with `refused` and `not_examined`.
    fn derived(refused: Vec<String>, not_examined: Vec<NotExamined>) -> Derived {
        Derived {
            drift: false,
            updated: vec![],
            unwritten: vec![],
            examined: 1,
            untracked_skipped: vec![],
            registered_services: 0,
            absent: vec![],
            unparseable: vec![],
            unwritable: vec![],
            refused,
            not_examined,
            specs_root: "specs".into(),
            wrote: true,
        }
    }

    /// Set `[artifacts] read-size-bytes` to one byte, past which every list
    /// moves to the list file.
    fn bound_every_list(repo: &Path) {
        std::fs::create_dir_all(repo.join(".ductus")).unwrap();
        std::fs::write(
            repo.join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 1\n",
        )
        .unwrap();
    }

    /// A refused spec is listed inline while the result fits, absent with its
    /// count when none, and moves to the list file, count inline, past the
    /// read size (spec 067, task 36).
    #[test]
    fn a_refused_spec_is_listed_inline_and_moves_to_the_list_file_past_the_read_size() {
        let tmp = tempfile::tempdir().unwrap();
        let inline = bound(
            tmp.path(),
            derived(vec!["specs/001-a/spec.md".into()], vec![]),
        )
        .unwrap();
        assert_eq!(
            inline.refused,
            Some(vec!["specs/001-a/spec.md".to_string()])
        );
        assert_eq!(inline.refused_count, 1);
        let clean = bound(tmp.path(), derived(vec![], vec![])).unwrap();
        assert_eq!((clean.refused, clean.refused_count), (None, 0));

        bound_every_list(tmp.path());
        let moved = bound(
            tmp.path(),
            derived(vec!["specs/001-a/spec.md".into()], vec![]),
        )
        .unwrap();
        assert_eq!(moved.form, ListsForm::File);
        assert_eq!(moved.refused, None, "`refused` left the inline result");
        assert_eq!(moved.refused_count, 1);
        let lists: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(tmp.path().join(moved.lists_file.unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(lists["refused"], serde_json::json!(["specs/001-a/spec.md"]));
    }

    /// A spec not examined for a service is listed inline, with that service,
    /// while the result fits, absent with its count when none, and moves to
    /// the list file, count inline, past the read size (scenario
    /// `unreachable-services-keep-their-entries`).
    #[test]
    fn a_not_examined_spec_is_listed_inline_and_moves_to_the_list_file_past_the_read_size() {
        let tmp = tempfile::tempdir().unwrap();
        let unread = || {
            vec![NotExamined {
                spec: "specs/001-a/spec.md".into(),
                service: "web".into(),
            }]
        };
        let inline = bound(tmp.path(), derived(vec![], unread())).unwrap();
        assert_eq!(inline.not_examined, Some(unread()));
        assert_eq!(inline.not_examined_count, 1);
        assert_eq!(
            serde_json::to_value(&inline).unwrap()["not-examined"],
            serde_json::json!([{ "spec": "specs/001-a/spec.md", "service": "web" }])
        );
        let clean =
            serde_json::to_value(bound(tmp.path(), derived(vec![], vec![])).unwrap()).unwrap();
        assert!(clean.get("not-examined").is_none(), "{clean}");
        assert!(clean.get("not-examined-count").is_none(), "{clean}");

        bound_every_list(tmp.path());
        let moved = bound(tmp.path(), derived(vec![], unread())).unwrap();
        assert_eq!(moved.form, ListsForm::File);
        assert_eq!(
            moved.not_examined, None,
            "`not-examined` left the inline result"
        );
        assert_eq!(moved.not_examined_count, 1);
        let lists: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(tmp.path().join(moved.lists_file.clone().unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(
            lists["not-examined"],
            serde_json::json!([{ "spec": "specs/001-a/spec.md", "service": "web" }])
        );
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "derive-references",
            &serde_json::to_value(&moved).unwrap(),
            &lists,
        );
    }

    /// Two drifted specs in a repository; returns the tree, `001-a` and
    /// `002-b` (both carry a cross-service link and no `references:`).
    fn two_drifted() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let a = tmp.path().join("specs/001-a/spec.md");
        let b = tmp.path().join("specs/002-b/spec.md");
        git_fixture::write(&a, &spec(REFERENCE));
        git_fixture::write(&b, &spec(REFERENCE));
        git_fixture::commit_all(&repository, "feat: specs");
        (tmp, a, b)
    }

    /// A spec that changed between its read and its write is not written, is
    /// named in `refused` and never in `updated`, and the other writer's
    /// change stands; the other drifted spec is still written (`BE-TXN-002`,
    /// `BE-TXN-004`; spec 067, task 36).
    #[test]
    fn a_spec_changed_after_it_was_read_is_refused_and_the_rest_is_written() {
        let (tmp, a, b) = two_drifted();
        let theirs = spec(&format!("{REFERENCE}\n\nTheir edit."));
        let args = DeriveReferencesArgs {
            write: true,
            staged: false,
        };
        let result = compute_between(&args, tmp.path(), &mut |spec| {
            if spec == "specs/001-a/spec.md" {
                std::fs::write(&a, &theirs).unwrap();
            }
        })
        .unwrap();
        assert_eq!(result.refused, vec!["specs/001-a/spec.md"]);
        assert_eq!(result.updated, vec!["specs/002-b/spec.md"]);
        assert!(!result.updated.contains(&"specs/001-a/spec.md".to_string()));
        assert_eq!(std::fs::read_to_string(&a).unwrap(), theirs);
        assert!(std::fs::read_to_string(&b).unwrap().contains("references:"));
    }

    /// With nothing changing between the reads and the writes, every drifted
    /// spec is written and none is refused.
    #[test]
    fn an_unchanged_spec_is_written_and_none_is_refused() {
        let (tmp, a, b) = two_drifted();
        let args = DeriveReferencesArgs {
            write: true,
            staged: false,
        };
        let result = compute(&args, tmp.path()).unwrap();
        assert_eq!(result.refused, Vec::<String>::new());
        assert_eq!(
            result.updated,
            vec!["specs/001-a/spec.md", "specs/002-b/spec.md"]
        );
        for path in [a, b] {
            assert!(
                std::fs::read_to_string(path)
                    .unwrap()
                    .contains("references:")
            );
        }
    }

    /// [`crate::primitives::derive_dependencies`]'s subdirectory case, for
    /// the other generator on the same listings: with the project in a
    /// subdirectory of its repository, `--write` rewrote the untracked draft,
    /// nothing was reported untracked, and `--staged` rewrote nothing
    /// (spec 059).
    #[test]
    fn a_subdirectory_project_derives_from_its_index() {
        use crate::primitives::git_fixture;
        const LINK: &str = "[x](https://github.com/other/t/specs/003-user/spec.md)";
        let tmp = tempfile::tempdir().unwrap();
        let (repository, project) = git_fixture::subdirectory_project(tmp.path());
        let a = project.join("specs/001-a/spec.md");
        let b = project.join("specs/002-b/spec.md");
        git_fixture::write(&a, &spec("nothing"));
        git_fixture::write(&b, &spec("nothing"));
        git_fixture::commit_all(&repository, "feat: specs");
        let draft_path = project.join("specs/004-draft/spec.md");
        let draft = spec(LINK);
        git_fixture::write(&draft_path, &draft);

        let write = DeriveReferencesArgs {
            write: true,
            staged: false,
        };
        let result = compute(&write, &project).unwrap();
        assert_eq!(std::fs::read_to_string(&draft_path).unwrap(), draft);
        assert_eq!(result.examined, 2);
        assert_eq!(result.untracked_skipped, vec!["specs/004-draft/spec.md"]);

        // Both tracked specs drift; only the first is staged.
        git_fixture::write(&a, &spec(LINK));
        git_fixture::write(&b, &spec(LINK));
        let mut index = repository.index().unwrap();
        index
            .add_path(Path::new("proj/specs/001-a/spec.md"))
            .unwrap();
        index.write().unwrap();
        let staged = DeriveReferencesArgs {
            write: true,
            staged: true,
        };
        let result = compute(&staged, &project).unwrap();
        assert_eq!(result.updated, vec!["specs/001-a/spec.md"]);
        assert_eq!(result.unwritten, vec!["specs/002-b/spec.md"]);
        assert!(std::fs::read_to_string(&a).unwrap().contains("references:"));
        assert!(!std::fs::read_to_string(&b).unwrap().contains("references:"));
    }

    #[test]
    fn normalizes_trailing_slash_and_git_suffix() {
        assert_eq!(services::normalize_repo("https://h/o/r/"), "https://h/o/r");
        assert_eq!(
            services::normalize_repo("https://h/o/r.git"),
            "https://h/o/r"
        );
        assert_eq!(services::normalize_repo("https://h/o/r"), "https://h/o/r");
    }

    /// A link is to the longest registered repo it starts with at a segment
    /// boundary, with or without `.git`, and its path begins right after the
    /// repo or, past a branch ref in each of the four forms, after the ref's
    /// first segment; another repo whose name the link starts is not it (spec
    /// 030, tasks 19 and 20).
    #[test]
    fn a_link_is_to_the_repo_it_starts_with_and_its_path_begins_after_it() {
        let reg = registry(&[("https://h/o/r", "r", None)]);
        let at = |url: &str| link_service(url, &reg).map(|link| (link.path_from, link.has_ref));
        let base = "https://h/o/r".len();
        for url in [
            "https://h/o/r",
            "https://h/o/r/specs/x",
            "https://h/o/r#readme",
        ] {
            assert_eq!(at(url), Some((base, false)), "{url}");
        }
        assert_eq!(at("https://h/o/r.git/specs/x"), Some((base + 4, false)));
        for marker in ["/blob/", "/tree/", "/-/blob/", "/-/tree/"] {
            let url = format!("https://h/o/r{marker}release/1.2/specs/x");
            assert_eq!(
                at(&url),
                Some((base + marker.len() + "release".len(), true)),
                "{url}"
            );
        }
        // A ref with no `/` names no path, and an empty one is no ref.
        let refonly = "https://h/o/r/blob/main#a/b";
        assert_eq!(at(refonly), Some((refonly.len(), true)));
        assert_eq!(at("https://h/o/r/blob//specs/x"), Some((base, false)));
        for url in [
            "https://h/o/r-docs/specs/x",
            "https://h/o/rr/blob/main/specs/x",
            "https://h/o/r.github.io/x",
            "https://h/o",
        ] {
            assert_eq!(at(url), None, "{url}");
        }
    }

    /// A link to a registered repo is read by its path from the repo: a path
    /// with directories before the spec shape is navigation, never
    /// `service: null`, and a branch ref holding `/` ends where the shape
    /// begins, so `blob/main/docs/specs/…` reads as the branch `main/docs`. An
    /// unregistered repo's link, whose repo cannot be told from its path, keeps
    /// the anchored shape anywhere (spec 030, task 20).
    #[test]
    fn a_link_to_a_registered_repo_is_read_by_its_path_from_the_repo() {
        let reachable = registry(&[("https://h/o/api", "api", Some("specs"))]);
        let unreachable = registry(&[("https://h/o/api", "api", None)]);
        for reg in [&reachable, &unreachable] {
            for url in [
                "https://h/o/api/docs/specs/003-user/spec.md",
                "https://h/o/api/a/b/003-user/spec.md",
                "https://h/o/api/blob/003-user/spec.md",
            ] {
                assert_eq!(
                    rows(&format!("[x]({url})"), reg),
                    [] as [Reference; 0],
                    "{url}"
                );
            }
        }
        assert_eq!(
            rows(
                "[x](https://h/o/api/blob/main/docs/specs/003-user/spec.md)",
                &reachable
            ),
            vec![api("003-user", None)]
        );
        assert_eq!(
            rows(
                "[x](https://h/o/api/blob/main/a/b/003-user/spec.md)",
                &reachable
            ),
            vec![api("003-user", Some("b/003-user/spec.md"))]
        );
        assert_eq!(
            rows(
                "[x](https://h/o/other/docs/specs/003-user/spec.md)",
                &registry(&[])
            ),
            vec![(None, "003-user".to_string(), None)]
        );
    }

    /// A link on a branch ref holding `/` derives the entries the same link
    /// on a one-segment ref derives, for a reachable checkout and one that is
    /// not checked out alike, a scenario and a wrong-root link included (spec
    /// 030, task 19; the fourth review's `release/1.2` probe).
    #[test]
    fn a_branch_ref_holding_a_slash_derives_what_a_one_segment_ref_does() {
        let links = |branch: &str| {
            format!(
                "[a](https://h/o/api/{branch}/specs/003-user/spec.md) \
                 [s](https://h/o/api/{branch}/specs/003-user/scenarios/edge.md) \
                 [w](https://h/o/api/{branch}/docs/003-user/spec.md) \
                 [p](https://h/o/web/{branch}/specs/004-page/spec.md)"
            )
        };
        let reg = registry(&[
            ("https://h/o/api", "api", Some("specs")),
            ("https://h/o/web", "web", None),
        ]);
        let one_segment = rows(&links("blob/main"), &reg);
        assert_eq!(
            one_segment,
            vec![
                api("003-user", None),
                api("003-user", Some("docs/003-user/spec.md")),
                api("003-user", Some("specs/003-user/scenarios/edge.md")),
                web("004-page", None),
            ]
        );
        for branch in ["blob/release/1.2", "-/tree/feature/x", "tree/a/b/c"] {
            assert_eq!(rows(&links(branch), &reg), one_segment, "{branch}");
        }
    }

    /// A `/` in a link's query or anchor is no path segment: a link whose
    /// query or anchor holds a spec-shaped path derives no entry, registered
    /// or not, while an anchor after a spec's own file is still ignored (spec
    /// 030, task 21).
    #[test]
    fn no_position_after_a_links_query_or_anchor_derives_an_entry() {
        let reachable = registry(&[("https://h/o/api", "api", Some("specs"))]);
        let none = registry(&[]);
        for reg in [&reachable, &none] {
            for url in [
                "https://h/o/api/blob/main/README.md?file=/specs/003-user/spec.md",
                "https://h/o/api/blob/main/README.md#/specs/003-user/spec.md",
                "https://h/o/api/README.md?x=/a/003-user/spec.md",
            ] {
                assert_eq!(
                    rows(&format!("[x]({url})"), reg),
                    [] as [Reference; 0],
                    "{url}"
                );
            }
        }
        assert_eq!(
            rows(
                "[x](https://h/o/api/specs/003-user/spec.md#/a/b)",
                &reachable
            ),
            vec![api("003-user", None)]
        );
    }

    /// Where two registered repos name a link, the longer wins, whichever
    /// sorts first.
    #[test]
    fn the_longest_registered_repo_naming_a_link_wins() {
        let reg = registry(&[
            ("https://h/o/r", "outer", None),
            ("https://h/o/r/tree/sub", "inner", None),
        ]);
        assert_eq!(
            rows(
                "[x](https://h/o/r/tree/sub/blob/main/specs/003-user/spec.md)",
                &reg
            ),
            vec![(Some("inner".to_string()), "003-user".to_string(), None)]
        );
    }

    #[test]
    fn a_branch_ref_does_not_change_identity() {
        let reg = registry(&[("https://h/o/api", "api", None)]);
        let with_branch = spec("[x](https://h/o/api/blob/main/specs/003-user/spec.md)");
        let without = spec("[x](https://h/o/api/specs/003-user/spec.md)");
        assert_eq!(
            harvest(&with_branch, &reg, &[]).records,
            harvest(&without, &reg, &[]).records
        );
        assert_eq!(
            harvest(&without, &reg, &[]).records,
            vec![(Some("api".to_string()), "003-user".to_string(), None)]
        );
    }

    #[test]
    fn an_unregistered_repo_harvests_with_a_null_service() {
        let reg = registry(&[]);
        let content = spec("[x](https://h/o/other/specs/003-user/spec.md)");
        assert_eq!(
            harvest(&content, &reg, &[]).records,
            vec![(None, "003-user".to_string(), None)]
        );
    }

    /// The harvest of one body, as `(service, spec, target)` rows.
    fn rows(body: &str, reg: &BTreeMap<String, RegisteredService>) -> Vec<Reference> {
        harvest(&spec(body), reg, &[]).records
    }

    fn api(slug: &str, target: Option<&str>) -> Reference {
        (
            Some("api".to_string()),
            slug.to_string(),
            target.map(str::to_string),
        )
    }

    #[test]
    fn a_reachable_checkout_matches_its_own_spec_root_without_a_target() {
        let reg = registry(&[("https://h/o/api", "api", Some("governance"))]);
        assert_eq!(
            rows("[x](https://h/o/api/governance/003-user/spec.md)", &reg),
            vec![api("003-user", None)]
        );
    }

    /// A link of the `spec.md`-anchored shape under another root is harvested
    /// with its path as `target`, so it resolves `broken` (scenario
    /// `malformed-and-scenario-links-are-reported`).
    #[test]
    fn a_wrong_root_link_is_harvested_with_its_path_as_target() {
        let reg = registry(&[("https://h/o/api", "api", Some("governance"))]);
        assert_eq!(
            rows("[x](https://h/o/api/specs/003-user/spec.md)", &reg),
            vec![api("003-user", Some("specs/003-user/spec.md"))]
        );
    }

    #[test]
    fn a_mistyped_file_name_and_a_wrong_extension_are_harvested_under_the_root() {
        let reg = registry(&[("https://h/o/api", "api", Some("specs"))]);
        assert_eq!(
            rows(
                "[a](https://h/o/api/specs/003-user/specc.md) [b](https://h/o/api/specs/004-b/spec.mdx)",
                &reg
            ),
            vec![
                api("003-user", Some("specs/003-user/specc.md")),
                api("004-b", Some("specs/004-b/spec.mdx")),
            ]
        );
    }

    /// A scenario or a plan under the root carries its path, after the branch
    /// ref, with an anchor and a query dropped.
    #[test]
    fn a_scenario_link_carries_its_path_after_the_branch_ref() {
        let reg = registry(&[("https://h/o/api", "api", Some("specs"))]);
        for url in [
            "https://h/o/api/specs/003-user/scenarios/edge.md",
            "https://h/o/api/blob/main/specs/003-user/scenarios/edge.md#behavior",
            "https://h/o/api/tree/v2/specs/003-user/scenarios/edge.md?plain=1",
        ] {
            assert_eq!(
                rows(&format!("[x]({url})"), &reg),
                vec![api("003-user", Some("specs/003-user/scenarios/edge.md"))],
                "{url}"
            );
        }
        assert_eq!(
            rows("[p](https://h/o/api/specs/003-user/plan.md)", &reg),
            vec![api("003-user", Some("specs/003-user/plan.md"))]
        );
    }

    /// The spec's own file or directory, with or without the trailing `/`, an
    /// anchor or a query, is the entry a `spec.md` link always made: no
    /// `target`, one entry however it is spelled.
    #[test]
    fn a_link_to_the_specs_own_file_or_directory_carries_no_target() {
        let reg = registry(&[("https://h/o/api", "api", Some("specs"))]);
        for url in [
            "https://h/o/api/specs/003-user/spec.md",
            "https://h/o/api/specs/003-user/spec.md#goals",
            "https://h/o/api/specs/003-user/spec-and-plan.md",
            "https://h/o/api/specs/003-user",
            "https://h/o/api/specs/003-user/",
            "https://h/o/api/blob/main/specs/003-user#goals",
            "https://h/o/api/tree/main/specs/003-user/?x=1",
        ] {
            assert_eq!(
                rows(&format!("[x]({url})"), &reg),
                vec![api("003-user", None)],
                "{url}"
            );
        }
        let all = "[a](https://h/o/api/specs/003-user/spec.md) \
                   [b](https://h/o/api/specs/003-user) \
                   [c](https://h/o/api/specs/003-user/)";
        assert_eq!(rows(all, &reg), vec![api("003-user", None)]);
    }

    /// A directory under the spec that is not the spec's own keeps its path,
    /// without the trailing `/`.
    #[test]
    fn a_link_to_another_directory_keeps_its_path_without_the_trailing_slash() {
        let reg = registry(&[("https://h/o/api", "api", Some("specs"))]);
        assert_eq!(
            rows("[x](https://h/o/api/specs/003-user/scenarios/)", &reg),
            vec![api("003-user", Some("specs/003-user/scenarios"))]
        );
    }

    /// A link to a registered, reachable repo with no feature-directory
    /// segment under its root, or one not spec-anchored under another segment,
    /// is navigation and stays out.
    #[test]
    fn a_link_with_no_feature_directory_under_the_root_stays_out() {
        let reg = registry(&[("https://h/o/api", "api", Some("specs"))]);
        for url in [
            "https://h/o/api/README.md",
            "https://h/o/api/blob/main/src/main.rs",
            "https://h/o/api/specs/README.md",
            "https://h/o/api/specs/",
            "https://h/o/api/specs/templates/spec.md",
            "https://h/o/api/src/003-user/notes.md",
            "https://h/o/api/src/003-user",
        ] {
            assert_eq!(
                rows(&format!("[x]({url})"), &reg),
                [] as [Reference; 0],
                "{url}"
            );
        }
    }

    /// A sequential directory whose slug holds a `.` is aimed at when a `/`
    /// follows its name, while a file at the spec root whose name opens with
    /// three digits stays out (spec 051 task 40).
    #[test]
    fn a_dotted_sequential_directory_is_aimed_at_and_a_spec_root_file_stays_out() {
        let reg = registry(&[("https://h/o/api", "api", Some("specs"))]);
        assert_eq!(
            rows(
                "[x](https://h/o/api/specs/042-support-node-1.5/spec.md)",
                &reg
            ),
            vec![api("042-support-node-1.5", None)]
        );
        assert_eq!(
            rows("[x](https://h/o/api/specs/001-notes.md)", &reg),
            [] as [Reference; 0]
        );
    }

    /// Without a readable root only the `spec.md`-anchored shape is aimed at
    /// a spec, and its entry never carries a `target`.
    #[test]
    fn an_unreachable_or_unregistered_repo_keeps_the_anchored_rule_and_no_target() {
        let unreachable = registry(&[("https://h/o/api", "api", None)]);
        let none = registry(&[]);
        for reg in [&unreachable, &none] {
            for url in [
                "https://h/o/api/specs/003-user/scenarios/edge.md",
                "https://h/o/api/specs/003-user",
                "https://h/o/api/specs/003-user/specc.md",
            ] {
                assert_eq!(
                    rows(&format!("[x]({url})"), reg),
                    [] as [Reference; 0],
                    "{url}"
                );
            }
        }
        assert_eq!(
            rows("[x](https://h/o/api/wrong/003-user/spec.md)", &unreachable),
            vec![api("003-user", None)]
        );
        assert_eq!(
            rows("[x](https://h/o/api/wrong/003-user/spec.md)", &none),
            vec![(None, "003-user".to_string(), None)]
        );
    }

    /// A branch-scoped directory is a feature directory too.
    #[test]
    fn a_branch_scoped_directory_is_aimed_at_a_spec() {
        let reg = registry(&[("https://h/o/api", "api", Some("specs"))]);
        assert_eq!(
            rows(
                "[x](https://h/o/api/specs/feat-x.1-thing/scenarios/e.md)",
                &reg
            ),
            vec![api(
                "feat-x.1-thing",
                Some("specs/feat-x.1-thing/scenarios/e.md")
            )]
        );
    }

    /// Entries deduplicate on service, spec and target: two links to one
    /// scenario are one entry, a spec and its scenario are two, ordered by
    /// slug, then service, then target with a spec's own entry first.
    #[test]
    fn entries_deduplicate_on_service_spec_and_target() {
        let reg = registry(&[("https://h/o/api", "api", Some("specs"))]);
        let body = "[a](https://h/o/api/specs/003-user/scenarios/edge.md) \
                    [b](https://h/o/api/blob/main/specs/003-user/scenarios/edge.md#x) \
                    [c](https://h/o/api/specs/003-user/scenarios/other.md) \
                    [d](https://h/o/api/specs/003-user/spec.md) \
                    [e](https://h/o/api/specs/002-first/spec.md)";
        assert_eq!(
            rows(body, &reg),
            vec![
                api("002-first", None),
                api("003-user", None),
                api("003-user", Some("specs/003-user/scenarios/edge.md")),
                api("003-user", Some("specs/003-user/scenarios/other.md")),
            ]
        );
    }

    fn web(slug: &str, target: Option<&str>) -> Reference {
        (
            Some("web".to_string()),
            slug.to_string(),
            target.map(str::to_string),
        )
    }

    /// An entry the spec's block holds for a service whose checkout the run
    /// cannot read is kept as written while a link covers it, and the link
    /// adds no entry of its own: a scenario, a directory, a wrong-root and a
    /// mistyped-file link keep the entries a run reading the checkout derived,
    /// and the wrong-root link does not add the untargeted entry the anchored
    /// rule gives it (scenario `unreachable-services-keep-their-entries`).
    #[test]
    fn a_held_entry_is_kept_while_a_link_covers_it_and_the_link_adds_nothing() {
        let unreachable = registry(&[("https://h/o/api", "api", None)]);
        let body = spec(
            "[s](https://h/o/api/blob/main/specs/003-user/scenarios/edge.md#x) \
             [d](https://h/o/api/specs/004-order/) \
             [w](https://h/o/api/anything/005-cart/spec.md) \
             [m](https://h/o/api/tree/v2/specs/006-x/specc.md?plain=1)",
        );
        let held = vec![
            api("003-user", Some("specs/003-user/scenarios/edge.md")),
            api("004-order", None),
            api("005-cart", Some("anything/005-cart/spec.md")),
            api("006-x", Some("specs/006-x/specc.md")),
        ];
        assert_eq!(harvest(&body, &unreachable, &held).records, held);
        // Without the block, only the anchored shape is harvested.
        assert_eq!(
            harvest(&body, &unreachable, &[]).records,
            vec![api("005-cart", None)]
        );
    }

    /// An entry no link covers is removed, and a link no entry covers takes
    /// the `spec.md`-anchored rule. An entry covers a link only when the
    /// link's path holds its spec and equals its `target`, or, with no
    /// `target`, is that spec's own file or directory.
    #[test]
    fn an_uncovered_entry_is_removed_and_an_uncovered_link_takes_the_anchored_rule() {
        let unreachable = registry(&[("https://h/o/api", "api", None)]);
        let body = spec(
            "[a](https://h/o/api/specs/003-user/spec.md) \
             [b](https://h/o/api/specs/006-new/scenarios/e.md) \
             [c](https://h/o/api/specs/007-x/scenarios/other.md)",
        );
        let held = vec![
            api("002-gone", Some("specs/002-gone/scenarios/e.md")),
            api("006-new", None),
            api("007-x", Some("specs/007-x/scenarios/edge.md")),
            api("008-y", Some("specs/003-user/spec.md")),
        ];
        assert_eq!(
            harvest(&body, &unreachable, &held).records,
            vec![api("003-user", None)]
        );
    }

    /// An entry is kept under its service's current alias only, so after a
    /// rename it is re-derived as an uncovered link is, and an entry for an
    /// unregistered repo is never kept.
    #[test]
    fn only_an_entry_under_an_unreachable_services_current_alias_is_kept() {
        let renamed = registry(&[("https://h/o/api", "backend", None)]);
        let body = spec(
            "[s](https://h/o/api/specs/003-user/scenarios/edge.md) \
             [p](https://h/o/api/specs/004-b/spec.md)",
        );
        let held = vec![
            api("003-user", Some("specs/003-user/scenarios/edge.md")),
            api("004-b", None),
        ];
        assert_eq!(
            harvest(&body, &renamed, &held).records,
            vec![(Some("backend".to_string()), "004-b".to_string(), None)]
        );
        let none = registry(&[]);
        let body = spec("[d](https://h/o/api/specs/003-user)");
        assert_eq!(
            harvest(&body, &none, &[(None, "003-user".to_string(), None)]).records,
            [] as [Reference; 0]
        );
    }

    /// A run that reads the checkout derives from the links alone, replacing
    /// a held entry the checkout shows wrong, while in the same spec another
    /// service's held entry, whose checkout it cannot read, is kept.
    #[test]
    fn a_reachable_service_derives_from_its_links_beside_an_unreachable_one_kept() {
        let reg = registry(&[
            ("https://h/o/api", "api", Some("specs")),
            ("https://h/o/web", "web", None),
        ]);
        let body = spec(
            "[a](https://h/o/api/wrong/003-user/spec.md) \
             [w](https://h/o/web/specs/009-page/scenarios/s.md)",
        );
        let held = vec![
            api("003-user", None),
            web("009-page", Some("specs/009-page/scenarios/s.md")),
        ];
        assert_eq!(
            harvest(&body, &reg, &held).records,
            vec![
                api("003-user", Some("wrong/003-user/spec.md")),
                web("009-page", Some("specs/009-page/scenarios/s.md")),
            ]
        );
    }

    /// Each registered service whose checkout the run cannot read that a link
    /// is to, whatever its path, is named unread; a reachable service, an
    /// unregistered repo and a backticked link are not (scenario
    /// `unreachable-services-keep-their-entries`).
    #[test]
    fn every_link_to_an_unreachable_service_names_it_unread() {
        let reg = registry(&[
            ("https://h/o/api", "api", Some("specs")),
            ("https://h/o/web", "web", None),
            ("https://h/o/docs", "docs", None),
            ("https://h/o/ops", "ops", None),
        ]);
        let body = spec(
            "[a](https://h/o/api/specs/003-user/spec.md) \
             [w](https://h/o/web/blob/main/README.md) \
             [d](https://h/o/docs.git) \
             [x](https://h/o/other/specs/003-user/spec.md) \
             `[o](https://h/o/ops/specs/001-a/spec.md)`",
        );
        assert_eq!(
            harvest(&body, &reg, &[]).unread,
            BTreeSet::from(["docs".to_string(), "web".to_string()])
        );
    }

    /// The spec's own block is read as `resolve-references` reads it, and a
    /// frontmatter that does not parse, or none, holds no entry.
    #[test]
    fn the_held_block_is_read_as_resolve_references_reads_it() {
        assert_eq!(
            held_references(
                "---\nstatus: done\ndependencies: []\nreferences:\n  - service: api\n    spec: 003-user\n    target: specs/003-user/scenarios/e.md\n  - service: null\n    spec: 004-b\n---\n\nbody\n"
            ),
            vec![
                api("003-user", Some("specs/003-user/scenarios/e.md")),
                (None, "004-b".to_string(), None),
            ]
        );
        assert_eq!(
            held_references("---\nstatus: done\nreferences: [oops\n---\n\nbody\n"),
            [] as [Reference; 0]
        );
        assert_eq!(held_references("no frontmatter\n"), [] as [Reference; 0]);
    }

    /// The index a run reading the checkout derived and committed is
    /// unchanged by a run that cannot read it, report-only, writing and
    /// staged alike, and that run names the spec not examined for the
    /// service: what the adopter CI's sync check and a contributor's
    /// pre-commit run read (scenario `unreachable-services-keep-their-entries`).
    /// A link on a branch ref holding `/` derives the same block either way,
    /// since every tier reads a link's service through one step.
    #[test]
    fn an_index_derived_with_the_checkout_survives_a_run_without_it() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        git_fixture::write(
            &tmp.path().join(".ductus/config.toml"),
            "[services.api]\nrepo = \"https://github.com/acme/api\"\npath = \"checkouts/api\"\n",
        );
        std::fs::create_dir_all(tmp.path().join("checkouts/api/specs")).unwrap();
        let path = tmp.path().join("specs/001-a/spec.md");
        git_fixture::write(
            &path,
            &spec(
                "[s](https://github.com/acme/api/blob/main/specs/003-user/scenarios/edge.md)\n\
                 [d](https://github.com/acme/api/tree/main/specs/004-order)\n\
                 [w](https://github.com/acme/api/blob/main/docs/005-cart/spec.md)\n\
                 [m](https://github.com/acme/api/blob/main/specs/006-x/specc.md)\n\
                 [r](https://github.com/acme/api/blob/release/1.2/specs/003-user/spec.md)\n\
                 [q](https://github.com/acme/api/blob/release/1.2/specs/003-user/scenarios/edge.md)",
            ),
        );
        git_fixture::commit_all(&repository, "feat: spec");
        let with = compute(
            &DeriveReferencesArgs {
                write: true,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(with.updated, vec!["specs/001-a/spec.md"]);
        assert_eq!(with.not_examined, []);
        let derived = std::fs::read_to_string(&path).unwrap();
        assert!(
            derived.contains("    target: specs/003-user/scenarios/edge.md\n"),
            "{derived}"
        );
        git_fixture::commit_all(&repository, "chore: derive");

        std::fs::remove_dir_all(tmp.path().join("checkouts")).unwrap();
        for (write, staged) in [(false, false), (true, false), (true, true)] {
            let without = compute(&DeriveReferencesArgs { write, staged }, tmp.path()).unwrap();
            let label = format!("write {write}, staged {staged}");
            assert!(!without.drift, "{label}");
            assert_eq!(without.updated, [] as [String; 0], "{label}");
            assert_eq!(without.unwritten, [] as [String; 0], "{label}");
            assert_eq!(
                without.not_examined,
                [NotExamined {
                    spec: "specs/001-a/spec.md".to_string(),
                    service: "api".to_string(),
                }],
                "{label}"
            );
            assert_eq!(std::fs::read_to_string(&path).unwrap(), derived, "{label}");
        }
    }

    /// A registered path that is no usable checkout, an empty directory or
    /// one without the spec root its config names, reads as unreachable, as
    /// `resolve-references` reads it, so a run there keeps the held block
    /// rather than deriving against a default root (AC6).
    #[test]
    fn a_directory_holding_no_spec_root_is_no_reachable_checkout() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[services.api]\nrepo = \"https://github.com/acme/api\"\npath = \"checkouts/api\"\n",
        )
        .unwrap();
        let checkout = tmp.path().join("checkouts/api");
        let root_of = |repo: &Path| {
            load_registry(repo).unwrap()[&services::normalize_repo("https://github.com/acme/api")]
                .specs_root
                .clone()
        };
        assert_eq!(root_of(tmp.path()), None, "missing");
        std::fs::create_dir_all(&checkout).unwrap();
        assert_eq!(root_of(tmp.path()), None, "empty");
        std::fs::create_dir_all(checkout.join(".ductus")).unwrap();
        std::fs::write(
            checkout.join(".ductus/config.toml"),
            "[paths]\nspecs-root = \"governance\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(checkout.join("specs")).unwrap();
        assert_eq!(root_of(tmp.path()), None, "a root it does not hold");
        std::fs::create_dir_all(checkout.join("governance")).unwrap();
        assert_eq!(root_of(tmp.path()), Some("governance".to_string()));
    }

    /// A value a plain scalar would not read back, an alias `null` or `42`
    /// or a `target` ending in `:`, is quoted, so the block parses and the
    /// next run reads back the entries it wrote.
    #[test]
    fn a_value_a_plain_scalar_would_retype_is_quoted_and_reads_back() {
        let records: Vec<Reference> = vec![
            (Some("null".into()), "003-user".into(), None),
            (Some("42".into()), "004-order".into(), None),
            (
                Some("api".into()),
                "003-user".into(),
                Some("specs/003-user/scenarios/edge.md:".into()),
            ),
        ];
        let spliced = splice_references(&spec("body"), &records);
        assert!(spliced.contains("  - service: \"null\"\n"), "{spliced}");
        assert!(
            spliced.contains("    target: \"specs/003-user/scenarios/edge.md:\"\n"),
            "{spliced}"
        );
        assert!(spliced.contains("  - service: api\n"), "{spliced}");
        assert_eq!(held_references(&spliced), records);
    }

    #[test]
    fn an_unreachable_checkout_accepts_any_root_segment() {
        let reg = registry(&[("https://h/o/api", "api", None)]);
        for root in ["specs", "governance", "anything_1"] {
            let content = spec(&format!("[x](https://h/o/api/{root}/003-user/spec.md)"));
            assert_eq!(
                harvest(&content, &reg, &[]).records,
                vec![(Some("api".to_string()), "003-user".to_string(), None)],
                "root segment {root} should have matched"
            );
        }
    }

    #[test]
    fn a_backticked_link_is_an_example_not_a_reference() {
        let reg = registry(&[]);
        let content = spec("Use `[x](https://h/o/other/specs/003-user/spec.md)` in your body.");
        assert_eq!(harvest(&content, &reg, &[]).records, [] as [Reference; 0]);
    }

    #[test]
    fn relative_sibling_links_are_never_references() {
        let reg = registry(&[]);
        let content = spec("[b](../002-b/spec.md) and [c](specs/003-c/spec.md)");
        assert_eq!(harvest(&content, &reg, &[]).records, [] as [Reference; 0]);
    }

    #[test]
    fn an_owner_repo_pair_shaped_like_a_slug_does_not_false_match() {
        // The `/spec.md` anchor is what prevents this.
        let reg = registry(&[]);
        let content = spec("[x](https://h/o/123-thing/README.md)");
        assert_eq!(harvest(&content, &reg, &[]).records, [] as [Reference; 0]);
    }

    #[test]
    fn spec_and_plan_is_matched_too() {
        let reg = registry(&[]);
        let content = spec("[x](https://h/o/other/specs/003-user/spec-and-plan.md)");
        assert_eq!(
            harvest(&content, &reg, &[]).records,
            vec![(None, "003-user".to_string(), None)]
        );
    }

    #[test]
    fn an_anchor_after_the_filename_is_ignored() {
        let reg = registry(&[]);
        let content = spec("[x](https://h/o/other/specs/003-user/spec.md#goals)");
        assert_eq!(
            harvest(&content, &reg, &[]).records,
            vec![(None, "003-user".to_string(), None)]
        );
    }

    #[test]
    fn records_sort_by_slug_then_service_and_dedupe() {
        let reg = registry(&[("https://h/o/api", "api", None)]);
        let content = spec(
            "[b](https://h/o/api/specs/004-b/spec.md) \
             [a](https://h/o/api/specs/003-a/spec.md) \
             [a again](https://h/o/api/blob/main/specs/003-a/spec.md)",
        );
        assert_eq!(
            harvest(&content, &reg, &[]).records,
            vec![
                (Some("api".to_string()), "003-a".to_string(), None),
                (Some("api".to_string()), "004-b".to_string(), None),
            ]
        );
    }

    #[test]
    fn block_is_inserted_after_dependencies() {
        let content = "---\nstatus: done\ndependencies: [001-a]\nnext-criterion: 2\n---\nbody\n";
        let out = splice_references(
            content,
            &[(Some("api".to_string()), "003-u".to_string(), None)],
        );
        let expected = "---\nstatus: done\ndependencies: [001-a]\nreferences:\n  - service: api\n    spec: 003-u\nnext-criterion: 2\n---\nbody\n";
        assert_eq!(out, expected);
    }

    /// An entry writes `target` after `spec`, and one without writes exactly
    /// `service` and `spec`.
    #[test]
    fn a_target_is_written_after_spec_and_only_when_present() {
        let content = "---\nstatus: done\ndependencies: []\n---\nbody\n";
        let out = splice_references(
            content,
            &[
                (Some("api".to_string()), "003-u".to_string(), None),
                (
                    Some("api".to_string()),
                    "003-u".to_string(),
                    Some("specs/003-u/scenarios/e.md".to_string()),
                ),
            ],
        );
        assert_eq!(
            out,
            "---\nstatus: done\ndependencies: []\nreferences:\n  - service: api\n    spec: 003-u\n  - service: api\n    spec: 003-u\n    target: specs/003-u/scenarios/e.md\n---\nbody\n"
        );
        assert!(frontmatter_parses(&out));
    }

    /// A block-form `dependencies:` keeps its items: the references block goes
    /// after the entry's last continuation line, never between the key and
    /// its items, for the indented and the column-zero form alike. The
    /// `dependencies:` lines stay byte-identical (spec 030).
    #[test]
    fn block_is_inserted_after_a_block_form_dependencies_entry() {
        let records = [(Some("api".to_string()), "003-u".to_string(), None)];
        for items in ["  - 002-b\n  - 004-d\n", "- 002-b\n- 004-d\n"] {
            let content =
                format!("---\nstatus: done\ndependencies:\n{items}next-criterion: 2\n---\nbody\n");
            let expected = format!(
                "---\nstatus: done\ndependencies:\n{items}references:\n  - service: api\n    spec: 003-u\nnext-criterion: 2\n---\nbody\n"
            );
            assert_eq!(splice_references(&content, &records), expected, "{items:?}");
        }
        // The entry runs to the closing fence: the block goes just before it.
        let content = "---\nstatus: done\ndependencies:\n  - 002-b\n---\nbody\n";
        assert_eq!(
            splice_references(content, &records),
            "---\nstatus: done\ndependencies:\n  - 002-b\nreferences:\n  - service: api\n    spec: 003-u\n---\nbody\n"
        );
    }

    /// Blank lines and column-zero comments inside a block-form
    /// `dependencies:` belong to it: the references block goes after the last
    /// entry, never between the key and the items below such a line, and a blank line before the next key
    /// stays before it. A stale block with a blank line inside is removed
    /// whole.
    #[test]
    fn blank_lines_inside_a_block_stay_with_their_key() {
        let records = [(Some("api".to_string()), "003-u".to_string(), None)];
        let block = "references:\n  - service: api\n    spec: 003-u\n";
        for items in [
            "\n  - 002-b\n\n  - 004-d\n",
            "\n- 002-b\n\n\n- 004-d\n",
            "- 002-b\n# a note\n- 004-d\n",
        ] {
            let content = format!(
                "---\nstatus: done\ndependencies:\n{items}\nnext-criterion: 2\n---\nbody\n"
            );
            assert_eq!(
                splice_references(&content, &records),
                format!(
                    "---\nstatus: done\ndependencies:\n{items}{block}\nnext-criterion: 2\n---\nbody\n"
                ),
                "{items:?}"
            );
        }
        let stale = "---\nstatus: done\ndependencies: []\nreferences:\n\n  - service: null\n    spec: 003-old\n\nnext-criterion: 2\n---\nbody\n";
        assert_eq!(
            splice_references(stale, &records),
            format!("---\nstatus: done\ndependencies: []\n{block}\nnext-criterion: 2\n---\nbody\n")
        );
    }

    /// A stale block in the indentless form (`references:` then `- service:`
    /// at column zero) is removed whole; an indent-only skip left its entries
    /// behind the new block as invalid YAML.
    #[test]
    fn a_column_zero_references_block_is_replaced_whole() {
        let content = "---\nstatus: done\ndependencies: []\nreferences:\n- service: null\n  spec: 003-old\nnext-criterion: 2\n---\nbody\n";
        assert_eq!(
            splice_references(content, &[(None, "004-new".to_string(), None)]),
            "---\nstatus: done\ndependencies: []\nreferences:\n  - service: null\n    spec: 004-new\nnext-criterion: 2\n---\nbody\n"
        );
        assert_eq!(
            splice_references(content, &[]),
            "---\nstatus: done\ndependencies: []\nnext-criterion: 2\n---\nbody\n"
        );
    }

    /// A config that does not parse, or names an entry with no `path`, halts
    /// the run naming the file, and nothing is written: read as no registry, it
    /// gave every reference `service: null` (`CFG-ENV-003`, `CFG-ENV-008`).
    #[test]
    fn a_registry_that_cannot_be_read_halts_and_writes_nothing() {
        use crate::primitives::{PrimitiveError, git_fixture};
        for (config, invalid_entry) in [
            ("[services.api\n", false),
            (
                "[services.api]\nrepo = \"https://example.invalid/acme/api\"\npath = \"\"\n",
                true,
            ),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let repository = git2::Repository::init(tmp.path()).unwrap();
            let original = spec(REFERENCE);
            let path = tmp.path().join("specs/001-a/spec.md");
            git_fixture::write(&path, &original);
            git_fixture::write(&tmp.path().join(".ductus/config.toml"), config);
            git_fixture::commit_all(&repository, "feat: spec");
            let err = compute(
                &DeriveReferencesArgs {
                    write: true,
                    staged: false,
                },
                tmp.path(),
            )
            .unwrap_err();
            match &err {
                PrimitiveError::InvalidServiceEntry { alias, field, .. } => {
                    assert!(invalid_entry, "{err}");
                    assert_eq!((alias.as_str(), field.as_str()), ("api", "path"));
                }
                PrimitiveError::Toml { .. } => assert!(!invalid_entry, "{err}"),
                other => panic!("expected the registry to halt the run, got {other}"),
            }
            assert!(err.to_string().contains("config.toml"), "{err}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
        }
    }

    /// A stale `references:` flow list closing at column zero is valid YAML,
    /// and the splice skips through its balancing bracket, so the block is
    /// replaced whole. The same holds for a `dependencies:` flow list the new
    /// block goes after.
    #[test]
    fn a_flow_list_closing_at_column_zero_is_rewritten() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let original = "---\nstatus: done\ndependencies: [\n  002-b\n]\nreferences: [\n  {service: null, spec: 003-old}\n]\nnext-criterion: 1\n---\n\n[x](https://github.com/other/t/specs/004-new/spec.md)\n";
        assert!(frontmatter_parses(original), "the fixture starts as YAML");
        let path = tmp.path().join("specs/001-a/spec.md");
        git_fixture::write(&path, original);
        git_fixture::commit_all(&repository, "feat: spec");
        let result = compute(
            &DeriveReferencesArgs {
                write: true,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.updated, vec!["specs/001-a/spec.md"]);
        assert_eq!(result.unwritable, [] as [String; 0]);
        assert_eq!(result.unparseable, [] as [String; 0]);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "---\nstatus: done\ndependencies: [\n  002-b\n]\nreferences:\n  - service: null\n    spec: 004-new\nnext-criterion: 1\n---\n\n[x](https://github.com/other/t/specs/004-new/spec.md)\n"
        );
    }

    /// A spec outside the pending commit whose rewrite would not parse is
    /// still `unwritable` under `staged`, never `unwritten`: the guard runs
    /// before the staged filter, so the shipped hook's `--staged` run stops a
    /// commit over it (task 14's fourth item, owner, 2026-11-11).
    #[test]
    fn an_unstaged_unwritable_spec_is_named_under_staged() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        git_fixture::write(
            &tmp.path().join("specs/001-a/spec.md"),
            "---\nstatus: done\ntitle: [oops\ndependencies: []\n---\n\n[x](https://github.com/other/t/specs/004-new/spec.md)\n",
        );
        let b = tmp.path().join("specs/002-b/spec.md");
        git_fixture::write(&b, "---\nstatus: done\ndependencies: []\n---\n\n# B\n");
        git_fixture::commit_all(&repository, "feat: specs");
        git_fixture::write(
            &b,
            "---\nstatus: done\ndependencies: []\n---\n\n[y](https://github.com/other/t/specs/005-new/spec.md)\n",
        );
        let mut index = repository.index().unwrap();
        index.add_path(Path::new("specs/002-b/spec.md")).unwrap();
        index.write().unwrap();
        for write in [false, true] {
            let result = compute(
                &DeriveReferencesArgs {
                    write,
                    staged: true,
                },
                tmp.path(),
            )
            .unwrap();
            assert_eq!(
                result.unwritable,
                vec!["specs/001-a/spec.md"],
                "write {write}"
            );
            assert_eq!(result.unwritten, [] as [String; 0], "write {write}");
        }
    }

    /// A rewrite that would leave a block that does not parse — here the block
    /// was invalid before it, in another key — is `unwritable`, not
    /// `unparseable`, and never written, on a dry run and a write alike.
    #[test]
    fn a_splice_that_would_not_parse_is_unwritable_and_never_written() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let original = "---\nstatus: done\ntitle: [oops\ndependencies: []\n---\n\n[x](https://github.com/other/t/specs/004-new/spec.md)\n";
        assert!(!frontmatter_parses(original), "the fixture starts invalid");
        let path = tmp.path().join("specs/001-a/spec.md");
        git_fixture::write(&path, original);
        git_fixture::commit_all(&repository, "feat: spec");
        for write in [false, true] {
            let result = compute(
                &DeriveReferencesArgs {
                    write,
                    staged: false,
                },
                tmp.path(),
            )
            .unwrap();
            assert_eq!(
                result.unwritable,
                vec!["specs/001-a/spec.md"],
                "write {write}"
            );
            assert_eq!(result.unparseable, [] as [String; 0], "write {write}");
            assert_eq!(result.updated, [] as [String; 0], "write {write}");
            assert!(!result.drift, "write {write}");
            assert_eq!(result.examined, 1, "write {write}");
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                original,
                "write {write}"
            );
        }
    }

    /// As `derive-dependencies`: an untracked spec whose path is not UTF-8 is
    /// named lossily in `untracked-skipped`, never dropped (022 task 78).
    /// Compiled where the filesystem accepts such a name, since APFS refuses
    /// one.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_untracked_spec_path_that_is_not_utf8_is_skipped_not_dropped() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        git_fixture::write(
            &tmp.path().join("specs/001-a/spec.md"),
            "---\nstatus: done\ndependencies: []\n---\n\n# A\n",
        );
        git_fixture::commit_all(&repository, "feat: spec");
        git_fixture::write_bytes_path(
            tmp.path(),
            b"specs/002-caf\xe9/spec.md",
            "---\nstatus: draft\ndependencies: []\n---\n\n# B\n",
        );
        let result = compute(
            &DeriveReferencesArgs {
                write: false,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(
            result.untracked_skipped,
            vec!["specs/002-caf\u{FFFD}/spec.md".to_string()]
        );
        assert_eq!(result.examined, 1);
    }

    /// As `derive-dependencies`: a tracked spec whose path is not UTF-8 is
    /// named lossily in `unparseable`, never as `absent` and never counted in
    /// `examined` (022 task 77).
    #[test]
    fn a_tracked_spec_path_that_is_not_utf8_is_unparseable_not_dropped() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        git_fixture::write(
            &tmp.path().join("specs/001-a/spec.md"),
            "---\nstatus: done\ndependencies: []\n---\n\n# A\n",
        );
        git_fixture::commit_all(&repository, "feat: spec");
        git_fixture::track_bytes(&repository, b"specs/002-caf\xe9/spec.md");
        let result = compute(
            &DeriveReferencesArgs {
                write: false,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.unparseable, vec!["specs/002-caf\u{FFFD}/spec.md"]);
        assert_eq!(result.absent, [] as [String; 0]);
        assert_eq!(result.examined, 1);
    }

    /// A block that opens and never closes has nothing derived from it: it
    /// stays `unparseable`, and is not `unwritable`.
    #[test]
    fn an_unterminated_fence_is_unparseable_not_unwritable() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let path = tmp.path().join("specs/001-a/spec.md");
        git_fixture::write(
            &path,
            "---\nstatus: done\n\n[x](https://github.com/other/t/specs/004-new/spec.md)\n",
        );
        git_fixture::commit_all(&repository, "feat: spec");
        let result = compute(
            &DeriveReferencesArgs {
                write: true,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.unparseable, vec!["specs/001-a/spec.md"]);
        assert_eq!(result.unwritable, [] as [String; 0]);
    }

    #[test]
    fn block_goes_before_the_closing_fence_when_there_is_no_dependencies_key() {
        let content = "---\nstatus: done\n---\nbody\n";
        let out = splice_references(content, &[(None, "003-u".to_string(), None)]);
        let expected =
            "---\nstatus: done\nreferences:\n  - service: null\n    spec: 003-u\n---\nbody\n";
        assert_eq!(out, expected);
    }

    #[test]
    fn an_empty_derivation_removes_a_stale_block_entirely() {
        let content = "---\nstatus: done\ndependencies: []\nreferences:\n  - service: api\n    spec: 003-u\nnext-criterion: 2\n---\nbody\n";
        let out = splice_references(content, &[]);
        assert_eq!(
            out,
            "---\nstatus: done\ndependencies: []\nnext-criterion: 2\n---\nbody\n"
        );
        assert!(!out.contains("references:"), "stale block survived");
    }

    #[test]
    fn an_empty_derivation_on_a_spec_without_a_block_is_a_no_op() {
        let content = "---\nstatus: done\ndependencies: []\n---\nbody\n";
        assert_eq!(splice_references(content, &[]), content);
    }

    #[test]
    fn splice_is_idempotent() {
        let records = vec![(Some("api".to_string()), "003-u".to_string(), None)];
        let content = "---\nstatus: done\ndependencies: []\n---\nbody\n";
        let once = splice_references(content, &records);
        assert_eq!(splice_references(&once, &records), once);
    }

    #[test]
    fn splice_only_touches_frontmatter() {
        let content = "---\nstatus: done\ndependencies: []\n---\nreferences: not frontmatter\n";
        let out = splice_references(content, &[]);
        assert!(out.contains("references: not frontmatter"));
    }

    #[test]
    fn splice_preserves_crlf() {
        let content = "---\r\nstatus: done\r\ndependencies: []\r\n---\r\nbody\r\n";
        let out = splice_references(content, &[(None, "003-u".to_string(), None)]);
        assert!(out.contains("references:\r\n"));
        assert!(!out.contains("references:\n\n"));
    }

    #[test]
    fn the_shared_exclusions_apply() {
        let reg = registry(&[]);
        let content = spec(
            "```\n[fenced](https://h/o/other/specs/003-a/spec.md)\n```\n\n\
             > [quoted](https://h/o/other/specs/004-b/spec.md)\n\n\
             ## See also\n\n[nav](https://h/o/other/specs/005-c/spec.md)\n",
        );
        assert_eq!(harvest(&content, &reg, &[]).records, [] as [Reference; 0]);
    }

    /// A malformed `[artifacts] read-size-bytes` halts a writing call before
    /// it rewrites any spec, as it halts `derive-dependencies`
    /// (`DERIVE_REFERENCES`; spec 067, task 32).
    #[test]
    fn a_malformed_read_size_halts_a_writing_call_before_any_write() {
        use crate::primitives::git_fixture;
        const LINK: &str = "[x](https://github.com/other/t/specs/003-user/spec.md)";
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let a = tmp.path().join("specs/001-a/spec.md");
        git_fixture::write(&a, &spec(LINK));
        git_fixture::commit_all(&repository, "feat: specs");
        git_fixture::write(
            &tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 0\n",
        );
        let before = std::fs::read_to_string(&a).unwrap();
        let err = run(
            &DeriveReferencesArgs {
                write: true,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap_err();
        assert!(
            matches!(
                err,
                crate::primitives::PrimitiveError::InvalidReadSize { .. }
            ),
            "{err}"
        );
        assert_eq!(std::fs::read_to_string(&a).unwrap(), before);
    }

    /// The result is bounded (`BE-PAYLOAD-001`; 067 scenario
    /// `derive-references-results-are-bounded`): inline at the default read
    /// size, and past it every list, `unwritable` with them, is in the file
    /// `lists-file` names, exactly as the derivation produced it, with only
    /// the counts inline.
    #[test]
    fn past_the_read_size_every_list_moves_to_the_list_file() {
        use crate::primitives::git_fixture;
        const LINK: &str = "[x](https://github.com/other/t/specs/003-user/spec.md)";
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        // 001 drifts; 002 drifts with frontmatter that will not re-parse, so
        // it is unwritable; 003 is in sync; 004 is an untracked draft.
        git_fixture::write(&tmp.path().join("specs/001-a/spec.md"), &spec(LINK));
        git_fixture::write(
            &tmp.path().join("specs/002-b/spec.md"),
            &format!("---\nstatus: done\ntitle: [oops\ndependencies: []\n---\n\n{LINK}\n"),
        );
        git_fixture::write(&tmp.path().join("specs/003-c/spec.md"), &spec("nothing"));
        git_fixture::commit_all(&repository, "feat: specs");
        git_fixture::write(&tmp.path().join("specs/004-d/spec.md"), &spec("nothing"));
        let args = DeriveReferencesArgs {
            write: false,
            staged: false,
        };
        let whole = compute(&args, tmp.path()).unwrap();
        assert_eq!(whole.updated, vec!["specs/001-a/spec.md"]);
        assert_eq!(whole.unwritable, vec!["specs/002-b/spec.md"]);
        assert_eq!(whole.untracked_skipped, vec!["specs/004-d/spec.md"]);

        let inline = run(&args, tmp.path()).unwrap();
        assert_eq!(inline.form, ListsForm::Inline);
        assert_eq!(inline.updated.as_deref(), Some(whole.updated.as_slice()));
        assert_eq!(
            inline.unwritable.as_deref(),
            Some(whole.unwritable.as_slice())
        );
        assert_eq!(inline.lists_file, None);

        git_fixture::write(
            &tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 1\n",
        );
        let bounded = run(&args, tmp.path()).unwrap();
        assert_eq!(bounded.form, ListsForm::File);
        assert_eq!(
            (
                &bounded.updated,
                &bounded.unwritten,
                &bounded.untracked_skipped,
                &bounded.unparseable,
                &bounded.unwritable,
                &bounded.absent
            ),
            (&None, &None, &None, &None, &None, &None),
            "a list stayed inline"
        );
        assert_eq!(
            (
                bounded.updated_count,
                bounded.unwritable_count,
                bounded.untracked_skipped_count
            ),
            (1, 1, 1)
        );
        assert!(bounded.drift, "drift stays inline, which the CI gate reads");
        let file = bounded.lists_file.clone().expect("a lists-file path");
        assert!(
            file.starts_with(".ductus/results/derive-references/all-specs/"),
            "{file}"
        );
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        for (key, list) in [
            ("updated", &whole.updated),
            ("unwritten", &whole.unwritten),
            ("untracked-skipped", &whole.untracked_skipped),
            ("unparseable", &whole.unparseable),
            ("unwritable", &whole.unwritable),
            ("absent", &whole.absent),
        ] {
            assert_eq!(lists[key], serde_json::json!(list), "`{key}`");
        }
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "derive-references",
            &serde_json::to_value(&bounded).unwrap(),
            &lists,
        );
    }

    /// A tracked spec that is a link leaving the project is never read, and
    /// `--write` never replaces it with a regular file holding the outside
    /// content plus a derived block (`BE-INPUT-004`). It is named
    /// `unparseable`, so it does not read as examined: the file beyond it
    /// carries a reference that would drift, so only the screen keeps it out
    /// of `updated`.
    #[cfg(unix)]
    #[test]
    fn a_tracked_spec_that_leaves_the_project_is_named_and_never_rewritten() {
        use crate::primitives::git_fixture;
        const LINK: &str = "[x](https://github.com/other/t/specs/003-user/spec.md)";
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        let repository = git2::Repository::init(&project).unwrap();
        git_fixture::write(&project.join("specs/001-a/spec.md"), &spec("nothing"));
        let outside = tmp.path().join("outside.md");
        let content = spec(LINK);
        std::fs::write(&outside, &content).unwrap();
        std::fs::create_dir_all(project.join("specs/002-b")).unwrap();
        let link = project.join("specs/002-b/spec.md");
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        git_fixture::commit_all(&repository, "feat: specs");

        let result = compute(
            &DeriveReferencesArgs {
                write: true,
                staged: false,
            },
            &project,
        )
        .unwrap();
        assert_eq!(result.unparseable, vec!["specs/002-b/spec.md"]);
        assert_eq!(result.examined, 1, "only the contained spec was read");
        assert!(result.updated.is_empty(), "{:?}", result.updated);
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink(),
            "the link was replaced"
        );
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), content);
    }
}

//! `derive-dependencies` — regenerate every spec's frontmatter
//! `dependencies:` from the sibling-spec links in its body.
//!
//! Body inline links are authoritative; the frontmatter is a derived index
//! (spec 017). This primitive replaces `.ductus/scripts/gen-spec-deps.sh`,
//! which ran the same derivation in `awk` on every adopter's machine on every
//! commit. §runtime-boundary principle 3 names shell pipelines that parse
//! frontmatter or markdown structure as *not* a sanctioned substitute for a
//! primitive; the script predates the runtime being required, and this is the
//! promotion (see `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`).
//!
//! ## What it derives
//!
//! For each tracked feature spec, the set of `NNN-slug` sibling directories
//! named by an inline link in the harvestable body — `](../NNN-slug/…)` or
//! `](<specs-root>/NNN-slug/…)` — sorted and deduplicated. The harvestable
//! region (what the four exclusions drop) is [`super::spec_links`]'s
//! contract, shared with `derive-references`.
//!
//! **Self-links are recorded, never stripped.** A spec linking itself is a
//! 1-cycle, and the cycle check below is what surfaces it; silently dropping
//! the edge would hide the defect it exists to report.
//!
//! ## Empty is `[]`, not absent
//!
//! A spec with no sibling links gets `dependencies: []` — the key present and
//! empty. This differs from `derive-references`, where an empty index removes
//! the key entirely. The asymmetry is deliberate and load-bearing: unifying
//! the two would rewrite frontmatter across every spec in a corpus and read
//! as a mass mechanical edit. Each primitive keeps its own rule.
//!
//! ## Cycle detection
//!
//! After the rewrite — so any diff is visible in the working tree even when
//! the run fails — Tarjan's SCC runs over the derived graph. Any SCC of size
//! greater than one, and any self-loop, is a cycle. The graph always spans
//! *every* tracked spec even under `--staged`, because a staged edge can
//! close a cycle through a spec that is not staged.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::primitives::spec_links::{
    continues_key, flow_value_end, frontmatter_parses, harvestable_lines,
    has_unterminated_frontmatter, is_frontmatter_fence,
};
use crate::primitives::{PrimitiveError, ReadSnapshot, Result, rel_path};
use crate::schema::paths;
use crate::schema::primitives::{DeriveDependenciesArgs, DeriveDependenciesResult, ListsForm};

/// Execute the `derive-dependencies` primitive: [`compute`], returned inline
/// while it fits `[artifacts] read-size-bytes`, and past it with its
/// lists in the file it names and only their counts inline ([`bound`]; spec
/// 080, AC7).
///
/// # Errors
///
/// Every error [`compute`] returns, and a list file that cannot be written,
/// which `bounded_lists::place` returns; a writing run has written by then.
pub fn run(args: &DeriveDependenciesArgs, repo: &Path) -> Result<DeriveDependenciesResult> {
    bound(repo, compute(args, repo)?)
}

/// One derivation, whole: what `derive-dependencies` returns before its
/// result is bounded. Each field is [`DeriveDependenciesResult`]'s of the
/// same name. The CLI gates and reports on this, so a cycle the bound moves
/// to a file still blocks a commit and is still named on stderr.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derived {
    /// As [`DeriveDependenciesResult`]'s `drift`, whole.
    pub drift: bool,
    /// As [`DeriveDependenciesResult`]'s `updated`, whole.
    pub updated: Vec<String>,
    /// As [`DeriveDependenciesResult`]'s `unwritten`, whole.
    pub unwritten: Vec<String>,
    /// As [`DeriveDependenciesResult`]'s `examined`, whole.
    pub examined: u32,
    /// As [`DeriveDependenciesResult`]'s `untracked-skipped`, whole.
    pub untracked_skipped: Vec<String>,
    /// As [`DeriveDependenciesResult`]'s `absent`, whole.
    pub absent: Vec<String>,
    /// As [`DeriveDependenciesResult`]'s `cycles`, whole.
    pub cycles: Vec<Vec<String>>,
    /// As [`DeriveDependenciesResult`]'s `unparseable`, whole.
    pub unparseable: Vec<String>,
    /// As [`DeriveDependenciesResult`]'s `unwritable`, whole.
    pub unwritable: Vec<String>,
    /// As [`DeriveDependenciesResult`]'s `refused`, whole.
    pub refused: Vec<String>,
    /// As [`DeriveDependenciesResult`]'s `specs-root`, whole.
    pub specs_root: String,
    /// As [`DeriveDependenciesResult`]'s `wrote`, whole.
    pub wrote: bool,
}

/// `derived` held to `[artifacts] read-size-bytes`: past it, its lists go
/// to the file it names, with their counts inline (`bounded_lists::place`).
///
/// # Errors
///
/// What `bounded_lists::place` returns: a malformed read size, or a list file
/// that cannot be written.
pub fn bound(repo: &Path, derived: Derived) -> Result<DeriveDependenciesResult> {
    let lists = serde_json::json!({
        "updated": derived.updated,
        "unwritten": derived.unwritten,
        "untracked-skipped": derived.untracked_skipped,
        "absent": derived.absent,
        "cycles": derived.cycles,
        "unparseable": derived.unparseable,
        "unwritable": derived.unwritable,
        "refused": derived.refused,
    });
    let mut result = DeriveDependenciesResult {
        drift: derived.drift,
        updated_count: derived.updated.len(),
        updated: Some(derived.updated),
        unwritten_count: derived.unwritten.len(),
        unwritten: Some(derived.unwritten),
        examined: derived.examined,
        untracked_skipped_count: derived.untracked_skipped.len(),
        untracked_skipped: Some(derived.untracked_skipped),
        absent_count: derived.absent.len(),
        absent: Some(derived.absent),
        cycles_count: derived.cycles.len(),
        cycles: Some(derived.cycles),
        unparseable_count: derived.unparseable.len(),
        unparseable: Some(derived.unparseable),
        // Absent when empty in the inline form too, so a result with nothing
        // unwritable reads as it did before the list existed.
        unwritable_count: derived.unwritable.len(),
        unwritable: Some(derived.unwritable).filter(|list| !list.is_empty()),
        // Absent when empty, as `unwritable` is.
        refused_count: derived.refused.len(),
        refused: Some(derived.refused).filter(|list| !list.is_empty()),
        specs_root: derived.specs_root,
        wrote: derived.wrote,
        form: ListsForm::Inline,
        lists_file: None,
    };
    if let Some(file) = super::bounded_lists::place(
        repo,
        "derive-dependencies",
        super::bounded_lists::ALL_SPECS,
        &result,
        &lists,
    )? {
        result.form = ListsForm::File;
        result.updated = None;
        result.unwritten = None;
        result.untracked_skipped = None;
        result.absent = None;
        result.cycles = None;
        result.unparseable = None;
        result.unwritable = None;
        result.refused = None;
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// Derive every tracked spec's `dependencies:` and the graph's cycles,
/// writing the rewrite under `write`.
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
/// [`super::PrimitiveError::Io`] when a spec cannot be read or the rewrite
/// cannot be persisted; and [`super::PrimitiveError::Git`] when a
/// repository contains the project but its index or status cannot be read —
/// the listing of which specs to derive then has no answer, and guessing one
/// would rewrite drafts or skip specs silently; and
/// [`super::PrimitiveError::InvalidPath`] when no repository contains the
/// project and its spec root is or runs through a link that leaves it. A cycle
/// is a **domain outcome** reported in the result, not an error: the caller
/// decides whether it blocks.
pub fn compute(args: &DeriveDependenciesArgs, repo: &Path) -> Result<Derived> {
    compute_between(args, repo, &mut |_| {})
}

/// [`compute`], calling `before_write` with each spec's path after it is read
/// and its rewrite computed and before it is written, which a test replaces to
/// change a file in that window.
fn compute_between(
    args: &DeriveDependenciesArgs,
    repo: &Path,
    before_write: &mut dyn FnMut(&str),
) -> Result<Derived> {
    super::check_artifact_size::resolve_threshold(repo)?;
    let specs_root = paths::Paths::load(repo)?.specs_root;
    let specs_dir = repo.join(&specs_root);

    let tracked = super::list_tracked_specs(repo, &specs_root)?;
    // An untracked spec whose path is not UTF-8 is named lossily after the
    // decoded ones: skipped and never read, so its lossy name opens nothing.
    let untracked = super::list_untracked_specs(repo, &specs_root)?;
    let untracked = [untracked.decoded, untracked.undecodable].concat();
    let staged = if args.staged {
        Some(super::list_staged_specs(repo, &specs_root)?)
    } else {
        None
    };

    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut updated = Vec::new();
    let mut unwritten = Vec::new();
    let mut unparseable = Vec::new();
    let mut unwritable = Vec::new();
    let mut refused = Vec::new();
    let mut absent = Vec::new();
    let mut read_count: usize = 0;

    for spec in &tracked.decoded {
        let path = repo.join(spec);
        if super::leaves_project(repo, spec) {
            // The index names a path the repository holds, and a link on it
            // that leaves the project would be read, and under `write`
            // replaced by a regular file holding the outside content
            // (`BE-INPUT-004`). Never opened, and named so it does not read as
            // examined: its `dependencies:` is unknown, like an unterminated
            // block's.
            unparseable.push(spec.clone());
            continue;
        }
        if !path.is_file() {
            // Tracked in the index but not on disk. Named rather than dropped,
            // for the reason recorded on `derive_references` — counting it in
            // `examined` asserts a subject that was never read.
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
        let own_slug = super::spec_feature_slug(spec, &specs_root).unwrap_or_default();
        if has_unterminated_frontmatter(content) {
            // No closing fence means the splice below has no anchor, so the
            // spec is left alone. Say so rather than letting it read as clean.
            unparseable.push(spec.clone());
            continue;
        }

        let deps = harvest(content, &specs_root);
        graph.insert(own_slug, deps.iter().cloned().collect());

        let rewritten = splice_dependencies(content, &deps);
        if rewritten == content {
            if !deps.is_empty() && !has_dependencies_key(content) {
                // Links to siblings and no key to hold them: the splice leaves
                // the key where the author decides, so the index cannot be
                // written here and only an edit by hand fixes it. Named, so
                // the spec does not read as in sync (`QUAL-CLAIM-001`).
                unwritable.push(spec.clone());
            }
            continue;
        }
        if !frontmatter_parses(&rewritten) {
            // The splice edits lines, and this block held a value shape its
            // line rules do not cover, or was not YAML to begin with, so its
            // output is not YAML. Writing it would corrupt the spec while
            // reporting it updated. The index is stale and cannot be fixed
            // here, so it is `unwritable` (a failure on the CLI), not
            // `unparseable` (an unknown), and is named before the staged
            // filter so a dry run, a write and a staged run say the same.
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
    // A tracked spec whose path is not UTF-8 is never opened: its lossy name
    // would read as absent, and its `dependencies:` is unknown, as a linked
    // one's is (022 task 77).
    unparseable.extend(tracked.undecodable);

    let cycles = find_cycles(&graph);

    Ok(Derived {
        drift: !updated.is_empty(),
        updated,
        unwritten,
        examined: u32::try_from(read_count).unwrap_or(u32::MAX),
        untracked_skipped: untracked,
        unparseable,
        unwritable,
        refused,
        absent,
        cycles,
        specs_root: rel_path(&specs_dir, repo),
        wrote: args.write,
    })
}

/// Harvest the sorted, deduplicated sibling slugs from a spec's body.
fn harvest(content: &str, specs_root: &str) -> BTreeSet<String> {
    let mut slugs = BTreeSet::new();
    for line in harvestable_lines(content) {
        scan_line(line.text, specs_root, 1, &mut slugs);
    }
    slugs
}

/// Collect every sibling-spec link target on one line: `](../NNN-slug` or
/// `](<specs-root>/NNN-slug`.
///
/// Hand-matched rather than compiled from a format string. A regex here would
/// have to interpolate the configured spec root, which makes construction
/// fallible on a value this function cannot validate — and the only honest
/// responses to that are an `unwrap` or an error path for a case that cannot
/// happen. Matching directly has neither, and the grammar is three tokens.
///
/// `depth` is how many directory levels below the spec root the *citing* file
/// sits, which is how many `../` segments its relative links carry: 1 for a
/// `spec.md`, 2 for a `scenarios/{slug}.md`. The repo-root-relative form
/// (`](<specs-root>/NNN-slug`) is depth-independent and always matches.
///
/// `pub(crate)` with that parameter so the pre-`done` gate's cross-spec-impact
/// check reads back-links with this matcher rather than growing a second one
/// (spec 050, `a-declared-cross-spec-impact-gates-done`).
pub(crate) fn scan_line(line: &str, specs_root: &str, depth: usize, out: &mut BTreeSet<String>) {
    let mut cursor = 0;
    while let Some(pos) = line[cursor..].find("](") {
        // Always advance past the delimiter, so a non-matching link cannot
        // spin the loop.
        cursor += pos + 2;
        let rest = &line[cursor..];
        let relative = {
            let mut tail = Some(rest);
            for _ in 0..depth {
                tail = tail.and_then(|t| t.strip_prefix("../"));
            }
            tail
        };
        let after_prefix = if let Some(tail) = relative {
            tail
        } else if let Some(tail) = rest
            .strip_prefix(specs_root)
            .and_then(|tail| tail.strip_prefix('/'))
        {
            tail
        } else {
            continue;
        };
        if let Some(slug) = leading_slug(after_prefix) {
            out.insert(slug.to_string());
        }
    }
}

/// The feature-directory segment at the head of `s`, in **either** form
/// spec 051 defines. `None` when the first segment is not a feature
/// directory.
///
/// Delegates to [`super::parse_feature_dir`] rather than re-deriving the
/// grammar. It used to test *exactly* three ASCII digits and a hyphen,
/// which disagreed with the shared rule in both directions at once: a link
/// to a branch-scoped spec (`1234.1-slug`) or to a four-digit one
/// (`1000-slug`) harvested **no** edge, silently, so the dependency never
/// appeared in the frontmatter and nothing reported its absence.
///
/// The guard is load-bearing and so is widened rather than removed:
/// `harvest` writes this set straight into `dependencies:` with no
/// downstream validation against the enumerated corpus, which is what
/// distinguishes it from the audit script that carried the same grammar
/// and could drop it outright.
///
/// **The charset check is separate from the form check, and both are
/// required.** [`super::parse_feature_dir`] deliberately does *not* hold a
/// sequential directory's trailing slug to the slug grammar — it exists to
/// recognize directories that already exist on disk, where an adopter's
/// spec root may legitimately hold a name that predates the grammar's
/// enforcement. This call site is the opposite trust context: its input is
/// a link target copied out of a document body, and its output is written
/// verbatim into a YAML flow sequence. Delegating the form alone let
/// `](../001-x], status: done, [y/spec.md)` render as
/// `dependencies: [001-x], status: done, [y]`, splicing a second key onto
/// the line — proven by probe, in the pass that introduced it. So the form
/// comes from the shared grammar and the charset stays local, which is
/// what the predicate this replaced was quietly providing.
///
/// **The charset also decides where the candidate ends**, which is the
/// second thing the old predicate was doing silently. It scanned forward
/// while the bytes were `[a-z0-9-]` and stopped, so `](../002-b)` yielded
/// `002-b`; terminating on `/` alone instead left the `)` attached and
/// dropped the edge — a directory-only link to a sibling spec harvested
/// nothing. Both regressions came from the same move and neither was
/// visible in this corpus, which happens to hold no such link. Scanning to
/// the first byte outside the feature-name charset restores the old
/// boundary exactly while leaving the *form* rule widened, and it closes
/// the splice by construction: a `]`, a comma or a space ends the
/// candidate rather than entering it.
///
/// **A candidate no `/` follows may name a file**, as `](../001-notes.md)`
/// does, so it is read by [`super::parse_feature_leaf`], which takes no
/// name holding a `.` for a sequential spec; one a `/` follows is a
/// directory, read whole, so a link into `042-support-node-1.5/` is an edge
/// (spec 051 task 40).
fn leading_slug(s: &str) -> Option<&str> {
    let end = s
        .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.'))
        .unwrap_or(s.len());
    let seg = &s[..end];
    let form = if s[end..].starts_with('/') {
        super::parse_feature_dir(seg)
    } else {
        super::parse_feature_leaf(seg)
    };
    form.map(|_| seg)
}

/// Replace the frontmatter's `dependencies:` entry — the key line *and* every
/// continuation line beneath it ([`continues_key`]: indented, a column-zero
/// `- ` entry, or a blank line an entry follows) — with the derived list.
///
/// Replacing only the key line is correct for the inline flow form
/// (`dependencies: [a, b]`) but corrupts the equally-valid block form:
///
/// ```text
/// dependencies:          ->   dependencies: []
///   - 000-stale                 - 000-stale     <- orphaned, invalid YAML
/// ```
///
/// The two shell generators diverged on exactly this; one had the
/// continuation skip and the other did not. The skip itself then missed the
/// indentless form, where the entries sit at the key's own column
/// (`dependencies:` then `- 009-old`, what `PyYAML` and Psych emit), and left
/// them behind the new value the same way, and so did a blank line or a
/// column-zero comment inside the list, which ended the skip with entries
/// still below it. A blank line or comment before the next key is not part of
/// the list and is kept.
///
/// A multi-line flow value (`dependencies: [`, entries, then `]`, which YAML
/// lets close at column zero) is skipped through its balancing bracket
/// ([`flow_value_end`]) before [`continues_key`] applies. A shape the line
/// rules still do not cover leaves a block that does not parse; [`compute`]
/// checks the output and reports such a spec `unwritable` rather than writing
/// it.
///
/// A spec with no `dependencies:` key is left untouched rather than having
/// one inserted: where the key belongs in the frontmatter is an authoring
/// decision, and `validate-frontmatter` owns reporting its absence.
fn splice_dependencies(content: &str, deps: &BTreeSet<String>) -> String {
    let new_line = if deps.is_empty() {
        "dependencies: []".to_string()
    } else {
        format!(
            "dependencies: [{}]",
            deps.iter().cloned().collect::<Vec<_>>().join(", ")
        )
    };

    let line_ending = super::line_ending_of(content);
    let mut out: Vec<String> = Vec::new();
    let mut fm_seen = false;
    let mut in_fm = false;
    let mut replaced = false;
    let mut skipping = false;
    // The last line of a multi-line flow value on the replaced key.
    let mut flow_end = 0;
    let lines: Vec<&str> = content
        .lines()
        .map(|raw| raw.strip_suffix('\r').unwrap_or(raw))
        .collect();

    for (idx, &line) in lines.iter().enumerate() {
        if is_frontmatter_fence(line) {
            if !fm_seen && idx == 0 {
                in_fm = true;
                fm_seen = true;
                out.push(line.to_string());
                continue;
            }
            if in_fm {
                in_fm = false;
                skipping = false;
                out.push(line.to_string());
                continue;
            }
        }

        if in_fm && skipping {
            // Continuation lines of the replaced key belong to its old value.
            if idx <= flow_end || continues_key(&lines, idx) {
                continue;
            }
            skipping = false;
        }

        if in_fm && !replaced && line.starts_with("dependencies:") {
            out.push(new_line.clone());
            replaced = true;
            skipping = true;
            flow_end = flow_value_end(&lines, idx);
            continue;
        }

        out.push(line.to_string());
    }

    let mut joined = out.join(line_ending);
    if content.ends_with('\n') {
        joined.push_str(line_ending);
    }
    joined
}

/// Whether the frontmatter carries a `dependencies:` key, as
/// [`splice_dependencies`] reads one: a line starting with it between the
/// opening fence and the next.
fn has_dependencies_key(content: &str) -> bool {
    let mut lines = content
        .lines()
        .map(|raw| raw.strip_suffix('\r').unwrap_or(raw));
    if !lines.next().is_some_and(is_frontmatter_fence) {
        return false;
    }
    lines
        .take_while(|line| !is_frontmatter_fence(line))
        .any(|line| line.starts_with("dependencies:"))
}

/// Tarjan's strongly-connected-components over the derived graph.
///
/// Returns each cycle's members in sorted order, the cycles themselves sorted
/// by their least member, so output is stable across runs. An SCC of size one
/// is a cycle only when the node links itself.
///
/// Iterative rather than recursive: a spec corpus is author-controlled and a
/// deep dependency chain would otherwise put stack depth at the mercy of the
/// input.
fn find_cycles(graph: &BTreeMap<String, Vec<String>>) -> Vec<Vec<String>> {
    #[derive(Clone, Copy)]
    struct Frame {
        node: usize,
        edge: usize,
    }

    let nodes: Vec<&String> = graph.keys().collect();
    let index_of: BTreeMap<&str, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, name)| (name.as_str(), i))
        .collect();
    let adjacency: Vec<Vec<usize>> = nodes
        .iter()
        .map(|name| {
            graph[*name]
                .iter()
                .filter_map(|dep| index_of.get(dep.as_str()).copied())
                .collect()
        })
        .collect();

    let n = nodes.len();
    let mut index = vec![usize::MAX; n];
    let mut lowlink = vec![usize::MAX; n];
    let mut on_stack = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut next_index = 0usize;
    let mut cycles: Vec<Vec<String>> = Vec::new();

    for root in 0..n {
        if index[root] != usize::MAX {
            continue;
        }
        let mut call_stack = vec![Frame {
            node: root,
            edge: 0,
        }];
        index[root] = next_index;
        lowlink[root] = next_index;
        next_index += 1;
        stack.push(root);
        on_stack[root] = true;

        while let Some(frame) = call_stack.last_mut() {
            let v = frame.node;
            if frame.edge < adjacency[v].len() {
                let w = adjacency[v][frame.edge];
                frame.edge += 1;
                if index[w] == usize::MAX {
                    index[w] = next_index;
                    lowlink[w] = next_index;
                    next_index += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    call_stack.push(Frame { node: w, edge: 0 });
                } else if on_stack[w] {
                    lowlink[v] = lowlink[v].min(index[w]);
                }
                continue;
            }

            // Every edge explored: close the node.
            call_stack.pop();
            if let Some(parent) = call_stack.last() {
                lowlink[parent.node] = lowlink[parent.node].min(lowlink[v]);
            }
            if lowlink[v] == index[v] {
                let mut component = Vec::new();
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    component.push(nodes[w].clone());
                    if w == v {
                        break;
                    }
                }
                let is_self_loop = component.len() == 1 && adjacency[v].contains(&v);
                if component.len() > 1 || is_self_loop {
                    component.sort();
                    cycles.push(component);
                }
            }
        }
    }

    cycles.sort();
    cycles
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// The tests read the whole derivation: [`super::compute`], which
    /// [`super::run`] bounds.
    fn run(args: &DeriveDependenciesArgs, repo: &Path) -> Result<Derived> {
        compute(args, repo)
    }

    fn spec(deps_line: &str, body: &str) -> String {
        format!("---\nstatus: done\n{deps_line}\n---\n\n{body}\n")
    }

    /// A refused spec is listed inline while the result fits, absent with its
    /// count when none, and moves to the list file, count inline, past the
    /// read size (spec 067, task 36).
    #[test]
    fn a_refused_spec_is_listed_inline_and_moves_to_the_list_file_past_the_read_size() {
        let tmp = tempfile::tempdir().unwrap();
        let derived = |refused: Vec<String>| Derived {
            drift: false,
            updated: vec![],
            unwritten: vec![],
            examined: 1,
            untracked_skipped: vec![],
            absent: vec![],
            cycles: vec![],
            unparseable: vec![],
            unwritable: vec![],
            refused,
            specs_root: "specs".into(),
            wrote: true,
        };
        let inline = bound(tmp.path(), derived(vec!["specs/001-a/spec.md".into()])).unwrap();
        assert_eq!(
            inline.refused,
            Some(vec!["specs/001-a/spec.md".to_string()])
        );
        assert_eq!(inline.refused_count, 1);
        let clean = bound(tmp.path(), derived(vec![])).unwrap();
        assert_eq!((clean.refused, clean.refused_count), (None, 0));

        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 1\n",
        )
        .unwrap();
        let moved = bound(tmp.path(), derived(vec!["specs/001-a/spec.md".into()])).unwrap();
        assert_eq!(moved.form, ListsForm::File);
        assert_eq!(moved.refused, None, "`refused` left the inline result");
        assert_eq!(moved.refused_count, 1);
        let lists: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(tmp.path().join(moved.lists_file.unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(lists["refused"], serde_json::json!(["specs/001-a/spec.md"]));
    }

    /// Two drifted specs in a repository; returns the tree, `001-a` and
    /// `002-b` (both link `003-c`, and carry a stale `dependencies: []`).
    fn two_drifted() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let a = tmp.path().join("specs/001-a/spec.md");
        let b = tmp.path().join("specs/002-b/spec.md");
        let c = tmp.path().join("specs/003-c/spec.md");
        git_fixture::write(&a, &spec("dependencies: []", "[c](../003-c/spec.md)"));
        git_fixture::write(&b, &spec("dependencies: []", "[c](../003-c/spec.md)"));
        git_fixture::write(&c, &spec("dependencies: []", "nothing"));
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
        let theirs = spec("dependencies: []", "[c](../003-c/spec.md)\n\nTheir edit.");
        let args = DeriveDependenciesArgs {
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
        assert!(
            std::fs::read_to_string(&b)
                .unwrap()
                .contains("dependencies: [003-c]")
        );
    }

    /// With nothing changing between the reads and the writes, every drifted
    /// spec is written and none is refused.
    #[test]
    fn an_unchanged_spec_is_written_and_none_is_refused() {
        let (tmp, a, b) = two_drifted();
        let args = DeriveDependenciesArgs {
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
                    .contains("dependencies: [003-c]")
            );
        }
    }

    /// A clean report-only run reports the drifted specs, refuses nothing, and
    /// writes nothing: the write path, which is where a spec is refused, is
    /// never reached.
    #[test]
    fn a_report_only_run_refuses_nothing_and_writes_nothing() {
        let (tmp, a, b) = two_drifted();
        let before = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
        let args = DeriveDependenciesArgs {
            write: false,
            staged: false,
        };
        let mut reached = Vec::new();
        let result = compute_between(&args, tmp.path(), &mut |spec| {
            reached.push(spec.to_string());
        })
        .unwrap();
        assert_eq!(result.refused, Vec::<String>::new());
        assert_eq!(result.updated.len(), 2, "both drifted specs are reported");
        assert!(reached.is_empty(), "the write path ran: {reached:?}");
        assert_eq!(
            (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap()),
            before
        );
    }

    /// A malformed `[artifacts] read-size-bytes` halts a writing call before
    /// it rewrites any spec, as it halts `prune-tasks` and `rewrite-spec-links`
    /// (`DERIVE_DEPENDENCIES`; spec 080).
    #[test]
    fn a_malformed_read_size_halts_a_writing_call_before_any_write() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let a = tmp.path().join("specs/001-a/spec.md");
        let b = tmp.path().join("specs/002-b/spec.md");
        git_fixture::write(&a, &spec("dependencies: []", "nothing"));
        git_fixture::write(&b, &spec("dependencies: []", "[a](../001-a/spec.md)"));
        git_fixture::commit_all(&repository, "feat: specs");
        git_fixture::write(
            &tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 0\n",
        );
        let before = std::fs::read_to_string(&b).unwrap();
        let err = super::run(
            &DeriveDependenciesArgs {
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
        assert_eq!(std::fs::read_to_string(&b).unwrap(), before);
    }

    /// A project in a subdirectory of its repository, with two tracked specs
    /// and an untracked draft. The project root is not a repository to open,
    /// and the index names every path from the work tree, so every listing
    /// took its no-repository path: `--write` rewrote the draft, nothing was
    /// reported untracked, and `--staged` rewrote nothing (spec 059).
    #[test]
    fn a_subdirectory_project_derives_from_its_index() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let (repository, project) = git_fixture::subdirectory_project(tmp.path());
        let a = project.join("specs/001-a/spec.md");
        let c = project.join("specs/003-c/spec.md");
        git_fixture::write(&a, &spec("dependencies: []", "nothing"));
        git_fixture::write(&c, &spec("dependencies: []", "nothing"));
        git_fixture::commit_all(&repository, "feat: specs");
        let draft_path = project.join("specs/002-draft/spec.md");
        let draft = spec("dependencies: [999-wrong]", "[a](../001-a/spec.md)");
        git_fixture::write(&draft_path, &draft);

        let write = DeriveDependenciesArgs {
            write: true,
            staged: false,
        };
        let result = run(&write, &project).unwrap();
        assert_eq!(std::fs::read_to_string(&draft_path).unwrap(), draft);
        assert_eq!(result.examined, 2);
        assert_eq!(result.untracked_skipped, vec!["specs/002-draft/spec.md"]);

        // Both tracked specs drift; only the first is staged.
        git_fixture::write(&a, &spec("dependencies: []", "[c](../003-c/spec.md)"));
        git_fixture::write(&c, &spec("dependencies: []", "[a](../001-a/spec.md)"));
        let mut index = repository.index().unwrap();
        index
            .add_path(Path::new("proj/specs/001-a/spec.md"))
            .unwrap();
        index.write().unwrap();
        let staged = DeriveDependenciesArgs {
            write: true,
            staged: true,
        };
        let result = run(&staged, &project).unwrap();
        assert_eq!(result.updated, vec!["specs/001-a/spec.md"]);
        assert_eq!(result.unwritten, vec!["specs/003-c/spec.md"]);
        assert!(
            std::fs::read_to_string(&a)
                .unwrap()
                .contains("dependencies: [003-c]")
        );
        assert!(
            std::fs::read_to_string(&c)
                .unwrap()
                .contains("dependencies: []")
        );
    }

    #[test]
    fn harvests_relative_and_rooted_links_sorted_and_deduped() {
        let root = "specs";
        let content = spec(
            "dependencies: []",
            "See [b](../002-b/spec.md), [a](specs/001-a/spec.md), and [b again](../002-b/plan.md).",
        );
        let deps: Vec<String> = harvest(&content, root).into_iter().collect();
        assert_eq!(deps, vec!["001-a", "002-b"]);
    }

    #[test]
    fn harvests_branch_scoped_and_four_digit_siblings() {
        // Both forms `parse_feature_dir` accepts must produce an edge. The
        // predicate here used to demand *exactly* three digits, so a link to
        // either derived no dependency at all — silently, since an absent
        // edge looks the same as a spec that cites nobody.
        let root = "specs";
        let content = spec(
            "dependencies: []",
            "See [staged](../1234.1-staged/spec.md) and [big](../1000-thousandth/spec.md).",
        );
        let deps: Vec<String> = harvest(&content, root).into_iter().collect();
        assert_eq!(deps, vec!["1000-thousandth", "1234.1-staged"]);
    }

    /// A sequential directory whose slug holds a `.` is a sibling when a `/`
    /// follows its name, while a spec-root file whose name opens with three
    /// digits, which no `/` follows, is none (spec 051 task 40).
    #[test]
    fn a_dotted_sequential_directory_is_an_edge_and_a_spec_root_file_none() {
        let root = "specs";
        let content = spec(
            "dependencies: []",
            "See [node](../042-support-node-1.5/spec.md), [notes](../001-notes.md), \
             and [rooted](specs/003-log.txt).",
        );
        let deps: Vec<String> = harvest(&content, root).into_iter().collect();
        assert_eq!(deps, vec!["042-support-node-1.5"]);
    }

    #[test]
    fn a_non_feature_directory_still_yields_no_edge() {
        // Widening the grammar must not turn every relative link into a
        // dependency: `harvest` writes this set straight into the
        // frontmatter with no downstream validation, so the guard is the
        // only thing standing between a doc link and a false edge.
        let root = "specs";
        let content = spec(
            "dependencies: []",
            "See [docs](../docs/guide.md), [bare](../notes/a.md), and [nodigits](../abc-def/spec.md).",
        );
        assert!(harvest(&content, root).is_empty());
    }

    #[test]
    fn a_crafted_link_target_cannot_splice_the_frontmatter_line() {
        // `harvest`'s output is written verbatim into a YAML flow sequence,
        // and its input is a link target copied out of a document body. The
        // shared grammar recognizes the *form* but deliberately leaves a
        // sequential slug's charset open, because it exists to match
        // directories already on disk. Delegating the form alone rendered
        // `dependencies: [001-x], status: done, [y]` — a second key spliced
        // onto the line. Proven by probe before this guard existed.
        //
        // The candidate ends at the `]`, so the crafted target contributes an
        // ordinary (if spurious) slug and nothing else — which is exactly what
        // the predecessor predicate did. What must never survive is a value
        // carrying a character that means something in the rendered list.
        let root = "specs";
        let content = spec(
            "dependencies: []",
            "[x](../001-evil], status: done, [y/spec.md) and [z](../001-ok-slug/spec.md).",
        );
        let deps: Vec<String> = harvest(&content, root).into_iter().collect();
        assert_eq!(deps, vec!["001-evil", "001-ok-slug"]);
        assert!(
            deps.iter().all(|d| !d.contains([']', '[', ',', ':', ' '])),
            "a harvested slug must be safe in a YAML flow sequence: {deps:?}"
        );
    }

    #[test]
    fn a_directory_only_link_still_harvests() {
        // `](../002-b)` names a sibling spec without naming a file in it. The
        // predecessor predicate scanned while the bytes were `[a-z0-9-]` and
        // stopped, so the `)` ended the candidate; terminating on `/` alone
        // left it attached and silently dropped the edge. This corpus holds no
        // such link, so nothing here would have noticed.
        let root = "specs";
        let content = spec("dependencies: []", "See [b](../002-b) for the contract.");
        let deps: Vec<String> = harvest(&content, root).into_iter().collect();
        assert_eq!(deps, vec!["002-b"]);
    }

    #[test]
    fn honors_a_non_default_specs_root() {
        let root = "governance";
        let content = spec("dependencies: []", "[a](governance/001-a/spec.md)");
        let deps: Vec<String> = harvest(&content, root).into_iter().collect();
        assert_eq!(deps, vec!["001-a"]);
        // The default root must not match under an override.
        let content = spec("dependencies: []", "[a](specs/001-a/spec.md)");
        assert!(harvest(&content, root).is_empty());
    }

    #[test]
    fn self_links_are_recorded_not_stripped() {
        let root = "specs";
        let content = spec("dependencies: []", "[self](../001-a/spec.md)");
        let deps: Vec<String> = harvest(&content, root).into_iter().collect();
        assert_eq!(deps, vec!["001-a"]);
    }

    #[test]
    fn empty_harvest_renders_an_empty_list_not_an_absent_key() {
        let content = spec("dependencies: [001-a]", "no links here");
        let out = splice_dependencies(&content, &BTreeSet::new());
        assert!(out.contains("dependencies: []"));
    }

    #[test]
    fn splice_replaces_the_block_form_including_continuations() {
        let content =
            "---\nstatus: done\ndependencies:\n  - 000-stale\n  - 001-also\nnext: 3\n---\nbody\n";
        let deps: BTreeSet<String> = ["002-new".to_string()].into_iter().collect();
        let out = splice_dependencies(content, &deps);
        assert!(out.contains("dependencies: [002-new]"));
        assert!(!out.contains("000-stale"), "orphaned continuation survived");
        assert!(!out.contains("001-also"));
        assert!(out.contains("next: 3"), "following key was consumed");
    }

    /// The indentless block sequence, `PyYAML`'s and Psych's default: the
    /// entries sit at the key's own column, so an indent-only skip left them
    /// behind the new value as invalid YAML.
    #[test]
    fn splice_replaces_a_column_zero_block_sequence() {
        let content =
            "---\nstatus: draft\ndependencies:\n- 009-old\n-\n  010-older\nnext: 3\n---\n\nbody\n";
        let deps: BTreeSet<String> = ["002-b".to_string()].into_iter().collect();
        assert_eq!(
            splice_dependencies(content, &deps),
            "---\nstatus: draft\ndependencies: [002-b]\nnext: 3\n---\n\nbody\n"
        );
    }

    /// Blank lines inside the list belong to it, in the indented and the
    /// column-zero form alike, and so does a column-zero comment between two
    /// entries: an end at the first such line left the entries below it
    /// behind the new value. The blank line before the next key is not part
    /// of the list and stays.
    #[test]
    fn splice_replaces_a_block_sequence_with_blank_lines_inside() {
        let deps: BTreeSet<String> = ["002-b".to_string()].into_iter().collect();
        for items in [
            "\n  - 009-old\n\n  - 010-older\n",
            "\n- 009-old\n\n\n- 010-older\n",
            "- 009-old\n# goes with the list\n- 010-older\n",
        ] {
            let content =
                format!("---\nstatus: draft\ndependencies:\n{items}\nnext: 3\n---\n\nbody\n");
            assert_eq!(
                splice_dependencies(&content, &deps),
                "---\nstatus: draft\ndependencies: [002-b]\n\nnext: 3\n---\n\nbody\n",
                "{items:?}"
            );
        }
    }

    /// A tracked repository at `root` holding `specs` (slug, body) pairs.
    fn tracked_repo(root: &Path, specs: &[(&str, &str)]) -> git2::Repository {
        use crate::primitives::git_fixture;
        let repository = git2::Repository::init(root).unwrap();
        for (slug, body) in specs {
            git_fixture::write(&root.join(format!("specs/{slug}/spec.md")), body);
        }
        git_fixture::commit_all(&repository, "feat: specs");
        repository
    }

    /// The reproduction, end to end: a column-zero list is rewritten, written,
    /// and reported updated, and what lands on disk parses.
    #[test]
    fn a_column_zero_dependency_list_is_rewritten_on_disk() {
        let tmp = tempfile::tempdir().unwrap();
        tracked_repo(
            tmp.path(),
            &[
                (
                    "001-a",
                    "---\nstatus: draft\ndependencies:\n- 009-old\n---\n\n# A\n\nSee [b](../002-b/spec.md).\n",
                ),
                (
                    "002-b",
                    "---\nstatus: draft\ndependencies: []\n---\n\n# B\n",
                ),
                (
                    "009-old",
                    "---\nstatus: draft\ndependencies: []\n---\n\n# Old\n",
                ),
            ],
        );
        let args = DeriveDependenciesArgs {
            write: true,
            staged: false,
        };
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.updated, vec!["specs/001-a/spec.md"]);
        assert_eq!(result.unparseable, [] as [String; 0]);
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("specs/001-a/spec.md")).unwrap(),
            "---\nstatus: draft\ndependencies: [002-b]\n---\n\n# A\n\nSee [b](../002-b/spec.md).\n"
        );
    }

    /// A multi-line flow value closing at column zero is valid YAML, and the
    /// splice skips through its balancing bracket, so the stale list is
    /// replaced whole instead of leaving the `]` behind.
    #[test]
    fn a_flow_list_closing_at_column_zero_is_rewritten() {
        let tmp = tempfile::tempdir().unwrap();
        let original = "---\nstatus: draft\ndependencies: [\n  009-old\n]\nnext-criterion: 1\n---\n\n# A\n\nSee [b](../002-b/spec.md).\n";
        assert!(frontmatter_parses(original), "the fixture starts as YAML");
        tracked_repo(
            tmp.path(),
            &[
                ("001-a", original),
                (
                    "002-b",
                    "---\nstatus: draft\ndependencies: []\n---\n\n# B\n",
                ),
            ],
        );
        let result = run(
            &DeriveDependenciesArgs {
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
            std::fs::read_to_string(tmp.path().join("specs/001-a/spec.md")).unwrap(),
            "---\nstatus: draft\ndependencies: [002-b]\nnext-criterion: 1\n---\n\n# A\n\nSee [b](../002-b/spec.md).\n"
        );
    }

    /// A rewrite that would still leave a block that does not parse — here the
    /// block was invalid before it, in another key — is `unwritable`, not
    /// `unparseable`, and is never written, on a dry run and a write alike.
    /// Its body still feeds the cycle check.
    #[test]
    fn a_splice_that_would_not_parse_is_unwritable_and_never_written() {
        let tmp = tempfile::tempdir().unwrap();
        let original = "---\nstatus: draft\ntitle: [oops\ndependencies: []\n---\n\n# A\n\nSee [b](../002-b/spec.md).\n";
        assert!(!frontmatter_parses(original), "the fixture starts invalid");
        tracked_repo(
            tmp.path(),
            &[
                ("001-a", original),
                (
                    "002-b",
                    "---\nstatus: draft\ndependencies: [001-a]\n---\n\n[a](../001-a/spec.md)\n",
                ),
            ],
        );
        for write in [false, true] {
            let result = run(
                &DeriveDependenciesArgs {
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
            assert_eq!(result.examined, 2, "write {write}");
            assert_eq!(
                result.cycles,
                vec![vec!["001-a".to_string(), "002-b".to_string()]]
            );
            assert_eq!(
                std::fs::read_to_string(tmp.path().join("specs/001-a/spec.md")).unwrap(),
                original,
                "write {write}"
            );
            let bounded = bound(tmp.path(), result).unwrap();
            assert_eq!(bounded.unwritable_count, 1, "write {write}");
            assert_eq!(
                bounded.unwritable,
                Some(vec!["specs/001-a/spec.md".to_string()]),
                "write {write}"
            );
        }
    }

    /// A spec outside the pending commit whose rewrite would not parse is
    /// still `unwritable` under `staged`, never `unwritten`: the guard runs
    /// before the staged filter, so the shipped hook's `--staged` run stops a
    /// commit over it, as its cycle check does (task 14's fourth item, owner,
    /// 2026-11-11).
    #[test]
    fn an_unstaged_unwritable_spec_is_named_under_staged() {
        let tmp = tempfile::tempdir().unwrap();
        let repository = tracked_repo(
            tmp.path(),
            &[
                (
                    "001-a",
                    "---\nstatus: draft\ntitle: [oops\ndependencies: []\n---\n\n# A\n\nSee [b](../002-b/spec.md).\n",
                ),
                (
                    "002-b",
                    "---\nstatus: draft\ndependencies: []\n---\n\n# B\n",
                ),
            ],
        );
        std::fs::write(
            tmp.path().join("specs/002-b/spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# B\n\nSee [a](../001-a/spec.md).\n",
        )
        .unwrap();
        let mut index = repository.index().unwrap();
        index.add_path(Path::new("specs/002-b/spec.md")).unwrap();
        index.write().unwrap();
        for write in [false, true] {
            let result = run(
                &DeriveDependenciesArgs {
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

    /// Past the read size `unwritable` goes to the list file with the other
    /// lists and only its count stays inline, since it grows with the corpus
    /// (067 task 25; spec 080's `BE-PAYLOAD-001` bound).
    #[test]
    fn past_the_read_size_unwritable_moves_to_the_list_file() {
        let tmp = tempfile::tempdir().unwrap();
        tracked_repo(
            tmp.path(),
            &[
                (
                    "001-a",
                    "---\nstatus: draft\ntitle: [oops\ndependencies: []\n---\n\n# A\n\nSee [b](../002-b/spec.md).\n",
                ),
                (
                    "002-b",
                    "---\nstatus: draft\ndependencies: []\n---\n\n# B\n",
                ),
            ],
        );
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 1\n",
        )
        .unwrap();
        let result = super::run(
            &DeriveDependenciesArgs {
                write: false,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.form, ListsForm::File);
        assert_eq!(result.unwritable, None, "`unwritable` stayed inline");
        assert_eq!(result.unwritable_count, 1);
        let file = result.lists_file.clone().expect("a lists-file path");
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(file)).unwrap()).unwrap();
        assert_eq!(
            lists["unwritable"],
            serde_json::json!(["specs/001-a/spec.md"])
        );
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "derive-dependencies",
            &serde_json::to_value(&result).unwrap(),
            &lists,
        );
    }

    /// An untracked spec whose path is not UTF-8 is named lossily in
    /// `untracked-skipped`, never dropped, so an empty `updated` beside it is
    /// not read as in sync (022 task 78). Compiled where the filesystem
    /// accepts such a name, since APFS refuses one.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_untracked_spec_path_that_is_not_utf8_is_skipped_not_dropped() {
        let tmp = tempfile::tempdir().unwrap();
        tracked_repo(
            tmp.path(),
            &[(
                "001-a",
                "---\nstatus: draft\ndependencies: []\n---\n\n# A\n",
            )],
        );
        crate::primitives::git_fixture::write_bytes_path(
            tmp.path(),
            b"specs/002-caf\xe9/spec.md",
            "---\nstatus: draft\ndependencies: []\n---\n\n# B\n",
        );
        let result = run(
            &DeriveDependenciesArgs {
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

    /// A tracked spec whose path is not UTF-8 is never opened: it is named
    /// lossily in `unparseable`, never as `absent`, which its lossy name
    /// would read as, and never counted in `examined` (022 task 77).
    #[test]
    fn a_tracked_spec_path_that_is_not_utf8_is_unparseable_not_dropped() {
        let tmp = tempfile::tempdir().unwrap();
        tracked_repo(
            tmp.path(),
            &[(
                "001-a",
                "---\nstatus: draft\ndependencies: []\n---\n\n# A\n",
            )],
        );
        let repository = git2::Repository::open(tmp.path()).unwrap();
        crate::primitives::git_fixture::track_bytes(&repository, b"specs/002-caf\xe9/spec.md");
        let result = run(
            &DeriveDependenciesArgs {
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
        let tmp = tempfile::tempdir().unwrap();
        tracked_repo(
            tmp.path(),
            &[(
                "001-a",
                "---\nstatus: draft\ndependencies: []\n\n# A\n\n[b](../002-b/spec.md)\n",
            )],
        );
        let result = run(
            &DeriveDependenciesArgs {
                write: true,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.unparseable, vec!["specs/001-a/spec.md"]);
        assert_eq!(result.unwritable, [] as [String; 0]);
    }

    /// A spec tracked in the index but deleted from the work tree cannot be
    /// read, so it is named in `absent` and not counted in `examined`, which
    /// would assert a subject the run never inspected (`QUAL-CLAIM-001`). The
    /// unit twin of `derive-references`' integration test of the same name.
    #[test]
    fn a_tracked_but_absent_spec_is_named_not_counted() {
        let tmp = tempfile::tempdir().unwrap();
        tracked_repo(
            tmp.path(),
            &[
                (
                    "001-a",
                    "---\nstatus: done\ndependencies: []\n---\n\nnothing\n",
                ),
                (
                    "002-b",
                    "---\nstatus: done\ndependencies: []\n---\n\nnothing\n",
                ),
            ],
        );
        // Deleted without staging the deletion: the index still lists it.
        std::fs::remove_file(tmp.path().join("specs/002-b/spec.md")).unwrap();
        let result = run(
            &DeriveDependenciesArgs {
                write: false,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.absent, vec!["specs/002-b/spec.md"]);
        assert_eq!(result.examined, 1);
        assert!(!result.drift);
    }

    #[test]
    fn splice_leaves_a_spec_without_the_key_untouched() {
        let content = "---\nstatus: done\n---\nbody\n";
        let deps: BTreeSet<String> = ["001-a".to_string()].into_iter().collect();
        assert_eq!(splice_dependencies(content, &deps), content);
    }

    #[test]
    fn splice_only_touches_frontmatter() {
        // A body line starting with `dependencies:` must not be rewritten.
        let content = "---\nstatus: done\ndependencies: []\n---\ndependencies: not frontmatter\n";
        let deps: BTreeSet<String> = ["001-a".to_string()].into_iter().collect();
        let out = splice_dependencies(content, &deps);
        assert!(out.contains("dependencies: [001-a]"));
        assert!(out.contains("dependencies: not frontmatter"));
    }

    #[test]
    fn an_indented_fence_inside_a_block_scalar_is_not_a_delimiter() {
        // Regression: a trimmed comparison treats the indented `---` inside a
        // YAML block scalar as the closing fence, ending the frontmatter early
        // so a `dependencies:` key *below* it is silently never rewritten.
        // Column-zero anchoring is what makes this content rather than syntax.
        let content = "---\nstatus: done\ndescription: |\n  a block containing\n  ---\n  more text\ndependencies: []\nnext-criterion: 3\n---\n\nbody\n";
        let deps: BTreeSet<String> = ["001-a".to_string()].into_iter().collect();
        let out = splice_dependencies(content, &deps);
        assert!(
            out.contains("dependencies: [001-a]"),
            "key below an indented fence was not rewritten:\n{out}"
        );
        assert!(
            out.contains("  ---"),
            "block-scalar content was altered:\n{out}"
        );
    }

    #[test]
    fn a_fence_with_trailing_whitespace_still_closes_the_block() {
        // The mirror case: `---   ` IS a delimiter, so a trim-start-only
        // comparison wrongly treats the frontmatter as unterminated.
        let content =
            "---\nstatus: done\ndependencies: []\n---   \n\ndependencies: not frontmatter\n";
        let deps: BTreeSet<String> = ["001-a".to_string()].into_iter().collect();
        let out = splice_dependencies(content, &deps);
        assert!(out.contains("dependencies: [001-a]"), "{out}");
        assert!(
            out.contains("dependencies: not frontmatter"),
            "body line was rewritten as frontmatter:\n{out}"
        );
    }

    #[test]
    fn splice_is_idempotent() {
        let content = spec("dependencies: [001-a]", "[a](../001-a/spec.md)");
        let deps: BTreeSet<String> = ["001-a".to_string()].into_iter().collect();
        let once = splice_dependencies(&content, &deps);
        assert_eq!(once, content, "in-sync spec should not be rewritten");
        assert_eq!(splice_dependencies(&once, &deps), once);
    }

    #[test]
    fn splice_preserves_crlf_line_endings() {
        let content = "---\r\nstatus: done\r\ndependencies: []\r\n---\r\nbody\r\n";
        let deps: BTreeSet<String> = ["001-a".to_string()].into_iter().collect();
        let out = splice_dependencies(content, &deps);
        assert!(out.contains("dependencies: [001-a]\r\n"));
        assert!(!out.contains("dependencies: [001-a]\n\n"));
    }

    #[test]
    fn detects_a_two_node_cycle() {
        let graph: BTreeMap<String, Vec<String>> = [
            ("001-a".to_string(), vec!["002-b".to_string()]),
            ("002-b".to_string(), vec!["001-a".to_string()]),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            find_cycles(&graph),
            vec![vec!["001-a".to_string(), "002-b".to_string()]]
        );
    }

    #[test]
    fn detects_a_self_loop() {
        let graph: BTreeMap<String, Vec<String>> =
            [("001-a".to_string(), vec!["001-a".to_string()])]
                .into_iter()
                .collect();
        assert_eq!(find_cycles(&graph), vec![vec!["001-a".to_string()]]);
    }

    /// 017 scenario detect-dependency-cycles, case (c): an acyclic subgraph
    /// beside a cycle contributes nothing to the report.
    #[test]
    fn a_cycle_beside_an_acyclic_subgraph_reports_only_the_cycle() {
        let graph: BTreeMap<String, Vec<String>> = [
            ("001-a".to_string(), vec!["002-b".to_string()]),
            ("002-b".to_string(), vec!["001-a".to_string()]),
            ("003-c".to_string(), vec!["004-d".to_string()]),
            ("004-d".to_string(), vec!["001-a".to_string()]),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            find_cycles(&graph),
            vec![vec!["001-a".to_string(), "002-b".to_string()]]
        );
    }

    #[test]
    fn an_acyclic_graph_reports_nothing() {
        let graph: BTreeMap<String, Vec<String>> = [
            ("001-a".to_string(), vec!["002-b".to_string()]),
            ("002-b".to_string(), vec!["003-c".to_string()]),
            ("003-c".to_string(), vec![]),
        ]
        .into_iter()
        .collect();
        assert_eq!(find_cycles(&graph), [] as [Vec<String>; 0]);
    }

    #[test]
    fn edges_to_absent_specs_are_ignored_by_the_cycle_check() {
        // A link to a spec that does not exist is a broken-link concern, not
        // a cycle; it must not panic the index lookup either.
        let graph: BTreeMap<String, Vec<String>> =
            [("001-a".to_string(), vec!["999-missing".to_string()])]
                .into_iter()
                .collect();
        assert_eq!(find_cycles(&graph), [] as [Vec<String>; 0]);
    }

    #[test]
    fn cycle_output_is_deterministic_across_equivalent_graphs() {
        let graph: BTreeMap<String, Vec<String>> = [
            ("003-c".to_string(), vec!["001-a".to_string()]),
            ("001-a".to_string(), vec!["002-b".to_string()]),
            ("002-b".to_string(), vec!["003-c".to_string()]),
        ]
        .into_iter()
        .collect();
        let first = find_cycles(&graph);
        assert_eq!(
            first,
            vec![vec![
                "001-a".to_string(),
                "002-b".to_string(),
                "003-c".to_string()
            ]]
        );
        assert_eq!(find_cycles(&graph), first);
    }

    #[test]
    fn a_deep_chain_does_not_overflow_the_stack() {
        // The iterative walk exists for this; a recursive one blows up here.
        let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for i in 0..5000 {
            let node = format!("{i:05}-n");
            let next = format!("{:05}-n", i + 1);
            graph.insert(node, vec![next]);
        }
        graph.insert("05000-n".to_string(), vec![]);
        assert_eq!(find_cycles(&graph), [] as [Vec<String>; 0]);
    }

    /// A tracked spec that is a link leaving the project is never read, and
    /// `--write` never replaces it with a regular file holding the outside
    /// content (`BE-INPUT-004`). It is named `unparseable`, so it does not
    /// read as examined or in sync: the file beyond it would drift, so only
    /// the screen keeps it out of `updated`.
    #[cfg(unix)]
    #[test]
    fn a_tracked_spec_that_leaves_the_project_is_named_and_never_rewritten() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        let repository = git2::Repository::init(&project).unwrap();
        git_fixture::write(
            &project.join("specs/001-a/spec.md"),
            &spec("dependencies: []", "nothing"),
        );
        let outside = tmp.path().join("outside.md");
        let content = spec("dependencies: []", "[a](../001-a/spec.md)");
        std::fs::write(&outside, &content).unwrap();
        std::fs::create_dir_all(project.join("specs/002-b")).unwrap();
        let link = project.join("specs/002-b/spec.md");
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        git_fixture::commit_all(&repository, "feat: specs");

        let result = run(
            &DeriveDependenciesArgs {
                write: true,
                staged: false,
            },
            &project,
        )
        .unwrap();
        assert_eq!(result.unparseable, vec!["specs/002-b/spec.md"]);
        assert_eq!(result.examined, 1, "only the contained spec was read");
        assert!(result.updated.is_empty(), "{:?}", result.updated);
        assert!(!result.drift);
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink(),
            "the link was replaced"
        );
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), content);
    }

    /// A spec that links siblings and carries no `dependencies:` key is not
    /// in sync: its index cannot be written here, so it is `unwritable`, never
    /// absent from every list while `drift` stays false (`QUAL-CLAIM-001`).
    #[test]
    fn a_spec_with_sibling_links_and_no_key_is_unwritable() {
        use crate::primitives::git_fixture;
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        git_fixture::write(
            &tmp.path().join("specs/001-a/spec.md"),
            &spec("dependencies: []", "nothing"),
        );
        let keyless = "---\nstatus: done\n---\n\n[a](../001-a/spec.md)\n";
        git_fixture::write(&tmp.path().join("specs/002-b/spec.md"), keyless);
        // No links and no key: nothing to derive, nothing unwritable.
        git_fixture::write(
            &tmp.path().join("specs/003-c/spec.md"),
            "---\nstatus: done\n---\n\nnothing\n",
        );
        git_fixture::commit_all(&repository, "feat: specs");

        let result = run(
            &DeriveDependenciesArgs {
                write: true,
                staged: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.unwritable, vec!["specs/002-b/spec.md"]);
        assert!(!result.drift);
        assert_eq!(result.examined, 3);
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("specs/002-b/spec.md")).unwrap(),
            keyless,
            "the spec is left as written"
        );
    }
}

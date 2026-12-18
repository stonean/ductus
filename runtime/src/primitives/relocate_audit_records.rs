//! `relocate-audit-records` — move a spec's `review:` and `analyze:` blocks
//! into the artifacts that own them.
//!
//! The sweep behind spec 057's migration. Each block is rewritten as top-level
//! frontmatter on `review.md` / `analysis.md`, and removed from `spec.md`.
//!
//! ## Why a primitive rather than a script
//!
//! A corpus holds one spec per feature, each with two blocks to move, and
//! adopters have their own. `framework/migrations/criterion-label-backfill.md`
//! settled the same question for the same reason: its sweep runs through the primitive "never by
//! hand — 700 criteria across 49 specs in this repository's own backfill, where
//! a hand edit is a silent renumbering waiting to happen." A shell script
//! would also have to parse frontmatter, which [§runtime-boundary] principle 3
//! rules out on its own.
//!
//! ## What it will not do
//!
//! **Invent a record.** A spec carrying no block gets no artifact. Writing one
//! whose every field is null would assert that a run happened, which is the
//! objection 047 raised against backfilling and the reason an absent artifact
//! is meaningful at all.
//!
//! **Touch body prose.** The edit is confined to the frontmatter block, so it
//! leaves no unchecked box and no unticked criterion, and under §spec-lifecycle
//! a `done` spec stays `done`. The body is compared before and after, and a run
//! that finds itself having changed it halts — the same stopping condition
//! `criterion-label-backfill` states for its own sweep.
//!
//! **Silently pick a winner when both sides carry a value.** Every spec in a
//! pre-migration corpus already has a `review.md`, so "the artifact exists"
//! is the *normal* case for the review half, not a conflict to refuse — the
//! block is merged into the artifact's frontmatter instead. A key is compared
//! and carried with its whole value, indented lines included. The spec block
//! wins on a disagreement, because it is the copy every gate actually read,
//! and each disagreeing key is **reported**: 031 and 041 are exactly why a
//! migration must not resolve that difference quietly.
//!
//! `analysis.md` almost never exists before this, so its half is nearly always a
//! plain write; one that exists is merged the same way, by the same `render_artifact`.
//!
//! [§runtime-boundary]: https://github.com/stonean/ductus/blob/main/framework/constitution.md#runtime-boundary

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::primitives::{
    ANALYSIS_RECORD_FILE, PrimitiveError, REVIEW_RECORD_FILE, ReadSnapshot, Result,
    split_frontmatter,
};
use crate::schema::paths;
use crate::schema::primitives::{RelocateAuditRecordsArgs, RelocateAuditRecordsResult};

/// Execute the `relocate-audit-records` primitive against the given repo root.
///
/// Each file it replaces is read through a [`ReadSnapshot`] and written only
/// when it is unchanged since (`BE-TXN-002`): the artifacts first, `spec.md`
/// last, so a refusal never drops a block that has not yet landed in its
/// artifact. The compare-and-set lock and its bounds are spec 022's plan,
/// §Compare before persist.
///
/// # Errors
///
/// - [`PrimitiveError::InvalidPath`] when `feature` carries a parent-directory
///   component, or when the feature directory, or a link inside it, resolves
///   outside the project.
/// - [`PrimitiveError::FeatureNotFound`] when the feature directory is missing.
/// - [`PrimitiveError::Io`] when a file cannot be read or written.
/// - [`PrimitiveError::MissingFrontmatter`] when `spec.md` has no `---` fences,
///   and [`PrimitiveError::UnclosedFrontmatter`] when its block never closes.
/// - [`PrimitiveError::ChangedSinceRead`] when the first file to be written
///   changed since it was read: nothing was written.
/// - [`PrimitiveError::RelocationIncomplete`] when a later file changed since
///   it was read, after earlier ones were written: the error names the files
///   written, the one refused and the disagreements found for the files
///   written, and `spec.md` still carries the blocks, so a re-run finishes the
///   relocation.
pub fn run(args: &RelocateAuditRecordsArgs, repo: &Path) -> Result<RelocateAuditRecordsResult> {
    match plan(args, repo)? {
        Plan::Converged(result) => Ok(result),
        Plan::Pending(relocation) => relocation.write(),
    }
}

/// What a read of the spec found.
enum Plan {
    /// No block to move.
    Converged(RelocateAuditRecordsResult),
    /// Every file's new content, computed and not yet written.
    Pending(Box<Relocation>),
}

/// One artifact to write: its snapshot, project-relative path, new content and
/// the keys on which its existing copy disagreed with the spec block.
struct ArtifactWrite {
    snapshot: ReadSnapshot,
    rel: String,
    rendered: String,
    disagreements: Vec<String>,
}

/// A relocation read and computed, holding the snapshot each of its files
/// is compared against when written.
struct Relocation {
    spec_rel: String,
    spec_snapshot: ReadSnapshot,
    artifacts: Vec<ArtifactWrite>,
    rewritten: String,
}

/// Read the spec and each artifact its blocks move to, and compute every
/// file's new content without writing any. Each snapshot is taken before its
/// file's first read.
fn plan(args: &RelocateAuditRecordsArgs, repo: &Path) -> Result<Plan> {
    let root = paths::Paths::load(repo)?.specs_root;
    super::validate_feature_argument(repo, &root, &args.feature)?;
    let feature_dir = repo.join(&root).join(&args.feature);
    if !feature_dir.is_dir() {
        return Err(PrimitiveError::FeatureNotFound {
            root,
            feature: args.feature.clone(),
        });
    }

    let spec_rel = format!("{root}/{}/spec.md", args.feature);
    let spec_path = repo.join(&spec_rel);
    let spec_snapshot = ReadSnapshot::read(repo, &spec_rel)?;
    let content = spec_snapshot
        .text()?
        .ok_or_else(|| PrimitiveError::Io {
            path: spec_path.clone(),
            source: std::io::ErrorKind::NotFound.into(),
        })?
        .to_string();
    let (fm_text, body) = split_frontmatter(&content, &spec_path)?;

    let (kept, blocks) = split_record_blocks(fm_text);
    if blocks.is_empty() {
        // Converged. Reported as a domain outcome rather than an error, so a
        // re-run over a partially migrated corpus completes the remainder
        // instead of halting on the specs it already finished.
        return Ok(Plan::Converged(RelocateAuditRecordsResult {
            spec_path: super::rel_path(&spec_path, repo),
            relocated: vec![],
            disagreements: vec![],
            changed: false,
        }));
    }

    let mut artifacts = Vec::new();
    for (key, lines) in &blocks {
        let (file, heading) = artifact_for(key);
        let rel = format!("{root}/{}/{file}", args.feature);
        let snapshot = ReadSnapshot::read(repo, &rel)?;
        let mut disagreements = Vec::new();
        let rendered = render_artifact(
            snapshot.text()?,
            &rel,
            &args.feature,
            heading,
            file,
            lines,
            &mut disagreements,
        )?;
        artifacts.push(ArtifactWrite {
            snapshot,
            rel,
            rendered,
            disagreements,
        });
    }

    let rewritten = crate::primitives::with_line_ending(
        &format!("---\n{}\n---\n{body}", kept.trim_end_matches('\n')),
        crate::primitives::line_ending_of(&content),
    );

    // The body must survive byte-identical. A relocation that rewrote prose
    // could untick a criterion, and a `done` spec holding an unticked criterion
    // owes a back-edge this call does not take.
    let (_, new_body) = split_frontmatter(&rewritten, &spec_path)?;
    if new_body != body {
        return Err(PrimitiveError::Io {
            path: spec_path.clone(),
            source: std::io::Error::other(
                "relocation would have changed the spec body; refusing to write",
            ),
        });
    }

    Ok(Plan::Pending(Box::new(Relocation {
        spec_rel,
        spec_snapshot,
        artifacts,
        rewritten,
    })))
}

impl Relocation {
    /// Write the artifacts, then `spec.md`, each only when unchanged since it
    /// was read. A refusal before anything is written is the plain
    /// [`PrimitiveError::ChangedSinceRead`]; one after is
    /// [`PrimitiveError::RelocationIncomplete`], since a half-done relocation
    /// must not read as a refused one, and it carries the disagreements found
    /// for the files already written: a re-run merges again, finds the two
    /// copies equal and reports none. `spec.md` goes last so no block leaves
    /// it before its artifact holds it.
    fn write(self) -> Result<RelocateAuditRecordsResult> {
        let mut written: Vec<PathBuf> = Vec::new();
        let mut disagreements: Vec<String> = Vec::new();
        for artifact in self.artifacts {
            match artifact.snapshot.write_if_unchanged(&artifact.rendered) {
                Ok(()) => {
                    written.push(artifact.rel.as_str().into());
                    disagreements.extend(artifact.disagreements);
                }
                Err(PrimitiveError::ChangedSinceRead { path }) if !written.is_empty() => {
                    return Err(PrimitiveError::RelocationIncomplete {
                        written,
                        refused: path,
                        disagreements,
                    });
                }
                Err(err) => return Err(err),
            }
        }
        match self.spec_snapshot.write_if_unchanged(&self.rewritten) {
            Ok(()) => {}
            Err(PrimitiveError::ChangedSinceRead { path }) => {
                return Err(PrimitiveError::RelocationIncomplete {
                    written,
                    refused: path,
                    disagreements,
                });
            }
            Err(err) => return Err(err),
        }
        Ok(RelocateAuditRecordsResult {
            spec_path: self.spec_rel,
            relocated: written
                .iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect(),
            disagreements,
            changed: true,
        })
    }
}

/// The artifact's new content: the block merged into whatever is already
/// there (`existing`, as the caller's snapshot read it), or a fresh file when
/// nothing is.
///
/// Merging is the normal path for `review.md` — every pre-migration spec has
/// one — so this is where the block's keys win over the artifact's, and where
/// each key the two disagreed on is recorded for the caller to surface.
fn render_artifact(
    existing: Option<&str>,
    rel: &str,
    feature: &str,
    heading: &str,
    file: &str,
    lines: &[String],
    disagreements: &mut Vec<String>,
) -> Result<String> {
    let existing = match existing {
        Some(text) => {
            let (fm, body) = split_frontmatter(text, Path::new(rel))?;
            Some((fm.to_string(), body.to_string()))
        }
        None => None,
    };

    let mut out = String::from("---\n");
    if let Some((existing_fm, _)) = &existing {
        let block_values = block_values(lines);
        // Each entry — a key line and the lines of its value — is carried,
        // renamed or dropped as a unit.
        let existing_entries = entries(existing_fm.lines());
        for entry in &existing_entries {
            // A key the block spells differently is the same field, so it is
            // compared and dropped rather than carried forward beside its
            // other spelling. See [`LEGACY_ALIASES`].
            let block_key = legacy_alias(entry.key).unwrap_or(entry.key);
            if let Some(block_value) = block_values.get(block_key) {
                // The block wins, but the difference is named rather than
                // quietly dropped. The disagreement names the key as the
                // artifact spelled it, so an operator can see which side
                // carried what.
                if entry.value().is_some_and(|v| v != *block_value) {
                    disagreements.push(format!("{file}:{}", entry.key));
                }
                continue;
            }
            if let Some(current) = legacy_alias(entry.key) {
                // The artifact already spelling the field the current way
                // holds the one value there is to keep: the legacy spelling
                // is dropped, and named when it differs, so no key is written
                // twice.
                if let Some(kept) = existing_entries.iter().find(|other| other.key == current) {
                    if kept.value() != entry.value() {
                        disagreements.push(format!("{file}:{}", entry.key));
                    }
                    continue;
                }
                // The block carries no value for this field, so the
                // artifact's is the only one there is — renamed rather than
                // emitted under a spelling nothing reads any more.
                let value = entry.line.split_once(':').map_or("", |(_, v)| v.trim());
                if value.is_empty() {
                    let _ = writeln!(out, "{current}:");
                } else {
                    let _ = writeln!(out, "{current}: {value}");
                }
            } else {
                out.push_str(entry.line);
                out.push('\n');
            }
            for child in &entry.children {
                out.push_str(child);
                out.push('\n');
            }
        }
    } else {
        let _ = writeln!(out, "spec: {feature}");
    }
    for line in lines {
        out.push_str(line);
        out.push('\n');
    }
    out.push_str("---\n");

    // The report body is the artifact's own and is carried verbatim: a
    // migration that replaced a real review report with a placeholder would
    // destroy the findings it was moving the record beside.
    if let Some((_, body)) = existing {
        out.push_str(&body);
    } else {
        let _ = writeln!(out, "\n# {heading} — {feature}\n");
        out.push_str("## Summary\n\n");
        out.push_str(
            "Relocated from the spec's frontmatter by the record-relocation \
             migration. The counts above are the recorded run's; this report \
             body begins at the next run.\n",
        );
    }
    Ok(out)
}

/// Artifact keys the spec block spelled differently — one field, two names.
///
/// `review.md` recorded the review's instant as `reviewed-at` while the
/// spec's `review:` block called the same instant `last-run`, which is why
/// the reconciliation check had to key that pair *by meaning rather than by
/// name* to compare the two at all. The merge folds the pair onto `last-run`
/// (spec 057, AC12): carrying both forward would preserve the two-names
/// condition inside the artifact that exists to end it, and a later reader
/// could not tell which spelling was authoritative.
const LEGACY_ALIASES: &[(&str, &str)] = &[("reviewed-at", "last-run")];

/// The current spelling of a retired key name, when it has one.
fn legacy_alias(key: &str) -> Option<&'static str> {
    LEGACY_ALIASES
        .iter()
        .find_map(|(legacy, current)| (key == *legacy).then_some(*current))
}

/// A top-level frontmatter key, or `None` for an indented or blank line.
fn top_level_key(line: &str) -> Option<&str> {
    if line.trim().is_empty() || line.starts_with([' ', '\t']) {
        return None;
    }
    line.split(':').next().map(str::trim)
}

/// A top-level frontmatter key line with the lines that belong to its value.
struct Entry<'a> {
    line: &'a str,
    key: &'a str,
    /// Indented lines, column-zero sequence items and the blank lines between
    /// them, in order.
    children: Vec<&'a str>,
}

impl Entry<'_> {
    /// The key's whole value, for comparison: the text after the first colon,
    /// then each non-blank child trimmed on its own line, so a difference of
    /// indentation alone is no difference. `None` for a line with no colon.
    fn value(&self) -> Option<String> {
        let (_, first) = self.line.split_once(':')?;
        let mut value = first.trim().to_string();
        for child in self
            .children
            .iter()
            .filter(|child| !child.trim().is_empty())
        {
            value.push('\n');
            value.push_str(child.trim());
        }
        Some(value)
    }
}

/// Group frontmatter lines into entries. A line belongs to the key above it
/// when it is indented, or is a column-zero sequence item (`- x`), or is blank
/// and followed, past any further blanks, by such a line. Any other blank line
/// is dropped; an indented line before any key is dropped.
fn entries<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<Entry<'a>> {
    let mut out: Vec<Entry<'a>> = Vec::new();
    let mut blanks: Vec<&'a str> = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            blanks.push(line);
            continue;
        }
        let sequence = line.trim_end() == "-" || line.starts_with("- ");
        let indented = line.starts_with([' ', '\t']);
        match out.last_mut() {
            Some(entry) if indented || sequence => {
                entry.children.append(&mut blanks);
                entry.children.push(line);
            }
            None if indented => blanks.clear(),
            _ => {
                blanks.clear();
                out.push(Entry {
                    line,
                    key: top_level_key(line).unwrap_or(""),
                    children: Vec::new(),
                });
            }
        }
    }
    out
}

/// The block's top-level keys, mapped to their whole values, for merge comparison.
fn block_values(lines: &[String]) -> std::collections::BTreeMap<&str, String> {
    entries(lines.iter().map(String::as_str))
        .into_iter()
        .filter_map(|entry| Some((entry.key, entry.value()?)))
        .collect()
}

/// The artifact and report heading a record key belongs to.
fn artifact_for(key: &str) -> (&'static str, &'static str) {
    if key == "review" {
        (REVIEW_RECORD_FILE, "Review")
    } else {
        (ANALYSIS_RECORD_FILE, "Analysis")
    }
}

/// Split frontmatter into the lines that stay and the record blocks that move.
///
/// Each block's lines are de-indented one level, since they move from nested
/// under `review:` / `analyze:` to top-level in their own file.
fn split_record_blocks(fm_text: &str) -> (String, Vec<(String, Vec<String>)>) {
    let mut kept = String::new();
    let mut blocks: Vec<(String, Vec<String>)> = Vec::new();
    let mut current: Option<String> = None;
    // Blank lines seen since the last other line: inside the block when an
    // indented line follows, otherwise outside it.
    let mut blanks = 0usize;

    for line in fm_text.lines() {
        if line.is_empty() {
            blanks += 1;
            continue;
        }
        let indented = line.starts_with([' ', '\t']);
        if current.is_some() && indented {
            if let Some((_, lines)) = blocks.last_mut() {
                lines.extend(std::iter::repeat_n(String::new(), blanks));
                lines.push(line.strip_prefix("  ").unwrap_or(line).to_string());
            }
            blanks = 0;
            continue;
        }
        kept.push_str(&"\n".repeat(blanks));
        blanks = 0;
        if !indented {
            let key = line.split(':').next().unwrap_or("").trim();
            if matches!(key, "review" | "analyze") && line.trim_end().ends_with(':') {
                current = Some(key.to_string());
                blocks.push((key.to_string(), Vec::new()));
                continue;
            }
        }
        current = None;
        kept.push_str(line);
        kept.push('\n');
    }
    kept.push_str(&"\n".repeat(blanks));
    // A key present with no indented body carries no record to move.
    blocks.retain(|(_, lines)| !lines.is_empty());
    (kept, blocks)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::fs;
    use tempfile::TempDir;

    const SPEC: &str = "---\nstatus: done\ndependencies: []\nreview:\n  last-run: 2026-08-01T00:00:00Z\n  must-violations: 0\n  blocking: false\nanalyze:\n  last-run: 2026-08-02T00:00:00Z\n  advisory: 3\n  blocking: false\nnext-criterion: 7\n---\n\n# 001 — X\n\n## Behavior\n\nProse that must survive.\n";

    fn repo(spec: &str) -> TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("spec.md"), spec).unwrap();
        tmp
    }

    fn args() -> RelocateAuditRecordsArgs {
        RelocateAuditRecordsArgs {
            feature: "001-x".into(),
        }
    }

    #[test]
    fn both_records_move_and_the_spec_keeps_everything_else() {
        let tmp = repo(SPEC);
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.changed);
        assert_eq!(result.relocated.len(), 2);
        assert_eq!(result.disagreements, [] as [String; 0]);

        let dir = tmp.path().join("specs/001-x");
        let review = fs::read_to_string(dir.join("review.md")).unwrap();
        assert!(
            review.contains("last-run: 2026-08-01T00:00:00Z"),
            "{review}"
        );
        assert!(review.contains("spec: 001-x"), "{review}");
        assert!(
            fs::read_to_string(dir.join("analysis.md"))
                .unwrap()
                .contains("advisory: 3")
        );

        // The record deserializes at its new home — the point of the move, not
        // merely that the text landed somewhere.
        let (fm, _) = split_frontmatter(&review, Path::new("review.md")).unwrap();
        let record: crate::schema::primitives::ReviewBlock = serde_norway::from_str(fm).unwrap();
        assert_eq!(record.last_run.as_deref(), Some("2026-08-01T00:00:00Z"));

        let spec = fs::read_to_string(dir.join("spec.md")).unwrap();
        assert!(!spec.contains("review:"), "{spec}");
        assert!(!spec.contains("analyze:"), "{spec}");
        assert!(spec.contains("status: done"), "{spec}");
        assert!(spec.contains("next-criterion: 7"), "{spec}");
        assert!(spec.contains("Prose that must survive."), "{spec}");
    }

    /// Re-running over a converged spec writes nothing, which is what makes an
    /// interrupted sweep resumable rather than corrupting.
    #[test]
    fn a_second_run_is_a_no_op() {
        let tmp = repo(SPEC);
        run(&args(), tmp.path()).unwrap();
        let dir = tmp.path().join("specs/001-x");
        let spec_first = fs::read_to_string(dir.join("spec.md")).unwrap();
        let review_first = fs::read_to_string(dir.join("review.md")).unwrap();

        let second = run(&args(), tmp.path()).unwrap();
        assert!(!second.changed);
        assert_eq!(second.relocated, [] as [String; 0]);
        assert_eq!(fs::read_to_string(dir.join("spec.md")).unwrap(), spec_first);
        assert_eq!(
            fs::read_to_string(dir.join("review.md")).unwrap(),
            review_first
        );
    }

    /// A spec with no block gets no artifact. Writing one whose fields were all
    /// null would assert a run that nothing substantiates.
    #[test]
    fn a_spec_with_no_record_gets_no_artifact() {
        let tmp = repo("---\nstatus: draft\ndependencies: []\n---\n\n# 001 — X\n");
        let result = run(&args(), tmp.path()).unwrap();
        assert!(!result.changed);
        assert_eq!(result.relocated, [] as [String; 0]);
        let dir = tmp.path().join("specs/001-x");
        assert!(!dir.join("review.md").exists());
        assert!(!dir.join("analysis.md").exists());
    }

    /// The normal case for the review half: `review.md` already exists, so the
    /// block is merged into it rather than refused.
    ///
    /// Every spec in a pre-migration corpus has one, so a primitive that
    /// declined to merge could not migrate the review record at all.
    #[test]
    fn an_existing_artifact_is_merged_not_refused() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            "---\nspec: 001-x\nreviewed-at: 2026-08-01T00:00:00Z\ndiff-base: cafe\nmust-violations: 0\n---\n\n# Review — 001-x\n\n## Summary\n\nA real report body.\n",
        )
        .unwrap();

        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.changed);
        assert_eq!(result.relocated.len(), 2, "{result:?}");
        assert!(result.disagreements.is_empty(), "{result:?}");

        let review = fs::read_to_string(dir.join("review.md")).unwrap();
        // The artifact's own keys survive...
        assert!(review.contains("diff-base: cafe"), "{review}");
        // ...the block's keys arrive...
        assert!(review.contains("blocking: false"), "{review}");
        assert!(
            review.contains("last-run: 2026-08-01T00:00:00Z"),
            "{review}"
        );
        // ...and the existing report body is carried verbatim, not replaced by
        // the migration's placeholder.
        assert!(review.contains("A real report body."), "{review}");
        assert!(!review.contains("Relocated from the spec"), "{review}");
        // ...and the retired spelling of the block's `last-run` does not
        // survive beside it. One instant, one name.
        assert!(!review.contains("reviewed-at"), "{review}");

        let spec = fs::read_to_string(dir.join("spec.md")).unwrap();
        assert!(!spec.contains("review:"), "{spec}");
        assert!(!spec.contains("analyze:"), "{spec}");
    }

    /// The disabled sets an existing `review.md` names survive the merge as they stand:
    /// no spec block carries them, so nothing overrides them (spec 025, AC23).
    #[test]
    fn a_merge_keeps_the_disabled_sets_as_they_stand() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            "---\nspec: 001-x\nlast-run: 2026-08-01T00:00:00Z\ndisabled-rule-files:\n  - quality-cross.md\n  - security-backend.md\ndisabled-rules:\n  - QUAL-FIX-001\nmust-violations: 0\n---\n\n# Review — 001-x\n",
        )
        .unwrap();
        run(&args(), tmp.path()).unwrap();
        let review = fs::read_to_string(dir.join("review.md")).unwrap();
        assert!(review.contains("disabled-rule-files:\n  - quality-cross.md\n  - security-backend.md\ndisabled-rules:\n  - QUAL-FIX-001\n"), "{review}");
        let (fm, _) = split_frontmatter(&review, Path::new("review.md")).unwrap();
        let record: crate::schema::primitives::ReviewBlock = serde_norway::from_str(fm).unwrap();
        assert_eq!(
            record.disabled_rule_files,
            Some(vec![
                "quality-cross.md".into(),
                "security-backend.md".into()
            ])
        );
        assert_eq!(record.disabled_rules, vec!["QUAL-FIX-001".to_string()]);
    }

    /// The pair `reviewed-at` / `last-run` is one instant spelled twice, so a
    /// disagreement across it is named under the key the artifact used.
    ///
    /// Without the alias the two spellings never meet: the merge finds no
    /// `reviewed-at` in the block, carries it forward untouched, and the
    /// migrated artifact ends up asserting two different instants for one run
    /// — a worse state than the one the relocation exists to fix.
    #[test]
    fn the_retired_timestamp_spelling_is_folded_and_its_disagreement_named() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            "---\nspec: 001-x\nreviewed-at: 2026-07-04T00:00:00Z\n---\n\n# Review — 001-x\n",
        )
        .unwrap();

        let result = run(&args(), tmp.path()).unwrap();
        let review = fs::read_to_string(dir.join("review.md")).unwrap();
        assert!(
            review.contains("last-run: 2026-08-01T00:00:00Z"),
            "the block wins: {review}"
        );
        assert!(!review.contains("reviewed-at"), "{review}");
        assert!(
            result
                .disagreements
                .contains(&"review.md:reviewed-at".to_string()),
            "{result:?}"
        );
    }

    /// When the block carries no timestamp, the artifact's is the only one
    /// there is — so it is renamed rather than emitted under a spelling
    /// nothing reads any more, which would leave the record unparseable.
    #[test]
    fn a_retired_spelling_with_no_block_counterpart_is_renamed() {
        let spec = "---\nstatus: done\ndependencies: []\nreview:\n  must-violations: 0\n  blocking: false\n---\n\n# 001 — X\n";
        let tmp = repo(spec);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            "---\nspec: 001-x\nreviewed-at: 2026-07-04T00:00:00Z\n---\n\n# Review — 001-x\n",
        )
        .unwrap();

        let result = run(&args(), tmp.path()).unwrap();
        let review = fs::read_to_string(dir.join("review.md")).unwrap();
        assert!(
            review.contains("last-run: 2026-07-04T00:00:00Z"),
            "{review}"
        );
        assert!(!review.contains("reviewed-at"), "{review}");
        assert!(result.disagreements.is_empty(), "{result:?}");
    }

    /// A disagreement between the two copies is reported, not smoothed.
    ///
    /// This is the 031/041 shape: the block said one thing and the report said
    /// another, for weeks. The block wins — it is what the gate read — but a
    /// migration that resolved it silently would erase the only evidence the
    /// drift ever happened.
    #[test]
    fn a_disagreement_between_the_copies_is_named() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            "---\nspec: 001-x\nmust-violations: 9\n---\n\n# Review — 001-x\n",
        )
        .unwrap();

        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(
            result.disagreements,
            vec!["review.md:must-violations".to_string()],
            "{result:?}"
        );
        let review = fs::read_to_string(dir.join("review.md")).unwrap();
        assert!(review.contains("must-violations: 0"), "{review}");
        assert!(!review.contains("must-violations: 9"), "{review}");
    }

    /// A key with no indented body carries no record, so there is nothing to
    /// move and nothing to write.
    #[test]
    fn an_empty_block_is_not_a_record() {
        let tmp = repo("---\nstatus: draft\ndependencies: []\nreview:\n---\n\n# 001 — X\n");
        let result = run(&args(), tmp.path()).unwrap();
        assert!(!result.changed);
        assert!(!tmp.path().join("specs/001-x/review.md").exists());
    }

    /// A relocation planned and then written, `between` running in the window
    /// the guard exists for: after every read, before any write.
    fn relocate_with(
        tmp: &TempDir,
        between: impl FnOnce(&Path),
    ) -> Result<RelocateAuditRecordsResult> {
        let Plan::Pending(relocation) = plan(&args(), tmp.path()).unwrap() else {
            panic!("the spec carries blocks, so the relocation is pending");
        };
        between(&tmp.path().join("specs/001-x"));
        relocation.write()
    }

    /// An artifact another writer changed after the relocation read it is not
    /// written over, and nothing else is written either: `spec.md` keeps its
    /// blocks, so the record is not lost (`BE-TXN-002`).
    #[test]
    fn an_artifact_changed_since_its_read_is_refused_and_nothing_is_written() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            "---\nspec: 001-x\nmust-violations: 0\n---\n\n# Review — 001-x\n",
        )
        .unwrap();
        let theirs =
            "---\nspec: 001-x\nmust-violations: 0\n---\n\n# Review — 001-x\n\nTheir finding.\n";
        let err = relocate_with(&tmp, |dir| {
            fs::write(dir.join("review.md"), theirs).unwrap();
        })
        .unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::ChangedSinceRead { path }
                if path == Path::new("specs/001-x/review.md")),
            "{err:?}"
        );
        assert_eq!(fs::read_to_string(dir.join("review.md")).unwrap(), theirs);
        assert!(!dir.join("analysis.md").exists());
        assert_eq!(fs::read_to_string(dir.join("spec.md")).unwrap(), SPEC);
    }

    /// An artifact refused after an earlier one was written is a half-done
    /// relocation, and the error names both: the file written and the file
    /// refused. `spec.md` still carries the blocks.
    #[test]
    fn a_later_artifact_changed_since_its_read_leaves_a_named_half_done_relocation() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        let theirs = "---\nspec: 001-x\nadvisory: 9\n---\n\n# Analysis — 001-x\n";
        // `analysis.md` is absent at the read and exists by the write.
        let err = relocate_with(&tmp, |dir| {
            fs::write(dir.join("analysis.md"), theirs).unwrap();
        })
        .unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::RelocationIncomplete { written, refused, .. }
                if written == &[PathBuf::from("specs/001-x/review.md")]
                    && refused == Path::new("specs/001-x/analysis.md")),
            "{err:?}"
        );
        let message = err.to_string();
        assert!(
            message.contains("specs/001-x/review.md")
                && message.contains("specs/001-x/analysis.md"),
            "{message}"
        );
        assert!(
            fs::read_to_string(dir.join("review.md"))
                .unwrap()
                .contains("must-violations: 0")
        );
        assert_eq!(fs::read_to_string(dir.join("analysis.md")).unwrap(), theirs);
        assert_eq!(fs::read_to_string(dir.join("spec.md")).unwrap(), SPEC);
    }

    /// A half-done relocation keeps the disagreements found for the files it
    /// wrote: the artifact written already carries the block's values, so the
    /// re-run finds the two copies equal and reports none, and the error is the
    /// only record that they ever differed (spec 057, "named, never smoothed").
    #[test]
    fn a_half_done_relocation_names_the_disagreements_of_the_files_it_wrote() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            "---\nspec: 001-x\nmust-violations: 9\n---\n\n# Review — 001-x\n",
        )
        .unwrap();
        let theirs = SPEC.replace("next-criterion: 7", "next-criterion: 8");
        let err = relocate_with(&tmp, |dir| {
            fs::write(dir.join("spec.md"), &theirs).unwrap();
        })
        .unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::RelocationIncomplete { disagreements, .. }
                if disagreements == &["review.md:must-violations".to_string()]),
            "{err:?}"
        );
        assert!(
            err.to_string().contains("review.md:must-violations"),
            "{err}"
        );
        // The evidence is gone from the tree: the re-run reports none.
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        let rerun = run(&args(), tmp.path()).unwrap();
        assert!(rerun.disagreements.is_empty(), "{rerun:?}");
    }

    /// The same evidence is kept when a later artifact, not `spec.md`, is the
    /// file refused.
    #[test]
    fn a_half_done_relocation_refused_at_an_artifact_names_the_disagreements_too() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            "---\nspec: 001-x\nmust-violations: 9\n---\n\n# Review — 001-x\n",
        )
        .unwrap();
        let theirs = "---\nspec: 001-x\nadvisory: 9\n---\n\n# Analysis — 001-x\n";
        let err = relocate_with(&tmp, |dir| {
            fs::write(dir.join("analysis.md"), theirs).unwrap();
        })
        .unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::RelocationIncomplete { disagreements, .. }
                if disagreements == &["review.md:must-violations".to_string()]),
            "{err:?}"
        );
    }

    /// A `spec.md` that changed after the relocation read it is not written
    /// over, after both artifacts were: the error names them and the refused
    /// spec, and the other writer's `spec.md` stands.
    #[test]
    fn a_spec_changed_since_its_read_leaves_a_named_half_done_relocation() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        let theirs = SPEC.replace("next-criterion: 7", "next-criterion: 8");
        let err = relocate_with(&tmp, |dir| {
            fs::write(dir.join("spec.md"), &theirs).unwrap();
        })
        .unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::RelocationIncomplete { written, refused, .. }
                if written.len() == 2 && refused == Path::new("specs/001-x/spec.md")),
            "{err:?}"
        );
        assert_eq!(fs::read_to_string(dir.join("spec.md")).unwrap(), theirs);
        assert!(dir.join("review.md").exists() && dir.join("analysis.md").exists());
    }

    /// Nothing changing between the read and the write relocates as before,
    /// the result naming what was written.
    #[test]
    fn an_unchanged_tree_relocates_through_the_guard() {
        let tmp = repo(SPEC);
        let result = relocate_with(&tmp, |_| {}).unwrap();
        assert!(result.changed);
        assert_eq!(
            result.relocated,
            ["specs/001-x/review.md", "specs/001-x/analysis.md"]
        );
        assert_eq!(result.spec_path, "specs/001-x/spec.md");
    }

    #[test]
    fn a_traversing_feature_name_is_refused() {
        let tmp = repo(SPEC);
        let err = run(
            &RelocateAuditRecordsArgs {
                feature: "../../etc".into(),
            },
            tmp.path(),
        )
        .unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }));
    }

    /// The frontmatter lines of a file written by the primitive.
    fn frontmatter_of(path: &Path) -> String {
        let text = fs::read_to_string(path).unwrap();
        split_frontmatter(&text, path).unwrap().0.to_string()
    }

    const REVIEW_HEAD: &str = "---\nspec: 001-x\n";

    /// A key the block does not override keeps every line of its value — an
    /// indented list, a map, a block scalar with an interior blank line — in
    /// order, beside the block's own keys (spec 057, scenario
    /// `a-merge-carries-each-keys-whole-value`).
    #[test]
    fn a_kept_multi_line_key_carries_its_children() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        let artifact = format!(
            "{REVIEW_HEAD}waivers:\n  - rule: X\n    reason: because\nreviewed-digest:\n  spec.md: abc\nnote: |\n  first\n\n  second\nflow: [1, 2]\n# keep\n---\n\n# Review — 001-x\n"
        );
        fs::write(dir.join("review.md"), artifact).unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.disagreements.is_empty(), "{result:?}");
        let fm = frontmatter_of(&dir.join("review.md"));
        assert!(
            fm.starts_with(
                "spec: 001-x\nwaivers:\n  - rule: X\n    reason: because\nreviewed-digest:\n  spec.md: abc\nnote: |\n  first\n\n  second\nflow: [1, 2]\n# keep\n"
            ),
            "{fm}"
        );
        assert!(fm.contains("last-run: 2026-08-01T00:00:00Z"), "{fm}");
        assert!(fm.contains("must-violations: 0"), "{fm}");
    }

    /// A key the block overrides is replaced whole, and named when its whole
    /// value differs; a re-indented copy of the same value is not a difference.
    #[test]
    fn an_overridden_multi_line_key_is_replaced_whole_and_a_difference_is_named() {
        let spec = "---\nstatus: done\ndependencies: []\nreview:\n  last-run: 2026-08-01T00:00:00Z\n  waivers:\n    - rule: Y\n      reason: new\n---\n\n# 001 — X\n";
        let tmp = repo(spec);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            format!(
                "{REVIEW_HEAD}waivers:\n  - rule: X\n    reason: old\n---\n\n# Review — 001-x\n"
            ),
        )
        .unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(result.disagreements, ["review.md:waivers"]);
        let fm = frontmatter_of(&dir.join("review.md"));
        assert!(fm.contains("rule: Y"), "{fm}");
        assert!(!fm.contains("rule: X"), "{fm}");
        assert_eq!(fm.matches("waivers:").count(), 1, "{fm}");

        // The same value indented differently agrees.
        let tmp = repo(spec);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            format!(
                "{REVIEW_HEAD}waivers:\n    - rule: Y\n      reason: new\n---\n\n# Review — 001-x\n"
            ),
        )
        .unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert!(result.disagreements.is_empty(), "{result:?}");
    }

    /// A key renamed by the legacy-spelling fold keeps its lines.
    #[test]
    fn a_renamed_legacy_key_keeps_its_children() {
        let spec = "---\nstatus: done\ndependencies: []\nreview:\n  must-violations: 0\n---\n\n# 001 — X\n";
        let tmp = repo(spec);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            format!(
                "{REVIEW_HEAD}reviewed-at:\n  at: 2026-07-04T00:00:00Z\n---\n\n# Review — 001-x\n"
            ),
        )
        .unwrap();
        run(&args(), tmp.path()).unwrap();
        let fm = frontmatter_of(&dir.join("review.md"));
        assert!(
            fm.contains("last-run:\n  at: 2026-07-04T00:00:00Z\n"),
            "{fm}"
        );
        assert!(!fm.contains("reviewed-at"), "{fm}");
    }

    /// Input with no multi-line key merges as it did: a blank line between two
    /// scalar keys of an existing artifact is still dropped.
    #[test]
    fn a_blank_line_between_scalar_keys_is_still_dropped() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            format!("{REVIEW_HEAD}diff-base: cafe\n\nadvisory: 1\n---\n\n# Review — 001-x\n"),
        )
        .unwrap();
        run(&args(), tmp.path()).unwrap();
        let fm = frontmatter_of(&dir.join("review.md"));
        assert!(
            fm.starts_with("spec: 001-x\ndiff-base: cafe\nadvisory: 1\nlast-run:"),
            "{fm}"
        );
    }

    /// A blank line between two lines of a record block does not end it: both
    /// lines move, and `spec.md` keeps no orphan indented line.
    #[test]
    fn a_blank_line_inside_a_spec_block_does_not_end_it() {
        let spec = "---\nstatus: done\ndependencies: []\nreview:\n  last-run: 2026-08-01T00:00:00Z\n\n  must-violations: 2\nnext-criterion: 7\n---\n\n# 001 — X\n";
        let tmp = repo(spec);
        let dir = tmp.path().join("specs/001-x");
        run(&args(), tmp.path()).unwrap();
        let fm = frontmatter_of(&dir.join("review.md"));
        assert!(fm.contains("last-run: 2026-08-01T00:00:00Z"), "{fm}");
        assert!(fm.contains("must-violations: 2"), "{fm}");
        let rewritten = fs::read_to_string(dir.join("spec.md")).unwrap();
        assert!(!rewritten.contains("must-violations"), "{rewritten}");
        let (spec_fm, _) = split_frontmatter(&rewritten, Path::new("spec.md")).unwrap();
        let map: std::collections::BTreeMap<String, serde_norway::Value> =
            serde_norway::from_str(spec_fm).unwrap();
        assert_eq!(map.len(), 3, "{spec_fm}");
    }

    /// A sequence written at its key's own indent belongs to that key: kept
    /// whole when the block does not override it, dropped whole when it does.
    #[test]
    fn a_column_zero_sequence_belongs_to_its_key() {
        let tmp = repo(SPEC);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            format!("{REVIEW_HEAD}waivers:\n- rule: X\n- rule: Z\n---\n\n# Review — 001-x\n"),
        )
        .unwrap();
        run(&args(), tmp.path()).unwrap();
        let fm = frontmatter_of(&dir.join("review.md"));
        assert!(
            fm.starts_with("spec: 001-x\nwaivers:\n- rule: X\n- rule: Z\n"),
            "{fm}"
        );

        let spec =
            "---\nstatus: done\ndependencies: []\nreview:\n  waivers: []\n---\n\n# 001 — X\n";
        let tmp = repo(spec);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            format!("{REVIEW_HEAD}waivers:\n- rule: X\n---\n\n# Review — 001-x\n"),
        )
        .unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(result.disagreements, ["review.md:waivers"]);
        let fm = frontmatter_of(&dir.join("review.md"));
        assert!(!fm.contains("rule: X"), "{fm}");
        assert!(fm.contains("waivers: []"), "{fm}");
    }

    /// An artifact holding both spellings of the instant keeps the current
    /// one only: the legacy spelling is dropped, not renamed into a second
    /// `last-run`, and a differing value is named.
    #[test]
    fn a_legacy_key_beside_its_current_spelling_is_dropped_not_duplicated() {
        let spec = "---\nstatus: done\ndependencies: []\nreview:\n  must-violations: 0\n---\n\n# 001 — X\n";
        let tmp = repo(spec);
        let dir = tmp.path().join("specs/001-x");
        fs::write(
            dir.join("review.md"),
            format!(
                "{REVIEW_HEAD}reviewed-at: 2026-07-04T00:00:00Z\nlast-run: 2026-07-05T00:00:00Z\n---\n\n# Review — 001-x\n"
            ),
        )
        .unwrap();
        let result = run(&args(), tmp.path()).unwrap();
        assert_eq!(result.disagreements, ["review.md:reviewed-at"]);
        let fm = frontmatter_of(&dir.join("review.md"));
        assert_eq!(fm.matches("last-run:").count(), 1, "{fm}");
        assert!(fm.contains("last-run: 2026-07-05T00:00:00Z"), "{fm}");
        assert!(!fm.contains("reviewed-at"), "{fm}");
    }
}

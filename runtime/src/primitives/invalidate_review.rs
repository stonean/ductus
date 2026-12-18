//! `invalidate-review` — mark a spec's recorded review as no longer
//! describing the spec.
//!
//! The pre-`done` gate asks two questions of the review record: has a review
//! run at all, and is one owed. `compute-review-scope` owes a review for code
//! alone (spec 081), so a change to the spec's artifacts, its body or its
//! scenarios, owes none.
//!
//! That leaves one case the window cannot see: a fold-back (spec 051) that
//! routes a branch-scoped spec's content into the upstream spec. Only the
//! upstream spec's artifacts change, and the upstream spec can return to
//! `done` carrying a review that never saw the code the fold brought with it.
//! The fold knows what the diff cannot, so it says so here rather than leaving
//! the gate to infer it. The next
//! review's scope is `compute-review-scope`'s, which holds that code when the
//! spec was folded below `done`, since then no review has read it (spec 079).
//!
//! **Waivers survive.** An invalidation says the review is out of date; it
//! does not withdraw an operator's recorded judgement about a finding, and
//! silently dropping one would make a MUST re-block with the reasoning for
//! accepting it gone.
//!
//! Converges on a re-run: a spec with no current review is
//! `invalidated: false`, a domain outcome rather than an error, so an
//! interrupted fold completes by being run again (spec 051, AC24, AC29).
//!
//! **The rewrite is guarded** (`BE-TXN-002`; spec 051 task 37). The primitive
//! takes a [`ReadSnapshot`] of `review.md` before it reads the record, and
//! writes the invalidated text through [`ReadSnapshot::write_if_unchanged`],
//! so a `write-review` or an editor change landing in between
//! is never replaced: the call fails with
//! [`PrimitiveError::ChangedSinceRead`], nothing is written, and the fold
//! re-runs the step, which reads the record as it now is.

use std::path::Path;

use crate::primitives::{PrimitiveError, ReadSnapshot, Result, rel_path, split_frontmatter};
use crate::schema::paths;
use crate::schema::primitives::{InvalidateReviewArgs, InvalidateReviewResult};

/// Execute the `invalidate-review` primitive against the given repo root.
///
/// # Errors
///
/// Returns [`PrimitiveError::InvalidPath`] when `feature` carries a
/// parent-directory component, or when the feature directory, or a link inside it,
/// resolves outside the project, [`PrimitiveError::FeatureNotFound`] when the
/// feature directory is missing, [`PrimitiveError::UnclosedFrontmatter`] when
/// `review.md`'s frontmatter block never closes, [`PrimitiveError::Yaml`] when
/// its frontmatter or `waivers:` list does not parse, or [`PrimitiveError::Io`]
/// for filesystem failures.
///
/// A spec that records no current review is **not** an error — it is
/// `invalidated: false`, already in the state this primitive produces.
pub fn run(args: &InvalidateReviewArgs, repo: &Path) -> Result<InvalidateReviewResult> {
    let (result, pending) = plan(args, repo)?;
    if let Some(pending) = pending {
        pending.write()?;
    }
    Ok(result)
}

/// The invalidated record, held with the read it was computed from.
struct Pending {
    snapshot: ReadSnapshot,
    updated: String,
}

impl Pending {
    /// Write the record over the file only when it still holds what was read.
    ///
    /// # Errors
    ///
    /// [`PrimitiveError::ChangedSinceRead`] when `review.md` changed since the
    /// read; the other writer's change stands.
    fn write(&self) -> Result<()> {
        self.snapshot.write_if_unchanged(&self.updated)
    }
}

/// Read the record and decide: the result the call reports, and the write it
/// still owes when a review was recorded. The read is the guard's snapshot,
/// taken before anything else reads `review.md`, so a change after it — the
/// waiver read and the record load included — is refused at the write.
fn plan(
    args: &InvalidateReviewArgs,
    repo: &Path,
) -> Result<(InvalidateReviewResult, Option<Pending>)> {
    let root = paths::Paths::load(repo)?.specs_root;
    super::validate_feature_argument(repo, &root, &args.feature)?;

    let feature_dir = repo.join(&root).join(&args.feature);
    if !feature_dir.is_dir() {
        return Err(PrimitiveError::FeatureNotFound {
            root,
            feature: args.feature.clone(),
        });
    }
    // The record is both read and written at `review.md` (spec 057). `spec.md`
    // is not consulted and not touched: reading the decision from one file
    // while writing it to another is how an invalidation stops meaning
    // anything.
    let review_path = feature_dir.join(crate::primitives::REVIEW_RECORD_FILE);
    let path = rel_path(&review_path, repo);
    let snapshot = ReadSnapshot::read(repo, &path)?;
    // An invalidation says the *review* is out of date, not that a recorded
    // judgement was withdrawn, so waivers are carried across the write.
    let recorded_waivers: Vec<crate::primitives::write_review::RawWaiverFull> =
        crate::primitives::read_recorded_waivers(&feature_dir)?;

    // An absent record, or one whose fields will not parse, is already in the state
    // this produces, so there is nothing to invalidate. Writing a record of nulls over a
    // file that will not parse would also destroy whatever it still holds. A record that
    // is a dangling link or a directory never reaches here: the waiver read above errors.
    let Some(previous) = crate::primitives::load_review_record(&feature_dir)
        .as_present()
        .and_then(|record| record.last_run.clone())
    else {
        return Ok((
            InvalidateReviewResult {
                invalidated: false,
                path,
                previous_last_run: None,
            },
            None,
        ));
    };

    // The record loaded, so the file was there; if the snapshot saw none, it
    // appeared after the read, which is a change since it.
    let Some(content) = snapshot.text()? else {
        return Err(PrimitiveError::ChangedSinceRead { path: path.into() });
    };
    let updated = invalidated_record(content, &review_path, &recorded_waivers)?;
    let result = InvalidateReviewResult {
        invalidated: true,
        path,
        previous_last_run: Some(previous),
    };
    Ok((result, Some(Pending { snapshot, updated })))
}

/// `content`, a `review.md` as it was read, with its frontmatter's record
/// nulled and its waivers and report body preserved.
///
/// `path` names the file in a frontmatter error.
fn invalidated_record(
    content: &str,
    review_path: &Path,
    waivers: &[crate::primitives::write_review::RawWaiverFull],
) -> Result<String> {
    // `dispositions` goes with the run's other counts: a record reading
    // `last-run: null` that still carried the invalidated run's disposition
    // counts would state outcomes of a run it says never happened. So does
    // `captured-issues`, for the same reason: no writer emits it since spec
    // 058, but a record written before then still carries it until its next
    // review. The fix-round fields go too (spec 078): they are that run's
    // outcomes, and a round waiver, unlike a finding's, names a round of that
    // run, so it outlives it as a waiver of nothing. The criteria fields go as
    // well (066 task 27): left beside `last-run: null`, `criteria-verdicts`
    // would credit criteria with a judgement the record says never happened,
    // while a not-met criterion stays unticked in `spec.md`.
    const SCALARS: [&str; 28] = [
        "criteria-judged",
        "criteria-met",
        "criteria-not-met",
        "criteria-verdicts",
        "excluded",
        "contract-breaks",
        "fix-rounds-open",
        "last-run",
        "reviewed-against",
        "diff-base",
        "must-violations",
        "should-violations",
        "low-confidence",
        "examined",
        "scope",
        "skipped-passes",
        "reviewed-digest",
        "reviewed-unreadable",
        "blocking",
        "dispositions",
        "captured-issues",
        "waivers",
        "fix-rounds",
        "re-reads",
        "diff-checked",
        "not-re-read",
        "budget-stop",
        "round-waivers",
    ];

    let (fm_text, body) = split_frontmatter(content, review_path)?;

    // Keep every key that is not a review scalar — `spec`, `scenario`, and any
    // adopter addition — so an invalidation narrows the record rather than
    // rewriting it out from under its owner.
    let mut kept = String::new();
    let mut skipping = false;
    for line in fm_text.lines() {
        // A column-0 sequence item is the list of the key above it (YAML lets a
        // block sequence sit at its key's own indent), so it follows that key.
        let sequence_item = line == "-" || line.starts_with("- ");
        if !line.starts_with([' ', '\t']) && !sequence_item {
            let key = line.split(':').next().unwrap_or("").trim();
            skipping = SCALARS.contains(&key);
        }
        if !skipping {
            kept.push_str(line);
            kept.push('\n');
        }
    }

    let mut fm = kept;
    fm.push_str("last-run: null\n");
    fm.push_str("reviewed-against: null\n");
    fm.push_str("must-violations: 0\n");
    fm.push_str("should-violations: 0\n");
    fm.push_str("low-confidence: 0\n");
    fm.push_str("blocking: false\n");
    crate::primitives::write_review::render_waivers_at(&mut fm, waivers, "");

    Ok(super::with_line_ending(
        &format!("---\n{}\n---\n{body}", fm.trim_end_matches('\n')),
        super::line_ending_of(content),
    ))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{plan, run};
    use crate::primitives::PrimitiveError;
    use crate::schema::primitives::InvalidateReviewArgs;
    use std::fs;
    use std::path::Path;

    fn args(feature: &str) -> InvalidateReviewArgs {
        InvalidateReviewArgs {
            feature: feature.into(),
        }
    }

    fn write_spec(repo: &Path, feature: &str, frontmatter: &str) {
        let dir = repo.join("specs").join(feature);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("spec.md"),
            format!("---\n{frontmatter}---\n\n# {feature}\n\n## Motivation\n\nx\n"),
        )
        .unwrap();
    }

    const SPEC: &str = "status: done\ndependencies: []\nnext-criterion: 4\n";

    /// The recorded review, where it now lives (spec 057).
    const RECORD: &str = "---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nreviewed-against: abc123\nmust-violations: 0\nshould-violations: 2\nlow-confidence: 1\nblocking: false\n---\n\n# Review — 050-alpha\n";

    fn seed_reviewed(repo: &Path) {
        write_spec(repo, "050-alpha", SPEC);
        fs::write(repo.join("specs/050-alpha/review.md"), RECORD).unwrap();
    }

    fn review_md(repo: &Path) -> String {
        fs::read_to_string(repo.join("specs/050-alpha/review.md")).unwrap()
    }

    #[test]
    fn a_recorded_review_is_reset_to_the_un_reviewed_state() {
        let tmp = tempfile::tempdir().unwrap();
        seed_reviewed(tmp.path());
        let spec_before = fs::read_to_string(tmp.path().join("specs/050-alpha/spec.md")).unwrap();

        let result = run(&args("050-alpha"), tmp.path()).unwrap();

        assert!(result.invalidated);
        assert_eq!(
            result.previous_last_run.as_deref(),
            Some("2026-08-01T00:00:00Z")
        );
        let record = review_md(tmp.path());
        assert!(record.contains("last-run: null"), "{record}");
        assert!(record.contains("reviewed-against: null"), "{record}");
        assert!(record.contains("should-violations: 0"), "{record}");
        assert!(record.contains("blocking: false"), "{record}");
        // Keys the record carries that are not review scalars survive, and so
        // does the report body — an invalidation narrows the record rather
        // than rewriting the file.
        assert!(record.contains("spec: 050-alpha"), "{record}");
        assert!(record.contains("# Review — 050-alpha"), "{record}");
        // And the spec is not a party to any of it.
        assert_eq!(
            fs::read_to_string(tmp.path().join("specs/050-alpha/spec.md")).unwrap(),
            spec_before
        );
    }

    /// What the invalidated run had disabled stays as it stands, a list of each kind or
    /// `[]`: no review scalar, it names what the configuration stood down, which the next
    /// run's union with the record at `HEAD` reads (spec 025, AC23).
    #[test]
    fn the_disabled_sets_are_kept_as_they_stand() {
        for fields in [
            "disabled-rule-files:\n  - quality-cross.md\n  - security-backend.md\ndisabled-rules:\n  - QUAL-FIX-001\n",
            "disabled-rule-files: []\n",
        ] {
            let tmp = tempfile::tempdir().unwrap();
            write_spec(tmp.path(), "050-alpha", SPEC);
            fs::write(
                tmp.path().join("specs/050-alpha/review.md"),
                format!(
                    "---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nmust-violations: 0\n\
                     {fields}blocking: false\n---\n\n# Review — 050-alpha\n"
                ),
            )
            .unwrap();
            run(&args("050-alpha"), tmp.path()).unwrap();
            let record = review_md(tmp.path());
            assert!(record.contains("last-run: null"), "{record}");
            assert!(
                record.contains(&format!("spec: 050-alpha\n{fields}")),
                "{record}"
            );
        }
    }

    /// The invalidated run's disposition counts go with its other counts: a
    /// record reading `last-run: null` cannot state outcomes of a run it says
    /// never happened. Its stored decisions stay — like waivers, they are an
    /// operator's recorded judgements, not the run's output (spec 058).
    #[test]
    fn the_dispositions_map_goes_and_the_decisions_stay() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", SPEC);
        fs::write(
            tmp.path().join("specs/050-alpha/review.md"),
            "---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nmust-violations: 0\nblocking: false\n\
             dispositions:\n  fixed: 1\n  deferred: 0\n  waived: 1\n  undispositioned: 0\n\
             decisions:\n  - key: \"other: noise\"\n    outcome: waived\n    reason: not this spec\n    \
             decided-at: 2026-08-01T00:00:00Z\n    decided-by: dev@example.com\n---\n\n# Review — 050-alpha\n",
        )
        .unwrap();
        run(&args("050-alpha"), tmp.path()).unwrap();
        let record = review_md(tmp.path());
        assert!(!record.contains("dispositions:"), "{record}");
        assert!(!record.contains("fixed: 1"), "{record}");
        assert!(record.contains("decisions:"), "{record}");
        assert!(record.contains("reason: not this spec"), "{record}");
    }

    /// The run's other outcomes go too, beside a `last-run: null` that says it never
    /// happened, while what it left open stays, since the next scope reads it.
    #[test]
    fn a_runs_excluded_count_breaks_and_open_mark_go_and_its_open_findings_stay() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", SPEC);
        fs::write(
            tmp.path().join("specs/050-alpha/review.md"),
            "---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nmust-violations: 0\nblocking: false\n\
             excluded: 2\ncontract-breaks: 1\nfix-rounds-open: true\nopen-findings:\n  - src/b.rs\n\
             criteria-judged: 2\ncriteria-met: 1\ncriteria-not-met:\n  - AC2\n\
             criteria-verdicts:\n  - label: AC1\n    digest: abc\n---\n\n# Review — 050-alpha\n",
        )
        .unwrap();
        run(&args("050-alpha"), tmp.path()).unwrap();
        let record = review_md(tmp.path());
        assert!(!record.contains("excluded:"), "{record}");
        assert!(!record.contains("contract-breaks:"), "{record}");
        assert!(!record.contains("fix-rounds-open:"), "{record}");
        assert!(!record.contains("criteria-"), "{record}");
        assert!(record.contains("open-findings:\n  - src/b.rs"), "{record}");
    }

    /// A record written before spec 058 still carries its run's
    /// `captured-issues` count, and it goes with the other counts: left beside
    /// `last-run: null`, it would state a result of a run the record says
    /// never happened.
    #[test]
    fn a_pre_058_captured_issues_count_goes_with_the_run() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", SPEC);
        fs::write(
            tmp.path().join("specs/050-alpha/review.md"),
            "---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nmust-violations: 0\n\
             captured-issues: 3\nblocking: false\n---\n\n# Review — 050-alpha\n",
        )
        .unwrap();
        run(&args("050-alpha"), tmp.path()).unwrap();
        let record = review_md(tmp.path());
        assert!(!record.contains("captured-issues"), "{record}");
        assert!(record.contains("last-run: null"), "{record}");
    }

    /// A block sequence may sit at its key's own indent: its column-0 items
    /// go with a dropped key and stay with a kept one, and the record parses.
    #[test]
    fn a_list_at_its_keys_own_indent_goes_or_stays_with_its_key() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", SPEC);
        fs::write(
            tmp.path().join("specs/050-alpha/review.md"),
            "---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nmust-violations: 0\n\
             skipped-passes:\n- quality\n- reuse\nnotes:\n- keep-me\nblocking: false\n---\n\n# Review — 050-alpha\n",
        )
        .unwrap();
        let result = run(&args("050-alpha"), tmp.path()).unwrap();
        assert!(result.invalidated);
        let record = review_md(tmp.path());
        assert!(!record.contains("quality"), "{record}");
        assert!(!record.contains("reuse"), "{record}");
        assert!(record.contains("notes:\n- keep-me\n"), "{record}");
        let fm = record.split("---\n").nth(1).unwrap();
        let parsed: serde_norway::Value =
            serde_norway::from_str(fm).unwrap_or_else(|e| panic!("{e}: {record}"));
        assert_eq!(parsed["notes"][0], "keep-me");
    }

    /// The fix-round fields are the invalidated run's outcomes, and a round
    /// waiver names one of that run's rounds, so all six go with it (spec 078).
    #[test]
    fn the_fix_round_fields_go_with_the_run() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", SPEC);
        fs::write(
            tmp.path().join("specs/050-alpha/review.md"),
            "---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nmust-violations: 0\n\
             fix-rounds: 2\nre-reads: 1\ndiff-checked: 0\nnot-re-read: 1\nbudget-stop: false\n\
             round-waivers:\n  - round: 2\n    reason: the change reverts round 1\n    \
             waived-by: dev@example.com\n    waived-at: 2026-08-01T00:00:00Z\n\
             blocking: false\n---\n\n# Review — 050-alpha\n",
        )
        .unwrap();
        run(&args("050-alpha"), tmp.path()).unwrap();
        let record = review_md(tmp.path());
        for field in [
            "fix-rounds:",
            "re-reads:",
            "diff-checked:",
            "not-re-read:",
            "budget-stop:",
            "round-waivers:",
            "reverts round 1",
        ] {
            assert!(!record.contains(field), "{field} survived: {record}");
        }
        assert!(record.contains("last-run: null"), "{record}");
    }

    /// A waiver is an operator's recorded judgement about a finding.
    /// Invalidating a review says it is out of date, not that the judgement
    /// was withdrawn — dropping one would re-block a MUST with the reasoning
    /// for accepting it gone.
    #[test]
    fn waivers_survive_the_invalidation() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", SPEC);
        // The record and its waivers both live in `review.md` (spec 057).
        fs::write(
            tmp.path().join("specs/050-alpha/review.md"),
            "---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nreviewed-against: abc123\nmust-violations: 0\nblocking: false\nwaivers:\n  - rule: BE-INPUT-004\n    file: src/x.rs\n    reason: \"internal-only path, reviewed by hand\"\n    waived-at: 2026-08-01T00:00:00Z\n    waived-by: someone@example.com\n    ticket: PROJ-7\n---\n\n# Review — 050-alpha\n",
        )
        .unwrap();

        assert!(run(&args("050-alpha"), tmp.path()).unwrap().invalidated);

        // Both records are nulled, and both keep the judgement.
        let report = fs::read_to_string(tmp.path().join("specs/050-alpha/review.md")).unwrap();
        assert!(report.contains("last-run: null"), "{report}");
        assert!(report.contains("rule: BE-INPUT-004"), "{report}");
        assert!(report.contains("internal-only path"), "{report}");
        // An adopter-authored extra field is open-schema state, kept verbatim.
        assert!(report.contains("PROJ-7"), "{report}");
        // The report body is not collateral damage of a frontmatter rewrite.
        assert!(report.contains("# Review — 050-alpha"), "{report}");
    }

    /// A waiver whose `file` lists several paths (020's `waiver-file-lists`)
    /// comes through the invalidation with every path — it prunes nothing.
    #[test]
    fn a_waiver_listing_several_paths_survives_whole() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", SPEC);
        let waiver = "  - rule: BE-INPUT-004\n    file:\n      - src/x.rs\n      - src/y.rs\n    reason: internal-only paths\n    waived-at: 2026-08-01T00:00:00Z\n    waived-by: someone@example.com\n";
        fs::write(
            tmp.path().join("specs/050-alpha/review.md"),
            format!("---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nmust-violations: 0\nblocking: false\nwaivers:\n{waiver}---\n\n# Review — 050-alpha\n"),
        )
        .unwrap();

        assert!(run(&args("050-alpha"), tmp.path()).unwrap().invalidated);

        let report = fs::read_to_string(tmp.path().join("specs/050-alpha/review.md")).unwrap();
        assert!(report.contains("last-run: null"), "{report}");
        assert!(report.contains(&format!("waivers:\n{waiver}")), "{report}");
    }

    /// A waiver's `anchors` come through the invalidation whole, each with its site and
    /// count, since the shared renderer writes the list the writer reads (spec 020 AC19).
    #[test]
    fn a_waiver_holding_anchors_survives_whole() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", SPEC);
        let waiver = "  - rule: BE-INPUT-004\n    anchors:\n      - file: src/x.rs\n        site: parse\n        covers: 2\n      - file: src/y.rs\n        site: (top level)\n        covers: 1\n    reason: internal-only paths\n    waived-at: 2026-08-01T00:00:00Z\n    waived-by: someone@example.com\n";
        fs::write(
            tmp.path().join("specs/050-alpha/review.md"),
            format!("---\nspec: 050-alpha\nlast-run: 2026-08-01T00:00:00Z\nmust-violations: 0\nblocking: false\nwaivers:\n{waiver}---\n\n# Review — 050-alpha\n"),
        )
        .unwrap();

        assert!(run(&args("050-alpha"), tmp.path()).unwrap().invalidated);

        let report = fs::read_to_string(tmp.path().join("specs/050-alpha/review.md")).unwrap();
        assert!(report.contains("last-run: null"), "{report}");
        assert!(report.contains(&format!("waivers:\n{waiver}")), "{report}");
    }

    /// Converges: the second call is the domain outcome, not an error, so a
    /// re-run of an interrupted fold does not halt here.
    #[test]
    fn invalidating_twice_converges() {
        let tmp = tempfile::tempdir().unwrap();
        seed_reviewed(tmp.path());

        assert!(run(&args("050-alpha"), tmp.path()).unwrap().invalidated);
        let second = run(&args("050-alpha"), tmp.path()).unwrap();
        assert!(!second.invalidated);
        assert!(second.previous_last_run.is_none());
    }

    /// A spec that was never reviewed is already in the state this produces.
    /// Writing a block of nulls would add noise rather than state, and the
    /// gate already reads an absent block as not-reviewed.
    #[test]
    fn a_spec_with_no_review_block_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", "status: draft\ndependencies: []\n");
        let before = fs::read_to_string(tmp.path().join("specs/050-alpha/spec.md")).unwrap();

        let result = run(&args("050-alpha"), tmp.path()).unwrap();

        assert!(!result.invalidated);
        assert_eq!(
            fs::read_to_string(tmp.path().join("specs/050-alpha/spec.md")).unwrap(),
            before
        );
    }

    /// A review another writer recorded after the invalidation read the file
    /// is kept: the write is refused, never made over it (`BE-TXN-002`).
    #[test]
    fn a_record_changed_after_it_was_read_is_refused_and_the_other_writers_bytes_stand() {
        let tmp = tempfile::tempdir().unwrap();
        seed_reviewed(tmp.path());
        let (result, pending) = plan(&args("050-alpha"), tmp.path()).unwrap();
        assert!(result.invalidated, "the plan would write");
        let theirs = RECORD.replace("2026-08-01T00:00:00Z", "2026-08-02T00:00:00Z");
        fs::write(tmp.path().join("specs/050-alpha/review.md"), &theirs).unwrap();

        let err = pending.unwrap().write().unwrap_err();

        assert!(
            matches!(&err, PrimitiveError::ChangedSinceRead { path }
                if path == Path::new("specs/050-alpha/review.md")),
            "{err:?}"
        );
        assert_eq!(review_md(tmp.path()), theirs);
    }

    /// The same invalidation, nothing changing in between, writes.
    #[test]
    fn an_unchanged_record_is_written() {
        let tmp = tempfile::tempdir().unwrap();
        seed_reviewed(tmp.path());
        let (_, pending) = plan(&args("050-alpha"), tmp.path()).unwrap();
        pending.unwrap().write().unwrap();
        assert!(review_md(tmp.path()).contains("last-run: null"));
    }

    #[test]
    fn an_absent_feature_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        let err = run(&args("050-alpha"), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::FeatureNotFound { .. }));
    }

    #[test]
    fn a_traversing_feature_name_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let err = run(&args("../../etc"), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }));
    }
}

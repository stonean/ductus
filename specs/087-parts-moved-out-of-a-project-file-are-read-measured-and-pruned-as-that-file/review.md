---
spec: 087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file
last-run: 2026-12-05T01:21:56Z
reviewed-against: a9cc0b77cd53faae8fb320e56c4366e3492e189a
diff-base: 80a7a139fc1c51783876e5316aaddac26bfa34b6
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 6
scope: 50
unread:
  - .claude/commands/ductus/analyze.md
  - .claude/commands/ductus/plan.md
  - .claude/commands/ductus/prune.md
  - .claude/commands/ductus/target.md
  - .ductus/docs/agents/developing-ductus.md
  - .ductus/reference/analyze.md
  - .ductus/reference/implement.md
  - .ductus/reference/plan.md
  - .ductus/reference/review.md
  - .github/workflows/framework-checks.yml
  - .github/workflows/runtime.yml
  - .pi/prompts/ductus-analyze.md
  - .pi/prompts/ductus-plan.md
  - .pi/prompts/ductus-prune.md
  - .pi/prompts/ductus-target.md
  - AGENTS.md
  - framework/bootstrap/ductus-procedure.md
  - framework/bootstrap/ductus.md
  - framework/bootstrap/govern.md
  - framework/commands/prune.md
  - framework/constitution.md
  - framework/reference/review.md
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/analyze_tally.rs
  - runtime/src/interpreter/mod.rs
  - runtime/src/main.rs
  - runtime/src/parser/mod.rs
  - runtime/src/primitives/check_corpus_links.rs
  - runtime/src/primitives/check_owed_work.rs
  - runtime/src/primitives/mod.rs
  - runtime/src/primitives/prune_project.rs
  - runtime/src/primitives/prune_project/moves.rs
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
  - runtime/src/session.rs
  - scripts/analyze/combine.py
  - scripts/mutation/exec-arguments.py
  - scripts/mutation/owner-reviews-067.py
  - scripts/mutation/prune-project.py
  - scripts/mutation/run.py
  - scripts/mutation/stderr-warnings-022.py
  - scripts/stale-literals.sh
  - scripts/tests/test-analyze-scripts.py
  - scripts/tests/test-stale-literals.sh
excluded: 371
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest: {}
criteria-judged: 22
criteria-met: 22
criteria-verdicts:
  - label: AC1
    digest: 498ffdde7307cf635c69abc767afdbfaac6dc18c4d49689ebcd135a7e88cbb59
  - label: AC2
    digest: 5b6a9de1fd3f1e79fd96733fb1e4bc4835ae3a2c92c9672a271fe6f19175aa54
  - label: AC3
    digest: 97d9c54395435cb3562a1e445384153709df87767cfee7dfb28c5f72b898e35f
  - label: AC4
    digest: e0a8183f9a5a3bd472a67b6156e2cc948fde251f2c79394d18d0d49a87870d4c
  - label: AC5
    digest: 5f97af57ab8a96da2b0854d9e0c6d4056bfd8923a6ae03e23005c048fd51001b
  - label: AC6
    digest: 66ba3597dfa97f6b9d01f7f8f27ef2a8688db51aa48246006eb08d4958a26805
  - label: AC7
    digest: 092fd5f5cd42a404302057fad9b0d5633b68461f0087851b41783cf1478c3d61
  - label: AC8
    digest: d1f7c3fa06ae78efed937066e71e554290ed032ef8ea76729ad4019d40aa6730
  - label: AC9
    digest: 5c0314ff3a5f88d0340bdd0f203b10c53a24a10a288fb76730870badccbe3420
  - label: AC10
    digest: 0a41b00309bf28e0c5ef17ec6861b0e155689d0ab636b7c4ef4c792b4a2c83a6
  - label: AC11
    digest: 5b46d631ca970181cf2a6cc47f3017634c143aac5b6315b142ecf1fddec7f965
  - label: AC12
    digest: a4a84b8becf7bc2dd5abcdc7ae6eeb7bdc528c56d8f66d1b01686dcd51551167
  - label: AC20
    digest: 9075404db432652c6ddb73f39727bc9d68828d9fbd7f5fb4af3df76989150525
  - label: AC13
    digest: ea91519d9b333de4925fd6a831ed2ec4e7ba42656e7eee5d67eeb949c7e71b7d
  - label: AC19
    digest: 8f85d09f67168b882a7e37cba7dfd1df95067e72b44857418f56fd794f3010fa
  - label: AC14
    digest: 3293a3c88d0cd2438bc1d79427b221970aa1a7df4d9910fb92e3c4b2906c0c68
  - label: AC15
    digest: af222e4056db4a725cf49f4e41f3f212a3f2eaef77f46920b0dbb8bbb268e67f
  - label: AC16
    digest: 330886d7726024a80f98a3be8c3788fc66bc7ade6f684e072e856beb71176929
  - label: AC17
    digest: 31cca040468203b1e53df1a7d5da333e6692fac08dc8d417f12fed63629719e0
  - label: AC18
    digest: 31c2e8c3bfbc269322b9be078c1c8a003aa0b0286bccfad645244b2cbd1f1df1
  - label: AC21
    digest: 37ac7ef41fae531e89fb5bbcf8287360ad2d8cb99acea84714a8d596ccdb6684
  - label: AC22
    digest: 4a794f51ed4ca3ad24a804e4df370e212f50054b12d494d215dd1b3a81c77943
blocking: false
dispositions:
  fixed: 3
  deferred: 0
  waived: 5
  undispositioned: 0
decisions:
  - key: "convention: the shipped hook's capability probe passes a pre-087 runtime, which checks no part — `framework/bootstrap/hooks/ductus-pre-commit`"
    outcome: waived
    reason: The probe exists to turn the bare usage error a runtime without `--project-files` and `--staged` gives into a halt naming the fix, as its comment says; a pre-087 runtime gives no such error, and a hook and runtime from different releases is outside the lockstep versioning of the constitution's runtime boundary, under which `/ductus` acquires the pinned runtime with the hook.
    decided-at: 2026-11-26T21:01:22Z
    decided-by: rule
  - key: "other: a move leaves an inbound link written relative to a sibling directory dangling, since the referrer search matches the project-relative path literally — `runtime/src/primitives/prune_project/moves.rs`"
    outcome: waived
    reason: "A recorded decision, not a defect: `framework/commands/prune.md` (Move proposals) and 041's data model (*The search*) state the search is literal and a link written relative to another directory is not found, and the preview says so."
    decided-at: 2026-11-26T21:01:22Z
    decided-by: rule
  - key: "bug: a link from a parts directory to an ancestor (`.ductus/docs/system/up -> ..`) walks the sibling parts directories, so a real part of another project file is reported as a `nested-file` of this one — `runtime/src/primitives/project_parts.rs`"
    outcome: waived
    reason: The walk ends, and the result is an advisory finding naming a path that is literally a markdown file under a subdirectory of the parts directory, as the spec's Integrity bullet defines one; only a layout holding a link to an ancestor shows it, and confining the walk to the parts directory's own tree is a design change, not a mechanical fix.
    decided-at: 2026-11-26T21:01:22Z
    decided-by: rule
  - key: "convention: `is_project_artifact` in `runtime/src/primitives/mod.rs` keeps its own `under` closure, the same prefix test as `project_parts::in_dir` — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: Pre-existing code of spec 081's, outside 087's change, which only replaced its bare `.ductus` literal with `DUCTUS_DIR`.
    decided-at: 2026-11-26T21:01:22Z
    decided-by: rule
  - key: "other: `.ductus/docs/constitution/`, a shared constitution's parts directory, is not exempted when absent, since AC22 exempts a project file's parts directory and that is no project file's — `runtime/src/primitives/check_orphaned_references.rs`"
    outcome: waived
    reason: "AC22 and the plan's design scope the exemption to a project file's parts directory, and the code matches them: a shared constitution's parts directory is no project file's, is measured by `resolve-constitutions` and is never an `/analyze` finding (AC17), and no shipped text names it, so only a hand-written reference in a shared constitution's own repository reaches it, where the finding names the path precisely."
    decided-at: 2026-11-30T20:20:30Z
    decided-by: rule
  - key: other — `analysis.md`'s digest no longer matches the spec, plan and tasks it records — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
    outcome: waived
    reason: "no bug: a digest that no longer matches is how the record says an analysis is owed, and `check-review-gate` holds done until the analysis this review is followed by re-derives it"
    decided-at: 2026-12-05T01:21:56Z
    decided-by: rule
  - key: other — `list_dir`'s per-entry `is_dir` still reads a stat error as not a directory, so under a parts parent that cannot be searched a stray directory goes unreported — `runtime/src/primitives/project_parts.rs`
    outcome: waived
    reason: "no bug: it is reachable only when the parent is already unsearchable, and then the same result names every parts directory in `unlisted`, so no result reads as clean"
    decided-at: 2026-12-05T01:21:56Z
    decided-by: rule
---

# Review — 087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file

## Summary

The window since `80a7a139`, 087's last review, whose one code change is `cd16d9c2`, shared with 041. Read at the depth the operator chose on 2026-12-04, the shared-window rule of `.ductus/docs/agents/developing-ductus.md` (Sizing a review's parts): 087's `spec.md`, `plan.md`, `tasks.md` and `analysis.md`, `runtime/src/primitives/project_parts.rs` and `scripts/mutation/project-parts-087.py`, each whole, and the prior `review.md`, which this run replaces, for its `decisions:` list. The other 44 scope entries are listed unread: `cd16d9c2`'s code was read in depth by 041's review (42bad5bf), which found no MUST or SHOULD, and the rest are entries 087's last record carried unread, each owing no review of its own. One passes part ran all five passes over the five loaded rule files read whole, `AGENTS.md` from its Gotchas on and `specs/system.md`, which has no parts; one criteria part judged 21 criteria met, and AC10 was judged met on this run's mutation run, 117 of 117 mutants killed. Under 079's AC31 and AC32, which the operator applied on 2026-12-04, two defects in 087's code were fixed in the run, each with a test and a mutant: `index_links` read a link inside a one-line HTML comment, a real bug breaking the plan's *Linkage* decision, and `list_dir` read a parts directory under a parent that cannot be searched as absent (`QUAL-CLAIM-001`, low confidence, gone after the fix). Two stale plan claims were corrected; every other observation shows no bug and is waived by the rule or by its stored decision.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

25 of 332 commits in the window left a path to no spec.

22 of 22 acceptance criteria judged met.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

*None.*

## Low-confidence findings

*None.*

## Waived findings

*None.*

## Deferred findings

*None.*

## Acceptance criteria

- AC1 — met: check_artifact_size.rs test a_part_is_listed_under_its_project_file_with_its_state passes; framework/commands/plan.md, framework/reference/plan.md (Always read, name the parts read) and framework/commands/analyze.md (Scope Boundaries, step 17) direct reading every listed part.
- AC2 — met: check_artifact_size.rs test an_unreadable_part_is_unreadable_and_skipped_never_clean passes (state unreadable, in skipped); framework/reference/analyze.md Plan consistency 'How each runs' records the judgment unexamined for an unreadable part, never as no contradiction.
- AC3 — met: framework/reference/implement.md step 4 follows the parts the pointers name and says which were read; framework/reference/review.md reuse pass cross-references the parts and names them in the Summary.
- AC4 — met: check_artifact_size.rs test a_part_one_byte_over_is_reported_with_its_fix_and_one_at_the_threshold_is_not passes (101 over a 100 limit: project-part, SplitPart fix, path/size/threshold in message; 100 not reported); also M108 in the mutation list.
- AC5 — met: check_artifact_size.rs test a_staged_part_is_measured_on_its_index_copy_against_its_head_copy, tests/check_artifact_size_cli.rs (refused part exits 1; shrunk, unchanged, deleted exit 0) and tests/size_hook.rs a_commit_growing_a_part_past_the_limit_is_refused_and_one_shrinking_it_passes all pass.
- AC6 — met: project_parts.rs tests a_link_to_a_part_that_does_not_exist_is_a_missing_part and a_part_its_project_file_does_not_link_is_unlinked pass, check_artifact_size carries part-findings; framework/commands/analyze.md step 17 records each as Advisory family project-parts that holds no done, and analyze_tally.rs counts part-findings-count as advisory.
- AC7 — met: prune_project.rs test a_part_is_walked_after_the_four_files_and_an_apply_removes_its_entry passes; framework/commands/prune.md walks the parts and routes architecture to the part it belongs in. Routing to a part is host judgment in prose; the runtime test proves the walk and the removal, not the proposal.
- AC8 — met: check_artifact_size.rs a_project_with_no_parts_keeps_every_earlier_key_and_value (feature-only byte-identical, parts/part-findings empty) and prune_project.rs a_project_with_no_parts_keeps_every_earlier_key_with_the_parts_lists_empty pass; the read scope is command-source prose that adds a file only when the result lists a part, and no test asserts it.
- AC9 — met: framework/constitution.md: spec-phase tree has the `.ductus/docs/ {file}/` index line, drift-prevention routing names `.ductus/docs/agents/`, and the canonical-sources table has the 'project file's index and parts' row pointing at 087.
- AC10 — met: `scripts/mutation/run.py scripts/mutation/project-parts-087.py` in this run: 117 of 117 mutants killed, none survived or errored, so each named test fails with its behavior removed, M116 and M117 for this run's two fixes included
- AC11 — met: project_parts.rs tests a_markdown_file_directly_under_each_parts_directory_is_a_part_linked_or_not, a_non_markdown_file_in_a_parts_directory_is_neither_a_part_nor_a_finding and a_non_markdown_entry_that_is_a_link_leaving_the_project_is_unlisted_and_no_part pass; check_artifact_size.rs every_markdown_file_directly_under_a_parts_directory_is_measured_linked_or_not passes.
- AC12 — met: project_parts.rs tests a_markdown_file_in_a_subdirectory_of_a_parts_directory_is_nested, a_directory_under_docs_that_is_no_parts_directory_is_reported and the shared-constitution exemption tests pass; analyze.md step 17 records each part-findings entry as advisory.
- AC20 — met: project_parts.rs test a_markdown_file_directly_under_docs_is_not_a_part passes (not-a-part finding); recorded as advisory through analyze.md step 17 part-findings.
- AC13 — met: framework/commands/prune.md routes a procedure to `.ductus/docs/agents/`; specs/075 routing table row and framework/constitution.md drift-prevention routing both name `.ductus/docs/agents/`.
- AC19 — met: framework/bootstrap/ductus.md memory-routing block names `.ductus/docs/agents/` as a procedure's home; check_orphaned_references.rs test an_absent_parts_directory_named_itself_is_not_an_orphan reads that block and asserts it contains the path.
- AC14 — met: prune_project.rs tests a_preview_lists_the_candidate_and_the_search_for_its_referrers_writing_nothing (preview tree unchanged, i.e. declined writes nothing) and a_confirmed_move_writes_the_part_repoints_both_links_and_removes_the_file pass; moves.rs search/apply.
- AC15 — met: framework/migrations/report-project-file-links-into-docs.md (registered in framework/migrations.toml at 0.65.0) previews prune-project, reports each docs/ link naming /prune --project, writes nothing, and reports nothing with no link; the entry is prose with no automated test, judged by reading it against the spec.
- AC16 — met: resolve_constitutions.rs tests a_part_one_byte_over_the_limit_is_named_with_its_repository_as_the_fix, an_outward_part_and_an_unlistable_directory_are_not_measured and past_the_read_size_the_parts_are_in_the_file_with_their_count_inline pass; framework/commands/target.md step 4 reports each part with bytes, warning, and not measured for skipped entries.
- AC17 — met: resolve_constitutions.rs test a_checkout_without_parts_lists_none_and_an_unmeasured_call_reads_none passes and KINDS in project_parts.rs holds no constitution, so check_artifact_size lists none; framework/commands/target.md says the size is no /analyze finding.
- AC18 — met: Shipping commits (cd16d9c2, 14b08c48, 80a7a139) record both layouts' impact in their messages (claude-style and pi); checked git log --grep 087, 20 commits name claude-style.
- AC21 — met: framework/commands/prune.md 'Move proposals come first' precedes 'Judge each entry' and says a run ended after the proposals reports each entry not judged as not examined, never as kept, and the Report bullet repeats it; prose criterion, no test.
- AC22 — met: check_orphaned_references.rs tests an_absent_parts_directory_named_itself_is_not_an_orphan and a_missing_file_under_a_parts_directory_is_still_an_orphan pass, via compute -> project_parts::kind_of_dir.

## Observations

- bug — `index_links` read a link inside a one-line HTML comment as an index link, so a commented-out pointer linked its part or reported a missing one, against the plan's *Linkage* decision and its own doc comment; it now reads each kept line through `without_inline_comments` — `runtime/src/primitives/project_parts.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- other — the plan stated that `version` reads 0.64.0 and names the `ductus-v0.64.0` tag as present fact, while it reads 0.67.1; both now say what it read at the decision — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md` — **fixed** (decided by the rule)
- other — the plan's Affected Files listed `framework/bootstrap/govern.md` as a byte-identical copy of `ductus.md`, a stub since 049's AC14 that holds nothing 087 wrote; the row is removed — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md` — **fixed** (decided by the rule)
- other — `analysis.md`'s digest no longer matches the spec, plan and tasks it records — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md` — **waived**: no bug: a digest that no longer matches is how the record says an analysis is owed, and `check-review-gate` holds done until the analysis this review is followed by re-derives it (decided by the rule)
- other — a move leaves an inbound link written relative to a sibling directory dangling, since the referrer search matches the project-relative path literally — `runtime/src/primitives/prune_project/moves.rs` — `runtime/src/primitives/prune_project/moves.rs` — **waived**: A recorded decision, not a defect: `framework/commands/prune.md` (Move proposals) and 041's data model (*The search*) state the search is literal and a link written relative to another directory is not found, and the preview says so. (decided by the rule)
- bug — a link from a parts directory to an ancestor (`.ductus/docs/system/up -> ..`) walks the sibling parts directories, so a real part of another project file is reported as a `nested-file` of this one — `runtime/src/primitives/project_parts.rs` — `runtime/src/primitives/project_parts.rs` — **waived**: The walk ends, and the result is an advisory finding naming a path that is literally a markdown file under a subdirectory of the parts directory, as the spec's Integrity bullet defines one; only a layout holding a link to an ancestor shows it, and confining the walk to the parts directory's own tree is a design change, not a mechanical fix. (decided by the rule)
- convention — `is_project_artifact` in `runtime/src/primitives/mod.rs` keeps its own `under` closure, the same prefix test as `project_parts::in_dir` — `runtime/src/primitives/mod.rs` — `runtime/src/primitives/mod.rs` — **waived**: Pre-existing code of spec 081's, outside 087's change, which only replaced its bare `.ductus` literal with `DUCTUS_DIR`. (decided by the rule)
- other — `list_dir`'s per-entry `is_dir` still reads a stat error as not a directory, so under a parts parent that cannot be searched a stray directory goes unreported — `runtime/src/primitives/project_parts.rs` — **waived**: no bug: it is reachable only when the parent is already unsearchable, and then the same result names every parts directory in `unlisted`, so no result reads as clean (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/log.md`
- `.claude/commands/ductus/review.md`
- `.ductus/config.toml`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.gitattributes`
- `.githooks/pre-commit`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-log.md`
- `.pi/prompts/ductus-review.md`
- `README.md`
- `docs/configuration.md`
- `docs/rules.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
- `framework/commands/clarify.md`
- `framework/commands/fold.md`
- `framework/commands/log.md`
- `framework/commands/review.md`
- `framework/migrations.toml`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/implement.md`
- `framework/rules/observability-backend.md`
- `framework/rules/security-backend.md`
- `framework/templates/ci/adopter-generators.yml`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/README.md`
- `runtime/legacy-prose-commands.txt`
- `runtime/src/host.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/code_rule.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/commit_tag.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/installed_paths.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/prune_review.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/config_unknown_keys.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/fixtures/implement-basic/.govern.session.toml`
- `runtime/tests/fixtures/implement-basic/stdin.jsonl`
- `runtime/tests/fixtures/plan-basic/.govern.session.toml`
- `runtime/tests/fixtures/specify-basic/.govern.session.toml`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/plan-basic.jsonl`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/mcp.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/walker.rs`
- `scripts/audit/README.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/departures-bounded.py`
- `scripts/mutation/destination-checks.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-fold-write-spec-body-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/render-help.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-view-identity.py`
- `scripts/mutation/tool-loading.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/unreviewed-code-084.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-mutation-run.py`
- `scripts/tests/test-transitional-bootstrap-parity.sh`
- `specs/000-slash-commands/analysis.md`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/implement-stops-below-planned.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/spec.md`
- `specs/000-slash-commands/tasks.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/014-reclarify-backedge/analysis.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
- `specs/019-config-decisions/tasks.md`
- `specs/020-code-review/spec.md`
- `specs/021-runtime-boundary/review.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/apply-manifest-substitution-contract.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/parser-nested-list-continuation.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-canonicalize-paths.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/025-rule-opt-out/analysis.md`
- `specs/025-rule-opt-out/plan.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/025-rule-opt-out/spec.md`
- `specs/025-rule-opt-out/tasks.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/030-cross-service-references/plan.md`
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/spec.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/040-configurable-specs-dir/analysis.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/041-task-pruning/analysis.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/plan-records-the-design-as-it-stands.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/tasks.md`
- `specs/043-workflows-sunset/analysis.md`
- `specs/043-workflows-sunset/plan.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/046-scenario-open-question-visibility/tasks.md`
- `specs/048-govern-acquired-runtime/analysis.md`
- `specs/048-govern-acquired-runtime/plan.md`
- `specs/048-govern-acquired-runtime/review.md`
- `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
- `specs/048-govern-acquired-runtime/scenarios/pin-is-readable-when-acquisition-needs-it.md`
- `specs/048-govern-acquired-runtime/scenarios/release-halves-publish-together.md`
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/049-rename-govern-to-ductus/analysis.md`
- `specs/049-rename-govern-to-ductus/plan.md`
- `specs/049-rename-govern-to-ductus/review.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/049-rename-govern-to-ductus/tasks.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-hand-off-prompt-carries-the-closing-line.md`
- `specs/050-constitution/scenarios/artifacts-are-as-short-as-their-required-content.md`
- `specs/050-constitution/scenarios/reports-end-with-the-remaining-work.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/spec.md`
- `specs/056-bootstrap-archive-boundary-split/plan.md`
- `specs/056-bootstrap-archive-boundary-split/scenarios/the-walker-places-every-archive-half-section.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/analysis.md`
- `specs/057-analyze-artifact-and-record-relocation/plan.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/review.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/plan.md`
- `specs/064-pi-host-support/spec.md`
- `specs/065-configurable-source-repository/plan.md`
- `specs/065-configurable-source-repository/spec.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-supplied-summary-carries-the-loops-account.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/scope-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-cross-spec-impact-gate.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/070-performance-frontend-rules/analysis.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/spec.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/tasks.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/083-commit-attribution/analysis.md`
- `specs/083-commit-attribution/plan.md`
- `specs/083-commit-attribution/review.md`
- `specs/083-commit-attribution/spec.md`
- `specs/083-commit-attribution/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/uncommitted-paths-in-another-specs-directory.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

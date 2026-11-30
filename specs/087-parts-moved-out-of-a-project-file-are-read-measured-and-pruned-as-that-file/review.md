---
spec: 087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file
last-run: 2026-11-30T20:20:30Z
reviewed-against: 14b08c487e30fbbc9b5547a88c72c3771ae6bfce
diff-base: a66c818a1a6a315810acc79da08c04ad51c71d9b
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 7
scope: 48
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
  - runtime/src/primitives/project_parts.rs
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
  - runtime/src/session.rs
  - scripts/analyze/combine.py
  - scripts/mutation/exec-arguments.py
  - scripts/mutation/owner-reviews-067.py
  - scripts/mutation/run.py
  - scripts/mutation/stderr-warnings-022.py
  - scripts/stale-literals.sh
  - scripts/tests/test-analyze-scripts.py
  - scripts/tests/test-stale-literals.sh
excluded: 411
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
  waived: 2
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
---

# Review — 087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file

## Summary

Window `a66c818a` to `14b08c48`, base-source `last-review` (087's last review), over 087's reopening for AC22. 48 scope entries: the 46 resolved at the start, the 39 entries 087's last review left unread and the 7 this window changed (task 17's `runtime/src/primitives/check_orphaned_references.rs`, `scripts/mutation/project-parts-087.py` and `runtime/CHANGELOG.md`, and 087's `spec.md`, `plan.md`, `tasks.md` and `analysis.md`), then `runtime/src/primitives/project_parts.rs` and `.github/workflows/runtime.yml` once the run's own fixes joined them. 7 examined, each read whole by the passes part: `check_orphaned_references.rs`, `project-parts-087.py`, `framework/reference/analyze.md` and 087's four files. Unread, for the next review (41): the 38 other carried entries, under the reasons 087's last review recorded (generated copies, which `scripts/gen-claude-commands.sh --check` reports in sync with sources and `cmp` shows `govern.md` byte-identical to `ductus.md`; entries only a path sweep changed; large or shared files read at 087's own hunks then), none of which an 087 commit has changed since but `runtime/src/schema/descriptions.rs`, read at its changed `CHECK_ORPHANED_REFERENCES` constant whole; `runtime/CHANGELOG.md`, read at its `[Unreleased]` section, its released history being published notes; and the fix-round files, `project_parts.rs` read at `kind_of_dir`, `part_of` and `strays`, and `runtime.yml` at its changed comment. The read mode, this window's change whole and the carried entries left as recorded, and the split, one passes part running all five passes over all five loaded rule files (231,962 bytes, read whole) and two criteria parts, are the agent's recommendation, adopted by the operator, 2026-11-30. Seven rule files are judged by analysis alone, by their headers; no pass was skipped; `specs/system.md` names no part, so the reuse pass read none. No rule finding. Observations: three fixed by the rule (the parts-directory test written three times, now `project_parts::kind_of_dir`, read by `part_of`, the stray-directory finding and the exemption; the plan's "Not an impact on 027" bullet, which the declared impact had made false; the Cost sentence counting lost findings per directory rather than per line), one waived by the rule (a shared constitution's absent `.ductus/docs/constitution/` is not exempted, as AC22 scopes the exemption to a project file's parts directory), and the stored waiver on `is_project_artifact`'s `under` closure, matched and its issue checked still standing. Outside the scope, `.github/workflows/runtime.yml`'s comment on the `framework/bootstrap/ductus.md` trigger now names the new test that reads the memory-routing block. The passes, re-run over the whole fix diff, found nothing; mutants M5, M6, M15, M82, M112 and M113, re-anchored where the fix moved their code, are each killed, and every mutation list naming either changed file checks clean. The fix round's re-read, sent back once to read the spec and the changed functions whole, was clean. Criteria: all 22 judged individually against the code, driven on fixtures with the release binary built from `14b08c48`'s tree; AC8 against a binary built from `41d996f4`; AC10 on `scripts/mutation/project-parts-087.py` run whole in a worktree of `14b08c48` (113 of 113 killed), every `#[test]` 087's commits added under `runtime/` named by a killing mutant. Not driven: `/ductus`'s selection of pending migration entries behind AC15, and a separate declined move behind AC14, since declining makes no apply call and the preview wrote nothing. 087's analysis record predates AC22 and is owed before `done`.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

24 of 147 commits in the window no spec claimed.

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

- AC1 — met: release `check-artifact-size --project-files` over a system.md+part fixture lists the part (state measured, linked true); framework/commands/plan.md Scope Boundaries, framework/reference/plan.md Always read and framework/commands/analyze.md step 15 direct reading every listed part and naming them.
- AC2 — met: chmod 000 part gives state `unreadable` (no bytes) beside measured ones; framework/reference/analyze.md Plan consistency 'How each runs' records the judgment unexamined for it under artifact-unreadable, never as no contradiction.
- AC3 — met: framework/reference/implement.md step 4 and framework/reference/review.md Reuse and Quality passes say to read the parts the pointers name for the work and to say/name which parts were read.
- AC4 — met: fixture at threshold 1000: a 1001-byte part is in oversized (kind project-part, path, bytes, fix split-part, warning) and a 1000-byte part is not; tests in check_artifact_size pass.
- AC5 — met: git fixture `check-artifact-size --project-files --staged`: grown 1100->1200 rc=1, new 1050 part with no HEAD copy rc=1, shrunk 1100->1050 rc=0, unchanged rc=0; stderr names path, sizes and fix (staged_parts, is_refused).
- AC6 — met: fixture lists missing-part and unlinked-part in part-findings; framework/commands/analyze.md step 17 records each as Advisory family project-parts and analyze_tally.rs adds part-findings-count to advisory; exec test an_exec_analyze_records... passes.
- AC7 — met: fixture with specs/system.md index + part .ductus/docs/system/arch.md: release prune-project lists the part in part-files (part-of specs/system.md) and its entries after the four files; framework/commands/prune.md 'Moves' sends architecture to system.md or the part it belongs in (host judgment).
- AC8 — met: binary built from 41d996f4 vs HEAD release on a four-file fixture with no .ductus/docs/: feature-only check-artifact-size cmp byte-identical; project-files and prune-project keep every earlier key and value, new lists empty and counts 0 (move-candidates empty with no docs/ link).
- AC9 — met: framework/constitution.md has the `.ductus/docs/{file}/` tree line, drift-prevention routing 'a part of AGENTS.md in .ductus/docs/agents/', and the canonical-sources row for a project file's index and parts.
- AC10 — met: scripts/mutation/run.py scripts/mutation/project-parts-087.py whole in a HEAD worktree: 113 killed, 0 survived, 0 errored; 81 #[test] fns added by 087's 28 commits all named by a KILLED line (names are ';'-joined), 0 unproven.
- AC11 — met: fixture: unlinked agents/ag.md measured linked:false; notes.txt neither measured nor reported; symlink p.txt out of the project is skipped artifact-unreadable and symlink link.md is an unreadable part (list_dir in project_parts.rs).
- AC12 — met: fixture: nested-file for system/sub/n.md, not-a-parts-directory for .ductus/docs/sytem and for docs/constitution/ without a root constitution.md, which a root constitution.md exempts; analyze step 17 records them as advisory.
- AC20 — met: fixture: .ductus/docs/stray.md yields not-a-part finding in part-findings; analyze step 17 records every part-findings entry as advisory.
- AC13 — met: framework/commands/prune.md routes a procedure to a part under .ductus/docs/agents/; specs/075-.../spec.md routing row 'A procedure for one kind of task' and framework/constitution.md §drift-prevention routing both name .ductus/docs/agents/, no docs/ left as a procedure home.
- AC19 — met: framework/bootstrap/ductus.md memory-routing block says 'a procedure in a part under `.ductus/docs/agents/` or a skill'; govern.md is byte-identical (cmp).
- AC14 — met: fixture AGENTS.md -> docs/guide.md also linked by docs/notes.md: preview lists both referrers and move-search (files-searched 7) and writes nothing; apply with both confirmed wrote .ductus/docs/agents/guide.md, re-pointed both links, removed docs/guide.md, and rewrote the moved file's relative link to ../../../docs/other.md.
- AC15 — met: framework/migrations.toml entry report-project-file-links-into-docs (0.65.0) + its procedure: on a fixture with AGENTS.md -> docs/guide.md prune-project lists move-candidates [docs/guide.md from AGENTS.md] and every file sha and git status is unchanged afterward; fixtures with no docs link give move-candidates-count 0; a symlinked AGENTS.md reads outside-project (the procedure's not-checked case).
- AC16 — met: resolve-constitutions fixture (threshold 1000): parts lists each with bytes, 1001-byte part over-limit with warning naming the owning repo, unreadable part has no bytes, not-checked-out entry has no parts and the call continues; framework/commands/target.md step 4 reports them.
- AC17 — met: write_review/write_analysis call the unmeasured resolve_constitutions::run, project_parts gives a constitution checkout no findings, and interpreter test an_exec_analyze_records_no_finding_for_a_shared_constitutions_part passes.
- AC18 — met: every 087 commit shipping a command or runtime surface (e984e5dc, 9f46bdfb, 2551f5d4, 5d87f512, 5935e9cf, e7a71f5a, e672d428, 2086cf6e, a66c818a, 14b08c48) states its claude-style and pi impact in its message.
- AC21 — met: framework/commands/prune.md Project files: 'Move proposals come first' precedes the entry walk, says the operator may end the run after them, and the Report bullet names each entry not judged as not examined, never as kept.
- AC22 — met: release check-orphaned-references on an adopter-shaped AGENTS.md: .ductus/docs/agents/, system/, events/ and agents (no slash) with no directory give no finding; .ductus/docs/agents/missing.md, .ductus/docs/foo/ and .ductus/docs/sytem/ still do; unit tests pass.

## Observations

- convention: the parts-directory test `parts_dir(*kind) == dir` over `KINDS` is written three times, in `names_a_parts_directory` and in `project_parts`' `strays` and `part_of`, rather than once in the module that owns the enumeration — `runtime/src/primitives/check_orphaned_references.rs` — **fixed** (decided by the rule)
- other: the plan's "Not an impact on 027" bullet says no spec declares 027 in `cross-spec-impact:`, which 087's own spec now does — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md` — **fixed** (decided by the rule)
- other: the Cost section says a run loses one finding per absent parts directory a referrer names, while findings are per line, so one named on two lines loses two — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md` — **fixed** (decided by the rule)
- other: `.ductus/docs/constitution/`, a shared constitution's parts directory, is not exempted when absent, since AC22 exempts a project file's parts directory and that is no project file's — `runtime/src/primitives/check_orphaned_references.rs` — **waived**: AC22 and the plan's design scope the exemption to a project file's parts directory, and the code matches them: a shared constitution's parts directory is no project file's, is measured by `resolve-constitutions` and is never an `/analyze` finding (AC17), and no shipped text names it, so only a hand-written reference in a shared constitution's own repository reaches it, where the finding names the path precisely. (decided by the rule)
- convention: `is_project_artifact` in `runtime/src/primitives/mod.rs` keeps its own `under` closure, the same prefix test as `project_parts::in_dir` — `runtime/src/primitives/mod.rs` — **waived**: Pre-existing code of spec 081's, outside 087's change, which only replaced its bare `.ductus` literal with `DUCTUS_DIR`. (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/help.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/review.md`
- `.ductus/reference/prune.md`
- `.githooks/pre-commit`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.pi/prompts/ductus-help.md`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-review.md`
- `README.md`
- `docs/cross-service-references.md`
- `docs/runtime.md`
- `docs/slash-commands.md`
- `framework/bootstrap/configure/claude.md`
- `framework/commands/analyze.md`
- `framework/commands/help.md`
- `framework/commands/link.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/reference/implement.md`
- `framework/reference/prune.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/rust-toolchain.toml`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/process_waivers.rs`
- `runtime/src/primitives/prune_review.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/registry.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/cross_service.rs`
- `runtime/tests/derive_references_golden.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fixtures/cross-service-basic/checkouts/api/specs/003-user/scenarios/edge.md`
- `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md`
- `runtime/tests/fixtures/review-basic/specs/007-review/plan.md`
- `runtime/tests/fixtures/review-basic/specs/007-review/spec.md`
- `runtime/tests/golden/cross-service-targets.jsonl`
- `runtime/tests/golden/derive-generators/refs-branch-refs.md`
- `runtime/tests/golden/derive-generators/refs-directory-link.md`
- `runtime/tests/golden/derive-generators/refs-mistyped-file.md`
- `runtime/tests/golden/derive-generators/refs-no-feature-dir.md`
- `runtime/tests/golden/derive-generators/refs-scenario-link.md`
- `runtime/tests/golden/derive-generators/refs-unreachable-anchored-only.md`
- `runtime/tests/golden/derive-generators/refs-wrong-root-harvested.md`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/mcp.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/walker.rs`
- `scripts/analyze/analyze_lib.py`
- `scripts/analyze/briefs.py`
- `scripts/analyze/check.py`
- `scripts/analyze/detect.py`
- `scripts/analyze/record.py`
- `scripts/analyze/scenario-brief.md`
- `scripts/analyze/split.py`
- `scripts/audit/promotion-coverage.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-governing-size.sh`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departure-waivers.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/scenarios/a-done-stop-says-the-request-is-not-built.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/target-clear-flag.md`
- `specs/000-slash-commands/spec.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/003-bootstrap-automation/plan.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/spec.md`
- `specs/007-govern-workflow/tasks.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/spec.md`
- `specs/012-multi-agent-govern/scenarios/settings-template-bash-allowlist.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/012-multi-agent-govern/tasks.md`
- `specs/013-text-first-artifacts/plan.md`
- `specs/013-text-first-artifacts/scenarios/criterion-identifiers.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/016-cross-cutting-rules/plan.md`
- `specs/016-cross-cutting-rules/spec.md`
- `specs/017-derive-dont-ask/data-model.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/019-config-decisions/spec.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/plan.md`
- `specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md`
- `specs/020-code-review/scenarios/waiver-expiry.md`
- `specs/020-code-review/spec.md`
- `specs/020-code-review/tasks.md`
- `specs/021-runtime-boundary/plan.md`
- `specs/021-runtime-boundary/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md`
- `specs/022-deterministic-runtime/scenarios/append-primitive-marker-normalization.md`
- `specs/022-deterministic-runtime/scenarios/ask-consolidation.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/coverage-expansion-primitives.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
- `specs/022-deterministic-runtime/scenarios/parser-walker-conventions.md`
- `specs/022-deterministic-runtime/scenarios/resolve-references-cli-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/routing-ranks-by-claimed-path.md`
- `specs/022-deterministic-runtime/scenarios/runtime-review-019-hardening.md`
- `specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/write-session-primitive.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
- `specs/024-rule-loader/plan.md`
- `specs/024-rule-loader/spec.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/plan.md`
- `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/027-bootstrap-migration-registry/tasks.md`
- `specs/029-bootstrap-runtime-autowire/plan.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/archive-fetch-direct-codeload.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/project-inputs-asked-once.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/runtime-probe-parity-audit.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/state-a-deterministic-path-forcing.md`
- `specs/029-bootstrap-runtime-autowire/spec.md`
- `specs/029-bootstrap-runtime-autowire/tasks.md`
- `specs/030-cross-service-references/analysis.md`
- `specs/030-cross-service-references/data-model.md`
- `specs/030-cross-service-references/plan.md`
- `specs/030-cross-service-references/review.md`
- `specs/030-cross-service-references/scenarios/malformed-and-scenario-links-are-reported.md`
- `specs/030-cross-service-references/scenarios/referenced-service-spec-root.md`
- `specs/030-cross-service-references/scenarios/registration-writes-through-a-primitive.md`
- `specs/030-cross-service-references/scenarios/unreachable-services-keep-their-entries.md`
- `specs/030-cross-service-references/spec.md`
- `specs/030-cross-service-references/tasks.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/tasks.md`
- `specs/039-reliability-backend-rules/plan.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/tasks.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/040-configurable-specs-dir/scenarios/command-prose-resolves-spec-root.md`
- `specs/040-configurable-specs-dir/spec.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/scenarios/prune-walks-the-project-files.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/044-relocate-constitution-under-govern-directory/plan.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/047-analyze-findings-durability/plan.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-record-freshness.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-run-durability.md`
- `specs/047-analyze-findings-durability/spec.md`
- `specs/048-govern-acquired-runtime/data-model.md`
- `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
- `specs/048-govern-acquired-runtime/scenarios/pin-is-readable-when-acquisition-needs-it.md`
- `specs/048-govern-acquired-runtime/scenarios/pointer-follows-the-store.md`
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-canonical-source-is-pointed-at-not-copied.md`
- `specs/050-constitution/scenarios/a-decision-is-attributed-to-whoever-made-it.md`
- `specs/050-constitution/scenarios/a-declared-cross-spec-impact-gates-done.md`
- `specs/050-constitution/scenarios/a-primitive-is-probed-in-a-local-clone.md`
- `specs/050-constitution/scenarios/a-retired-filename-leaves-a-decision-record.md`
- `specs/050-constitution/scenarios/adopter-practices-classified-for-promotion.md`
- `specs/050-constitution/scenarios/findings-route-by-scope.md`
- `specs/050-constitution/scenarios/knowledge-routes-by-population-not-by-kind.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/052-spec-supersession-and-consolidation/scenarios/stranded-session-after-removal.md`
- `specs/052-spec-supersession-and-consolidation/tasks.md`
- `specs/054-remove-supersession/plan.md`
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/spec.md`
- `specs/055-shared-constitution/tasks.md`
- `specs/056-bootstrap-archive-boundary-split/tasks.md`
- `specs/057-analyze-artifact-and-record-relocation/data-model.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/analysis.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/scenarios/rule-judging-runs-from-repo-scripts.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/scenarios/the-bridge-closes-its-server-at-shutdown.md`
- `specs/064-pi-host-support/spec.md`
- `specs/064-pi-host-support/tasks.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-commit-after-the-scope-was-resolved-refuses-the-write.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-multi-number-renumber-is-one-rewrite.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-renamed-file-contributes-its-rewrites.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-review-states-what-it-read.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-base-includes-the-transition-commit.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-staleness-on-done-specs.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-cross-spec-impact-gate.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/068-api-backend-rules/tasks.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/tasks.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/tasks.md`
- `specs/072-governing-documents-stay-within-one-read/plan.md`
- `specs/072-governing-documents-stay-within-one-read/spec.md`
- `specs/073-decided-rule-departures-are-recorded/plan.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/073-decided-rule-departures-are-recorded/spec.md`
- `specs/073-decided-rule-departures-are-recorded/tasks.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/tasks.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/077-security-cross-rules/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/082-rule-assessments-converge-across-runs/tasks.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/review-owed-on-a-done-spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/tasks.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/review.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/analysis.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/review.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/088-rule-judgments-cost-only-what-changed/tasks.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/analysis.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/README.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

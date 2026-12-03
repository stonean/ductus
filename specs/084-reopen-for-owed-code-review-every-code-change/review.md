---
spec: 084-reopen-for-owed-code-review-every-code-change
last-run: 2026-12-03T20:25:53Z
reviewed-against: f2b0746bdb75d88bec67667c3271fa83771563b2
diff-base: c826dfd448c05fc31ca2387d6623e8a3e31e674c
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 2
scope: 33
unread:
  - framework/bootstrap/ductus.md
  - framework/bootstrap/govern.md
  - framework/reference/audit.md
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/mod.rs
  - runtime/src/main.rs
  - runtime/src/primitives/check_artifact_size.rs
  - runtime/src/primitives/check_artifacts.rs
  - runtime/src/primitives/check_review_gate.rs
  - runtime/src/primitives/commit_attribution.rs
  - runtime/src/primitives/compute_review_scope.rs
  - runtime/src/primitives/dashboard.rs
  - runtime/src/primitives/derive_references.rs
  - runtime/src/primitives/measure_reopenings.rs
  - runtime/src/primitives/mod.rs
  - runtime/src/primitives/write_analysis.rs
  - runtime/src/primitives/write_review.rs
  - runtime/src/primitives/write_review/
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
  - runtime/tests/
  - runtime/tests/mcp.rs
  - scripts/mutation/commit-counts.py
  - scripts/mutation/scope-attribution.py
  - specs/008-*
  - specs/018-*
  - specs/079-review-and-analysis-work-converges/spec.md
  - specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md
  - specs/084-reopen-for-owed-code-review-every-code-change/analysis.md
  - specs/084-reopen-for-owed-code-review-every-code-change/plan.md
  - specs/084-reopen-for-owed-code-review-every-code-change/spec.md
excluded: 172
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 33baf4c643bd116e563c46d2caecad4965c259bd2d1f40c752a6f93d1a9669e5
  scenarios/review-owed-on-a-done-spec.md: 6b337ca146ecc499306629720e7c47481fa8caeb70696693ba6b01bb7de09790
  scenarios/uncommitted-paths-in-another-specs-directory.md: 2dd85ac9a33ec6e8372353c4ec35a5c4ee30c93bcb868d317f016f136ec14978
criteria-judged: 23
criteria-met: 23
criteria-verdicts:
  - label: AC1
    digest: fd86aed91f61a8973a1d90ca6b7bb59c80306766b9138a4c59567b4315188f6d
  - label: AC2
    digest: ce1d0dc7699fad02962337e2cad8c3810de4663de5629e9c87128175abfcbc6e
  - label: AC3
    digest: 6d91a28115a4f57c664da545ebf96aa1dabe18df2ab54766be296b866963e416
  - label: AC4
    digest: 493e30d6130a2ae56e2f3720a53938699a91126e42e1cd80e239586a1904ae71
  - label: AC5
    digest: 3f4de126fcb8a464b14a22f808fac97e734f53051d1899a78fcc2eeab9d073df
  - label: AC6
    digest: 0419595a1023f3aede7091ba720dbc6ed0fbe68d4567a2cc667a1cff88d021f0
  - label: AC14
    digest: 28ae177c20239ba55d9439b876dde890878f46daa8e391382c47ecb09ee02844
  - label: AC7
    digest: df4eeb41d531f3639d9f74f2a4512a96fb6f810889194bb2a608f87c4af23f1a
  - label: AC8
    digest: c3406bf611c2b0f8b211e4f8aab1d135dfaaa0d4da812fa9450419cf5fa941e3
  - label: AC9
    digest: 25c2f246b0a2b085325604e503bd98e47a891d9b21c4f2f83475bbcb58b07ee7
  - label: AC15
    digest: a169366f6b370723c9ff32b8528a6eb5ca01a8b7f2df55ad5c247814795af263
  - label: AC16
    digest: 58e168bb7fe676632485e452e0c864c484ee4d0b229553fdeb1da987f280088c
  - label: AC17
    digest: b90acd4eb438e69c36928c1665500662487ac1536d7bca471a35ebbc48cbd17c
  - label: AC10
    digest: 93627e8165c0b53a73a02f01069e906d2fba836ea967097f240763fae92b4cc3
  - label: AC11
    digest: 76b6363841e5e61932dfb382a17bb17ae55441df47f8f300e66cca9802af77e2
  - label: AC12
    digest: 9c56c7e4e48a813945b024e93d28866fd6d85071a0432298b2625e63de40aa78
  - label: AC18
    digest: 887304e4b683c27660ba10f294a993a55423bd3b3d0573b52c8a10eae5b868c1
  - label: AC13
    digest: 82f1266d5a2a966b7b5c620217d2ea40859ea4a979e091c0ee616c15604e4cac
  - label: AC19
    digest: 84234bace105c99e23fd17fe6ac0584574a7b28b5428cf47f45c9a0581f865f9
  - label: AC20
    digest: 619624285f8a9177cf91d551ae8afecd8e10a044e9f4f79b00c4da800537faa5
  - label: AC21
    digest: 35991e80a7a7f4d32d14d7ccb1ab71b3cf101214e576e1851577cb0a3a87f2c1
  - label: AC22
    digest: 688f59da56f8130ee6d9cc3081adb90fd89106776747278adcf6ceecff744dac
  - label: AC23
    digest: eb2d069088bfcafafa7a913ccd8a9fae1cb7f23b7826f900ca4dd218fbcfb233
blocking: false
dispositions:
  fixed: 2
  deferred: 0
  waived: 5
  undispositioned: 0
decisions:
  - key: "convention: `framework/commands/fold.md` step 10 resets an upstream spec already `in-progress` that the fold did not reopen — `framework/commands/fold.md`"
    outcome: waived
    reason: AC19 governs a `done` upstream spec; resetting an `in-progress` one's review on a fold is the behavior the plan keeps from before 084
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: a groom spec edit adding an open question to a `done` spec leaves it `done` — `framework/commands/groom.md`"
    outcome: waived
    reason: "not 084's change: §spec-lifecycle's edge to `draft` is `/amend`'s, and `/ductus:analyze` reports a `done` spec's open question"
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "convention: AC23's text omits that an uncommitted path stays when a commit of the spec's own changed it — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`"
    outcome: waived
    reason: AC23 states a necessary condition the code meets, and `COMPUTE_REVIEW_SCOPE` states the own-commit clause; rewording a criterion is not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `project`, the project record's `spec`, is not refused as a feature directory name — `runtime/src/primitives/review_subject.rs`"
    outcome: waived
    reason: §numbering gives every feature directory a number, and `ReviewSubject::resolve` accepting an unnumbered one predates 084; refusing it changes how such directories resolve, not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `check_unreviewed_code::unreviewed_push` repeats `fix_rounds::re_reads_off`'s config-read steps — `runtime/src/primitives/check_unreviewed_code.rs`"
    outcome: waived
    reason: a shared reader would refactor 078's `re_reads_off`, outside 084's change, and is not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `framework/bootstrap/hooks/ductus-pre-push` copies `ductus-pre-commit`'s `probe` and `installed_version` — `framework/bootstrap/hooks/ductus-pre-push`"
    outcome: waived
    reason: sharing them needs a third shipped file and its manifest row, not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: no test covers the adopter CI template's step on a subject it cannot examine — `scripts/tests/test-done-spec-owed-work.sh`"
    outcome: waived
    reason: a shallow-clone fixture is new authoring, not a mechanical fix; the step's `sed` was checked against a real shallow report
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: the shipped pre-push hook's too-old-runtime halt, version echo and watchdog have no fixture — `scripts/audit/adopter-shell-behavior.sh`"
    outcome: waived
    reason: new fixtures are authoring, not a mechanical fix; AC8's cases each have one
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: no unit test pins that `measure-reopenings` reads a reopening's start and closing commits for owed work — `runtime/src/primitives/measure_reopenings.rs`"
    outcome: waived
    reason: new fixtures are authoring, not a mechanical fix; the code reads both commits and AC16's fixtures prove both directions
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: the status count's test holds one not-examined subject, so joining several is unproved — `runtime/src/primitives/check_unreviewed_code.rs`"
    outcome: waived
    reason: a new fixture is authoring, not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "perf: `dashboard` walks history twice, once for reopenings and once for unreviewed code — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: AC9 requires the count on every `/ductus:status` run; measured at 3.8 s, an upper bound, over 5,115 commits
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `COMPUTE_REVIEW_SCOPE`'s summary in `ductus -h` is cut inside its opening parenthetical — `runtime/src/schema/descriptions.rs`"
    outcome: waived
    reason: the cut predates 084, and restructuring a 6,300-byte opening sentence is not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `framework/reference/analyze.md`'s suggested fix for a dead criterion path unticks or corrects with no owner question — `framework/reference/analyze.md`"
    outcome: waived
    reason: analyze's rule fixes only mechanical observations, so it unticks no criterion itself, and a renamed path's correction is §drift-prevention's mechanical sweep, allowed on a ticked criterion
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `dashboard`'s `unreviewed-code.reason` stays inline whole, so on a shallow checkout with a small `[artifacts] read-size-bytes` the payload passes the bound — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: "`DASHBOARD` moves the lists it names past the bound and promises no total size, and 084's `data-model.md` specifies `reason` naming each subject; the view, which promises a bound, now cuts the row"
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "bug: /ductus:review's Claude Code ToolSearch line omits check-unreviewed-code, which a project review (`--project`, and the last run of `--all`) calls at its step 1, so a session following the line has that deferred tool unloaded when the call is made (source: `framework/commands/review.md`) — `.claude/commands/ductus/review.md`"
    outcome: waived
    reason: "the `select:` line is derived from numbered steps (spec 080's `step_tools`), and naming `check-unreviewed-code` in step 1 puts a second primitive in a step, a shape 022's task 72 retired: a change to that derivation, not a mechanical fix; a host loads the tool with its own `ToolSearch`"
    decided-at: 2026-12-02T01:21:48Z
    decided-by: rule
  - key: "convention: the review command's description and the generated help table row say review 'blocks done on MUST violations', while the constitution and AGENTS.md also hold done on an unwaived SHOULD and the command's own body adds a criterion judged not met (sources: `framework/commands/review.md`, `scripts/gen-help-tables.sh`) — `.claude/commands/ductus/review.md`"
    outcome: waived
    reason: the description names the record's main blocking trigger, the command body states the whole rule and the SHOULD hold is the completion gate's; rewording a description every host lists is not a mechanical fix
    decided-at: 2026-12-02T01:21:48Z
    decided-by: rule
---

# Review — 084-reopen-for-owed-code-review-every-code-change

## Summary

Review of 084 over c826dfd4, its last review (base-source last-review), at the depth the owner chose, change in depth (the agent's recommendation, adopted by the operator, 2026-12-03): the window's one 084 change is 350d76e3, which drops two notes from the fold reference. One subagent ran all five passes over framework/reference/fold.md and .ductus/reference/fold.md, each read whole (5,894 and 5,885 bytes), beside the five loaded rule files read whole (232,248 bytes), and found nothing; it confirmed that 051's AC24 and AC25 state the behaviour since 084, that no live artifact depends on the removed notes, and that the installed copy is scripts/gen-claude-commands.sh's substitution of its source. examined counts those 2, and the other 31 scope entries are carried unread for 084's next review. The scope first came to 59 entries, 26 of them, `011-*` to `083-*`, carried unread from the 2026-12-02 record: plan.md's Affected Files abbreviated each path after a cell's first entry, which compute-review-scope reads from the project root, so they matched no file. The run expanded all 90 abbreviated entries to full paths, by rule; with the plan fixed the scope resolves to 33 and adds no entry, as a clone measured before the fix. Three criteria parts judged all 23 criteria met, running each criterion's tests (the cargo test filters check_owed_work, check_unreviewed_code, compute_review_scope, write_review::project_record, fix_rounds, measure_reopenings, check_artifact_size, check_artifacts, merge_permissions, pipeline_view and mechanical_sweep; scripts/audit/adopter-shell-behavior.sh; scripts/tests/test-done-spec-owed-work.sh), and AC20 by running framework/migrations/project-review-record.md's steps with the release build at 6d9fe13a on a scratch adopter. The done_upstream test helper's doc in compute_review_scope.rs said a fold into a done spec reopens it unconditionally, and was corrected by rule. Five stored waivers on files the passes left unread still hold, each checked against its file, and were fired again; the one on 026's family-27 scenario was dropped, as no plan entry or 084 commit names that file. reviewed-against is f2b0746b because two 081 commits outside this scope landed during the run.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

21 of 103 commits in the window left a path to no spec.

23 of 23 acceptance criteria judged met.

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

- AC1 — met: framework/constitution.md §spec-lifecycle: 'Backward via owed code' reopens a done spec exactly while tasks.md holds an unchecked box or spec.md an unticked criterion, never from an edit's diff; 'Backward via new questions' keeps the edge to draft; /review's untick or deferral to the spec's own work is the one status it writes on the spec it reviews; no third back-edge or correction or mechanical class remains
- AC2 — met: runtime/src/primitives/check_owed_work.rs `run` is the one primitive framework/commands/{amend,groom,fold,prune}.md call; test only_an_added_criterion_or_an_appended_task_makes_a_done_spec_owe_work holds a scenario, data-model, prose or other-file edit at owes false and an added criterion or appended task at owes true (cargo test --lib check_owed_work, 12 passed)
- AC3 — met: framework/commands/review.md step 7.3 and framework/commands/amend.md's criterion route ask the owner which side is correct before changing either, decide and say so for the commit when told to, and keep a code-correct criterion ticked with its text corrected and the spec done; framework/reference/review.md §Criteria step agrees
- AC4 — met: runtime/src/primitives/check_unreviewed_code.rs `check_at`; tests a_done_specs_code_and_unclaimed_code_are_reported_and_an_open_specs_is_not, a_path_an_in_progress_spec_also_claims_passes, a_shallow_history_names_each_subject_it_cannot_place and an_unreadable_status_or_record_is_not_examined keep none, found and not-examined distinct (32 passed)
- AC5 — met: framework/commands/review.md steps 1 and 7.1 to 7.3 run the passes and the criteria step on a done spec; 7.3 and 10 reopen through check-owed-work and set-status only on an untick or a deferral to the spec's own work; step 10 puts each MUST or SHOULD on a done spec to the operator; a ticked criterion judged not met goes through AC3
- AC6 — met: runtime/src/primitives/write_review/project_record.rs tests write specs/review.md with spec: project, no reviewed-digest or criteria fields, and refuse a criteria argument (11 passed); compute_review_scope.rs test an_unclaimed_commit_leaves_every_window lists unclaimed paths in excluded and out of both open specs' scopes
- AC14 — met: runtime/src/primitives/fix_rounds.rs `round_paths` leaves out the subject's record path; runtime/tests/fix_rounds.rs a_project_reviews_rounds_leave_out_its_record_and_what_a_spec_claims gives an empty round for a write to specs/review.md alone (4 passed)
- AC7 — met: compute_review_scope.rs tests a_reopen_keeps_the_code_committed_while_done_in_the_window, an_unreviewed_done_spec_starts_at_the_commit_that_set_it_done and an_unreviewed_spec_added_as_done_starts_at_the_commit_that_added_it; check_unreviewed_code.rs an_unreviewed_done_spec_reports_its_code_after_the_commit_that_set_it_done reports after.rs and not before.rs
- AC8 — met: framework/bootstrap/hooks/ductus-pre-push and the pre-push stub pass check-unreviewed-code's status; scripts/audit/adopter-shell-behavior.sh check_pre_push drives an absent key, warn, an invalid value, an unparseable config, a deleted ref, a shallow clone under block and warn, and no runtime (exit 0); runtime/tests/check_unreviewed_code_cli.rs 8 passed
- AC9 — met: framework/templates/ci/adopter-generators.yml step 'No code is left unreviewed' over fetch-depth: 0, its status the step's and a ::warning:: per path under warn; scripts/tests/test-done-spec-owed-work.sh cases D, G, H and I pass; runtime/src/primitives/pipeline_view.rs renders the Unreviewed code: line on every /status run (pipeline_view tests passed)
- AC15 — met: adopter-generators.yml 'Done specs owe no work' and scripts/audit/done-spec-criteria.sh (check-owed-work --all) each fail naming the unchecked box or unticked criterion and pass without it: scripts/tests/test-done-spec-owed-work.sh cases A to F, 13 PASS, exit 0
- AC16 — met: runtime/src/primitives/measure_reopenings.rs `held_owed_work` and `never_owed_count`; tests never_owed_counts_each_closed_reopening_that_held_no_work and without_a_start (judged neither way), and runtime/tests/measure_reopenings.rs end to end (58 and 4 passed)
- AC17 — met: check_unreviewed_code.rs `at` and `since`; tests since_counts_the_first_parent_commits_reporting_code (3 walked, 2 reporting, a branch's own commits not counted) and the_check_at_a_commit_reads_nothing_from_head_or_the_disk, and the CLI's since_counts_on_the_cli
- AC10 — met: framework/constitution.md §bug-handling's decision tree item 4 adds a scenario only when the requirement needs more precision and says a fix to code an existing criterion describes is reviewed without one
- AC11 — met: the sweep-target set searched by token and by meaning, each candidate paragraph read, runtime/CHANGELOG.md's Unreleased section empty: no live artifact states an edit's diff reopens a done spec; the sites that read otherwise are dated decision records or rejected alternatives (022's scenario a-path-argument-resolves-inside-its-base, 067's plan and spec)
- AC12 — met: the runtime serves no classify-spec-edit (the CLI reports an unrecognized subcommand; absent from runtime/src and framework/runtime-tools.txt); merge_permissions::RETIRED_ALLOW revokes mcp__ductus__classify-spec-edit (merge_permissions tests passed); mechanical_sweep.rs's module doc names freshness_of and review_freshness
- AC18 — met: runtime/src/primitives/check_artifact_size.rs DONE_RULE reopens a done spec only for a fix leaving an unchecked box or an unticked criterion; test a_done_specs_warning_states_the_owed_work_rule_once (69 passed)
- AC13 — met: 084's pipeline changes land in the runtime, framework/bootstrap/ (hooks, ductus.md, ductus-procedure.md, configure/claude.md), framework/commands/, framework/reference/, framework/constitution.md, framework/templates/ci/, framework/migrations/ and framework/migrations.toml, all in the tag's archive, and runtime-release.yml stages install.sh; .githooks/, scripts/ and the workflows add only this repository's own checks
- AC19 — met: framework/commands/fold.md steps 9 and 10 and framework/reference/fold.md §Reopening a done upstream spec set in-progress and invalidate the review only when check-owed-work reports owed work, a body-edit fold adding neither leaving the spec done with its record; check-unreviewed-code reports under the upstream spec the code a staging spec folded below done brought
- AC20 — met: framework/migrations/project-review-record.md and its framework/migrations.toml entry, run on a scratch adopter with the release build at 6d9fe13a: the seed is written, check-unreviewed-code names done spec 001-a with 1 path, .ductus/config.toml stays byte-identical, a second seed keeps the record byte-identical, and the check at the seed's commit reports none of its files
- AC21 — met: framework/reference/analyze.md §Scenario open questions: --fix reverts nothing for the finding, which stays blocking with its two exits; check-review-gate blocks done on an unresolved scenario question; analyze step 19, review step 10 and the implement reference reopen a done spec on a deferral only when check-owed-work reports owed work
- AC22 — met: runtime/src/primitives/check_artifacts.rs `check_task_consistency`; tests a_repeated_task_number_yields_blocking_finding and task_numbers_out_of_order_yield_no_finding (passed)
- AC23 — met: compute_review_scope.rs `in_other_spec_directories` and `held_elsewhere`; tests an_uncommitted_path_in_another_specs_directory_leaves_the_scope, an_uncommitted_path_another_open_plan_holds_leaves_the_scope_and_owes_no_review and an_uncommitted_path_no_other_open_plan_holds_alone_joins_and_owes_a_review (compute_review_scope 178 passed)

## Observations

- convention: AC23's text omits that an uncommitted path stays when a commit of the spec's own changed it — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: AC23 states a necessary condition the code meets, and `COMPUTE_REVIEW_SCOPE` states the own-commit clause; rewording a criterion is not a mechanical fix (decided by the rule)
- other: no unit test pins that `measure-reopenings` reads a reopening's start and closing commits for owed work — `runtime/src/primitives/measure_reopenings.rs` — **waived**: new fixtures are authoring, not a mechanical fix; the code reads both commits and AC16's fixtures prove both directions (decided by the rule)
- perf: `dashboard` walks history twice, once for reopenings and once for unreviewed code — `runtime/src/primitives/dashboard.rs` — **waived**: AC9 requires the count on every `/ductus:status` run; measured at 3.8 s, an upper bound, over 5,115 commits (decided by the rule)
- other: `COMPUTE_REVIEW_SCOPE`'s summary in `ductus -h` is cut inside its opening parenthetical — `runtime/src/schema/descriptions.rs` — **waived**: the cut predates 084, and restructuring a 6,300-byte opening sentence is not a mechanical fix (decided by the rule)
- other: `dashboard`'s `unreviewed-code.reason` stays inline whole, so on a shallow checkout with a small `[artifacts] read-size-bytes` the payload passes the bound — `runtime/src/primitives/dashboard.rs` — **waived**: `DASHBOARD` moves the lists it names past the bound and promises no total size, and 084's `data-model.md` specifies `reason` naming each subject; the view, which promises a bound, now cuts the row (decided by the rule)
- convention: 90 Affected Files entries abbreviated a path to its file name after the cell's first entry, which `compute-review-scope` reads as a project-root path; 26 of them, `011-*` to `083-*` for `specs/`, matched no file and sat in this review's scope as carried unread entries; each now names its full path — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **fixed** (decided by the rule)
- convention: the `done_upstream` test helper's doc said a fold into a `done` spec reopens it, which since 084 holds only when the fold leaves owed work; it now says a fold that reopens it starts its window at the fold — `runtime/src/primitives/compute_review_scope.rs` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/analyze.md`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/review.md`
- `.gitattributes`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-analyze.md`
- `README.md`
- `docs/configuration.md`
- `docs/rules.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/reference/analyze.md`
- `framework/reference/clarify.md`
- `framework/reference/review.md`
- `framework/rules/security-backend.md`
- `framework/templates/ci/adopter-generators.yml`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/legacy-prose-commands.txt`
- `runtime/src/host.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/schema/config_keys.rs`
- `scripts/audit/README.md`
- `scripts/audit/check-zero.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-transitional-bootstrap-parity.sh`
- `specs/000-slash-commands/analysis.md`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/spec.md`
- `specs/000-slash-commands/tasks.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
- `specs/019-config-decisions/tasks.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/025-rule-opt-out/analysis.md`
- `specs/025-rule-opt-out/plan.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/025-rule-opt-out/spec.md`
- `specs/025-rule-opt-out/tasks.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/030-cross-service-references/plan.md`
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/spec.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/040-configurable-specs-dir/plan.md`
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
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/spec.md`
- `specs/056-bootstrap-archive-boundary-split/plan.md`
- `specs/056-bootstrap-archive-boundary-split/scenarios/the-walker-places-every-archive-half-section.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/064-pi-host-support/plan.md`
- `specs/064-pi-host-support/spec.md`
- `specs/065-configurable-source-repository/plan.md`
- `specs/065-configurable-source-repository/spec.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/070-performance-frontend-rules/analysis.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/review.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/review.md`
- `version`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md` — left out of fix round 1

## Unexamined governance

*None.*

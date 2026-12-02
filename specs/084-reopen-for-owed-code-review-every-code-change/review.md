---
spec: 084-reopen-for-owed-code-review-every-code-change
last-run: 2026-12-02T01:21:48Z
reviewed-against: 87418aa876f58c84c3b60c026039a00dadc07131
diff-base: d83b4b24d9644a5a4c1d3dbf06a6e2512678537b
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 69
scope: 123
unread:
  - 011-*
  - 013-*
  - 014-*
  - 016-*
  - 020-*
  - 022-*
  - 023-*
  - 026-*
  - 030-*
  - 035-*
  - 041-*
  - 046-*
  - 047-*
  - 049-*
  - 050-*
  - 051-*
  - 054-*
  - 057-*
  - 063-*
  - 066-*
  - 067-*
  - 073-*
  - 079-*
  - 080-*
  - 081-*
  - 083-*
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
excluded: 136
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
  fixed: 15
  deferred: 0
  waived: 9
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
  - key: "convention: the scenario's Behavior says Family 27 reports a done spec's unchecked acceptance criteria only; since 084 the family goes through check-owed-work --all and also reports an unchecked tasks.md box and a spec it could not judge — `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`"
    outcome: waived
    reason: the Behavior's list is a subset of what Family 27 reports, so the scenario is not violated, and widening a scenario's Behavior is a requirement edit, not a mechanical fix
    decided-at: 2026-12-02T01:21:48Z
    decided-by: rule
---

# Review — 084-reopen-for-owed-code-review-every-code-change

## Summary

Review of 084 over d83b4b24, its last review (base-source last-review): 118 entries came carried unread from the 2026-11-30 run, which read 5 of 123, and the operator chose to read everything owed: entries up to 95 KB whole, larger ones at the hunks of 084's own commits since 096265ef, the 2026-11-30 run's base. Seven subagents ran all five passes over 85 entries at b6c43d6f, each reading the five loaded rule files whole (231,962 bytes) and handing back the bytes read of every file, and an eighth judged all 23 criteria met, running the tests each names in a clone. 083's 87418aa8 then changed 10 scope paths after the passes read them, so the record is against 87418aa8 and lists those paths in unread. examined counts the 69 entries read whole and unchanged since. unread holds 54: the 10 paths 87418aa8 moved; the entries read only at 084's hunks; 11 files over 95 KB no 084 commit changed since 096265ef (framework/bootstrap/ductus.md and govern.md, interpreter/mod.rs, main.rs, check_artifact_size.rs, check_artifacts.rs, dashboard.rs, derive_references.rs, measure_reopenings.rs, primitives/mod.rs, write_analysis.rs); 30 pattern or directory entries; and framework/reference/audit.md, which this run's fix brought into scope. No MUST or SHOULD fired. Of 24 observations, 15 were fixed in the run, 14 by the rule as chores and 061's AC15 by the operator's decision that the code is correct (its citation moved to developing-ductus.md §Cutting a release); 3 were waived by the rule; and 6 matched stored decisions, 5 of them re-fired on files this run did not read whole, where their issue still stands. Two stored decisions expired: 086's first-review ownership now reads a done spec's code committed before a reopen, and the CI template's pin moved to 0.65.1. The host re-checked each fix's diff and ran the affected modules' tests (check_review_gate, append_question, check_stuck, the MCP suite), the whole suite and mutant M369, and the one fix round was re-read by an independent agent and came back clean. Three observations name files outside the scope and are recorded nowhere: 081's spec.md omits the directory exception (its claim is about code, which that exception does not reach); AC20's fixture-adopter proof is a host procedure exercised ad hoc on scratch adopters; AC3, AC5 and AC19's host steps have no automated test beyond the exec walker's done-spec case.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

13 of 125 commits in the window left a path to no spec.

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

- AC1 — met: framework/constitution.md §spec-lifecycle: 'Two back-edges exist', the 'Backward via owed code' bullet states the unchecked-box/unticked-criterion rule, names the writing command and /review's untick or own-work deferral as its one status write; the draft back-edge kept; no correction/mechanical class remains there.
- AC2 — met: runtime/src/primitives/check_owed_work.rs + owed_work.rs; amend.md steps 4/5/criterion/scenario routes, groom.md steps 6/7, fold.md step 9, prune.md step 11 all call check-owed-work; test only_an_added_criterion_or_an_appended_task_makes_a_done_spec_owe_work covers scenario/data-model/prose/other-file leave done and criterion/task reopen (ran, passes).
- AC3 — met: framework/commands/review.md step 7.3 and amend.md criterion route 3 ask via gate-confirm unless told to decide, correct text keeps tick and spec done; interpreter/mod.rs (~L1981-2006) marks no not-met verdict on a done spec, test the_review_walk_leaves_a_done_specs_ticked_criterion_judged_not_met.
- AC4 — met: runtime/src/primitives/check_unreviewed_code.rs: state() distinguishes None/Found/NotExamined; test a_done_specs_code_and_unclaimed_code_are_reported_and_an_open_specs_is_not plus shallow/unreadable not-examined tests (30 lib tests ran, pass).
- AC5 — met: framework/commands/review.md steps 7.3 and 10 (done-spec whole review, in-progress write only on untick or own-work deferral, no gating finding without disposition, owner asked before a criterion changes) and interpreter walker leaving not-met unmarked on done; prose and walker only, no end-to-end host test.
- AC6 — met: compute_review_scope.rs test a_code_commit_naming_no_spec_leaves_an_open_specs_scope and another_specs_record_neither_keeps_nor_credits_an_unclaimed_path; write_review/project_record.rs test a_project_review_records_the_unclaimed_commit_in_the_spec_roots_record (spec: project, no criteria/digest); specs/review.md exists.
- AC14 — met: runtime/src/primitives/fix_rounds.rs round_paths drops ReviewSubject::of(feature).record_rel; runtime/tests/fix_rounds.rs a_project_reviews_rounds_leave_out_its_record_and_what_a_spec_claims (ran, passes).
- AC7 — met: compute_review_scope.rs tests a_reopen_keeps_the_code_committed_while_done_in_the_window, a_done_specs_window_starts_where_its_last_review_ended, an_unreviewed_done_spec_starts_at_the_commit_that_set_it_done, ..._added_as_done; check_unreviewed_code.rs an_unreviewed_done_spec_reports_its_code_after_the_commit_that_set_it_done (all ran, pass).
- AC8 — met: framework/bootstrap/hooks/ductus-pre-push + pre-push stub; runtime/tests/check_unreviewed_code_cli.rs (8 pass) and scripts/audit/adopter-shell-behavior.sh check_pre_push covers block, warn, invalid value, unparsed config, deleted ref, shallow clone under both, no runtime (ran, rc 0).
- AC9 — met: framework/templates/ci/adopter-generators.yml: fetch-depth 0, 'No code is left unreviewed' step with ::warning per path under warn, exit by key; pipeline_view.rs 'Unreviewed code:' line via dashboard; scripts/tests/test-done-spec-owed-work.sh cases D,G,H,I pass (ran).
- AC15 — met: adopter-generators.yml 'Done specs owe no work' step runs check-owed-work --all naming boxes/criteria; scripts/audit/done-spec-criteria.sh reads the same; scripts/tests/test-done-spec-owed-work.sh A-F pass (ran, 13 PASS).
- AC16 — met: measure_reopenings.rs held_owed via owes_work at each commit, never_owed_count, None for no-start entries; tests a_box_open_at_a_middle_commit..., never_owed_counts_each_closed_reopening_that_held_no_work, a_file_that_cannot_be_read_shows_no_work (58 lib + 4 integration pass).
- AC17 — met: check_unreviewed_code.rs --at/--since with commits-walked/commits-reporting/commits-not-examined; tests since_counts_the_first_parent_commits_reporting_code and CLI since_counts_on_the_cli pass.
- AC10 — met: framework/constitution.md §bug-handling decision tree route 4: 'adding a scenario only when the requirement needs more precision; a fix to code an existing criterion describes is reviewed without one'.
- AC11 — met: Pattern search over the live-artifact set (460 hits) with each non-record hit read in its line or paragraph by meaning (constitution, commands, references, docs, AGENTS.md, README, specs 008-083 bodies and scenarios, scripts, runtime doc comments): none states an edit's diff reopens a done spec; remaining mentions are prune-plan's reopen-required preview or record the old rule by tense.
- AC12 — met: No classify_spec_edit.rs; `ductus classify-spec-edit` is an unrecognized subcommand; absent from framework/runtime-tools.txt, src/main.rs, src/mcp; merge_permissions.rs RETIRED_ALLOW and configure/claude.md list it; mechanical_sweep.rs module doc names the analysis freshness and review digest readers (plus respells).
- AC18 — met: check_artifact_size.rs DONE_RULE states the rule once, OnDone/on_done gone; test near L1620-1656 asserts exactly one 'reopen', no per-fix text (69 check_artifact_size tests pass).
- AC13 — met: Hook/stub under framework/bootstrap/hooks with manifest rows in ductus.md, framework/migrations/project-review-record.md + migrations.toml entry, framework/templates/ci/adopter-generators.yml, framework/commands and reference, constitution and runtime/CHANGELOG.md [Unreleased] all ship in a release; repo-only .githooks/pre-push and Family 27 have shipped counterparts.
- AC19 — met: framework/commands/fold.md steps 5/9/10 and framework/reference/fold.md §Reopening a done upstream spec (set-status only when check-owed-work owes; invalidate-review only when in-progress); check_unreviewed_code.rs tests code_a_staging_spec_folded_below_done_brought_is_reported_under_its_upstream and a_path_a_staging_plan_gave_... pass; the host steps themselves have no automated test.
- AC20 — met: framework/migrations/project-review-record.md (write-review --seed, one check-unreviewed-code run, per-spec path counts, the [review] unreviewed-push line with block/warn, writes no configuration) + migrations.toml entry; primitives proven by write_review/project_record.rs seed tests; migration exercised ad hoc on scratch adopters (commit a6216034), no committed fixture runs the procedure.
- AC21 — met: framework/reference/analyze.md §Scenario open questions: '--fix reverts nothing for this finding'; docs/analyze.md; check_artifacts.rs test scenario_questions_are_blocking_on_a_done_spec and check_review_gate.rs blocks_on_unresolved_scenario_questions_naming_the_scenario; deferral reopen via check-owed-work in analyze.md step 19, review.md step 10, implement.md.
- AC22 — met: check_artifacts.rs tests a_repeated_task_number_yields_blocking_finding and task_numbers_out_of_order_yield_no_finding (plus suffixed cases), ran and pass; family doc in framework/reference/analyze.md §Task consistency states repeats not order.
- AC23 — met: compute_review_scope.rs in_other_spec_directories (parse_feature_dir form != own, specs-root outside feature dirs excluded) and held_elsewhere (other spec planned/in-progress plan names the path, own plan does not) feed split_changes into excluded; tests an_uncommitted_path_in_another_specs_directory_leaves_the_scope, ..._another_open_plan_holds_leaves_the_scope..., ..._no_other_open_plan_holds_alone_joins... pass (178 lib tests ran).

## Observations

- bug: check-review-gate's review-owed guidance says an uncommitted path counts unless it lies under another spec's directory or another open spec's plan holds it, which drops AC23's second condition: the plan exception applies only when neither this spec's plan nor its own commits in the window hold the path too — `runtime/src/primitives/check_review_gate.rs` — **fixed** (decided by the rule)
- convention: doc comments attached to the wrong items in append_question.rs: `question_text` opens with the doc of `normalize` ("Amend's normalized-whitespace comparison key..."), `normalize` has no doc, and `terminated` opens with the doc of `insert_question` ("Insert `- {question}` into the `## Open Questions` section..."), which has none — `runtime/src/primitives/append_question.rs` — **fixed** (decided by the rule)
- convention: orphaned test doc comment in check_stuck.rs tests: the doc beginning "Counterpart to the reopen test" sits above `shallow_at`'s own doc, so `shallow_at` carries a two-topic doc, while `first_in_progress_works_when_never_reopened`, which it describes, has none — `runtime/src/primitives/check_stuck.rs` — **fixed** (decided by the rule)
- perf: the `check-artifacts` MCP handler runs `primitives::check_artifacts::run` inline on the async worker, though that primitive walks full history with `revwalk()` (`paths_in_history`, `ever_tasked_slugs`), and the module doc of server.rs says full-history revwalks go through `dispatch_blocking`; it is the only primitive with a `revwalk()` call that the server does not route there. — `runtime/src/mcp/server.rs` — **fixed** (decided by the rule)
- convention: the Hook Installation ladder still counts two hook files after the pre-push pair joined: case 1 says `chmod +x` of four files is run "to ensure both files are executable" and lists only the pre-commit pair as written by the manifest, and Pinning opens "Both hook files are subject to `.ductus/config.toml` `pinned.files`" over a list of four — `framework/bootstrap/ductus-procedure.md` — **fixed** (decided by the rule)
- bug: /ductus:review's Claude Code ToolSearch line omits check-unreviewed-code, which a project review (`--project`, and the last run of `--all`) calls at its step 1, so a session following the line has that deferred tool unloaded when the call is made (source: `framework/commands/review.md`) — `.claude/commands/ductus/review.md` — **waived**: the `select:` line is derived from numbered steps (spec 080's `step_tools`), and naming `check-unreviewed-code` in step 1 puts a second primitive in a step, a shape 022's task 72 retired: a change to that derivation, not a mechanical fix; a host loads the tool with its own `ToolSearch` (decided by the rule)
- convention: the review command's description and the generated help table row say review 'blocks done on MUST violations', while the constitution and AGENTS.md also hold done on an unwaived SHOULD and the command's own body adds a criterion judged not met (sources: `framework/commands/review.md`, `scripts/gen-help-tables.sh`) — `.claude/commands/ductus/review.md` — **waived**: the description names the record's main blocking trigger, the command body states the whole rule and the SHOULD hold is the completion gate's; rewording a description every host lists is not a mechanical fix (decided by the rule)
- convention: developing-ductus.md's "In one shared tree" bullet still says an uncommitted `review.md` is in every later spec's scope, which AC23 (task 35) made false for a feature's record: it lies under another spec's directory and now leaves a spec's scope, and only the project record `specs/review.md`, outside every feature directory, still joins — `.ductus/docs/agents/developing-ductus.md` — **fixed** (decided by the rule)
- convention: 081's plan Attribution section says uncommitted work stays in scope "but for a path another open spec's plan holds (spec 084, AC23)", omitting the second exception AC23 now makes, a path under another spec's directory — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- convention: 084's plan still describes this repository's hook as running at `warn` until a last task removes the key, in the Overview Delivery bullet and the Technical Decisions section "This repository's hook", though .ductus/config.toml has set no `[review] unreviewed-push` since fd408417 and the hook blocks here — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **fixed** (decided by the rule)
- convention: 084's plan.md is 50,447 bytes against the 50,000-byte default read size (.ductus/config.toml sets no [artifacts] read-size-bytes), so a one-call read can cut it; it grew past the limit in c3d806cd (task 35), having stood at 49,919 bytes at the analysis (2ddff23f) — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **fixed** (decided by the rule)
- convention: the audit reference's Family 22 entry says the family runs the real `ductus-pre-commit` in fixture trees, but since 084's AC8 the script also runs the real `ductus-pre-push` and its outer stub in fixture cases (Case 6), shallow clone included (source: `framework/reference/audit.md`) — `.ductus/reference/audit.md` — **fixed** (decided by the rule)
- convention: the scenario's Context says implement.md's criteria step marks each verified criterion and then declines to propose the transition; since 084 and 066 the completion gate (check-review-gate) judges no criterion and /ductus:review's criteria step ticks each one, so the sentence is stale — `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md` — **fixed** (decided by the rule)
- convention: the scenario's Behavior says Family 27 reports a done spec's unchecked acceptance criteria only; since 084 the family goes through check-owed-work --all and also reports an unchecked tasks.md box and a spec it could not judge — `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md` — **waived**: the Behavior's list is a subset of what Family 27 reports, so the scenario is not violated, and widening a scenario's Behavior is a requirement edit, not a mechanical fix (decided by the rule)
- convention: 060's plan names a runtime test, an_exec_analyze_records_the_assessments_it_receives, that no longer exists under that name; the rewritten multi-rule test is an_exec_analyze_asks_about_each_loaded_rule_once_in_its_own_tier — `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md` — **fixed** (decided by the rule)
- convention: 060's plan sketches struct LoadedRules with three fields and places it beside analyze_tally in interpreter/mod.rs; the struct is defined in runtime/src/interpreter/payload.rs with files, standing and departed added by 082 and 073 — `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md` — **fixed** (decided by the rule)
- convention: 076's plan Cross-spec impact table carries a Status column (020 in-progress, 058 done reopened, 066 in-progress, 073 draft) that is a point-in-time snapshot and is false now: all four specs are done — `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md` — **fixed** (decided by the rule)
- convention: 061's AC15 restatement says that since 072's 4eebe91a cut AGENTS.md its release entry says a framework-only change ships via a ductus-v tag; AGENTS.md no longer holds that entry (089 task 1, 4a4ab858, moved it), it lives in .ductus/docs/agents/developing-ductus.md Cutting a release — `specs/061-updates-track-the-latest-release-tag/spec.md` — **fixed**
- stale-claim: AC23's text omits that a path this spec's own window commits changed stays in scope even when another open plan names it — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: AC23 states a necessary condition the code meets, and `COMPUTE_REVIEW_SCOPE` states the own-commit clause; rewording a criterion is not a mechanical fix (decided by the rule)
- other: no unit test pins that `measure-reopenings` reads a reopening's start and closing commits for owed work — `runtime/src/primitives/measure_reopenings.rs` — **waived**: new fixtures are authoring, not a mechanical fix; the code reads both commits and AC16's fixtures prove both directions (decided by the rule)
- perf: `dashboard` walks history twice, once for reopenings and once for unreviewed code — `runtime/src/primitives/dashboard.rs` — **waived**: AC9 requires the count on every `/ductus:status` run; measured at 3.8 s, an upper bound, over 5,115 commits (decided by the rule)
- other: `COMPUTE_REVIEW_SCOPE`'s summary in `ductus -h` is cut inside its opening parenthetical — `runtime/src/schema/descriptions.rs` — **waived**: the cut predates 084, and restructuring a 6,300-byte opening sentence is not a mechanical fix (decided by the rule)
- other: `framework/reference/analyze.md`'s suggested fix for a dead criterion path unticks or corrects with no owner question — `framework/reference/analyze.md` — **waived**: analyze's rule fixes only mechanical observations, so it unticks no criterion itself, and a renamed path's correction is §drift-prevention's mechanical sweep, allowed on a ticked criterion (decided by the rule)
- other: `dashboard`'s `unreviewed-code.reason` stays inline whole, so on a shallow checkout with a small `[artifacts] read-size-bytes` the payload passes the bound — `runtime/src/primitives/dashboard.rs` — **waived**: `DASHBOARD` moves the lists it names past the bound and promises no total size, and 084's `data-model.md` specifies `reason` naming each subject; the view, which promises a bound, now cuts the row (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/log.md`
- `.ductus/reference/clarify.md`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-log.md`
- `framework/bootstrap/configure/claude.md`
- `framework/commands/analyze.md`
- `framework/commands/clarify.md`
- `framework/commands/fold.md`
- `framework/commands/log.md`
- `framework/reference/clarify.md`
- `framework/rules/observability-backend.md`
- `framework/templates/ci/adopter-generators.yml`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/README.md`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/tests/fixtures/implement-basic/.govern.session.toml`
- `runtime/tests/fixtures/implement-basic/stdin.jsonl`
- `runtime/tests/fixtures/plan-basic/.govern.session.toml`
- `runtime/tests/fixtures/specify-basic/.govern.session.toml`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/plan-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/parity.rs`
- `scripts/analyze/detect.py`
- `scripts/audit/promotion-coverage.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-check-runtime-currency.sh`
- `specs/000-slash-commands/scenarios/implement-stops-below-planned.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/014-reclarify-backedge/analysis.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/020-code-review/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/parser-nested-list-continuation.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/046-scenario-open-question-visibility/tasks.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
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
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/review.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

---
spec: 046-scenario-open-question-visibility
last-run: 2026-12-01T20:59:12Z
reviewed-against: 973674a5cb64dadd87af8414d9a9b6cbbd5ff949
diff-base: 24fe2c2ea29fbe9bc34f9ce4211eb3419d857e34
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 6
scope: 12
unread:
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/mod.rs
  - runtime/src/interpreter/payload.rs
  - runtime/src/primitives/check_artifacts.rs
  - runtime/src/primitives/check_review_gate.rs
  - runtime/src/schema/primitives.rs
excluded: 75
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 0
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest: {}
criteria-judged: 32
criteria-met: 32
criteria-verdicts:
  - label: AC1
    digest: 852e3080a6aef2029dff44ad5a6645a52007f0d9137e6e58ae41583e1fa3540b
  - label: AC2
    digest: d9796afbee184914bd9f47c65bef2af5cd17a3c4e300f6bd750ed8c0b95e3172
  - label: AC32
    digest: 203fbb6c1e46fcaa2a44eddeac1996101a85042e63963ffcf386226b41a364bf
  - label: AC31
    digest: 0d6b0c9ed32aea851ea70270c524b31c229677a6ab3e39e0a00d57d08e3f76b5
  - label: AC4
    digest: 1c714b4eb88623e395898919bfa0eef0febf4cb103df9b0240ba551bba92386b
  - label: AC5
    digest: c6c7141876cff7148ba82dc36aed2050b932ebb81d176869059e0eee3e609011
  - label: AC6
    digest: 56da274c18351fbbc8577592e87f60fc1307e51cbf374164807b000d6e7c68da
  - label: AC7
    digest: 025a22349fef4ec1aa553450c256629c6a6afddf15bc3b930baffe6f4802d426
  - label: AC8
    digest: 10b72719d7f09ec9e20d1a2d0ff420ec3485382b97d60b8c7c2267387aba28bf
  - label: AC9
    digest: daee49441bbfcc7bdbf2e887bb1d3b061526a8be48dea46c1fe058730ea554ae
  - label: AC10
    digest: c63f8082bdbd95e9c80b552ce641798b0f87ed4b652a1d07a5401bda9e4e7e24
  - label: AC11
    digest: 0838aa0019bb69d99b98c15cb893e7da1200e1cd2848608d712670ae7ac48bba
  - label: AC12
    digest: 1ef01bb4827e007d5043da78ebe7209e52ffe5aaeae0a290193ad187eb84f051
  - label: AC13
    digest: 8a1498b66c3a757ef03cecd59819e1c2525c3a6223b5e57cd3d5b41896fed9ee
  - label: AC14
    digest: bbcb282376061ee1f0c99bf65a56555f203a779a67e189ca978ece7efc025d4e
  - label: AC15
    digest: 09f8d4144b9b8078318cc4eeeb208ccb7a62de3af8720be8a37e1b02b226eeac
  - label: AC16
    digest: 3cdc457ad04d761b08755cb29ebc47e184db07161b45325624ba1d75f605e1ab
  - label: AC17
    digest: 5e6e654eedfd94bd11bf0b5f7945dd5e46bcad42b3f4a75a36759c277e4dc07b
  - label: AC18
    digest: b2248a29c4c62ae8ec061c550a4c3036958e440eea48a84e8bec2899734ab252
  - label: AC19
    digest: 34dce5398a67b98c515291ce3b5d1db0ae33946f460ed84a8a4988c8883311df
  - label: AC20
    digest: 616febdf8e9838e8818a47e63749f672fba278a266144067b70d8f5516d96b38
  - label: AC21
    digest: 8a740304a924c5687bebf36f670f8520643674c1f914d3551ce4e30b447910da
  - label: AC22
    digest: 7089d6eedd3d7b02228b3a3ff93fc9ffc5573b42dd8b9ceab609c9debd3c8d23
  - label: AC23
    digest: 44787fb54dad520c210c9369c9fed1698df5a3a44a21a5cc459521d07d29af90
  - label: AC24
    digest: a18ff340d5cc5f901e44dadc9f5c11c988e3778c632722947599b4381fe78316
  - label: AC25
    digest: 5b176986b4a892edf4cd1f4602b281ad925c3f5063c0787fdfd361e325d93573
  - label: AC26
    digest: eac41245a7b3fa6f514c782cfd7b3ac6b5aa5ee252ca9d580c055a95ff7d9e3c
  - label: AC27
    digest: 90aee7334f7cf86116e091e2ff47b18cbdf3e73dc881a700c7f2edc3c843b87c
  - label: AC28
    digest: fb4be939044e62539c7acdefe689f40668fa790830ac7c956616e83d6b318582
  - label: AC29
    digest: 0bbbf09768a8b150bd12177e559b6769a0f2d1c386859e89d9b549ee3ac54a20
  - label: AC30
    digest: ccb7663fc66e1905c4d105d23ae9b5f9dba7504cc676a6e061253ee868d97c7a
  - label: AC33
    digest: cbdc50818e88d5770d2ca825d519784daaa1e2f9877fa81fb1a1ccc0ee4f97a0
blocking: false
dispositions:
  fixed: 1
  deferred: 0
  waived: 3
  undispositioned: 0
decisions:
  - key: "test: the check_artifacts REGISTRY fixture carries a scope column the parser does not read — `runtime/src/primitives/check_artifacts.rs`"
    outcome: waived
    reason: the fixture mirrors the real file's table shapes, and the real MCP registration table carries the column
    decided-at: 2026-11-11T14:00:08Z
    decided-by: rule
  - key: "other: the constitution line naming plan.md carries § references resolve-anchor classes as qualified and does not judge — `framework/constitution.md`"
    outcome: waived
    reason: both targets, §brownfield-inbox and §drift-prevention, carry markers (checked by hand), and citing a subsection's marked section is the constitution's own anchor rule
    decided-at: 2026-11-11T14:00:08Z
    decided-by: andy@stone.dev
  - key: "other: the scenario open-question report names the scenario-targeted command for the questions a feature-targeted run left open, which a re-run of the feature-targeted command would also walk — `framework/reference/clarify.md`"
    outcome: waived
    reason: AC31 requires the report to name the scenario-targeted command that resolves the questions; naming the feature-targeted re-run instead is an edit to AC31, not a fix in the run
    decided-at: 2026-12-01T04:08:04Z
    decided-by: rule
  - key: "other: AC32 says /analyze records an unreadable scenario as an unexamined target, while on a done spec check-artifacts records AC22's blocking finding instead — `specs/046-scenario-open-question-visibility/spec.md`"
    outcome: waived
    reason: AC22 states the done case, a blocking finding, and AC32 the case below done, a skipped target; both keep an unreadable scenario from reading as examined and clean, the distinction AC32 exists for, so the overlap misstates no behavior
    decided-at: 2026-12-01T04:08:04Z
    decided-by: rule
  - key: "other: read_spec's scenario scan keeps `unreadable` and `unreadable_paths` as two parallel lists filled in step at its two push sites, a pairing a single list of pairs would make structural — `runtime/src/primitives/read_spec.rs`"
    outcome: waived
    reason: the two lists are pushed together at the scan's two sites in one function, and the recorded path is pinned by tests whose mutants (M1 and M2 of unreadable-scenario-paths-046.py) fail on a slip, so one list of pairs would change no behavior
    decided-at: 2026-12-01T13:37:45Z
    decided-by: rule
  - key: "other: AC20, Implementation ownership and Resolved Questions call the scenario check the gate's third, and plan.md its third blocked-by variant, though 066 AC7's spec-body check now sits between lint and it — `specs/046-scenario-open-question-visibility/spec.md`"
    outcome: waived
    reason: the order AC20 states holds, after the lint and ahead of the review records, first failure winning; the ordinals count the checks as 046 found them, before 066 AC7 added one, and renumbering them rewords a ticked criterion, a change to the criterion rather than a mechanical edit
    decided-at: 2026-12-01T20:59:12Z
    decided-by: rule
---

# Review — 046-scenario-open-question-visibility

## Summary

Reviewed 046's window 24fe2c2e..973674a5 (base-source last-review; 34 commits examined, none unclaimed), owed by 973674a5, which rewords framework/commands/clarify.md step 2's recovery bullet to say a confirmed recovery walks the scenarios' questions after the body's. By the operator's decision (the agent's recommendation, adopted 2026-12-01), entries up to 95 KB were read whole: 6 of 12 (framework/commands/clarify.md, its .claude and .pi copies, and 046's spec.md, plan.md and analysis.md); runtime/CHANGELOG.md, runtime/src/interpreter/mod.rs, runtime/src/interpreter/payload.rs, runtime/src/primitives/check_artifacts.rs, runtime/src/primitives/check_review_gate.rs and runtime/src/schema/primitives.rs, carried from the last record's unread with no 046 commit in the window, not read. One passes part read the five loaded rule files whole (231,962 bytes) and checked clarify.md's steps against framework/reference/clarify.md and the exec walker, and the copies against the source (scripts/gen-claude-commands.sh --check exits 0); one part judged the criteria. Seven rule files are judged by analysis alone, by their headers: accessibility-frontend, api-backend, concurrency-backend, observability-backend, performance-backend, performance-frontend and reliability-backend. No MUST or SHOULD. All 32 criteria judged met, with filtered cargo test runs and read-spec and check-artifacts driven through the release binary on a fixture outside the tree; AC8 to AC10 and AC31 rest on command prose and the interpreter and dashboard tests, no end-to-end /target, /status or feature-targeted /clarify run. Fixed in the run by the rule: plan.md's claim that the scenario-open-questions blocked-by value shipped in ductus-v0.28.0, where gvrn-v0.25.0 first holds b9a217ef. Waived by the rule: the stale 'third check' ordinals in AC20, two spec sections and the plan. Two stored decisions on files the scope holds still stand and fired again; the deferral to 022 task 69 expired with that task's fix; three are retained. Outside the scope, named here and recorded nowhere: framework/reference/clarify.md's Recovery path step 3 says scenario files are not rewritten, which a confirmed recovery's scenario walk now does.

1 fix round(s): 0 re-read, 0 diff-checked, 1 exempt, 0 not re-read. Exempt: round 1.

0 of 34 commits in the window left a path to no spec.

32 of 32 acceptance criteria judged met.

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

- AC1 — met: runtime/src/primitives/read_spec.rs collect_scenario_open_questions + ReadSpecResult.scenario-open-questions (slug, file, text); driven with release binary on a fixture: separate field, tagged alpha.md/Zeta.md; tests read_spec::tests::scenario_questions_are_reported_separately_from_the_body_count, scenario_questions_name_the_file_the_listing_names
- AC2 — met: read_spec compute derives open-questions from the body only via parse_open_questions; fixture with 3 scenario questions reported open-questions-count 0; test scenario_questions_are_reported_separately_from_the_body_count
- AC32 — met: read_spec scenario-files-unreadable (driven: bad.md reported as 'bad'; test an_unreadable_scenario_is_reported_rather_than_read_as_clean, a_scenarios_directory_that_refuses_a_listing...); check_artifacts record_unreadable_artifact records a skipped target below done (driven, draft: scenario-open-questions artifact-unreadable skip) and the gate yields no block (an_unparseable_scenario_never_blocks_the_gate); at done it is a blocking finding per AC22, which is the stated exception, not a contradiction
- AC31 — met: framework/commands/clarify.md step 2 and framework/reference/clarify.md §Scenario open-question report: every branch incl. already-{status} and done, names scenarios and scenario-targeted command, suppressed when empty; interpreter tests a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there, an_exec_clarify_with_only_a_scenario_question_asks_it (prose-driven, report rendering itself is host work and not mechanically tested)
- AC4 — met: check_review_gate.rs scenario_question_block -> ScenarioOpenQuestions blocked-by; test blocks_on_unresolved_scenario_questions_naming_the_scenario
- AC5 — met: scenario_question_block message 'blocked: N unresolved open question(s) in scenario(s) <names>'; same test asserts the scenario slug in the message
- AC6 — met: scenario_question_block returns None when none; tests scenario_questions_do_not_block_when_all_are_resolved, feature_without_scenarios_is_unaffected
- AC7 — met: framework/constitution.md §spec-lifecycle done row ('no scenario under the spec carries unresolved open questions') and §readiness-check ('the spec body's and those carried by any scenario under it')
- AC8 — met: framework/commands/target.md step 9 + §Scenario open questions: reports total and names every carrying scenario without a scenario targeted, from read-spec's field (command prose; no mechanical test)
- AC9 — met: target.md §Scenario open questions lists all, recommends none, read-spec order; order proven by read_spec::tests::scenario_questions_follow_shared_case_insensitive_order and by the fixture (alpha before Zeta)
- AC10 — met: target.md §Scenario open questions and §Status -> next action override: scenario-targeted /clarify rather than /implement at any status
- AC11 — met: pipeline_view.rs scenarios_cell: 'N (M open)' only when count > 0; test dashboard::tests::scenarios_cell_gains_a_suffix_only_when_questions_exist, a_spec_without_scenario_questions_renders_exactly_as_before
- AC12 — met: pipeline_view.rs next_action returns 'clarify (scenario)' and questions_item renders 'Scenario questions:' callout with 'spec · scenario' lines; tests dashboard::tests::the_summary_lists_every_scenario_question_beside_its_spec, pipeline_view tests the_specs_with_work_left_are_grouped_by_next_action...
- AC13 — met: pipeline_view.rs next_action checks in_recovery first; test dashboard::tests::recovery_wins_the_cell_but_both_callouts_render (Recovery: and Scenario questions: both render)
- AC14 — met: check_artifacts.rs check_scenario_open_questions; driven with release binary: advisory at draft, blocking at done; tests scenario_questions_are_blocking_on_a_done_spec, scenario_questions_are_advisory_before_done
- AC15 — met: no scenarios/ or no questions yields empty scan and no finding; tests read_spec::feature_without_scenarios_reports_no_scenario_questions, scenario_without_a_questions_section_contributes_nothing, check_artifacts::scenarios_without_questions_produce_no_finding, check_review_gate::feature_without_scenarios_is_unaffected
- AC16 — met: scenario_file_questions calls the shared parse_open_questions(body, 'Open Questions'), also used by append_question and spec_question_block; Resolved Questions excluded structurally (driven: Zeta's Resolved item not reported; test resolved_questions_section_is_not_read_as_open)
- AC17 — met: parse_open_questions walks section_line_indices (comment/fence aware); driven: shipped framework/templates/spec/spec.md copied to a fixture reports open-questions-count 0, and a commented and a fenced scenario bullet are not counted; tests commented_out_example_questions_are_not_counted, fenced_questions_are_not_counted
- AC18 — met: is_placeholder_question covers both placeholders in bullet form (driven: '- *None — captured during scenario authoring.*', '- None', '- **None** — nothing.' skipped; 'None of these work, which?' still a question); tests a_none_list_item_is_no_open_question, scenario_placeholder_and_resolved_sections_yield_no_questions
- AC19 — met: append_question on a scenario target leaves spec status alone (test scenario_target_appends_without_touching_spec_status); the scenario route appends a task and reopens via check-owed-work per framework/commands/amend.md (Scenario route done -> in-progress); append_task tests; no write to the body's Open Questions
- AC20 — met: check_review_gate.rs run: markdown_lint_block, then spec_question_block, then scenario_question_block, then the review/cross-spec checks; tests markdown_lint_still_wins_over_the_scenario_check, scenario_questions_are_reported_before_a_missing_review, a_body_question_reads_after_the_lint_and_before_scenarios_and_records; driven: release binary check-review-gate blocked by markdown-lint first
- AC21 — met: scenario_question_block names scenarios via scenario_names in message; test blocks_on_unresolved_scenario_questions_naming_the_scenario
- AC22 — met: scenario_question_block returns None on an empty question list incl. unreadable (test an_unparseable_scenario_never_blocks_the_gate); check_artifacts record_unreadable_artifact emits blocking at done (driven: bad.md at done -> blocking 'unreadable artifact' under scenario-open-questions; tests an_unreadable_scenario_is_recorded_at_its_listed_name)
- AC23 — met: check_scenario_open_questions has no grandfather rule (driven: done spec blocking with no review.md); framework/reference/analyze.md §Scenario open questions: '--fix reverts nothing for this finding'; gate still blocks
- AC24 — met: read_spec collector has no cap; pipeline_view questions_item lists every question and collapses past the bound to 'N question line(s)' with file named on the model path; tests past_the_rows_and_names_each_list_collapses_in_its_order, status_view_bound and bounded_list_gates integration tests pass
- AC25 — met: check_review_gate scenario_question_block guidance (resolve via target+clarify, or move to Resolved Questions with trigger; test the_gate_guidance_offers_both_exits) and framework/reference/analyze.md §Scenario open questions 'Suggested fix per finding, offering both exits'
- AC26 — met: parser reads only ## Open Questions; test check_review_gate::a_question_deferred_into_resolved_questions_does_not_block; driven: Zeta's Resolved item ignored
- AC27 — met: grep of read_spec.rs, check_review_gate.rs and framework/templates/spec/scenario.md finds no Deferred section or skip marker; only is_placeholder_question's none-items are skipped
- AC28 — met: 022 scenarios scenario-open-question-signal (field, gate, family, readouts), scenario-question-parser-fix, unreadable-scenario-is-reported back-link 046; 022 data-model.md documents scenario-open-questions and scenario-files-unreadable; 066 data-model check-review-gate section and 067 data-model scenario-open-questions family carry the gate block and finding family
- AC29 — met: framework/constitution.md carries both amendments (done row of §spec-lifecycle; §readiness-check bullet), outside 022
- AC30 — met: framework/reference/analyze.md §Scenario open questions states --fix reverts nothing; check_artifacts has no review-state-drift condition on scenario questions; 067 data-model.md scenario-open-questions bullet (spec 084)
- AC33 — met: framework/commands/clarify.md step 2 (all branches incl. already/done; confirmed recovery walks scenarios after the body's before step 13) and step 6 (body first then each scenario in read-spec order, one at a time, to the scenario's Resolved Questions), framework/reference/clarify.md; interpreter tests an_exec_clarify_asks_each_scenario_question_after_the_bodys_naming_its_file, an_exec_clarify_with_only_a_scenario_question_asks_it, a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there, a_feature_targeted_clarify_skips_the_scenario_wrap_up; body count unchanged (AC2)

## Observations

- other: plan.md says the scenario-open-questions blocked-by value shipped in ductus-v0.28.0, where gvrn-v0.25.0 is the first tag holding its commit b9a217ef — `specs/046-scenario-open-question-visibility/plan.md` — **fixed** (decided by the rule)
- other: AC20, Implementation ownership and Resolved Questions call the scenario check the gate's third, and plan.md its third blocked-by variant, though 066 AC7's spec-body check now sits between lint and it — `specs/046-scenario-open-question-visibility/spec.md` — **waived**: the order AC20 states holds, after the lint and ahead of the review records, first failure winning; the ordinals count the checks as 046 found them, before 066 AC7 added one, and renumbering them rewords a ticked criterion, a change to the criterion rather than a mechanical edit (decided by the rule)
- test: the check_artifacts REGISTRY fixture carries a scope column the parser does not read — `runtime/src/primitives/check_artifacts.rs` — **waived**: the fixture mirrors the real file's table shapes, and the real MCP registration table carries the column (decided by the rule)
- other: AC32 says /analyze records an unreadable scenario as an unexamined target, while on a done spec check-artifacts records AC22's blocking finding instead — `specs/046-scenario-open-question-visibility/spec.md` — **waived**: AC22 states the done case, a blocking finding, and AC32 the case below done, a skipped target; both keep an unreadable scenario from reading as examined and clean, the distinction AC32 exists for, so the overlap misstates no behavior (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/log.md`
- `.ductus/docs/agents/developing-ductus.md`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-log.md`
- `framework/bootstrap/configure/claude.md`
- `framework/commands/fold.md`
- `framework/commands/log.md`
- `framework/rules/observability-backend.md`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/descriptions.rs`
- `runtime/tests/fixtures/plan-basic/.govern.session.toml`
- `runtime/tests/fixtures/specify-basic/.govern.session.toml`
- `runtime/tests/golden/plan-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/mcp.rs`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/spec-ownership-086.py`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-supplied-summary-carries-the-loops-account.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/scope-results-have-a-bounded-size.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`

## Unexamined governance

*None.*

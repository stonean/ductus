---
spec: 046-scenario-open-question-visibility
last-run: 2026-12-01T22:10:16Z
reviewed-against: 7711e98614cfd81dd79536a6fc44dfff25a66339
diff-base: 2a715b4c632197da9cd17b8f27b08d69d4282e49
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 2
scope: 8
unread:
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/mod.rs
  - runtime/src/interpreter/payload.rs
  - runtime/src/primitives/check_artifacts.rs
  - runtime/src/primitives/check_review_gate.rs
  - runtime/src/schema/primitives.rs
excluded: 1
contract-breaks: 0
skipped-passes: []
fix-rounds: 0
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
  fixed: 0
  deferred: 0
  waived: 2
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

Reviewed 046's window 2a715b4c..7711e986 (base-source last-review; 2 commits examined, none unclaimed), owed by the commit "fix(046): clarify's recovery confirm says a scenario file is written to move the questions it resolves", which rewrites framework/reference/clarify.md's Recovery path step 3 so a confirmed recovery's scenario walk is no longer said to leave every scenario file alone. By the operator's decision (the agent's recommendation, adopted 2026-12-01), entries up to 95 KB were read whole and larger ones at the window's hunks: 2 of 8 read (framework/reference/clarify.md and its .ductus/reference/clarify.md copy; the security pass judged the copy by a diff showing it identical to its source once the namespace is mapped back, the other passes read it whole); runtime/CHANGELOG.md, runtime/src/interpreter/mod.rs, runtime/src/interpreter/payload.rs, runtime/src/primitives/check_artifacts.rs, runtime/src/primitives/check_review_gate.rs and runtime/src/schema/primitives.rs, each over 95 KB with no hunk in the window, not read. The passes ran in three parts: one read the three security rule files whole (192,970 bytes); one read quality-cross.md and configuration-cross.md whole (38,992 bytes), AGENTS.md, specs/system.md and framework/commands/clarify.md, and found scripts/gen-claude-commands.sh --check exiting 0; one judged the criteria. Seven rule files are judged by analysis alone, by their headers: accessibility-frontend, api-backend, concurrency-backend, observability-backend, performance-backend, performance-frontend and reliability-backend. No MUST or SHOULD. All 32 criteria judged met: 27 cited test filters run with cargo test --release (53 tests passed), and read-spec, check-artifacts and check-review-gate driven through the release binary on a fixture outside the tree; AC8 to AC10 rest on framework/commands/target.md step 9 and its Scenario open questions and Status to next action sections, read whole by the host as the installed copy, which gen-claude-commands.sh --check holds equal to its source; AC31 and AC33 rest on command prose and the interpreter tests, with no end-to-end /target, /status or feature-targeted /clarify run. Two stored decisions fired again and stand: the Scenario open-question report's wording in framework/reference/clarify.md, and the REGISTRY fixture in check_artifacts.rs, checked against the fixture's text because the passes did not read that file; four are retained, their files unread this run. Outside the scope, named here and recorded nowhere: 046's spec.md Edge Cases bullet on an unreadable or malformed scenario file says it is never separately surfaced and never a finding, which AC22 and AC32 now contradict; it is a design subject, left to the analysis that follows this review.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 2 commits in the window left a path to no spec.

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

- AC1 — met: `runtime/src/primitives/read_spec.rs` collect_scenario_open_questions -> `scenario-open-questions` (scenario, file, text); driven: alpha.md/Zeta.md tagged, count 0 in body field; test scenario_questions_are_reported_separately_from_the_body_count ok
- AC2 — met: `runtime/src/primitives/read_spec.rs` open-questions derives from body via parse_open_questions only; driven: 3 scenario questions, open-questions-count 0; test scenario_questions_are_reported_separately_from_the_body_count ok
- AC32 — met: `read_spec.rs` scenario-files-unreadable (driven: bad.md -> 'bad'); `check_artifacts.rs` skip artifact-unreadable below done (driven), gate no block (test an_unparseable_scenario_never_blocks_the_gate ok); at done blocking per AC22
- AC31 — met: `framework/commands/clarify.md` step 2 (every branch incl. already-{status}, done, declined recovery, steps 11/12) and `framework/reference/clarify.md` §Scenario open-question report (names scenarios, target+clarify command, suppressed when empty); tests a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there ok (report rendering itself is host prose, not mechanically tested)
- AC4 — met: `runtime/src/primitives/check_review_gate.rs` scenario_question_block -> blocked-by scenario-open-questions; driven on fixture (blocked, 3 questions); test blocks_on_unresolved_scenario_questions_naming_the_scenario ok
- AC5 — met: scenario_question_block message 'blocked: 3 unresolved open question(s) in scenario(s) alpha, Zeta'; driven and asserted by blocks_on_unresolved_scenario_questions_naming_the_scenario ok
- AC6 — met: scenario_question_block returns None when empty; tests scenario_questions_do_not_block_when_all_are_resolved, feature_without_scenarios_is_unaffected ok
- AC7 — met: `framework/constitution.md` §spec-lifecycle done row 'no scenario under the spec carries unresolved open questions' and §readiness-check 'the spec body's and those carried by any scenario under it'
- AC8 — met: `framework/commands/target.md` step 9 and §Scenario open questions: report total and every carrying scenario with no scenario targeted, from read-spec's field (command prose, no mechanical test)
- AC9 — met: `framework/commands/target.md` §Scenario open questions lists all, recommends none, read-spec order; order driven (alpha before Zeta) and test scenario_questions_follow_shared_case_insensitive_order ok
- AC10 — met: `framework/commands/target.md` §Status -> next action override: /clarify (scenario-targeted) at any status incl. done, rather than /implement; Recovery precedes it
- AC11 — met: `runtime/src/primitives/pipeline_view.rs` scenarios_cell suffix only when count > 0; tests scenarios_cell_gains_a_suffix_only_when_questions_exist, a_spec_without_scenario_questions_renders_exactly_as_before ok
- AC12 — met: `pipeline_view.rs` next_action 'clarify (scenario)' and questions_item 'Scenario questions:' callout; tests the_summary_lists_every_scenario_question_beside_its_spec, a_scenario_question_outranks_a_pending_fold_in_the_next_action ok
- AC13 — met: `pipeline_view.rs` next_action checks in_recovery first ('clarify (recovery)'); test dashboard::tests::recovery_wins_the_cell_but_both_callouts_render ok
- AC14 — met: `runtime/src/primitives/check_artifacts.rs` check_scenario_open_questions; driven: advisory at in-progress, blocking at done; tests scenario_questions_are_blocking_on_a_done_spec, scenario_questions_are_advisory_before_done (scenario_questions_are filter: 4 ok)
- AC15 — met: no scenarios/ or no questions -> empty scan, no finding; tests feature_without_scenarios_reports_no_scenario_questions, scenarios_without_questions_produce_no_finding, feature_without_scenarios_is_unaffected ok
- AC16 — met: `read_spec.rs` scenario_file_questions calls shared parse_open_questions(body, "Open Questions"); driven: Resolved Questions item excluded; test resolved_questions_section_is_not_read_as_open ok
- AC17 — met: `read_spec.rs` parse_open_questions is comment/fence aware; driven: `framework/templates/spec/spec.md` copy reports open-questions-count 0, commented and fenced scenario bullets not counted; tests commented_out_example_questions_are_not_counted, fenced_questions_are_not_counted ok
- AC18 — met: `read_spec.rs` is_placeholder_question covers both placeholders incl. bullet form (driven: scenario placeholder bullet skipped); tests a_none_list_item_is_no_open_question, scenario_placeholder_and_resolved_sections_yield_no_questions ok
- AC19 — met: `framework/commands/amend.md` Scenario route done -> in-progress via appended task, question route writes spec body only on spec target; `runtime/src/primitives/append_question.rs` test scenario_target_appends_without_touching_spec_status ok; constitution §spec-lifecycle says a scenario's open question reopens nothing
- AC20 — met: `check_review_gate.rs` run_with_lint: markdown_lint_block, spec_question_block, scenario_question_block, then task/criterion/review checks; driven (lint wins over scenario block, then scenario block); tests markdown_lint_still_wins_over_the_scenario_check, scenario_questions_are_reported_before_a_missing_review ok
- AC21 — met: `check_review_gate.rs` scenario_question_block message names scenarios via scenario_names; driven 'scenario(s) alpha, Zeta'; test blocks_on_unresolved_scenario_questions_naming_the_scenario ok
- AC22 — met: `check_review_gate.rs` scenario_question_block None on unreadable (test an_unparseable_scenario_never_blocks_the_gate ok); `check_artifacts.rs` driven at done: blocking 'unreadable artifact' for bad.md under scenario-open-questions; test an_unreadable_scenario_is_recorded_at_its_listed_name ok
- AC23 — met: `check_artifacts.rs` check_scenario_open_questions has no grandfather rule (driven: done spec blocking, no review.md); `framework/reference/analyze.md` §Scenario open questions '--fix reverts nothing'; gate still blocks (driven)
- AC24 — met: `read_spec.rs` collector has no cap; `pipeline_view.rs` questions_item lists all and collapses past the read size to a count naming the file; test past_the_rows_and_names_each_list_collapses_in_its_order ok
- AC25 — met: `check_review_gate.rs` guidance offers target+clarify or move to Resolved Questions with trigger (driven; test the_gate_guidance_offers_both_exits ok); `framework/reference/analyze.md` §Scenario open questions 'offering both exits'
- AC26 — met: parser reads only `## Open Questions`; driven (Resolved item ignored); test a_question_deferred_into_resolved_questions_does_not_block ok
- AC27 — met: no Deferred section or skip marker in `read_spec.rs`, `check_review_gate.rs` or `framework/templates/spec/scenario.md`; only is_placeholder_question's none-items are skipped
- AC28 — met: 022 scenarios `scenario-open-question-signal.md`, `scenario-question-parser-fix.md`, `unreadable-scenario-is-reported.md` back-link 046; `specs/022-deterministic-runtime/data-model.md` documents both fields; 066 data-model Check 2 and 067 data-model scenario-open-questions bullet carry the gate block and family
- AC29 — met: `framework/constitution.md` carries the §spec-lifecycle done-row and §readiness-check amendments, landed outside 022
- AC30 — met: `framework/reference/analyze.md` §Scenario open questions states --fix reverts nothing; `check_artifacts.rs` review-state-drift has no scenario-question condition; `specs/067-analyze-and-audit-checks/data-model.md` scenario-open-questions bullet
- AC33 — met: `framework/commands/clarify.md` Gate paragraph, steps 2, 3, 6 and `framework/reference/clarify.md` hot-path scenario walk and Recovery step 3 (confirmed recovery walks scenarios, writes only the scenario files it resolves; declined recovery exits before any walk); tests an_exec_clarify_asks_each_scenario_question_after_the_bodys_naming_its_file, an_exec_clarify_with_only_a_scenario_question_asks_it, a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there ok

## Observations

- other: §Scenario open-question report's wording sends the user to `/{project}:target {feature}/<scenario>` then `/{project}:clarify` for each scenario left open, though a re-run of the feature-targeted `/{project}:clarify` now walks those questions too — `framework/reference/clarify.md` — **waived**: AC31 requires the report to name the scenario-targeted command that resolves the questions; naming the feature-targeted re-run instead is an edit to AC31, not a fix in the run (decided by the rule)
- test: the `REGISTRY` fixture in `check_artifacts`' tests still carries the MCP registration table's scope column, which `agent_scaffold_destinations` does not read — `runtime/src/primitives/check_artifacts.rs` — **waived**: the fixture mirrors the real file's table shapes, and the real MCP registration table carries the column (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `specs/014-reclarify-backedge/spec.md`

## Unexamined governance

*None.*

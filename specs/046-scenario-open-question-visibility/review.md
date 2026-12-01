---
spec: 046-scenario-open-question-visibility
last-run: 2026-12-01T13:37:45Z
reviewed-against: 320d3bd65d31e4a0b4bc99d4d83fb2aed09d46b9
diff-base: 215168cca968937d88fc2823a38fba30ef18b75d
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 7
scope: 13
unread:
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/mod.rs
  - runtime/src/interpreter/payload.rs
  - runtime/src/primitives/check_artifacts.rs
  - runtime/src/primitives/check_review_gate.rs
  - runtime/src/schema/primitives.rs
excluded: 0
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
  deferred: 1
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
  - key: "bug: a scenario-targeted ductus exec clarify walk asks the spec body's questions rather than its scenario's, as clarify.md steps 1, 6 and 14 say it should not, and task 10 kept and documented that as asking the body's list alone — `runtime/src/interpreter/mod.rs`"
    outcome: deferred
    target: specs/022-deterministic-runtime/tasks.md
    task: "69"
    reason: "the agent's recommendation, adopted by the operator, 2026-11-30: the same defect class as task 69 (exec clarify not following the command's branches), unreachable until that task's step-3 fix lands"
    decided-at: 2026-12-01T04:08:04Z
    decided-by: andy@stone.dev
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
---

# Review — 046-scenario-open-question-visibility

## Summary

Window 215168cc..320d3bd6 (base-source last-review: the review recorded at 215168cc), whose code change is 046 task 12 (320d3bd6): check-artifacts records an unreadable scenario at the path read-spec's scan read. Read by the rule the operator chose for this spec's review on 2026-11-30, entries up to 95 KB whole and larger ones at this window's hunks: runtime/src/primitives/read_spec.rs, both mutation lists and 046's spec.md, plan.md, tasks.md and analysis.md are read, the three artifacts as their whole read in the previous run plus this window's diff; runtime/src/primitives/check_artifacts.rs at its hunks (check_scenario_open_questions, its call site and the two new tests) and runtime/CHANGELOG.md at its [Unreleased] section are listed unread with mod.rs, payload.rs, check_review_gate.rs and schema/primitives.rs, which have no hunk in this window and stay unread from the last record. So 7 of 13 entries are examined. One passes part ran all five passes against the five loaded rule files (231,962 bytes, read whole earlier in this review) and found nothing; two criteria parts judged all 32 criteria met at 320d3bd6, driving AC1, AC14, AC22 and AC32 live with the rebuilt binary (an unreadable Foo.MD recorded at scenarios/Foo.MD below done and at done) and resting the rest on their earlier evidence where neither commit touches the code. Three stored decisions apply unchanged, and one observation, the scan's two parallel lists, is waived by the rule. No fix, so no fix round.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 7 commits in the window no spec claimed.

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

- AC1 — met: read-spec at 320d3bd6 live: entry {scenario:Q,file:Q.MD,text} separate from open-questions; test scenario_questions_name_the_file_the_listing_names passes
- AC2 — met: body-count derivation untouched; rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC32 — met: live at 320d3bd6, unreadable Foo.MD: read-spec lists it in scenario-files-unreadable; in-progress check-artifacts skipped artifact-unreadable at specs/995-i/scenarios/Foo.MD (listed name, case kept); done: blocking finding at that path per AC22; gate does not block
- AC31 — met: framework/commands/clarify.md and framework/reference/clarify.md are unchanged since 215168cc (git log empty for framework/ over 215168cc..320d3bd6), so the earlier text read (report on every exit, naming, suppression) stands; 320d3bd6 touches no clarify text.
- AC4 — met: rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6; check_review_gate.rs untouched by 320d3bd6
- AC5 — met: rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC6 — met: rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC7 — met: framework/constitution.md unchanged since 2a67fb34's amendments (no commit in 215168cc..320d3bd6 touches it); §spec-lifecycle done row and §readiness-check still carry the scenario-question language.
- AC8 — met: target.md unchanged; read-spec on the fixture with the current build still returns scenario-open-questions with scenario/file/text per entry.
- AC9 — met: target.md unchanged; current-build read-spec/render-status order 'apple' before 'Zed' (case-insensitive filename order).
- AC10 — met: target.md unchanged since the earlier read; recommends scenario-targeted clarify rather than implement.
- AC11 — met: Re-ran render-status from the current build over the fixture: '3 (3 open)' and '2 (2 open)' suffixes, plain '1' where the only question sat in a comment; dashboard 64 and pipeline_view 18 lib tests pass; the changed scan (unreadable paths) is not read by the dashboard's counts.
- AC12 — met: Current-build render-status: 'clarify (scenario)' for in-progress and done specs and a 'Scenario questions:' callout naming each spec and scenario.
- AC13 — met: Current-build render-status: recovery specs with scenario questions show 'clarify (recovery)' with both the Recovery and Scenario-questions callouts.
- AC14 — met: live at 320d3bd6: done spec with scenario Q.MD question gives blocking finding at specs/996-q/spec.md naming scenario Q; in-progress advisory (earlier run); check_artifacts scenario tests (3) and unreadable tests (8) pass
- AC15 — met: check_scenario_open_questions still returns silently on empty questions and no unreadable paths; earlier live no-scenarios run; unreadable-path change adds nothing when scenarios/ absent (NotFound not pushed)
- AC16 — met: parse_open_questions call unchanged by the two commits; rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC17 — met: section walker unchanged; rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC18 — met: is_placeholder_question unchanged; rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC19 — met: amend.md unchanged; current-build check-owed-work on the fixture still gives owes:false for a scenario question alone, and my earlier create-scenario+append-task run gave owes:true via the appended task with spec.md byte-identical.
- AC20 — met: rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC21 — met: rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC22 — met: live at 320d3bd6 on done spec with invalid-UTF-8 Foo.MD: blocking scenario-open-questions finding path specs/994-d/scenarios/Foo.MD (listed name, not rebuilt Foo.md); gate (995-i in-progress) yields no scenario block (not-reviewed); tests an_unreadable_scenario_is_recorded_at_its_listed_name, a_scenarios_directory_that_refuses_a_listing_is_recorded_as_itself pass
- AC23 — met: live blocking finding at done with no review.md persists (996-q); --fix text in analyze.md/reference unchanged by the commits
- AC24 — met: Pipeline view re-checked on the current build (dashboard/pipeline_view/render_status tests pass, all 7 question lines listed uncapped); the read-size cut path (question lines counted, lists-file named) rests on my earlier run at 95a88dc6 plus pipeline_view tests past_the_* passing now, since 320d3bd6 does not touch pipeline_view.rs.
- AC25 — met: rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC26 — met: rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC27 — met: rests on earlier evidence (live run + tests); unchanged by 215168cc/320d3bd6; read_spec 48, check_review_gate 100 tests re-pass at 320d3bd6
- AC28 — met: 022 scenarios and 022/066/067 data-models are untouched by 215168cc..320d3bd6 (empty git log); back-links and recorded field, gate check and finding family stand as earlier read.
- AC29 — met: Same evidence: both amendments landed in 2a67fb34 feat(046), a 046 commit, and nothing since changes them.
- AC30 — met: analyze.md/reference --fix text unchanged; finding stays blocking at done (live 996-q); gate still blocks in-progress
- AC33 — met: Host text unchanged since 215168cc; exec path (scenario-path from read-spec's file entry) re-run on the current tree: cargo test --lib clarify 13 passed, read_spec 48 passed incl. scenario_questions_name_the_file_the_listing_names; 320d3bd6 only adds unreadable paths to the scan and leaves read-spec's public result unchanged; the declined-recovery exit and the 022 task 69 step-3 halt are as in my earlier report.

## Observations

- test: the check_artifacts REGISTRY fixture carries a scope column the parser does not read — `runtime/src/primitives/check_artifacts.rs` — **waived**: the fixture mirrors the real file's table shapes, and the real MCP registration table carries the column (decided by the rule)
- bug: a scenario-targeted ductus exec clarify walk asks the spec body's questions rather than its scenario's, as clarify.md steps 1, 6 and 14 say it should not, and task 10 kept and documented that as asking the body's list alone — `runtime/src/interpreter/mod.rs` — **deferred** to `specs/022-deterministic-runtime/tasks.md` task 69
- other: AC32 says /analyze records an unreadable scenario as an unexamined target, while on a done spec check-artifacts records AC22's blocking finding instead — `specs/046-scenario-open-question-visibility/spec.md` — **waived**: AC22 states the done case, a blocking finding, and AC32 the case below done, a skipped target; both keep an unreadable scenario from reading as examined and clean, the distinction AC32 exists for, so the overlap misstates no behavior (decided by the rule)
- other: read_spec's scenario scan keeps `unreadable` and `unreadable_paths` as two parallel lists filled in step at its two push sites, a pairing a single list of pairs would make structural — `runtime/src/primitives/read_spec.rs` — **waived**: the two lists are pushed together at the scan's two sites in one function, and the recorded path is pinned by tests whose mutants (M1 and M2 of unreadable-scenario-paths-046.py) fail on a slip, so one list of pairs would change no behavior (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

---
next-task: 13
---

# 046 — Scenario open-question visibility Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 10. Feature-targeted clarify resolves scenario open questions (AC33)

- [x] `framework/commands/clarify.md` and `framework/reference/clarify.md`: a feature-targeted run walks each scenario carrying open questions after the spec body's, in `read-spec`'s scenario order and one question at a time, in every gate branch, the `already {status}` and `done` branches included, moving each answer to its scenario's `## Resolved Questions`; the Gate table, step 2's branches, Scope Boundaries' writes and the **Scenario open-question report** say so, and the count each branch turns on stays the body's
- [x] `runtime/src/interpreter/mod.rs`: `/clarify` step 6's `askClarifyQuestion` round trips cover a feature-targeted run's scenario questions after the body's, each request naming its scenario. The runtime core is 022's surface, and 022's scenarios already link to 046 (`scenario-open-question-signal` among them), so a `cross-spec-impact:` entry on 046 would read discharged at once and hold nothing: the next item's correction of that scenario is what records the change in 022
- [x] The sibling statements of the old boundary are corrected: 022's scenario `scenario-open-question-signal`, whose Cross-spec impact paragraph says resolution is independent and quotes 046's former heading, and 009's spec, whose Edge Cases bullet on feature-level clarify says the user must target the scenario
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): a feature-targeted exec walk over a spec with no body question and one scenario question asks it and writes the answer to that scenario; the body's count and the branch it takes are unchanged; any golden the change moves is re-blessed alone
- [x] 046's plan design record gains the decision, AC33 replacing the former AC3, and its Affected Files table the files above

- **Done when**: AC33's behavior holds on both the host and exec paths, its tests pass and fail with the behavior removed, and the stale sibling statements are corrected

## 11. Disposition out-of-spec finding: exec clarify dispatches step 3's recovery set-status on every walk

- [x] `runtime/src/interpreter/mod.rs` — `ductus exec clarify` dispatches step 3's recovery-branch `set-status` whatever the spec's status: probed on scratch `draft`, `in-progress` and `done` specs with no body question and one scenario question, each walk halted at step 3 with `primitive-args-mismatch` (`missing field from`) before step 6 asked anything, and a session seeded with `from`/`to` would have the step write that status before any question is asked. `framework/commands/clarify.md` step 3 runs only on the recovery branch, and step 13 binds `draft` → `clarified`. This is 022 task 66's defect class (each `set-status` step binds the session's one `from` and `to`) on `/clarify`, in 022's exec walker. Found while implementing task 10. — deferred to `specs/022-deterministic-runtime/tasks.md` task 69, reopening 022 `done` → `in-progress` (the agent's recommendation, adopted by the operator, 2026-11-30)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

## 12. check-artifacts records the path of the scenario file or directory it could not read (QUAL-GROUND-001)

- [x] `runtime/src/primitives/read_spec.rs` and `runtime/src/primitives/check_artifacts.rs`: `check_scenario_open_questions` rebuilds each unreadable scenario's path as `scenarios/{slug}.md` from `SpecRead`'s unreadable list, which holds `scenarios/` itself when the directory refuses a listing and the stem of a file the shared listing accepts with an `.MD` extension or a leading dot, so the recorded target can be `scenarios/scenarios/.md`, or `Foo.md` for an unreadable `Foo.MD`. `SpecRead` carries each unreadable entry's path, the listed file or the directory, and the family records that path; the public `read-spec` result is unchanged. Found during 046's review, fixed in 046 (the agent's recommendation, adopted by the operator, 2026-12-01)
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): an unreadable `Foo.MD` is recorded at `scenarios/Foo.MD`, and a `scenarios/` that refuses a listing at the directory itself

- **Done when**: check-artifacts records the path of the scenario file or directory that could not be read, never one rebuilt from the slug, and the tests pass and fail with their behavior removed

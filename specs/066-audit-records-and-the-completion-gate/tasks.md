---
next-task: 36
---

# 066 — Audit Records and the Completion Gate Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 33. The gate blocks on spec-body open questions (AC7)

The gap AC7 closes, and the probe that passed the gate with a body question whose `spec-integrity` finding was deferred to another spec's work, are `9aba6d1c`'s commit message.

A fixture in `runtime/src/primitives/check_review_gate.rs` with a ticked criterion stops at `review-owed`, before any analyze check, until a review judges it met: the records `REVIEWED_CLEAN` and `seed_with_current_digest_over` write carry no criteria verdicts, and `a_criterion_no_review_judged_owes_a_review_and_is_named` clears one with `write_review::run`'s `criteria`. Write the analysis after the review, since `review.md` is one of its subjects, and commit the review record before calling the gate.

Once every box here is ticked, 066 owes `/ductus:review`, which judges AC7, with its record committed, then `/ductus:analyze`, then `/ductus:implement`'s completion gate.

- [x] `runtime/src/primitives/check_review_gate.rs` `run_with_lint`: block while `read_spec::parse_open_questions(body, "Open Questions")`, the parser `read-spec` counts with, returns an entry for the body the function already splits, as its own `ReviewGateBlock` variant in `runtime/src/schema/primitives.rs`, ahead of the review and analysis records; `scenario_question_block` is the model
- [x] Tests in that file, both directions, each proven to fail with its behavior removed (`QUAL-TEST-001`): with every other check passing, a body question blocks with the new variant even when `analysis.md` records its `spec-integrity` finding deferred to another spec's unfinished work through `write_analysis::run`; moved to `## Resolved Questions`, it no longer blocks
- [x] `runtime/src/schema/descriptions.rs` `CHECK_REVIEW_GATE` names the check in its order; `runtime/CHANGELOG.md` [Unreleased] entry; 066's `## The completion gate` section and `data-model.md`'s gate-check list name the new block
- [x] 066's plan design record gains the decision, with its place among the gate's checks and why, and its Affected Files table the files above

- **Done when**: AC7's tests pass and fail with the check removed, and the runtime checks and anchor check pass.

## 34. Disposition out-of-spec finding: `ductus exec implement` reaches `set-status` past a blocked `check-review-gate`

- [x] `runtime/src/interpreter/mod.rs` — `handle_primitive` merges step 11's blocked `check-review-gate` result into the context and the walk goes on, and `handle_gate` never reads its `passed`, so a confirmed step-12 `gate-confirm`, whose prompt is the step's static prose rather than the gate's message, dispatches step 13's `set-status` to `done` with the gate blocked; `runtime/tests/golden/implement-basic.jsonl` reaches that gate-confirm with the fixture's `review.md` at `last-run: null`. Found by reading those two while implementing task 33 (the handoff's unexamined question), then confirmed by running `runtime/target/release/ductus exec implement` at `65f6f782` over copies of `runtime/tests/fixtures/implement-basic/` built outside the tree as `runtime/tests/parity.rs`' `stage_fixture` builds them, the gate blocked on `markdown-lint` each time: confirmed, step 13's `set-status` is dispatched and fails only on the stale `from` its session seeded (`planned`); and with the spec at `in-progress` and the session seeded `from = "in-progress"`, `to = "done"`, step 4's `set-status`, which `framework/commands/implement.md` says to skip on an `in-progress` spec, writes `done` before any task is walked, so the spec ends `done` with the gate blocked. Both `set-status` steps take the session's one `from` and `to`. 022's scenario `implement-completion-gate` states the halt at step 11 and the `set-status` after step 12 that the walk breaks — deferred to `specs/022-deterministic-runtime/tasks.md` task 66, reopening 022 `done` → `in-progress` (the agent's recommendation, adopted by the operator, 2026-11-30)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

## 35. Fix what 079's re-judging of stored waivers deferred here (AC34)

- [x] On the `ductus exec` path, `mark_each_verdict` (`runtime/src/interpreter/mod.rs`) returns the first `mark-criterion` error, a changed-since-read refusal included, so the walk halts with earlier verdicts ticked, while the scenario `criteria-are-verified-in-review` says a refused tick leaves the criterion as it was and is reported beside its verdict: report each refusal in `criteria-marked` beside its verdict and go on, with a test
- [x] `runtime/src/primitives/line_citations.rs` `find` skips any token after `:` or `@`, meant for a URL's host and `user@host:22`, so a citation in a URL's path (a blob link with a line number after the file's name) or after a bare colon (`see:` then a path and a line number) goes unreported, against 067's AC5 (no citation is exempt): narrow the exclusion to a URL's authority, as 067's AC5 governs, with a test

079's task 54 judged both items no real bug under AC34, since only a race and an unused citation form reach them, and kept them as work because the code breaks the scenario `criteria-are-verified-in-review` and 067's AC5 (the agent's recommendation, adopted by the operator, 2026-12-09).

- **Done when**: a refused tick is reported beside its verdict and the walk goes on, and the citation exclusion is the one AC5 states, each tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

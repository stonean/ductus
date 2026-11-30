---
next-task: 34
---

# 066 — Audit Records and the Completion Gate Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 33. The gate blocks on spec-body open questions (AC7)

The gap AC7 closes, and the probe that passed the gate with a body question whose `spec-integrity` finding was deferred to another spec's work, are `9aba6d1c`'s commit message.

A fixture in `runtime/src/primitives/check_review_gate.rs` with a ticked criterion stops at `review-owed`, before any analyze check, until a review judges it met: the records `REVIEWED_CLEAN` and `seed_with_current_digest_over` write carry no criteria verdicts, and `a_criterion_no_review_judged_owes_a_review_and_is_named` clears one with `write_review::run`'s `criteria`. Write the analysis after the review, since `review.md` is one of its subjects, and commit the review record before calling the gate.

Once every box here is ticked, 066 owes `/ductus:review`, which judges AC7, with its record committed, then `/ductus:analyze`, then `/ductus:implement`'s completion gate.

- [ ] `runtime/src/primitives/check_review_gate.rs` `run_with_lint`: block while `read_spec::parse_open_questions(body, "Open Questions")`, the parser `read-spec` counts with, returns an entry for the body the function already splits, as its own `ReviewGateBlock` variant in `runtime/src/schema/primitives.rs`, ahead of the review and analysis records; `scenario_question_block` is the model
- [ ] Tests in that file, both directions, each proven to fail with its behavior removed (`QUAL-TEST-001`): with every other check passing, a body question blocks with the new variant even when `analysis.md` records its `spec-integrity` finding deferred to another spec's unfinished work through `write_analysis::run`; moved to `## Resolved Questions`, it no longer blocks
- [ ] `runtime/src/schema/descriptions.rs` `CHECK_REVIEW_GATE` names the check in its order; `runtime/CHANGELOG.md` [Unreleased] entry; 066's `## The completion gate` section and `data-model.md`'s gate-check list name the new block
- [ ] 066's plan design record gains the decision, with its place among the gate's checks and why, and its Affected Files table the files above

- **Done when**: AC7's tests pass and fail with the check removed, and the runtime checks and anchor check pass.

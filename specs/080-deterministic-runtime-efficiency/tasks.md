---
next-task: 67
---

# 080 — Deterministic runtime efficiency Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 66. Fix what 079's re-judging of stored waivers deferred here (AC34)

- [ ] The Claude copy of `framework/commands/review.md`'s `select:` line omits `check-unreviewed-code`, which its project-review paragraph calls first for `--project` and `--all`, since `tool_loading::step_tools` reads numbered steps only, against AC29 (the line loads the tools its file invokes): widen the derivation to the Instructions' non-step paragraphs, or name the call in a step, as AC29 governs, with a test (three stored keys)

079's task 54 judged this no real bug under AC34, since its cost is one more tool search, and kept it as work because the code breaks AC29's contract (the agent's recommendation, adopted by the operator, 2026-12-09).

- **Done when**: every tool a command's Instructions call is on its `select:` line, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

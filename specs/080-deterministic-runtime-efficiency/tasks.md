---
next-task: 67
---

# 080 — Deterministic runtime efficiency Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 66. Fix the real bug 079's re-judging of stored waivers deferred here (AC31)

- [ ] The Claude copy of `framework/commands/review.md`'s `select:` line omits `check-unreviewed-code`, which its project-review paragraph calls first for `--project` and `--all`, since `tool_loading::step_tools` reads numbered steps only, against AC29 (the line loads the tools its file invokes): widen the derivation to the Instructions' non-step paragraphs, name the call in a step, or amend AC29, with a test (three stored keys)

- **Done when**: every tool a command's Instructions call is on its `select:` line, or AC29 says which are not and why, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

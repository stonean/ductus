---
next-task: 67
---

# 080 — Deterministic runtime efficiency Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 66. Fix what 079's re-judging of stored waivers deferred here (AC34)

- [x] The Claude copy of `framework/commands/review.md`'s `select:` line omits `check-unreviewed-code`, which its project-review paragraph calls first for `--project` and `--all`, since `tool_loading::step_tools` reads numbered steps only, against AC29 (the line loads the tools its file invokes): widen the derivation to the Instructions' non-step paragraphs, or name the call in a step, as AC29 governs, with a test (three stored keys)

079's task 54 judged this no real bug under AC34, since its cost is one more tool search, and kept it as work because the code breaks AC29's contract (the agent's recommendation, adopted by the operator, 2026-12-09).

The fix is decided (the agent's recommendation, adopted by the operator, 2026-12-16): reword the project-review paragraph's call ("in place of the scope primitive calls the check-unreviewed-code primitive") to the invocation form the derivation already reads, invokes `check-unreviewed-code`, as "Where a named section lives" invokes `read-section` (`cited_tools`' doc comment in `runtime/src/primitives/tool_loading.rs`). Measured over the 17 command sources, that, naming the call in step 1, and widening `step_tools` to bare names outside the steps each add this one tool to review's line and change no other line, since `dashboard` and `resolve-feature`, also named there, load with the session. The bullet cannot carry that form, since the parser refuses a backticked primitive in a list no numbered step holds (`orphan_primitives` in `runtime/src/parser/mod.rs`), so the invocation goes in the plain "A project review." paragraph above the bullets and the bullet keeps the bare name (the agent's recommendation, adopted by the operator, 2026-12-16). Then regenerate the installed copies (`scripts/gen-claude-commands.sh`) and add a test that review's generated `select:` line holds `check-unreviewed-code`, proven to fail without the rewording. `check-stuck` reads this spec stuck on 079's three commits that wrote this task (49b8d8939, 9bb28ed99, 6451ddbea), none an attempt at it; the operator said to proceed (2026-12-16).

- **Done when**: every tool a command's Instructions call is on its `select:` line, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

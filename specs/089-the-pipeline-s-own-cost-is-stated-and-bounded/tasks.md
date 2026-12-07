---
next-task: 11
---

# 089 — The pipeline's own cost is stated and bounded Tasks

Tasks derived from the [plan](plan.md). Complete in order.

<!-- Each task should be small enough to implement and verify independently.
     Mark subtasks as they are completed. Every task MUST close with a
     `- **Done when**: …` line stating its completion condition — the
     tooling reads this exact form to confirm the task is fully specified.

     A task body may also carry working notes — what the next session needs
     to resume it: the mechanics, the order, what is left on disk — placed
     as §tasks-phase says. Write them as prose on the pending task they
     concern, so they go when the task is pruned. Put an ordering constraint
     on the task that must wait, never above the first task or under a
     heading of its own, which outlive every task; and never write a note as
     a checkbox, which would count toward the task's completion. Anything
     that must outlast the task belongs in its durable home first.

     Schedule no review, analysis or completion gate as a task: they run
     once every box here is ticked, and refuse to record before then, so
     what a spec owes them is prose on its pending task. -->

## 10. Fix the real bug 079's re-judging of stored waivers deferred here (AC31)

- [ ] Task 1 moved four code-convention Gotchas (the `set -e` trap, `check-artifacts`' `skipped` array, the `ductus-vX.Y.Z` literal, the CLI boolean flag) from `AGENTS.md` into `.ductus/docs/agents/developing-ductus.md`, which `framework/reference/review.md` §Load rules does not load, so `/review` no longer applies them: route each where a review reads it (a comment or test at its site, by the constitution's §drift-prevention routing), or have `/review` load the part

- **Done when**: each of the four conventions sits where a review applies it; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

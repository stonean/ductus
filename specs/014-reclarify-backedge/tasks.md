---
title: "014-reclarify-backedge — tasks"
next-task: 11
---

# 014 — Re-clarify Back-Edge Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 10. Keep amend's offer to edit an ambiguous spec from writing an open question above `draft` (deferred from 011 task 8)

- [ ] `framework/commands/amend.md`'s scenario route (Refine the input (scenario route), step 1) offers to help edit an ambiguous or incomplete spec with no guard against an `## Open Questions` entry: on a `done` spec it stays `done` holding a question the question route refuses there, and on a `clarified`, `planned` or `in-progress` spec it skips the `→ draft` edge `append-question` takes. Hold the edit to Step 3 of §Groom decision tree in `framework/reference/groom.md`, as `framework/commands/groom.md`'s spec route is held (011's tasks 6 and 7), with a test beside `runtime/tests/groom_command.rs`'s

- **Done when**: amend's offer to edit an ambiguous spec never leaves a spec above `draft` holding an open question it wrote, and a test fails without the guard; deferred here by 011's task 8 (the agent's recommendation, adopted by the operator, 2026-12-08)

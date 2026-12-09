---
next-task: 32
---

# 041 — Spec Directory Pruning Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 30. prune-project's catalog search names each tracked file it could not read

The same `ProjectSearch` field serves 087's move search (087's task 18), so the two land as one change.

- [x] `search` in `runtime/src/primitives/prune_project.rs` skips a tracked file whose read fails (`let Ok(bytes) = std::fs::read(..) else { continue }`: a permission denied, a submodule's directory) and names it nowhere, while it lists a link leaving the project in `outside-project`; list each such file with its count in `ProjectSearch` and say so in its description, as QUAL-CLAIM-001 asks (deferred here from 022's review by the operator, 2026-12-04)
- [x] A test with an unreadable tracked file names it and fails with the listing removed

- **Done when**: a catalog search that could not read a tracked file names it and counts it, so a removal proposal with no referrer no longer reads the same over a file nobody read

## 31. Fix what 079's re-judging of stored waivers deferred here (AC34)

- [ ] After `prune --reset`, `/plan` writes `## 1.` onward by hand, reissuing numbers the reset removed, while AC21's first clause and the scenario `a-pruned-task-number-is-never-reissued`'s Behavior say a task number in use before a prune is never assigned to a new task and the scenario says the rule is `append-task`'s: make `/plan` number from the `next-task:` counter, as AC21 governs, with a test

079's task 54 judged this no real bug under AC34, since only a forced reset reaches it, and kept it as work because the code breaks AC21's contract (the agent's recommendation, adopted by the operator, 2026-12-09).

- **Done when**: no number a prune or reset removed is assigned again by `/plan` or `append-task`, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

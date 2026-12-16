---
next-task: 33
---

# 041 — Spec Directory Pruning Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 30. prune-project's catalog search names each tracked file it could not read

The same `ProjectSearch` field serves 087's move search (087's task 18), so the two land as one change.

- [x] `search` in `runtime/src/primitives/prune_project.rs` skips a tracked file whose read fails (`let Ok(bytes) = std::fs::read(..) else { continue }`: a permission denied, a submodule's directory) and names it nowhere, while it lists a link leaving the project in `outside-project`; list each such file with its count in `ProjectSearch` and say so in its description, as QUAL-CLAIM-001 asks (deferred here from 022's review by the operator, 2026-12-04)
- [x] A test with an unreadable tracked file names it and fails with the listing removed

- **Done when**: a catalog search that could not read a tracked file names it and counts it, so a removal proposal with no referrer no longer reads the same over a file nobody read

## 31. Fix what 079's re-judging of stored waivers deferred here (AC34)

- [x] After `prune --reset`, `/plan` writes `## 1.` onward by hand, reissuing numbers the reset removed, while AC21's first clause and the scenario `a-pruned-task-number-is-never-reissued`'s Behavior say a task number in use before a prune is never assigned to a new task and the scenario says the rule is `append-task`'s: make `/plan` number from the `next-task:` counter, as AC21 governs, with a test

079's task 54 judged this no real bug under AC34, since only a forced reset reaches it, and kept it as work because the code breaks AC21's contract (the agent's recommendation, adopted by the operator, 2026-12-09).

- **Done when**: no number a prune or reset removed is assigned again by `/plan` or `append-task`, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

## 32. Close the gaps task 31's create-plan-artifacts and /plan change left

- [ ] `runtime/src/primitives/create_plan_artifacts.rs` now writes text, not bytes: a CRLF template given a carried counter gets an LF frontmatter block (`tasks_counter::set` writes `\n` when it creates the block; `prune_tasks.rs`' `with_line_ending` and mutant M12 are the model), and `from_utf8_lossy` rewrites a template that is not UTF-8 where it should refuse it; keep the template's line ending, refuse such a template, add the case `runtime/tests/crlf_preservation.rs` asks of a primitive that starts writing text (or confirm its exempt list), and answer `BE-TXN-002` for the read-then-replace: a guarded write, or the reason no trigger is reachable
- [ ] Sweep by meaning who writes the `next-task:` counter, now `create-plan-artifacts` too: `runtime/src/primitives/tasks_counter.rs`' module doc, `APPEND_TASK`'s "written by prune-tasks" in `runtime/src/schema/descriptions.rs`, 041's `data-model.md` §The `next-task:` counter, 041's plan Affected Files row for `tasks_counter.rs`, `framework/commands/plan.md`'s exec-path scope note, and any 000 criterion or `docs/` text saying the host writes the task list by hand
- [ ] A test that fails when `/plan`'s step 7 stops writing tasks through append-task, as `runtime/tests/specify_command.rs` asserts specify's steps (for example, that plan's step tools include `append-task`)
- [ ] State step 7's cost in 041's plan decision, one append-task call per task where step 7 wrote the file once, and check 080's and 089's recorded `/plan` figures against it

- **Done when**: each item is fixed, every behavior change tested and proven to fail without it; found by the advisor's read of task 31's change before 041's review (2026-12-16)

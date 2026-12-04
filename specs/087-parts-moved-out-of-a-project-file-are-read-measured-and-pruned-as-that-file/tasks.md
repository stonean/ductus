---
next-task: 19
---

# 087 — Parts moved out of a project file are read, measured and pruned as that file Tasks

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

## 17. An absent parts directory is no orphaned reference (AC22)

- [x] `runtime/src/primitives/check_orphaned_references.rs` `compute`: an absent target that names a project file's parts directory itself, read from `project_parts::KINDS` and `parts_dir`, is not a finding; a missing file under one still is
- [x] Tests in that file, both directions: a fixture whose `AGENTS.md` carries the memory-routing line, with no parts written, reports nothing; one naming a missing file under `.ductus/docs/agents/` reports it. Each proven to fail with its behavior removed
- [x] `runtime/src/schema/descriptions.rs` names the exemption; `runtime/CHANGELOG.md` [Unreleased] entry
- [x] 027's `migration-chain-reference-integrity` and 067's `orphaned-reference-check` edge cases name the parts-directory exception and why; `framework/reference/analyze.md`'s orphaned-references line likewise
- [x] 087: `cross-spec-impact:` gains 027, discharged by a signpost in 027's spec; the plan's design record gains the decision and corrects its Cross-spec impact table and "Not impacted: 027"

- **Done when**: AC22's tests pass and fail with the exemption removed, the release build reports no finding on the adopter fixture, and the runtime checks and anchor check pass.

## 18. prune-project's move search names each tracked file it could not read

- [x] `search` in `runtime/src/primitives/prune_project/moves.rs` skips a tracked file whose read fails (`let Ok(bytes) = std::fs::read(..) else { continue }`) and names it nowhere, while it lists a link leaving the project in `move-outside-project`; list each such file with its count, through the `ProjectSearch` field 041's task 30 adds (deferred here from 022's review by the operator, 2026-12-04)
- [x] A test with an unreadable tracked file names it among a move's search and fails with the listing removed

- **Done when**: a move's referrer search that could not read a tracked file names it and counts it, so a move reporting no referrer no longer reads the same over a file nobody read

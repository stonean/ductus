---
next-task: 10
---

# 026 — Framework self-audit (`/audit`) Tasks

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
     that must outlast the task belongs in its durable home first. Example:

## 1. Create sessions table migration

- [ ] Write SQL migration for `sessions` table
- [ ] Run migration and verify schema

- **Done when**: the migration applies cleanly and `sessions` matches the data model.

## 2. Implement session store

Blocked on task 1: the store tests run against the migrated schema.

- [ ] Create `shared/auth/session.go` with Create, Get, Delete methods
- [ ] Write store integration tests against real PostgreSQL

- **Done when**: all store methods are covered by passing integration tests.

## 3. Update README link to migration guide

- [ ] Edit `README.md` to point at the new path

- **Done when**: the README link resolves to the new path.

-->

## 9. Fix the real bug 079's re-judging of stored waivers deferred here (AC34)

- [ ] `scripts/audit/lib.sh` `specs_root` reads only `.ductus/config.toml` and takes its first double-quoted `specs-root` line in any table, while the runtime's `Paths::load` parses `[paths] specs-root` as TOML from the newest config tier, so a single-quoted value or a key in another table makes Families 7, 8, 27 and 37 compare another tree: read it the runtime's way, with a case in `scripts/tests/test-audit-path-containment.sh`

- **Done when**: the audit's spec root is the runtime's for every valid config, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

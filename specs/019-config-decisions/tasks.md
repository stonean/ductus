---
next-task: 5
---

# 019 — Config-Persisted Decisions Tasks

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

## 3. `docs/configuration.md` documents every config key, held to the registry by a test (AC11)

- [x] Write `docs/configuration.md`: one entry per section and key `runtime/src/schema/config_keys.rs` recognizes, each with what it does, its default and what writes it, pointing at `framework/bootstrap/ductus.md` §Project Configuration for the schema, carrying the `[pinned]` example and every point 063's AC17 and 075's AC16 state of `[artifacts] read-size-bytes`
- [x] Replace `README.md`'s Configuration list with a pointer to `docs/configuration.md`, and correct AC10's text to: The README's Configuration section points to `docs/configuration.md`, which carries the `[pinned]` example.
- [x] Add a test to `runtime/src/schema/config_keys.rs` holding `docs/configuration.md` to the registry in both directions, and a fixture test proving it reports a key removed from the document, a key the registry lacks, and a document it finds nothing in
- [x] Add `docs/configuration.md` to every trigger of `.github/workflows/runtime.yml`, which runs the test
- [x] Update 019's plan (Overview, the unknown-keys decision, Affected Files, Trade-offs) and the spec's Schema paragraph to name `docs/configuration.md`

- **Done when**: the test passes, its fixture test reports a removed key, an unknown key and an empty document, and `README.md`'s Configuration section points to `docs/configuration.md`

## 4. Disposition out-of-spec finding: other specs state that the README documents configuration

- [x] `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — AC17 says the threshold setting is documented in `README.md`'s Configuration section; it moves to `docs/configuration.md` (task 3) — fixed: AC17's text names `docs/configuration.md`, which states all three points; it stays ticked and 063 stays `done`, the owner's approval of 2026-12-03
- [x] `specs/075-agents-md-holds-what-every-session-needs/spec.md` — AC16 names the README's `[artifacts]` entry — fixed: AC16's text names the entry in `docs/configuration.md`; it stays ticked and 075 stays `done`, the owner's approval of 2026-12-03
- [x] `specs/033-rule-surface-setting/plan.md`, `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` and `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md` — prose says the README documents a key — fixed: each names `docs/configuration.md`, and 087's Affected Files gains its row while its README row keeps the moved file's path
- [x] `specs/030-cross-service-references/plan.md`, `specs/040-configurable-specs-dir/plan.md`, `specs/075-agents-md-holds-what-every-session-needs/plan.md` and `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md` — an Affected Files row says the README documents a key — fixed: each row names `docs/configuration.md`, and 030's README row keeps what the README still documents

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

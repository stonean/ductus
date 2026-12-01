---
next-task: 36
---

# 084 — Reopen for owed code, review every code change Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 34. A done spec's review-owed reads as its next reopening's work

- [x] Implement the behavior described in `scenarios/review-owed-on-a-done-spec.md`

- **Done when**: `compute-review-scope` answers a `done` spec in the shape the scenario's resolved questions give, with a test that fails without it; its description in `runtime/src/schema/descriptions.rs` states the `done` case; and a spec below `done` reads as it did, its gate unchanged.

## 35. An uncommitted path under another spec's directory leaves a spec's review scope

- [ ] Implement the behavior described in `scenarios/uncommitted-paths-in-another-specs-directory.md`

- **Done when**: the scenario's described behavior is correctly implemented and tested.

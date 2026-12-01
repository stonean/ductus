---
next-task: 37
---

# 084 — Reopen for owed code, review every code change Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 34. A done spec's review-owed reads as its next reopening's work

- [x] Implement the behavior described in `scenarios/review-owed-on-a-done-spec.md`

- **Done when**: `compute-review-scope` answers a `done` spec in the shape the scenario's resolved questions give, with a test that fails without it; its description in `runtime/src/schema/descriptions.rs` states the `done` case; and a spec below `done` reads as it did, its gate unchanged.

## 35. An uncommitted path under another spec's directory leaves a spec's review scope

- [x] Implement the behavior described in `scenarios/uncommitted-paths-in-another-specs-directory.md`

- **Done when**: the scenario's described behavior is correctly implemented and tested.

## 36. Disposition out-of-spec finding: two of 079's scope tests pass on a first review's owned files, so mutants M36 and M37 survive

- [ ] `runtime/src/primitives/compute_review_scope.rs` — `a_path_another_specs_commit_also_changed_stays_in_scope` and `a_changed_path_no_walked_commit_names_stays_in_scope` (079's AC6) build on `two_specs`, which commits no review record, so each runs a first review whose `first_review_reads` puts the path back in scope from the spec's owned files (086's AC6) whatever `split_changes` does; `scripts/mutation/scope-attribution.py` M36 and M37 survive at `dd387df2` with no other change applied

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

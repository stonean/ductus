---
next-task: 38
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

- [x] `runtime/src/primitives/compute_review_scope.rs` — `a_path_another_specs_commit_also_changed_stays_in_scope` and `a_changed_path_no_walked_commit_names_stays_in_scope` (079's AC6) build on `two_specs`, which commits no review record, so each runs a first review whose `first_review_reads` puts the path back in scope from the spec's owned files (086's AC6) whatever `split_changes` does; `scripts/mutation/scope-attribution.py` M36 and M37 survive at `dd387df2` with no other change applied — fixed: each test commits a review record first and asserts a later review, and M36 and M37 are killed
- [x] `runtime/src/primitives/compute_review_scope.rs` — `a_path_left_open_survives_an_uncommitted_rename` leaves open a finding on `src/old.rs`, one of the spec's owned files, so a first review puts it back in scope when the record at `HEAD` is missed; `scripts/mutation/scope-attribution.py` M247 survives at `dd387df2` — fixed: the finding names a file only 002's commit changed, the test asserts the record was read, and M247 is killed
- [x] `runtime/src/primitives/write_review.rs` — `an_outcome_the_scope_holds_is_accepted` changes its planned file in a commit no spec claims, which since 083's AC17 gives the file to the one plan naming it, so its finding is accepted without the plan pattern and `scripts/mutation/outcomes-outside-the-scope-086.py` M5 survives at `dd387df2` — fixed: another spec's commit changes the file, and M5 is killed

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

## 37. The gate's review-owed guidance names the uncommitted paths that owe no review

- [x] `check_review_gate.rs`'s review-owed guidance says an uncommitted path counts whoever's it is; it names the two exceptions AC23 makes, a path under another spec's directory and one another open spec's plan holds, and a gate test asserts the wording

- **Done when**: the guidance names both exceptions, a test fails without the new wording, and no live artifact says an uncommitted path counts whoever's it is

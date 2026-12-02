---
next-task: 11
---

# 083 — Commits are attributed to specs without a subject convention Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 8. A plan gives a path of a commit no spec claims to its one spec (AC17)

- [x] In the commit that makes them true, correct each 083 passage AC17 makes false: AC12, AC13 and AC16, the Behavior bullet on the count, the "several commits", "declines the commit" and "outside `/{project}:implement`" edge cases, and the first Resolved Question's "What this gives up"; then sweep by meaning every live artifact `grep -ril 'no spec claim\|claimed by no\|unclaimed\|claims nothing\|names no spec'` lists, correcting each statement AC17 makes false
- [x] `CommitClaims::planned` and the rules reading it, per the plan's "A plan gives a path of a commit no spec claims"
- [x] `COMPUTE_REVIEW_SCOPE`, `CHECK_UNREVIEWED_CODE` and the CLI's unclaimed-code report name every way a commit is claimed
- [x] Fixtures, each a code-only commit under `PROJ-42 fix foo for spec 101`: a path one plan lists is that spec's in `compute-review-scope`, absent from `check-unreviewed-code`'s `unclaimed` and uncounted; a path no plan lists, and one two plans list, are the project's and counted; each proven to fail with the rule removed (`QUAL-TEST-001`)
- [x] 084's signpost, and 084 in 083's `cross-spec-impact:`
- [x] `runtime/CHANGELOG.md` unreleased entry

- **Done when**: AC17's fixtures pass and fail without the rule, both descriptions and the CLI report name every way a commit is claimed, every passage the sweep found states the current rule, and 084's signpost links back.

## 9. A fold from below `done` brings the paths a staging plan gave (AC18)

- [x] `FoldTest` in `runtime/src/primitives/compute_review_scope.rs` records with each folded spec the last commit holding it, and `FoldTest::brought` brings from each commit of the history the paths its plan alone gave it there, per the plan's "A plan gives a path of a commit no spec claims"
- [x] Fixtures in `runtime/src/primitives/compute_review_scope.rs` and `runtime/src/primitives/check_unreviewed_code.rs`: with a project review between a code-only commit and a fold below `done`, the path is in the scope of an upstream spec below `done` and reported under a `done` one; a fold from `done` brings no such path; a path changed before the staging spec existed is brought too; each proven to fail with its rule removed (`QUAL-TEST-001`), with mutants in `scripts/mutation/scope-attribution.py`
- [x] `COMPUTE_REVIEW_SCOPE` and `CHECK_UNREVIEWED_CODE` in `runtime/src/schema/descriptions.rs` state that a fold below `done` brings the paths its staging plan gave
- [x] In the commit that makes them true, correct each statement AC18 makes false, swept by meaning across the live artifacts that state what a fold brings (`grep -rilE 'fold[a-z]* (below|from)|brought|brings'`)
- [x] 051's signpost linking back to 083, and 051 in 083's `cross-spec-impact:`
- [x] `runtime/CHANGELOG.md` unreleased entry

- **Done when**: AC18's fixtures pass and fail without their rules, both descriptions state what a fold below `done` brings, every passage the sweep found states the current rule, and 051's signpost links back.

## 10. A plan that drops an entry strands a path a project review skipped (AC17)

- [ ] `runtime/src/primitives/commit_attribution.rs` — AC17 reads plans as they stand. A code-only commit whose path an open spec's plan alone lists is left out of a project review run then, and once the plan drops the entry the path is the project record's again (the spec's `excluded`), but the commit lies before the project record's window, so no review reads it and `check-unreviewed-code` reports nothing (a probe test in a scratch clone of `c26ac696`, 2026-12-01)

- **Done when**: A review reads such a path after its plan drops it, proven by a fixture that fails without the rule (`QUAL-TEST-001`), or the operator's disposition of the finding is written on this task.

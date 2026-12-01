---
next-task: 10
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

- [ ] `FoldTest` in `runtime/src/primitives/compute_review_scope.rs` records with each folded spec the last commit holding it, and `FoldTest::brought` brings from each commit made while the staging spec existed the paths its plan alone gave it there, per the plan's "A plan gives a path of a commit no spec claims"
- [ ] Fixtures in `runtime/src/primitives/compute_review_scope.rs` and `runtime/src/primitives/check_unreviewed_code.rs`: with a project review between a code-only commit and a fold below `done`, the path is in the scope of an upstream spec below `done` and reported under a `done` one; a fold from `done` brings no such path; a commit made before the staging spec existed is not brought; each proven to fail with its rule removed (`QUAL-TEST-001`), with mutants in `scripts/mutation/scope-attribution.py`
- [ ] `COMPUTE_REVIEW_SCOPE` and `CHECK_UNREVIEWED_CODE` in `runtime/src/schema/descriptions.rs` state that a fold below `done` brings the paths its staging plan gave
- [ ] In the commit that makes them true, correct each statement AC18 makes false, swept by meaning across the live artifacts that state what a fold brings (`grep -rilE 'fold[a-z]* (below|from)|brought|brings'`)
- [ ] 051's signpost linking back to 083, and 051 in 083's `cross-spec-impact:`
- [ ] `runtime/CHANGELOG.md` unreleased entry

- **Done when**: AC18's fixtures pass and fail without their rules, both descriptions state what a fold below `done` brings, every passage the sweep found states the current rule, and 051's signpost links back.

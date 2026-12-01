---
next-task: 9
---

# 083 — Commits are attributed to specs without a subject convention Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 8. A plan gives a path of a commit no spec claims to its one spec (AC17)

- [ ] In the commit that makes them true, correct each 083 passage AC17 makes false: AC12, AC13 and AC16, the Behavior bullet on the count, the "several commits", "declines the commit" and "outside `/{project}:implement`" edge cases, and the first Resolved Question's "What this gives up"; then sweep by meaning every live artifact `grep -ril 'no spec claim\|claimed by no\|unclaimed\|claims nothing\|names no spec'` lists, correcting each statement AC17 makes false
- [ ] `CommitClaims::planned` and the rules reading it, per the plan's "A plan gives a path of a commit no spec claims"
- [ ] `COMPUTE_REVIEW_SCOPE`, `CHECK_UNREVIEWED_CODE` and the CLI's unclaimed-code report name every way a commit is claimed
- [ ] Fixtures, each a code-only commit under `PROJ-42 fix foo for spec 101`: a path one plan lists is that spec's in `compute-review-scope`, absent from `check-unreviewed-code`'s `unclaimed` and uncounted; a path no plan lists, and one two plans list, are the project's and counted; each proven to fail with the rule removed (`QUAL-TEST-001`)
- [ ] 084's signpost, and 084 in 083's `cross-spec-impact:`
- [ ] `runtime/CHANGELOG.md` unreleased entry

- **Done when**: AC17's fixtures pass and fail without the rule, both descriptions and the CLI report name every way a commit is claimed, every passage the sweep found states the current rule, and 084's signpost links back.

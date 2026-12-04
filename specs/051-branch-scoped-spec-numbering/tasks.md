---
next-task: 41
---

# 051 — Branch-scoped spec numbering Tasks

Tasks derived from the [plan](plan.md). Complete in order.

Spent task sections are pruned per §tasks-phase; git history holds them, and the plan's Technical Decisions hold the decisions they settled.

## 40. A sequential directory whose slug holds a `.` is read by the grammar the data model settles

- [ ] Settle in `data-model.md` which production wins for a name both read: the grammar's `sequential := NNN "-" any`, not held to the slug grammar, against the sentence that sequential is recognized by the absence of a `.`
- [ ] Fix `parse_feature_dir` (`runtime/src/primitives/mod.rs`) to that grammar, with a test that `042-support-node-1.5` and `043-oauth2.1-support` parse as it says, shown to fail before the fix

- **Done when**: `dashboard` and `resolve-feature` report a sequential directory whose slug holds a `.` as 051's data model says, with no contradiction left in it, and a test proves it. Found by 022's review of 2026-12-04, deferred here by the operator.
- **What the decision turns on** (read 2026-12-04, before the question was put): `parse_feature_dir` splits a name on its first `.`, so today `042-support-node-1.5` parses as neither form and every corpus reader drops it, and `043-oauth2.1-support` parses as branch-scoped with identifier `043-oauth2`. `create_feature.rs`'s test `branch_identifier_is_sanitized_and_reported` accepts a tracker id `1111-PROJ` as `1111-proj.1-item-work`, the same shape as `043-oauth2.1-support`, so a name alone cannot tell the two forms apart. Letting `sequential := NNN "-" any` win breaks that accepted tracker shape. Holding sequential to no `.` keeps both legacy names dropped or misread. A third reading decides a name both forms parse by whether its `spec.md` carries `folds-into`, which creation always writes; its cost is unmeasured until `parse_feature_dir`'s callers are surveyed, which comes before the question goes to the operator with each option's cost.

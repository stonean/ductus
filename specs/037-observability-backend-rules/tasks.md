---
next-task: 9
---

# 037 — Backend observability rules Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 8. `BE-TRACE-002` binds only a service that records traces (AC8)

- [x] Narrow `BE-TRACE-002`'s Statement and Verification in `framework/rules/observability-backend.md` to a service that records traces, as AC8 and the plan's `BE-TRACE-002` row state
- [x] Update the spec's Rule set scope `TRACE` row and add a Resolved Question recording the decision, its evidence and its attribution
- [x] Record the change under `[Unreleased]` in `runtime/CHANGELOG.md`
- [x] Prove the trigger both ways with a fresh judge: not fired on the `specs/064-pi-host-support/plan.md` section that tripped it, fired on a traced service's plan that adds unspanned database work

- **Done when**: AC8 holds against the tree: the rule's Statement and Verification bind only a service that records traces, the spec, plan and changelog describe it, and the both-way judgment is reported in the task's commit.

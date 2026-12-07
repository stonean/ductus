---
next-task: 47
---

# 067 — Analyze and Audit Checks Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 46. Fix the real bug 079's re-judging of stored waivers deferred here (AC31)

- [ ] `runtime/src/primitives/derive_routing_candidates.rs` `claim_rank` trims `/` from both sides, so a directory named without its slash (`src/api`) matches a plan's `src/api/` entry as an exact claim and ranks ahead of a glob, where `compute-review-scope` would not match the pair and 022's scenario reads it as a directory: decide which, state it in `DERIVE_ROUTING_CANDIDATES` and the scenario, and test it

- **Done when**: a directory named without its slash ranks as its description and scenario say, agreeing with `compute-review-scope` or saying why not, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

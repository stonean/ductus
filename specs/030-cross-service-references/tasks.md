---
next-task: 20
---

# 030 — Cross-Service References Tasks

Tasks derived from the [plan](plan.md). Complete in order. Tests are first-class — each implementation task carries its own verification.

## 16. A runtime primitive performs link.md's Additive write

- [x] Implement the behavior described in `scenarios/registration-writes-through-a-primitive.md`

- **Done when**: the scenario's described behavior is correctly implemented and tested.

## 17. A malformed or scenario link to a registered service is classified

- [x] Implement the behavior described in `scenarios/malformed-and-scenario-links-are-reported.md`

- **Done when**: the scenario's described behavior is correctly implemented and tested.

## 18. A run that cannot read a service's checkout keeps its committed entries

- [x] Implement the behavior described in `scenarios/unreachable-services-keep-their-entries.md`

- **Done when**: the scenario's described behavior is correctly implemented and tested.

## 19. A link whose branch ref holds a slash resolves to its registered service

- [x] `derive-references` reads a link whose branch ref holds a `/` (`/blob/release/1.2/…`, `/-/tree/feature/x/…`) as its registered service's, as the data model's `branch-ref` row and the scenario `referenced-service-spec-root`'s *Branch ref unaffected* edge case state. `strip_branch_ref` in `runtime/src/primitives/derive_references.rs` drops a one-segment ref only, so such a link reads as unregistered and its scenario link is not harvested (030's fourth review, 2026-11-28; deferred here, the agent's recommendation, adopted by the operator, 2026-11-28)
- [x] A test that fails without the fix, a mutant in `scripts/mutation/cross-service-references.py`, and a `runtime/CHANGELOG.md` entry

- **Done when**: a link to a registered service on a branch ref holding a slash derives the entry the same link on a one-segment ref derives, and its test fails without the fix.

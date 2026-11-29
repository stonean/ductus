---
next-task: 22
---

# 030 — Cross-Service References Tasks

Tasks derived from the [plan](plan.md). Complete in order. Tests are first-class — each implementation task carries its own verification.

## 16. A runtime primitive performs link.md's Additive write

- [x] Implement the behavior described in `scenarios/registration-writes-through-a-primitive.md`

- **Done when**: the scenario's described behavior is correctly implemented and tested.

## 17. A malformed or scenario link to a registered service is classified

- [x] Implement the behavior described in `scenarios/malformed-and-scenario-links-are-reported.md`

- **Done when**: the scenario's described behavior is correctly implemented and tested.

## 18. A run that cannot read a service's checkout keeps the entries its block holds

- [x] Implement the behavior described in `scenarios/unreachable-services-keep-their-entries.md`

- **Done when**: the scenario's described behavior is correctly implemented and tested.

## 19. A link whose branch ref holds a slash resolves to its registered service

- [x] `derive-references` reads a link whose branch ref holds a `/` (`/blob/release/1.2/…`, `/-/tree/feature/x/…`) as its registered service's, as the data model's `branch-ref` row and the scenario `referenced-service-spec-root`'s *Branch ref unaffected* edge case state. `strip_branch_ref` in `runtime/src/primitives/derive_references.rs` drops a one-segment ref only, so such a link reads as unregistered and its scenario link is not harvested (030's fourth review, 2026-11-28; deferred here, the agent's recommendation, adopted by the operator, 2026-11-28)
- [x] A test that fails without the fix, a mutant in `scripts/mutation/cross-service-references.py`, and a `runtime/CHANGELOG.md` entry

- **Done when**: a link to a registered service on a branch ref holding a slash derives the entry the same link on a one-segment ref derives, and its test fails without the fix.

## 20. A link to a registered repo is read by its path from the repo

- [x] `derive-references` decides a link's service once, by the longest registered repo the link starts with, and reads its path from the repo: the path after the repo and any branch ref begins with the spec shape, and a branch ref holding `/` ends where that shape begins, as the scenario `malformed-and-scenario-links-are-reported` and the data model state. Each `/<root>/NNN-slug` position is matched to a service on its own, so a link to a registered repo with directories before the spec shape (`…/api/docs/specs/003-user/spec.md`) reads as `service: null` (030's fifth-review preparation, 2026-11-29; the agent's recommendation, adopted by the operator, 2026-11-29)
- [x] A test that fails without the fix, mutants in `scripts/mutation/cross-service-references.py`, and a `runtime/CHANGELOG.md` entry

- **Done when**: a link to a registered repo derives an entry only from a path that begins with the spec shape after the repo and any branch ref, and never `service: null`, and its test fails without the fix.

## 21. A link's path ends at its query or anchor

- [x] `derive-references` reads no `/<root>/NNN-slug` position after a link's first `?` or `#`: a `/` in a query or an anchor is no path segment, as the scenario `malformed-and-scenario-links-are-reported` states for an anchor or a query after the file. At 157a81b1 `…/api/blob/main/README.md?file=/specs/003-user/spec.md` derives `{api, 003-user}` and resolves `ok`, and an unregistered repo's query derives a `service: null` entry (found before 030's fifth review, 2026-11-29)
- [x] The branch-refs golden's slashed-ref links name specs no one-segment link names, so the block must hold their entries, and the 030 wording task 20 left saying a link's path holds a feature-directory segment says it begins with one
- [x] A test that fails without the fix, a mutant in `scripts/mutation/cross-service-references.py`, and a `runtime/CHANGELOG.md` entry

- **Done when**: no position after a link's first `?` or `#` derives an entry, registered or not, its test fails without the fix, and each slashed-ref link in the branch-refs golden derives an entry of its own.

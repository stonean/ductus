---
section: "Declaring a reference"
---

# Unreachable-services-keep-their-entries

## Context

Spec 030's fourth review, of task 17's code (2026-11-28), found that the `references:` index a run derives depends on whether the run can read each registered service's checkout. A run that reads it harvests scenario, plan, mistyped-file and wrong-root links with a `target`, as the scenario `malformed-and-scenario-links-are-reported` states, while a run that cannot read it derives only the `spec.md`-anchored shape. The shipped adopter CI (`framework/templates/ci/adopter-generators.yml`) runs `derive-references --write` on a runner with no sibling checkout and fails on a dirty tree, so it fails once a contributor with the checkout commits a `target` entry, and a contributor's pre-commit run without the checkout strips that entry. The scenario `referenced-service-spec-root` requires an index that does not depend on who runs it, and the operator decided that requirement stands (the agent's recommendation, adopted by the operator, 2026-11-28). The same review found `derive-references` reporting `drift: false` without saying which links it could not examine (`QUAL-CLAIM-001`).

## Behavior

- A run that cannot read a registered service's checkout never removes, adds or changes an entry for that service that only a run reading the checkout could derive. For each spec, an entry for such a service in the spec's `references:` block, as the run reads the file it rewrites, is kept as written while the body still holds a link that could have produced it: a link to that service whose path, after the branch ref and with any anchor or query dropped, holds the entry's `spec` as a feature-directory segment and equals the entry's `target`, or, for an entry with no `target`, is that spec's `spec.md`, `spec-and-plan.md` or directory under any one segment. A link a kept entry covers adds no entry of its own.
- A link to such a service that no entry in the block covers is harvested by the `spec.md`-anchored rule, as the scenario `referenced-service-spec-root` states, and an entry no link in the body covers is removed: neither needs the checkout.
- So a run that cannot read a checkout leaves the spec's index unchanged for that service's links, and the adopter CI's sync check, which reads the committed file, and a contributor's pre-commit run pass on an index a contributor with the checkout derived.
- The result names each spec holding a link to a registered service whose checkout the run could not read, as not examined for that service, with its count: a clean result with a non-empty list reads as in sync for what the run could read, never as every link examined (`QUAL-CLAIM-001`).

## Edge Cases

- A link first written by a contributor without the checkout gets no `target` entry until a run that reads the checkout derives it, and the drift that run reports is real.
- An entry is kept under its service's current alias only: after an alias rename it is re-derived as an uncovered link is.
- A run that reads the checkout derives as the scenario `malformed-and-scenario-links-are-reported` states, replacing a kept entry the checkout shows wrong.
- An unregistered repo's links are unchanged: no checkout is registered, so nothing is kept or reported for them.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

- **Q1: Which `references:` block are the kept entries read from?** **Resolved — the block in the spec file as the run reads it, the file it rewrites** (the agent's recommendation, adopted by the operator, 2026-11-29). In CI that is the committed block, and `--staged` and report-only derive the same index, since the block feeds only the derivation. Rejected: **HEAD's block** — a git read per spec on every run, four more states to report (no repository, no commit yet, the spec absent from HEAD, a blob that cannot be read), and a merge commit made without the checkout strips the `target` entries the merged branch brought, so the index again depends on who runs it.

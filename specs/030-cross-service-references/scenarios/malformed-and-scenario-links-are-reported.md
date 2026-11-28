---
section: "Resolving the linked status"
---

# Malformed-and-scenario-links-are-reported

## Context

Spec 030's review of 2026-11-28 judged AC7 and AC8 not met. `derive-references` (`runtime/src/primitives/derive_references.rs`, `find_spec_segment` and `reference_of`) harvests a body link only when its path holds `/<root>/NNN-slug/spec.md` or `spec-and-plan.md`, and, for a registered service whose checkout is reachable, only when `<root>` is that checkout's own spec root. Any other link to a registered repo never enters the `references:` index, so `resolve-references` never classifies it: a spec-shaped link with the wrong root segment (`runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md` pins that as intended), one with a mistyped file name, and a link to a scenario. Each gets no status and no finding. The spec's Behavior calls such a reference `broken`, and a scenario target `unknown — status unreadable`, and its Resolved Questions say a broken link never hides behind a benign unknown. No version built either case: the first harvester folded a scenario link into its feature's status, and the `spec.md` anchor the scenario `referenced-service-spec-root` added drops it. The operator decided the code is wrong (the agent's recommendation, adopted by the operator, 2026-11-28).

## Behavior

- A link to a registered service whose checkout is reachable, aimed at one of that service's specs but not resolving to one (a malformed URL), is harvested and classified `broken`: an Advisory `/{project}:analyze` finding, distinct from an unknown status (AC7).
- A link to a scenario of a spec in a registered, reachable service is harvested and classified `status-unreadable` when the scenario file exists, since a scenario has no status, and `broken` when it does not (AC8).
- A link to a registered repo that names no spec, such as its README or a source file, stays out of the index: a plain navigational link.
- The `references:` index holds what resolution needs to tell these outcomes apart, and stays derived from body links, never hand-authored (AC9).
- A link to an unregistered repo, or to a registered service that is not checked out, harvests as the scenario `referenced-service-spec-root` states.

## Open Questions

- Which links to a registered service whose checkout is reachable count as aimed at one of its specs, and so as malformed when they do not resolve, rather than as links to its other files? Candidates are a spec-shaped link whose root segment is not the checkout's spec root, one whose file is not `spec.md` or `spec-and-plan.md`, and one naming a spec directory with no file. The answer decides what `runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md` becomes.
- How does a `references:` entry carry a malformed or a scenario target: a field beside `service` and `spec`, or another encoding? A new entry shape changes the `references` row of the constitution's spec frontmatter schema and 030's data model.

## Resolved Questions

*None yet.*

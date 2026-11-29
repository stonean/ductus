---
section: "Resolving the linked status"
---

# Malformed-and-scenario-links-are-reported

## Context

Spec 030's review of 2026-11-28 judged AC7 and AC8 not met. `derive-references` (`runtime/src/primitives/derive_references.rs`, `find_spec_segment` and `reference_of`) harvested a body link only when its path held `/<root>/NNN-slug/spec.md` or `spec-and-plan.md`, and, for a registered service whose checkout is reachable, only when `<root>` is that checkout's own spec root. Any other link to a registered repo never entered the `references:` index, so `resolve-references` never classified it: a spec-shaped link with the wrong root segment (`runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md`, since renamed `refs-wrong-root-harvested.md`, pinned that as intended), one with a mistyped file name, and a link to a scenario. Each got no status and no finding. The spec's Behavior called such a reference `broken`, and a scenario target `unknown — status unreadable`, and its Resolved Questions say a broken link never hides behind a benign unknown. No version built either case: the first harvester folded a scenario link into its feature's status, and the `spec.md` anchor the scenario `referenced-service-spec-root` added drops it. The operator decided the code is wrong (the agent's recommendation, adopted by the operator, 2026-11-28).

## Behavior

- On a registered service whose checkout is reachable, a link counts as aimed at one of its specs, and is harvested, when its path, after the repo and any branch ref, begins with a feature-directory segment (`NNN-slug`, either form `parse_feature_dir` accepts) directly under either the checkout's spec root, whatever follows it or nothing, or any one segment followed by `spec.md` or `spec-and-plan.md`. The link's repo is the longest registered repo it starts with, and a branch ref holding `/` ends where such a path begins, so `…/blob/main/docs/specs/003-user/spec.md` reads as that spec on the branch `main/docs`: no URL tells such a ref from a directory after a one-segment ref (the agent's recommendation, adopted by the operator, 2026-11-29).
- Such a link resolves by its path in the checkout:
  - the spec's `spec.md` or `spec-and-plan.md`, or a bare link to the spec's directory, gives that spec's status, as today;
  - another file there that exists, a scenario or a plan, is `status-unreadable`, since it holds no status (AC8);
  - a path that does not exist, such as a wrong root segment, a mistyped file name or a mistyped slug, is `broken`: an Advisory `/{project}:analyze` finding, distinct from an unknown status (AC7).
- A link to a registered repo whose path, after the repo and any branch ref, begins otherwise, such as its README, a source file, its spec root's own `README.md` or a file under another directory (`…/api/docs/specs/003-user/spec.md`), stays out of the index: a plain navigational link, never `service: null`.
- A `references:` entry carries `target`, the link's path in the service's repo after the branch ref, only when the link is neither the spec's own `spec.md` or `spec-and-plan.md` under the checkout's spec root nor a bare link to its directory. Every other entry stays `{service, spec}`, byte for byte, so a reference that resolves today derives the same index. Entries deduplicate on service, spec and target. The index stays derived from body links, never hand-authored (AC9).
- A link to an unregistered repo harvests as the scenario `referenced-service-spec-root` states: only the `spec.md`-anchored shape, since the spec root cannot be read there. A link to a registered service that is not checked out keeps the entry the spec's `references:` block holds for it, as the scenario `unreachable-services-keep-their-entries` states, and one no entry covers takes that anchored rule.

## Edge Cases

- A `target` that leaves the checkout, through `..` or a link, is `broken` and never read, as a `spec` that leaves the spec root is today.
- Two links to one scenario are one entry. A link to a spec and a link to its scenario are two.
- An anchor or a query after the file (`spec.md#behavior`) is ignored, as today, and a directory link with or without its trailing `/` is the same entry.
- A run that cannot read the service's checkout keeps the entries the spec's `references:` block holds for it that only a run reading the checkout derives, and harvests a link no entry covers by the `spec.md`-anchored rule, as the scenario `unreachable-services-keep-their-entries` states, so the index does not depend on who runs it.

## Open Questions

*None — all resolved during `/ductus:clarify`.*

## Resolved Questions

- **Q1: Which links to a reachable registered service count as aimed at one of its specs?** **Resolved — a link whose path holds a feature-directory segment** (the agent's recommendation, adopted by the operator, 2026-11-28). The segment sits directly under the checkout's spec root, with any tail or none, or under any one segment with a `spec.md` or `spec-and-plan.md` tail, the anchor the unreachable tier already uses against false matches. The link resolves by its path: the spec's file or directory gives its status, another existing file is `status-unreadable`, and a missing path is `broken`, so `refs-wrong-root-rejected.md` becomes a broken reference. A link with no feature-directory segment stays navigational. Refined on 2026-11-29: the path is read after the repo and any branch ref and must begin with that segment, a ref holding `/` ending where it begins (the agent's recommendation, adopted by the operator, 2026-11-29). Rejected:
  - **Only the wrong-root and scenario shapes.** It leaves a mistyped file name, a link to a plan and a bare directory link silent.
  - **Every link to the repo that does not resolve to a spec.** It turns links to a service's README or source into false findings.
- **Q2: How does a `references:` entry carry what resolution needs?** **Resolved — an optional `target` field**, the link's path in the service's repo after the branch ref, written only when the link is not the spec's own file under the checkout's spec root or a bare link to its directory (the agent's recommendation, adopted by the operator, 2026-11-28). Every existing entry stays byte-identical. The constitution's `references` row, 030's data model, both primitives' descriptions and the goldens change with it. Rejected:
  - **The path on every entry.** It churns every adopter's existing `references:` blocks.
  - **The path encoded in `spec`.** `spec` stops being a slug, which the readout, analyze's findings and deduplication assume.

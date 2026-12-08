---
status: done
dependencies: []
next-criterion: 13
---

# 030 — Cross-Service References

When a project spans multiple services — each its own repo with its own `ductus` install — specs in one service routinely relate to specs in another: a frontend page uses a backend data model; a backend model is used by particular frontend pages. Without this spec `ductus` had no way to express that relationship across repos: the dependency graph, [§cross-spec-impact](../../framework/constitution.md#cross-spec-impact), and `/{project}:analyze`'s sibling-link checks are all sibling-only (`derive-dependencies` resolves `](../NNN-slug/…)` and nothing else, `runtime/src/primitives/derive_dependencies.rs` `harvest`; the checks are `check-artifacts`' families over a spec and its siblings, `runtime/src/primitives/check_artifacts.rs`).

This feature adds **informative cross-service references**: a spec can link a spec in another service, in either direction, and — when that service is checked out locally and registered — `ductus` shows the linked spec's lifecycle status next to the reference. The references are informative, never dependencies: they do not gate completion, do not enter the blocking dependency graph, and play no part in readiness or build ordering. The most `ductus` does is surface the linked spec's status; nothing more.

## Informative, not a dependency

- A cross-service reference is the `## See also` navigational class extended across repos. It records a relationship for context — it is never a constraint.
- It does not enter `dependencies:`, does not affect readiness, ordering, or completion, and never blocks a gate. One project's spec never waits on another project's spec to reach `done`.
- It is **bidirectional and author's-discretion**: a frontend page may reference the backend model it uses; a backend model may reference the frontend pages that use it. The same mechanism serves both directions.
- There is **no completeness requirement and no auto-discovery**. The producer maintains no derived consumer list; references in either direction are simply links the author chose to add. A forgotten reference is a missing navigational pointer, not a silent correctness gap — which is why author-authored references are acceptable here and do not trip the no-human-diligence Design Principle in [AGENTS.md](../../AGENTS.md) (that principle only bites when completeness is load-bearing).

## Behavior

### Declaring a reference

A spec declares a cross-service reference with a **standard markdown link to the linked spec's canonical repo URL** — for example `[api User model](https://github.com/acme/api/blob/main/specs/003-user/spec.md)`. This stays within [§text-first-artifacts](../../framework/constitution.md#text-first-artifacts)' "standard markdown links, not wiki-links": the link is real and resolves for a human in GitHub or any viewer. The URL is **identity and navigation only — it is never fetched**; `ductus` reads the linked spec from its local checkout, never over the network.

References are harvested into a derived **cross-service references index** (body links authoritative; the index is generated, never hand-authored), kept distinct from `dependencies:` so they never enter the blocking dependency graph.

### Resolving the linked status

A service is registered in `.ductus/config.toml [services]` with its canonical repo and its local, reachable checkout path:

```toml
[services.api]
repo = "https://github.com/acme/api"
path = "../api"
```

When the referenced service is registered, its checkout is reachable, and the linked spec resolves, `ductus` reads that spec's lifecycle `status` from its frontmatter — live, never cached — and surfaces it alongside the reference (e.g., in `/{project}:status` or when a spec's references are listed; the exact surface is a plan-phase detail). That is the entire payload: `draft`, `clarified`, `planned`, `in-progress`, or `done`. There is no baseline, no change detection, and no diff.

Otherwise the outcome depends on **what can be proven**, not a single catch-all "unknown" — the registry is **required for status resolution, optional for referencing**:

- **Unregistered** — the URL's repo matches no `[services]` entry. By design (referencing without the registry): a plain navigational link, status not attempted. Not an error.
- **Not checked out** — registered, but the local `path` is missing or not a usable checkout, a directory holding the spec root its own config names (`specs` by default): an empty directory is none. Status `unknown (service not checked out)`: informational, never blocking, and **never reported as broken** (with no checkout, nothing can be proven).
- **Broken reference** — registered and reachable, a link whose path begins with a feature-directory segment (the scenario `malformed-and-scenario-links-are-reported`), but the path does not resolve to an existing file in the checkout (a wrong root segment, a mistyped file name or slug, or the spec renamed, moved, deleted upstream). This is provable, so it is a **`/{project}:analyze` finding** — the cross-repo analog of a broken sibling link and a fixable defect in this spec — not a silent "unknown."
- **Status unreadable** — the linked file exists but its `status` cannot be read (no frontmatter, malformed YAML, no `status` field, a value outside the allowed set, or the link targets a scenario, which has no status). Status `unknown (status unreadable)`: surfaced, never silent; the defect is upstream's.

A self-reference — a URL pointing at the consumer's own repo — is a degenerate case left to the plan phase.

Reading a frontmatter `status` field from a local file is deterministic and runtime-eligible per [§runtime-boundary](../../framework/constitution.md#runtime-boundary). No semantic judgment is involved, and distinguishing "not checked out" (cannot prove) from "broken reference" (proven) is likewise a mechanical determination.

### Brownfield adoption

Introducing a reference into an existing spec is a body edit. Because references are informative — not dependencies, acceptance criteria, or behavior — adding or removing one leaves no unchecked box or unticked criterion, so a `done` spec stays `done`: it reopens only for owed work, per [§spec-lifecycle](../../framework/constitution.md#spec-lifecycle).

## Non-Goals

- **No change detection.** Only the linked spec's current lifecycle status is surfaced — no baseline, no "changed since you referenced it," no diffs, no breakage assessment.
- **No remote fetch or remote checkout.** The URL is never fetched; status is read from the local checkout. `ductus` adds no machinery to fetch or clone a repo (the tarball-fetch primitives were considered for an earlier, heavier framing and are excluded; see [See also](#see-also)).
- **No CI-specific cross-project functionality.** Status resolution runs only where the linked service is already locally present — a developer workstation, or a CI job that has itself checked out the sibling repo. Headless resolution without a local checkout shows status as unknown; building anything that reaches into other repos in CI is out of scope.
- **No producer-maintained or auto-discovered consumer list.** References are author-chosen, in either direction; `ductus` does not enumerate or scan repos to discover who references whom.

> **Signpost:** [079 — Review and analysis work converges](../079-review-and-analysis-work-converges/spec.md) made `resolve-references` check each spec file it may read, `spec-and-plan.md` included, for a link leaving the checkout, so such a file is broken and never read.

## Acceptance Criteria

- [x] AC1: A spec declares a cross-service reference as a standard markdown link to the linked spec's canonical repo URL; the URL is never fetched.
- [x] AC2: References are informative: they never enter `dependencies:`, never affect readiness, ordering, or completion, and never block a gate.
- [x] AC3: References are bidirectional — a spec may reference a spec in another service in either direction — and are author's-discretion, with no completeness requirement and no auto-discovered consumer list.
- [x] AC4: When the linked spec's service is registered in `.ductus/config.toml [services]` and its checkout is reachable, `ductus` surfaces the linked spec's lifecycle status (read live from frontmatter) next to the reference; no baseline, change detection, or diff is produced.
- [x] AC5: An unregistered reference (repo not in `[services]`) is a plain navigational link with status not attempted — not an error.
- [x] AC6: A registered reference whose checkout is missing or unusable shows status `unknown (service not checked out)`: informational, never blocking, never reported as broken.
- [x] AC7: A registered, reachable reference (a link whose path, after the repo and any branch ref, begins with a feature-directory segment under the checkout's spec root, or under any one segment before `spec.md` or `spec-and-plan.md`) whose path does not resolve to an existing file in the checkout (a wrong root segment, a mistyped file name or slug, a path leaving the checkout, or the spec renamed, moved or deleted upstream) is reported as a broken-reference `/{project}:analyze` finding — distinct from an unknown status.
- [x] AC8: A registered, reachable reference whose linked file exists but whose `status` is unreadable (no or malformed frontmatter, missing or out-of-set `status`, or a scenario target) shows status `unknown (status unreadable)`: surfaced, never silent.
- [x] AC9: References are harvested into a derived index, distinct from `dependencies:`, and never hand-authored in frontmatter.
- [x] AC10: The deterministic work — harvest references, resolve via `[services]`, read the linked status, classify the outcome — runs through the `derive-references` and `resolve-references` `ductus` MCP primitives, the only path; `runtime/tests/golden/cross-service-basic.jsonl` pins `resolve-references`' records, and `runtime/tests/derive_references_golden.rs` pins `derive-references`' output. The runtime is required and acquired by the pipeline ([§runtime-boundary](../../framework/constitution.md#runtime-boundary) principle 3), so acquisition failure halts the run rather than degrading, and `.github/workflows/runtime-acquisition.yml` asserts the acquisition invariant.
- [x] AC11: Adding or removing an informative cross-service reference does not reopen a `done` spec: it leaves no unchecked box or unticked criterion, and a reopen follows owed work (§spec-lifecycle).
- [x] AC12: A single-service adopter that declares no cross-service references sees no behavior change and creates no new configuration.

## Applicable Rules

- departs: `BE-INPUT-004`
  - reason: a `[services]` entry's `path` names another service's checkout outside the project by design (a sibling `../api` is the normal case), so no base directory exists to contain it; it is a path a person chose through `/{project}:link`, the config-sourced boundary 022's AC29 states on `validate_no_traversal`, and the spec a reference names is contained below that checkout's spec root before it is read

## Resolved Questions

- **Nature of a reference — informative, not a dependency.** References are navigational (the `## See also` class across repos), bidirectional, and author's-discretion. They never gate completion or enter the blocking dependency graph. The producer-side "who references me" view needs no auto-discovery or workspace enumeration — it is just the same informative reference used in the other direction, so the earlier producer-aggregate question dissolves.
- **Payload — the linked spec's lifecycle status only.** `ductus` surfaces the referenced spec's current `status` and nothing more: no baseline, no change detection, no diff.
- **Source of state — local checkout, required reachable.** Status is read live from the producer's local checkout resolved through the registry; the canonical URL is never fetched. Requiring local reachability keeps resolution deterministic and CI simple.
- **Reference syntax and the registry — canonical-URL links plus a registry required only for status.** A reference is a standard markdown link to the linked spec's canonical repo URL; `.ductus/config.toml [services]` maps a service to its `repo` and local `path`. A URL link alone is a navigational pointer; the same link plus a matching `[services]` entry resolves the linked status from the local `path`. The registry is required for status resolution, optional for referencing.
- **Adding or removing an informative reference does not reopen a `done` spec.** Cross-service references are navigational, so a `done` spec stays `done`: the add or remove owes no code, and a reopen follows owed work ([§spec-lifecycle](../../framework/constitution.md#spec-lifecycle)).
- **Behavior when the linked status can't be read — distinguish "can't check" from "proven broken."** Five conditions, dispositioned by what can be proven: *unregistered* → not attempted (by design); *checkout missing/unusable* → `unknown (service not checked out)` (informational, never flagged broken); *reachable but the reference doesn't resolve to a spec* → a broken-reference `/{project}:analyze` finding (a provable defect in this spec); *file present but `status` unreadable* → `unknown (status unreadable)` (surfaced, upstream's defect); *self-reference* → deferred to the plan phase. The load-bearing distinction is between "can't check" (an informational unknown) and "provably broken" (a finding), so a broken link never hides behind a benign unknown.
- **A usable checkout — a directory holding the spec root its own config names.** A registered `path` is a checkout only when it is a directory holding the spec root its `.ductus/config.toml` `[paths] specs-root` names, `specs` by default. Anything else, an empty directory, such as the one `git clone` without `--recurse-submodules` leaves for a submodule (`git submodule status` then marks it with a leading `-`; git 2.56.1, 2026-11-29), or a directory holding other files, is `not-checked-out`, since nothing about a link to it can be proven, and `derive-references` reads it as a checkout the run cannot read, so the index does not depend on who runs it (030's fifth review, 2026-11-29; the agent's recommendation, adopted by the operator, 2026-11-29).

## Open Questions

None.

## See also

- [specs/README.md](../README.md) — §Future Considerations records the cross-version upgrade-impact item. This feature deliberately does **not** realize that item; change-tracking across versions remains deferred. This is the lighter informative-references piece only.
- [015-tarball-fetch](../015-tarball-fetch/spec.md) — the remote-fetch mechanism considered for the earlier heavier framing and excluded (see Non-Goals). Links in this section are navigational and induce no dependency edge.

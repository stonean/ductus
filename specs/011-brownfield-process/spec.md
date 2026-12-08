---
title: "011-brownfield-process — spec"
status: in-progress
dependencies: [007-govern-workflow, 023-govern-refinement]
tags: [brownfield, process]
next-criterion: 20
---

# 011 — Brownfield Process

A formalized process for initializing and incrementally building out specs in brownfield projects. Unlike greenfield specs that aim for completeness upfront, brownfield specs start as skeletons — capturing what is known about an existing feature — and gain precision over time through real work: bug fixes, enhancements, and clarification.

## Problem

After a brownfield project adopts `ductus`, the team faces existing features with no specs. Before this spec, the framework assumed specs are written before code, but brownfield features already have code and no documentation. Reverse-engineering full acceptance criteria from existing code is impractical, and gathering accurate information from issue trackers and wikis is unreliable.

Before this spec, `/specify` assumed a new feature was being defined, and there was no path for initializing a spec that captures an existing feature's known behavior without pressure to be comprehensive.

## Capture Phase via `/specify`

`/specify` is the entry point for brownfield spec initialization. When the user supplies a terse description with no acceptance criteria, the command drafts a sparse skeleton spec and presents it for review before writing — the brownfield outcome. A richer description with concrete AC produces a fuller draft — the greenfield outcome. The user does not pick a mode; richness scales with input.

The brownfield path suggests starting broad. It is easier to decompose a broad feature into scenarios and eventually promote scenarios to their own specs than it is to combine over-partitioned specs back together.

### Behavior

- Accepts a freeform description from the user
- Drafts a skeleton spec using the standard `spec.md` template
- Populates with whatever behavior is known — sparse acceptance criteria are expected and valid
- Sets status to `draft`
- Sets the new feature as the session target
- Does not read existing code — the spec captures intended behavior as understood by the user, not implementation details from the codebase
- Does not create scenarios — the user runs `/{project}:amend` separately to decompose
- Presents the draft for review before writing

### Post-capture

`/specify` creates the spec and stops. It does not prescribe a next step. The post-capture message lists the user's options:

- Run `/{project}:amend` to capture a bug or edge case
- Run `/clarify` to flesh out the spec
- Leave at `draft` and come back when real work arrives

The normal pipeline applies from that point. What happens next depends on why the user captured the feature.

### Edge cases

- Feature name conflicts with an existing spec directory — stop and report the conflict, suggest `/target` to work on the existing spec
- Description too vague to produce a meaningful skeleton — ask for more (at minimum: a name and one-sentence description)
- No acceptance criteria known at all — valid. The Acceptance Criteria section can be empty at `draft`. The first bug fix or enhancement adds the first criterion.

## Incremental Spec Growth

Every subsequent touch on the feature adds precision to the spec:

- **Bug fix** — when the bug reveals missing behavior, the fix adds either:
  - An acceptance criterion to the spec (the behavior was never specified at a high level)
  - A scenario (the high-level behavior exists but a specific situation was not elaborated)

  When a criterion already describes the behavior and the code is what is wrong, the fix corrects the code and adds neither (§bug-handling's decision tree).
- **Enhancement** — new behavior is added to the spec before implementation, following the normal pipeline
- **Clarification** — an open question is resolved, narrowing ambiguity

Over time the spec converges on a complete description of the feature — not from a documentation effort, but as a side effect of doing work.

## Scenario Promotion

In brownfield projects, scenarios serve a dual purpose: they elaborate edge cases (as in greenfield) and they decompose broad features into distinct workflows.

When a scenario grows complex enough — multiple edge cases, its own open questions, distinct acceptance criteria that go beyond the parent spec's scope — it signals that the behavior warrants its own feature spec. The user runs `/specify` to create the new spec (richness of the description drives whether the result is a greenfield-style or brownfield-style draft). The original scenario is replaced with a dependency reference in the parent spec.

Indicators that a scenario should be promoted:

- The scenario has more than three edge cases
- The scenario's behavior section is longer than the parent spec's
- The scenario has open questions that are unrelated to the parent spec's domain
- Multiple scenarios in the same feature share overlapping concerns that would be better unified in their own spec

Promotion is a user decision, not automated. The framework provides the pattern; the user recognizes when decomposition is needed.

## Inbox

`specs/inbox.md` is the entry point for known issues in brownfield projects. When items are processed via `/{project}:groom`, each item migrates to one of:

- **A rule** — when the item is a cross-cutting concern: the covering rule file is amended, and with no covering rule file the item stays in the inbox, surfaced on every groom pass, until a spec creates one
- **Acceptance criteria** on an existing or new spec — when the item reveals a high-level behavior gap
- **A scenario** under an existing spec — when the item elaborates a specific situation within a known behavior

When an item does not map to any existing spec, `/{project}:groom` tells the user to run `/specify` to initialize a spec first, then come back to process the item. The commands stay decoupled.

An item that names a requirement gap does not remain standalone — the rule, spec or scenario is its permanent home, save the cross-cutting item that waits for its rule file. A **chore** is the exception: project maintenance belonging to no feature has no spec home, so it stays an inbox checkbox and is resolved by being *done*, then removed. The brownfield backlog drains toward empty as adoption completes, but the file persists — capturing incidental findings is an ongoing role, not a migration phase ([§brownfield-inbox](../../framework/constitution.md#brownfield-inbox)).

### Rename from triage

This spec renames `triage` to `inbox` throughout the framework:

- `specs/triage.md` → `specs/inbox.md`
- `templates/triage.md` → `templates/inbox.md` (now `framework/templates/project/inbox.md`)
- `/triage` command → `/{project}:groom` command
- All references in the constitution, README, and other commands

The term "inbox" describes the artifact's purpose (a temporary holding area) without implying a process methodology. Items should not stay there — the name communicates that naturally.

## Cross-Spec Impact

Specs are self-contained. When work on one spec identifies changes that affect another spec, those changes are recorded in the affected spec — not left as a note in the originating spec. The affected spec is the source of truth for its own behavior.

This applies when:

- A feature renames or supersedes an artifact from a prior spec (e.g., this spec renames `triage` to `inbox`, which was introduced by 006)
- Work on spec A reveals that spec B needs a new acceptance criterion or scenario
- A scenario in spec A exposes an edge case that belongs to spec B
- An implementation decision in spec A's plan creates a constraint for spec B

In each case:

- The change is recorded in the affected spec as a new acceptance criterion, scenario, or signpost note
- The signpost references the originating spec so the reader understands why the change was made
- If the affected spec is `done`, a change that leaves work owed (a new criterion, or a scenario through its task) returns it to `in-progress` per the normal lifecycle (§spec-lifecycle, backward via owed code)

The originating spec's acceptance criteria include delivering the cross-spec update. This ensures the change is tracked as part of the work that discovered it.

For this spec specifically: 006-bug-workflow gets a signpost noting that `triage` was renamed to `inbox` by 011-brownfield-process.

## Acceptance Criteria

- [x] AC1: `/specify` accepts freeform input and creates a sparse skeleton spec when AC are absent (brownfield outcome)
- [x] AC2: `/specify` uses the standard `spec.md` template
- [x] AC3: `/specify`'s brownfield path does not read existing code
- [x] AC4: `/specify` does not create scenarios
- [x] AC5: `/specify` sets the session target to the new feature
- [x] AC6: `/specify` detects naming conflicts with existing spec directories
- [x] AC7: Brownfield skeleton specs pass validation at `draft` status without requiring comprehensive acceptance criteria
- [x] AC8: A bug fix on a brownfield spec adds an acceptance criterion or a scenario when the bug shows behavior the spec does not describe, and otherwise fixes the code an existing criterion describes (§bug-handling's decision tree)
- [x] AC9: Enhancements to a brownfield spec follow the normal pipeline (spec change before implementation)
- [x] AC10: An inbox item that names a requirement gap migrates to a rule, acceptance criteria or a scenario and does not remain standalone, except a cross-cutting gap no rule file covers, which stays in the inbox until a spec creates that rule file; a chore, which has no feature home, stays an inbox checkbox until it is done and removed (§bug-handling's durability test).
- [x] AC11: `/{project}:groom` directs user to `/specify` when an item has no matching spec
- [x] AC12: Scenario promotion pattern is documented in `constitution.md`
- [x] AC13: `triage` is renamed to `inbox` across all framework artifacts (templates, commands, constitution, README)
- [x] AC14: 006-bug-workflow spec includes a signpost noting the `triage` → `inbox` rename by this spec
- [x] AC15: 007-govern-workflow spec includes a signpost noting that this spec renamed it from `007-adopt-workflow`
- [x] AC16: Cross-spec impact pattern is documented in `constitution.md`
- [x] AC17: The brownfield process is documented in `constitution.md` under brownfield adoption
- [x] AC19: `README.md` brownfield section references the process

## Open Questions

*None — all resolved during clarification.*

## Resolved Questions

- **Visual indicator for brownfield specs:** No. A brownfield spec and a greenfield spec are the same artifact. The `draft` status already communicates incompleteness (§spec-lifecycle). The process converges to the same outcome regardless of origin.
- **Validate relaxation for brownfield:** No special treatment. Validate, now `/{project}:analyze`, already scales checks to the spec's current status: `framework/reference/analyze.md`'s Artifact completeness requires `plan.md` and `tasks.md` only from `planned`. A `draft` spec is not expected to have comprehensive criteria. Validate applies uniformly.
- **Automatic advancement to clarified:** No. Explicit user action, always. This is an existing pipeline boundary (§pipeline-boundaries). The user runs `/clarify` when ready.
- **Automatic brownfield detection in `/specify`:** Yes, input-driven — the richness of the description selects the brownfield vs greenfield outcome without the user picking a mode.
- **Dedicated capture command vs. modal `/specify`:** One `/specify` (per [023](../023-govern-refinement/spec.md)): the two are the same artifact with two verbs, so `/specify` covers both and the brownfield/greenfield split is input-driven.
- **What brownfield initialization asks for:** Freeform. The user describes the feature in their own words. No guided checklist. The command suggests starting broad — decomposition happens through scenarios over time.
- **Code reading during capture:** No. The spec captures intended behavior as understood by the user. Existing code is referenced during `/implement` for task context (`framework/reference/implement.md`'s Walk through tasks, step 3), not during spec creation.
- **Template:** Standard `spec.md`. The output is indistinguishable from any other spec. The command provides brownfield framing; the artifact is the same.
- **Pipeline fit:** `/specify` creates the spec and stops. The normal pipeline applies from that point. No prescribed next step — depends on why the user captured it.
- **Interaction with inbox:** `/{project}:groom` tells the user to run `/specify` when an item has no matching spec (`framework/commands/groom.md` step 2's `spec` route). Commands stay decoupled.
- **Scenario creation during capture:** No. `/specify` creates the spec only. The user runs `/{project}:amend` separately.

## References

Declared dependencies for this spec, surfaced here so the `derive-dependencies` runtime primitive sees them in the body.

- [007-govern-workflow](../007-govern-workflow/spec.md)

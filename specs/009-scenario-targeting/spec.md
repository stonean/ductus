---
title: "009-scenario-targeting — spec"
status: done
dependencies: [006-bug-workflow]
tags: [scenarios, pipeline]
next-criterion: 19
---

# 009 — Scenario Targeting

Promote scenarios to first-class targets in the pipeline. Before this spec, the session target was always a feature, so commands operated on the feature's spec, plan, and tasks. This spec extends targeting so that individual scenarios within a feature can be targeted, allowing commands like `amend`, `clarify`, `status`, and `implement` to operate at scenario granularity.

The motivation is context management: as specs grow, loading the entire spec to work on a single scenario wastes agent context. Scenario-level targeting keeps the agent focused on a bounded artifact.

## Session Target Extension

The session file (`.ductus/session.toml`) gains an optional `scenario` field. When present, commands that support scenario-level operation use the scenario file as their primary context instead of the feature spec.

Session file with feature-only target (current behavior, unchanged):

```toml
feature = "{NNN-feature-name}"
path = "specs/{NNN-feature-name}"
set-at = "{ISO 8601 timestamp}"
```

Session file with scenario target:

```toml
feature = "{NNN-feature-name}"
path = "specs/{NNN-feature-name}"
scenario = "{scenario-slug}"
scenario-path = "specs/{NNN-feature-name}/scenarios/{scenario-slug}.md"
set-at = "{ISO 8601 timestamp}"
```

When a scenario is targeted, the feature context is always available — the scenario refines which artifact within the feature is the primary focus.

## Target Command Changes

The `target` command accepts an extended syntax to target scenarios:

- `target` (no arguments) — displays the current target, including scenario if set. Informs the user they can run `target {feature}` or `target {feature}/{scenario-slug}` to change focus.
- `target {feature}` — targets the feature, clears any scenario (current behavior)
- `target {feature}/{scenario-slug}` — targets the feature and a specific scenario within it

When targeting a scenario, the command validates that the scenario file exists under the feature's `scenarios/` directory. If the `scenarios/` directory does not exist, it reports "No scenarios exist for this feature. Run `/{project}:amend` to create one." If the directory exists but the slug does not match a file, it lists available scenarios and asks the user to choose.

When targeting a feature that does not exist, it reports "Feature `{feature}` does not exist."

The target display includes scenario information when one is targeted: scenario name, which spec section it references, and its context summary.

## Scenario Template Changes

The scenario template gains `## Open Questions` and `## Resolved Questions` sections. This allows questions to be captured and resolved directly against the scenario rather than bubbling up to the parent spec — the same pattern specs use.

```text
---
section: "{Section name}"
---

# {Scenario Name}

## Context

## Behavior

## Edge Cases

## Open Questions

## Resolved Questions
```

## Command Behavior by Target Level

Commands fall into three categories based on how they respond to scenario targeting:

### Scenario-aware commands

These commands change behavior when a scenario is targeted:

- **amend** (question route) — reads the scenario file for context, appends the refined question to the scenario's Open Questions section instead of the spec's
- **clarify** — resolves open questions in the targeted scenario file; when no scenario is targeted, resolves the spec's and then those of each scenario carrying one (spec 046, AC33)
- **status** — displays scenario-level detail (open questions, section, context summary) when a scenario is targeted
- **implement** — scopes implementation context to the targeted scenario when one is set

### Feature-only commands

These commands always operate at the feature level regardless of scenario targeting:

- **specify** — creates features, not scenarios
- **plan** — plans are feature-level artifacts
- **analyze** — audits the feature spec and all its artifacts

### Scenario-creating commands

- **amend** (scenario route) — after creating a scenario file, sets it as the session target (both feature and scenario) without prompting for confirmation

## Clarify Behavior for Scenarios

When `clarify` is run with a scenario targeted:

- Resolve open questions in the scenario file
- Enumerate edge cases specific to the scenario's behavior
- Verify the scenario's behavior section is unambiguous
- The scenario does not have its own status field — resolution is complete when all open questions are removed

When `clarify` is run with only a feature targeted (no scenario):

- Existing behavior is unchanged — resolves spec-level open questions
- Scenario-level open questions are resolved after the spec-level ones: the run walks each scenario carrying one, a question at a time, moving each answer to that scenario's `## Resolved Questions`, and names any it leaves open with the scenario-targeted command that resolves them (`framework/commands/clarify.md`, Scope Boundaries; spec 046, AC33). Spec 046 added the report and then the walk; the run was silent before it

> **Signpost:** [049 — Rename govern to ductus](../049-rename-govern-to-ductus/spec.md)'s AC14 made `framework/bootstrap/govern.md` a stub naming the installer, no longer a byte-identical copy of `framework/bootstrap/ductus.md`.

## Acceptance Criteria

- [x] AC1: Session file supports an optional `scenario` and `scenario-path` field
- [x] AC2: `target` command accepts `{feature}/{scenario-slug}` syntax
- [x] AC3: `target` command validates scenario existence and lists alternatives on mismatch
- [x] AC4: `target` command displays scenario detail when one is targeted
- [x] AC5: Scenario template includes `## Open Questions` and `## Resolved Questions` sections
- [x] AC6: `amend` (question route) appends to the scenario's Open Questions when a scenario is targeted
- [x] AC7: `amend` (question route) appends to the spec's Open Questions when no scenario is targeted
- [x] AC8: `clarify` command resolves scenario-level open questions when a scenario is targeted
- [x] AC9: `clarify` command resolves spec-level open questions when no scenario is targeted (unchanged)
- [x] AC10: `amend` (scenario route) sets the newly created scenario as the session target
- [x] AC11: `status` command shows scenario detail when a scenario is targeted
- [x] AC12: Feature-only commands (specify, plan, analyze) ignore the scenario field
- [x] AC13: `target` command with no arguments displays the current target including scenario when set
- [x] AC14: `target` command with no arguments informs user how to change focus
- [x] AC15: `target` command reports no scenarios exist when the feature has no `scenarios/` directory
- [x] AC16: `target` command reports feature not found when the feature does not exist
- [x] AC17: Command file parity maintained between `framework/commands/` and `.claude/commands/ductus/`
- [x] AC18: Ductus file parity is maintained: `framework/bootstrap/ductus.md` is the single registry-driven bootstrap source (`012-multi-agent-govern`), and `framework/bootstrap/govern.md`, at the retired name, is not a copy of it but the stub `049-rename-govern-to-ductus`'s AC14 defines, which `/ductus:audit` Family 21 checks.

## Open Questions

*None — all resolved during clarification.*

## Resolved Questions

- **Feature-level clarify and scenario questions:** A feature-targeted run reports which scenarios carry open questions and resolves them after the spec body's, one at a time, each answer written to its scenario (spec 046, AC33); a scenario-targeted run still resolves that scenario's alone. 009 first kept the two independent, the user targeting each scenario to resolve its questions, and 046 reversed that for discovery and then for resolution.
- **Target with no arguments:** Display the current target (including scenario) and inform the user how to change focus.
- **Scenario command target switch confirmation:** Just do it — no confirmation prompt. The user explicitly asked to create the scenario, so switching is the obvious next step.

## References

Declared dependencies for this spec, surfaced here so the `derive-dependencies` runtime primitive sees them in the body.

- [006-bug-workflow](../006-bug-workflow/spec.md)

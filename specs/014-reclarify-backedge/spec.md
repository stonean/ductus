---
title: "014-reclarify-backedge — spec"
status: in-progress
dependencies: [000-slash-commands, 009-scenario-targeting, 013-text-first-artifacts, 023-govern-refinement]
tags: [pipeline, commands]
next-criterion: 27
---

# 014 — Re-clarify Back-Edge

Wire up `/amend` to own the `clarified` / `planned` / `in-progress` → `draft` back-edge so questions surfacing mid-pipeline are captured and the spec's lifecycle invariant is maintained automatically. When a question surfaces on a `clarified`, `planned`, or `in-progress` spec, `/amend` records the question and reverts status to `draft` — the only state that tolerates open questions per the constitution. The next `/clarify` resolves the question and the spec advances forward again. No flag, no manual frontmatter editing, no inconsistent intermediate state.

> **Note:** `/amend` owns the `draft` back-edge. The `done → in-progress` reopen is derived from owed work (spec 084) and set by the command whose write leaves work owed, `/amend` among them. [023-govern-refinement](../023-govern-refinement/spec.md) consolidated the `/elaborate` command this spec's Problem section names into `/amend`.

## Problem

Prior to this spec, the constitution §spec-lifecycle (`framework/constitution.md`) defined two back-edges:

1. `done → in-progress` via `/amend` adding a scenario (originally a separate `/{project}:elaborate` command, consolidated into `/amend` per [023](../023-govern-refinement/spec.md)).
2. `planned/in-progress → clarified` via `/amend` recording a new open question.

The first was implemented; the second was not, and its destination state was wrong on inspection (see below). This spec wires up the second back-edge and revises the constitution's wording so source and behavior match.

Back-edge 1 was implemented in `framework/commands/elaborate.md` step 7 (deleted by 023, which moved it into `amend.md`). Back-edge 2 was not implemented anywhere:

- `framework/commands/amend.md` "Status warning" only warned the user and explicitly stated "Do not change the status — this is informational only."
- `framework/commands/clarify.md` Gate refused any non-`draft` status with "Spec is already clarified. Run `/{project}:plan`…".

A user who ran `/amend` on an `in-progress` spec got a question recorded plus a hint to re-run `/clarify` — but `/clarify` then refused to proceed. The documented back-edge had no working entry point. Worse, the spec ended up in an internally inconsistent state: `clarified` (or later) status, but with unresolved open questions in the body.

The behavior is not academic. The most common moment a question surfaces is during `/implement`, when the abstract spec collides with concrete code. Adopters need a way to capture the question, see the implications, and resume work — without bookkeeping or workarounds.

## Behavior

### Ownership

`/amend` is the owner of the back-edge to `draft` from `clarified`, `planned` or `in-progress` (§spec-lifecycle's *Backward via new questions*). When `/amend` records a new open question on a `clarified`, `planned`, or `in-progress` spec, it reverts status to `draft` as part of the same write — capturing the question and fixing the lifecycle invariant in one action.

This mirrors the `done → in-progress` reopen `/amend` sets when its write leaves work owed (spec 084). The pattern is consistent: the command that introduces work or uncertainty incompatible with the current status is also the command that updates the status to match. The user's explicit invocation of `/amend` (and acceptance of the refined question) is the consent for the mutation; no separate confirmation prompt is required.

`/clarify` becomes the resolver, not the back-edge entry point. Its hot path is unchanged: walk open questions on a `draft` spec, advance to `clarified`. A recovery branch handles hand-edited specs that arrive at `/clarify` with a non-`draft` status and unresolved questions in the body — a state that should not occur via normal usage but might from manual frontmatter edits.

### `/amend` status mutation

`/amend`'s behavior depends on the targeted spec's current status:

| Status | Behavior |
| --- | --- |
| `draft` | Refine question; append to `## Open Questions`. No status change. (Existing behavior.) |
| `clarified` / `planned` / `in-progress` | Refine question; append to `## Open Questions`; revert status to `draft`. Display impact: prior status, plan artifacts that exist (with timestamps), scenario files. |
| `done` | Not reachable on the question route: the classifier's status tiebreaker routes a `done` spec to the scenario path, and `flip` toward the question route is rejected (`framework/commands/amend.md` §Classify the input, §Approval gate (both routes), §Status mutation summary). No question is recorded and no status mutation occurs. A question on a `done` spec means either the behavior needs lower-level elaboration (a scenario) or the spec is wrong (manual revision); the question route covers neither. |

When `/amend` mutates status, it does so after the user accepts the refined question — that acceptance is the explicit consent for the mutation. A separate yes/no prompt at status-change time would be redundant friction.

The post-question hint always points at `/{project}:clarify`. The spec is now at `draft` (regardless of where it started), so the next step is the same in every non-`done` case: "Question recorded. Run `/{project}:clarify` to resolve it." On a `done` spec, `/amend` classifies the input as a scenario instead.

When `/amend` targets a scenario (per spec 009), it appends to the scenario's `## Open Questions`. Scenarios have no status field — there is nothing to mutate. The scenario back-edge mechanism is unaffected by this spec.

### `/clarify` gate behavior

With `/amend` owning the back-edge, `/clarify`'s gate becomes simple:

| Status | Has open questions? | Behavior |
| --- | --- | --- |
| `draft` | yes | Walk questions; advance to `clarified` (existing) |
| `draft` | no | Verify acceptance criteria; advance to `clarified` (existing) |
| `clarified` / `planned` / `in-progress` | yes | **Recovery path** — see below |
| `clarified` / `planned` / `in-progress` | no | Stop with "Spec is already `{status}`. Run `/{project}:plan`/`/{project}:implement` to advance." (existing message, lightly tightened); the run also walks the scenarios' open questions (046's AC33) |
| `done` | (any) | Stop with the message constitution §spec-lifecycle's *A `done` stop never says the request is built* gives, then "Run `/{project}:amend` to capture this as a scenario instead." (000's scenario `a-done-stop-says-the-request-is-not-built`); the run also walks the scenarios' open questions (046's AC33) |

### `/clarify` recovery path

A `clarified`/`planned`/`in-progress` spec with open questions should not exist via normal usage — `/amend` reverts to `draft` whenever it records on such a spec. The state can still arise from a manual frontmatter edit or from a spec migrated from another tool.

When `/clarify` encounters this state, it offers a recovery prompt before mutating:

- Display the current status, count and titles of open questions, plan-artifact list with timestamps, and scenario-file list
- Prompt: "Spec is `{status}` but has {N} unresolved open questions in the body — this state usually arises from a manual frontmatter edit. Revert status to `draft` and walk the questions?"
- **Confirm:** revert to `draft`, run the standard clarify walk, advance to `clarified` after resolution.
- **Decline:** stop with no changes. The spec retains its inconsistent state; the user can re-run `/clarify` later or fix manually.

Previously-resolved questions in `## Resolved Questions` are never re-walked — `/clarify` only processes items in `## Open Questions`.

### Validation impact

When `/amend` reverts status to `draft`, it does not delete or rewrite downstream artifacts (`plan.md`, `tasks.md`, `data-model.md`, scenario files). Existing checkboxes and content are preserved. The impact display surfaces these artifacts so the user knows what may need re-review after the question is resolved.

After `/clarify` resolves the question and advances back to `clarified`, `/plan` is the natural next step. Per **Plan re-run safety** below, `/plan` detects existing artifacts and prompts the user to keep or replace them — it does not silently overwrite work the back-edge cycle is trying to preserve.

### Plan re-run safety

Before this spec, `/plan` unconditionally copied `framework/templates/spec/plan.md` over any existing `plan.md` (and the same for `tasks.md` and `data-model.md`). On a fresh `clarified` spec that was correct; on a re-clarified spec — or any spec where the user re-ran `/plan` — it destroyed committed work.

`/plan` is updated to detect existing plan artifacts and prompt before overwriting:

- If `plan.md`, `tasks.md`, or `data-model.md` already exist when `/plan` runs:
  - List the existing artifacts with their last-modified timestamps.
  - Prompt: "Plan artifacts exist from a prior `/plan` run. Keep them and run the readiness check, or replace with fresh templates?"
  - **Keep** (default): skip template copy. Run the existing readiness check on the kept artifacts. Advance status to `planned` only if all checks pass; report failures otherwise so the user can edit and retry.
  - **Replace:** copy fresh templates over the existing files. The user is responsible for re-applying any kept content. Then proceed with the standard plan flow.
- If no plan artifacts exist, the existing behavior is unchanged: copy templates and proceed.

This protection applies to every `/plan` run, not only those triggered after a back-edge cycle. It also covers users who manually edit frontmatter back to `clarified`, who rerun `/plan` for any reason, or who lose confidence in the existing plan.

## Constitution Updates

`framework/constitution.md` §spec-lifecycle needs revision so it matches what's wired up. The original wording is close to correct; only the destination state and the mechanism need clarification:

- Back-edge 1, `done → in-progress`, is the constitution's *Backward via owed code* bullet (spec 084): a `done` spec is `in-progress` exactly while `tasks.md` holds an unchecked box or `spec.md` an unticked criterion.
- Back-edge 2 changes from "`planned` or `in-progress` → `clarified` when `/amend` records a new open question" to "`clarified` / `planned` / `in-progress` → `draft` when `/amend` records a new open question; the next `/clarify` resolves the question and the spec advances forward again." The destination is `draft` (the only state that tolerates open questions), not `clarified`.

Both back-edges are set by the command whose write introduces the new work or uncertainty.

## Acceptance Criteria

### `/amend` back-edge

- [x] AC1: `framework/commands/amend.md` reverts spec status to `draft` after appending an open question to a spec at `clarified`, `planned`, or `in-progress`
- [x] AC2: On a `draft` spec, `/amend` records the question without status mutation (existing behavior preserved)
- [x] AC3: On a `done` spec, `/amend`'s question route is unreachable: the classifier's status tiebreaker routes a `done` spec to the scenario path, and `flip` toward the question route is rejected with its own message (`framework/commands/amend.md` §Classify the input, §Approval gate (both routes), and the `done`/question row of §Status mutation summary). No question is recorded and no status mutation occurs.
- [x] AC4: When `/amend` mutates status, it displays the prior status, plan artifacts that exist (with last-modified timestamps), and scenario files — so the user can see what may need re-review
- [x] AC5: `/amend` does not prompt for separate yes/no confirmation before mutating status — the user's acceptance of the refined question is the consent
- [x] AC6: When `/amend` targets a scenario (per spec 009), it appends to the scenario's `## Open Questions` and does not mutate any spec or scenario status (scenarios have no status field)
- [x] AC7: `/amend`'s post-question hint is "Question recorded. Run `/{project}:clarify` to resolve it." in every case where a question is recorded

### `/clarify` gate

- [x] AC8: `framework/commands/clarify.md` Gate branches on the spec's open-question count, not on a flag
- [x] AC9: On a `draft` spec (with or without open questions), the existing behavior is preserved — walk questions if present, verify ACs, advance to `clarified`
- [x] AC10: On a `clarified` / `planned` / `in-progress` spec with no open questions, the command stops with the existing "Spec is already `{status}`" message (lightly tightened to mention the next pipeline command)
- [x] AC11: On a `done` spec (any open-question count), the command stops with the message constitution §spec-lifecycle's *A `done` stop never says the request is built* gives, then "Run `/{project}:amend` to capture this as a scenario instead." (000's scenario `a-done-stop-says-the-request-is-not-built`), and exits with no mutation but its walk of the scenarios' open questions (046's AC33).
- [x] AC12: No downstream artifacts (`plan.md`, `tasks.md`, `data-model.md`) are deleted or rewritten by `/clarify`, and a scenario file is written only to move each of its open questions the run resolves to its `## Resolved Questions` (046's AC33)

### `/clarify` recovery path

- [x] AC13: On a `clarified` / `planned` / `in-progress` spec with one or more open questions (an inconsistent state usually arising from manual frontmatter edit), the command displays the current status, open-question titles, plan-artifact list with timestamps, and scenario-file list, then prompts to revert status to `draft` and walk the questions, in the words of step 2 of `framework/reference/clarify.md` §Recovery path: non-`draft` spec with open questions
- [x] AC14: On confirm, the spec's frontmatter `status` field is updated to `draft` before the standard clarify walk proceeds
- [x] AC15: On decline, no files are modified — the spec retains its inconsistent state and open questions remain in `## Open Questions`
- [x] AC16: Previously-resolved questions in `## Resolved Questions` are never re-walked — `/clarify` only processes items in `## Open Questions`

### `/plan` re-run safety

- [x] AC17: `framework/commands/plan.md` detects whether `plan.md`, `tasks.md`, or `data-model.md` already exist in the feature directory before generating
- [x] AC18: If any plan artifact exists, `/plan` lists the existing files with their last-modified timestamps and prompts the user to keep or replace
- [x] AC19: On "keep" (default), `/plan` skips template copy, runs the existing readiness check on the kept artifacts, and advances status to `planned` only if all checks pass
- [x] AC20: On "replace", `/plan` copies fresh templates over the existing files, then proceeds with the standard plan flow
- [x] AC21: If no plan artifacts exist, `/plan` behavior is unchanged
- [x] AC22: The protection applies to every `/plan` run, not only those triggered after a back-edge cycle

### Cross-spec deliverables

- [x] AC23: `framework/constitution.md` §spec-lifecycle back-edge bullet for `/amend` is rewritten per the **Constitution Updates** section above (named `/amend` as the entry point, `draft` as the destination)
- [x] AC24: `specs/000-slash-commands/spec.md` gains a signpost noting that `/amend` becomes the back-edge owner in 014 (mutating status to `draft` on non-`draft` specs), `/clarify` gains the open-questions-on-non-`draft`-spec recovery path in 014, and `/plan` gains overwrite-protection on existing artifacts in 014
- [x] AC25: `.claude/commands/ductus/amend.md`, `.claude/commands/ductus/clarify.md`, and `.claude/commands/ductus/plan.md` are regenerated via `scripts/gen-claude-commands.sh`
- [x] AC26: All modified `.md` files pass `npx markdownlint-cli2`

## Edge Cases

### `/amend`

- **`/amend` on a `clarified` spec where the question is identical to one already in `## Open Questions`** — the refinement loop is the natural place to detect duplicates. If the refined question matches an existing one, `/amend` reports "An equivalent question is already recorded: '{existing}'. Skip or refine further?" before any mutation. On skip, no question is added and no status mutation occurs.
- **`/amend` on a feature whose `spec.md` does not exist** — same gate message the existing command emits ("Spec does not exist. Run `/{project}:specify` first."). The new back-edge logic does not bypass the spec-existence check.
- **`/amend` on a `clarified` spec that is a dependency of an `in-progress` spec** — reverting the dependency to `draft` may temporarily block the dependent spec's pipeline gates (since `/clarify` checks that dependencies are at `clarified` or later, in step 5 of `framework/reference/clarify.md`'s feature-targeted hot path, and `/analyze`'s dependency check is blocking for a dependent at `clarified` or later whose dependency is below `planned`, in step 3 of `framework/commands/analyze.md`). This is the correct behavior — a question on a dependency is information the dependent spec's author should know about. `/amend`'s impact display includes a one-line note: "Note: this spec is a dependency of {dependent specs}; their pipeline checks will block until this spec returns to `clarified`."
- **User aborts the refinement loop** — `/amend` exits without recording a question and without mutating status, regardless of the spec's starting status. The status mutation only fires when a question is actually recorded.

### `/clarify` recovery path

- **Recovery prompt declined** — spec retains its inconsistent state. The next `/clarify` invocation will offer the same prompt. This is intentional — the system surfaces the inconsistency on every clarify attempt rather than silently advancing.
- **Recovery on a spec whose dependencies are not at `clarified` or later** — the dependency check fires after the status revert, same as a normal clarify run on a `draft` spec. Reverting first matches the principle that the user's explicit confirmation takes precedence over read-only checks.
- **Scenario-targeted `/clarify` on a parent spec in the inconsistent state** — scenario clarify is independent of spec clarify (per spec 009). The scenario walk handles its own open questions; it does not check or mutate the parent spec's status. If the user wants to walk parent-spec questions, they re-target the parent.

### `/plan` re-run safety

- **`/plan` re-run on a spec where the user genuinely wants a clean slate** — the user picks "replace" at the prompt. Existing artifacts are overwritten with templates; the user re-applies any content they want to keep. This is the same behavior as the original `/plan` command, just gated behind explicit consent.
- **`/plan` re-run after a back-edge cycle where the resolved question invalidates parts of the kept plan** — picking "keep" surfaces structural conflicts via the existing readiness check (plan contradicts spec, missing data-model, etc.), but cannot detect every semantic invalidation. The user must read the kept plan against the new resolution and pick "replace" if a clean rewrite is needed. The prompt's explicit framing ("Plan artifacts exist from a prior `/plan` run") signals this is a decision worth making, not a default to skip past.
- **`/plan` "keep" run where the readiness check fails** — `/plan` reports the failures and does not advance status. The kept artifacts remain on disk; the user edits them (or re-runs with "replace") and tries again. This matches the existing failure path for `/plan`.

## Open Questions

*None — all resolved.*

## Resolved Questions

- **Symmetric vs asymmetric back-edge.** Symmetric: every status mutation is owned by the command whose action makes it necessary. `/amend` owns `clarified+ → draft` because adding an open question creates unresolved uncertainty (and the constitution defines `clarified` as "open questions resolved" — the new question violates that invariant), and `done → in-progress` is set, derived from owed work (spec 084), by the command whose write leaves work owed, `/amend`'s scenario-adding branch among them, because adding a scenario creates incomplete work. The asymmetric alternative (trim the constitution, leave `/amend` as a pure flag) was considered and rejected — symmetric matches the constitution's intent and prevents the spec from sitting in an inconsistent state.
- **Naming: `--reopen` vs `--reclarify` vs `--revert`.** Moot — no flag exists in the final design. The trigger is the data, not a user-supplied flag.
- **Clear `plan.md`/`tasks.md` checkboxes on back-edge?** No — leave checkboxes as-is and surface stale artifacts in the impact display when `/amend` mutates status. Most back-edges are narrow (one new question); clearing destroys signal about what was actually completed pre-revert. Matches the precedent set by the scenario back-edge (adding a scenario to a `done` spec does not clear acceptance-criteria checkboxes; it adds a new task). Stale-checkbox risk is mitigated by the impact display plus the `/plan` re-run safety added by this spec.
- **Revert to `draft` or to `clarified`?** Revert to `draft`. The constitution defines `clarified` as "open questions resolved" — once a new open question exists, the spec no longer satisfies that definition, so `clarified` is internally inconsistent as a destination. `draft` is the only status that tolerates open questions. The "wholesale rethink" concern (re-walking previously resolved questions) does not apply: `/clarify` only walks items in `## Open Questions`, leaving `## Resolved Questions` untouched. After the new question is resolved, the spec advances back through `clarified` → `planned` (now safe per the `/plan` re-run protection added by this spec) → `in-progress` → `done`.
- **Flag-driven (`--reopen`) or implicit (branch on data)?** Implicit. The trigger isn't user intent expressed via flag — it's the data: does the spec have open questions? Adding a flag would require the user to express the same intent twice (running the command AND passing `--reopen`). Mirrors the scenario back-edge — that path doesn't have a flag for "reopen done spec"; it just does the right thing.
- **Should `/amend` mutate status, or should `/clarify` own the mutation?** `/amend` mutates. Same logic: a `clarified+` spec with an open question is internally inconsistent. The command that *creates* the inconsistency is the natural place to fix it — same way the scenario branch reverts `done → in-progress` immediately on adding a scenario. Putting the mutation in `/clarify` instead would let the inconsistent state persist between the two commands and would require either a flag or pre-revert prompt, both of which the user critique correctly identified as redundant. `/clarify`'s gate keeps a recovery branch for the rare hand-edit case but not for the normal flow.
- **`/amend` post-question hint posture.** Active suggestion in soft language. `/amend` is invoked because the user already cares about the question; naming the next obvious step (`/clarify`) is helpful, not pushy. Soft framing — "Question recorded. Run `/{project}:clarify` to resolve it." — is a recommendation, not a directive.
- **Should `/amend` confirm before mutating status?** No. The user's acceptance of the refined question (the existing refinement loop) is the consent. The scenario branch doesn't confirm before reverting `done → in-progress`; the question branch shouldn't either. The impact display surfaces what's about to happen; the actual mutation follows the user's commitment to the refined question.

## References

Declared dependencies for this spec, surfaced here so the `derive-dependencies` runtime primitive sees them in the body.

- [000-slash-commands](../000-slash-commands/spec.md)
- [009-scenario-targeting](../009-scenario-targeting/spec.md)
- [013-text-first-artifacts](../013-text-first-artifacts/spec.md)
- [023-govern-refinement](../023-govern-refinement/spec.md)

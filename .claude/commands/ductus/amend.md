---
description: Add a question, a scenario or a criterion to the targeted spec (classifier-driven).
argument-hint: "[input text]"
---

# Amend

Add input to the targeted spec or scenario. `/amend` classifies the input as a **question** (an unresolved decision recorded under `## Open Questions`), a **scenario** (a concrete behavior captured under `scenarios/{slug}.md`), or a **criterion** (a testable requirement recorded under `## Acceptance Criteria`), routes through the matching path, and on the spec target performs whichever back-edge keeps the lifecycle invariant.

## Purpose

Captures additions to a spec that arise at any point in the pipeline. `/amend` is the single verb for "I have a thing to add to this spec": the framework classifies the input and routes it, and the user approves the classification (or flips it) at the same approval gate as the refined wording.

The back-edges that keep the spec lifecycle honest (§spec-lifecycle), as `/amend` takes them: the edge into `draft` is its alone, and `done` → `in-progress` it takes as every command whose write leaves work owed does:

- **Question route — `clarified` / `planned` / `in-progress` → `draft`**, in the same write as the new open question. The user's acceptance of the refined question at the approval gate is the consent; no separate prompt fires.
- **Scenario route — `done` → `in-progress`.** The task the scenario appends is owed work, so the spec reopens; the task is implemented, and the spec returns to `done`.
- **Criterion route — `done` → `in-progress`.** A new acceptance criterion lands unticked, which is owed work, so a `done` spec reopens. The criterion is appended unlabelled and the label assigned by `label-criteria`, never by hand, and a criterion it replaces is deleted in the same write, never kept beside it (§drift-prevention, Decision resolution). On a spec below `done` the criterion is recorded with no status change. Its behavior and edge cases are [000's `criterion-route-after-draft`](https://github.com/stonean/ductus/blob/main/specs/000-slash-commands/scenarios/criterion-route-after-draft.md).

A `done` spec reopens exactly when its `tasks.md` holds an unchecked box or its `spec.md` an unticked acceptance criterion (§spec-lifecycle), so every reopen this command writes is read first from `check-owed-work`, and an edit that leaves neither, to a scenario's text, the data model or prose, leaves the spec `done`.

## Context

Use the session target: invoke `resolve-session` and display any notices and unreadable session files it returns. If `$ARGUMENTS` is provided, use it as the initial input text. If no session target is set and no arguments provided, stop and tell the user to run `/ductus:target` first.

## Target File Detection

Resolve the session target as above. If it includes a `scenario` and `scenario-path`, the target artifact is the scenario file and the input is always treated as a question (scenarios do not nest under scenarios; the classifier is bypassed). Otherwise, the target artifact is the feature's `spec.md`. If that file does not exist, stop and report: "Spec does not exist. Run `/ductus:specify` first."

## Scope Boundaries

- This command reads the target artifact, appends to its `## Open Questions` section, appends an unchecked item to its `## Acceptance Criteria` section and deletes a criterion that item replaces (the criterion route, with the host's file-editing tool and no other change to the spec body but the references to the deleted criterion's label), corrects a ticked criterion's text in place once the owner says the code is correct (the criterion route's step 3), or writes a new `scenarios/{slug}.md` file and appends a linked task to `tasks.md`, and — when a back-edge applies — updates the spec's frontmatter `status` field. No other artifact contents are modified, except each reference to a deleted criterion's label, which the criterion route rewrites in whichever live artifact holds it, in the set §drift-prevention's *No dead references* names, plan files and code included. Otherwise plan files and source code are never read or written, except the files a confirmed chore fix names (see **Refine the input (scenario route)**); such a fix records nothing on the spec.
- Spec `status` is mutated by this command only on a back-edge (clarified+ → draft, or done → in-progress once `check-owed-work` reports owed work).
- For the impact display, this command may read sibling specs' frontmatter (only) under `specs/` to detect dependents. It does not read sibling spec bodies, apart from the lines a search for a deleted criterion's label finds.
- For the re-open precondition and the reconcile pass, this command may run `git status --porcelain` scoped to the feature directory to detect uncommitted scenario/task edits, and no other git command; whether the delta reopens the spec is `check-owed-work`'s answer, read from the spec's state, never the diff. The reconcile pass additionally reads `specs/{feature}/tasks.md` to find the tasks referencing each candidate scenario, and appends a task there on confirmation; it never reads or rewrites the scenario bodies.
- Reference: §spec-requirements, §spec-lifecycle, §drift-prevention (Decision resolution, No dead references), §scenarios, §text-first-artifacts, §bug-handling, §brownfield-inbox (Finding dispositions), §spec-phase (spec-root resolution) (constitution loaded by `/ductus:target` — do not re-read).

## Instructions

> **For agent runtimes**: the Invoke steps below call the ductus runtime's MCP tools; without the server, stop and say to restart or re-run `/ductus` (§runtime-host-integration).
>
> **Claude Code:** load this command's `ductus` tools in one `ToolSearch` call, and send the command's first `ductus` call in that same message, since a tool can be called beside the search that loads it: `select:mcp__ductus__append-question,mcp__ductus__append-task,mcp__ductus__check-owed-work,mcp__ductus__create-scenario,mcp__ductus__label-criteria,mcp__ductus__lint-markdown,mcp__ductus__set-status`

### Confirm target

1. Invoke `resolve-session` to get the session target's feature and optional scenario, and display any notices and unreadable session files it returns.
2. Read the target artifact (scenario file if targeted, otherwise `spec.md`).
3. **Recompute dependencies (safety net).** If the target is a spec, invoke `derive-dependencies` in its report-only default. When it reports drift, the `dependencies:` frontmatter is stale from uncommitted body edits; surface that and recommend committing (the pre-commit hook syncs it) or running `.ductus/bin/ductus derive-dependencies --write` manually. A non-zero `unwritable-count` counts specs whose derived `dependencies:` cannot be written without breaking their frontmatter: name each, from `unwritable` or, past the read size, the file `lists-file` names, and say to edit that key by hand, since the pre-commit hook stops every commit until then. A non-zero `unparseable-count` counts specs whose frontmatter never closes: name each the same way, as not derived, never as in sync. Neither stops this command. Do **not** pass `--write` here: this command's writes are limited to the target's questions, criteria, scenario, task and status, the references to a deleted criterion's label, and the session file (see Scope Boundaries). (Skip on scenario targets, which have no `dependencies` field.)
4. If the target is a spec, read its frontmatter `status` field now, for the gate, the impact display, the classifier's status tiebreaker, and the post-record mutation.
5. Display the feature name, scenario name (if targeted), status, and a brief summary of what the artifact covers. A `done` status is displayed as §spec-lifecycle's *A `done` stop never says the request is built* says.

### Re-open precondition and reconcile pass (spec target)

Before gathering input, inspect the feature directory for an on-disk delta. The user may have already added scenario or task content informally and only need the status flipped to match, with no new input to classify. And a scenario added by hand carries **no task**, so the **reconcile pass** below offers one. Detection is a host responsibility. Scenario-targeted `/ductus:amend` skips this section (scenarios have no status field).

Which half runs depends on status and input:

- **Status flip** — `done` specs only.
- **Reconcile pass** — `done`, `planned`, and `in-progress` specs, and only when the invocation carries no input. With `$ARGUMENTS` supplied the user has something specific to add and the classifier owns the turn.
- **`draft` / `clarified`** — both halves skip. `/ductus:plan` regenerates `tasks.md` from the plan, and the pass must not fight the forward path.

1. From the project root, run `git status --porcelain --untracked-files=all -- specs/{feature}/scenarios/ specs/{feature}/spec.md specs/{feature}/tasks.md` and parse the output, naming each path from the project root by dropping whatever precedes `specs/{feature}/` (spec 059). The delta consists of:
   - Untracked files under `specs/{feature}/scenarios/` (status `??`).
   - Modified `specs/{feature}/spec.md` or `specs/{feature}/tasks.md` (any status code with `M` in either the index column or the working-tree column).
2. If the delta is empty, emit one line naming what went unexamined, then continue to **Gather the input**:

   ```text
   reconcile: no uncommitted scenario or task edits — {N} scenario(s) under this spec were not examined
   ```

   Omit the line when the feature has no `scenarios/` directory or no scenario files: there is no subject, so there is nothing to overstate.
<!-- audit:ignore-promotion -->
3. **Reconcile pass.** For each scenario file in the delta, read `specs/{feature}/tasks.md` and collect **every** task referencing that scenario — checked and unchecked alike. A task references the scenario when the **slug appears in the task's heading, in a subtask line, or in its `Done when` clause**, a slug match, not a path match: the rule `/ductus:analyze`'s `scenario-consistency` family applies (see §drift-prevention's canonical-source map), so the pass offers no duplicate for a scenario the family considers mapped. The checkbox state selects the prompt, never whether to look.
   - **A pending (unchecked) referencing task exists** — skip the scenario silently: the work is already queued.
   - **Only completed (checked) referencing tasks exist** — offer, naming them, so the operator decides with the existing tasks in view.
   - **No referencing task at all** — offer plainly.

   Prompt **per scenario**, never batched into one accept-all:

   ```text
   scenarios/{slug}.md has no pending task.
     task {N} ({title}) references it and is complete     ← omitted when no task references it
   Append a task for it{, reopening the spec to `in-progress`}?
   ```

   On **confirm**, append the task with the append-task primitive, passing the scenario's `slug` and omitting `body`, the same shape the scenario route writes. Per-scenario arguments are host-supplied, so this call is host work rather than a walker-dispatched step. On **decline**, write nothing and move to the next candidate. The scenario file itself is never created, renamed, duplicated, or rewritten.

   When the pass finishes without offering anything, say what it examined:

   ```text
   reconcile: examined {N} scenario(s) in the delta; each already has a pending task
   ```

4. When the reconcile pass appended at least one task to a `done` spec, invoke `check-owed-work` against the feature, which reports the task appended, and on `owes: true` invoke `set-status` with `from: done`, `to: in-progress` as part of that same action — the prompt in step 3 named the reopen, so it is already consented (§spec-lifecycle). Skip step 5's prompt in that case. On a `planned` or `in-progress` spec no status mutation occurs.
5. If no task was appended and the status is `done`, invoke `check-owed-work` against the feature. On `owes: false`, report that the spec stays `done` because the delta leaves no unchecked box in `tasks.md` and no unticked criterion in `spec.md` — an edit to a scenario's text, the data model or prose owes nothing while the spec is `done` — and continue to **Gather the input**, changing nothing. On an error, the check did not run: report it, change nothing, and continue to **Gather the input**, since without the spec's state no reopen is decided. On `owes: true`, display the prior status (`done`), each delta path with its filesystem mtime, and each unchecked box and unticked criterion the result names, then prompt:

   ```text
   Spec is `done` for what it specifies, but the feature directory has un-tracked scenario or task edits:
     {path-1}  ({untracked|modified}, mtime {ts})
     {path-2}  ({untracked|modified}, mtime {ts})
     ...
   They leave it owing: {each unchecked box and unticked criterion}
   Revert status to `in-progress` to reflect the on-disk delta?
   ```

6. On **confirm**, invoke `set-status` with `from: done`, `to: in-progress` to flip the frontmatter. Display: "Spec reopened to `in-progress`. The on-disk delta is now tracked. Run `/ductus:plan` or `/ductus:implement` next." Exit without entering the classifier and without recording any new input.
7. On **decline**, continue to **Gather the input** without modifying any file. The spec remains `done` and the on-disk delta is left alone; new content the user has routes through the classifier.

Declining a status flip or a reconcile offer is not recorded: the same candidate is offered on the next invocation while it remains in the delta.

Scope note: the delta above is the working tree, so a **committed** hand-added scenario is not a candidate, which is what step 2's line reports. Nothing here distinguishes a scenario documenting already-shipped behavior from one describing unimplemented work, which is why every offer is a prompt.

### Gather the input

If `$ARGUMENTS` is provided, use it as the initial input. Otherwise, ask the user: "What do you want to add to this spec?"

When a scenario is the target artifact, skip the classifier (next section) — scenarios accept questions only, not nested scenarios. Continue directly to **Refine the input (question route)**.

### Classify the input

Apply the heuristic to route the input. The classification is provisional — the user can flip it at the approval gate.

**Question signals (route → question):**

- The input ends with `?`.
- The input starts with an interrogative: `how`, `what`, `when`, `should`, `could`, `would`, `is`, `are`, `do`, `does`, `can`, `which`, `why`, `who`.
- The input contains hedge words: `maybe`, `perhaps`, `not sure`, `unclear`, `unsure`.

**Scenario signals (route → scenario):**

- Declarative or imperative phrasing: `when X happens, Y`; `X must Y`; `X should do Y` (without `?`).
- Concrete event/state language: `on`, `when`, `if`, `after`, `during`, `before`.
- No terminal `?`; no interrogative starter.

**Criterion signals (route → criterion):** the input names itself an acceptance criterion (`criterion`, `acceptance criterion`, an `AC` prefix, or a leading `- [ ]`), or states a testable condition of the whole spec — "`X` is done when `Y`" — rather than a situation and its behavior. Nothing else routes here by default: an input that merely reads as declarative is a scenario until the user `flip`s it.

**Status tiebreaker:** when signals are mixed or absent on a **`done` spec**, default to scenario (the question path refuses on `done`; the criterion route is chosen only by its signals or a `flip`). When signals are mixed on any other status, default to question. On a `draft` spec the criterion route is unavailable: `/ductus:clarify` owns criteria there, so say so, name it, and route the input as a question or scenario.

### Refine the input (question route)

The goal is a question that is precise, actionable, and self-contained — someone reading it during `/ductus:clarify` should understand exactly what needs to be decided without extra context.

1. **Understand intent** — read the target artifact to understand how the question relates to its behaviors, contracts, acceptance criteria, or open areas. If the question's connection to the artifact is unclear, ask the user to explain how it applies.
2. **Draft a refined version** — rewrite the question so it is specific to the spec's domain and terminology, identifies which behavior or criterion it affects, states what decision or information is needed, and stands alone.
3. **Check for duplicates** — compare against entries already in the target artifact's `## Open Questions` section. Use a normalized-whitespace comparison (collapse runs of whitespace, trim, case-insensitive). If the refined form matches an existing entry, report: "An equivalent question is already recorded: '{existing entry}'. Skip or refine further?" On skip, exit without recording; on refine further, incorporate feedback and loop.

### Refine the input (criterion route)

The goal is one testable condition `/ductus:review`'s criteria step can judge, stated in the spec's terms and without an implementation.

1. **Draft** the criterion as one sentence a check could pass or fail, with a backticked repo-relative path where it names a file (§spec-requirements). Do not write an `AC{n}:` label.
2. **Check for duplicates** — compare against the entries under the target's `## Acceptance Criteria` with the normalized-whitespace, case-insensitive comparison the question route uses, ignoring each entry's checkbox and `AC{n}:` label. On a match, report: "An equivalent criterion is already recorded: '{existing entry}'. Skip or refine further?" On skip, exit without recording.
3. **A ticked criterion the input would change** — when the input corrects an existing ticked criterion of a `done` spec, because the criterion and the code disagree, ask the owner which is correct before changing either, unless the invocation explicitly told this command to decide, in which case decide and name the decision in the report, for the commit that lands it to say so (§spec-lifecycle):

   ```text
   {label} is ticked, and the input says the code does otherwise:
     criterion: {its current text}
     input:     {what the input says the code does}
   Which is correct — the code (correct the criterion's text, keep it ticked, the spec stays `done`) or the criterion (the code is a bug)?
   ```

   **The code is correct**: the draft is that criterion's corrected text, which **Record the input** writes in place of its text. It stays ticked, the spec owes nothing and stays `done`, and the review the spec next owes judges the corrected text. **The criterion is correct**: the code is a bug (§bug-handling): leave the criterion as it reads, and `flip` to the scenario route, whose task reopens the spec.
4. **A criterion the draft replaces** — when the input changes a requirement rather than reporting code that disagrees with one (step 3), compare the draft with each existing criterion and name every one it would contradict. The approval gate asks whether the draft replaces one of them, or another the owner names, and the owner's answer decides. A replaced criterion is deleted when the draft is recorded: it is never kept ticked, struck through or annotated as superseded, since `next-criterion` already keeps its label from being reissued (§spec-requirements). A criterion of another spec is that spec's to replace: name it and say to target that spec.

### Refine the input (scenario route)

The goal is a scenario that captures a specific situation and the concrete behavior it triggers. Scenarios live at a lower level of abstraction than the parent spec — narrower scope, plain language.

1. **Walk the bug decision tree** (§bug-handling):
   - **Does a spec exist for the behavior?** If no, stop. Tell the user to create the spec first via `/ductus:specify`, then come back. (`/amend` requires a session target with a real spec file.)
   - **Is the spec ambiguous or incomplete?** If yes — the right fix is to update the spec directly, not record a scenario. Offer to help edit the spec; exit without recording. An edit that would change a ticked criterion of a `done` spec asks the owner first, as step 3 of **Refine the input (criterion route)** does.
   - **Is this a chore rather than a spec addition?** If the input is project maintenance (lint or formatting cleanup, dependency cleanup, repo hygiene, a standalone refactor) that adds no durable requirement and is not really about this spec (§bug-handling, durability test), do not write a scenario or touch the spec: **fix it in this run** (§brownfield-inbox, Finding dispositions). Name the files the fix touches and make it once the user confirms, then verify it with the check that covers it (the project's lint, formatter, or tests). A fix that proves blocked or not mechanical is not a chore: revert it and walk this tree again from the top, since an input that is not mechanical carries a requirement. If the user declines the fix, nothing is written. Exit without recording anything on the spec.
   - **Is the spec clear but the behavior needs lower-level elaboration?** Proceed to draft the scenario.
2. **Derive a slug** — lowercase, hyphenated, no whitespace, no punctuation beyond hyphens. Check `specs/{feature}/scenarios/` for slug conflicts; if a file with that slug exists, ask the user for a different name.
3. **Identify the parent-spec section** — the `section:` frontmatter value names the spec section the scenario elaborates. Read the spec's body to pick an appropriate section, or ask the user.
4. **Draft Context, Behavior, and (optional) Edge Cases** for the scenario — plain language; Given/When/Then syntax is not required.

### Approval gate (both routes)

Show the user:

```text
Recording as [question|scenario|criterion] — preview drafted at [`## Open Questions` entry | `scenarios/{slug}.md` | `## Acceptance Criteria` item].

{preview of the refined content}

Accept this form, refine further, or `flip` to switch route?
```

On the criterion route the preview ends with `Replaces: {label} — {its text}` for each criterion step 4 of **Refine the input (criterion route)** named, or `Replaces: none`, and the prompt asks which, if any, the draft replaces: accepting keeps the lines as shown, and a refinement may name another or none.

- **Accept** → proceed to **Record the input**.
- **Refine further** → incorporate feedback, redraft, re-present.
- **`flip`** → switch the classification to another route (name it when more than one remains). Discard the current refined draft. Re-enter the appropriate **Refine the input** section under the new route. The flip keyword is recognized only as a standalone command at this prompt, not mid-sentence in user-provided content. **On a `done` spec, `flip` toward the question route is rejected**, so `append-question` is never called on a `done` spec. Reject with: "A `done` spec accepts only scenarios and criteria — `flip` to the question route is unavailable. Reopen the spec first (record a scenario, or reflect an on-disk delta) to raise open questions."

The user's acceptance at this gate is the consent for any status mutation that follows. Do not prompt again for the back-edge.

### Impact display (spec target, question route, status ∈ {clarified, planned, in-progress})

When the question route is recording on a non-`draft` spec, display the impact before performing the write:

- The spec's prior status (the value that will be reverted from).
- Existence and last-modified timestamp of `plan.md`, `tasks.md`, and `data-model.md` in the feature directory. Omit files that do not exist.
- The list of files in `specs/{feature}/scenarios/` if that directory exists.
- A one-line dependency note when this spec is named in any other spec's frontmatter `dependencies` field. Scan sibling specs' frontmatter only (no body reads). When matches exist, render: "Note: this spec is a dependency of {comma-separated dependent slugs}; their pipeline checks will block until this spec returns to `clarified`."

This display is informational only — the user's prior acceptance is the consent.

### Impact display (spec target, criterion route, status = done)

Display the same reopen impact as the scenario route, with the criterion in place of the scenario: the prior status qualified as §spec-lifecycle's *A `done` stop never says the request is built* says, preceded by "Not built yet: {request}."; the criterion's text; the text of any criterion it replaces, which is deleted; and a note that the criterion lands unchecked and the spec returns to `done` only once `/ductus:implement` verifies it. A ticked criterion corrected under step 3 of **Refine the input (criterion route)** reopens nothing, so it shows no reopen impact: display the criterion's text before and after, and that it stays ticked and the spec stays `done`.

### Impact display (spec target, scenario route, status = done)

When the scenario route is recording on a `done` spec, display the reopen impact:

- The spec's prior status (`done`, qualified as §spec-lifecycle's *A `done` stop never says the request is built* says, which will revert to `in-progress`).
- The new scenario's path: `scenarios/{slug}.md`.
- A note that the scenario adds a task to `tasks.md` and must be implemented before the spec returns to `done`.

Informational; no separate confirmation prompt.

### Record the input

**Question route:**

1. Invoke `append-question` with the accepted question against the targeted feature — pass the scenario slug when a scenario is the session target. A `duplicate-of` result means an equivalent existing entry suppressed the write: report it. On a spec target whose status is `clarified`, `planned`, or `in-progress` the primitive performs the `→ draft` back-edge in the same atomic write.
2. Invoke `lint-markdown` on the modified file.

**Scenario route:**

1. Invoke `create-scenario` to write `specs/{feature}/scenarios/{slug}.md` with the accepted `section` and the assembled `body` — the `## Context` … `## Edge Cases` markdown passed as one payload. It refuses on slug conflict.
2. Invoke `append-task` with the new scenario's `slug`, omitting `body`, to append a numbered task block to `specs/{feature}/tasks.md`, with the done-when condition "the scenario's described behavior is correctly implemented and tested."
3. If the spec's `status` is `done`, invoke `check-owed-work` against the feature, which reports the task step 2 appended, and on `owes: true` invoke `set-status` to flip `done → in-progress`. On `owes: false`, report it and leave the status: the append-task primitive matches only a pending task, so the check and the write disagree. (For other spec statuses, no status mutation occurs.)
4. Invoke `write-session` to set the new scenario as the session target: pass the feature slug as the feature argument, the repo-relative spec directory as the path argument, the new scenario slug as the scenario argument, and `specs/{feature}/scenarios/{slug}.md` as the scenario-path argument. Display what the write reports: any `notices` it delivered, the `peers` — each other session on this feature, with its scenario when it has one and when it last used its target (§concurrent-features) — and any `expired` or `unreadable` session.
5. Invoke `lint-markdown` on every modified file.

**Criterion route:** the runtime has no primitive that appends a criterion, so the host writes it (000's `plan.md` records why).

1. With the host's file-editing tool, append `- [ ] {criterion}` — unchecked and with no label — as the last item of the spec's `## Acceptance Criteria` list. When the section is missing, add it in template order, before `## Applicable Rules`, else before `## Open Questions`. In the same edit, delete the whole list item of each criterion the approval gate's answer said the draft replaces. Change nothing else in `spec.md` but the references step 3 rewrites.
2. Invoke `label-criteria` against the feature, which assigns the new item its `AC{n}:` label and advances `next-criterion`, never lowering it, so a deleted criterion's label is not reissued. Never write the label by hand.
3. **Rewrite each reference to a deleted criterion's label** (§drift-prevention, *No dead references*). Search the project's live artifacts for the label with the host's search tool, read each hit to tell a reference to this spec's criterion from one to another spec's, and rewrite each reference to the replacement's label where it holds for the replacement, or otherwise to what now holds. A record of the decision, such as a Resolved Question or the commit, keeps the label. Skip this step when nothing was deleted or the deleted criterion carried no label.
4. If the spec's `status` is `done`, invoke `check-owed-work` against the feature, which reports the new criterion unticked, and on `owes: true` invoke `set-status` to flip `done → in-progress`. (For other statuses, no status mutation occurs.)
5. Invoke `lint-markdown` on `spec.md` and on each file step 3 rewrote.

A ticked criterion the owner said the code bears out (step 3 of **Refine the input (criterion route)**) is corrected instead: with the host's file-editing tool, replace that item's text, after its `AC{n}:` label when it carries one, with the accepted draft, keeping its checkbox ticked and its label, and change nothing else; invoke `lint-markdown` on `spec.md`. No status mutation occurs: the spec owes nothing.

### Status mutation summary

| Target | Prior status | Route | Behavior |
| --- | --- | --- | --- |
| Spec | `draft` | question | Append question only. No status mutation. |
| Spec | `clarified` / `planned` / `in-progress` | question | Show impact display, append question, revert `status` to `draft` in the same write. |
| Spec | `done` | question | Not reachable: the tiebreaker routes a `done` spec to scenario, and `flip` toward the question route is rejected. |
| Spec | `draft` / `clarified` / `planned` / `in-progress` | scenario | Create scenario, append task, update session target. No status mutation. |
| Spec | `clarified` / `planned` / `in-progress` | criterion | Append the unchecked criterion, label it. No status mutation. |
| Spec | `done` | criterion | Show reopen impact, append the unchecked criterion, label it, revert `status` to `in-progress` once `check-owed-work` reports it. |
| Spec | `clarified` / `planned` / `in-progress` / `done` | criterion, replacing an existing one | As the row for its status, deleting the replaced criterion in the same write and rewriting each reference to its label. |
| Spec | `done` | criterion, correcting a ticked one the owner says the code bears out | Correct its text in place, keep it ticked. No status mutation: the spec owes nothing. |
| Spec | `draft` | criterion | Not reachable: `/ductus:clarify` owns criteria on a `draft` spec. |
| Spec | `done` | scenario | Show reopen impact, create scenario, append task, revert `status` to `in-progress` once `check-owed-work` reports the task, update session target. |
| Spec | any | chore (scenario-route guard) | Fix it in this run once the user confirms, and exit. No question, scenario, task, or status mutation. |
| Spec | `done` (on-disk delta leaving no unchecked box and no unticked criterion: `check-owed-work` reports `owes: false`) | (precondition) | No prompt and no status mutation: the spec stays `done`. |
| Spec | `done` (on-disk delta `check-owed-work` reports as owed work, user confirms re-open precondition) | (precondition) | Flip `status` to `in-progress` via `set-status`. No question, no scenario, no task. |
| Spec | `done` (no input, delta scenario with no pending task, user confirms the offer) | (reconcile) | Append a task via `append-task` and flip `status` to `in-progress` once `check-owed-work` reports it, in the same action. No new scenario file, no question. |
| Spec | `planned` / `in-progress` (same offer confirmed) | (reconcile) | Append the task only. No status mutation — the spec already accepts work. |
| Spec | `draft` / `clarified` | (reconcile) | Not reached: `/ductus:plan` regenerates `tasks.md` from the plan. |
| Scenario | (no status field) | (forced question) | Append question to the scenario's Open Questions section. The parent spec's status is not read or mutated. |

### Prompt for another

Ask: "Do you have another input to add?" If yes, loop back to **Gather the input**. The mutation rules apply per input — once a spec has reverted to `draft` or reopened to `in-progress`, subsequent inputs in the same session just append.

When the user is done, display the next step:

- If a question was recorded on a spec: "Question recorded. Run `/ductus:clarify` to resolve it." On a spec, the status is now `draft` regardless of where it started.
- If a question was recorded on a scenario: "Question recorded. Run `/ductus:clarify` to resolve it." The parent spec's status is unchanged.
- If a criterion was recorded: "Criterion recorded unchecked as {label}." When it replaced one, add "{replaced label} is deleted; references rewritten in {files}." naming each file step 3 of the criterion route's **Record the input** rewrote, or "no reference found". On a reopened spec add "The spec is `in-progress`; run `/ductus:implement` to build it and `/ductus:review` to verify it."
- If a ticked criterion was corrected: "Criterion {label} corrected; it stays ticked, and the spec stays `done`."
- If a scenario was recorded: "Scenario recorded at `specs/{feature}/scenarios/{slug}.md` and set as the session target. Run `/ductus:implement` to work on the new task."
- If the input was a chore: "That's general maintenance, not a spec addition — fixed in {files}." Nothing was recorded on the spec. If the user declined the fix, say that nothing was written.
- If the user aborted before accepting any input, exit silently — no input was recorded and no status mutation occurred.

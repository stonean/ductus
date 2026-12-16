---
description: Create a technical plan and task breakdown for a clarified spec.
argument-hint: "[feature]"
---

# Plan

Create a technical plan and task breakdown for a clarified spec.

## Purpose

Pipeline gate: clarified → planned. A spec cannot be implemented until it has a plan with technical decisions, affected files, and an ordered task list. This command produces both `plan.md` and `tasks.md`.

## Context

Use the session target: invoke `resolve-session` and display any notices and unreadable session files it returns. If `$ARGUMENTS` is provided, use it to override the session target. If no session target is set and no arguments provided, stop and tell the user to run `/ductus:target` first.

## Spec File Detection

Read `spec.md`. If it does not exist, stop and report: "Spec does not exist. Run `/ductus:specify` first."

## Gate

Read the spec's `status` field from the YAML frontmatter at the top of the file. If `status` is not `clarified`, stop and report:

- `draft` → "Spec has unresolved open questions. Run `/ductus:clarify` first."
- `planned` / `in-progress` → "Spec is already planned. Run `/ductus:implement` to begin implementation."
- `done` → the message §spec-lifecycle's *A `done` stop never says the request is built* says, then "Run `/ductus:amend` to capture new work as a scenario."

## Scope Boundaries

- Read only files needed for planning: the target spec, `specs/system.md` and the parts `check-artifact-size` lists under it, named when the plan is presented, and cross-spec files per **§Cross-spec context checklist** in `.ductus/reference/plan.md`. Do NOT read source code, test files, or unrelated specs *speculatively* or to browse the codebase. **Grounding carve-out (§grounding):** you MAY read the specific existing source, schema, or interface a technical decision directly depends on — read narrowly to substantiate that one decision, never to survey — and MUST cite what you read as §grounding's *Cite what you consulted* says, or mark the claim an assumption. This is the only sanctioned source read; the ban on speculative reads stands.
- Do NOT begin implementation. This command produces `plan.md` and `tasks.md` only.
- Reference: §grounding, §plan-phase, §tasks-phase, §readiness-check, §text-first-artifacts (constitution loaded by `/ductus:target` — do not re-read).

## Instructions

> **For agent runtimes**: the Invoke steps below call the ductus runtime's MCP tools; without the server, stop and say to restart or re-run `/ductus` (§runtime-host-integration).
>
> **Claude Code:** load this command's `ductus` tools in one `ToolSearch` call, and send the command's first `ductus` call in that same message, since a tool can be called beside the search that loads it: `select:mcp__ductus__append-task,mcp__ductus__check-artifact-size,mcp__ductus__create-plan-artifacts,mcp__ductus__derive-boundary,mcp__ductus__gate-confirm,mcp__ductus__lint-markdown,mcp__ductus__read-section,mcp__ductus__set-status`

**Where a named section lives.** This command's reference is `.ductus/reference/plan.md`. A section named here, or cited elsewhere as part of this command, that has no heading in this file is there. When a step points at one, invoke `read-section` with that path and every section the step names, in one call, rather than reading the whole file.

**Exec-path scope** (`ductus exec plan`): steps 4–6 cross the boundary at the `writeSpecBody` extension point, but the task breakdown (step 7) and the substantive readiness checks (**§Validation gate** in `.ductus/reference/plan.md`) are spec-wide semantic host work with no extension marker, so the subprocess walker no-ops them by design — the runtime owns no primitive for authoring the task breakdown, whose tasks the host writes through `append-task`, or for the criteria/consistency judgments. A host driving `ductus exec` performs them itself before accepting the step-9 gate. `markdownlint` (steps 2, 11) and the artifact-size check (step 8) are advisory on every path — neither blocks the clarified → planned transition. This scope reduction mirrors clarify's and is not a silent gap.

1. Invoke `read-spec` against the targeted feature to load the spec's frontmatter, sections, acceptance criteria, and open-question count, reading `sections`, `acceptance-criteria` and `open-questions` from the file its `lists-file` names when its `form` is `file`. The result drives downstream prompts; the procedure refuses to proceed when the spec's status is not clarified.

   1. Invoke `derive-dependencies` as the safety net, per **§Recompute dependencies (safety net)** in `.ductus/reference/plan.md`. It reports without writing, so drift from uncommitted body edits surfaces before the plan reads its cross-spec context; do not pass `--write`.

2. Invoke `lint-markdown` against the feature directory's markdown files. Pre-plan violations are surfaced as advisory findings; the procedure continues regardless.

3. Invoke `create-plan-artifacts` against the targeted feature to copy the plan and tasks templates into the feature directory — pass `include-data-model` when the feature introduces or modifies domain entities or data structures. Missing artifacts are created (atomic, mode-preserving); pre-existing ones are never touched and report back `kept`. When any artifact is `kept`, run the prompt under **§Detect existing artifacts** in `.ductus/reference/plan.md`: on **keep** (the default), proceed with the files as they stand; on **replace**, re-invoke with `overwrite: true` to copy fresh templates over them.

4. <!-- llm:writeSpecBody --> Fill the Technical Decisions section of the plan. The host returns the markdown body for the section; the walker forwards the response through the context.

5. <!-- llm:writeSpecBody --> Fill the Affected Files section of the plan. The host returns a table listing files this feature creates or modifies, alongside an action and purpose for each row. The runtime write boundary used by `/ductus:implement` is derived from git history; this section is a planning aid, not authoritative.

6. <!-- llm:writeSpecBody --> Fill the Trade-offs section of the plan. The host enumerates the considered-and-rejected alternatives plus known limitations.

<!-- audit:ignore-promotion -->
7. **Author the task breakdown.** Break the plan into discrete, ordered work items in `tasks.md`, following **§Create the task breakdown** in `.ductus/reference/plan.md`. Step 3 copied the `tasks.md` template, or kept the file, with any `next-task:` counter a prune left; this step fills it, writing each task in order through the append-task primitive, which numbers it from that counter, never by hand (spec 041, AC21). This is spec-wide semantic host work with no extension marker (see the exec-path scope note above) — the runtime provides no primitive for the breakdown itself, so the host authors each task and the append-task primitive writes it.

8. Invoke `check-artifact-size` against the feature to measure the spec's artifacts, the plan and tasks just written among them, against the configured read size — `.ductus/config.toml` `[artifacts] read-size-bytes`, 50,000 bytes by default — reading `oversized`, `skipped` and `notices` from the file its `lists-file` names when its `form` is `file`. Print the `warning` of each entry in `oversized`, which says the file may not be read in one call and names the fixes for its kind, and each of the result's `notices`, and name each `skipped` subject as not examined. The result is advisory, like markdownlint: it never blocks the clarified → planned transition. A `read-size-bytes` that is not a positive whole number of bytes, or an `artifacts` that is not a table, is a configuration error, not a result: the primitive fails naming the setting, the value, the file and the accepted form, and the command halts rather than measuring at the default.

9. Run **§Validation gate** in `.ductus/reference/plan.md` and **§Cross-spec impact check** in `.ductus/reference/plan.md`, then invoke `gate-confirm` with a prompt that presents their results and a summary of the plan body and the task breakdown and asks the user to approve the transition from clarified to planned. On confirmation, continue to step 10; on denial, the walker exits cleanly without modifying the spec.

10. Invoke `set-status` to flip the spec frontmatter's status from clarified to planned; the primitive guards against a stale "from" value and refuses a write over a `spec.md` another writer changed since it read it, so concurrent edits surface as an operational error rather than a silent overwrite; on that error, report the conflict and run the step again. On success display: "Run `/ductus:implement` to begin implementation."

11. Invoke `lint-markdown` a second time. Any violations surface as advisory findings the user resolves before running `/ductus:implement` — markdownlint is advisory, never a transition blocker.

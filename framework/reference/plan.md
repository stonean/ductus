# plan — reference

The numbered steps in `plan.md`'s Instructions invoke the primitives that automate the deterministic phases; the rest of the procedure (existing-artifact protection, cross-spec context checklist, plan section contents, task breakdown rules, readiness gate, and cross-spec impact check) is below.

**Where a named section lives.** A section named below with no heading here is in the command file, `plan.md`, with the numbered steps this file cites. A bare `§name` is a heading here or a constitution marker; one with another file's path on its line is a heading there, unless it is a constitution marker.

## Recompute dependencies (safety net)

Invoke `derive-dependencies` (report-only by default; it walks every spec — there is no per-spec mode). If it reports drift, the `dependencies:` frontmatter is stale from uncommitted body edits; surface that and recommend committing (the pre-commit hook syncs it) or running `.ductus/bin/ductus derive-dependencies --write` manually, then evaluate cross-spec context against the current frontmatter. A non-zero `unwritable-count` counts specs whose derived `dependencies:` cannot be written without breaking their frontmatter: name each, from `unwritable` or, past the read size, the file `lists-file` names, and say to edit that key by hand, since the pre-commit hook stops every commit until then. A non-zero `unparseable-count` counts specs whose frontmatter never closes: name each the same way, as not derived, never as in sync. Neither stops this command. Do not pass `--write` from this command.

## Detect existing artifacts

Before generating any artifacts, check the feature directory for existing plan files. This protects work the user may have already invested — including plans that survived a `/{project}:amend` back-edge cycle.

1. Check the feature directory for `plan.md`, `tasks.md`, and `data-model.md`.
2. If none of those files exist, skip this section and proceed to the cross-spec context checklist with the standard template-copy flow unchanged.
3. If any of those files exists, list each one that exists with its last-modified timestamp (stat the file for the mtime — `create-plan-artifacts` reports each pre-existing artifact as `kept` but carries no wall-clock data), then prompt: "Plan artifacts exist from a prior `/{project}:plan` run. Keep them and run the readiness check, or replace with fresh templates?" The default is **keep**.
4. **Keep** — skip the template copy entirely. Do not overwrite or modify the existing artifacts during this step. Proceed to the cross-spec context checklist; in **Create the plan** and **Create the task breakdown**, skip the "copy template" steps and treat the existing files as the working artifacts. Then run the validation gate. Advance status to planned only if all readiness checks pass; on failure, report the specific failures and exit without advancing.
5. **Replace** — copy fresh templates over the existing files. The user is responsible for re-applying any kept content. A replaced `tasks.md` keeps the `next-task:` counter the old file carried, so the tasks appended after it never reissue a number a prune or reset removed (spec 041, AC21).

## Cross-spec context checklist

<!-- audit:kept read before the steps; the command's Scope Boundaries cite it -->

Before creating the plan, load only the cross-spec context this feature actually needs:

- **Always read:** `specs/system.md` and its parts — architecture patterns and shared conventions. Invoke `check-artifact-size` with `project-files` and no feature, read `parts` from the file its `lists-file` names when its `form` is `file`, read every part whose `project-file` is `system.md`'s path and whose `state` is `measured`, and name the parts read when presenting the plan (spec 087). A part listed `unreadable` is not read, and the validation gate reports it.
- **Read if the feature emits or consumes events:** `specs/events.md` and each part the same result lists under it — check for naming conflicts and reuse opportunities.
- **Read if the feature introduces error codes:** `specs/errors.md` and each part the same result lists under it — check code ranges and format conventions.
- **Read if the feature has dependencies:** the spec file (not plan or tasks) of each dependency listed in this spec's frontmatter `dependencies` field — confirm `status` and understand the contracts this feature builds on.
- **Read if the feature introduces or modifies domain entities or data structures:** `data-model.md` files from related specs — check for structural conflicts.
- **Read to ground a decision (§grounding):** the specific existing source, schema, or interface a technical decision directly depends on — read narrowly, and cite what you read, as §grounding's *Cite what you consulted* says, in the decision's rationale. A claim about how existing code behaves that you did not read is an assumption and must be labeled one.
- **Do NOT read** plans, tasks, or scenarios from other features, and do NOT read source code *speculatively* or to browse — the targeted grounding read above is the only sanctioned source read.

## Create the plan

1. **If the user picked "keep" in the existing-artifact prompt above**, skip the template copy — `plan.md` is already on disk and is the working artifact. Otherwise (no prior artifacts, or "replace"), copy `specs/templates/plan.md` into the feature directory as `plan.md`.
2. Fill in (or, on the keep path, edit/extend the existing content):
   - **Technical Decisions**: each decision with rationale. Name the code a decision concerns as §grounding's *Cite what you consulted* says, rather than reproducing it: a code sketch goes stale the moment the code lands, and it regrows a plan that was trimmed to stay readable in one call. **Ground every claim about existing code, schema, or interfaces in the source — read the specific file (or query the dev database) and cite it, or label the claim an assumption (§grounding). Do not assert how existing code behaves from memory or conversation.**
   - **Affected Files**: a *planning aid* — list the files you expect to create or modify so reviewers can sanity-check scope. Each backticked path in a row's File cell joins `/{project}:review`'s scope, so name each file you expect to change as its own path.
   - **Data Model**: data structure definitions. Create `data-model.md` if the feature introduces or modifies domain entities or data structures.
   - **Trade-offs**: what was considered and rejected, known limitations.
3. Cross-validate against the files loaded in the checklist above:
   - Plan must not conflict with `specs/system.md` or a part of it.
   - Data model must be consistent with related specs.
   - Event types must align with `specs/events.md` and its parts.

## Create the task breakdown

1. **If the user picked "keep" in the existing-artifact prompt above**, skip the template copy — `tasks.md` is already on disk and is the working artifact. Otherwise (no prior artifacts, or "replace"), copy `specs/templates/tasks.md` into the feature directory as `tasks.md`.
2. Break the plan into discrete, ordered work items:
   - Each task is small enough to complete and verify in a single session.
   - Each task closes with its completion condition written on its own line as `- **Done when**: <condition>` — this exact marker is what `read-tasks`/`check-artifacts` recognize (a checkbox-nested `- [x] Done when: …` or a bulletless `Done when: …` is tolerated on read, but author the canonical bold form).
   - Tasks respect dependency order.
   - Tasks are derived from the plan, not invented independently.
   - Each task is written through the append-task primitive, in order, with its title, its subtasks as body items and its done-when, so it takes its number from the `next-task:` counter a prune or reset left, or from the highest number present plus one (spec 041, AC21); fill the template's heading first, and add a working note as prose to the appended task.
   - No task schedules `/{project}:review`, `/{project}:analyze` or the completion gate: they run once every task is done, and `write-review` and `write-analysis` refuse to record before then (spec 079). What a spec owes them is prose on its pending task, as §tasks-phase has handoff state.

## Validation gate

Before proposing the status transition, run the readiness check. The substantive checks must pass — failures block the transition:

- **The spec directory is committed** — at least one commit touches `{specs-root}/{feature}`. `/{project}:implement` derives its write boundary from that history, so a spec that reaches `planned` with an uncommitted directory provably cannot start: the gap would surface one command later, as a failure to begin work rather than a failure to plan. Invoke `derive-boundary` to evaluate it (a result carrying `guidance` is the no-history signal). On failure, report the guidance — commit the spec directory, or seed a `write-boundary` in the session — and do not advance.
- Acceptance criteria are concrete and testable
- All open questions are resolved
- Data model exists if the feature introduces or modifies domain entities or data structures
- Plan does not conflict with `system.md`, a part of it, or other feature specs; a part listed `unreadable` is reported in the gate prompt as unexamined, never as no conflict
- Data model is consistent with related specs
- Event types align with `events.md` and its parts
- Tasks are ordered and each has a clear definition of done

Markdownlint (`npx markdownlint-cli2` over the feature directory's `.md` files) runs as an **advisory** check — surface any violations for the user to resolve before `/{project}:implement`, but do not block the transition on them (this matches runtime step 11).

The artifact-size check (runtime step 8, `check-artifact-size`) is **advisory** too. It measures `spec.md`, `plan.md`, `tasks.md`, `data-model.md` and each scenario against `.ductus/config.toml` `[artifacts] read-size-bytes` (50,000 bytes by default) and prints a warning, with the fixes for its kind, for each one an agent may not read in one call. Surface the warnings and do not block the transition on them; a threshold that is not a positive whole number of bytes, or an `artifacts` that is not a table, halts the command instead, as step 8 says.

If any substantive check fails, report the specific failures and do not propose the transition. The user fixes the issues and re-runs the command.

## Cross-spec impact check

After the plan is written and before finalizing, list every sibling spec referenced by inline markdown link in the spec or plan body. Ask: "Do any of these referenced specs need an update because of decisions made here?" If yes, the §cross-spec-impact rule applies — record the change in the affected spec as a new acceptance criterion or scenario, with a back-link to this spec. Informational; does not block.

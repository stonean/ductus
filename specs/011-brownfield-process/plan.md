---
title: "011-brownfield-process — plan"
---

# 011 — Brownfield Process Plan

## Overview

Three workstreams: (1) capture sparse brownfield input as a skeleton spec, (2) rename `triage` to `inbox` across all `ductus` artifacts, (3) document the brownfield process, scenario promotion, and cross-spec impact patterns in the constitution and README.

## Technical Decisions

### Capture is `/specify` with sparse input

Capturing an existing feature uses `/{project}:specify` (`framework/commands/specify.md`) with a sparse description: it creates a numbered spec directory, drafts a skeleton spec from the freeform input, and writes the session target, without pressure for comprehensive criteria. There is no separate capture command.

### Inbox rename strategy

The rename is a direct find-and-replace across all files that reference `triage`. The word "triage" is replaced with "inbox" in file names, headings, section markers, command references, and prose. Files are renamed (not copied) to preserve git history.

To keep the diff reviewable, the rename is done as a single task before other content changes.

### Ductus file manifest updates

`framework/bootstrap/ductus.md` names the inbox where it named `triage`: its file manifest installs `framework/templates/project/inbox.md` as `specs/inbox.md`, and its slash command manifest installs `framework/commands/groom.md`.

### Constitution additions

Three new sections added to `constitution.md`:

- **Brownfield process** — beside the brownfield inbox section, under Bug Handling. Documents the capture → incremental growth → promotion lifecycle.
- **Scenario promotion** — under the existing scenarios section. Documents when and how to promote a scenario to its own spec.
- **Cross-spec impact** — new pipeline boundary. Documents that changes land where they belong with a signpost back to the originating spec.

They belong in the constitution because each is a rule for every project running the pipeline, which §drift-prevention routes there, and every command already reads it there (`/{project}:target` loads it once per session), so no command restates them.

### A spec edit writes no open question above `draft`

Step 3 of the groom reference's §Groom decision tree, which `/{project}:implement`, `/{project}:review` and `/{project}:analyze` also walk, bars a confirmed spec edit from writing an open question into a spec above `draft`: the edge into `draft` is `/{project}:amend`'s alone (014), and a `done` spec takes a question only as a scenario or a criterion, as amend rejects one there, since a question is no owed work and reopens nothing (084). An undecided item routes as a scenario and a requirement gap as a criterion; groom's spec route points at the guard rather than restating it. A `done → draft` back-edge was rejected, since it would reverse 084's decision (the agent's recommendation, adopted by the operator, 2026-12-08). `runtime/tests/groom_command.rs` holds the guard, the route's pointer and amend's `done` refusal together, so neither command drops the rule while the other keeps it.

### Cross-spec signposts

A brief note is added to 006-bug-workflow's spec.md indicating that `triage` was renamed to `inbox` by 011. The note does not change 006's status — it is informational only, not a behavioral change.

A brief note in 007-govern-workflow's spec.md records that 011 renamed it from `007-adopt-workflow`. This is also informational — 007's status does not change.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `framework/commands/groom.md` | Modify | Update heading, references, and content from triage to inbox; the spec route points at the spec-edit guard. |
| `framework/reference/groom.md` | Modify | Step 3 of §Groom decision tree: a spec edit writes no open question above `draft`. |
| `runtime/tests/groom_command.rs` | Create | Holds the spec-edit guard, groom's pointer to it and amend's `done` refusal together. |
| `.claude/commands/ductus/groom.md` | Modify | Update heading, references, and content from triage to inbox. |
| `framework/templates/project/inbox.md` | Modify | Update heading and content from triage to inbox. |
| `framework/bootstrap/ductus.md` | Modify | Update file manifest, command manifest, post-scaffolding output. |
| `framework/constitution.md` | Modify | Rename triage section to inbox; add brownfield process, scenario promotion, cross-spec impact. |
| `README.md` | Modify | Rename triage to inbox; update brownfield section |
| `framework/commands/help.md` | Modify | Update triage references to inbox. |
| `.claude/commands/ductus/help.md` | Modify | Update triage references to inbox. |
| `AGENTS.md` | Modify | Update triage references to inbox |
| `specs/006-bug-workflow/spec.md` | Modify | Add signpost noting triage → inbox rename by 011 |

Not modified (historical specs — self-contained at time of writing):

- `specs/006-bug-workflow/plan.md`
- `specs/006-bug-workflow/tasks.md`
- `specs/007-govern-workflow/plan.md`

## Open Questions Resolved

All open questions were resolved during the clarify phase. No new questions surfaced during planning.

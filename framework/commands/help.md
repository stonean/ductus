---
description: Display an overview of the pipeline and its slash commands.
---

# Help

Display an overview of the pipeline and how to use its slash commands.

## Purpose

A static, at-a-glance guide to the pipeline: the states a spec moves through, the command for each transition, and the key concepts (session target, inbox, rules). Printed verbatim — it scans no files and runs no commands.

## Scope Boundaries

- Prints a fixed guide. Do NOT read spec files, list directories, run generators, or invoke any primitive — on this path the command calls no runtime and has no side effects. A help the user types in Claude Code or Pi is answered from this same guide by the runtime, with no model turn (spec 080).
- The command tables in the guide are pre-generated from each command's frontmatter `description:` — print them as written, and do NOT assemble them at print time.

## Instructions

Print the following guide exactly (do not scan files or run commands):

---

## {project} — Spec-Driven Development Pipeline

{project} is a set of slash commands that guide features from idea to implementation through a structured pipeline.

### Pipeline States

```text
draft → clarified → planned → in-progress → done
```

Two back-edges keep the lifecycle honest:

- `/{project}:amend` reverts a `clarified`, `planned`, or `in-progress` spec to `draft` when a new open question surfaces — `draft` is the only status that tolerates open questions. The next `/{project}:clarify` resolves the question and the spec advances forward again.
- A `done` spec is `in-progress` exactly while its `tasks.md` holds an unchecked box or its `spec.md` an unticked criterion. The command whose write leaves that work owed reopens it: a new criterion, or a scenario through the task it appends. An edit to a scenario's text, a data model or prose leaves it `done`.

Each feature lives in `specs/NNN-feature-name/` and progresses through these states by running the corresponding command.

### Commands

#### Pipeline (advance state)

<!-- generated:commands-pipeline:start -->

| Command | Pipeline Gate | Description |
| --- | --- | --- |
| `/{project}:specify` | → draft | Create a new feature spec. |
| `/{project}:clarify` | draft → clarified | Resolve open questions and advance a spec from draft to clarified. |
| `/{project}:plan` | clarified → planned | Create a technical plan and task breakdown for a clarified spec. |
| `/{project}:implement` | planned → in-progress → done | Execute implementation tasks for the targeted feature. |
| `/{project}:review` | its record gates `done` | Audit code against rules — security, reuse, quality, efficiency, simplicity. Writes review.md; blocks done on MUST violations. |
| `/{project}:analyze` | its record gates `done` | Audit artifacts against each other — spec, plan, tasks, scenarios, frontmatter, dependencies, rule IDs. Detection never modifies an artifact it audits; each live finding is then fixed, deferred, or waived, with only a gating finding's deferral or design edit reaching the operator, the run is recorded, and --fix reverts a done spec drifted by review state. |

<!-- generated:commands-pipeline:end -->

#### Refine

<!-- generated:commands-refine:start -->

| Command | Description |
| --- | --- |
| `/{project}:amend` | Add a question, a scenario or a criterion to the targeted spec (classifier-driven). |
| `/{project}:prune` | Prune a feature's spec directory — drop spent task sections or reset tasks.md, move plan sections outside the design record home before removing them, and drop review.md entries on files the spec does not own — or, with --project, move each project-file entry to its home. |
| `/{project}:fold` | Fold a branch-scoped spec into its upstream home and retire the staging directory. |
| `/{project}:consolidate` | Merge a spec into another and remove its directory, first re-pointing the inbound pointers it reads. |

<!-- generated:commands-refine:end -->

#### Brownfield (absorb existing reality)

<!-- generated:commands-brownfield:start -->

| Command | Description |
| --- | --- |
| `/{project}:log` | Record a raw item to the inbox. |
| `/{project}:groom` | Walk the inbox and route each item to its proper home. |

<!-- generated:commands-brownfield:end -->

#### Orient

<!-- generated:commands-orient:start -->

| Command | Description |
| --- | --- |
| `/{project}:target` | Set the working feature (and optionally scenario) for this session. |
| `/{project}:link` | Register a service so cross-service references resolve to its lifecycle status. |
| `/{project}:status` | Display the pipeline view for all feature specs. |
| `/{project}:help` | Display an overview of the pipeline and its slash commands. |

<!-- generated:commands-orient:end -->

#### Bootstrap (one-time per project)

<!-- generated:commands-bootstrap:start -->

| Command | Description |
| --- | --- |
| `/ductus` | Adopt or update ductus in an existing project. |
| `/{project}:configure` | Configure settings.local.json with permissions for slash commands. |

<!-- generated:commands-bootstrap:end -->

### Typical Session

```text
/{project}:configure                 # first time only
/{project}:status                    # see where everything stands
/{project}:target 000                # pick a feature to work on
/{project}:clarify                   # resolve open questions
/{project}:plan                      # generate implementation plan
/{project}:implement                 # write the code
```

### Key Concepts

- **Session target** — The feature you're currently working on. Most commands operate on the target by default. Each agent process launched with a session identity (`DUCTUS_SESSION`, or on Claude Code the session id it passes to its tools) keeps its own target, so several agents can share one working tree; `.ductus/session.toml` holds the shared default.
- **Dependencies** — Features declare dependencies in their spec. A feature is blocked until its dependencies reach `clarified` or later.
- **Artifacts** — Each feature directory can contain `spec.md`, `plan.md`, `tasks.md`, `data-model.md`, `research.md`, and a `scenarios/` subdirectory, plus the `review.md` and `analysis.md` records that `/{project}:review` and `/{project}:analyze` write.
- **Scenarios** — A scenario is a spec at a lower level of abstraction. Scenarios live in `specs/NNN-feature/scenarios/slug.md` and capture bugs, edge cases, and detailed behavior. Each scenario gets a linked task in `tasks.md`.
- **Bug decision tree** — When a bug is reported, the first matching condition decides the route: (1) no rule covers the cross-cutting concern → promote it to a rule, (2) no spec exists → write the spec first, (3) spec is ambiguous → fix the spec, (4) spec is clear → fix the code, adding a scenario only when the requirement needs more precision.
- **Inbox** — `specs/inbox.md` is the place for todos you capture by hand. Items are recorded with `/{project}:log` and groomed with `/{project}:groom` into a rule, a spec, a scenario, a chore done in the pass, or a discard. Nothing a pipeline run finds lands there: `/{project}:review`, `/{project}:analyze`, and `/{project}:implement` fix, defer, or waive their own findings. `/{project}:status` shows how many items are outstanding.
- **Finish before moving on** — Prefer completing a feature through the full pipeline before starting the next. Depth-first keeps context focused.

---

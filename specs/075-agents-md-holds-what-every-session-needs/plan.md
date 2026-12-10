# 075 — AGENTS.md holds what every session needs Plan

Implements [075 — AGENTS.md holds what every session needs](spec.md).

## Overview

Four specs own most of the surfaces this spec changes, so their changes land as scenarios on them, each back-linking here with the task `create-scenario` appends: `063-oversized-artifacts-warn-with-a-fix` measures the project files, `041-task-pruning` reduces them, `055-shared-constitution` measures shared constitutions, and `050-constitution` writes the routing text. This spec's own tasks are what no other spec owns: the `ductus:memory-routing` block, the four project templates, the shipped hook's step, the config documentation, the sweep, and the release that ships them together.

## Technical Decisions

### Work lands on the owning specs

Each owned surface changes through a scenario on its owner, per `AGENTS.md`'s rule to route shared runtime work to its owning spec; the owner's back-link discharges this spec's `cross-spec-impact:` (§cross-spec-impact). Recording a scenario takes `063` and `055` from `done` to `in-progress` (§spec-lifecycle, new scenario); `041` and `050` were already `in-progress` when this plan was made. Each primitive's shapes go in its owner's `data-model.md`, never here, so each shape has one canonical source.

### `check-artifact-size` measures the project files (063)

- **Arguments.** `feature` becomes optional (`runtime/src/schema/primitives.rs`, `CheckArtifactSizeArgs`). `project-files` adds the four subjects: `AGENTS.md` at the project root and `{specs-root}/system.md`, `events.md` and `errors.md`. `staged` measures each file's index copy against its `HEAD` copy. It requires `project-files` and excludes `feature`. A call with neither `feature` nor `project-files` is an argument error.
- **Result.** The shared keys stay at the top level (`threshold`, `examined`, `oversized`, `skipped`, `notices`). Two flattened `Option` halves follow, sharing no key, per `AGENTS.md`'s gotcha on two-shape results. The spec half is `feature`, `status`, `decisions` and `path`. The project half is `project-files`, one record per file: path, state (`measured`, `absent`, `unreadable`) and bytes, plus `head-bytes` and `refused` in staged mode. A feature-only call returns exactly today's keys and values, so `/clarify` and `/plan` see no change.
- **Reporting.** An oversized project file joins `oversized` under its own `ArtifactKind`. Its one fix, a new `FixKind`, is `/prune --project`, and its warning names no reopen. Pages and warnings are computed as for spec subjects (`runtime/src/primitives/check_artifact_size.rs`, `run`). The limit is `resolve_threshold` unchanged: one key for all four files (spec, Resolved Questions). With a feature given, a stored waiver in that feature's `analysis.md` covers a project file as it covers a spec subject (`decide`), so it re-fires on growth into another page.
- **Absent and unreadable.** An absent project file is reported as state `absent`. This departs from 063's rule that a missing spec subject goes unreported, because this spec requires a missing project file to get its own result. An unreadable one goes to `skipped` under `artifact-unreadable`, as now.
- **Staged mode.** It reads the index the pending commit records (`ProjectRepository::staged_index`, spec 018) and `HEAD` blobs through `ProjectRepository::discover` (`runtime/src/primitives/mod.rs`), converting paths with `to_git`, so a project in a repository subdirectory (spec 059) measures the right blobs. A file is refused when its staged copy is over the limit and either has no `HEAD` copy or is larger than it. A file absent from the index is `absent` and passes, which is the deleted-file edge case. The CLI exits 1 when any file is refused or unreadable, through `emit_result_gated` (`runtime/src/main.rs`), and prints each one's file, size, limit and fix on stderr, as `report_broken_links` does for `check-corpus-links`.
- **`/analyze`.** Step 17 passes `project-files: true` with the feature. On the exec path, the walker reads no argument from a step's text, so `derive_analyze_seeds` seeds the key (`runtime/src/interpreter/mod.rs`, applied only when the command is `analyze`). `/clarify` and `/plan` stay feature-only, since the spec places the check in the hook, `/analyze` and `/target` only.

### The shipped hook refuses growth past the limit (075)

`framework/bootstrap/hooks/ductus-pre-commit` runs `check-artifact-size --project-files --staged` after its re-stage block, beside `check-corpus-links`. Like that check, it writes nothing the commit stages (past `[artifacts] read-size-bytes` each writes a list file under the self-ignoring `.ductus/results/`; 063's data model, **Size**), and a blocking check placed before the re-stage would leave the derived rewrites unstaged (the hook's own comment on `check-corpus-links`' placement). The hook's capability loop probes subcommand names only, and older runtimes already have `check-artifact-size`. So the hook captures `check-artifact-size --help` into a variable and checks it for `--project-files`, rather than piping it (§grounding), and halts with the loop's too-old message when the flag is missing. This repository's `.githooks/pre-commit` is unchanged. `scripts/lint-governing-size.sh` already holds this repository's `AGENTS.md` to a hard ceiling below the 50,000-byte read size (spec 089), which is stricter, and this repository has no `events.md` or `errors.md`.

### `resolve-constitutions` measures what it loads (055)

`write_review.rs` and `write_analysis.rs` call `resolve_constitutions::run` directly. So measurement goes in a wrapper the primitive entry dispatches, and those two callers keep the unmeasured resolution. An invalid `read-size-bytes` must not newly halt `write-review` or `write-analysis` (`QUAL-DELEG-001`). Each loaded `ConstitutionRecord` gains its `bytes`, whether it is over the limit, and a runtime-worded warning naming the alias, size, limit and the owning `repo` as the fix. A skipped record carries none of these, and `/target` reports it as *not measured*. The result carries `threshold` only when `examined` is above 0, so a project with no registry reads no new key (055 AC1). `/target` step 4 renders the size beside each alias and never blocks on it.

### `/prune --project` and a `prune-project` primitive (041)

041 owns this design. It is recorded in 041's plan, under the `prune-project` decision, in its `data-model.md` §`prune-project`, and in its scenario `prune-walks-the-project-files`.

### The constitution's text (050)

AC1's test and homes go in §drift-prevention *Shared knowledge stays in git*, and AC13's definitions go in the §spec-phase tree. `framework/constitution.md` is capped at 50,000 bytes (`scripts/lint-governing-size.sh`, `CEILINGS`) and measured 49,993 (`wc -c`, 2026-10-29, a figure that includes another session's uncommitted edits). So 050's task cuts at least as many bytes as it adds, in the same commit. That task also rewrites 050's scenario `artifacts-are-as-short-as-their-required-content`, whose rule that existing artifacts are not swept stops holding for the four project files.

### The memory-routing block and the templates (075)

- **Block.** The one line in step 1 of the **Memory routing** merge, under **§Shared files with conflict handling** in `framework/bootstrap/ductus.md`, names `AGENTS.md` for what every session needs and each other home with when to read it. `merge-managed-block` writes it on every run, so existing adopters receive it. `framework/bootstrap/govern.md` carried the line while it was a byte-identical copy; since 049's AC14 it is a stub.
- **Templates.** The `agents.md` template's header points at the constitution's test and drops its instruction to append a project-only rule to the matching section. Its Project Structure keeps the three top-level rows and replaces the `specs/` subtree with a pointer to §spec-phase. The `system.md`, `events.md` and `errors.md` headers each point at §spec-phase. These reach new adoptions only (spec, Surfaces).
- **This repository's `AGENTS.md`.** Its header carries the same "append to the matching section" instruction, so the sweep changes it to match.

### Verification

- **Owner primitives.** Runtime tests in each owner prove the deterministic halves: AC5's one-byte-over, at-limit, absent and unreadable cases; staged refusal; AC15's over-limit constitution; and `prune-project`'s segmentation, stale refusal, home creation and literal search. Each test is shown to fail with its behavior removed (`QUAL-TEST-001`).
- **AC14.** Family 22 (`scripts/audit/adopter-shell-behavior.sh`) already runs the shipped hook in adopter-shaped trees, so the grow, add, shrink, unchanged and delete cases join it.
- **AC6, AC11 and AC12.** These rest on host judgment, so they are verified by a `claude -p` run of `/ductus:prune --project` over a fixture project under `/tmp`, with the result cited in the landing commit, as 072 verified its AC7.

### Landing order and release

`--ref=main` adopters run whatever is on `main`, so 041's walk lands no later than 063's project mode and this spec's hook step, both of which name `/prune --project`. AC7 then holds for any tag: none can contain the check without the walk, which `git tag --contains` verifies. The tag itself is cut after the touched specs reach `done`, per `AGENTS.md`'s Workflow, so it is no task here.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `framework/constitution.md` | Modify | AC1 routing, AC13 tree lines, offsetting cut (050's task) |
| `framework/bootstrap/ductus.md` | Modify | Memory-routing line; `[artifacts]` schema comment |
| `framework/bootstrap/govern.md` | Modify | Byte-identical mirror of `ductus.md` |
| `framework/templates/project/agents.md` | Modify | Header pointer; Project Structure without the spec tree |
| `framework/templates/project/system.md` | Modify | Header pointer |
| `framework/templates/project/events.md` | Modify | Header pointer |
| `framework/templates/project/errors.md` | Modify | Header pointer |
| `framework/bootstrap/hooks/ductus-pre-commit` | Modify | Staged size step and its capability probe |
| `framework/commands/prune.md` | Modify | `--project` walk; step 9 routing (041's task) |
| `framework/reference/prune.md` | Modify | Markdown-only project-file walk (041's task) |
| `framework/commands/analyze.md` | Modify | Step 17 passes `project-files` (063's task) |
| `framework/reference/analyze.md` | Modify | §Artifact size (advisory) covers the project files (063's task) |
| `framework/commands/target.md` | Modify | Step 4 reports each constitution's size (055's task) |
| `framework/runtime-tools.txt` | Modify | Register `prune-project` |
| `runtime/src/primitives/check_artifact_size.rs` | Modify | Project subject set and staged mode |
| `runtime/src/primitives/prune_project.rs` | Create | Segment, search, apply |
| `runtime/src/primitives/resolve_constitutions.rs` | Modify | Measuring wrapper |
| `runtime/src/schema/primitives.rs` | Modify | Args and result shapes |
| `runtime/src/interpreter/mod.rs` | Modify | Analyze seed; `prune-project` dispatch arm |
| `runtime/src/main.rs` | Modify | `prune-project` command; gated exit for staged mode |
| `runtime/src/mcp/server.rs` | Modify | `prune-project` tool |
| `runtime/src/schema/registry.rs` | Modify | `prune-project` in `PRIMITIVE_REGISTRY` |
| `framework/bootstrap/configure/claude.md` | Regenerate | `prune-project` permission, via `scripts/gen-configure-mcp.sh` |
| `scripts/audit/adopter-shell-behavior.sh` | Modify | Family 22 hook cases |
| `scripts/gen-help-tables.sh` | Modify | `/prune --project` help entry |
| `docs/configuration.md` | Modify | `[artifacts]` entry (AC16) |
| `AGENTS.md` | Modify | Header pointer (this repository) |
| `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md` | Modify | Project half of the result |
| `specs/041-task-pruning/data-model.md` | Modify | Entry grammar; `prune-project` schema |
| `specs/055-shared-constitution/data-model.md` | Modify | Measured `ConstitutionRecord` |

## Data Model

This spec adds no `data-model.md`: each shape belongs to the primitive's owner. 063's `data-model.md` gains the project half of `CheckArtifactSizeResult`, 041's gains the entry grammar and `prune-project`'s schema, and 055's gains the measured `ConstitutionRecord`, each in the task its scenario appends.

## Trade-offs

- **Measuring project files in `/clarify` and `/plan`** was rejected. The spec places the check in the hook, `/analyze` and `/target`; `/clarify` reads none of those files, and `/plan` reads `specs/system.md` and its parts, and `specs/events.md` and `specs/errors.md` when the feature touches events or error codes, for their content (`framework/reference/plan.md`, its cross-spec context checklist), calling `check-artifact-size` there only to list those parts, never to report a size.
- **A separate, unbackticked `/analyze` step for project files** was rejected. The exec path would never run it, while seeding keeps one call and one decision match.
- **Replacing `scripts/lint-governing-size.sh`** with the staged mode was rejected. It holds the constitution, which is no project file, to a hard ceiling, and 072 owns it.
- **Measuring shared constitutions in `check-artifact-size`** was rejected. They live outside the project and its index, and `/target` already resolves them through `resolve-constitutions`.
- **Limitations.** `/prune --project`'s limits (host-judged homes, a literal search) are 041's, in its scenario and `data-model.md`.

## Open Questions Resolved

- **Does `/prune --project` write into source?** Yes. AC6 requires each confirmed entry to land in its row's home, and one row's home is a comment or test at the site, so it writes to every home in the table, each only after confirmation. The spec names this beside reading source as the two widenings of `/prune`'s scope (owner, 2026-10-29).

## Cross-spec impact

| Spec | Owes | Discharged by |
| --- | --- | --- |
| `063-oversized-artifacts-warn-with-a-fix` | Project subject set, staged mode, `/analyze` advisory | Its scenario back-linking this spec, and its task |
| `041-task-pruning` | `/prune --project`, `prune-project`, step 9 routing | Its scenario back-linking this spec, and its task |
| `055-shared-constitution` | `/target`'s size report | Its scenario back-linking this spec, and its task |
| `050-constitution` | AC1 and AC13 text with an offsetting cut; its succinctness scenario's sweep rule | Its scenario back-linking this spec, and its task |

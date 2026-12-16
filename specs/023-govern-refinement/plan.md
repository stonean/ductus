# 023 — `ductus` Refinement Plan

Implements [023 — `ductus` Refinement](spec.md).

## Overview

The work splits into two phases: (A) extend the `ductus` runtime with two new primitives via a follow-on scenario on spec [022](../022-deterministic-runtime/spec.md), then (B) consolidate the slash command surface in `ductus` and sweep the dependent prose. Phase A must ship before phase B because `framework/commands/amend.md` (rewritten in phase B) invokes the new primitives on its scenario branch.

Within phase B, the four scope-of-change items from the spec land in this order: `/configure` MCP allow-list (independent), lightweight track removal (constitution and command sweep), `/capture` merge into `/specify`, `/amend` rewrite. The prose sweep (`README`, help tables, brownfield-process body) runs last because it depends on the final verb set.

## Technical Decisions

### Phase sequencing — invariant first, runtime primitives second, command consolidation third

Phase A has six tasks in this order:

1. **Add the MCP allow-list generator** (`scripts/gen-configure-mcp.sh`) and wire it into pre-commit. This establishes the invariant: every tool listed in `framework/runtime-tools.txt` is allowed by `claude.md`. The generator is empty-load at this point — no new tools have been added yet — so it simply emits the current canonical set into the managed blocks.
2. Open the spec 022 follow-on scenario via `/elaborate` (today's verb, before consolidation lands). Spec 022 reopens `done → in-progress`.
3. Implement `create-scenario` primitive in `ductus`.
4. Implement `append-task` primitive in `ductus`.
5. Append the bare names `create-scenario` and `append-task` to `framework/runtime-tools.txt`. The pre-commit hook runs `gen-configure-mcp.sh` in the same commit, propagating the entries into `claude.md` automatically. Tag the `ductus` release with the new binary; the framework files (including the updated configure sources) ship through the same ductus commit.
6. Close the spec 022 scenario; spec 022 returns to `done`.

Only after Phase A completes does Phase B begin — the `framework/commands/amend.md` rewrite calls primitives that exist in `ductus` and are already allowed by the configure file.

Rationale: deferring the primitive landing to mid-023 would force the `amend.md` rewrite to ship in lockstep with `ductus` primitives in the same PR, blurring the per-spec scope and making rollback noisy. Two clean releases (the runtime binary first, the framework second) keep each landing independently revertible. The generator-before-primitive ordering inside Phase A means the `runtime-tools.txt` → configure invariant holds at every commit on `main` — no transient window where the canonical allow set lags the published tool list.

Both primitives write only inside the feature directory their caller names (`BE-INPUT-004`): `validate_feature_path` refuses a feature path that traverses or links out of the project before either opens a file, and `create-scenario`'s slug must match `^[a-z0-9]+(?:-[a-z0-9]+)*$` (`validate_slug`, `runtime/src/primitives/mod.rs`), so `scenarios/{slug}.md` cannot name another directory.

The tool contracts this spec adds or changes — `create-scenario`, `append-task`, and `merge-permissions`' `revoke` argument, `allow-revoked` result and `ConflictingRevoke` refusal (AC37) — take their schemas from the typed structs in `runtime/src/schema/primitives.rs`, from which `schemars` derives each MCP tool schema (`BE-SCHEMA-002`; the *Project layout* section of `specs/022-deterministic-runtime/plan.md`). Each is additive under `BE-COMPAT-001` — two new tools, an optional request field, a new response field, and a refusal only that field can reach — so the release that carries them is a minor bump, as 022's `ask-consolidation` scenario reasons for the two tools. Their lists are bounded by what they describe, as the *MCP surface* section of `specs/022-deterministic-runtime/plan.md` states every tool result is (`BE-PAYLOAD-001`): `revoked` holds distinct entries of the `revoke` list, under `canonical` the closed retired set the runtime holds (`RETIRED_ALLOW`), and `ConflictingRevoke` names a subset of the entries the caller passed. `create-scenario` refuses a slug already taken exclusively, not by a check and then a write: it persists its tempfile with no-clobber (`write_new_atomic`), as 022's `ask-consolidation` scenario states (`BE-RACE-003`). `append-task` reads `tasks.md`, numbers the new task and renames the whole file over it under one advisory lock (`lock_append_task`, `runtime/src/session.rs`), refusing when another writer replaced the file since the read, so concurrent calls each land their task and the other writer's change is kept (`BE-TXN-002`; 022's task 35, `c91f348c`).

### MCP allow-list generator — `scripts/gen-configure-mcp.sh`

New generator following the same pattern as `gen-help-tables.sh`. Reads `framework/runtime-tools.txt`, emits permission entries into a managed block in `framework/bootstrap/configure/claude.md`. Marker shape: `<!-- generated:mcp-allow:start -->` / `<!-- generated:mcp-allow:end -->`.

Format mapping baked into the generator:

- **Claude**: `scripts/gen-configure-mcp.sh` turns each bare `<verb>-<noun>` name in `framework/runtime-tools.txt` into the permission entry `mcp__ductus__<verb>-<noun>`.

Wired into `.githooks/pre-commit` alongside the existing generators so any change to `runtime-tools.txt` flows through to the permission file on the next commit. `runtime/tests/mcp.rs` holds `runtime-tools.txt` set-equal to the tools the server serves; the new generator adds the leg from `runtime-tools.txt` to the configure source.

Critically, the generator lands **before** the two new primitives are appended to `runtime-tools.txt` (Phase A task 1 vs. task 5 ordering). This guarantees the configure file is updated in the same commit that adds the tool names — the invariant "every tool in `runtime-tools.txt` is allowed by the canonical configure set" holds at every commit on `main`.

### Lightweight track sweep strategy

One pass over every command source under `framework/commands/`. The sweep replaces three patterns: "Check for `spec.md` first, then `spec-and-plan.md`" → "Use `spec.md`."; "If the spec file is `spec-and-plan.md` (lightweight track), [branch]" → delete the branch; any prose referencing the lightweight track concept → delete or rewrite without the concept.

Constitution edit deletes §lightweight-track wholesale, removes the `spec-and-plan.md` row from the frontmatter schema table (§text-first-artifacts), and drops references in §spec-phase. §brownfield-process step 1 rewrites to point at `/specify` with sparse-AC guidance per the resolved question.

Rationale: the spec drops the track entirely (its section 1), so no reference to it may survive, and §drift-prevention's *no dead references* rule puts every reference in the same change; one pass over the command sources and the constitution together does both.

### Constitution slash-command sweep

Separate from the lightweight-track sweep, the constitution carries eight references to deleted verbs (`/capture`, `/elaborate`) outside the lightweight-track section. Each is rewritten to the post-consolidation verb in the same edit pass:

| Section | Current text | Rewrite |
| --- | --- | --- |
| §spec-lifecycle | `/elaborate` adds a scenario | `/amend` adds a scenario |
| §spec-lifecycle (The three cycles — Brownfield) | `/capture` (sketch spec) → … → `/elaborate` to add a scenario | `/specify` (sketch spec) → … → `/amend` to add a scenario |
| §spec-lifecycle (The three cycles — Reopen) | `/elaborate` adds a scenario | `/amend` adds a scenario |
| §scenario-promotion | `/specify` (for new behavior) or `/capture` (for another existing feature) | `/specify` (covers both) |
| §brownfield-process intro | The `/capture` command initializes a skeleton spec | The `/specify` command initializes a skeleton spec; sparse acceptance criteria are valid for brownfield use |
| §brownfield-process Capture phase | `/capture` drafts a skeleton spec | `/specify` drafts a skeleton spec |
| §brownfield-process Inbox integration | directs the user to run `/capture` … `/capture` creates specs | directs the user to run `/specify` … `/specify` creates specs |
| §runtime-boundary (principle 2 example list) | `/capture` sketching | `/specify` sketching |

Rationale: the spec's sections 2 and 3 delete `capture.md` and `elaborate.md` rather than alias them, so each surviving mention of either verb would be a dead reference (§drift-prevention).

The §brownfield-process anchor name is preserved (no cascading anchor reference updates) per the resolved question on brownfield messaging.

`framework/templates/spec/spec-and-plan.md` is deleted. The pre-commit generator catches references that survive the sweep (`scripts/lint-tool-coverage.sh` does not currently check for the literal string `spec-and-plan.md`, but a one-shot `grep` invocation in the validation pass covers it — extending `lint-tool-coverage.sh` is out of scope for this spec).

### `/capture` deletion strategy

`framework/commands/capture.md` is deleted. The Claude-commands generator (`scripts/gen-claude-commands.sh`'s "Prune any .md files in DEST" loop) already prunes obsolete `.claude/commands/ductus/*.md` files; deletion of the source flows through automatically on the next pre-commit. No manual `.claude/commands/ductus/capture.md` removal needed.

`/specify` absorbs the brownfield use case by accepting sparse acceptance criteria as valid. The spec template, `framework/templates/spec/spec.md`, already documents "At least one concrete, testable criterion is required before `/{project}:clarify` will advance the spec" — that gate stays. A brownfield-adopter who runs `/specify` with no AC lands at `draft` and can advance later as real work fills the section.

### `/amend` rewrite — classifier + scenario branch

Three additions to `framework/commands/amend.md`. Rationale: `/amend` and `/elaborate` were one action under two verbs (the spec's Motivation), so one entry point classifies the input and routes it; the classifier is prose rather than an LLM extension point because a classification this small does not justify a new request/response schema (the spec's Resolved Questions, *Classification mechanism in `/amend`*); and `flip` keeps the operator the judge of the route.

1. **Classifier prose** — a paragraph in the Instructions section names the heuristic signals (question signals, scenario signals, status tiebreaker, and the criterion signals spec 000 later added) and instructs the host to apply them at the refinement step. No new LLM extension point; the host (LLM walking prose) executes the heuristic directly.
2. **Scenario branch** — invoked when the classifier (or user override) selects scenario. Adopts the decision tree from `framework/commands/elaborate.md`, which this spec deleted (does a spec exist? is the spec ambiguous? is the behavior situational?). Calls `create-scenario` to write `scenarios/{slug}.md` and `append-task` to extend `tasks.md`. On a `done` spec, `framework/commands/amend.md` reads `check-owed-work` and, on `owes: true`, calls `set-status` to reopen `done → in-progress`. Calls `write-session` to point the session target at the new scenario.
3. **`flip` override** — the existing user-approves-the-refined-form gate displays "Recording as [question|scenario] — preview drafted at [...]". When the user enters `flip` (case-insensitive), the refinement loop redrafts the input under another route, named when more than one remains, and re-presents.

`framework/commands/elaborate.md` is deleted after the rewrite passes the parseability check.

### `/validate` → `/analyze` rename

Pure rename with no behavior change. The command's frontmatter `parity:` block stays unchanged under the new filename — the runtime parser is name-agnostic and primitive names (`validate-frontmatter`, etc.) are not touched. Rationale: §4's: the command audits artifacts against each other, the role GitHub Spec Kit gives `/analyze`, so the rename closes a naming divergence, and nothing else about the command changes. Three categories of work:

1. **File rename** — `git mv framework/commands/validate.md framework/commands/analyze.md`. Update the H1 from "# Validate" to "# Analyze".
2. **Reference sweep** — replace `/{project}:validate`, `/ductus:validate`, and `validate.md` with their `analyze` counterparts in every file that named them: `framework/commands/help.md`, `framework/commands/review.md`, `framework/constitution.md`, `framework/commands/analyze.md` (the renamed `validate.md` itself), `framework/bootstrap/ductus.md`, `framework/templates/spec/spec.md`, `scripts/gen-help-tables.sh`, `scripts/lint-frontmatter.sh`, `README.md`. The Claude-commands generator picks up the rename on its next run and prunes the old `.claude/commands/ductus/validate.md`.
3. **Done specs** — done specs under `specs/NNN-*/` are live artifacts, swept with everything else (the `living-specs` follow-on scenario), so their `/ductus:validate` references were replaced with the rest. `specs/README.md` carries no "Past Renames" note (AC23), and rename history lives in git log.

The rename lands in Phase B between the `/elaborate` deletion (`1efc0fd90`) and the help-tables generator update (`scripts/gen-help-tables.sh`, in the rename's own commit `670a3181a`). The help-tables generator must be updated in the same commit as the rename or pre-commit hooks will fail (the script tries to read `validate.md` which no longer exists).

### Description tightening for `/analyze` and `/review`

The rename ships alongside a description tightening on both commands so `/help` and any consumer that surfaces command descriptions makes the artifact-vs-code distinction obvious. Both descriptions adopt the parallel "Audit X — [enumeration]. [Behavior]." shape:

- `/analyze`: `Audit artifacts against each other — spec, plan, tasks, scenarios, frontmatter, dependencies, rule IDs.`, the phrase AC24 pins; the rest of the description is `framework/commands/analyze.md`'s to word.
- `/review`: `Audit code against rules — security, reuse, quality, efficiency, simplicity. Writes review.md; blocks done on MUST violations.`

`scripts/gen-help-tables.sh` reads `description:` frontmatter directly (see the `read_description` function) so the help.md tables update automatically on the next generator run. No script changes needed beyond what the rename already requires.

### Help-tables generator update

`scripts/gen-help-tables.sh` currently builds five tables. The `elaborate_table` lists `/amend` and `/elaborate`; the `brownfield_table` lists `/capture`, `/log`, `/groom`. Changes:

- Rename marker `commands-elaborate` → `commands-refine` in the generator and in `framework/commands/help.md`.
- Drop the `/elaborate` row from the refine table, which keeps `/amend` and the rows `scripts/gen-help-tables.sh` lists (the spec's Help category collapse question).
- Drop the `/capture` row from the brownfield table.
- Rename the surrounding heading in `help.md` from "Elaborate (add precision)" to "Refine".

Rationale: §2 and §3 delete `capture.md` and `elaborate.md` rather than alias them, and the generator reads each row's description from its command file (`read_description`), so a row left for either would fail the pre-commit generator, as the rename above notes for `validate.md`; the table that held `/elaborate` is renamed for `/amend`, the verb that remains.

The script's existing splice logic handles marker renames without code changes — the markers are data, not hardcoded structure. The five table-build invocations in the script update inline.

### Adopter migration

The `spec-and-plan.md` rename is not a pipeline step and no primitive does it: the `/ductus` migration registry offered it until its sunset, and its recipe is under Archived migrations in the repository `CHANGELOG.md`.

The changelog entry accompanying the paired runtime and framework release documents the rename for adopters who upgrade without re-running `/ductus`.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `specs/022-deterministic-runtime/scenarios/ask-consolidation.md` | Create | Cross-spec impact deliverable: introduce `create-scenario` and `append-task` primitives. |
| `specs/022-deterministic-runtime/spec.md` | Modify | Status flip `done → in-progress` then `→ done` via the reopen cycle. |
| `runtime/src/primitives/create_scenario.rs` | Create | New ductus primitive — writes `scenarios/{slug}.md` atomically. |
| `runtime/src/primitives/append_task.rs` | Create | New ductus primitive — appends a numbered task block to `tasks.md` atomically. |
| `runtime/src/primitives/mod.rs` | Modify | Register the two new primitives. |
| `runtime/src/mcp/` | Modify | Register the `create-scenario` and `append-task` MCP tools. |
| `runtime/Cargo.toml` | Modify | Version bump. |
| `runtime/CHANGELOG.md` | Modify | Note the two new primitives. |
| `runtime/tests/` | Create/Modify | Fixture tests for both primitives. |
| `framework/runtime-tools.txt` | Modify | Add the bare names `create-scenario` and `append-task`. |
| `framework/templates/spec/spec-and-plan.md` | Delete | Lightweight track template no longer used. |
| `framework/constitution.md` | Modify | Delete §lightweight-track; prune `spec-and-plan.md` references; rewrite §brownfield-process step 1; sweep eight deleted-verb references (§spec-lifecycle, its three-cycles subsection, §scenario-promotion, §brownfield-process intro/Capture/Inbox, §runtime-boundary). |
| `framework/commands/specify.md` | Modify | Drop qualifying questions and `spec-and-plan.md` branch; always use `spec.md`. |
| `framework/commands/amend.md` | Modify | Add classifier heuristic, scenario branch, both back-edges, `flip` override. |
| `framework/commands/capture.md` | Delete | Consolidated into `/specify`. |
| `framework/commands/elaborate.md` | Delete | Consolidated into `/amend`. |
| `framework/commands/clarify.md` | Modify | Drop `spec-and-plan.md` fallback; rewrite "Spec File Detection" section. |
| `framework/commands/plan.md` | Modify | Drop `spec-and-plan.md` fallback and "skip plan creation" branch. |
| `framework/commands/implement.md` | Modify | Drop `spec-and-plan.md` references in setup, scope boundaries, gate. |
| `framework/commands/review.md` | Modify | Drop `spec-and-plan.md` reference in Inputs section. |
| `framework/commands/validate.md` → `framework/commands/analyze.md` | Rename + Modify | Rename for spec-driven-development standard alignment; update H1 to "# Analyze"; drop `spec-and-plan.md` references; tighten frontmatter schema text. |
| `scripts/lint-frontmatter.sh` | Modify | Update any direct `validate.md` reference to `analyze.md`. |
| `framework/commands/target.md` | Modify | Drop fallback; update Status → next action table (`done` → `/amend`). |
| `framework/commands/status.md` | Modify | Drop fallback; update Status → next action table (`done` → `/amend`). |
| `framework/commands/help.md` | Modify | Rename "Elaborate" heading to "Refine"; update marker names. |
| `framework/commands/groom.md` | Modify | Update references that point at `/elaborate` to point at `/amend`. |
| `framework/bootstrap/configure/claude.md` | Modify | Add managed block holding the MCP allow-list entries. |
| `scripts/gen-help-tables.sh` | Modify | Rename `commands-elaborate` marker → `commands-refine`; drop `/elaborate` and `/capture` rows. |
| `scripts/gen-configure-mcp.sh` | Create | New generator: emits MCP allow-list into the configure source from `runtime-tools.txt`. |
| `.githooks/pre-commit` | Modify | Wire `gen-configure-mcp.sh` into the hook. |
| `README.md` | Modify | Remove `/capture`, `/elaborate`, and lightweight-track references; update Slash Commands tables; drop `spec-and-plan.md` from templates table. |
| `AGENTS.md` | Modify | Drop `spec-and-plan` from the framework templates list. |
| `specs/README.md` | Modify | Remove the "Lightweight track detection" bullet from §Design Decisions (active-design statement being undone); add a "Past Renames" note recording `/validate → /analyze`, which the `living-specs` scenario later deleted (AC23). |
| `framework/templates/project/agents.md` | Modify | Drop `spec-and-plan` from the templates list and remove the `spec-and-plan.md` row from the templates description. |
| `framework/templates/project/project-readme.md` | Modify | Drop `spec-and-plan` from the templates list; the template was later removed, by 003's `98be4f190`. |
| `framework/bootstrap/ductus.md` | Modify | Add migration check for `spec-and-plan.md` files, since archived by 027's review (`c061c1f0e`); sweep all `spec-and-plan` and deleted-verb references, including manifest entries for `capture.md`, `elaborate.md`, and `spec-and-plan.md`. |
| `specs/023-govern-refinement/tasks.md` | Create | Task breakdown. |

## Trade-offs

### Considered and rejected

- **Ship the runtime and framework changes in one combined release.** Rejected — couples two scopes that benefit from independent revert. The dependency points one way (the framework needs the new runtime primitives) so the staged release model adds no extra risk and isolates rollback.
- **Extend `lint-tool-coverage.sh` to grep for `spec-and-plan.md` as a sanity check.** Rejected for this spec — out of scope, and the validation pass's one-shot grep covers the same need without expanding the lint surface. If the literal string sneaks back in a future change, that's a job for an `/audit` command (deferred per the inbox). **Settled 2026-09-14, and not the way this expected.** `/{project}:audit` shipped with spec 026, and `scripts/audit/introducing-drift.sh` is exactly the sanity check described — its `RENAMED_TOKENS` catalog carries `/capture`, `/elaborate`, `/validate` and `/ductus:validate` from this spec. `spec-and-plan.md` is deliberately **not** in it, and the reason is stronger than the out-of-scope one above: it is a retired *filename* the project still reads under the old name, so a token catalog would fire on every load-bearing occurrence — the pre-commit hooks' `(spec|spec-and-plan)\.md` alternation, `scripts/lint-frontmatter.sh`, `is_spec_path`, and the `spec-and-plan-sunset` migration entry that records the rename. Sweeping it by token is the wrong instrument; the read-side fallback this spec ripped is what AC10 verifies instead.
- **Embed the MCP allow-list inline in `configure/claude.md` (no generator).** Rejected — a hand-synced copy is exactly the drift pattern `gen-*.sh` scripts exist to prevent. The generator is ~50 lines and pays itself back the first time the runtime tool list changes.
- **Detect runtime presence in `/configure` and gate the MCP entries on it.** Rejected (also recorded as a Resolved Question on the spec) — adds complexity for no benefit; allow entries for unregistered tools are no-ops.
- **Migrate adopter `spec-and-plan.md` files automatically during `/ductus` bootstrap without prompting.** Rejected — silent file renames on adopter projects violate the user-confirms-irreversible-actions principle. The prompt is one line; the user keeps the override.
- **Rename §brownfield-process anchor to something verb-neutral.** Rejected (Resolved Question) — anchor renames cascade through every command's Scope Boundaries citation; the term "brownfield" still describes the situation.

### Known limitations

- The migration check in `/ductus` bootstrap relies on shell `find` and host-level file operations, not a new primitive. This is acceptable because the migration is a one-time event per adopter; adding a `migrate-spec-and-plan` primitive would carry maintenance cost long after the migration is done across the adopter base.
- The `flip` keyword in `/amend`'s refinement-approval gate may conflict with a legitimate question or scenario whose text starts with the literal word "flip". Mitigation: the gate matches `flip` only as a standalone command at the prompt — text that includes "flip" mid-sentence as part of a refined question or scenario is recognized as user-provided content via the existing approve/refine selector, not as the override keyword.

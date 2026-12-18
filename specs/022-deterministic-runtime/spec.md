---
status: done
dependencies: [021-runtime-boundary]
cross-spec-impact: [012-multi-agent-govern, 015-tarball-fetch, 021-runtime-boundary, 029-bootstrap-runtime-autowire, 030-cross-service-references, 048-govern-acquired-runtime, 055-shared-constitution, 061-updates-track-the-latest-release-tag]
next-criterion: 33
---

# 022 — Deterministic Runtime

The runtime is the deterministic execution layer for ductus. It interprets slash command procedures, runs the mechanical work each command requires, and invokes the LLM only at named extension points where semantic judgment is genuinely required. Slash command markdown files remain the source of truth for a procedure and stay LLM-readable; the binary is the source of a primitive's rules.

Spec [021-runtime-boundary](../021-runtime-boundary/spec.md) made the runtime constitutionally admissible under [§runtime-boundary](../../framework/constitution.md#runtime-boundary). This spec defines what the runtime actually is.

> **Where the audit records live, and where findings go.** Since [057 — Analyze artifact and record relocation](../057-analyze-artifact-and-record-relocation/spec.md),
> `/{project}:review`'s record is `review.md`'s own frontmatter and
> `/{project}:analyze`'s is `analysis.md`'s; `spec.md` carries neither, and a
> residual block there is a Blocking validation finding. Since
> [058 — Findings route at discovery](../058-findings-route-at-discovery/spec.md), no run writes to the inbox: each finding is fixed,
> routed or discarded in the run that found it, and both records carry a
> `dispositions:` map and a `decisions:` list. The primitives that write and read
> both records are specified in `066-audit-records-and-the-completion-gate`, and
> the analyze and audit checks in [067 — Analyze and Audit Checks](../067-analyze-and-audit-checks/spec.md), which changed the exec tally in `runtime/src/interpreter/analyze_tally.rs` this spec's runtime core owns.
>
> **Signpost:** [079](../079-review-and-analysis-work-converges/spec.md) changed surfaces this spec owns. Each primitive has one compiled description, in `runtime/src/schema/descriptions.rs`, that produces its MCP description and `--help`; `diff-cross-spec` starts at the last reopen and lists only the spec's own commits; and the binary is the source of a primitive's rules, and a command stops without the server.
>
> **Signpost:** [080](../080-deterministic-runtime-efficiency/spec.md) changed surfaces this spec owns. `render-status` returns the pipeline view `/{project}:status` emits, rendered from the read `dashboard` makes, and `dashboard` no longer carries the view. `ductus hook status` answers a typed `/{project}:status` in Claude Code with no model turn, and `ductus hook help` a typed `/{project}:help` with the guide `render-help` returns, each through a `UserPromptExpansion` hook entry that `merge-status-hook` installs. `merge-permissions` takes `canonical`, under which it merges Claude's canonical allow, deny and retired sets, which the runtime now holds, and ensures configure's `additionalDirectories`. The tools `/{project}:target`'s steps name carry `_meta["anthropic/alwaysLoad"]`, and `apply-manifest` takes a per-entry `tool-search-line`, which gives a Claude Code command copy a line loading the tools its steps name, and those its file or a section it cites invokes, in one search. `discover-rule-files` takes `rules`, `verification`, `all` and `extra-files`, under which it lists each selected rule file's rules as `rule_sections` parses them. Each primitive whose result grows with the corpus moves its lists to a file past `[artifacts] read-size-bytes`, keeping their counts inline.
>
> **Signpost:** [041](../041-task-pruning/spec.md) changed the task-heading grammar this spec's parser owns. `split_numbered_heading`, the one home of that grammar, reads digits and at most one lowercase letter before the dot (`11`, `11a`), and a `TaskNumber` holds them. `read-tasks`, `prune-tasks`, `mark-task` and `append-task` read a suffixed task through it, `check-artifacts` reads one whole when it reports a number two tasks share (spec 084), and `append-task`'s `task-number` result is a string.
>
> **Signpost:** [082](../082-rule-assessments-converge-across-runs/spec.md) changed surfaces this spec owns. `assessSpecQuality`'s response carries an optional `addressed-by`, the walker skips a rule whose stored verdict is current, and `discover-rule-files` takes `feature`, under which, with `all` and `rules`, it returns a `verdicts` block.
>
> **Signpost:** [025](../025-rule-opt-out/spec.md) changed surfaces this spec owns (AC10). `discover-rule-files` under `all` validates the `[[review.disabled-rule-files]]` entries, halting on a malformed one, names each file they stand down under `disabled`, keeps it in `selected`, and lists none of its rules in `verdicts`; the exec analyze walk asks about none of its rules and names the file in its stream. Since AC11 `discover-rule-files`, in either mode, also validates each `[[review.disabled-rules]]` entry, halting on a malformed one, emits a notice for each, and names the disabled rules under `disabled-rules`; the config-key registry holds the key; the exec walk asks about no disabled rule, and its `assessSpecQuality` and `performReview` requests carry `disabled-rules` (AC12), the latter also `compute-review-scope`'s `re-enabled` block, which owes a review for a rule or rule file judged again (AC23); and the dashboard's `config` carries `disabled-rules` (AC18).
>
> **Signpost:** [073 — Decided rule departures are recorded](../073-decided-rule-departures-are-recorded/spec.md) added a third rule verdict, `waived`, for a rule the spec departs from: the exec walker records it for any fired answer on such a rule, and the `assessSpecQuality` section of the data model states the answer.
>
> **Signpost:** [020](../020-code-review/spec.md) changed a surface this spec owns. `discover-rule-files` leaves out of a review's selection each rule file whose header names `/{project}:analyze` and not `/{project}:review`, with a notice naming it as judged by analysis alone (020's AC17); scenario `review-runtime-acceleration` states the step.
>
> **Signpost:** [067](../067-analyze-and-audit-checks/spec.md) changed the walker this spec's runtime core owns. An exec `/{project}:analyze` step 4 dispatches `resolve-anchor` on the spec's `spec.md` and each scenario under it in one call, merged before the result is bounded, so the walk judges a scenario's `§` references as the interactive run does (067's AC8).
>
> **Signpost:** [020](../020-code-review/spec.md) changed a surface this spec owns. A finding carries a `site`, and `process-waivers` and `write-review` anchor a waiver, and a violation's deferral, at a rule, file and site with `covers`, the findings it covers: a finding at another site, more findings than it covers, or an anchor recorded before sites each count (020's AC19); scenario `review-runtime-acceleration` states the step.
>
> **Signpost:** [084 — Reopen for owed code, review every code change](../084-reopen-for-owed-code-review-every-code-change/spec.md) changed surfaces this spec owns. `dashboard` carries an `unreviewed-code` block, `check-unreviewed-code`'s counts at `HEAD`, which `/{project}:status` renders on every run, and the runtime reads `[review] unreviewed-push`, `"block"` or `"warn"` and `block` when absent, which `check-unreviewed-code` follows.
>
> **Signpost:** [081](../081-reviews-and-checks-follow-what-changed/spec.md) changed surfaces this spec owns. The configuration-key registry's `[review]` section gains the `exempt-paths` table, and [083](../083-commit-attribution/spec.md) its `commit-tag` key, and the runtime's errors `InvalidExemptPath`; `compute-review-scope` and `check-unreviewed-code` judge what is code by each commit's own tree's configuration (`runtime/src/primitives/code_rule.rs`).
>
> **Signpost:** [087](../087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md) changed surfaces this spec owns. An exec `/{project}:analyze` counts each of `check-artifact-size`'s `part-findings` as advisory, and `check-corpus-links`' `link_targets`, `link_file_part`, `link_base` and `lexical_join` are `pub(crate)`, shared with `project_parts`, as are `checked_lines` and `link_target_ranges`, through which `prune-project`'s move rewrites a moved file's links. The compare-and-set guard gains `commit_if_unchanged`, which compares every file a change spans under one hold of its lock before writing any, for that move; the plan's *Compare before persist* states its hold.
>
> **Signpost:** [018](../018-adopter-owned-pre-commit/spec.md) changed a surface this spec owns. `ProjectRepository::staged_index` returns the index the pending commit records, the file `GIT_INDEX_FILE` names when it lies in the repository's own git directory, resolved from the work tree's root, else the repository's index, and every reader of what a commit stages reads it: `derive-dependencies --staged`, `derive-references --staged` and `check-artifact-size --staged` (018's AC15).

## Motivation

A `/ductus:analyze` invocation against a single feature takes 2–4 minutes of LLM wall-clock time today. `/ductus:implement`'s per-task gate cycle is the same order of magnitude. Most of that time is spent on work with no semantic content: parsing frontmatter, walking checkbox lists, verifying acceptance criteria one by one, running stuck-detection by reading git log output, deriving the runtime write boundary, checking generator drift via prose instructions that invoke bash scripts. The LLM is doing mechanical orchestration in slow tokens-per-second instead of fast bytes-per-second. These are the estimates this spec was written on, before the runtime existed; none was measured.

The deterministic share per command, as each command stood when this spec was written, is large:

- `/ductus:target`, `/ductus:status` — 100% deterministic: neither `framework/commands/target.md` nor `framework/commands/status.md` carries an `llm:` extension-point marker.
- `/ductus:analyze` — 11 of 13 check sections are mechanical, an estimate counted by hand when this was written; only per-rule Verification reads require semantic judgment.
- `/ductus:implement` — every gate, every checkbox update, every boundary derivation, every status transition is deterministic, since `llm:writeCode` is `framework/commands/implement.md`'s only extension-point marker. The LLM's actual contribution is *writing the code for each task* — that work justifies its cost, but the deterministic scaffold around it is pure overhead.
- `/ductus:plan`, `/ductus:specify` — file creation, status advancement, template copying is deterministic. Filling in technical decisions and spec body is semantic.
- `/ductus:clarify`, `/ductus:review`, `/ductus:groom` — predominantly semantic, but each carries a deterministic scaffold (read spec, identify open questions, advance status when none remain) currently walked by the LLM.

Across a pipeline cycle, the wall-clock bulk is mechanical work the runtime can absorb (assumed, as the figures above are). The savings compound: faster per invocation, more invocations per session, lower token cost in aggregate, and — most importantly — interactive instead of "go get coffee while ductus runs."

The reliability story from earlier drafts is preserved as a secondary benefit: deterministic execution of deterministic procedures eliminates the probabilistic-miss class of failures that LLM-walked mechanical work occasionally produces (assumed; no failure rate was measured). But the headline is wall-clock and cost.

## Architecture

Three pieces, each independently testable.

### Parseable slash command procedures

Slash command markdown files in `framework/commands/*.md` are rewritten so the existing Instructions section IS the procedure — no separate Procedure block, no twin maintenance. The runtime parses the prose directly, using these conventions:

- **Numbered steps** (`1.`, `2.`, ...) are procedure steps. Sub-numbering (`1.1`, `1.2`) marks sub-steps.
- **Backtick-quoted primitive names** inside a step (e.g., `` `read-spec` ``, `` `mark-task` ``, `` `derive-boundary` ``) are primitive calls. [The primitive library](#the-primitive-library) below summarizes the primitives; the set is `PRIMITIVE_REGISTRY` in `runtime/src/schema/registry.rs`.
- **HTML-comment extension-point markers** (e.g., `<!-- llm:writeCode -->`, `<!-- llm:askClarifyQuestion -->`) mark the seams where the runtime invokes the LLM. The named identifier matches an entry in [LLM extension points](#llm-extension-points).

A reader walking the prose finds the conventions unobtrusive and the prose human-readable. The runtime reads the same prose and extracts structure. There is no second source of truth to drift from.

A **parseability check** runs in CI: every slash command's Instructions section must parse cleanly under these conventions, and a parse failure fails the build. It catches the only relevant kind of drift (a prose convention slipped) at PR time, as `scripts/lint-procedure-parseability.sh` in `.github/workflows/framework-checks.yml`.

### The interpreter

The interpreter is the runtime's procedure-execution engine, invoked by an agent host as a subprocess. Given a slash command name and arguments, it:

1. Parses the command's Instructions section under the structural conventions described above.
2. Walks the steps in order.
3. For each primitive step, calls the corresponding primitive operation in-process.
4. For each LLM extension point, emits a JSON request message to stdout, suspends, and resumes when the agent host writes a JSON response message to stdin.
5. Manages pipeline state — session file, status transitions, gate confirmations, checkbox updates — through primitives.
6. Returns when the procedure completes, halts at a gate, errors, or is cancelled.

The interpreter is stateful within a single subprocess run (in-memory only) and stateless across runs. Every invocation reads state from the markdown source of truth and the session file; nothing persists in the runtime between invocations.

### The primitive library

Primitives are the deterministic operations the interpreter offers procedures. Each primitive has a CLI subcommand (invokable standalone) and, but for `run-generator` (task 14), an MCP tool (callable by any agent host). The initial primitive set:

- `read-spec` — parse spec frontmatter and body sections.
- `read-tasks` — parse tasks.md into a structured task list with checkboxes.
- `mark-task` / `mark-criterion` — flip checkbox state in a markdown file.
- `set-status` — update spec frontmatter status field.
- `derive-boundary` — compute the runtime write boundary from git diff against the spec dir's first commit.
- `check-stuck` — count commits on tasks.md since status entered `in-progress` and surface cycles.
- `validate-frontmatter` — full frontmatter schema check.
- `resolve-anchor` — verify every `§<anchor>` reference resolves to a `<!-- §anchor -->` marker.
- `traverse-deps` — verify spec dependencies exist as directories and have compatible status.
- `check-rule-ids` — verify cited rule IDs exist in loaded rule files and aren't deprecated.
- `run-generator` — invoke a bash generator in `--dry-run` mode and report drift. A `ductus run-generator` subcommand the host runs, never an MCP tool: it runs any project file with `bash` (task 14, the owner's answer (b)). `ductus exec` still dispatches it, as it does every cli-only primitive, but the walker binds no `script` argument, so no command step backticks it (task 45).
- `lint-markdown` — wrap `npx markdownlint-cli2`.
- `gate-confirm` — surface a pipeline gate to the user through the agent host and await confirmation.

The audit-record and completion-gate primitives are specified in `066-audit-records-and-the-completion-gate`, and the analyze and audit checks — `validate-frontmatter`, `resolve-anchor`, `traverse-deps` and `check-rule-ids` among them — in `067-analyze-and-audit-checks`.

Each primitive is deterministic, independently testable, and runs as `ductus <name>` with or without the MCP server.

## Surfaces

The runtime binary exposes two interfaces to the pipeline. Agent hosts pick whichever they integrate with; both are first-class. A third surface, `ductus hook`, answers an agent host's hook rather than running the pipeline (spec 080).

### MCP server

Invoked as `ductus mcp`. Exposes every primitive in `PRIMITIVE_REGISTRY` (`runtime/src/schema/registry.rs`; [The primitive library](#the-primitive-library) summarizes them) but `run-generator` as an MCP tool (task 14). Any MCP-capable agent host (Claude Code, Pi, future hosts) connects without per-host integration code. The LLM walks the slash command prose as the orchestrator and calls MCP primitives for each operation that has one. Wall-clock improvement is moderate — each primitive call is assumed (not measured here) to take microseconds instead of LLM-cognitive-seconds — but the LLM's decide-which-primitive-and-read-the-result orchestration loop remains.

This surface satisfies §runtime-boundary principle 5 ("MCP is the seam"). It is the universal-compatibility face of the runtime.

### Subprocess interpreter

Invoked as `ductus exec <command> [args...]`. The agent host spawns the runtime as a subprocess and communicates via newline-delimited JSON over stdio:

- `{"type":"llm-request","extension-point":"<name>","request-id":"<id>","request":{...}}` — runtime suspends; awaits an LLM-driven response from the host.
- `{"type":"llm-response","request-id":"<id>","response":{...}}` — host returns the LLM's structured output, echoing the request's `request-id`; runtime resumes.
- `{"type":"gate-confirm","gate":"<name>","request-id":"<id>","prompt":"..."}` — runtime suspends; awaits user confirmation routed through the host.
- `{"type":"gate-response","request-id":"<id>","confirmed":<bool>}` — host returns the user's decision, echoing the gate's `request-id`.
- `{"type":"progress","message":"..."}` — informational, non-blocking.
- `{"type":"complete","result":{...}}` — procedure finished, or a stop ended it, its `result` carrying `halted` (the data model's **Stops** paragraph); runtime exits 0.
- `{"type":"error","code":"...","message":"..."}` — procedure halted; runtime exits non-zero.

Stderr is reserved for human-readable logs.

This surface drives the entire procedure end-to-end from the runtime, bypassing the LLM's orchestration loop. Wall-clock improvement is expected to be dramatic — minutes to seconds for `/ductus:analyze`, on the Motivation's figures, which are unmeasured here — because the LLM is invoked only at named extension points for genuine semantic work. Adopting this surface is opt-in per-host: each integrating host implements the JSON message protocol (an estimated few hundred lines of code, assumed rather than measured). No shipped host drives it yet: Claude Code and Pi reach the runtime through `ductus mcp` (`.mcp.json` runs it, and `.pi/extensions/ductus.ts` spawns it with `mcp`), and the protocol is documented in this spec's `data-model.md` for an integrator.

### Surface choice by adopter

- **Before the MCP server is registered**: the CLI. Since `048-govern-acquired-runtime` every bootstrapped project has the runtime, acquired into a ductus-owned store rather than found on `PATH`, so between acquisition and the restart that registers the server a host runs `ductus <name>`.
- **An MCP-only host**: uses the MCP surface. Fast primitives, LLM orchestrates. No host-side integration code.
- **A JSON-protocol-integrated host**: uses the subprocess interpreter surface for slash commands, and may also call primitives directly via MCP. No shipped host is one yet, Claude Code and Pi using the MCP surface (`.mcp.json`, `.pi/extensions/ductus.ts`).

## LLM extension points

An extension point is a named seam in a slash command's Instructions section where semantic work happens. Each extension point has:

- A unique identifier (e.g., `writeCode`, `writeSpecBody`, `askClarifyQuestion`) declared in an HTML-comment marker on the relevant step.
- A schema for the request payload prepared at the seam.
- A schema for the response payload validated at the seam.
- Surrounding prose in the Instructions section describing what should happen — this is what the LLM reads in the MCP-server case.

How extension points are invoked depends on the surface:

- **Subprocess interpreter**: the runtime emits a JSON `llm-request` message to stdout and suspends. The agent host calls the LLM with the structured request, validates the response against the schema, and writes a `llm-response` message to stdin. The runtime resumes.
- **MCP server**: the LLM is already the orchestrator and walks the surrounding prose itself. The HTML-comment marker is advisory — it tells the LLM "this step is the semantic part, do it yourself, don't try to find a primitive." Surrounding prose still names primitives that may be useful before or after the extension point.

The extension point inventory across the initial release and follow-on scenarios:

**Shipped in the initial release** (single-shot — one `llm-request` / `llm-response` round-trip):

- `assessSpecQuality` — `/ductus:analyze`'s per-rule Verification reads. Request: spec content, a rule's Verification phrase, and the rule files the run loaded. Response: pass/fail + finding text.
- `writeCode` — `/ductus:implement` walk-through-tasks step 4. Request: task description, plan-relevant files, write boundary. Response: list of file edits.
- `writeSpecBody` — `/ductus:specify` and `/ductus:plan` template-fill moments, and `/ductus:fold`'s body edit. Request: template + feature description + section name; a fold's carries the upstream spec and the section its routing chose in place of a template. Response: filled-in section content.

> **Signpost:** under `ductus exec`, `/ductus:analyze` asks `assessSpecQuality` about each loaded rule once, one request per rule, in the tier the rule's own Statement carries, and the host judges whether each rule's trigger fires. That walk, and the `rule-file-unreadable` reason it records beside `rule-assessments-not-checked`, is [060 — Exec analyze assesses each loaded rule](../060-exec-analyze-assesses-each-loaded-rule/spec.md)'s; this spec's data model states the request contract.

**Cache-breakpoint contract.** The `writeCode` request serializes its fields in this order: `constitution-excerpts`, `constitution-excerpts-unexaminable` (present only when the load could not examine something — see `data-model.md`), `plan-relevant-files`, `gitignore-unchecked` (present only when the `.gitignore` layer could not check a file the request sends), `write-boundary`, `task`, then `task-unexaminable` and `content-form`, each present only when set. The fields before `task` are the stable prefix that does not vary between tasks in the same `/ductus:implement` walk; `task` and the fields after it are the per-task suffix. Hosts that implement prompt caching SHOULD place a cache anchor immediately after `write-boundary` and before `task` so the prefix's token cost is paid once per walk rather than once per task. The contract is SHOULD, not MUST — hosts without prompt caching still produce correct results, just at higher token cost. Independent host integrations (Claude Code, Pi, third-party) converge on the same anchor position by following this contract.

**Added by follow-on scenarios on this spec** (the data model carries every extension point's schema, including later ones):

- `askClarifyQuestion` — `/ductus:clarify`'s open-question loop: multi-turn and user-mediated, the agent host showing the runtime-prepared question to the user and returning the answer.
- `performReview` — `/ductus:review`'s semantic passes.
- `routeInboxItem` — `/ductus:groom`'s routing decision.
- `verifyCriteria` — `/ductus:review`'s criteria step, its step 7.2, which judges each acceptance criterion against the code.
- `routeFold` — `/ductus:fold`'s body-edit-or-scenario decision.
- `registerService` — `/ductus:link`'s registration step: the host prompts for the fields the walk's arguments left unset, and the walk writes the answer through `register-service`, the primitive spec 030 adds for the registry write (scenario [link-registration-is-an-extension-point](scenarios/link-registration-is-an-extension-point.md)).

> **Signpost:** `routeFold`, and the branch-scoped feature-directory form the shared `parse_feature_dir` recognizes, came from [051 — Branch-scoped spec numbering](../051-branch-scoped-spec-numbering/spec.md).

## Without the MCP server

Outside the bootstrap's per-step fallback (029's `state-a-deterministic-path-forcing`), a host never performs a primitive's work by hand: since `048-govern-acquired-runtime` the runtime is required, and between acquiring it and the restart that registers its MCP server the host runs `ductus <name>` (§runtime-host-integration). The structural conventions (numbered steps, backtick-quoted primitive names, HTML-comment extension-point markers) stay unobtrusive to a human or LLM reader: primitives read as named operations to perform, and extension points as labelled markers. A primitive's rules are its compiled description (spec 079); the `gen-*.sh` generators `run-generator` invokes stay bash scripts. A command's reference keeps what a step does with the result, host judgment and policy, and the parseability check holds the conventions in place.

## Slash command rewiring

This spec rewrites slash command markdown files in `framework/commands/*.md` so each Instructions section follows the parseable conventions. The initial release covers six commands; the remaining three ship as scenarios on this spec.

### Initial release — six commands

The pipeline backbone:

1. `/ductus:status` — 100% deterministic; smallest surface; validates the architecture.
2. `/ductus:target` — 100% deterministic; exercises session-file write path and constitution loading.
3. `/ductus:analyze` — headline wall-clock win. Extension point: `assessSpecQuality` (per-rule Verification reads).
4. `/ductus:implement` — largest behavioral surface. Extension point: `writeCode` (per-task work).
5. `/ductus:plan` — template-driven plan generation. Extension point: `writeSpecBody` (shared with `/ductus:specify`).
6. `/ductus:specify` — new feature scaffolding. Extension point: `writeSpecBody`.

Three extension points are designed and shipped in the initial release: `assessSpecQuality`, `writeCode`, `writeSpecBody`. All are single-shot (one `llm-request` / `llm-response` round-trip per invocation) — no multi-turn user-mediated interaction.

### Follow-on scenarios

Each subsequent command lands as a scenario on this spec, in this order:

1. **Scenario: `/ductus:clarify`** — first follow-on. Introduces the `askClarifyQuestion` extension point, which is multi-turn and user-mediated (the agent host shows the question, awaits the user's response, returns it to the runtime). The trickier ABI ships after the single-shot pattern proves out in the initial release.
2. **Scenario: `/ductus:review`** — introduces `performReview`. The passes are LLM work, but the bookkeeping around them (`discover-rule-files`, `process-waivers`, `compute-review-scope`, `write-review`) is the runtime's.
3. **Scenario: `/ductus:groom`** — introduces `routeInboxItem`. Similar to review: runtime accelerates only the bookkeeping around the inbox walk; routing decisions are LLM-driven.

### Per-rewrite checklist

Each command's rewrite:

- Preserves the command's existing behavior — same primitives invoked, same gates, same order.
- Adopts strict numbered-step format with sub-numbering for sub-steps.
- Quotes every primitive call in backticks, using a name from `PRIMITIVE_REGISTRY` (`runtime/src/schema/registry.rs`; [The primitive library](#the-primitive-library) summarizes them).
- Marks every LLM seam with an HTML-comment extension-point marker, using a name from [LLM extension points](#llm-extension-points).
- Passes the parseability check after the edit.

## Install policy

The runtime is required, and `/ductus` acquires the pinned release into a ductus-owned store during adoption. No slash command detects a missing runtime and prints an install nag (AC17).

## CI integration

`.github/workflows/runtime.yml` builds the binary, runs its test suite and exercises every primitive against fixture inputs whenever runtime source paths change. The parseability check runs in `.github/workflows/framework-checks.yml` on every PR.

> **Signpost:** [048 — Ductus-Acquired Runtime](../048-govern-acquired-runtime/spec.md)'s AC26 has `runtime-release.yml` call `runtime.yml`, `framework-checks.yml` and `generators.yml` on the tagged commit, whatever paths the release changed, and its crates.io publish needs all three, so the push CI passes before a release publishes.

## Bash script relationships

Stable relationships post-rewrite:

- **The two frontmatter derivations are primitives, not scripts.** `dependencies:` and `references:` are derived by `derive-dependencies` and `derive-references`, which replaced `.ductus/scripts/gen-spec-deps.sh`, `gen-cross-service-refs.sh` and their shared `lib/specs-root.sh` (067's `adopter-generator-promotion`). "No LLM in the loop" never disqualified them: §runtime-boundary's eligibility criteria require **determinism**, and criterion 2(b) names "a bash script the framework invokes (pre-commit hooks, generators, CI)" as *currently mechanical*, which is the eligible case.
- **`run-generator`** invokes a *project-owned* generator from a procedure — in this repository, `/{project}:analyze` runs `scripts/gen-help-tables.sh` through it (`framework/commands/analyze.md`'s Scope Boundaries) — with `--dry-run` hardcoded so a host's call can never write; the host runs it through the CLI, since the walker binds no `script` (task 45).
- **`lint-frontmatter.sh`** — stays a CI lint beside the runtime's `validate-frontmatter` primitive, run by `.github/workflows/framework-checks.yml` and `scripts/audit/check-zero.sh`; no command invokes it (`grep -rn lint-frontmatter framework/commands/` finds none).
- **`lint-tool-coverage.sh`** — stays bash-only, with no runtime counterpart. It runs in `.github/workflows/framework-checks.yml` and in `scripts/audit/check-zero.sh`, where a runtime counterpart would buy nothing.

> **Signpost:** [049 — Rename govern to ductus](../049-rename-govern-to-ductus/spec.md)'s AC14 made `framework/bootstrap/govern.md` a stub naming the installer, no longer a byte-identical copy of `framework/bootstrap/ductus.md`.

## Acceptance Criteria

- [x] AC1: A single binary builds from this repo and exposes two surfaces: `ductus mcp` (MCP server) and `ductus exec <command> [args...]` (subprocess interpreter).
- [x] AC2: Every primitive in `PRIMITIVE_REGISTRY` (`runtime/src/schema/registry.rs`), which [The primitive library](#the-primitive-library) summarizes, but `run-generator` is exposed as an MCP tool by `ductus mcp`, under a bare `<verb>-<noun>` name (`dashboard` aside) that each host prefixes with its server name, as §runtime-host-integration states; `run-generator` is not served (task 14).
- [x] AC3: The subprocess interpreter's JSON-over-stdio message protocol is documented in the runtime's docs and stable enough for third-party agent hosts to integrate against.
- [x] AC4: The six initial-release slash commands (`/ductus:status`, `/ductus:target`, `/ductus:analyze`, `/ductus:implement`, `/ductus:plan`, `/ductus:specify`) have their prose Instructions sections rewritten to follow the structural conventions and parse cleanly under the runtime parser. The remaining three (`/ductus:clarify`, `/ductus:review`, `/ductus:groom`) are not rewritten in this spec — they ship as scenarios.
- [x] AC5: The three initial-release LLM extension points (`assessSpecQuality`, `writeCode`, `writeSpecBody`) each have a request schema, response schema, and a corresponding HTML-comment marker in the relevant Instructions step.
- [x] AC6: A parseability check is added to `.github/workflows/markdown-only-pipeline.yml` and passes against every slash command file — the six rewritten ones under the new conventions, and the three not-yet-rewritten ones under the legacy prose-walk path (the parser tolerates files that do not yet declare a Procedure-shaped Instructions section). Delivered as written; that workflow is renamed to `.github/workflows/framework-checks.yml` by `048-govern-acquired-runtime`, which carried the parseability check across unchanged, and `/ductus:clarify`, `/ductus:review` and `/ductus:groom` were since rewritten by the follow-on scenarios AC4 names, so they too parse under the new conventions.
- [x] AC7: The binary executes each of the six initial-release commands end-to-end against a fixture repo under `ductus exec`, and each command's envelope stream matches a committed golden byte for byte (`runtime/tests/parity.rs`, `runtime/tests/golden/`).
- [x] AC8: With the host answering its extension points, `ductus exec` completes each of the six initial-release commands in seconds. What remains of an invocation's wall-clock is the extension points' own semantic work, which is the LLM's and which the runtime does not absorb.
- [x] AC10: `framework/runtime-tools.txt` is populated with every MCP tool name the binary exposes; `scripts/lint-tool-coverage.sh` passes against the rewritten slash command files.
- [x] AC11: A new CI workflow at `.github/workflows/runtime.yml` builds the binary, runs its test suite, exercises every primitive against fixture inputs, and fails on any test failure.
- [x] AC13: State-modifying primitives (`mark-task`, `mark-criterion`, `set-status`) use filesystem-atomic writes (write to temp + atomic rename) so a runtime crash mid-write leaves coherent markdown.
- [x] AC14: The runtime self-reports its build-time version via `ductus --version`; parse failures emit a descriptive `error` JSON message that includes the runtime version and notes version-mismatch as a possible cause.
- [x] AC15: The binary is distributed via GitHub release artifacts cross-compiled for `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` (no Windows target: the owner dropped it on 2026-11-19, 048's AC25), with sha256 checksums; adopter-facing install instructions exist in a README Runtime section.
- [x] AC16: The `/ductus` bootstrap command's completion output includes a one-line pointer to the README Runtime section, mentioning the runtime is optional. Delivered as written; the pointer remains, but the optionality it announces is removed by `048-govern-acquired-runtime`, which made the runtime required.
- [x] AC17: No slash command in `framework/commands/*.md` detects the missing runtime and prints an install nag on invocation.
- [x] AC18: `/ductus:analyze` against this spec passes with no hard-fail or blocking findings.
- [x] AC19: `npx markdownlint-cli2` against all rewritten slash command files and new spec files passes.
- [x] AC20: `apply-manifest` rejects a substitution key that is placeholder-shaped (`{project}`) or empty, before any filesystem operation, so a malformed map halts the walk with zero writes rather than writing a tree in which every placeholder survived literally. The rejection is exact — it refuses only keys incapable of matching a placeholder — so a legal bare key carrying spaces and punctuation still substitutes. Narrowing the accepted keys is a breaking change under `BE-COMPAT-001`, shipped at the minor bump to 0.43.0 (`runtime/CHANGELOG.md`, 0.43.0), the pre-1.0 compatibility boundary the data model's versioning section states; a key it now rejects never matched a placeholder before.
- [x] AC21: `apply-manifest` reports the substitution count it previously computed and discarded: per entry as an optional value that is absent rather than zero when substitution never ran, and in aggregate alongside `entries-substituted`, so a total is never read without its denominator. The bare-key contract is stated in the primitive's module docs, the `substitutions` schema doc comment, and `framework/bootstrap/ductus.md` §Placeholder Substitution, and both counts are surfaced in `framework/bootstrap/ductus-procedure.md`'s §Post-Scaffolding Output.
- [x] AC28: Every name in `PRIMITIVE_REGISTRY` resolves to a clap subcommand and every registry-backed subcommand is in the registry, asserted by **set-equality** in `main.rs` so both a missing variant and a phantom verb fail with the divergence named. `exec`, `mcp`, `parse`, `hook` and clap's synthesised `help` are excluded by name with each reason stated, never by loosening the assertion to containment. The prose claiming `main.rs` is the one unpinned surface is corrected wherever it stands — `AGENTS.md` and `runtime/src/schema/registry.rs` — and the manual `cargo run -- <name> --help` step it prescribed is discharged.
- [x] AC29: The config-sourced path trust boundary is stated on `validate_no_traversal`, where the code that relies on it can be read against it: a primitive reading a path from committed config may skip the check only while every writer of that table records a path a human chose, and a writer that *originates* the value moves the table into the validated tier in the same change. `resolve_constitutions::classify` and `resolve_references::classify` cite that statement rather than restating it, each naming what it obliges of its own table. The statement says plainly that nothing enforces it.
- [x] AC31: `dashboard` reports `inbox-standing`, the standing inbox backlog, and `/{project}:status` renders it as the last line of its summary, before the next actions and the target hint, on every run in one of four states: outstanding with the oldest item's `git blame` date, outstanding with its age undeterminable when blame cannot run, clean, and no readable inbox file as a state of its own. The line is never omitted and never gates.

## Non-Goals

- Replacing the LLM at semantic extension points — that work is by definition outside the runtime.
- Replacing the slash command markdown files with a different source format. Markdown stays the source of truth; structural conventions are layered into the existing prose, not extracted to a separate file or format.
- Rewriting ductus's own generator scripts under `scripts/` (`gen-*.sh`) as primitives; this repository's pre-commit hook calls them directly, and `run-generator` only invokes one with `--dry-run` from a procedure. The two frontmatter generators adopters ran are the exception, promoted to primitives for the reason [Bash script relationships](#bash-script-relationships) records.
- Persisting any state outside the markdown source of truth and the session file — runtime state is derived and gitignored per principle 1.
- Daemon mode, long-running services, or background processes — per the non-scope list in §runtime-boundary.
- Reimplementing `npx markdownlint-cli2` natively — the runtime wraps it as a primitive.
- Building any non-MCP integration surface (LSP, web UI, REST). Speculative; would need its own spec under §runtime-boundary's eligibility criteria.

## Applicable Rules

- departs: `BE-TIMEOUT-001`
  - reason: `ductus exec`'s waits for an `llm-response` or a `gate-response` are on the host that spawned the runtime and holds both of its pipes, and a gate waits on a person, so no bound fits either wait; the walk ends when the host closes stdin, which `read_envelope` reports as the end of input (owner decision, 2026-11-19)
- departs: `BE-ERR-002`
  - reason: no error the runtime returns carries a correlation ID, and no MCP tool error a stable code. One `ductus exec` process walks one command for the host holding its pipes and halts at its first `error` envelope (`runtime/src/interpreter/mod.rs`' module docs), so the pipe correlates the error, as `request-id` correlates each `llm-request` and `gate-confirm` with its response (the data model's *JSON-over-stdio protocol*). Over MCP a primitive's error is the text of a `CallToolResult` with `isError` set, which rmcp's `IntoCallToolResult` makes of the tool's `Err` (`runtime/src/mcp/server.rs`) and which has no code field, its response correlated by the request's JSON-RPC `id`. The entry decides the rule as a whole, as every entry does, while the `error` envelope still carries a stable `code` and a `message` (the agent's recommendation, adopted by the operator, 2026-12-09)

## Open Questions

*None — all resolved.*

## Resolved Questions

- **Partial-failure semantics** — every primitive distinguishes two outcome categories. (1) Domain outcomes: the primitive completed; result reports success/failure of the check it performed (e.g., `validate-frontmatter` returns "3 issues" or "clean"). These are findings, not errors — procedure continues, findings accumulate. (2) Operational errors: the primitive could not complete (file unreadable, git non-zero, parse failure, OS error). Default: halt the procedure, emit a structured `error` JSON message to the host, exit non-zero. Per-primitive overrides: `mark-task` / `mark-criterion` / `set-status` rollback partial writes before halting (atomicity); `gate-confirm` denial is a clean `complete` outcome, not an error; each stop the data model's **Stops** paragraph names, a blocked `check-review-gate` and a `/{project}:clarify` branch that stops among them, ends the walk with a clean `complete` too; `run-generator` non-zero exit is a drift finding, not an operational error. The runtime does NOT ask the LLM what to do on error (blurs determinism boundary), does NOT auto-fall-back to prose for the remainder (state-recovery problem), and does NOT continue past operational errors (risks cascading damage). The companion question for when the runtime *process itself* crashes is *Runtime-failure semantics* below.
- **Per-command opt-out** — none. The only mechanisms are the agent host's MCP client configuration and the `[runtime] path` setting, the one key `runtime/src/schema/config_keys.rs` registers under `[runtime]`: no other config key, CLI flag or per-command annotation, and no env var, since the runtime reads only `DUCTUS_SESSION` and `DUCTUS_FETCH_ALLOW_INSECURE_HOSTS` of its own, neither an opt-out. A configuration surface is permanent technical debt, and no concrete case asks to trust the runtime for one command but not another. If one appears, a future spec or scenario adds the knob with a motivating example.
- **Distribution channels** — GitHub release assets, which `/ductus` acquires from: pre-built binaries for `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`, with sha256 checksums, built and published on tag, and every release also publishes the `ductus` crate to crates.io (`.github/workflows/runtime-release.yml`). Homebrew was struck, since maintaining a tap adds ongoing cost for marginal benefit; Linux distribution packaging is left to the community, and the binary does not update itself.
- **MCP tool naming convention** — kebab-case `<verb>-<noun>`, registered under bare names (`read-spec`, in `runtime/src/mcp/server.rs`) that each host prefixes with its own server name, as §runtime-host-integration lists. `dashboard` aside, the verb-noun pattern forces clarity. The `ductus:` namespace prefix this question first chose is not how the server registers its tools, so AC2 states the bare convention.
- **Versioning enforcement** — rely on schema-evolution discipline plus clear parse errors. No `framework-version:` field added to the constitution; no startup version comparison; no warn-on-mismatch. The binary self-reports its build-time version via `ductus --version` (read from `Cargo.toml` at compile time). On parse failure the binary emits a descriptive `error` JSON message that includes the runtime version and points the adopter at version-mismatch as a possibility. §runtime-boundary's lockstep-versioning policy is the actual protection — adopters who follow tagged releases get matching framework + binary; the parse-error path covers the remaining mismatch cases. Rejected: warn-and-continue (warnings get ignored); explicit refuse-on-mismatch (premature infrastructure for a problem that hasn't materialized); silent best-effort (worst outcome — silently wrong results).
- **Runtime-failure semantics** — surface and halt. When the runtime *process itself* crashes (segfault, OOM, signal — distinct from a primitive returning a structured error, covered by *Partial-failure semantics* above): (1) host surfaces a user-visible notice including exit code, runtime version, and an issue-reporting URL; (2) the command halts and the user re-invokes it. A primitive's structured error halts the step (*Partial-failure semantics*), and without the server a command stops and says to restart or re-run `/ductus` (§runtime-host-integration), so no bash script or hand-walked work stands in for a primitive. The runtime contributes: filesystem-atomic writes for state-modifying primitives (`mark-task`, `mark-criterion`, `set-status` — write to temp + atomic rename so crashes leave coherent markdown), clear exit-code signaling (0 = clean complete; 1-127 = clean operational error with terminal `error` message; 128+ = signal-killed crash with no terminal message, the `128+n` bash reports for a command terminated by signal n, `man bash`, Exit Status, except 141, the runtime's own quiet exit when the reader of its stdout has gone, which is not a crash (scenario `a-closed-stdout-is-a-quiet-exit`)), and version reporting. The runtime does NOT catch its own crashes, persist mid-run state for resume, or auto-retry. Host-side notice implementation is the expected partner behavior, referenced in the spec but not a runtime AC (each host implements its own integration). Rejected: silent fallback to hand-walked prose (hides bugs).
- **Implementation language** — Rust. Reasons: (1) the MCP project's `rmcp` is the most mature Rust MCP SDK (assumed, not compared against the other SDKs); (2) smallest static binary and fastest cold-start, both of which matter per-invocation (assumed, not measured against the alternatives); (3) strongest type system for the procedure interpreter's state-machine work; (4) memory safety relevant for parsing user-supplied markdown and JSON; (5) it ships in the lineage of Rust CLI tools such as `ripgrep` and `fd`: a single static binary, fast cold-start, sensible exit codes. Go was the credible alternative (faster builds, easier cross-compilation, more accessible to newcomer contributors, adequate MCP libraries, each assumed rather than measured against Rust); rejected because for a foundational tool that's modified rarely and invoked frequently by many adopters, production characteristics outweigh development-velocity characteristics. Other languages (Node/Bun/Deno, Python, C++, Zig, Swift) rejected for distribution complexity, startup overhead, ecosystem fit, or maturity. These reasons, and the case for Go, are the judgment the decision was taken on, not measurements.

- **State management within a procedure run** — in-memory only. The markdown source of truth and the session targets (`.ductus/session.toml`, and each process's own under `.ductus/sessions/`, written by `write-session`) are the durable journal; primitives write to them synchronously (e.g., `mark-task` flips the checkbox in the file before moving to the next task). In-memory state holds working copies: position in the procedure, parsed file contents, pending extension-point payloads. Crash recovery is "user re-invokes the slash command; runtime reads markdown to observe what's already done and resumes from the next incomplete step." Observability is stderr (human-readable progress logs the host captures) plus `progress` JSON messages over stdout. Rejected: a transient run file (duplicates markdown's journal, adds cleanup, and risks drift between two state sources); a persistent log file (no out-of-band sink — the runtime's log is its output streams). Consistent with §runtime-boundary principle 1 (markdown is source of truth).
- **Initial scope** — the first release rewired six commands (`/ductus:status`, `/ductus:target`, `/ductus:analyze`, `/ductus:implement`, `/ductus:plan`, `/ductus:specify`) plus the full MCP server, covering the pipeline backbone and the headline wall-clock wins. `/ductus:clarify`, `/ductus:review` and `/ductus:groom` followed as scenarios: they add the least acceleration (assumed, not measured) and carry the trickier multi-turn extension-point ABI, so the single-shot pattern proved out first.
- **Extension point ABI** — the runtime exposes two surfaces. (1) MCP server (`ductus mcp`) — every primitive as an MCP tool (since task 14, every one but `run-generator`); the LLM walks slash command prose and calls primitives via MCP. Universal compatibility, zero per-host integration; used by any MCP-capable host. (2) Subprocess interpreter (`ductus exec <command>`) — the runtime drives the procedure end-to-end and uses JSON-over-stdio to invoke the LLM at extension points (`llm-request` / `llm-response` / `gate-confirm` / `gate-response` / `progress` / `complete` / `error` messages). Opt-in per host; no shipped host drives it yet, Claude Code and Pi using the MCP surface (`.mcp.json` runs `ductus mcp`, and `.pi/extensions/ductus.ts` spawns it with `mcp`). The two surfaces share the same internal primitive implementations; agent hosts pick whichever fits their integration model. Rejected: MCP-with-continuation-tokens (server-side state across calls, protocol complexity, doesn't address the orchestration-tax problem cleanly); in-process library/callback (fragments adoption by language).
- **Procedure format and source** — prose IS the procedure. Slash command Instructions sections are rewritten to follow strict structural conventions (numbered steps, backtick-quoted primitive names, HTML-comment extension-point markers) that the runtime parses directly. No separate Procedure section, no twin maintenance, no drift-between-two-implementations to detect. Rejected: (a) YAML frontmatter (bloats metadata), (b) separate fenced code block (twin maintenance with a CI drift check is real cost for no benefit over a single source), (c) sibling `procedure.md` file (two files per command, drift risk, requires markdown-only adopters to know about both). Rejected source models: hand-authored separate Procedure section (twin maintenance), generated-from-structured-source with prose derived (breaks `framework/constitution.md` §text-first-artifacts principle 1). The cost is a one-time rewrite of every slash command file to match the conventions; the spec already commits to that rewrite. The CI parseability check on Instructions sections is the only drift-detection mechanism needed.
- **Scope reframing** — earlier drafts wrapped four `/ductus:analyze` checks; rejected. The cost to remove is LLM-mechanical orchestration across every command, so the runtime is the procedure interpreter, with primitives as its library.
- **Capability eligibility rule** — work is runtime-eligible when it meets §runtime-boundary's criteria, whose first is determinism; whether its calling context has an LLM fallback does not decide it. [Bash script relationships](#bash-script-relationships) applies this to the pre-commit generators.
- **Generator dry-runs as a top-level capability dropped** — wrapping generators adds no reliability (bash is already deterministic) and saves no tokens. `run-generator` remains a thin wrapper a procedure can call.
- **Why split from runtime-boundary:** [021](../021-runtime-boundary/spec.md) is the constitutional amendment that admits a runtime and bounds what it may do; this spec is the runtime it admits. 021 shipped no binary and no MCP tools and deferred both here, so folding the two would bury the constitution's record of the boundary under the runtime's own. The overlap Family 7 sees, the CI workflow and `framework/runtime-tools.txt`, is where the boundary meets the runtime it governs. When this spec's work changes a principle, as taking `run-generator` off the MCP surface changed principle 5, 021 restates the change with a signpost back here, under [§cross-spec-impact](../../framework/constitution.md#cross-spec-impact).

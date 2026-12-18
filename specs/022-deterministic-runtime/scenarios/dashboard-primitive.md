---
section: "Follow-on scenarios"
---

# Dashboard-primitive

## Context

The [`/ductus:status`](../../../framework/commands/status.md) full-dashboard path (steps 3, 4, 6 of the prose Instructions) has no deterministic single-call surface in the runtime today. The existing primitive set offers `read-spec` per spec, but no `list-specs`, no artifact-existence check, no `.ductus/config.toml` reader. An agent walking the prescribed deterministic path pays ~3N+ MCP round-trips for N specs (one `read-spec` each, plus N existence checks the runtime doesn't expose at all, plus a config read it also doesn't expose).

Faced with that cost, agents reliably fall back to shell — `ls -d specs/[0-9][0-9][0-9]-*`, a `for` loop over `plan.md` / `tasks.md` / `data-model.md` / `scenarios/`, and `cat .ductus/config.toml` — which the §Instructions preamble explicitly forbids ("do not substitute shell utilities (`awk`, `sed`, `grep` pipelines, `for` loops over files) for the prescribed file reads"). The ban has no positive target to point at, so the violation is also the only path that completes in interactive time.

Observed 2026-05-22 against this repo: a `/ductus:status` invocation with the session target at `done` triggered the full-dashboard path; the agent executed `ls`, a shell `for` loop over every spec dir, and a `cat .govern.toml` rather than ~30+ MCP round-trips.

Spec 022 establishes the command-specific-primitive pattern (`check-stuck` for `/ductus:implement`, `derive-boundary` for `/ductus:plan`, `check-rule-ids` for `/ductus:review`, `enforce-manifest` for `/ductus`). The dashboard is the same shape: a `/ductus:status`-specific deterministic kernel that the markdown can hand off to in one call.

## Behavior

New primitive: `dashboard`. MCP tool name `dashboard`; CLI subcommand `ductus dashboard`.

Inputs: none beyond the standard repo-root context every primitive operates on. The primitive reads the committed project config, resolved through `CONFIG_CHAIN` (`.ductus/config.toml` first), and peeks the session target through `crate::session` (062): an identified process sees its own target under `.ductus/sessions/` (or the shared default it would adopt), an unidentified one the shared default `.ductus/session.toml`. Neither path is caller-supplied, and the peek writes nothing.

Returns one structured payload:

- `session-target` — `{feature: string, scenario?: string, scenario-detail?: {section, context-summary, open-question-count}}` when the session peek resolves a target, otherwise absent. `scenario` and `scenario-detail` are absent when no scenario is targeted, and `scenario-detail` is populated when `scenario` is present and its file exists with readable frontmatter, giving callers everything they need to render the scenario header line without a separate read. Lets MCP callers skip a separate session-file read; the `ductus exec` seed resolves its walker context through the same peek.
- `specs` — array, one entry per feature directory under the configured spec root (040) whose name is UTF-8 (one that is not is in `specs-unread`, named lossily and never read; task 79), in either form — sequential `NNN-slug` or branch-scoped `{identifier}.{n}-{slug}` (051) — sequential first by number, then branch-scoped grouped by identifier and ordered by counter:
  - `slug` — the directory basename
  - `status` — frontmatter status (`draft` | `clarified` | `planned` | `in-progress` | `done`)
  - `dependencies` — frontmatter `dependencies` array (empty when absent)
  - `tags` — frontmatter `tags` array (empty when absent)
  - `open-question-count` — body count of unresolved questions, matching `read-spec`'s existing semantics
  - `has-plan`, `has-tasks`, `has-data-model` — booleans for file existence (no read)
  - `scenarios-count` — count of `*.md` files under `scenarios/` when the directory exists, `0` otherwise
  - `blocked-by` — array of dependency slugs from this spec's `dependencies` whose own `status` is below `clarified`; empty when the spec is unblocked. The caller renders the "blocked specs" callout straight from a non-empty `blocked-by`.
- `tags-union` — top-level sorted, deduplicated union of every spec's `tags` arrays; empty when no spec has tags. The caller suppresses the "tags in use" callout exactly when `tags-union-count` is 0.
- `config` — object describing `.ductus/config.toml` review state:
  - `present` — boolean; `true` when `.ductus/config.toml` exists at repo root, `false` otherwise
  - `disabled-rule-files` — array of basenames from `[[review.disabled-rule-files]]`; empty when the section is absent or the array is empty
- Fields added since: `inbox-standing`, and each spec's `scenario-open-question-count`, `scenarios-with-questions`, `folds-into` and `fold-target-missing` (`ductus dashboard --help`, specs 022, 046 and 051); the session peek's `session-identity`, `session-source`, `session-notices` and `session-unreadable` (spec 062); and `config`'s `disabled-rule-files-count`, beside `disabled-rule-files`, which moves to the list file past the read size with `unknown-keys` (022 task 42), as `disabled-rules` with its `disabled-rules-count` does (025's AC18), and `config`'s `unknown-keys`, every key in a `ductus`-owned section that no reader recognizes, which the view names on an `Unknown config keys:` line (`config-readers-name-unknown-keys`, for spec 019); `reopenings`, the counts the view's `Reopenings:` line renders (spec 079); `unreviewed-code`, the counts the view's `Unreviewed code:` line renders (spec 084); and `specs-count`, `tags-union-count`, `form` and `lists-file`, since past `[artifacts] read-size-bytes` `specs` and `tags-union` move to the file `lists-file` names, each with its count inline ([080](../../080-deterministic-runtime-efficiency/spec.md)). The `rendered-markdown` field `coverage-expansion-primitives` added is gone: the view is `render-status`'s, rendered from the same read ([080](../../080-deterministic-runtime-efficiency/spec.md)).

Reasons (the human-readable `reason` field on each disabled-rule-files entry) are not surfaced — the dashboard is a glance, not a pretty-printer; `.ductus/config.toml` remains the source of truth for full context, matching the existing prose rule.

The status command collapses to a single path that always reads the pipeline view once. The prior "short-circuit when target is non-`done`" branch is removed — a glance at the full pipeline with the target row marked is more useful than a target-only view, and the target line preserves the immediate "what next" signal. Since spec 080 the view is `render-status`'s, pre-rendered whole, the specs with work left and the prompt to select one included, so nothing of it stays in the command's prose.

The `framework/commands/status.md` §Instructions preamble's shell-utility ban gains a positive target: when `render-status` is available via MCP, that IS the deterministic path; when the host's MCP schema is loaded lazily (Claude Code's deferred-tool reminder), the existing `ToolSearch` instruction applies — fetch the schema and call the tool, do not bail to shell.

The primitive is read-only but past the read size, where it writes the list file under `.ductus/results/` atomically, writes that directory's `.gitignore`, and removes the same directory's list files older than a day (`bounded_lists::place`). Standard partial-failure semantics apply: malformed frontmatter on any single spec is an operational error, halts the call, emits structured `error`.

## Edge Cases

- **Empty `specs/` directory.** Returns `specs: []`, `config` populated normally. No error — a fresh project with no specs yet is a valid state.
- **Feature directory missing `spec.md`.** Treat as an operational error (the directory naming convention promises a spec); halt with structured `error` naming the offending directory. Matches `read-spec`'s behavior on missing files and avoids silently hiding broken state from a diagnostic command.
- **Spec directory whose name is not a feature directory in either form.** Skip silently (not part of the dashboard inventory). `specs/inbox.md`, `specs/templates/`, ad-hoc notes, etc., are out of scope.
- **`.ductus/config.toml` absent.** Returns `config: {present: false, disabled-rule-files: [], disabled-rule-files-count: 0, unknown-keys: [], unknown-keys-count: 0}`. The caller distinguishes "no config" from "config with empty array" via the `present` flag; the pipeline view renders a disabled-rule-file line only for a present config whose array is non-empty.
- **`.ductus/config.toml` present but `[[review.disabled-rule-files]]` section absent or its array empty.** Returns `config: {present: true, disabled-rule-files: [], disabled-rule-files-count: 0, unknown-keys: [], unknown-keys-count: 0}`, and the view renders no disabled-rule-file line.
- **`.ductus/config.toml` parse failure.** Operational error, halts the call. Consistent with other primitives' handling of malformed-input files at the repo root.
- **`scenarios/` exists but contains non-markdown files.** `scenarios-count` reflects only `*.md` files, matching the existing prose ("count the markdown files in its scenarios subdirectory").
- **`.ductus/session.toml` absent and no per-process target.** No `session-target` key. No error — a fresh project with no `/{project}:target` invocation yet is a valid state.
- **A session file the peek reads is malformed** — the shared default, or the process's own file. Operational error (`PrimitiveError::Toml`), halts the call. Consistent with `.ductus/config.toml` parse failures. Another session's file that does not parse is named in `session-unreadable` instead (062).
- **Legacy `.claude/{project}-session.json` on disk.** Ignored — `dashboard` reads session state only through `crate::session`, which never reads the legacy JSON. Adopters who haven't yet run the post-0.10.0 `/ductus` bootstrap migration see "no target" until they re-`/{project}:target` or the migration translates the legacy file.
- **Session file present but its `feature` field names a directory that doesn't exist.** Return the session-target field as-recorded; do not validate against the `specs` array. The caller already handles this — `/{project}:target` is the corrective action, not `/{project}:status`.

## Open Questions

*None — all resolved.*

## Resolved Questions

- **Primitive name: `dashboard` vs `list-specs` vs `read-pipeline-state`?** **`dashboard`.** Rationale: matches the runtime's existing command-specific-primitive pattern (`check-stuck` for `/ductus:implement`, `derive-boundary` for `/ductus:plan`, `check-rule-ids` for `/ductus:review`, `enforce-manifest` for `/ductus`) — the primitive is the deterministic kernel of `/ductus:status`'s dashboard step, and its payload shape mirrors the rendered dashboard table 1:1. `list-specs` undersells the `.ductus/config.toml` and `session-target` fields (the payload is more than an inventory). `read-pipeline-state` overstates scope — pipeline state is broader (gates, in-flight tasks, last-review timestamps) and none of that lives in this primitive. The verb-noun convention from spec 022's primitive-naming question stands: `dashboard` reads as a noun, paralleling `gate-confirm`'s noun form already in the manifest.
- **Blocked-specs computation: in the primitive or in the caller?** **In the primitive.** Per-spec `blocked-by` is an array of dependency slugs whose `status` is below `clarified`, empty when the spec is unblocked. Rationale: the rule has no semantic content — it is a fixed predicate over fields the primitive already returns. Pushing it to the caller would put deterministic work on the LLM, exactly the orchestration loop spec 022's motivation eliminates. The earlier "rule might evolve" framing was speculative future-proofing of the kind §design-principles rejects; today's rule is stable and a future change ships as a runtime patch on the same cadence as every other command-specific primitive. The caller renders the "blocked" callout straight from a non-empty `blocked-by`; the callout text quotes the array.
- **`tags` union for the per-repo callout: primitive or caller?** **In the primitive.** Same shape and same reasoning as `blocked-by`: pure deterministic fold over per-spec `tags` arrays, no semantic content, no reason to walk it from the LLM. The payload adds a top-level `tags-union` field — the sorted, deduplicated union across every spec's `tags` array, empty when no spec has tags. The caller suppresses the "tags in use" callout exactly when `tags-union-count` is 0.
- **Should `dashboard` also be invoked on the short-circuit path (session target not `done`)?** **Yes — invoke unconditionally; the short-circuit path is removed.** Rationale: `/ductus:status` collapses to one path that always renders the full dashboard, with the session target's row marked `>>` and a short preamble line above the table showing the target and its next action. A glance at the full pipeline is more useful than the truncated target-only view; users who only want the target line already get it from the preamble. The single-path design also eliminates the branching prose (steps 2.1 vs 2.2 in the current command) and matches the runtime's broader direction of collapsing per-command logic into one deterministic call. The primitive returns enough about the session target (via the existing per-spec entry plus a new `session-target.scenario-detail` field when a scenario is targeted) that the caller renders both the preamble and the full table from a single response.
- **Version bump: patch or minor?** **Minor — `gvrn 0.8.0`.** Rationale: the change adds a new MCP tool name to the runtime surface — `dashboard` joins the canonical `TOOL_NAMES` list, the `framework/runtime-tools.txt` manifest, the parity-test matrix, and ships an additional CLI subcommand. None of those touch an existing primitive's JSON schema, so this isn't a breaking change — but it is additive surface, which is what minor bumps signal in this runtime. Precedent: `gvrn 0.7.0` was the minor bump for the writeCode payload-bundling work (added fields, no breakage); the same logic applies here at a slightly larger scale (a whole new tool name). Patch bumps in this runtime have been reserved for behavior-tightening fixes that leave the tool surface unchanged (`gvrn 0.5.2` for `check-stuck-tasks-md-advancement`, `gvrn 0.7.3` for `writecode-payload-canonicalize-paths`). The Q4 framework-side rewrite of `framework/commands/status.md` is a prose change, not a runtime ABI change, so it doesn't push the bump higher.

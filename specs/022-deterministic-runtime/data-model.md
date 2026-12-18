# 022 — Deterministic Runtime Data Model

Defines the data structures the runtime owns: the parsed procedure AST, the JSON-over-stdio protocol envelope and message types, the primitive request/response schemas, and the extension-point schemas (the three initial-release points plus the follow-on request/response shapes). The shapes of the primitives that write a spec's audit records and gate its completion are `066-audit-records-and-the-completion-gate`'s, and those of the analyze and audit checks are `067-analyze-and-audit-checks`'s. These types live in `runtime/src/schema/` as Rust types with `serde::{Serialize, Deserialize}` derives; their serialized JSON shape is the stable contract for host integrators.

## Procedure AST

Produced by `runtime/src/parser/`. Internal to the runtime; not serialized to disk. JSON serialization exists only for `ductus parse <file>`'s debug output.

```rust
struct Procedure {
    command: String,           // e.g., "status"
    steps: Vec<Step>,
}

enum Step {
    Primitive {
        number: StepNumber,    // "1", "1.1", "2", etc.
        name: String,          // matches a name in PRIMITIVE_REGISTRY (runtime/src/schema/registry.rs)
        prose: String,         // surrounding prose a host walks and the walker reads
        location: SourceRange,
    },
    Extension {
        number: StepNumber,
        identifier: String,    // "writeCode", "assessSpecQuality", "writeSpecBody", ...
        prose: String,
        location: SourceRange,
    },
    Prose {
        number: StepNumber,
        text: String,
        location: SourceRange,
    },
}

struct StepNumber(Vec<u32>);   // [1, 2] for "1.2"; [3] for "3"

struct SourceRange {
    start_line: u32,
    start_col: u32,
    end_line: u32,
    end_col: u32,
}
```

The parser rejects a malformed procedure with a hard `ParseError::Invalid` — a code span that looks like a typo'd primitive name (in invoking position, or within edit distance 2 of a known one; other kebab-case vocabulary is prose), a single non-extension step naming two or more *distinct* primitives (only one can dispatch, so a second would be silently dropped on the exec path), or a primitive named outside any numbered step. `ductus parse --check` reports these, and `scripts/lint-procedure-parseability.sh` fails CI on them (for every `framework/commands/*.md` and `framework/bootstrap/*.md` file). A file that has no procedure-shaped Instructions section returns `ParseError::LegacyProse`, tolerated only for the files on the parseability allowlist.

## JSON-over-stdio protocol

Newline-delimited JSON. Each line is one complete JSON object terminated by `\n`. The envelope's `type` field is a discriminated union; the closed set of types below is the entire protocol surface.

### Envelope

```json
{ "type": "<discriminator>" }
```

### Outbound (runtime → host) messages

```json
{
  "type": "llm-request",
  "extension-point": "writeCode | writeSpecBody | assessSpecQuality | performReview | askClarifyQuestion | routeInboxItem | routeFold | registerService | verifyCriteria",
  "request-id": "<opaque string, unique per request>",
  "request": { }
}
```

```json
{
  "type": "gate-confirm",
  "gate": "<gate name, e.g. plan-finalize-status>",
  "request-id": "<opaque>",
  "prompt": "<user-facing prompt string>"
}
```

```json
{
  "type": "progress",
  "message": "<human-readable string>",
  "step": "<step number, e.g. '3.1'>",
  "primitive": "<primitive name if applicable>"
}
```

```json
{
  "type": "complete",
  "result": { },
  "runtime-version": "<semver>"
}
```

```json
{
  "type": "error",
  "code": "<machine-readable code, e.g. 'parse-error'>",
  "message": "<human-readable description>",
  "runtime-version": "<semver>",
  "location": { "file": "<repo-relative command file>", "line": 0, "col": 0 }
}
```

`location` is present on an `Invalid` parse error (a legacy-prose file has no step to locate, so its `parse-error` omits it) and on an error raised at a primitive step, its `file` the command file the walk read (repo-relative, `/` separators); every other error omits it, `unknown-extension` and `schema-mismatch` (raised at an extension step) and `invalid-argument` (raised before the walk) among them, since `ProtocolMessage::Error`'s `location` is optional and the walker's `emit_error` (`runtime/src/interpreter/mod.rs`) passes one only for a primitive dispatch failure, a list file that cannot be restored, or a host config a stop's message cannot be named under (`config-unreadable`): `/{project}:implement`'s step-4 stop, located at that step, and a `/{project}:clarify` branch that stops, located at its step 2.

### Inbound (host → runtime) messages

```json
{
  "type": "llm-response",
  "request-id": "<matches an open llm-request>",
  "response": { }
}
```

```json
{
  "type": "gate-response",
  "request-id": "<matches an open gate-confirm>",
  "confirmed": true
}
```

The runtime ignores any other inbound JSON shape — it logs to stderr and continues waiting for a valid response.

**Exec arguments.** `ductus exec <command> [ARGS]...` seeds the walker context from the session file, then binds each forwarded argument as one context entry, `key=value` split at its first `=`, overriding the session's value for that key. An argument with no `=`, or with an empty key, halts before the command file is read, with a terminal `error` envelope coded `invalid-argument` that names it: a bare argument has no key to bind, and dropping it would run the command against the session's target and still report `complete`.

A `gate-response` with `confirmed: true` binds `apply: true` into the arguments of every primitive the walker dispatches after the gate, because a gate is what authorizes the writes that follow. It is bound as an argument, not a context key, so no extension payload built from the context carries it. A primitive with an `apply` argument therefore previews before the gate and applies after it, and `/{project}:prune`'s step 8 performs the reduction step 7 confirmed. `/{project}:clarify`'s step-3 confirmation binds no `apply`: it authorizes the revert alone, so the walk after it is the one a `draft` spec takes. `confirmed: false` ends the walk with a clean `complete`. Scenario [a-confirmed-gate-authorizes-the-writes-after-it](scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md).

**Stops.** A primitive's domain outcome is merged and the walk goes on, but these stops end it with a clean `complete` whose `result` carries `halted`, `{step, primitive}`, beside fields of their own: a `check-review-gate` result with `passed: false`, with its `passed`, `blocked-by`, `message` and `guidance`; a `read-tasks` result holding an unchecked box at `/{project}:implement`'s step 9, with `unchecked-tasks`, each `{number, heading, unchecked-subtasks, done-when-unchecked}`; a `lint-markdown` result that is not `clean` at `/{project}:clarify`'s step 11, its validation gate, with the lint's `clean`, `exit-code`, `violations-count` and `violations` (task 70); read before `/{project}:implement`'s step 1, a spec that is `draft`, `clarified` or `done`, which ends the walk at step 4 with `status` and `message`, that step's message for the status under the config's `[host] project`, and dispatches nothing, so a spec with no `tasks.md` stops there too; and a `/{project}:clarify` branch that stops, below. Under `/{project}:implement` each `set-status` step binds its own transition, never the session's `from` and `to`: `planned` → `in-progress` before a confirmed gate, dispatching nothing on a spec already `in-progress`, and `in-progress` → `done` after one. The module docs of `runtime/src/interpreter/stops.rs` state the rule (tasks 66 and 67).

**Clarify branches.** A `/{project}:clarify` walk follows the branch its step 2 takes, read from that step's `read-spec` result, its frontmatter `status` and `open-questions-count`, and dispatches only the steps the branch and target walk, each dispatching step and gate it passes over named in a `progress` envelope, a plain prose step, which does nothing under the walker, passing silently (task 69). A scenario-targeted walk, whose session names a `scenario`, walks steps 1, 6 and 14 alone, and a feature-targeted one every step but 14. `draft`, or a status the Gate table has no row for, walks steps 4–13 with nothing dispatched at step 3, so `set-status`'s own guard refuses step 13's write on a status that is not `draft`. A `clarified`, `planned` or `in-progress` spec with a body question takes the recovery branch: step 3 emits a `gate-confirm` (gate `step-3`, the step's prose its prompt) before its `set-status` reverts the spec from its status to `draft`, then the walk goes on as `draft` does, and a denial ends it as a denied gate does. A branch that stops, such a spec with no body question or a `done` one, dispatches none of steps 3–5, asks the scenarios' questions alone at step 6, and ends the walk there, its `halted` naming step 2's `read-spec` (the agent's recommendation, adopted by the operator, 2026-12-01), beside `status` and `message`, the Gate table's message for the status under the config's `[host] project`. Each `set-status` step binds its own transition, never the session's `from` and `to`: step 3 the recovery branch's `{status}` → `draft`, step 13 `draft` → `clarified`. Each `lint-markdown` step binds the file it lints as its `paths`, never the session's: step 11 the spec file, `{specs-root}/{feature}/spec.md`, and a lint there that is not `clean` stops the walk before step 12's gate, as the step says it proposes no transition on a failed check; step 14 the targeted scenario's `scenario-path`, whose violations are reported in the walk's context and stop nothing (task 70).

**Bindings a session never seeds.** `write-session` writes the target alone, so a step whose argument its command's prose fixes binds it, in place of any the session holds (task 71): `/{project}:plan`'s `lint-markdown` steps, 2 and 11, the feature directory's markdown files, the glob `check-review-gate` lints, and its step-10 `set-status` `clarified` → `planned`; `/{project}:specify`'s step 10 the spec file of the feature the walk targets, which its `create-feature` step retargeted to the spec it created; and `/{project}:log`'s step 3 the inbox file its `append-inbox` result names, under the configured spec root.

## Per-project file resolution

The two files the runtime reads out of the per-project directory resolve through one ordered chain each, declared once in `runtime/src/schema/paths.rs` (`CONFIG_CHAIN`, `SESSION_CHAIN`) and walked by every resolver. Newest first:

| Tier | Config | Session | Introduced by |
| --- | --- | --- | --- |
| 1 | `.ductus/config.toml` | `.ductus/session.toml` | [049](../049-rename-govern-to-ductus/spec.md) |
| 2 | `.govern/config.toml` | `.govern/session.toml` | [042](../042-consolidate-govern-per-project-files-under-govern-directory/spec.md) |
| 3 | `.govern.toml` | `.govern.session.toml` | pre-042 |

**Reads** return the newest tier that exists, falling back to the **oldest** when none does (a missing file the caller treats as "config absent" → defaults). **Writes** return the newest tier that exists, falling back to the **newest** when none does (a fresh project cuts over immediately; a pre-migration write stays on the file already holding the other sections). That empty-chain difference is the only place the two disagree.

Older tiers are never removed by a primitive — the bootstrap migration is the sole cutover. See the [`project-directory-resolution-chain`](scenarios/project-directory-resolution-chain.md) scenario.

### Command-file candidates — `Host::command_file_candidates`

`Host::command_file_candidates` (runtime/src/host.rs) is the single place the runtime derives the repo-relative paths where an installed slash-command file may live, in resolution order: at `ductus exec` time, in the `writeCode` payload, when the MCP server flags the tools of the installed `target.md` to load with the session, and when `render-help` and `ductus hook help` read the installed help copy (spec 080). It covers the two layouts:

1. `{cli-config-dir}/commands/{project}/{command_name}.md` — `claude-style` (Claude Code), tried first;
2. `{cli-config-dir}/prompts/{project}-{command_name}.md` — `pi` (flat project-hyphenated prompt templates, [064](../064-pi-host-support/spec.md)), **appended last**.

Each adopter installs into one layout; walking both resolves any of them without knowing which agent wrote the file, and every resolution callsite (`main::locate_exec_command`, `interpreter::payload::locate_command_file`, `tool_loading::AlwaysLoaded::resolve`, `render_help::guide`) consumes the list unchanged (scenario [`the-pi-command-candidate`](scenarios/the-pi-command-candidate.md)). `Host::load` refuses a `cli-config-dir` or `project` that is not one path component, naming the file it came from, and each callsite contains a candidate before probing it, never reading one that leaves the project (task 40; plan §Path arguments).

## Primitive request/response schemas

Each primitive has a typed args struct (the CLI subcommand's `clap` derive shape) and a typed result struct. Below is the canonical JSON shape for each; the CLI surface translates command-line flags into the args; the MCP surface uses the same JSON via `rmcp` tool calls. A result bounded through `bounded_lists` also carries each list's count inline, a `form`, and in the file form a `lists-file` in place of the lists, which the shapes below omit, while `render-status` keeps its cut view inline with no count; spec 080's data model lists those members and keys (*Bounded results*). The shapes also omit the optional members later specs added, each documented on its field in `runtime/src/schema/primitives.rs`, the schema the MCP tools advertise, and each absent when it has no value.

### Severity tiers — three closed sets, not one

The field is spelled `severity` on six shapes. Five carry the **three distinct vocabularies** below rather than one, and `ReReadFinding` (`read-re-read`, spec 078) carries a fourth, `MUST`, `SHOULD` and `NOTE`, the severity bar of a fix round's brief, as `ReReadSeverity` in `runtime/src/schema/primitives.rs`. The three live in `runtime/src/schema/severity.rs`, the same single-source-of-truth shape `status.rs` has for the lifecycle set:

| Vocabulary | Values | Carried by |
| --- | --- | --- |
| Review | `must`, `should` | `ReviewFinding` |
| Analyze | `hard-fail`, `blocking`, `advisory`, `informational` | `FrontmatterFinding`, `ArtifactFinding` |
| Rule | `must`, `should`, `info`, `""` | `AssessSpecQualityRule`, `AssessSpecQualityFinding` |

Which condition earns which **analyze** tier is the constitution's to state, not this document's — see §text-first-artifacts (Validation Severity), and `framework/commands/analyze.md` step 2 for the host's per-finding rendering rule. This table registers the *sets*, not the assignment.

They are three types so that an analyze tier emitted into a review finding is unrepresentable. **An unrecognized value is rejected, never defaulted**, with a `schema-mismatch` naming the extension point, the vocabulary, the value and the legal set; the bucketing is a `match` with no catch-all arm. Matching is case-insensitive and serialization canonical lower-case (scenario `severity-is-a-closed-set-not-a-string`).

### `read-spec` — parse spec frontmatter and body sections

Args:

```json
{ "feature": "022-deterministic-runtime", "include-body": true }
```

Result:

```json
{
  "frontmatter": {
    "status": "clarified",
    "dependencies": ["021-runtime-boundary"],
    "tags": []
  },
  "sections": [
    { "heading": "Motivation", "level": 2, "body": "..." },
    { "heading": "Architecture", "level": 2, "body": "..." }
  ],
  "acceptance-criteria": [
    { "checked": false, "text": "AC3: A single binary builds...", "label": "AC3" }
  ],
  "open-questions": [],
  "scenario-open-questions": [
    { "scenario": "framework-list-dedup", "file": "framework-list-dedup.md", "text": "Format argument or separate primitive?" }
  ],
  "scenario-files-unreadable": ["broken-scenario"],
  "path": "specs/022-deterministic-runtime/spec.md"
}
```

`open-questions` comes from the **spec body only**; feature-targeted `/{project}:clarify` branches on exactly this list.

`scenario-open-questions` is a **sibling** signal, never merged into it: the unresolved questions carried by `scenarios/*.md`, each tagged with its slug and its `file`, the name the shared scenario listing gave it, `.md` extension in its written case, in the shared scenario order. They gate `done`, not `clarified` ([046 — Scenario open-question visibility](../046-scenario-open-question-visibility/spec.md); scenario `scenario-open-question-signal`).

`scenario-files-unreadable` lists the slugs of scenario files the shared collector could not read, or `scenarios/` itself when the directory refuses a listing, **omitted when empty**, so a zero `scenario-files-unreadable-count` means every scenario was read (scenario `unreadable-scenario-is-reported`).

`label` is the criterion's stable `AC{n}` identifier, or `null` before the labelling pass reaches it ([013 — Text-First Artifacts](../013-text-first-artifacts/scenarios/criterion-identifiers.md)); `text` keeps the `AC{n}:` prefix as authored. The label is parsed by `label-criteria`'s `parse_label`, the function `mark-criterion` resolves a `label` through, so the two cannot disagree.

Both lists come from one comment- and fence-aware parser (scenario `scenario-question-parser-fix`), and scenarios are enumerated through the shared listing `check-artifacts` and `dashboard` use. An absent `scenarios/` directory, an unreadable scenario, or one with no questions section contributes nothing.

### `read-tasks` — parse tasks.md into structured task list

Args:

```json
{ "feature": "022-deterministic-runtime" }
```

Result:

```json
{
  "tasks": [
    {
      "number": "1",
      "heading": "Bootstrap Rust crate",
      "subtasks": [
        { "text": "Create Cargo.toml", "checked": false }
      ],
      "done-when": "cargo build succeeds"
    }
  ],
  "path": "specs/022-deterministic-runtime/tasks.md"
}
```

A task whose done-when is the checkbox form (`- [ ] **Done when**: …`) also carries `done-when-checked`, that box's state; it is absent for every other form, so `false` is the one case where every subtask is checked while an unchecked box stands in the block, which `/{project}:implement`'s step-9 stop reads (the **Stops** paragraph).

### A refused write — the guarded read-modify-writes

The set is every primitive that calls `guarded::read_required`, `guarded::write_guarded` or `write_if_unchanged` (`runtime/src/primitives/guarded.rs` and its callers under `runtime/src/primitives/`). The common shape is one file read, a replacement computed and renamed over it (`BE-TXN-002`), read through `ReadSnapshot` and written through `write_if_unchanged`; the variants are `derive-dependencies`, `derive-references`, `rewrite-spec-links` and `prune-project`'s rewrites, which catch the refusal, name the spec or file in `refused` and go on; `prune-tasks`' and `prune-review`'s walks over every feature, which name a refused feature in `skipped` with the reason `changed-since-read` and go on; `prune-project`'s move of several files under one `commit_if_unchanged` (`runtime/src/primitives/prune_project/moves.rs`); and `relocate-audit-records`, `prune-review` and `backfill-section-digest`, which write per record or per file. For the common shape, 022's plan §Compare before persist holds the design, the lock and the residual. When the file changed between the read and the write, or appeared in it (a file that did not exist at the read: `append-inbox`'s first bullet, the file `merge-managed-block` or `merge-permissions` creates, or the config `register-service` creates), the call returns an error naming the file's project-relative path (`PrimitiveError::ChangedSinceRead`), writes nothing and returns no result: the other writer's file stands, the primitive never retries, and the caller reports the conflict and runs it again, which reads the file as it now is. The error is distinct from an `io` error. `append-task` also holds its advisory lock across the read and the write, which excludes only other `append-task` calls; the guard covers the writers that take no such lock, `mark-task` and `prune-tasks`. `set-status` still compares `from` with the status it read, and a `from` mismatch reports as before. A call that would write nothing (a flip that changes nothing, a duplicate question, an unchanged merge) takes no guard and cannot be refused.

### `mark-task` — flip checkbox state on a task

Args:

```json
{
  "feature": "022-deterministic-runtime",
  "task-number": "1",
  "subtask-index": 0,
  "checked": true
}
```

Result:

```json
{ "previous": false, "current": true, "path": "specs/.../tasks.md" }
```

### `mark-criterion` — flip checkbox state on an acceptance criterion

Args — **exactly one** of `criterion-index` or `label`:

```json
{
  "feature": "022-deterministic-runtime",
  "label": "AC7",
  "checked": true
}
```

Result:

```json
{ "previous": false, "current": true, "path": "specs/.../spec.md" }
```

`criterion-index` (0-based, body order) is the fallback for a criterion the labelling pass has not reached; `label` is preferred because it survives insertion and reordering. Supplying both, or neither, is refused, and a `label` no criterion carries is an error naming it (scenario `criterion-label-assignment`).

### `label-criteria` — assign stable `AC{n}` labels to acceptance criteria

The labelling pass [013](../013-text-first-artifacts/scenarios/criterion-identifiers.md) specifies. Args:

```json
{ "feature": "022-deterministic-runtime" }
```

Result:

```json
{
  "assigned": [
    { "label": "AC34", "criterion-index": 12 },
    { "label": "AC35", "criterion-index": 13 }
  ],
  "assigned-count": 2,
  "next-criterion": 36,
  "changed": true,
  "form": "inline",
  "path": "specs/022-deterministic-runtime/spec.md"
}
```

`assigned` lists only the criteria this run labelled, with each one's 0-based index in body order; `next-criterion` is the counter as written back, always above every label in the body; `changed` says whether the file was written. Past `[artifacts] read-size-bytes` `assigned` moves to the file `lists-file` names, with `assigned-count` inline and `form` present on every call, and a malformed read size refuses the call before the spec is written (task 42; `BE-PAYLOAD-001`). Assignment takes **`max(highest label in body + 1, next-criterion)`**, never `max(body) + 1` alone, so a deleted criterion's label is never reissued. A spec with no frontmatter fence, or a `next-criterion` that is not a positive integer, is refused rather than repaired; an absent or empty Acceptance Criteria section is a no-op that creates no counter. The write is atomic and the pass idempotent (scenario `criterion-label-assignment`).

### `set-status` — update spec frontmatter status field

Args:

```json
{
  "feature": "022-deterministic-runtime",
  "from": "clarified",
  "to": "planned"
}
```

Result:

```json
{ "previous": "clarified", "current": "planned", "path": "specs/.../spec.md" }
```

On mismatch (`from` doesn't equal current), the call fails with `PrimitiveError::StatusMismatch` and does not write: the CLI and MCP error carry text and no code, and a `ductus exec` walk halts with the `error` envelope's code `primitive-failure`.

### `derive-boundary` — compute runtime write boundary

Args:

```json
{ "feature": "022-deterministic-runtime" }
```

Result:

```json
{
  "boundary": [
    "README.md",
    "runtime/src/**",
    "specs/022-deterministic-runtime/**"
  ],
  "first-commit": "<sha>",
  "current-head": "<sha>"
}
```

The derivation and its directory-zone globs are `ductus derive-boundary --help`'s. The exec walker merges it into `write-boundary` as a **union** with any session-seeded value; with neither, the first out-of-spec writeCode edit halts with `out-of-boundary-edit` (scenario [writecode-boundary-derivation](scenarios/writecode-boundary-derivation.md)). The result also carries `guidance`, present only when no commit touches the spec directory or the repository has none, the boundary then being the spec directory's glob alone: `/{project}:plan`'s gate refuses to advance on it, and `/{project}:implement` surfaces it.

### `check-stuck` — count tasks.md commits since `in-progress`

Args:

```json
{ "feature": "022-deterministic-runtime", "threshold": 10 }
```

Result:

```json
{ "commit-count": 3, "stuck": false, "since-sha": "<sha>", "threshold": 10 }
```

The result also carries `guidance` when a shallow clone cannot place the reopening's start, so `stuck: false` there is no answer.

### `run-generator` — invoke a bash generator in `--dry-run`

Args:

```json
{ "script": "scripts/gen-help-tables.sh" }
```

Result:

```json
{ "drift": false, "stdout": "...", "stderr": "...", "exit-code": 0 }
```

A non-zero exit is drift (the result's `drift: true`; the description states only that a non-zero exit is drift), not an operational error.

### `lint-markdown` — wrap `npx markdownlint-cli2`

Args:

```json
{ "paths": ["framework/constitution.md", "specs/**"], "fix": false }
```

Result:

```json
{ "violations": [], "clean": true, "exit-code": 0 }
```

### `gate-confirm` — surface a gate to the user through the host

Args:

```json
{ "gate": "plan-finalize-status", "prompt": "Advance status from clarified to planned?" }
```

Result:

```json
{ "confirmed": true }
```

The two surfaces differ (`ductus gate-confirm --help`): an MCP call returns the gate prompt payload and never blocks, and the `{confirmed}` result above is the exec and CLI shape, where a gate-response line decides it.

### `dashboard` — fields added since (addendum)

The dashboard payload's full shape is canonical in [scenarios/dashboard-primitive.md](scenarios/dashboard-primitive.md). The pipeline view it once carried as `rendered-markdown` is `render-status`'s since spec 080 (below).

The scenario-open-question-signal scenario adds two per-spec fields (spec 046):

```json
{ "scenario-open-question-count": 3, "scenarios-with-questions": ["audit-ci-hard-gate", "family-10-migration-coverage"] }
```

`scenario-open-question-count` is the total unresolved questions across the spec's scenarios, and `scenarios-with-questions` names the scenarios carrying them in shared scenario order. Both are distinct from `open-question-count`, which stays spec-body-only, and the two are never summed. How they render — the Scenarios column's `({n} open)` suffix, the `clarify (scenario)` Next Action and its precedence under `clarify (recovery)`, and one summary line per unresolved question — is the pipeline view's, in `runtime/src/primitives/pipeline_view.rs`.

`inbox-standing` reports the standing inbox backlog, and the pipeline view renders it as an `Inbox:` line, the last line of its summary:

```json
{ "inbox-standing": { "state": "outstanding", "outstanding": 6, "oldest": "2026-05-19", "path": "specs/inbox.md" } }
```

`state` is `clean` (examined, empty), `outstanding`, or `no-file` (no readable `{specs-root}/inbox.md`), so a project with no inbox never renders as examined-and-clean. `oldest` is `YYYY-MM-DD` from `git blame` over the surviving bullets, so the whole-file rewrites `append-inbox` and `remove-inbox-item` perform do not reset a surviving line's date. It is **absent, not defaulted**, when the oldest item's date cannot be read — an inbox not yet committed, a surviving item behind a shallow clone's cut, or any other blame failure — and a caller reports that as *age undeterminable* rather than as today; an uncommitted item alone never makes it absent, being newer than every committed one. Being a history read, a CI job running it needs `fetch-depth: 0`. Counting uses the shared comment- and fence-aware bullet grammar the append and remove primitives use. It is **a notice, never a gate**: nothing blocks on inbox depth, because §brownfield-inbox's design rests on capture being free.

`config` carries `unknown-keys-count` beside `unknown-keys` (task 32) and `disabled-rule-files-count` beside `disabled-rule-files` (task 42), and `disabled-rules-count` beside `disabled-rules`, each `[[review.disabled-rules]]` entry's `rule` (spec 025, AC18): past `[artifacts] read-size-bytes` each list moves to the file `lists-file` names, under `config` there, and its count stays, since a line per unknown config key, and an entry per disabled rule file or rule, grows with the config (`BE-PAYLOAD-001`, from 019's analysis). The pipeline view renders from the model, which always holds the list, so `/{project}:status` never reads it from the file.

### `discover-rule-files` — `notices` bounded (addendum)

`notices` carries `notices-count`, and every call, with `rules` or without, is held to `[artifacts] read-size-bytes`: past it `notices` moves to the file `lists-file` names, with `rule-files` and the verdict lists when the call returns them, and `form` is present on every call (task 32; `BE-PAYLOAD-001`, from 019's analysis). `selected`, a name per selected file, moves to the file `lists-file` names too, with `selected-count` inline in both forms (task 42), and under `all` so does `disabled`, with `disabled-count` (spec 025, AC10), and in either mode `disabled-rules`, with `disabled-rules-count` (its AC11); a caller that reads it itself takes `discover_rule_files::compute`, which keeps it whole. A host then emits the notice lines from the file, in order, as `/{project}:review` step 2 and `framework/reference/analyze.md` §Rules (blocking and advisory) say, and the exec walker restores the list from the file through its count. The rest of the shape is `specs/080-deterministic-runtime-efficiency/data-model.md` §`discover-rule-files`' rules.

### `render-status` — the pipeline view (spec 080)

Args: none. The view is rendered from the read `dashboard` makes, without its structured payload:

```json
{ "rendered-markdown": "Target: 042-widget / planned / next: /ductus:implement\n\n| Feature | Status | … |\n…", "project": "ductus", "form": "inline" }
```

`rendered-markdown` and `project` are as `ductus render-status --help` describes. It is data the host may restyle, never printed. The view's blocks, its two renderings and its bound are canonical in spec 080's `data-model.md`, and `runtime/src/primitives/pipeline_view.rs` holds the formats.

### `resolve-feature` — resolve an identifier to a feature directory

Args:

```json
{ "identifier": "22", "scenario": "scaffolding-primitives" }
```

Result (resolved):

```json
{
  "outcome": "resolved",
  "feature": "022-deterministic-runtime",
  "path": "specs/022-deterministic-runtime",
  "status": "in-progress",
  "candidates": [],
  "scenario": {
    "slug": "scaffolding-primitives",
    "path": "specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md",
    "exists": true,
    "section": "Follow-on scenarios"
  }
}
```

Result (ambiguous / not-found):

```json
{ "outcome": "ambiguous", "candidates": ["022-deterministic-runtime", "023-command-runtime"] }
```

Identifier forms, the ambiguity and no-match domain outcomes and the `scenario` block are `ductus resolve-feature --help`'s. Precedence is exact directory name, then feature number, then case-insensitive partial slug substring; disambiguation stays with the user through the host; `status` is best-effort (absent when `spec.md` is unreadable); the scenario `section` field falls back to the legacy `spec-ref` frontmatter key.

### `create-feature` — scaffold the next feature directory

Args:

```json
{ "title": "Webhook Delivery" }
```

Result:

```json
{
  "created": true,
  "feature": "043-webhook-delivery",
  "path": "specs/043-webhook-delivery",
  "template": "specs/templates/spec.md"
}
```

Numbering, the slug, the atomic mode-mirroring copy and the `created: false` refusal are `ductus create-feature --help`'s. The slug is the lowercased title with non-alphanumeric runs collapsed to single hyphens and trimmed. The spec template is resolved in `writeSpecBody`'s candidate order — `{specs-root}/templates/spec.md`, then `framework/templates/spec/spec.md`; `template` is absent on `created: false`, and a missing template is an operational error raised before the directory is created.

Concurrent calls are safe for one name and harmless for two (`BE-RACE-003`). The directory is claimed with `create_dir`, which the operating system refuses with `AlreadyExists` for every caller but the first, so the loser returns `created: false`. Two different titles at one moment take the same `max + 1` and both succeed: distinct directories sharing a number, each addressed by its whole name, and resolving the shared number reports both as `ambiguous` (051's spec, Edge Cases, states the same of branch-scoped names).

**`path` here is the spec *directory*, and on the exec path it is pinned once written.** A successful `create-feature` (and, on `/{project}:target`, a `resolved` `resolve-feature`) retargets the session, so the walker lets its `feature` and `path` override even session-seeded values — then **pins both keys for the rest of the walk**. The pin is what keeps the later `write-session` binding a directory: nearly every spec-reading primitive that can run in between (`read-spec`, `label-criteria`, `mark-criterion`) reports its own `path`, the spec **file**, and results merge at the top level by bare key. The retargeting primitives stay exempt from their own pin, so a walk that resolves twice still records the second.

### `create-plan-artifacts` — copy the plan/tasks/data-model templates into a feature directory

Args:

```json
{ "feature": "042-widget", "include-data-model": true, "overwrite": false }
```

Result:

```json
{
  "path": "specs/042-widget",
  "artifacts": [
    { "file": "plan.md", "path": "specs/042-widget/plan.md", "action": "created", "template": "specs/templates/plan.md" },
    { "file": "tasks.md", "path": "specs/042-widget/tasks.md", "action": "kept" },
    { "file": "data-model.md", "path": "specs/042-widget/data-model.md", "action": "created", "template": "specs/templates/data-model.md" }
  ]
}
```

The plan-side mirror of `create-feature` and the deterministic surface behind `/ductus:plan`'s template-copy and existing-artifact detection (step 3). Which templates are copied and the atomic, mode-preserving write are `ductus create-plan-artifacts --help`'s, with `create-feature`'s candidate order. Every needed template is resolved before the first write, so a missing template is one operational error with nothing half-copied. Whether the feature has domain entities is the host's judgment, so `data-model.md` joins the copy set only on `include-data-model`; a pre-existing one is always reported so the existing-artifact prompt sees the full set, and when it is neither requested nor on disk it is omitted from `artifacts`.

Per-artifact `action` is the domain outcome: `created` (was missing, template copied), `kept` (also an artifact that appeared after it was observed absent: a `created` entry is written exclusively and reported `kept` when the file is there by then, never replaced) or `replaced` (both as the description states). `template` names the copied template and is absent on `kept`. The no-wall-clock rule is the same one that keeps `write-session`'s `set-at` in the file, out of the result, so the exec envelope stream stays deterministic. A missing feature directory is an operational error (`create-feature` owns directory creation).

### `append-question` — append one bullet to Open Questions

Args:

```json
{ "feature": "042-widget", "question": "Should rate limits be configurable per tenant?", "scenario": "retry-on-timeout" }
```

Result:

```json
{
  "path": "specs/042-widget/scenarios/retry-on-timeout.md",
  "appended": true,
  "section-created": false,
  "status-reverted": false
}
```

The deterministic surface behind `/ductus:amend`'s question-route write. Target selection is `ductus append-question --help`'s; the slug is validated against the framework slug grammar and `question` is single-line, embedded newlines rejected.

Dedup, section creation, the draft back-edge and the `done` exclusion are `ductus append-question --help`'s. Question identity is exactly what `read-spec`'s question parser reports (continuation lines folded, placeholders skipped), so the two agree; the existing entry is echoed verbatim in `duplicate-of`. A created section goes immediately before `## Resolved Questions` when present (the scenario scaffold), else at end of file (the spec template), and a `*None …*` scaffold placeholder is replaced by the first real entry. `status-reverted` and `previous-status` report the back-edge. Scenario targets have no status field and never back-edge; a status value outside the lifecycle set is left alone (`validate-frontmatter` owns flagging it).

### `append-inbox` — append one bullet to the inbox

Args:

```json
{ "text": "security: token logged in plaintext — src/auth.rs" }
```

Result:

```json
{ "path": "specs/inbox.md", "created": false, "item-count": 4 }
```

The append, the creation and `item-count` are `ductus append-inbox --help`'s. A new file starts from `framework/templates/project/inbox.md` when that file exists on disk (the framework source repo), else a bare `# Inbox` heading. Embedded newlines in `text` are rejected as an operational error (structure injection), matching `append-task`'s single-line rule.

### `derive-routing-candidates` — the homes proposed work could already have

Args:

```json
{ "description": "report a stale review on a done spec from the check-artifacts family", "routed-by": null }
```

Result:

```json
{
  "description": "report a stale review on a done spec from the check-artifacts family",
  "candidates": [
    {
      "route": "scenario",
      "source": "runtime-work",
      "target": "022-deterministic-runtime",
      "path": "specs/022-deterministic-runtime",
      "status": "in-progress",
      "reopens": false,
      "reason": "names the primitive `check-artifacts`; this spec's plan claims `runtime/`"
    }
  ],
  "sources-examined": ["path-claim", "runtime-work", "rule-surface", "spec-corpus"],
  "skipped": [],
  "gate-required": true,
  "derivation-incomplete": false
}
```

The deterministic half of `/{project}:specify`'s routing gate, run **before** `create-feature` writes anything (scenario `specify-routes-before-scaffolding`; requiring spec [017 — Derive, Don't Ask](../017-derive-dont-ask/spec.md) AC26). The four sources, in result precedence order, are `ductus derive-routing-candidates --help`'s. `path-claim` (scenario `routing-ranks-by-claimed-path`) reads the description's paths through `check_artifacts::candidate_paths`, the acceptance-criterion path grammar of 045's data model, after `line_citations::strip`, and matches each against every plan's entries through `read_plan_affected` and `compute_review_scope::entry_pattern`, so it and `compute-review-scope` agree on what an entry names. `runtime-work` takes a primitive from the parser's `PRIMITIVE_NAMES`, or a path under `runtime/`, and resolves to the lowest-numbered feature whose `plan.md` lists a `runtime/` path under `## Affected Files`, read through `compute_review_scope::read_plan_affected`. `rule-surface` sets the `-backend` / `-frontend` / `-cross` suffix aside and resolves directories as `discover-rule-files` does. A later source omits a spec an earlier one offered. `named-paths` and `unclaimed-paths` are absent when empty.

Advisory matching, the candidate fields, the examined-or-skipped invariant and `routed-by` are `ductus derive-routing-candidates --help`'s. Tokens are lowercased alphanumerics of four or more characters, minus a short stopword list; `route` is drawn from the `routeInboxItem` vocabulary and `spec` is never a candidate; the runtime-work signal with no derivable home is a skip. `description` carries a `title` alias and is echoed in the result, and only an empty one is an operational error.

Under `BE-COMPAT-001` task 62's change is breaking: `path-claim` is a new value of a candidate's `source` and of `sources-examined`, response values the data model does not document as open, so it shipped at a minor version, 0.65.0 (§Versioning of these schemas; `runtime/CHANGELOG.md`, `[0.65.0]`); `named-paths` and `unclaimed-paths`, and `routeInboxItem`'s `unclaimed-paths`, are additive.

### `routeInboxItem` — `candidates` request field (addendum)

The request gains an optional `candidates` array carrying `derive-routing-candidates`' output, and an optional `unclaimed-paths` array carrying its paths no plan claims, each `skip_serializing_if` empty so the `/{project}:groom` payload is byte-unchanged. This keeps **one** routing point: `/{project}:specify` sends the proposed feature description as `item-text` with its derived candidates, so work arriving through conversation is routed by the same tree as work arriving through the inbox. Two routing rules that could disagree is the drift the scenario was written against. `item-text` falls back to the `description` key on the specify path, so neither entry point needs a second context key for the same value. The router treats candidates as evidence to weigh, never as a decision already made.

### `remove-inbox-item` — remove one bullet from the inbox

Args:

```json
{ "item": "security: token logged in plaintext — src/auth.rs" }
```

Result:

```json
{ "path": "specs/inbox.md", "removed": true, "remaining-count": 3 }
```

The complement of `append-inbox` and the deterministic surface behind `/ductus:groom`'s per-item removal (step 9). Removal, the `removed: false` outcome and `remaining-count` are `ductus remove-inbox-item --help`'s. Matching strips the `-` bullet marker and an optional `[ ]`/`[x]` checkbox through the shared bullet grammar, comment/fence-aware as `append-inbox`'s scan is, so a `-` line inside an HTML comment is neither counted nor removable. Every run of blank lines in the file is collapsed to one, leading and trailing blanks are trimmed, and the file ends in a single newline. Embedded newlines in `item` are rejected (single-line rule).

## Extension-point schemas (initial release)

The three initial-release single-shot extension points, plus the follow-on points: `askClarifyQuestion` and `routeInboxItem`, whose typed shapes ship ahead of their scenarios per the extension-request-hygiene scenario; `verifyCriteria`, which ships with the implement-completion-gate scenario and, since 066's task 27, is sent by `/ductus:review`'s criteria step (its step 7.2) as its criterion-verification seam; `performReview`, `/ductus:review`'s five passes, one single-shot request each; `routeFold`, `/ductus:fold`'s body-edit-or-scenario decision (spec 051); and `registerService`, `/ductus:link`'s registration step (scenario [link-registration-is-an-extension-point](scenarios/link-registration-is-an-extension-point.md)). Each has request and response payload schemas; the runtime validates incoming responses against these and emits `error: schema-mismatch` on failure. An extension identifier outside this closed set is an `error: unknown-extension` at request-build time — never a raw walker-context dump. In every request that carries legacy-compat context fields after its typed prefix (`writeCode`, `writeSpecBody`, `performReview`), walker-internal accumulator keys (prior `llm:*` response echoes, the accumulated `findings` and `observations` arrays, and the walker's own `walker:` keys) are filtered out; primitive results threaded through the context (`scope`, `diff-base`, `selected`, `rules-dir`, `notices`, …) pass through. A list the walker read back from a file-form result's list file is left out of that tail, as the primitive's file form left it out, so the tail carries each result's counts, but `form` and `lists-file` as the walk's last result left them, and a restored list reaches a request only through the typed prefix; a list file that cannot be read halts the walk at that primitive's step with `lists-file-unreadable` (spec 080).

### Request bodies past the read size

A request is held to `[artifacts] read-size-bytes` (`BE-PAYLOAD-001`), the size a primitive's result is held to, read by the one reader they share: a request exactly at it fits, and the bound is on the whole serialized request, legacy tail included. A malformed read size halts the walk at the request, as it halts every reader of the setting, whether or not a body was read. A request that fits is sent whole, as the sections below show it, with none of the fields this section adds. Past it the request is bounded in two steps, and the second runs only if the request is still past the read size after the first.

**Bodies.** Each file body is dropped and each file the request names by a repo-relative path is one the host reads itself: `content-form` is `"path"`, every body field is absent, and the paths are `spec-path`, `target-path`, `template-path` and `existing-path`, a `scope-files`, `rule-files` or `plan-relevant-files` entry's `path`. A host reads an absent body beside `content-form: "path"` as a body left to read, never as an empty file; an empty file is `""` inline. A body the runtime could not read (a missing file, a path outside the project) is never bounded: the request sends what it sends inline, with no path to a file the host would not find, and one with no body to read stays as it is. The form writes no file: the host reads the project's own, by a path the runtime's containment check (`BE-INPUT-004`) already read; `writeCode`'s secret-exfiltration refusal runs before any bounding, so a refused path is never named.

**Lists.** The lists that grow with entries rather than with a file's size move to one file: each non-empty list the request carries from its point's set below, and the whole legacy context tail, which is the primitive results and seeded values behind the typed fields. The file is `.ductus/results/exec-request/{extension point}/{sha256}.json`, written as a primitive's list file is (`.ductus/results/` ignores itself), an object holding each moved list under its own key and the tail under `legacy-context`. The request keeps `{list}-count` for each moved list, `legacy-context-count`, the number of tail keys, for the tail, and `request-lists-file`, the file's path from the project root, which is also how a host knows the request took this form. A list file that cannot be written halts the walk with `request-lists-unwritable`. What stays inline is the typed fields no list owns (`pass`, `rule`, `question`, `task`, `routes`, `fold-target`, `target-status`, and `registerService`'s `alias`, `repo`, `path`, `description` and `missing`), so a host decides with them without reading the file. A request with no non-empty list and no tail is still past the read size if a scalar or an object no list owns is: no request can be made smaller by moving what it does not hold.

The marker names are `content-form` and `request-lists-file`, never `form` or `lists-file`, because the legacy tail a request may carry holds a primitive result's `form` and `lists-file` as the walk's last result left them, and a host could take either for this request's.

| Extension point | Bodies | Lists moved past the bound |
| --- | --- | --- |
| `writeCode` | `plan-relevant-files[].content` | `constitution-excerpts`, `plan-relevant-files`, `gitignore-unchecked`, `write-boundary`, the tail |
| `writeSpecBody` | `template-content`, `existing-content` (`existing-path` names the file the section is read from), and a fold's `target-content` (`target-path`) | the tail |
| `performReview` | `scope-files[].content`, `rule-files[].content` (each `rule-files` entry names its `path` in this form) | `scope-files`, `rule-files`, `loaded-rule-files`, `disabled-rules`, `passes-run`, `unexaminable`, the tail |
| `assessSpecQuality` | `spec-content` | `loaded-rule-files`, `disabled-rules` |
| `askClarifyQuestion` | `spec-content` | none |
| `routeFold` | `spec-content`, `target-content` | `scenarios`, `target-sections` |
| `verifyCriteria` | `spec-content` | `criteria` |
| `routeInboxItem` | none | `available-specs`, `candidates`, `unclaimed-paths`, `unread-specs` |
| `registerService` | none | `registered` |

### `assessSpecQuality`

Used by `/ductus:analyze`'s per-rule Verification reads.

One request carries one rule. The exec walker sends one per loaded rule of the asking step's tier — step 11 asks about MUST-tier rules, step 12 about SHOULD-tier ones — so each rule is asked about once (spec 060), save a rule whose stored verdict is current, which is reused and not asked about (spec 082; `split_reused` in `runtime/src/interpreter/mod.rs`). `rule.severity` is the tier the rule's Statement states through its RFC 2119 keyword, MUST winning when a Statement carries both; the step's prose only selects which rules it asks about. The walker evaluates no Verification trigger: the host judges whether the rule's trigger fires against the spec, and answers `passed: true` with a `null` finding when it does not. A rule with no keyword or no Verification is never sent, and is recorded under `rule-assessments-not-checked` instead. The walk loads its rules, and the feature's stored verdicts and departure entries, at its first assessment step; a project config that cannot be read or parsed, or a feature that leaves the project, halts the walk there, naming why, never reading as a feature with no record (`CFG-ENV-008`).

The walker sends at most one request per loaded rule of the step's tier, none for a rule whose stored verdict is current (spec 060 counted 192 rule sections on 2026-09-26; the shipped files hold more now), so `spec-content` is the field the bound exists for. The request is bounded as §Request bodies past the read size states, and the host reads `spec-path` when `content-form` is `"path"`.

`loaded-rule-files` lists the basenames of the rule files the walk loaded, in its `rule-files` order; a listed file it could not read is absent, so the list names exactly the files whose rules the walk assessed. A Verification that yields a case "where `{file}` is also loaded" (`specs/008-security-rules/data-model.md` §Verification phrasing item 6) yields it only when `{file}` is in the list; a file it names that the list lacks, and a request carrying no list, which a runtime predating the field sends, make the condition false, so the yielding rule keeps the case (spec 060, scenario `an-assessment-sees-the-loaded-rule-files`).

`disabled-rules` lists the rules a `[[review.disabled-rules]]` entry stands down, sorted, and is absent when none (spec 025, AC12): the walk asks about none of them, and a case a rule hands to one, or to a rule of a file `loaded-rule-files` lacks because an entry disabled it, is judged under the handing rule wherever its own Statement covers it.

`rule.statement` is the rule's Statement, its first block quote with the `>` markers stripped and the lines joined, and `rule.verification` runs from the rule's `**Verification:**` marker to its next `**Field:**` line or heading, every block between included: a wrapped paragraph is joined with single spaces, while a table, a list or a fenced block keeps its line breaks, so `BE-API-001`'s header table, set after the Verification's first blank line, arrives. A Verification may point at the Statement ("the Statement's allowlist", "all four requirements"), and an exec-path host resolves it only from this field, as a markdown-only host does from the rule file (spec 060, scenario `an-assessment-sees-the-rule-it-asks-about`).

Request payload:

```json
{
  "spec-path": "specs/022-deterministic-runtime/spec.md",
  "spec-content": "...full spec text...",
  "rule": {
    "id": "QUAL-CLARITY-001",
    "statement": "Acceptance criteria MUST be concrete and testable.",
    "verification": "Acceptance criteria are concrete and testable",
    "severity": "must"
  },
  "loaded-rule-files": ["configuration-cross.md", "quality-cross.md"]
}
```

Response payload:

```json
{
  "passed": false,
  "finding": {
    "severity": "must",
    "rule-id": "QUAL-CLARITY-001",
    "location": { "section": "Acceptance Criteria", "line": 213 },
    "message": "Acceptance criterion 8 ('parses cleanly') is not testable as written..."
  }
}
```

When `passed: true`, `finding` is `null`.

The response carries an optional `addressed-by` (`"<path>#<Heading>"`) beside `passed` and `finding` (spec 082). With `passed: true` it makes the verdict `addressed`, citing the design subject and heading that addresses the rule, which `write-analysis` stores only when the citation resolves; without it a `passed: true` is a rule that did not fire, so a host that sends none records the walk it recorded before spec 082. A `passed: false` is a finding whose `message` and `location.section` the walk keeps as the rule's verdict. For a rule the spec's departure entry names, the walk records `{verdict: waived}` for any fired answer (`passed: false`, or `passed: true` with `addressed-by`) and nothing for a plain pass; `write-analysis` fills the rest from the entry ([073 — Decided rule departures are recorded](../073-decided-rule-departures-are-recorded/spec.md)).

The walker asks about a rule only when the feature's stored verdict for it is not current: the request for a rule whose verdict is current is not sent, its stored finding counts in its tier, and the stream says how many verdicts were reused ([082](../082-rule-assessments-converge-across-runs/spec.md)). A rule owed a judgment against the sections changed since its verdict is asked about with the request unchanged, and a finding at a section unchanged since its not-fired or `addressed` verdict counts in no tier. On the interactive path `discover-rule-files` called with `all`, `rules` and `feature` returns the same decision as a `verdicts` block, whose fields [082's data model](../082-rule-assessments-converge-across-runs/data-model.md) states.

### `writeCode`

Used by `/ductus:implement`'s per-task work step.

`plan-relevant-files[].content`, and the lists the request carries, are bounded as §Request bodies past the read size states; the path form names each file by the `path` the builder contained. `plan.md` is read only from a feature directory that stays in the project, with no link beneath it leaving it; one that does halts the walk with `path-outside-project` naming it, the refusal an Affected Files entry leaving the project already gets.

Request payload:

```json
{
  "constitution-excerpts": ["..."],
  "constitution-excerpts-unexaminable": ["anchor-unresolved: §spec-phase"],
  "plan-relevant-files": [
    { "path": "runtime/src/primitives/read_spec.rs", "content": "..." },
    { "path": "runtime/src/schema/spec.rs", "content": "..." }
  ],
  "gitignore-unchecked": ["gitignore-unreadable: runtime/.gitignore"],
  "write-boundary": [
    "runtime/**",
    "specs/022-deterministic-runtime/**"
  ],
  "task": {
    "number": "3",
    "heading": "Implement read-spec primitive",
    "subtasks": ["..."]
  }
}
```

`constitution-excerpts-unexaminable` carries one entry per cause the excerpt load could not examine — `command-file-missing: {name}`, `command-file-unreadable: {path}`, `command-file-outside-project: {path}` for a candidate leaving the project, which is never read (task 40), `constitution-unreadable: {path}`, `constitution-outside-project: {path}` for a constitution that is, or runs through, a link leaving the project, which is never read (task 41), or `anchor-unresolved: §{anchor}` for an anchor the command's `Reference:` line declares that the constitution does not define. The constitution resolves as `.ductus/constitution.md`, then `framework/constitution.md`, and `constitution-unreadable` names both when neither exists. It is **omitted from the wire when empty** (`skip_serializing_if`), so a payload whose anchors all resolved is byte-identical to one built before the field existed, and it sits inside the stable cache prefix (it does not vary between tasks in one walk). Without it, a host could not tell "no constitutional context applies" from "the context could not be loaded" (`QUAL-CLAIM-001`).

`gitignore-unchecked` names what the `.gitignore` layer of the secret guard could not check for the files `plan-relevant-files` sends (task 82): `no-work-tree` when the project lies in no work tree the runtime can open (no repository, a bare one, a work tree `core.worktree` moved, a configuration that does not parse), so no file was asked about; `gitignore-unreadable: {name}` for each `.gitignore` git reads for a sent file, in the directories from the work tree's root to the file's own, that exists and cannot be read, `name` being its path from the work tree's root, since libgit2 reads such a file (an unreadable mode, a dangling or looping link, a directory by that name) as holding no rule and answers "not ignored" without a word; and `query-failed: {path}` for a sent file whose ignore query errored, `path` as the plan spells it. Each file it names is still sent, since the secret patterns ran on it. It names only a file the request sends, sits in the stable prefix between `plan-relevant-files` and `write-boundary`, is **omitted from the wire when empty**, and carries no error text, which can name an absolute path.

`task-unexaminable` sits beside `task` and is **omitted from the wire when the task was found**: `no-feature: …` when the walk names no feature, `tasks-unreadable: {feature}` when `tasks.md` could not be read, and `task-not-found: {number} in {feature}` when `tasks.md` holds none by that number, and, when the walk seeds no number, `task-not-found: {feature} holds no task` when `tasks.md` holds none or `task-not-found: {feature} holds no incomplete task` when every task is complete (never the first task, which is not the one to implement). The `task` then carries the seeded `number` and an empty `heading` and `subtasks`, which without the field read as a task that genuinely has none (`QUAL-CLAIM-001`). The reason carries no error text, which can name an absolute path.

Response payload:

```json
{
  "edits": [
    {
      "path": "runtime/src/primitives/read_spec.rs",
      "action": "create",
      "content": "..."
    },
    {
      "path": "runtime/src/primitives/mod.rs",
      "action": "edit",
      "patch": "..."
    },
    {
      "path": "runtime/src/primitives/old.rs",
      "action": "delete"
    }
  ],
  "summary": "Implemented read-spec primitive..."
}
```

`action` is `create`, `edit` or `delete`. A `create` must carry `content` and an `edit` `patch` or `content`, while a `delete` needs neither; an edit missing what its action needs halts the walk with `error: invalid-edit`, naming the path, before any edit is applied, a check the schema alone cannot make since both fields are independently optional (`validate_write_code_edits` in `runtime/src/schema/extensions.rs`).

Every edit path must fall within the `write-boundary`; the runtime rejects out-of-boundary edits and surfaces an `error: out-of-boundary-edit` before applying any edit. On the exec path `write-boundary` is the union of the session-seeded value and `derive-boundary`'s directory-zone globs (see that primitive's entry above); the seeded value alone carries it only until the derivation runs.

### `writeSpecBody`

Used by `/ductus:specify` and `/ductus:plan` at template-fill moments, and by `/ductus:fold`'s body-edit step (its step 6).

Request payload:

```json
{
  "template-path": "framework/templates/spec/spec.md",
  "template-content": "...",
  "section": "Motivation",
  "feature-description": "..."
}
```

`template-content`, `existing-content` and a fold's `target-content` are bounded (§Request bodies past the read size). In the path form those three are absent, `content-form` is `"path"`, `template-path` names the template the host reads, `existing-path` the file, from the project root, whose `section` the host reads, and `target-path` the upstream spec; `existing-path` appears only in that form and only for a section that was read, `target-path` only for an upstream spec that was read, and a template or upstream spec that was not read stays `""` with no path.

Response payload:

```json
{
  "content": "...filled-in section content...",
  "section": "Motivation"
}
```

When invoked from `/ductus:plan` to fill in plan sections, `template-path` points at the plan template and `section` enumerates the plan section to fill.

Field sourcing (extension-request-hygiene):

- `template-path` / `template-content` — resolved from the running command (`/ductus:plan` → the plan template, `/ductus:specify` → the spec template), trying `{specs-root}/templates/<file>` (the installed adopter layout) then `framework/templates/spec/<file>` (the framework source layout). Both are empty strings when no template exists on disk, or for `/ductus:fold`, which fills none.
- `section` — the section heading named by the step prose ("Fill the `<name>` section …"); empty when the step fills a whole body rather than one section (`/ductus:specify`). A fold's step names none: its `section` is the one step 4's `routeFold` answer named on the `body-edit` route, read from `llm:routeFold`, and empty on the `scenario` route or with no answer.
- `feature-description` — the `feature-description` walker-context key, seeded by the host from the slash command's `$ARGUMENTS` (session file or `key=value` exec argument); empty when the host seeds none.
- `existing-content` — the named section's current body from the file the running command owns (`/ductus:plan` reads `plan.md`, `/ductus:specify` reads `spec.md`, `/ductus:fold` the upstream spec's `spec.md` — selected by command, never by fallback order); omitted when the file or section is absent or empty, and on a fold whose spec names no upstream or one leaving the project.
- `fold-target` / `target-content` — `/ductus:fold` alone, absent for every other command: the upstream feature the branch-scoped spec's own `folds-into` names, never a context key, and that spec's `spec.md`, whole, read contained as `routeFold`'s `target-content` is (`BE-INPUT-004`); `""` for a target the spec does not name or a file that was not read.

### `performReview`

Used by `/ductus:review`'s five passes, one single-shot request per pass: `security`, `reuse`, `quality`, `efficiency`, `simplicity`.

Request payload:

```json
{
  "scope-files": [
    { "path": "runtime/src/main.rs", "content": "..." }
  ],
  "rule-files": [
    { "name": "security-backend.md", "content": "..." }
  ],
  "pass": "security",
  "loaded-rule-files": [
    { "name": "security-backend.md", "pass": "security" },
    { "name": "quality-cross.md", "pass": "quality" }
  ],
  "disabled-rules": ["BE-METRIC-001"],
  "re-enabled": { "rule-files": [], "rules": ["BE-LOG-002"], "paths": ["runtime/src/main.rs"] },
  "passes-run": ["security", "reuse", "quality", "efficiency", "simplicity"]
}
```

`scope-files` is every in-scope file the runtime could read, from `compute-review-scope`'s `scope`: read whole even when that result was past the read size, since the walker reads the lists back from its list file at that step. A path that is missing or unreadable is skipped; one that leaves the project is never read and is named in `unexaminable` (below). `scope-files` leads as the cache-stable prefix, since it is identical across the passes of one run. `rule-files` is the loaded rule files that apply to this pass (`security-*.md` to `security`, `performance-*.md` to `efficiency`, every other file to `quality`; `reuse` and `simplicity` carry none), each with its `name` and `content`. `loaded-rule-files` names every loaded file with the pass that applies it, and `passes-run` the passes this walk runs, which the security pass needs to apply a rule's **Not flagged:** routing: a load condition is judged against the loaded names, and a finding stays with the yielding rule when the owner's file is not loaded or its pass is not in `passes-run` (spec 020, scenario `review-reports-a-defect-under-its-owner`). The legacy context fields follow the typed prefix, as for `writeCode`, with the walker-internal and restored keys filtered out.

`disabled-rules` names the rules no pass judges, absent when none (spec 025, AC11 and AC12). `re-enabled` is `compute-review-scope`'s block, the same in every pass and absent when none (AC23): a pass reads its `paths` only when its own rule files hold a re-enabled rule or file, and judges them against those rules alone, while `scope-files` stays the cache-stable prefix.

`unexaminable` follows `passes-run` and names each `scope` or rule-file path that leaves the project (a climbing or absolute path, or a link out), by path: `scope-outside-project: {path}` and `rule-file-outside-project: {path}`, the latter naming the path under the rule directory, in every pass's request. It is omitted from the wire when empty, as `constitution-excerpts-unexaminable` is, so a pass cannot read a scope with files missing from it as the whole scope (`QUAL-CLAIM-001`; the owner's 2026-11-17 containment decision).

**Past the read size** the request is bounded as §Request bodies past the read size states. Each `scope-files` entry is then `{ "path": "..." }` and each `rule-files` entry `{ "name": "...", "path": "..." }`, with `path` the file under the rule directory; every in-scope file is still named, in the lists file when the lists move.

Response payload:

```json
{
  "findings": [],
  "observations": [
    { "text": "...", "path": "runtime/src/main.rs", "contract-break": false, "real-bug": false }
  ]
}
```

`findings` flow into `write-review`'s `findings` input, and `observations` (empty when a host sends none) into its `observations` input; the walker accumulates both across the passes. An observation carries no disposition: the walker records every one undispositioned (spec 058).

### `askClarifyQuestion` (follow-on)

Reserved by the [clarify-command-acceleration](scenarios/clarify-command-acceleration.md) scenario; the typed request builder ships ahead of it ([extension-request-hygiene](scenarios/extension-request-hygiene.md)) so the point never falls back to a raw context dump. One host-mediated request/response round trip per open question.

Request payload:

```json
{
  "spec-path": "specs/022-deterministic-runtime/spec.md",
  "spec-content": "...full spec text...",
  "question": {
    "text": "Should retries back off exponentially or linearly?",
    "section": "Open Questions"
  }
}
```

`spec-content` is bounded (§Request bodies past the read size). `question.section` is optional and omitted when the walker cannot attribute the question to a section. The question comes from an explicit `question` walker-context value when present, else the first entry of `read-spec`'s merged `open-questions` result. A feature-targeted clarify walk asks one per entry of `open-questions` and then one per entry of `scenario-open-questions`, whose request's `question.scenario-path` names the scenario file holding it, the entry's `file` in `scenarios/` beside `spec-path`, never one rebuilt from the slug, the file whose `## Resolved Questions` takes its answer; a spec-body question omits it (046, AC33). On a branch that stops (the protocol section's **Clarify branches**) it asks the `scenario-open-questions` alone. A scenario-targeted walk asks its own scenario's open questions alone, read from the session's `scenario-path` with the parse `read-spec`'s scenario scan uses, each naming that file as `question.scenario-path`; a `scenario-path` that is missing, not a file directly in the targeted feature's `scenarios/`, or unreadable halts the walk before step 6 asks anything with `scenario-unreadable`, and one that leaves the project with `path-outside-project`, so it never reads as a scenario with no open question (task 69).

**Exec-path scope** (scenario [coverage-residue-cleanup](scenarios/coverage-residue-cleanup.md)): `ductus exec clarify` no-ops clarify steps 7–8, spec-wide passes with no extension marker that must run even when this loop makes no round trip; a host driving exec performs them itself, as `clarify.md`'s Instructions preamble states.

Response payload:

```json
{ "answer": "Exponential, capped at 60s." }
```

The answer is the user's resolution verbatim; applying it to the spec body, or to the scenario `scenario-path` names, remains LLM work per the clarify scenario: the walker writes no answer.

### `routeInboxItem` (follow-on)

Reserved by the [groom-command-acceleration](scenarios/groom-command-acceleration.md) scenario; typed builder ships ahead of it. Kept deliberately minimal: the item under decision, the closed route vocabulary (the groom decision tree's leaves, in walk order), and the specs the router may match — enough to make the routing decision without a walker-context dump.

Request payload:

```json
{
  "item-text": "Bug: retry loop never backs off",
  "routes": ["rule", "spec", "scenario", "chore", "discard"],
  "available-specs": [
    { "feature": "021-webhook-delivery", "status": "done" },
    { "feature": "022-deterministic-runtime", "status": "in-progress" }
  ]
}
```

`item-text` comes from the `item-text` walker-context key (seeded per inbox item by the groom walk); `available-specs` is scanned from the spec root (every feature directory, sequential or branch-scoped, in corpus order, with each spec's frontmatter `status` — status tells the router whether a scenario route may reopen a `done` target (it does only when the route leaves owed work, spec 084); empty status means the spec file was unreadable, or is a link leaving the project, which is never read). `unread-specs` names each feature directory whose name is not UTF-8, lossily and in corpus order: its spec was not read, and it is no target (task 79); absent when none. The request is bounded as §Request bodies past the read size states: it carries no body, and past the bound `available-specs`, `candidates`, `unclaimed-paths` and `unread-specs` move to the lists file. A spec root that is, or runs through, a link leaving the project halts the walk with `path-outside-project`, as `scenarios` does for `routeFold`.

Response payload:

```json
{
  "route": "scenario",
  "feature": "021-webhook-delivery",
  "reason": "Durable edge case the spec covers at a high level."
}
```

`route` is one of the request's `routes` vocabulary (closed set — anything else is a schema mismatch); `feature` is present when the route targets an existing spec; `reason` is optional prose the host may surface in the per-item confirmation prompt.

### `routeFold` (follow-on)

Introduced by [051-branch-scoped-spec-numbering](../051-branch-scoped-spec-numbering/spec.md): `/ductus:fold` asks, per branch-scoped spec, what shape its content takes in the upstream spec it folds into. **Deliberately not `routeInboxItem`.** That point's vocabulary is a closed five-route set answering *where in the corpus does this work belong*; a fold has already been told where — its `folds-into` names the destination — and is asking only what shape the content takes on arrival. Widening the inbox vocabulary to cover it would break the closedness its other callers depend on.

Request payload:

```json
{
  "feature": "1234.1-retry-budget",
  "spec-content": "...full spec text of the branch-scoped spec...",
  "scenarios": [
    { "slug": "backoff-ceiling", "section": "Retry policy" }
  ],
  "fold-target": "021-webhook-delivery",
  "target-content": "...full spec text of the upstream spec...",
  "target-status": "done",
  "target-sections": ["Motivation", "Retry policy", "Acceptance Criteria"],
  "routes": ["body-edit", "scenario"]
}
```

`spec-content` and `target-content` are bounded (§Request bodies past the read size). In the path form `spec-path` (`{specs-root}/{feature}/spec.md`) and `target-path` (the upstream's `spec.md`) name the files the host reads, and `scenarios` and `target-sections` can move to the lists file; `target-status` stays inline. A body not read stays `""`, with no path: a spec whose `folds-into` names no readable upstream sends `target-content: ""` in both forms. The `scenarios` directory is listed only when it stays in the project (one that does not halts the walk with `path-outside-project`). One it cannot list whole halts the walk with `scenarios-unlistable`, naming it, rather than route and retire scenarios it never read: a directory that refuses a listing, or an entry the directory read could not return (task 81). A scenario file that is a link leaving it is a detail-less entry, its `section` never read.

`target-content` is present inline (`""` when unread, and `target-path` in its place in the path form once read), and `target-sections` and `scenarios` are omitted when empty. The document is sent because "which section" is unanswerable without the document: `target-sections` is the closed vocabulary a `body-edit` route names, so the router picks a heading the file actually has rather than inventing one. `target-status` drives the guarded `done` → `in-progress` reopen the fold performs, which it makes only when the fold leaves the upstream spec owed work (spec 084). `scenarios` lists what the source spec carries; those cross over on *either* route — the route decides the body's shape, never its scenarios'.

Response payload:

```json
{
  "route": "scenario",
  "scenario": "backoff-ceiling",
  "reason": "A durable behavioral split, not a clarification of the existing policy."
}
```

`route` is one of the request's `routes` vocabulary (closed set — anything else is a schema mismatch). Exactly one of `section` (on `body-edit`) and `scenario` (on `scenario`) is meaningful; both are optional in the schema rather than modelled as a sum type, because a missing field on the chosen arm is something the *command* surfaces to the operator at its confirmation prompt rather than a deserialization failure. `reason` is optional prose the host may surface at that prompt, which is where the routing is approved before any write.

Under `ductus exec` the answer also decides step 6: the walker asks `writeSpecBody` only when `route` is `body-edit`, and otherwise skips the step with a `progress` envelope saying so. Steps 7 to 13 are host responsibility in `framework/commands/fold.md`, since the walker can bind neither the upstream spec nor one scenario after another, so an exec fold dispatches only steps 1 and 3 and writes nothing: the host performs each write, the directory's retirement last (022 task 75).

### `registerService` (follow-on)

Introduced by the [link-registration-is-an-extension-point](scenarios/link-registration-is-an-extension-point.md) scenario: `/ductus:link`'s step 2, one round trip in which the host prompts for each field the request names in `missing`, validates every field as `link.md`'s **Validation** states, and answers with all of them.

Request payload:

```json
{
  "alias": "api",
  "missing": ["repo", "path", "description"],
  "registered": [
    { "alias": "web", "repo": "https://github.com/acme/web" }
  ]
}
```

`alias`, `repo`, `path` and `description` are the walk's `alias=`, `repo=`, `path=` and `description=` arguments, each absent when the walk was given none and then named in `missing`, in that order; the walker refuses a positional argument with `invalid-argument`, and `--list` has no exec form. A walk of `link` is seeded with no session target, which `link.md` does not take, so a target's `path`, the spec directory, is never sent as the checkout. `registered` is every entry `[services]` holds, in alias order, read through the registry's one reader, so a config it refuses halts the walk at this request, naming the file. The request carries no body; past the read size `registered` moves to the lists file (§Request bodies past the read size).

Response payload:

```json
{
  "alias": "api",
  "repo": "https://github.com/acme/api",
  "path": "../api",
  "description": "owns the data models"
}
```

`description` is optional. The walker passes the four fields, and nothing from its context, to `register-service` (spec 030's scenario `registration-writes-through-a-primitive`), whose result joins the context; a registration it refuses, an alias already registered or a field its rules reject, halts the walk at the step with `primitive-failure`, nothing written. A registration's warnings, such as a repo another alias already names, never refuse it: the walker emits one `progress` envelope per `register-service` warning, with `primitive: register-service` and the step, before the walk goes on (the agent's recommendation, adopted by the operator, 2026-11-29). A walk that reaches its end has written the `[services.<alias>]` block.

### `verifyCriteria` (follow-on)

Introduced by the [implement-completion-gate](scenarios/implement-completion-gate.md) scenario, and since 066's task 27 (its scenario `criteria-are-verified-in-review`) sent by `/ductus:review`'s criteria step, its step 7.2, rather than `/ductus:implement`'s completion gate: one request carrying every acceptance criterion, whatever the review's window holds, and the LLM judges each criterion against the code — the verification stays semantic while the checkbox flips stay mechanical. Each verdict drives one `mark-criterion` call setting its checkbox to the verdict, ticked when met and unticked when not, except that on a `done` spec a ticked criterion judged not met changes only once the owner says which side is correct, and `ductus exec`'s walk, with nobody to ask, leaves it (spec 084); on `ductus exec` the verdicts are `write-review`'s `criteria`; never batch-marked.

Request payload:

```json
{
  "spec-path": "specs/022-deterministic-runtime/spec.md",
  "spec-content": "...full spec text...",
  "criteria": [
    { "index": 0, "text": "`ductus exec implement` walks the procedure to completion.", "checked": false },
    { "index": 1, "text": "Out-of-boundary edits are rejected.", "checked": false }
  ]
}
```

`spec-content` and `criteria` are bounded (§Request bodies past the read size). `criteria` mirrors `read-spec`'s merged `acceptance-criteria` result in body order; `index` is the 0-based position `mark-criterion` addresses (the two share the same comment/fence-aware section walker, so index N here is the checkbox `mark-criterion` flips at N).

Response payload:

```json
{
  "results": [
    { "index": 0, "met": true },
    { "index": 1, "met": false, "note": "boundary rejection has no covering test yet" }
  ]
}
```

`results` carries one verdict per criterion. `note` is optional prose surfaced in the completion report — a failing criterion's note explains the failure; a criterion with no verdict is not marked and stays unjudged, which keeps a review owed.

## Versioning of these schemas

Schemas evolve in lockstep with the runtime binary per §runtime-boundary's lockstep-versioning rule. A breaking schema change increments the runtime's compatibility version: the major version from 1.0 on, and the minor version before it, since a `^0.y.z` requirement accepts only `0.y` releases (the Cargo Book, *Specifying Dependencies*, Caret requirements). 0.53.0's removal of result fields was a minor bump for that reason. Hosts integrating against the JSON protocol pin a runtime version; mismatches are surfaced by `error` envelopes that carry `runtime-version`, per the resolved Versioning Enforcement question in the spec.

## Notes

- A path in a request/response payload is repo-relative (use `/` separators on all platforms), except in three kinds. A staging path is absolute and strictly inside a temporary directory, as plan §Path arguments states: `fetch-archive`'s destination and the `path` it returns, `extract-archive`'s archive and destination and the `dest` it returns, and an `apply-manifest` `source-root` that names a staging directory. `resolve-constitutions` echoes a registered checkout's `path` exactly as the config writes it. The `path` `merge-managed-block` and `merge-permissions` echo is absolute, and `merge-permissions`' `directories-added` names the absolute directories a canonical call appended to `permissions.additionalDirectories`, in the platform's own separators, since that setting holds absolute paths (spec 080).
- All timestamps are ISO-8601 UTC strings.
- All commit shas are 40-character lowercase hex strings, except the empty string a field documents for no commit (`derive-boundary`'s `first-commit` and `current-head`, `check-stuck`'s `since-sha`).
- Unknown JSON fields in incoming envelopes are ignored. Unknown fields in outgoing envelopes are not emitted (forward-compatibility is reserved for future spec evolution, not stowaway fields).

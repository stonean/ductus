# 063 — Oversized artifacts warn with a fix Plan

Implements [063 — Oversized artifacts warn with a fix](spec.md).

## Overview

One new runtime primitive, `check-artifact-size`, which writes nothing but a list file past the read size, measures a feature's subject artifacts against a configured threshold and returns, for each one over it, its size, read-page count, the fixes for its kind with each fix's effect on a `done` spec, and a rendered warning. `/clarify`, `/plan` and `/analyze` each gain one step that invokes it. The first two show the warnings and never gate on them; `/analyze` records each as an advisory finding in a new `artifact-size` family, and the primitive tells it which of those a stored waiver still covers. The threshold is a new `[artifacts] read-size-bytes` key, documented in `docs/configuration.md` and in the bootstrap's configuration schema. `/plan`'s guidance stops placing code snippets in plans.

## Technical Decisions

### A standalone primitive, called by three commands

The check is its own primitive rather than a further `check-artifacts` family. A numbered step dispatches exactly one primitive, so a step naming two is a parse error (`runtime/src/parser/mod.rs`, module docs and the two-primitive rejection). `check-artifacts` takes only `feature` and runs all of its families together (`CheckArtifactsArgs` in `runtime/src/schema/primitives.rs`), so `/clarify` and `/plan` could only reach a family inside it by also running the others, which do not belong in their output. A standalone primitive serves all three commands from one implementation, and `/analyze` already composes a separately invoked primitive into its findings: step 16 invokes `prune-plan` and records its output as the `plan-record` advisory family (`framework/commands/analyze.md`, step 16).

The primitive writes no artifact it measures. Its one write is the list file below, past the read size, under `.ductus/results/`, which ignores itself, so no command gains a write to a tracked file and no gate is added.

### Subjects, absence, and readability

The subjects are `spec.md`, `plan.md`, `tasks.md`, `data-model.md`, and every `*.md` directly under `scenarios/`, listed in the shared scenario ordering (case-insensitive, raw-byte tiebreak) that `/clarify`'s scenario report already uses. `research.md`, `review.md`, `analysis.md` and any file the project added are never examined.

The `feature` argument comes from the host, so it goes through `validate_feature_argument` before any subject is opened — the `BE-INPUT-004` check every primitive taking a host-supplied path runs (022's plan, *Path arguments: a lexical screen, then canonical containment*). It refuses a name that is empty, absolute or carries `..`, then canonicalizes the feature directory and refuses it unless it lies inside the project root by whole components, and refuses the call when any symlink inside the directory resolves outside the project, so no subject is read through a link that leaves it (022's scenario `a-path-argument-resolves-inside-its-base`).

A subject that does not exist is skipped with no entry (AC15): at `draft` a missing `plan.md` is a state, and `check-artifacts`' completeness family already judges a missing artifact where its status requires one. A subject that exists but cannot be opened for reading is listed under `skipped` with the reason `artifact-unreadable` (AC11), the same reason and the same could-not-be-read class `check-artifacts` and `write-analysis` already use (`runtime/src/schema/primitives.rs`, the closed reason set on the unexamined-by-reason field), so `/analyze` counts it as unexamined and restricts decision expiry exactly as it does for its other unreadable targets. An unreadable `scenarios/` directory is one `skipped` entry for the directory.

### Size is the file's length on disk

The size is the file's metadata length after the open succeeds, with no read of its content and no normalization (AC16). That is the number of bytes an agent's reader receives, CRLF and multi-byte characters included, and it costs one stat per file rather than a read of a data model as large as 022's `specs/022-deterministic-runtime/data-model.md`, 117,747 bytes on 2026-10-04.

### Read-page count and the reporting line

The read-page count is the size divided by the threshold, rounded up, with a floor of one. A subject is reported when its count is two or more, which is exactly when its size exceeds the threshold, so a file at the threshold is not reported and one byte over it is (AC16).

### The threshold: `[artifacts] read-size-bytes`

The threshold is read from a new `[artifacts]` section of `.ductus/config.toml`, key `read-size-bytes`, default 50,000 (AC4). The section is named for what it governs, spec artifacts, rather than for one command, because three commands read it; the unit is in the key name because the value is a bare integer. The default and the valid range's one bound are named constants side by side in the primitive, `DEFAULT_READ_SIZE_BYTES` (50,000) and `MIN_READ_SIZE_BYTES` (1), so the range is stated once (`CFG-CONST-003`, `CFG-CONST-004`). There is no maximum: a host's read cap has no known ceiling.

The file is located through `paths::resolve_config` (`runtime/src/schema/paths.rs`), the same newest-wins ladder (`.ductus/` → `.govern/` → legacy root) every config reader uses, and the key is held as a raw `toml::Value` so a wrong type is reported rather than failing the parse, as `discover-rule-files` does for `[rules] surfaces` (`runtime/src/primitives/discover_rule_files.rs`, `load_ductus_toml` and `RulesSection`). The result names the threshold's source:

- **default** — the key is unset, or the config file is absent.
- **config** — a positive integer was read and used.

Any other value halts (AC5). A string, a fraction, a boolean or an array does not parse as a whole number (`CFG-ENV-008`); zero or a negative parses but falls below `MIN_READ_SIZE_BYTES` (`CFG-ENV-005`, which covers a ranged value from any source, this file-based key included). Both, and an `artifacts` that is not a table, fail with `PrimitiveError::InvalidReadSize`, which names the setting, the value as TOML renders it (flattened to one line, so committed config cannot forge a second line in the message), the file, and the accepted form. The default never stands in for a value the project set, so every command that invokes the primitive halts on it, as it does on an unparseable config file. An invalid value ran at the default with a notice until the owner's 2026-10-19 decision that `CFG-ENV-008` stands, which the scenario [an invalid threshold fails fast](scenarios/an-invalid-threshold-fails-fast.md) records.

That change is **breaking** under `BE-COMPAT-001`: the `check-artifact-size` result loses `threshold.rejected` and the `invalid` member of `threshold.source`, and a configuration that used to return a result now returns an error. The runtime is pre-1.0, where Cargo's reading of SemVer makes the minor version the compatibility boundary (a `^0.y.z` requirement accepts only `0.y` releases; the Cargo Book, *Specifying Dependencies*, Caret requirements), so the release that carries it is a minor bump, as 0.53.0's removal of `write-review` and `compute-review-scope` result fields was (`runtime/CHANGELOG.md`, 0.53.0, Removed). Every consumer of the result — the three command sources and the exec walker's analyze tally — ships in that same release (§runtime-boundary).

A config file that does not parse as TOML is an operational error, as it is for `discover-rule-files` and every other config reader: the project's configuration is broken for every command, and a size check is not the place to paper over that.

A key in `[artifacts]` that the shared config-key registry (`runtime/src/schema/config_keys.rs`, 022's `config-readers-name-unknown-keys`) does not recognize — `read-size-byte` for `read-size-bytes` — is named in a notice rather than dropped, and the check runs at the threshold the recognized keys give (`specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-unknown-artifacts-key-is-named.md`, for spec 019's `CFG-ENV-012` decision). The notice is a new member of `notices`, not a new field, so the result's shape is unchanged; a malformed `read-size-bytes` still halts before any notice is returned.

There is no key that disables the check (spec, Resolved Questions).

### The fixes, and their effect on a `done` spec

The primitive computes the fixes from the subject's kind, following the spec's table, so the wording is the runtime's and is tested rather than left to each host:

- `tasks.md` — prune its spent sections with the prune command; if it is still over the threshold after pruning, the spec itself is too big, and the `spec.md` fixes apply.
- `spec.md` and `plan.md` — split the spec when a slice can reach `done` on its own, or trim (for a plan, its code sketches and the Affected Files rows for finished work).
- `data-model.md` — split the spec or trim the file, never into sub-files, because the review's contract digest tracks it by its exact name (`is_review_contract` in `runtime/src/primitives/analyze_subjects.rs`).
- a scenario — promote it to its own spec.

On a `done` spec the warning ends with one sentence, that a fix reopens the spec only if it leaves an unchecked box in its `tasks.md` or an unticked criterion in its `spec.md` (AC8); below `done` it says nothing of reopening, because no fix reopens a spec that is not `done`. The split fix's text describes the manual route (create the new spec with the specify command, move the content, link it from the original) and names no split command, since none exists (AC9).

The waiver is not in this list. It is a disposition only `/analyze` can record, and `/analyze`'s disposition rule already applies it to an advisory finding that is no chore at its fix-and-route step, so a primitive-level flag for it would duplicate that rule and need a per-step argument the exec walker has no way to bind: a dispatched primitive's arguments are the walk's shared context, adjusted only by rebinding hooks keyed on the primitive's name and the command (`runtime/src/interpreter/mod.rs`, the bindings built before the `call!` dispatch). `/analyze`'s step text says the waiver is the further fix, which is how the warning names it in `/analyze` only (AC7).

Command names are spelled bare ('the prune command'), since the primitive cannot know the host's namespace, and a unit test holds a warning to no `{project}`. The staged CLI refusal is the exception: it names `/{project}:prune --project` in the host's namespace (`refused_size_lines` in `runtime/src/main.rs`).

### The rendered warning

Each oversized subject carries a one-line `warning` the commands print as given: the path, its size in bytes, the threshold, the read-page count, the statement that an agent *may* not read it in one call, then the fixes with their `done` effects. The wording never says *will* (AC14), and a unit test asserts both the presence of *may* and the absence of *will* over every kind and status.

### `/analyze`: the `artifact-size` family and the decided rule

`/analyze` gains a step after step 16, so steps 17–21 become 18–22. It records each oversized subject as an **advisory** finding (AC1), family `artifact-size`, message `` `{path}` is {bytes} bytes, {pages} read pages at the {threshold}-byte read size ``, path the subject's. The message carries the size in bytes so the record states it; matching does not depend on the bytes, below.

Stored-decision matching at step 17 (18 after the renumber) is the host's judgment over reworded findings (`framework/commands/analyze.md`, step 17), and judgment cannot implement AC10's rule that a waiver holds until the file grows into another page. So the primitive decides it, the way `prune-plan` reports each plan section as `decided` from the stored waivers (`runtime/src/primitives/prune_plan.rs`, the `decided` closure over `read_decisions` and `same_key`):

- It reads `analysis.md`'s `decisions:` list through the existing `decisions::read_decisions`, which parses the frontmatter YAML with `serde_norway` into typed entries, the safe-loading mode `BE-INPUT-008` asks a plan to name (022's plan, under its dependency list). The spec's `status` is read the same way.
- A subject is **decided** when a stored `waived` decision's key is an `artifact-size` key for the same path whose recorded page count is **greater than or equal to** the subject's current count. The key's path and page count are parsed from the fixed message format above.
- A decided subject carries that stored key as `decision-key`. `/analyze` passes it as the subject's `fired` key, so `process-decisions` reports the decision `matched` and nothing is asked. An undecided subject fires its own `{family} — {message}` key, as every other finding does.

The rule gives exactly the spec's behavior: growth into another page fires again (AC10); shrinking, or growth within the same page, stays decided; a threshold change recounts the pages and is judged by the same comparison. A subject that drops under the threshold stops firing, and its stored waiver expires the ordinary way.

When `analysis.md` is absent, nothing is decided. When its `decisions:` list does not parse, the primitive does **not** fail. `/clarify` must not break on a broken analysis record it does not own. Instead it reports the list as unreadable, leaves every subject undecided, and `/analyze`'s step treats that as step 17 (18) already treats a refusal of the list: it dispositions each finding as though nothing were stored. This deliberately differs from `prune-plan`, which errors, because `prune-plan` is only ever invoked by commands that own that record.

`/analyze`'s reference lists the `artifact-size` family as advisory in its per-check severity assignment, with its own section stating the subjects, the threshold, the decided rule, and that it stays advisory for good: a size is a heuristic about a host it cannot see, so it is never promoted to blocking.

### `/clarify` and `/plan`: a warning, never a gate

`/clarify` gains a step after step 9 (`label-criteria`), so the size is measured after the questions' answers have been written into the spec, and steps 10–13 become 11–14 (AC2). `/plan` gains a step after step 7, the task breakdown, so `plan.md` and `tasks.md` are measured as written, and steps 8–10 become 9–11. Each step prints every warning and notice, and states that the result never blocks the transition; an invalid threshold halts the command instead, as above. `/plan`'s **Validation gate** reference lists the size check as advisory beside markdownlint, the other advisory check there. A scenario-targeted `/clarify` run does not take the step.

### The result is bounded to one read

`oversized`, `skipped` and `notices` grow with a spec directory's scenario count, and `notices` with the unknown keys in `[artifacts]`, so the result is bounded as `check-artifacts`' is (BE-PAYLOAD-001): `run` measures through `compute`, then passes the three lists to `bounded_lists::place` (`runtime/src/primitives/check_artifact_size.rs`, `bounded`). While the serialized result fits `[artifacts] read-size-bytes` it is inline; past it `form` is `file`, none of the three is inline, and `lists-file` names the one file holding all three whole, each present even when empty. `oversized-count`, `skipped-count` and `notices-count` are inline in both forms, so a count above zero with no list is a moved list, never a short one. Every other collection is bounded by construction: `project-files` holds exactly four records, an entry's `fixes` at most three, and `threshold`, `examined` and the spec half are scalars. [data-model.md](data-model.md) gives the file form's own measured size.

The file sits under `.ductus/results/check-artifact-size/{key}/`, where `{key}` is the feature, or `project-files` for a call naming none (`PROJECT_FILES_KEY`), since that call measures files that belong to no spec. The feature has passed `validate_feature_argument` before `place` builds the path, and `place` refuses a results directory that resolves outside the project.

Each consumer reads the lists from the file in the file form: `/analyze` step 17, `/clarify` step 10 and `/plan` step 8 by their step text, and under `ductus exec` the walker, whose `restore_lists` (`runtime/src/interpreter/payload.rs`) puts them back before `AnalyzeTally` reads the result, so the tally reads them as it reads an inline result. The CLI's staged exit (`size_check_blocks` in `runtime/src/main.rs`) reads `refused-count` and `skipped-count`, never a list, and its stderr names each refused and unmeasurable subject from the result before it is bounded (`check_artifact_size::whole`; spec 087). A staged check past the read size therefore still exits 1 on a file it could not measure.

Under `BE-COMPAT-001` this is **breaking** for a result past the read size, where a consumer reading `oversized`, `skipped` or `notices` inline now finds none; under it the result only gains `form` and the three counts. As with the threshold change above, the release that carries it is a minor bump, and every consumer ships in that release.

### Without the MCP server

`check-artifact-size` lists a subject it cannot read as not examined, never as under the threshold; without the server the command stops (spec 079).

### `/plan` stops placing code in plans

`framework/reference/plan.md`'s Technical Decisions guidance (§Create the plan, step 2) has a decision name the code it concerns as §grounding's *Cite what you consulted* says, rather than reproducing it, because a sketch goes stale as soon as the code lands and regrows a trimmed plan (AC13). It no longer says that code snippets, function signatures, and package paths belong in the plan. The plan template carries no code guidance of its own (`framework/templates/spec/plan.md`), so it is unchanged.

### Documentation

The setting is documented in the two places the spec names (AC17): the `[artifacts]` entry in `docs/configuration.md`, and a commented `[artifacts]` block in `framework/bootstrap/ductus.md` §Project Configuration (its transitional twin `framework/bootstrap/govern.md` carried it too until 049's AC14 made that file a stub). Each states the 50,000-byte default, that the value is a whole number of bytes, and that it raises or lowers the threshold but cannot switch the check off. `docs/analyze.md` gains the family, and `runtime/CHANGELOG.md`'s `[Unreleased]` section gains the entry.

### Registration

The primitive is registered everywhere a primitive is, following the `prune-plan` registration as the checklist: `PRIMITIVE_REGISTRY`, the clap subcommand in `runtime/src/main.rs`, the MCP tool in `runtime/src/mcp/server.rs`, the exec dispatch arm in `runtime/src/interpreter/mod.rs`, `framework/runtime-tools.txt`, and the permission entries in `framework/bootstrap/configure/claude.md`. The exec tally in `runtime/src/interpreter/analyze_tally.rs` counts each undecided oversized subject as advisory and each skipped subject as unexamined under `artifact-unreadable`, from the lists the walker restores when the result took the file form. Exec matches no stored decision, so, as with `prune-plan`, a decided subject is counted live there. The `plan-basic` and `analyze-basic` goldens are re-blessed for the new steps.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `runtime/src/primitives/check_artifact_size.rs` | Create | The primitive: subjects, size, pages, threshold, fixes, warning, decided rule, the bound |
| `runtime/src/primitives/mod.rs` | Modify | Module declaration |
| `runtime/src/schema/primitives.rs` | Modify | Args and result types |
| `runtime/src/schema/registry.rs` | Modify | Registry entry |
| `runtime/src/main.rs` | Modify | CLI subcommand, and the staged exit read from `skipped-count` and `project-files` |
| `runtime/src/mcp/server.rs` | Modify | MCP tool |
| `runtime/src/interpreter/mod.rs` | Modify | Exec dispatch |
| `runtime/src/interpreter/analyze_tally.rs` | Modify | Exec tally, and the step-number comments the renumber moves |
| `runtime/tests/walker.rs` | Modify | Exec coverage of the three new steps |
| `runtime/src/schema/descriptions.rs` | Modify | `CHECK_ARTIFACT_SIZE`, the primitive's one description |
| `runtime/tests/check_artifact_size_cli.rs`, `runtime/tests/mcp.rs` | Modify | The staged exit and the MCP result in the file form |
| `scripts/mutation/artifact-size-bounded.py` | Create | The bound's mutants |
| `runtime/tests/golden/plan-basic.jsonl`, `runtime/tests/golden/analyze-basic.jsonl` | Modify | Re-blessed for the new steps |
| `framework/commands/clarify.md` | Modify | New step 10, renumber, markdown-only text |
| `framework/commands/plan.md` | Modify | New step 8, renumber, Validation gate bullet, code-in-plans guidance |
| `framework/commands/analyze.md` | Modify | New step 17, renumber, Artifact size reference section |
| `framework/runtime-tools.txt` | Modify | Tool coverage |
| `framework/bootstrap/configure/claude.md` | Modify | Permission entries |
| `framework/bootstrap/ductus.md`, `framework/bootstrap/govern.md` | Modify | `[artifacts]` in §Project Configuration |
| `docs/configuration.md` | Modify | The `[artifacts]` entry |
| `docs/analyze.md` | Modify | The family |
| `runtime/CHANGELOG.md` | Modify | `[Unreleased]` entry |
| `specs/058-findings-route-at-discovery/scenarios/only-unreadable-targets-retain-decisions.md`, `specs/058-findings-route-at-discovery/plan.md` | Modify | Step-number sync for the `/analyze` renumber |

## Data Model

[data-model.md](data-model.md) defines the `[artifacts]` configuration key, the primitive's argument and result shapes, the subject and fix records, the `artifact-size` finding's message format, and the decided rule's parse of a stored key.

## Trade-offs

- **A further `check-artifacts` family** would have reached `/analyze` with no renumbering, and was rejected: `/clarify` and `/plan` could not call it alone, and changing `check-artifacts`' family count or argument shape rewrites `done` claims in 067 (AC1 names its families), which would reopen 067 for a change that is not about it.
- **A `families` filter on `check-artifacts`** was rejected for the same reopen, and because it would couple `/clarify` to a primitive whose other families judge artifacts `/clarify` does not touch.
- **Leaving decided-matching to the host's judgment** was rejected: AC10 is a numeric rule, judgment over reworded messages cannot hold it, and `prune-plan` already shows the deterministic shape.
- **Failing on an unparseable `decisions:` list**, as `prune-plan` does, was rejected because `/clarify` and `/plan` would then fail on a defect in a record they do not own.
- **Reading each file to measure it** was rejected for the stat: the length on disk is the quantity the spec defines, and reading a large data model to count it would spend the very cost the warning is about.
- **Known limitation: bytes are a proxy.** The warning can fire on a file a host reads whole and miss one a token-dense host truncates. The spec accepts this, words the warning as *may*, and leaves the threshold to the project.
- **Known limitation: the renumber.** Steps after the new ones move in all three commands; the step-reference audit family and `check-step-references` are what catch a reference missed in the sweep.

## Cross-spec impact

- **058 — Findings route at discovery** owes a step-number sync, not a requirement change: its scenario `only-unreadable-targets-retain-decisions` cites `/analyze` step 17 twice and its plan cites step 20, which become 18 and 21. The edit maps one identifier to its current value and changes no claim, so it leaves 058 no owed work and 058 stays `done` (spec 084). Family 19's sweep exemption would not have excused it, since it counted a token pair only across files whose whole diff is a substitution and `analyze.md`'s diff also inserts a step; spec 081 retired Family 19 and review staleness, so the sync, confined to artifacts, owes 058 an analysis and no review. No other spec cites the moved steps; the sweep was `grep` over every `.md` and `.rs` file outside `.claude/` for step 17–22 references near `analyze` and step 8–13 references near `plan` or `clarify`.
- **075 — AGENTS.md holds what every session needs**: its plan (`specs/075-agents-md-holds-what-every-session-needs/plan.md` §The shipped hook refuses growth past the limit (075)) said the staged size check *only reads*, which the bound makes false past the read size; it now says the check writes nothing the commit stages. The shipped hook's comments on steps 3 and 4 (`framework/bootstrap/hooks/ductus-pre-commit`) say the same, the claim their ordering argument needs, which a list file in the self-ignoring `.ductus/results/` keeps true, as it has for `check-corpus-links` since 080 bounded it.
- No other spec's claims change. 022's primitive library is described as an initial set, not a complete one, and `check-artifacts`' contract is untouched.

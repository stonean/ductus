# 019 — Config-Persisted Decisions Plan

Implements [019 — Config-Persisted Decisions](spec.md).

## Overview

`.ductus/config.toml` is the project's configuration and persisted-decisions store: a flat collection of top-level sections, each keyed to the thing it governs. `/ductus` and the pipeline commands read the sections they own, and a decision the operator makes once is written back as a section or key so it is not asked again. The installer's **Project Configuration** section (`framework/bootstrap/ductus.md`) documents every section for the host, and `docs/configuration.md` for adopters; [data-model.md](data-model.md) records the conventions they share.

## Technical Decisions

### Persisted decisions are config sections

A decision worth remembering is stored in `.ductus/config.toml`, never in a separate state file, so configuration and decisions share one committed, reviewable store. Each section is keyed to the thing it governs and chooses keys that fit its own vocabulary; there is no umbrella namespace.

### Writes leave the rest of the file intact

A write changes only the keys or the managed block its section owns and preserves everything else in the file — other sections, comments, ordering. The file is the team's committed store, changed by hand between runs ([data-model.md](data-model.md), File location and lifecycle; the spec's Resolved Questions: permanent until manually edited), and several writers share it, so a write that regenerated it whole would drop a teammate's keys, comments and order.

### Validation is per key, at the point of use

There is no schema validator over the whole file. Each consumer validates the values of the keys it reads when it reads them, so a malformed value in one section never blocks a command that reads another.

### Unknown keys are reported by name, never dropped

`CFG-ENV-012` and [the unknown-key scenario](scenarios/an-unknown-config-key-is-named.md): a key in a `ductus`-owned section that no reader recognizes is reported by name, with its section and the file, and the run continues, because teammates can run different `ductus` versions against one committed file. Each runtime reader deserializes only its own section, and serde drops every key its struct does not name, so the recognized keys are declared once, in `runtime/src/schema/config_keys.rs`: plain keys per section; the fields of each named entry under `[constitutions]` and `[services]`; the fields of each `[[review.disabled-rule-files]]`, `[[review.disabled-rules]]` and `[[review.exempt-paths]]` entry; `[host] cli-config-dir`, which `Host::load` (`runtime/src/host.rs`) still reads when the session file holds none; and `[workflows]`, retired by 043, which recognizes none. A test in every reader compares the fields its structs read with the registry (`fields_of` reads a struct's field names through serde), so a key added to a reader without a registry entry fails a test, and `the_installer_documents_the_registry` holds the installer's §Project Configuration to the same set, so a host reading the file by hand reports what the runtime reports. `the_configuration_doc_documents_the_registry` holds `docs/configuration.md` to it in both directions, retired `[workflows]` and the legacy `cli-config-dir` included, reading each `##` heading that names a section, each `###` heading that names one of its arrays of tables, and each list item that opens with a bold key; `a_configuration_doc_that_departs_from_the_registry_is_reported` proves the comparison reports a removed key, an unknown key and an empty document (AC11).

The check reads key names only. A section that is not a table, an entry that is not a table, or an array-of-tables key that is not an array is its reader's to report; and a document that does not parse reports nothing here, leaving its reader to report the parse error: most halt or warn, and `derive-references` and `check-orphaned-references` halt naming the file (`load_registry` in `runtime/src/primitives/derive_references.rs`, `read_last_applied` in `runtime/src/primitives/check_orphaned_references.rs`). A key that needs quoting is shown quoted and escaped, as TOML writes it, so a newline or a terminal escape in a key cannot forge a line (`BE-INPUT-011`).

Where it is reported is the owner's decision of 2026-10-20 (the scenario's Resolved Questions): `discover-rule-files` adds a notice for each unknown key in `[rules]` and `[review]`, so `/{project}:review` reports them on the run that reads them, and since 025's AC10 `/{project}:analyze` does too; `check-artifact-size` does the same for `[artifacts]`, so `/{project}:clarify`, `/{project}:plan` and `/{project}:analyze` report them; `dashboard` names every unknown key in the file in one callout, so `/{project}:status` lists them all; `Host::load`, `Paths::load`, `resolve-constitutions`, `resolve-references`, `derive-references` and `check-orphaned-references` write the same line to stderr, once per process; and `/ductus` names those in the sections it reads in its post-scaffolding summary. The session file is not examined (the second Resolved Question): its top level is the exec walker's open seed. `resolve-references` and `derive-references` read each registered service checkout's `[paths]` through `Paths::load` as well, so a key there is named with that checkout's path; its `specs-root` decides where the service's specs are found. That path comes from committed config, so the report shows it with the same characters escaped as a key, a backslash aside, which is a Windows separator (`BE-INPUT-011`).

The stderr readers share one record of the lines already written, so a key is warned about once per process however often its section is read; `Paths::load` runs on every spec-root resolution, which most primitives make (42 of the 68 modules under `runtime/src/primitives/` name `Paths::load`, `specs_dir(` or `feature_dir(`, counted on 2026-10-20), and the MCP server runs each tool call on its own blocking task (`dispatch_blocking` in `runtime/src/mcp/server.rs`), so calls run concurrently. The record is process-wide because those call sites share no context object to carry it, and it is a `Mutex<BTreeSet<String>>` held only for the check-and-insert, which `BTreeSet::insert` makes a single operation (`BE-RACE-001`, `BE-RACE-003`); the document is parsed before the lock is taken and the lines are written after it is released. It is a pessimistic lock rather than an optimistic compare-and-set structure because contention is one insert per unknown key, so a retry loop would have nothing to save (`BE-LOCK-001`). A write stderr cannot take — a closed descriptor, or a pipe whose reader has gone — is dropped: `eprintln!` would panic on a broken pipe (`a_warning_stderr_cannot_take_does_not_fail_the_run` in `runtime/tests/config_unknown_keys.rs`), and a warning must never fail the run it warns about.

### The runtime half is owned by 022 and 063

`AGENTS.md`'s routing entry gives a shared runtime surface to 022 and a feature primitive to its feature. The registry, `discover-rule-files` and `dashboard` are 022's, recorded in its scenario `config-readers-name-unknown-keys` and its task 5; `check-artifact-size` is 063's, recorded in its scenario `an-unknown-artifacts-key-is-named` and its task 13. Each links back here, which discharges this spec's `cross-spec-impact:` on both. This spec keeps the requirement, the convention in [data-model.md](data-model.md), and the installer's and `docs/configuration.md`'s documentation.

`dashboard`'s `config` gains `unknown-keys`. That is a change to a primitive's result, which `BE-COMPAT-001` asks a plan to classify: it adds a field and removes or retypes none, so a consumer reading the result as it did keeps working, but this project's judgment is that a result change ships at a pre-1.0 minor bump, which the release carrying 063's, 025's and 022's breaking changes is already owed. The notices `discover-rule-files` and `check-artifact-size` add are new members of existing lists and change no shape. Each of these lists is bounded (`BE-PAYLOAD-001`): `dashboard`'s `config.unknown-keys` and `discover-rule-files`' notices are held to `[artifacts] read-size-bytes` since 022's task 32 (`a7e11e2e`), past which each moves to the file `lists-file` names with its count inline, and `check-artifact-size`'s notices since 063's task 17, as each primitive's compiled description in `runtime/src/schema/descriptions.rs` states.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `framework/bootstrap/ductus.md` | Modify | Project Configuration documents the store, every section and key, and how an unknown key is reported |
| `framework/bootstrap/govern.md` | Modify | The retired bootstrap path, held byte-identical to `ductus.md` |
| `framework/bootstrap/ductus-procedure.md` | Modify | Post-Scaffolding Output names unknown keys |
| `framework/commands/status.md` | Modify | The rendering reference gains the unknown-keys callout |
| `framework/commands/review.md` | Modify | Rule-file selection names unknown `[rules]` and `[review]` keys |
| `framework/commands/clarify.md` | Modify | The size check's markdown-only path names unknown `[artifacts]` keys |
| `framework/commands/plan.md` | Modify | The size check's markdown-only path names unknown `[artifacts]` keys |
| `framework/commands/analyze.md` | Modify | The same, and the size check's notices are rendered as such |
| `README.md` | Modify | The Configuration section points to `docs/configuration.md` (AC10) |
| `docs/configuration.md` | Create | Every section and key for adopters: what it does, its default and what writes it (AC11) |
| `specs/019-config-decisions/data-model.md` | Create | The conventions every section follows |
| `runtime/src/schema/config_keys.rs` | Create | The registry of recognized keys and the unknown-key report (022's surface) |
| `runtime/src/primitives/discover_rule_files.rs` | Modify | Unknown-key notices for `[rules]` and `[review]` (022's surface) |
| `runtime/src/primitives/dashboard.rs` | Modify | `config.unknown-keys` and its callout (022's surface) |
| `runtime/src/primitives/check_artifact_size.rs` | Modify | Unknown-key notices for `[artifacts]` (063's surface) |
| `runtime/src/host.rs` | Modify | The `[host]` stderr warning, and a test holding its keys to the registry (022's surface) |
| `runtime/src/schema/paths.rs` | Modify | The `[paths]` stderr warning and registry test (022's surface) |
| `runtime/src/primitives/resolve_constitutions.rs` | Modify | The `[constitutions]` stderr warning (022's surface) |
| `runtime/src/schema/constitutions.rs` | Modify | Registry test for the constitution entry's fields (022's surface) |
| `runtime/src/primitives/resolve_references.rs` | Modify | The `[services]` stderr warning (022's surface) |
| `runtime/src/primitives/derive_references.rs` | Modify | The `[services]` stderr warning (022's surface) |
| `runtime/src/schema/services.rs` | Modify | Registry test for the service entry's fields (022's surface) |
| `runtime/src/primitives/check_orphaned_references.rs` | Modify | The `[migrations]` stderr warning and registry test (022's surface) |
| `runtime/src/schema/primitives.rs` | Modify | `DashboardConfig.unknown_keys` (022's surface) |
| `runtime/src/mcp/server.rs` | Modify | The three tool descriptions (022's surface) |
| `runtime/src/schema/mod.rs` | Modify | The registry module (022's surface) |
| `runtime/tests/config_unknown_keys.rs` | Create | Every stderr reader names its section's unknown keys, and a broken stderr pipe never fails the run |
| `runtime/tests/derive_references_golden.rs` | Modify | `derive-references` warns once on stderr |
| `.github/workflows/runtime.yml` | Modify | `framework/bootstrap/ductus.md` and `docs/configuration.md` trigger the runtime suite, whose registry tests read them |

## Trade-offs

- **No structured TOML validator.** Values are validated per key at the point of use. The one file-wide check, `dashboard`'s, reads key names only, so a malformed value is reported by the command that reads it and by no other.
- **Over MCP, stderr reaches the server log, not the agent** (`framework/bootstrap/ductus.md` §Project Configuration, Unknown keys). A typo in `[host]`, `[paths]`, `[services]`, `[constitutions]` or `[migrations]` reaches an agent-driven run only through stderr, and the operator on the next `/status`. Giving every reader a notice list instead would show the agent such a typo on the run that reads it, at the cost of changing result contracts that 063, 062, 055, 030 and 067 own, each reopening for it; the owner chose the narrower surface, giving up that visibility.
- **The session file is not examined.** A typo there goes unreported. Its top level seeds the exec walker's context, so it has no closed set of keys, and it is per-contributor and gitignored, so the several-versions case the rule exists for does not arise.
- **Two documents describe `.ductus/config.toml`.** The installer's Project Configuration is canonical, since it is the bootstrap the host runs, installed as `{config_dir}/commands/ductus.md`, and `docs/configuration.md` is the adopter's reference, which no row of the installer's Shared Files installs; the README only points at it. Tests hold each to the registry's keys, the installer's apart from the retired `[workflows]` and the legacy `[host] cli-config-dir`, and neither to the other's prose, so a key's description can still drift between them, and the spec records the second inventory as a departure from `CFG-ENV-002`. Rejected: the README as the adopter's list, which nothing held and which never named `[review] unreviewed-push` (`git log -S unreviewed-push -- README.md` lists no commit at `0bc28b8c`) (the agent's recommendation, adopted by the operator, 2026-12-03); one inventory in `docs/configuration.md` that the installer reads, whose cost was not computed; and a section-level guide with no per-key entries, which drops the per-key documentation the owner asked for (the operator's choice of the departure, 2026-12-03).

# 030 — Cross-Service References Plan

Implements [030 — Cross-Service References](spec.md).

## Overview

Cross-service references are informative links from a spec to a spec in another service, surfaced with the linked spec's lifecycle status. Implementation spans five surfaces, all landing inside this feature:

1. **Registry** — a `.ductus/config.toml [services]` table mapping a service alias to its canonical repo and local checkout path.
2. **Harvest** — the runtime's `derive-references` primitive extracts cross-service URL links from a spec body into a derived `references:` frontmatter index, kept strictly distinct from `dependencies:`.
3. **Runtime** — a new `ductus` primitive that resolves each reference through the registry, reads the linked spec's `status` from the local checkout, and classifies the outcome.
4. **Commands** — `/{project}:status` surfaces the resolved status; `/{project}:analyze` reports a provably-broken reference as a finding.
5. **Constitution** — a `references:` row in the §text-first-artifacts frontmatter schema.

Comprehensive tests are a first-class deliverable (per the planning decision): Rust unit tests per outcome, harvest tests, and golden output.

## Technical Decisions

### D1 — Registry: `.ductus/config.toml [services]`

A `[services.<alias>]` table with two string fields: `repo` (canonical URL, the identity matched against body-link hrefs) and `path` (local checkout, relative to repo root or absolute). The table is optional — absent means no cross-service resolution, and a single-service adopter writes nothing.

`.ductus/config.toml` is the shared adopter-side database (per `AGENTS.md`); `[services]` is a new table documented in this spec's `data-model.md`. Adding it does **not** generate a §cross-spec-impact signpost on spec 019. The schema is declared canonically in `data-model.md` and the runtime reads per that schema (§runtime-boundary principle 4). Entries are added with the `/{project}:link` command (D6), not derived — `path` is machine-local knowledge `ductus` cannot infer. An optional `description` annotates an entry with the service's purpose; it is **informational only** (surfaced for orientation, never branched on), which keeps it clear of the no-human-diligence principle that rejects optional *load-bearing* inputs. A key in an entry other than these three is named in a warning and never fails the run, as in every `ductus`-owned section (019's scenario `an-unknown-config-key-is-named`; `runtime/src/schema/config_keys.rs`, which the registry's one reader calls), since teammates can run different `ductus` versions against one committed file. Every reader of the registry, `resolve-references`, `derive-references` and `dashboard`, reads it through `resolve_references::load_services`, which halts naming the file on a config that does not parse (`PrimitiveError::Toml`) and on an entry whose `repo` or `path` is absent or empty (`PrimitiveError::InvalidServiceEntry`, naming the alias and field too), as `[constitutions.*]` does (`runtime/src/primitives/resolve_constitutions.rs`; `framework/bootstrap/ductus.md` **Validating the registry**); its one writer, `register-service` (D6), parses the text its guarded read holds through the same `resolve_references::parse_services`.

### D2 — Reference syntax and harvesting

A reference is a standard markdown link whose href is the linked spec's canonical repo URL (settled in the spec). The `derive-references` primitive harvests body links to another repository's spec into a derived `references:` frontmatter field, keyed `{service, spec-slug}` and, for a link that is not the spec's own file or directory, its `target` path (scenario `malformed-and-scenario-links-are-reported`), ignoring the URL's branch ref: `service` is the alias of the registered `[services]` entry whose repo the link's host and repo match, or null when none does (scenario `referenced-service-spec-root`). It honors the same exclusions as `derive-dependencies` (fenced blocks, blockquotes, `## See also`), from the one scanner both use (`runtime/src/primitives/spec_links.rs` `harvestable_lines`).

A **separate** primitive (not an extension of `derive-dependencies`) keeps informative references cleanly partitioned from the blocking sibling-dependency graph — they must never share an index or enter the cycle check. Each edits only its own frontmatter field; neither clobbers the other.

The index lives as a **committed, derived `references:` frontmatter field**, parallel to `dependencies:`. It is reconstructable from body links by a run that reads every registered checkout (so it satisfies §runtime-boundary principle 1 — the runtime owns no state the markdown can't rebuild) and stays glanceable on GitHub. A run that cannot read a service's checkout keeps the entries the spec's block holds for it while a link covers them, harvests a link none covers by the `spec.md`-anchored rule, and names each spec holding such a link in `not-examined`, so the index does not depend on who runs it (scenario `unreachable-services-keep-their-entries`). An on-demand harvest with no persisted field was considered and rejected: the spec commits to an *index*, and a persisted field keeps `/{project}:status` fast and mirrors the `dependencies:` precedent.

### D3 — Runtime primitive: `resolve-references`

A new primitive in `runtime/src/primitives/resolve_references.rs` following the established pattern (`run(args, repo) -> Result<…>`, as `runtime/src/primitives/traverse_deps.rs` `run` has it, outcomes as data, `PrimitiveError` in `runtime/src/primitives/mod.rs` reserved for operational failures). Input: the consumer feature plus repo root. For each entry in the consumer's `references:` index it resolves the service via `[services]` and emits a resolution record `{ service, spec, target?, outcome, status? }`. Beside the records it returns `duplicate-repos`, each repo the registry holds under two or more aliases, with them, empty when none, since a link to such a repo resolves through one alias silently.

The outcome is decided by deterministic predicates — no prose read for intent:

| Outcome | Predicate |
| --- | --- |
| `ok` | service registered, checkout usable (a directory holding its configured spec root), the spec's `spec.md`, or else its `spec-and-plan.md`, exists, `status` present and in the allowed set → record the status |
| `unregistered` | href repo matches no `[services]` entry |
| `not-checked-out` | registered, but `path` missing / not a usable checkout (no directory holding the spec root its own config names) |
| `broken` | registered + reachable, but the target does not exist: the spec (renamed/deleted/mistyped), or the link's `target` path (a wrong root segment, a mistyped file name), or a `target` that leaves the checkout |
| `status-unreadable` | target file exists but `status` is missing / malformed YAML / out of the allowed set / the link's `target` is another existing file, a scenario or a plan (no status) |

It reuses the `validate-frontmatter` machinery (`read_text`, `split_frontmatter`, `ALLOWED_STATUSES`) against the resolved external path. Registered in `primitives/mod.rs`, exposed in `mcp/server.rs`, types in `schema/primitives.rs`. Its result is bounded by `[artifacts] read-size-bytes`, past which both lists move to the file `lists-file` names (`bounded_lists::place`); `dashboard`, which renders every reference, reads the unbounded `resolve`.

### D4 — Command integration

- `/{project}:status` gains a reference-status readout per spec: each reference shows its outcome and, on `ok`, the linked lifecycle status. The `resolve-references` classification does the work, and the readout shows it.
- `/{project}:analyze` reports a `broken` outcome, and each repo in `duplicate-repos`, as an **Advisory** finding — surfaced on every run, but non-blocking, because references are informative and non-load-bearing. (`unregistered` / `not-checked-out` are *not* findings; they are informational unknowns — the can't-check vs. provably-broken line from the spec.)

### D5 — Constitution and frontmatter schema

- **§text-first-artifacts (Frontmatter Schema)** — add a `references:` row to the spec-file schema: generator-managed, derived from body links, distinct from `dependencies:`, not hand-authored.
- **§spec-lifecycle** — no carve-out: a reference edit leaves no unchecked box or unticked criterion, so a `done` spec stays `done`.
- **§drift-prevention (Canonical sources)** — add a row naming this spec's `data-model.md` as the canonical source for the `[services]` registry schema.
- `AGENTS.md` mirrors the new generator in the contributor-side notes.

Template-rule alignment holds without a template change: a freshly scaffolded spec has no references, so the new `/{project}:analyze` broken-reference check passes by default.

### D6 — Registration command `/{project}:link`

A new slash command registers a service in `[services]` — chosen over hand-edit-only for two reasons: it surfaces the capability in `/{project}:help` and the README (an adopter discovers it; a `.ductus/config.toml` table they would not), and it guarantees well-formed TOML rather than leaving structure to the author. Registration is *not* derived — `path` is machine-local knowledge `ductus` cannot infer.

- **Flow:** prompts for each field one at a time — alias, then repo URL, then local path, then an optional `description` (enter to skip) — validating as it goes, the same one-at-a-time interaction `/{project}:clarify` uses (`framework/commands/clarify.md` step 6). Inline args (`/{project}:link <alias> <repo> <path> [--description <text>]`) are accepted as an optional shortcut.
- **Validation (per field, as entered):** alias is a valid, unique TOML key (no clobber of an existing entry); `repo` is URL-shaped; `path` is recorded as written, is refused when empty or whitespace, and *warns* — does not block — when it does not currently resolve, since `not-checked-out` is a valid state.
- **Write:** additive — adds the `[services.<alias>]` block and leaves every other `.ductus/config.toml` table intact (the additive discipline already used for `.mcp.json`, `framework/bootstrap/ductus.md` §MCP wiring, and for permission merges, `runtime/src/primitives/merge_permissions.rs`). The `register-service` primitive (`runtime/src/primitives/register_service.rs`) makes it, so a host walking `/{project}:link` and `ductus exec link` make one write: it is deterministic, was performed mechanically by a host following the procedure, and is specifiable with no policy of its own, which §runtime-boundary's eligibility criteria make a primitive (scenario `registration-writes-through-a-primitive`). It appends the table after the file's last byte, each value a one-line TOML basic string, and reads the result back through `Services::from_toml_str`, the parse `resolve_references::parse_services` wraps, before the guarded rename, so a config the table cannot extend is refused with nothing written. The host prompts and validates as entered; the primitive applies the field rules again.
- **`--list`:** shows registered services and, when reachable, their resolution health. Removal stays a hand-edit.
- **Docs:** the command's row lives in the README **Orient** section and `/{project}:help`; the `unregistered` outcome (D4) points the user at `/{project}:link`.

The command adds surface: a source under `framework/commands/`, wiring through the command / help-table / permission generators, per-agent permission entries, the command manifest, and tests.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `specs/030-cross-service-references/data-model.md` | Create | Registry, reference, index, and outcome-enum schema |
| `runtime/src/primitives/resolve_references.rs` | Create | `resolve-references` primitive, and the `references:` reader `derive-references` shares |
| `runtime/src/primitives/mod.rs` | Modify | Register the primitive |
| `runtime/src/mcp/server.rs` | Modify | Expose the MCP tool |
| `runtime/src/schema/primitives.rs` | Modify | Args/Result types + outcome enum, and `derive-references`' `not-examined` list |
| `runtime/src/main.rs` | Modify | The CLI gate tests' `derive-references` result |
| `runtime/src/schema/services.rs` | Create | `[services]` registry type (`repo`/`path`/`description`) + parser |
| `runtime/src/primitives/derive_references.rs` | Modify | The harvest reads the validated registry, reads a link's service by the repo it starts with and its path from there, keeps the held entries for a service whose checkout it cannot read, and lists the specs it did not examine |
| `framework/commands/link.md` | Create | `/{project}:link` registration command source |
| `runtime/src/primitives/register_service.rs` | Create | `register-service` primitive: `link.md`'s **Additive write** |
| `runtime/tests/crlf_preservation.rs` | Modify | `register-service` keeps a CRLF config's line endings |
| `framework/commands/status.md` | Modify | Surface reference status |
| `framework/commands/analyze.md` | Modify | Broken-reference Advisory finding |
| `framework/bootstrap/configure/*.md` | Modify | Per-agent permission entries for `/{project}:link` |
| `framework/constitution.md` | Modify | §text-first-artifacts schema row, §drift-prevention canonical-source row |
| `framework/runtime-tools.txt` | Modify | Register the new tool name, which the per-agent allow blocks and the host-integration pointer lint read |
| `.github/workflows/generators.yml` | Modify | Run the `references:` derivation |
| `.githooks/pre-commit` | Modify | Run the `references:` derivation on every commit |
| `runtime/tests/fixtures/cross-service-*` | Create | Consumer spec + fake registered checkouts per outcome |
| `runtime/tests/parity/cross-service/*` | Create | A recorded capture of the golden's records |
| `runtime/tests/golden/cross-service-*.jsonl` | Create | Golden resolution records |
| `runtime/tests/cross_service.rs` | Create | Pins `resolve-references`' records to the goldens |
| `runtime/tests/derive_references_golden.rs` | Modify | Pins `derive-references`' output to its goldens |
| `runtime/tests/golden/derive-generators/refs-directory-link.md`, `runtime/tests/golden/derive-generators/refs-mistyped-file.md`, `runtime/tests/golden/derive-generators/refs-no-feature-dir.md`, `runtime/tests/golden/derive-generators/refs-scenario-link.md`, `runtime/tests/golden/derive-generators/refs-unreachable-anchored-only.md`, `runtime/tests/golden/derive-generators/refs-wrong-root-harvested.md` | Create | Goldens for the links the scenario `malformed-and-scenario-links-are-reported` harvests or leaves out |
| `runtime/tests/golden/derive-generators/refs-branch-refs.md` | Modify | The golden for links on branch refs, a ref holding `/` included |
| `scripts/mutation/owner-reviews-067.py` | Modify | Re-anchor 067's mutant on `derive_references.rs` |
| `runtime/src/primitives/dashboard.rs` | Modify | The References readout, naming a reference's `target` |
| `runtime/src/schema/descriptions.rs` | Modify | The `derive-references` and `resolve-references` descriptions |
| `framework/reference/analyze.md` | Modify | Step 13's outcome mapping, a `target` path's outcomes included |
| `docs/cross-service-references.md` | Modify | The guide to authoring and resolving a reference |
| `scripts/mutation/cross-service-references.py` | Create | The mutation list proving the harvest's and resolution's tests fail without their behavior |
| `runtime/CHANGELOG.md` | Modify | Each change's entry |
| `README.md` | Modify | Document the `/{project}:link` command (Orient section) and cross-service references |
| `docs/configuration.md` | Modify | Document `[services]` |
| `AGENTS.md` | Modify | Contributor-side notes (generator) |

## Trade-offs

- **Separate harvest vs. extending the dependency derivation** — chose separate, so informative references can never leak into the blocking dependency/cycle graph. Cost: a second derivation to wire into the hook and CI.
- **Committed `references:` frontmatter vs. gitignored cache** — chose committed frontmatter for glanceability and GitHub visibility, consistent with `dependencies:`. Cost: a little frontmatter noise; benefit: reviewable and reconstructable.
- **Broken-reference severity: Advisory vs. Blocking** — chose Advisory. References are informative and non-gating, so a broken one is surfaced every run but never blocks pipeline advancement. Limitation: a broken reference can linger; mitigated by repeated surfacing.
- **Local-checkout-only (no fetch)** — a reference to an unchecked-out service shows `not-checked-out` rather than resolving. Accepted per the spec's Non-Goals; keeps resolution deterministic and CI simple.
- **Self-reference** — a URL pointing at the consumer's own repo resolves like any other registered service (minimal special-casing); documented as a limitation rather than a guarded error.
- **Slash command vs. hand-edit-only registration** — chose `/{project}:link`. Hand-editing `.ductus/config.toml` works but is undiscoverable and error-prone; a command surfaces in `/{project}:help` / README and guarantees formatting. Registration stays non-derived (`path` is machine-local). Cost: a new command's full generator/permission/test surface.

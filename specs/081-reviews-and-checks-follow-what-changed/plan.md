# 081 — Reviews and checks follow what changed Plan

Implements [081 — Reviews and checks follow what changed](spec.md).

## Overview

A review is owed for code alone, where code is every path outside the project's artifacts. A commit naming a spec has its code reviewed by the specs it names. The runtime change is in `compute-review-scope`'s owed rule and window attribution, and in `check-review-gate`, which stops blocking on a stale review digest. `check-review-freshness` and the self-audit's Family 19 asked only that staleness question, so both retire. In this repository the two workflows that run on a spec-only push reuse a cached runtime build instead of compiling one. The constitution, the review and implement references, the descriptions and `AGENTS.md` say the new rule, and 079, 066, 026, 047 and 050 are corrected to match. AC15 and AC16 narrow code further. An unpinned path the installer writes with `update` strategy is no code, and a path a `[[review.exempt-paths]]` entry matches owes no review. Both are judged by the configuration each commit's own tree holds.

## Technical Decisions

### The artifact set is one predicate

A single function in `runtime/src/primitives/mod.rs`, `is_project_artifact(path, specs_root)`, holds the set: a path under the configured spec root, under `.ductus/`, or equal to `AGENTS.md` or `CLAUDE.md`. Paths are project-relative, as every `compute-review-scope` path already is (`ProjectRepository::to_project`, in the same file), so a configured spec root and a project in a repository subdirectory need no case of their own. Everything that asks "is this code" calls it.

### What makes a review owed

`paths_owing_a_review` (`runtime/src/primitives/compute_review_scope.rs`) keeps a path when it is in scope, or is a deletion that is this spec's, and is not a project artifact. The `is_review_contract(own) && !contracts_current` branch goes, so a spec's own scenarios and data model never owe a review. Paths the record at `HEAD` leaves open still owe one. `owes_a_review`, in the same file, owes one for such a path, for a record `holds_done_until_reviewed` (`runtime/src/primitives/check_review_gate.rs`) holds and for a spec with no review record, and has no clause for a stale digest (`RecordFreshness::Stale`); 066's task 27 adds a criterion no review judged met.

`contracts_against_digest` (`compute_review_scope.rs`) stays. A contract changed since the review is still put in the scope of a review that runs, so a review owed for code reads the contracts that changed beside it. `reviewed-digest` therefore keeps a reader and stays in the record schema, `reviewed-against` keeps the rename exemption inside `review_freshness` (`runtime/src/primitives/analyze_subjects.rs`) as a reader, and no adopter's record changes shape.

### Attribution

`CommitClaims` (`runtime/src/primitives/commit_attribution.rs`) gains `named`: every spec the subject's scope names, in subject order. `attribute_window` (`compute_review_scope.rs`) changes only for a commit whose subject names a spec, for the spec under review:

| The commit | This spec's scope gets |
| --- | --- |
| names this spec | every path outside the other claimants' directories |
| names other specs, and touched this spec's directory | the paths in this spec's directory |
| names no spec | what 079's rule gives it (079, AC6), unchanged: every path when this spec claims it alone, and otherwise its directory, its plan's paths and the paths no claimant's plan lists; when it touches no spec directory, only each path its plan alone lists among the plans of specs below `done`, a `done` spec's giving none (spec 083, AC17) |

Anything else goes to `excluded` as a path alone, as now. A commit naming no spec stays 079's because the pipeline prescribes no subject convention; one that also touches no spec directory leaves every open spec's scope for the project record's review (spec 084), but for each path the plan of exactly one spec below `done` lists, which is that spec's (spec 083, AC17). An adopter's code commit usually names none, and plans are not exhaustive, so narrowing it to the specs whose plan lists a path would leave unplanned code unreviewed (spec, Resolved Questions). Uncommitted work stays in scope, but for a path under another spec's directory or one another open spec's plan holds (spec 084, AC23). Fix rounds (`runtime/src/primitives/fix_rounds.rs`) and `diff-cross-spec` (`runtime/src/primitives/diff_cross_spec.rs`) read commits through `commit_attribution`'s `Attributor`, and `attribute_window`'s one caller is `compute-review-scope` (`git grep 'attribute_window(' runtime/src`), so they are unchanged.

### `unread`

`write-review` records `unread`, the scope entries the run's passes did not read, whenever the run states it. `unread` lists scope entries as `compute-review-scope` returns them; `write-review` resolves the scope it already derives for `scope` and refuses an entry outside it. A run that states nothing writes no `unread`. So the spec's next review reads what this one did not: `compute-review-scope` puts each entry `unread` names back into that review's scope (spec 079, AC30), and a record the gate holds moves the next window's start only when the list is empty, so a review that read its scope in part never reads as one that read it whole (§design-principles). A run that states nothing writes none, since it has not said it read every entry, and an entry outside the scope is refused, since it would put a path this spec does not review into its next scope.

### The gate

`check-review-gate` (`runtime/src/primitives/check_review_gate.rs`) loses check 6, `review is stale` (`stale_review_block`), and `ReviewGateBlock::ReviewStale` (`runtime/src/schema/primitives.rs`). It also loses the review half of `passing_notices`, the notice that a record with no `reviewed-digest` could not be compared. The analyze half's freshness check (`AnalyzeStale`) and every other check are unchanged. Losing a variant narrows the `blocked-by` value set, which 066's data model documents. Both primitives' lists keep the bound every result has: past `[artifacts] read-size-bytes` (spec 063's key) each moves to the file `lists-file` names (spec 080), as their descriptions state (`BE-PAYLOAD-001`).

### Retiring `check-review-freshness` and Family 19

Family 19 (`scripts/audit/review-freshness.sh`, which this spec deletes) asked `check-review-freshness` whether a `done` spec's durable contracts still matched its `reviewed-digest`. Under the reversal, a contract changed after a review is no defect, so the family's finding would fail the release audit on correct states. Its other case, a record that could not be compared (one holding no digest, or one that does not parse: `a_record_that_cannot_be_compared_is_never_current` in `runtime/src/primitives/check_review_freshness.rs` at `fa4b0dd2`), existed only for that comparison. At `fa4b0dd2` the script was the primitive's only caller, the other matches of `git grep check-review-freshness` being the primitive itself, its registrations, its mutation list and documentation. The primitive's seven sites go, per [`.ductus/docs/agents/developing-ductus.md`](../../.ductus/docs/agents/developing-ductus.md) §Adding or removing a runtime primitive:

- `PRIMITIVE_REGISTRY`, its description, its `#[tool]`, its `dispatch_primitive` arm and its `Command`;
- its `framework/runtime-tools.txt` line;
- its `result_sizes.rs` case.

Its allow entry joins the retired list in `framework/bootstrap/configure/claude.md`, so `merge-permissions` revokes it from adopters' settings, and the generated allow block is regenerated. Family 19 leaves `run-all.sh`, `framework/reference/audit.md` and `scripts/audit/README.md`, its number spent as Family 3's is (`scripts/audit/run-all.sh`'s header: "Family numbers are stable identifiers"). `scripts/mutation/family-19-calls-the-runtime.py` goes with it.

### The change is breaking

`BE-COMPAT-001` asks a plan to classify a change to a primitive's interface or result, and this one is **breaking**:

- `check-review-freshness` is no longer served, as a tool or a subcommand, so a call to it fails.
- `check-review-gate`'s `blocked-by` loses `review-stale`, and the gate no longer holds `done` on a review for a changed scenario or data model.
- `compute-review-scope` answers `review-owed: false` for a window confined to the project's artifacts, where at `6158d7df` it answered `true` (the spec's Motivation measures it there) for an edit to the spec's scenarios or data model, or to a path outside every spec's directory such as a rule file, `.ductus/` or `AGENTS.md`; and a commit naming several specs puts its code in each named spec's scope, where each took its own plan's paths and only the first named took the unplanned ones.

The tools' input and output schemas are generated from their `Args` and `Result` types in `runtime/src/schema/primitives.rs` through `schemars`, so `tools/list` drops the retired tool and the `review-stale` value with no schema edited by hand (`BE-SCHEMA-002`). The runtime is pre-1.0, so the release that carries the change is a minor bump, 0.60.0 and never a patch, which that release already owes (071's plan). Its consumers ship in the same release (§runtime-boundary): the framework's commands and references, and this repository's audit, which no longer runs Family 19. `runtime/CHANGELOG.md` marks both entries breaking.

### Check selection in this repository's CI

`.github/workflows/framework-checks.yml` and `.github/workflows/generators.yml` each key their existing cache of `runtime/target` and the cargo registry on `hashFiles('runtime/Cargo.lock', 'runtime/Cargo.toml', 'runtime/rust-toolchain.toml', 'runtime/src/**')`, the inputs the binary is compiled from: `runtime/src`'s `include_str!`s, one in `check_rule_ids.rs` and one in its tests, both read `primitives/shipped_rule_ids.txt` under `runtime/src`, it holds no `include_bytes!`, and the crate has no `build.rs` (`git grep -n 'include_str!\|include_bytes!' -- runtime/src` and `ls runtime/build.rs`, at `cbd85389`). On an exact hit, a step dates every tracked file under `runtime/` back before the restored build, since the checkout's fresh mtimes otherwise read to cargo as a change (cargo's fingerprint module, src/compiler/fingerprint/mod.rs in rust-lang/cargo, under "Mtime comparison": a unit whose input files are "newer than the dep-info" is dirty), so every `cargo build` in the job finds the build fresh. That includes the ones `scripts/lint-procedure-parseability.sh` and `scripts/audit/check-zero.sh` run themselves, each a `cargo build --release --locked --quiet` of its own. A fallback restore is never dated back, as it is a build of other sources. The build step prints, on anything but an exact hit, that no build of these sources is cached. `runtime.yml`'s path filter excludes `specs/` but for `specs/066-audit-records-and-the-completion-gate/data-model.md`, which a test in `runtime/src/primitives/write_analysis.rs` reads (spec 066 task 26), and stays as it is. The steps add no build input: they run the SHA-pinned `actions/checkout`, `dtolnay/rust-toolchain` and `actions/cache` the jobs already used, and `scripts/check-runtime-currency.sh`'s pins check, which `runtime-currency.yml` runs every Monday (its `schedule:` cron `17 6 * * 1`), keeps those pins current (`SEC-DEPS-001`). The crate's dependencies are unchanged, and `runtime.yml`'s `cargo audit` job scans any change to them (`BE-DEPS-007`). `generators.yml` checks out at depth 1: its `actions/checkout` step sets no `fetch-depth` (`.github/workflows/generators.yml`). `framework-checks.yml` and the release audit job in `runtime-release.yml` did too once Family 19 was gone, since at `debcc8cf` each step they then ran passed in a depth-1 clone (each checkout's comment), and both check out full history again for Family 10's check 10d: `100d78c2` (027) in `framework-checks.yml`, whose step (t) (073) needs it too, and `c016f6f5` (066) in the release audit.

### The governing text

- **`framework/constitution.md`.**
  - §grounding's blast-radius rule gains the division and the artifact set: a change confined to the project's artifacts owes the artifact checks, and no build, test, code lint or code CI.
  - Its "a review or analysis record is judged by a digest of what it read" becomes a statement about the analysis record.
  - At `fa4b0dd2` the file was 49,914 bytes (`wc -c`) against its 50,000-byte ceiling (`scripts/lint-governing-size.sh`'s `CEILINGS` at `fa4b0dd2`), so the same edit cuts at least what it adds.
- **`AGENTS.md`.**
  - The local-checks rule gives an artifacts-only change the hook and the self-audit, with no build and no code workflow.
  - The gotcha "Only a spec's durable contracts stale its review" goes.
- **`framework/reference/review.md`.** §Record the run in `review.md` and §Window and coverage say what owes a review, the attribution table, and what the digest is still for.
- **`framework/reference/implement.md`.** Step 5's freshness paragraph is corrected.
- **`framework/reference/fold.md`.** The folded-in-scenario bullet is corrected.
- **`docs/analyze.md`.** Its review-freshness paragraph is corrected.
- **Descriptions.** `compute-review-scope`'s and `check-review-gate`'s compiled descriptions state the rule, since the binary is a primitive's canonical source.

### What the installer writes is a compiled set (AC15)

A new module, `runtime/src/primitives/installed_paths.rs`, holds the `update` destinations outside the project's artifacts:

- **Shared files:** `.githooks/ductus-pre-commit`, `.githooks/ductus-pre-push` and `.markdownlint-cli2.jsonc`.
- **`claude-style` agents:** every path under `{config_dir}/commands/{project}/`, and `{config_dir}/commands/ductus.md`.
- **`pi` agents:** every path matching `{config_dir}/prompts/{project}-*.md`, plus `{config_dir}/prompts/ductus.md` and `{config_dir}/extensions/ductus.ts`.

A directory or glob covers a deletion as it covers a change. The set is compiled in because an adopter's tree holds no `framework/bootstrap/ductus.md`, since no row of its manifest (the tables in `framework/bootstrap/ductus.md`) has a destination under `framework/`, and the runtime ships in lockstep with the framework (§runtime-boundary), so a release's set is its own manifest's.

- **Agents and layouts.** Each agent's `config_dir` and `layout` come from a table beside `AGENT_CONFIG_DIRS` in `runtime/src/host.rs`. That file's test `agent_config_dirs_match_the_registry` already holds the `config_dir` column to §Agent Registry, and now holds the `layout` column too.
- **`{project}`.** It is the tree's `[host] project`. Failing that, it is the checkout directory's name, as `Host::defaults` gives it, through one shared function.
- **Pins.** A listed path is matched as `apply-manifest` matches it (`pinned_match` in `runtime/src/primitives/apply_manifest.rs`, made `pub(crate)`), so the installer and the check agree on what a pin names (`QUAL-DELEG-001`).
- **The parity test** reads `framework/bootstrap/ductus.md` from `CARGO_MANIFEST_DIR`. It takes every destination under a heading or bold label containing `(strategy: update`: the shared-files table, the Slash commands table, and the Prompt templates, Bridge and `ductus` self-installation paragraphs. Each destination that is not an artifact must fall in the set, and each set entry must be named by one. It reads the tables with `tables_under` and `first_span` (`runtime/src/primitives/check_artifacts.rs`), as `adopter_destinations` does. It is proven to fail with an entry removed from either side (`QUAL-TEST-001`). `runtime.yml` already runs on `framework/bootstrap/ductus.md`, which its `paths:` filter lists, so no workflow changes.
- **This repository.** `.markdownlint-cli2.jsonc` is the shipped source, so `.ductus/config.toml` pins it in the first task. Each commit is judged by its own tree's pins, so a later pin would leave the commits before it no code. The other `update` paths tracked here, under `.claude/commands/ductus/` and `.pi/`, are copies `scripts/gen-claude-commands.sh` writes from `framework/`, whose sources stay code.

### Declared paths: `[[review.exempt-paths]]` (AC16)

- **Validation.** An entry is checked as `validate_disabled_entry` (`runtime/src/primitives/discover_rule_files.rs`) checks a disabled rule file. It must be a table with string `path` and `reason`, and the reason must be at least `MIN_REASON_LEN` characters once trimmed. Each failure names the entry's index, the field and the file, rendered through `toml_type_name` and `rendered` (`CFG-ENV-008`). The error is a new `PrimitiveError::InvalidExemptPath`, shaped as `InvalidDisabledRuleFile` is.
- **Patterns.** `entry_pattern` (`runtime/src/primitives/compute_review_scope.rs`) returns `None` both for a literal path and for a pattern that fails to compile. A checked variant tells the two apart, so an entry whose pattern fails halts while a plan's pattern stays lenient.
- **Registry.** The `review` section in `runtime/src/schema/config_keys.rs` gains the table `exempt-paths` with fields `path` and `reason`. So `warn_unknown_keys` reports a stray field, and 019's `the_configuration_doc_documents_the_registry` and `the_installer_documents_the_registry` fail until both documents list it.

### One rule per tree decides what is code

A `CodeRule`, in a new `runtime/src/primitives/code_rule.rs`, is built from one configuration and the spec root. It holds `[host] project`, `[pinned] files` and the exempt entries, and classifies a path in this order:

1. one of the project's artifacts (`is_project_artifact`);
2. installer-written (AC15), when not pinned;
3. exempt by the first entry in file order that matches it (AC16);
4. otherwise code.

The order counts each path left out once (spec, Edge Cases).

- **Strict and lenient builds.** A strict rule reads the configuration a primitive ends at: `at`'s tree for `check-unreviewed-code`, and the working tree for `compute-review-scope`. There, a file that does not parse, or a malformed entry, halts. A lenient rule reads a walked commit's configuration, found by `paths::resolve_config`'s tiers applied to that commit's tree. There, either fault exempts nothing, so every path outside the artifacts is code. A tree with no configuration has no pins and no entries. Lenient rules are memoized by blob id, as `Attributor` keeps each commit's plans (`runtime/src/primitives/commit_attribution.rs`). A strict build names each unknown key in `[host]`, `[pinned]` and `[review]` on stderr (`CFG-ENV-012`); a lenient one names none, since history cannot be edited.
- **Counted once.** `LeftOut` notes a path under the first class or entry it is met under, and a join keeps it there, so trees that leave one path out differently count it once. `LeftOut::prefer` then moves each path the configuration a primitive ends at also leaves out under that configuration's class or entry, so a report names the entry the operator holds.
- **Unchanged inputs.** `[paths] specs-root`, `[review] unreviewed-push` and `[artifacts] read-size-bytes` stay read from the working tree, and the checkout directory's name stands for `{project}` in a tree with no `[host] project`.
- **`check-unreviewed-code`.** It classifies each walked commit's paths by that commit's rule, in `unclaimed_code` and in the `done` spec share. A staging spec's brought paths are classified by the rule of each commit `FoldTest::brought` walks, a path some bringing commit held as code joining. Under `--since`, only `at`'s rule is strict.
- **`compute-review-scope`.** `attribute_window` classifies each commit's paths for this spec by that commit's rule. A path that every commit giving it left out, and that is not uncommitted code, leaves `scope` for `excluded`, as a path the spec does not review (spec, Behavior). Uncommitted paths and a first review's plan entries, which come with no commit, are classified by the working tree's rule. The files `first_review_reads` holds are classified by the commits that changed them, in `spec_ownership`'s walk, and a fold's brought paths by the commits that brought them, so a later pin, unpin or entry neither re-adds a path those commits left out nor drops one they held as code. A path the record leaves open or unread stays in scope, since only a review clears it.
- **`write-review`.** Its project scope reads `unclaimed_code`, so a project review's scope agrees with the check.
- **Results.** Both results gain `installed-path-count`, the paths AC15 left out, and `exempt-paths`, one `{path, count}` per entry with a count above zero, in file order. `exempt-paths-count` stays inline, and past the read size `exempt-paths` moves to `lists-file` (`BE-PAYLOAD-001`). `check-unreviewed-code`'s CLI report adds one line per such entry, naming the entry's `path` and its count. The line starts with `check-unreviewed-code:` and a single space, never the three-space indent of a path line, and holds no `was not examined:`, so neither `sed` pattern in `framework/templates/ci/adopter-generators.yml` takes it for a path or a subject. The hooks pass stderr through unparsed: `framework/bootstrap/hooks/ductus-pre-push` and `.githooks/pre-push` redirect only the call's stdout.

### AC15 and AC16 are additive

By `BE-COMPAT-001`, the change is additive:

- Three result fields are added to each of the two primitives, with one configuration key and one error that only a project writing the key can meet.
- Narrowing what is code is a behavior change. A pre-1.0 release carries it as a minor bump, recorded in `runtime/CHANGELOG.md`.

### The governing text for AC15 and AC16

- **`framework/constitution.md`.** §grounding's blast-radius rule gives unpinned installer-written paths the artifacts' checks. At `176aa024` the file was 49,000 bytes (`wc -c`), at the 49,000-byte ceiling `scripts/lint-governing-size.sh` holds it to, so the edit cuts what it adds.
- **The installer and the docs.** `framework/bootstrap/ductus.md` §Project Configuration and `docs/configuration.md` say that pinning makes an installer-written file code. They also list `exempt-paths`, and the installer's example block gains a commented entry.
- **The review reference and descriptions.** `framework/reference/review.md` §Window and coverage, and both primitives' descriptions in `runtime/src/schema/descriptions.rs`, state the rule. `check_unreviewed_code.rs`'s module doc names each input it reads from the working tree.
- **The migration stays as written.** `framework/migrations/project-review-record.md` says the seeding update's hooks and command files owe no review, which stays true under AC15. No line of it calls them code. An edited migration also reaches no adopter who already ran it (`.ductus/docs/agents/developing-ductus.md` §Exercising an installer change without a push).
- **084.** Its update-commit Edge Case and its seed-window Resolved Question, which rejected counting installed files as artifacts, are corrected and link here. Its data model gains the result fields and the key.
- **066.** Its data model, at 49,772 bytes at `176aa024`, gets only a pointer to 084's for `compute-review-scope`'s three fields.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `runtime/src/primitives/mod.rs` | Modify | `is_project_artifact`; `InvalidExemptPath` |
| `runtime/src/primitives/commit_attribution.rs` | Modify | `CommitClaims::named` |
| `runtime/src/primitives/compute_review_scope.rs` | Modify | Owed rule, attribution, tests; per-commit classification, a checked `entry_pattern` |
| `runtime/src/primitives/installed_paths.rs` | Create | AC15's set and its parity test |
| `runtime/src/primitives/code_rule.rs` | Create | One tree's rule, strict and lenient, with tests |
| `runtime/src/primitives/check_unreviewed_code.rs` | Modify | Per-commit classification, counts, module doc, tests |
| `runtime/src/primitives/spec_ownership.rs` | Modify | A first review's held files judged by the commits that changed them |
| `runtime/src/host.rs` | Modify | The `layout` column; the shared default `{project}` |
| `runtime/src/primitives/apply_manifest.rs` | Modify | `pinned_match` shared |
| `runtime/src/primitives/discover_rule_files.rs` | Modify | Entry validation shared |
| `runtime/src/primitives/check_artifacts.rs` | Modify | `tables_under` and `first_span` shared |
| `runtime/src/schema/config_keys.rs` | Modify | The `exempt-paths` table |
| `runtime/src/primitives/write_review.rs` | Modify | `unread`: resolve, refuse, render, tests |
| `runtime/src/primitives/check_review_gate.rs` | Modify | Remove check 6 and its notice, tests |
| `runtime/src/primitives/check_review_freshness.rs` | Delete | Retired primitive |
| `runtime/src/primitives/analyze_subjects.rs` | Modify | Doc comments naming the retired callers |
| `runtime/src/schema/registry.rs`, `runtime/src/schema/primitives.rs`, `runtime/src/schema/descriptions.rs` | Modify | Unregister, describe; `unread` on `ReviewBlock` and `WriteReviewArgs` |
| `runtime/src/mcp/server.rs`, `runtime/src/interpreter/mod.rs`, `runtime/src/main.rs` | Modify | Unregister |
| `runtime/tests/result_sizes.rs`, `runtime/tests/*.rs`, `runtime/tests/golden/*` | Modify | Cases, fixtures, goldens |
| `runtime/CHANGELOG.md` | Modify | Unreleased entry |
| `framework/runtime-tools.txt`, `framework/bootstrap/configure/claude.md` | Modify | Tool list, retired allow entry, regenerated block |
| `framework/constitution.md` | Modify | Division and check selection; `unread` in the review record's table |
| `framework/commands/review.md` | Modify | Step 11 passes `unread` |
| `scripts/mutation/review-read-credit.py` | Create | Mutants for `unread` |
| `specs/020-code-review/data-model.md` | Modify | The `unread` row |
| `framework/reference/review.md`, `framework/reference/implement.md`, `framework/reference/fold.md`, `framework/reference/audit.md` | Modify | Prose |
| `scripts/audit/review-freshness.sh`, `scripts/mutation/family-19-calls-the-runtime.py` | Delete | Retired family |
| `scripts/audit/run-all.sh`, `scripts/audit/README.md` | Modify | Unregister Family 19 |
| `.github/workflows/framework-checks.yml`, `.github/workflows/generators.yml` | Modify | Runtime cache keyed on runtime sources |
| `.github/workflows/runtime-release.yml`, `.github/workflows/runtime.yml` | Modify | The release audit's checkout comment; `runtime.yml`'s filters naming the deleted script |
| `AGENTS.md`, `docs/analyze.md` | Modify | Local checks, prose |
| `specs/079-review-and-analysis-work-converges/spec.md` | Modify | AC4, AC6 and two Resolved Questions point here |
| `specs/066-audit-records-and-the-completion-gate/` | Modify | Gate checks and `blocked-by` values |
| `specs/026-framework-self-audit/` | Modify | Family 19 retired |
| `specs/047-analyze-findings-durability/scenarios/analyze-record-freshness.md`, `specs/047-analyze-findings-durability/spec.md` | Modify | The review staleness check stated as retired, and the back-link |
| `specs/050-constitution/` | Modify | Back-link for the constitution change |
| `framework/bootstrap/ductus.md`, `docs/configuration.md` | Modify | What a pin does; `exempt-paths` |
| `.ductus/config.toml` | Modify | Pin `.markdownlint-cli2.jsonc` |
| `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`, `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md` | Modify | Edge Case and Resolved Question corrected; result fields and key |
| `specs/066-audit-records-and-the-completion-gate/data-model.md` | Modify | Pointer to 084's fields |
| `specs/019-config-decisions/spec.md`, `specs/022-deterministic-runtime/spec.md` | Modify | Signposts back-linking here |

## Trade-offs

- **Retiring `reviewed-digest`.** Rejected. `contracts_against_digest` still reads it to put changed contracts in a running review's scope, and adopters' records carry it, so dropping it was a schema change for no behavior gained.
- **Repointing Family 19 at code changed since a `done` spec's review.** Rejected here. Family 19's header recorded, at `fa4b0dd2`, that scoping by a plan's Affected Files flagged 42 of 48 specs, so a code-based family is new work needing its own measurement. What retiring gives up: Family 19 was built after `gvrn-v0.26.1` and `gvrn-v0.26.2` shipped with 022's durable contracts changed after its review (`2f226b58`, which built it: its comparison of durable contracts caught both). Under the reversal, a scenario added through `/{project}:amend` carries a task whose code owes the review at the gate. A hand-added one is checked against the code by nothing, as the spec's Resolved Questions accept.
- **Keeping Family 19 for unparseable records.** Rejected. `/{project}:analyze` already hard-fails a record that does not parse.
- **A released binary in CI instead of a cached build.** Rejected. A release lags `main`'s schemas, 1,083 commits at `6158d7df` (`git rev-list --count ductus-v0.59.11..6158d7df`).
- **Caching only the release binary.** Rejected. Two scripts the workflows run call `cargo build` themselves (`scripts/lint-procedure-parseability.sh`, `scripts/audit/check-zero.sh`), so with no `runtime/target` restored they would compile from scratch; caching the target directory under the source hash, with the mtimes dated back on an exact hit, makes every build a no-op.
- **Known limitation: a cache miss still compiles.** On eviction or a first push after a runtime change, a spec-only push compiles once, and the run says so.
- **Reading `framework/bootstrap/ductus.md` at run time.** Rejected. An adopter's tree does not hold it, since no manifest row's destination lies under `framework/`, and the compiled set with its parity test keeps one source.
- **Keeping AC15's and AC16's paths in scope, as artifacts are kept.** Rejected. Artifacts stay because a review reads changed contracts beside code. An installer-written or exempt path is no contract, so keeping it would have a review run for other code read it anyway.
- **Classifying by `at`'s rule alone.** Rejected by the spec's tree answer. A later pin, unpin or entry would reclassify history.

## Cross-spec impact

- **079.** AC4's annotation, AC6 and the Resolved Questions on scenario edits and attribution change.
- **066.** Its data model and scenarios list the gate's checks and `blocked-by` values.
- **026.** Its criteria and scenarios describe Family 19.
- **047.** Scenario `analyze-record-freshness` stated the review staleness check in the present tense; scenario `analyze-run-durability`'s Family 19 row is a past-tense record and stays.
- **050.** It owns the constitution's content and gains the back-link.
- **020.** Its data model's record table gains the `unread` row, back-linking here.
- **084.** Its update-commit Edge Case and seed-window answer are corrected, and its data model gains the result fields and `exempt-paths`.
- **022.** It owns the runtime's configuration keys, and gains a signpost.
- **019.** It owns `docs/configuration.md`, and gains a signpost.

Each affected spec links back here, which discharges 081's `cross-spec-impact:`, and 047 joins that list.

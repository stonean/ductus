# 025 — Rule-file opt-out via `.ductus/config.toml` Plan

Implements [025 — Rule-file opt-out via `.ductus/config.toml`](spec.md).

## Overview

When this spec was planned, the feature was a narrow, markdown-only change. There was no new module, no new parser, no new CLI surface — `.ductus/config.toml` was read ad-hoc by the agent runtime in each command that needs it, following the precedent established by [spec 020's](../020-code-review/spec.md) handling of `[review] tech-stack-verified`. This spec adds one new array-of-tables key (`[[review.disabled-rule-files]]`) and threads its consultation into `/ductus:review`'s rule-file selection step (§Behavior step 5), with discoverability notices on stdout and a one-line callout in `/ductus:status`. Two files in the spec's original Affected list are dropped after planning (see Trade-offs). Selection has since moved into 022's `discover-rule-files` primitive, which is where the malformed-entry halt of scenario `a-malformed-disabled-entry-fails-fast` lands. Since AC10 the opt-out binds `/ductus:analyze` too: an analysis reads a disabled file for its rule IDs and judges none of its rules (**Analysis honors the list (AC10)**).

## Technical Decisions

### Where the disabled list is consulted

`discover-rule-files` (`runtime/src/primitives/discover_rule_files.rs`) holds the one derivation of what the list disables, which a review's selection applies as below, and an analysis's readers as **Analysis honors the list (AC10)** says. A review's sequence (`framework/reference/review.md` §Resolve target and scope, item 5):

1. Discover `framework/rules/*.md` by directory walk.
2. Classify each file by suffix; filter the recognized set by the detected stack (existing 024 logic).
3. **New:** read `.ductus/config.toml` `[[review.disabled-rule-files]]`. For each entry:
   - If `file` matches a file in the post-stack-filter set, drop it and emit the `disabled-rule-file: <name> — <reason> (.ductus/config.toml)` notice.
   - If `file` matches a `framework/rules/` basename that was NOT selected by stack detection, emit the `disabled-rule-file (no-op): <name> not selected by stack detection` notice (no drop — there was nothing to drop).
   - If `file` does not match any `framework/rules/` basename, emit the `unknown disabled-rule-file: <name> (no such file in framework/rules/)` warning (already covered by AC3).
   - A duplicate entry follows the warn-and-skip pattern documented in `framework/reference/review.md` §Malformed and duplicate waivers. A malformed entry is different: every entry is validated before any rule file is selected, and a malformed one halts the run naming its index and the failing field (`CFG-ENV-008`; scenario `a-malformed-disabled-entry-fails-fast`).
4. Emit the existing `loading rule files: <list>` notice with disabled files excluded.

Reading order matters: the disabled-rule-file notices fire **before** the `loading rule files` notice so the stdout transcript reads top-down as "what got excluded, then what's loading."

### Notice ordering and whitespace handling

The single-line notice format is fixed by AC2. Internal whitespace (including newlines from TOML multi-line strings) in `reason` is collapsed to single spaces when emitting the stdout line — TOML `"""..."""` strings are valid input but the notice is rendered single-line. Implemented as: `reason.split_whitespace().join(' ')`-equivalent in the agent runtime, or the markdown-instruction equivalent.

### Exit code invariance

Warnings (duplicate, unknown, no-op) emit to stdout but never set the exit code. For a run that completes, `/ductus:review`'s exit code remains `1` iff `must-violations > 0` (`review.md` §Output). A malformed entry is not a warning: it halts the run before selection with `PrimitiveError::InvalidDisabledRuleFile` (`runtime/src/primitives/discover_rule_files.rs`, `validate_disabled_entries`), so the review never completes, records no `blocking`, and exits non-zero (`CFG-ENV-008`); `blocking: true` keeps meaning a MUST violation. Every `file` and `reason` a notice or the halt renders passes through `flatten_line` first, so committed config cannot forge a notice line (`BE-INPUT-011`).

That change is **breaking** under `BE-COMPAT-001`'s reading of behavior, though no field of `discover-rule-files`' result changes: a configuration that returned a selection with a `malformed …` notice now returns an error, and that notice form is gone. The runtime is pre-1.0 (`runtime/Cargo.toml`, `version`), so the release that carries it is a minor bump: Cargo counts two versions compatible when their left-most non-zero component is the same, so below 1.0 the minor version is the compatibility boundary (the Cargo Book's Specifying Dependencies page, under Default requirements). Its one consumer, `framework/commands/review.md`, ships in the same release (§runtime-boundary). This is enforced by the AC4 wording and called out again in the Output section of the updated review.md.

AC10 extends the halt to an analysis, breaking in the same sense: `discover-rule-files` under `all`, `write-analysis` and the exec walk return `InvalidDisabledRuleFile` where they returned a result, so the release carrying AC10 is a minor bump too, and AC7 states the halt.

### `/ductus:status` integration

The pipeline view `/ductus:status` shows renders a callout below the table when `[[review.disabled-rule-files]]` is non-empty (`runtime/src/primitives/pipeline_view.rs`, `config_items`, from the list `runtime/src/primitives/dashboard.rs` carries):

```text
Disabled rule files: <N> (<config file>) — <comma-separated basenames>
```

Past the view's bound it collapses to `Disabled rule files: <N> (<config file>)`. Single line; no verbose mode. Adopters who need the reasons read `.ductus/config.toml` directly. Surfacing the list at all is the AC6 contract — the dashboard is the discoverability surface, not a full pretty-printer.

The dashboard reads only each entry's `file` (`runtime/src/primitives/dashboard.rs`, `DisabledRuleFile`), so an entry missing its `file` fails `/ductus:status`'s config parse with a TOML error naming the file, while a short or missing `reason` — which the dashboard does not read — does not stop it. The named halt for every malformed shape is `/ductus:review`'s, the reader that consumes the reason. Each basename passes through `flatten_line` before the callout renders it, as in `/ductus:review`'s notices, so a newline in committed config cannot forge a dashboard line (`BE-INPUT-011`).

### Constitution edit

`framework/constitution.md` §rules' filename-suffix paragraph (spec 024's) states the opt-out in one sentence: a project may exclude a whole file, with a mandatory `reason`, from review and from `/{project}:analyze`'s judging, never from its citation checks (AC10). The constitution describes the framework's contracts; the schema and behavior live in the command files.

### Example TOML block

The canonical `.ductus/config.toml` schema example lives in `framework/bootstrap/ductus.md` §Project Configuration (showing `[pinned]` and, at the time, `[workflows]`). Add a commented-out `[[review.disabled-rule-files]]` block alongside, so adopters running through bootstrap see the schema at the same place they see the others. This replaces the spec body's reference to a project template for the config file, which `framework/templates/project/` does not hold (`git ls-files framework/templates/project`).

### Analysis honors the list (AC10)

An analysis reads a disabled file and judges none of its rules (judging only, the agent's recommendation, adopted by the operator, 2026-12-02). One derivation in `discover_rule_files.rs`, `disabled_among` over the entries `validate_disabled_entries` accepts, halting on a malformed one, returns the basenames they disable among the rule-file directory's files with the notices AC2, AC3 and AC5 define; the no-op form cannot arise, since an analysis selects every file. Each reader that builds the set of rules an analysis judges goes through it, `discover-rule-files` directly and the other two through `disabled_for_analysis`, because `rule_verdicts::standing` compares that set with the record's `rule-digest`: a reader that disagreed would read `rule-files-changed` on every run, or write the disabled rules to `unjudged-rules`, which holds `done`.

- `discover-rule-files` under `all` emits the notices, names the disabled basenames in a new `disabled` list, and leaves their rules out of `verdicts`; its closing `loading rule files:` line names the files an analysis judges, as a review's names its selection, so a disabled file is named once, in its own notice.
- `rule_verdicts::load_universe` leaves the files out, so `write-analysis` neither digests them nor records their rules unjudged.
- The exec walker's `payload::load_rules` leaves them out of the rules it asks about and of `loaded-rule-files`, and the walk emits the notices as progress lines; a malformed entry halts it through `load_rules_once`.

The read set stays whole: `selected` and `rule-files` under `all`, and the `rule-files` the walker seeds, keep every file. So `check-rule-ids` resolves a citation of a disabled rule, which a project-authored file needs, having no shipped index to fall back on (`check-rule-ids`' description); the rule-file integrity checks still read the file (**§Rules (blocking and advisory)** in `framework/reference/analyze.md`); and `check-departures` still finds its tiers (its description). A rule cited under `## Applicable Rules` whose file is disabled is not reported as a citation that does not fire (`framework/commands/analyze.md`, step 14), since no run judged it: the run's notice and the record's `rule-digest`, which omits the file, say so.

AC7 is corrected (the agent's recommendation, adopted by the operator, 2026-12-02): the key is never reported unknown and a well-formed entry never stops an analysis, but a malformed one halts it before any rule is judged (`CFG-ENV-008`), as AC4 halts a review. The text changes in the commit that lands the halt, so the ticked criterion never describes behavior the code lacks.

Cost: no new check; each of the three readers reads `.ductus/config.toml` once per run, and the disabled files' rules cost no judgment. An entry added or removed changes the judged set, so each spec's next analysis judges every rule once (`rule-files-changed`, `BE-CACHE-002`).

### `scripts/lint-ductus-toml.sh` — out of scope

No such script exists (`git ls-files scripts` lists none). The spec body Affected files row carries an `(if it exists)` qualifier, and the Q3 resolution treats `.ductus/config.toml` hygiene as a separate single-purpose tool. Adding the script as part of 025 is scope creep — the runtime's stdout notices, and its halt on a malformed entry, already cover the operator-feedback path. Defer to a future spec when demand emerges.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `framework/commands/review.md` | edit | §Inputs (add `[[review.disabled-rule-files]]` Config bullet); §Behavior step 5 (apply disabled-files filter after stack filter, emit per-entry notices); §Output (document the new notices); §Notes for adopters (one bullet on the override and a link to `.ductus/config.toml`'s `[[review.disabled-rule-files]]`) |
| `runtime/src/primitives/dashboard.rs` | edit | The dashboard carries the disabled list, which the pipeline view's callout renders (`pipeline_view.rs`, spec 080) |
| `framework/constitution.md` | edit | §rules' filename-suffix paragraph — the opt-out binds review and an analysis's judging, never its citation checks |
| `framework/bootstrap/ductus.md` | edit | Example TOML block in §Project Configuration — add a commented-out `[[review.disabled-rule-files]]` example alongside `[pinned]` (and, at the time, `[workflows]`, since sunset by 043); the key's note names both readers |
| `runtime/src/primitives/discover_rule_files.rs` | edit | The one derivation of the disabled set; under `all` its notices, the `disabled` list, and `verdicts` without the disabled rules |
| `runtime/src/primitives/rule_verdicts.rs` | edit | `load_universe` leaves disabled files out |
| `runtime/src/interpreter/payload.rs`, `runtime/src/interpreter/mod.rs` | edit | `load_rules` leaves them out and carries their notices; the walk emits them |
| `runtime/src/schema/descriptions.rs`, `runtime/src/schema/primitives.rs`, `runtime/src/primitives/mod.rs` | edit | `discover-rule-files`' and `write-analysis`' descriptions, the `all` argument, and the halt's doc |
| `framework/commands/analyze.md`, `framework/reference/analyze.md` | edit | **§Rules (blocking and advisory)** in `framework/reference/analyze.md`: what a disabled file is read for; the loaded files a yield reads; step 14 skips a disabled rule's citation |
| `README.md`, `docs/rules.md` | edit | The key stands a file down from review and from an analysis's judging |
| `specs/025-rule-opt-out/spec.md` | edit | AC7's corrected text; the section-placement Resolved Question, now with two readers; `cross-spec-impact:` |
| `specs/037-observability-backend-rules/spec.md`, `specs/088-rule-judgments-cost-only-what-changed/spec.md`, `specs/033-rule-surface-setting/plan.md` | edit | Resolved Questions and a plan quoting the old rule, corrected by tense or re-pointed to the clause that holds |
| `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`, `specs/069-accessibility-frontend-rules/spec.md`, `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md` | edit | Prose stating that no project excludes a file from an analysis, or that one judges every file |

## Trade-offs

### Considered and rejected

- **Surface `.ductus/config.toml` parsing in a shared TOML reader module.** When this spec was planned, each command's markdown instructions told the agent to read the file ad-hoc, following the precedent set by [spec 020's](../020-code-review/spec.md) handling of `[review] tech-stack-verified`, so a shared module for one new key was premature. The entries are now read in the runtime: through `discover_rule_files.rs`' `validate_disabled_entries` by every reader but the dashboard (**Analysis honors the list (AC10)**), and by `dashboard.rs` for the callout.
- **Extend `framework/commands/analyze.md` to validate `.ductus/config.toml`.** A whole-file validator in analyze would couple two unrelated concerns (artifact-vs-artifact audits vs. config hygiene); single-purpose `scripts/lint-ductus-toml.sh` is the right home if and when it exists. Since AC10 an analysis validates the disabled entries only, as one of their readers (`CFG-ENV-008`).
- **Leaving a disabled file out of an analysis altogether** (AC10). Its rules' citations would then stop resolving in `check-rule-ids`: a shipped rule's would read as not installed and go unexamined, a project-authored file's as an unknown rule, which blocks (`check-rule-ids`' description; `framework/commands/analyze.md` step 5). Declined for judging only (the agent's recommendation, adopted by the operator, 2026-12-02).
- **Filtering in each reader of the rule files.** Three copies of one rule drift, and a reader that disagrees with the others reads `rule-files-changed` on every run or leaves the disabled rules unjudged, which holds `done`.
- **A new unexamined reason for a disabled rule's citation.** A closed-set member is a corpus sweep, for a state the run's notice and the record's `rule-digest` already state.
- **Create `scripts/lint-ductus-toml.sh` as part of this spec.** Spec body line 68's `(if it exists)` qualifier and the Q3 resolution both treat the lint as a separate concern. The feature works without it — a malformed entry halts `/ductus:review` itself, naming the entry. Deferring keeps 025 narrow.
- **Verbose `/ductus:status` listing of disabled files with reasons.** The dashboard is meant to be glanceable; full reasons live in `.ductus/config.toml`. One-line callout with basenames is the AC6 contract.
- **Auto-removing malformed disabled entries.** Same posture as malformed waivers (`framework/reference/review.md` §Malformed and duplicate waivers): operator-authored state is not framework-collected garbage. The run halts naming the entry, and the operator fixes it.
- **Warning and skipping a malformed entry**, as malformed waivers do. This was the design until the owner's 2026-10-19 decision that `CFG-ENV-008` stands: a skipped entry leaves the rule file enforced while the operator believes it disabled, and a present value that does not parse fails fast rather than being dropped.

### Known limitations

- The disabled list is read once per run of each reader, with no in-process rescan or hot-reload: an edit to the entries takes effect on the next run.
- The no-op notice (`disabled-rule-file (no-op): ...`) depends on stack detection having produced a definite result. The existing tech-stack alignment gate (`review.md`, Instructions step 1) guarantees this either via `tech-stack-verified = true` or a fresh check; if both fail the run halts before step 5, so the no-op branch is never reached without a stack.
- Adopters who rename a rule file in their fork (e.g., `accessibility-frontend.md` → `a11y-frontend.md`) and forget to update `.ductus/config.toml` get the `unknown disabled-rule-file` warning and the rule file stays enforced. This is the AC3 design — quiet re-enablement would be a worse failure mode.

## Cross-spec impact

AC10 changes two shared runtime surfaces, each declared in the spec's `cross-spec-impact:` and discharged by a signpost in its owner's spec back-linking 025. A signpost owes no work, so it reopens neither owner (§spec-lifecycle).

- **022** owns `discover-rule-files` and the exec walker: `all` gains its notices, its halt and the `disabled` list, and the analyze walk judges no disabled rule.
- **082** owns the stored rule verdicts, whose judged set (`load_universe`, `standing`) leaves disabled files out.

037's and 088's Resolved Questions quote the old rule and are corrected by tense; neither owns a surface AC10 changes, so neither is declared.

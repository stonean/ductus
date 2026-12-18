# 025 — Rule opt-out via `.ductus/config.toml` Plan

Implements [025 — Rule opt-out via `.ductus/config.toml`](spec.md).

## Overview

When this spec was planned, the feature was a narrow, markdown-only change. There was no new module, no new parser, no new CLI surface — `.ductus/config.toml` was read ad-hoc by the agent runtime in each command that needs it, following the precedent established by [spec 020's](../020-code-review/spec.md) handling of `[review] tech-stack-verified`. This spec adds one new array-of-tables key (`[[review.disabled-rule-files]]`) and threads its consultation into `/ductus:review`'s rule-file selection step (Instructions step 2), with discoverability notices on stdout and a one-line callout in `/ductus:status`. Two files in the spec's original Affected list are dropped after planning (see Trade-offs). Selection has since moved into 022's `discover-rule-files` primitive, which is where the malformed-entry halt of scenario `a-malformed-disabled-entry-fails-fast` lands. Since AC10 the opt-out binds `/ductus:analyze` too: an analysis reads a disabled file for its rule IDs and judges none of its rules (**Analysis honors the list (AC10)**). Since AC11 a `[[review.disabled-rules]]` entry stands one rule down from both commands' judging through the same derivation (**One derivation of what is disabled**). Since AC23 each record names what its run had disabled, so a rule or file re-enabled later owes a review of the code judged without it (**A re-enabled rule or file owes a review (AC23)**).

## Technical Decisions

### Where the disabled list is consulted

`discover-rule-files` (`runtime/src/primitives/discover_rule_files.rs`) holds the one derivation of what the list disables, which a review's selection applies as below, and an analysis's readers as **Analysis honors the list (AC10)** says. A review's sequence (`framework/reference/review.md` §Resolve target and scope, item 5):

1. Discover `framework/rules/*.md` by directory walk.
2. Classify each file by suffix; filter the recognized set by the detected stack (existing 024 logic).
3. **New:** read `.ductus/config.toml` `[[review.disabled-rule-files]]`. For each entry:
   - If `file` matches a file in the post-stack-filter set, drop it and emit the `disabled-rule-file: <name> — <reason> (.ductus/config.toml)` notice.
   - If `file` matches a `framework/rules/` basename that was NOT selected by stack detection, emit the `disabled-rule-file (no-op): <name> not selected by stack detection` notice (no drop — there was nothing to drop).
   - If `file` does not match any `framework/rules/` basename, emit the `unknown disabled-rule-file: <name> (no such file in the rule-file directory)` warning (already covered by AC3).
   - A duplicate entry follows the warn-and-skip pattern documented in `framework/reference/review.md` §Malformed and duplicate waivers. A malformed entry is different: every entry is validated before any rule file is selected, and a malformed one halts the run naming its index and the failing field (`CFG-ENV-008`; scenario `a-malformed-disabled-entry-fails-fast`).
4. Emit the existing `loading rule files: <list>` notice with disabled files excluded.

Reading order matters: the disabled-rule-file notices fire **before** the `loading rule files` notice so the stdout transcript reads top-down as "what got excluded, then what's loading."

### Notice ordering and whitespace handling

The single-line notice format is fixed by AC2. Internal whitespace (including newlines from TOML multi-line strings) in `reason` is collapsed to single spaces when emitting the stdout line — TOML `"""..."""` strings are valid input but the notice is rendered single-line. Implemented as: `reason.split_whitespace().join(' ')`-equivalent in the agent runtime, or the markdown-instruction equivalent.

### Exit code invariance

Warnings (duplicate, unknown, no-op) emit to stdout but never set the exit code. For a run that completes, `/ductus:review`'s exit code remains `1` iff `must-violations > 0` (`framework/reference/review.md` §Output). A malformed entry is not a warning: it halts the run before selection with `PrimitiveError::InvalidDisabledRuleFile` (`runtime/src/primitives/discover_rule_files.rs`, `validate_disabled_entries`), so the review never completes, records no `blocking`, and exits non-zero (`CFG-ENV-008`); `blocking: true` keeps meaning a MUST violation. Every `file` and `reason` a notice or the halt renders passes through `flatten_line` first, so committed config cannot forge a notice line (`BE-INPUT-011`).

That change is **breaking** under `BE-COMPAT-001`'s reading of behavior, though no field of `discover-rule-files`' result changes: a configuration that returned a selection with a `malformed …` notice now returns an error, and that notice form is gone (scenario `a-malformed-disabled-entry-fails-fast`; test `every_malformed_entry_halts_naming_its_index_and_field` in `discover_rule_files.rs`). The runtime is pre-1.0 (`runtime/Cargo.toml`, `version`), so the release that carries it is a minor bump: Cargo counts two versions compatible when their left-most non-zero component is the same, so below 1.0 the minor version is the compatibility boundary (the Cargo Book's Specifying Dependencies page, under Default requirements). Its consumers, `framework/commands/review.md` and, since AC10, `framework/commands/analyze.md` (the only commands naming it in `framework/commands/`), ship in the same release (§runtime-boundary). This is enforced by the AC4 wording and stated again in item 5 of §Resolve target and scope in `framework/reference/review.md`.

AC10 extends the halt to an analysis, breaking in the same sense: `discover-rule-files` under `all`, `write-analysis` and the exec walk return `InvalidDisabledRuleFile` where they returned a result (`discover_rule_files`' own doc comment, `write_review`'s through `disabled_set`, and `rule_verdicts::load_universe` for `write-analysis`; `load_rules` in `runtime/src/interpreter/payload.rs` for the exec walk, which reports it as `ConfigUnreadable`), so the release carrying AC10 is a minor bump too, and AC7 states the halt.

AC11 to AC23 are breaking in the same sense. A `[[review.disabled-rules]]` key, which an earlier runtime reported unknown and judged past, now halts every reader when an entry is malformed (AC13), and a well-formed entry stops a rule being judged. `write-review` now refuses a finding an earlier runtime recorded (**A review judges no disabled rule (AC11)**). So the release carrying them is a minor bump, and AC13 states the halt.

### `/ductus:status` integration

The pipeline view `/ductus:status` shows renders a callout below the table when `[[review.disabled-rule-files]]` is non-empty (`runtime/src/primitives/pipeline_view.rs`, `config_items`, from the list `runtime/src/primitives/dashboard.rs` carries):

```text
Disabled rule files: <N> (<config file>) — <comma-separated basenames>
```

Past the view's bound it collapses to `Disabled rule files: <N> (<config file>)`. Since AC18 the dashboard also reads each `[[review.disabled-rules]]` entry's `rule`, carried as `disabled-rules` with its count and moved to the list file past the read size as `disabled-rule-files` is. Like the file entries, it validates none of them. `config_items` renders `Disabled rules: <N> (<config file>) — <comma-separated rule IDs>` after the files line, each ID through `view_text`, and the line collapses past the bound to `Disabled rules: <N> (<config file>)` under its own `Cut`. Single line; no verbose mode. Adopters who need the reasons read `.ductus/config.toml` directly. Surfacing the list at all is the AC6 contract — the dashboard is the discoverability surface, not a full pretty-printer.

The dashboard reads only each entry's `file` (`runtime/src/primitives/dashboard.rs`, `DisabledRuleFile`), so an entry missing its `file` fails `/ductus:status`'s config parse with a TOML error naming the file, while a short or missing `reason` — which the dashboard does not read — does not stop it. The named halt for every malformed shape is `/ductus:review`'s, the reader that consumes the reason. Each basename passes through `flatten_line` before the callout renders it, as in `/ductus:review`'s notices, so a newline in committed config cannot forge a dashboard line (`BE-INPUT-011`).

### Constitution edit

`framework/constitution.md` §rules' filename-suffix paragraph (spec 024's) states the opt-out in one sentence. Since AC22 it reads: a project may exclude a whole file or one rule, with a mandatory reason, from both commands' judging, never from citation checks. Its §text-first-artifacts tables add `disabled-rules` to the Analyze record, and `disabled-rules` and `disabled-rule-files` to the Review record. 050 owns both tables. The sentence is swept by meaning through the files the spec's Resolved Questions name. The constitution describes the framework's contracts; the schema and behavior live in the command files.

### Example TOML block

The canonical `.ductus/config.toml` schema example lives in `framework/bootstrap/ductus.md` §Project Configuration (showing `[pinned]` and, at the time, `[workflows]`). Add a commented-out `[[review.disabled-rule-files]]` block alongside, so adopters running through bootstrap see the schema at the same place they see the others. This replaces the spec body's reference to a project template for the config file, which `framework/templates/project/` does not hold (`git ls-files framework/templates/project`). AC22 adds a commented `[[review.disabled-rules]]` entry beside the file entries, and the key's note names its readers. `docs/configuration.md` documents its `rule` and `reason`: `configuration_doc_mismatches` in `runtime/src/schema/config_keys.rs` fails when that page omits a field of a table the registry holds.

### Analysis honors the list (AC10)

An analysis reads a disabled file and judges none of its rules (judging only, the agent's recommendation, adopted by the operator, 2026-12-02). One derivation in `discover_rule_files.rs`, `disabled_among` over the entries `validate_disabled_entries` accepts, halting on a malformed one, returns the basenames they disable among the rule-file directory's files with the notices AC2, AC3 and AC5 define; the no-op form cannot arise, since an analysis selects every file. Each reader that builds the set of rules an analysis judges goes through it, `discover-rule-files` directly and the other two through `disabled_set`, because `rule_verdicts::standing` compares that set with the record's `rule-digest`: a reader that disagreed would read `rule-files-changed` on every run, or write the disabled rules to `unjudged-rules`, which holds `done` (`check-review-gate`'s check 13 in `runtime/src/primitives/check_review_gate.rs`, per 066's data model).

- `discover-rule-files` under `all` emits the notices, names the disabled basenames in a new `disabled` list, and leaves their rules out of `verdicts`; its closing `loading rule files:` line names the files an analysis judges, as a review's names its selection, so a disabled file is named once, in its own notice.
- `rule_verdicts::load_universe` leaves the files out, so `write-analysis` neither digests them nor records their rules unjudged.
- The exec walker's `payload::load_rules` leaves them out of the rules it asks about and of `loaded-rule-files`, and the walk emits the notices as progress lines; a malformed entry halts it through `load_rules_once`.

The read set stays whole: `selected` and `rule-files` under `all`, and the `rule-files` the walker seeds, keep every file. So `check-rule-ids` resolves a citation of a disabled rule, which a project-authored file needs, having no shipped index to fall back on (`check-rule-ids`' description); the rule-file integrity checks still read the file (**§Rules (blocking and advisory)** in `framework/reference/analyze.md`); and `check-departures` still finds its tiers (its description). A rule cited under `## Applicable Rules` whose file is disabled is not reported as a citation that does not fire (`framework/commands/analyze.md`, step 14), since no run judged it: the run's notice and the record's `rule-digest`, which omits the file, say so.

AC7 is corrected (the agent's recommendation, adopted by the operator, 2026-12-02): the key is never reported unknown and a well-formed entry never stops an analysis, but a malformed one halts it before any rule is judged (`CFG-ENV-008`), as AC4 halts a review. The text changes in the commit that lands the halt, so the ticked criterion never describes behavior the code lacks.

Cost: no new check; each of the three readers reads `.ductus/config.toml` once per run, and the disabled files' rules cost no judgment. An entry added or removed changes the judged set, so each spec's next analysis judges every rule once (`rule-files-changed`, `BE-CACHE-002`).

### One derivation of what is disabled

Per-rule disabling (AC11, AC13–AC16) extends the one derivation in `discover_rule_files.rs` and adds no second one. It is `disabled_set`, which builds a `Disabled`, and `write-review` and `compute-review-scope` read it as the analysis readers do. `Disabled` holds the disabled files, the disabled rules and the notices for both. `discover-rule-files` under `all` builds the same value through the same function, `derive`. Every reader that judges a rule, or records what was disabled, goes through it. So the set a run judges, the set its record names and the set a later run compares cannot differ.

- **Validation (AC13).** `ReviewSection` reads `disabled-rules` as raw values beside `disabled-rule-files`. Each entry passes through `reasoned_entry(entry, "rule")`, the check that `[[review.disabled-rule-files]]` and `[[review.exempt-paths]]` entries already share, so AC13's shapes and AC1's minimum, `MIN_REASON_LEN` in `runtime/src/primitives/discover_rule_files.rs`, come from one code path. A malformed entry halts with a new `PrimitiveError::InvalidDisabledRule`, naming the config file, the entry's index and the field (`CFG-ENV-008`). It is validated where file entries are, before `compute` selects a file and before the derivation lists the directory. The exec walker maps it to `ConfigUnreadable`, as it maps the file entry's (`load_rules` in `runtime/src/interpreter/payload.rs`, whose doc comment names the variant).
- **Resolution (AC14–AC16).** Rule files are parsed for their IDs with `parse_rule_sections`, but only when an entry exists, so a project with none parses nothing new. Each entry, in config order, gets one notice, after the file entries' notices, after those of the files left to analysis at a review, and before `loading rule files:`:
  - `disabled-rule: <ID> — <reason> (<config file>)` when the rule is disabled. The reason goes through `flatten_line` and `collapse_whitespace`, as in AC2's notice (`BE-INPUT-011`).
  - `duplicate disabled-rule: <ID> — entry [<i>] ignored` when an earlier entry named it (AC15).
  - `unknown disabled-rule: <ID> (no rule file in the rule-file directory defines it)`, and the run continues (AC14). When a rule file could not be read, the warning says so and names it, since a rule it might define was not looked for (`QUAL-CLAIM-001`).
  - `disabled-rule (no-op): <ID> — <file> is not judged by this run` when every file defining the rule is disabled, or, at a review, every such file was left out of the selection (AC15).

  No tier and no deprecation label is read: any tier can be disabled (AC16), and a deprecated rule is disabled like any other while its successor stays judged (AC14).
- **Result.** `discover-rule-files` gains `disabled-rules`, the IDs disabled among the files the run judges, with `disabled-rules-count`. It appears in both modes, and `bound` moves it to the list file past the read size along with `disabled`. Both are absent when no rule is disabled, as `unreadable` is, so a project with no entry gets the result, and the review requests that embed it, unchanged. `rule-files` keeps every rule of every file it lists, so a citation still resolves (AC17) and the integrity checks still read each rule. Under `all`, `verdicts` leaves the disabled rules out.

### An analysis judges no disabled rule

This covers AC11, AC17, AC19 and AC21.

- **Readers.** Three readers each leave a disabled rule out of the rules they judge, given the derivation's rule list, just as each leaves a disabled file out through `disables`: `rule_verdicts::load_universe`, the exec walker's `payload::load_rules`, and `discover-rule-files` under `all` (`list_rules`' `loaded`).
  - `LoadedRuleFile::without` drops the rule from `rules`, which `standing` and `write-analysis` walk, and keeps it in the file's `digest` and `texts`. So a disable changes no `rule-digest` entry and does not read as `rule-files-changed`.
  - The walker drops it from `assessable` through `Disabled::disables_rule`, so no request asks about it.
  - `write-analysis` refuses a verdict for a rule no loaded file defines as assessable, and drops such a rule's stored verdict (066's data model, `write-analysis`). So it refuses a verdict naming a disabled rule and records it in neither `rule-verdicts` nor `unjudged-rules`. That covers the disabled-since half of AC19 and AC21's "no `waived` verdict".
  - A stored decision on the dropped finding expires, as one on any finding that no longer fires does (`process-decisions`' description).
- **Record.** `write-analysis` writes `disabled-rules`: the derivation's rule IDs, sorted, absent when none. It derives them and never accepts them from the caller. `AnalyzeBlock` defaults the field to none, because a record without it was written before a rule could be disabled.
- **Toggles (AC19).** `standing` takes the current disabled rules. The toggled set is the symmetric difference between them and the prior record's `disabled-rules`.
  - A rule in the toggled set, one re-enabled since, is `Stale`.
  - So is each rule whose `names` intersects the toggled set. This is tested beside `rule.names.is_disjoint(&edits.changed)`.
  - Every other verdict is reused as today. No `Currency` or `NoReuse` member is added.
  - The costs are those in the spec's Resolved Questions, *Stored verdicts when a rule is toggled*.
- **Citations and departures (AC17, AC21).**
  - The read set stays whole, so `check-rule-ids` resolves a disabled rule's citation.
  - Step 14 of `framework/commands/analyze.md` skips such a citation under `## Applicable Rules`, as it skips a disabled file's rule, reading `disabled-rules`.
  - `check-departures` reads the rule files through `discover-rule-files` under `all`. So it halts on a malformed entry (AC13), and it finds a departure's disabled rule defined and raises no finding.
  - Once the rule is re-enabled, it is in the toggled set and so is judged, and the departure entry waives it again with no edit.

### A hand-off to a disabled owner

This covers AC12 and AC20. Routing a case is the judge's reasoning, so the runtime carries the facts the judge needs and the references state the routing.

- **Requests.** The exec walker's `assessSpecQuality` and `performReview` requests gain `disabled-rules` beside `loaded-rule-files`. An interactive host reads the same list from `discover-rule-files`.
- **References.** `framework/commands/analyze.md` step 11, where a yield is judged, which **§Rules (blocking and advisory)** in `framework/reference/analyze.md` points at, and `framework/reference/review.md`'s **Report a defect under its owner** state two things:
  - When a rule hands a case to an owner that is disabled, by its own entry or its file's, the case is judged under the handing rule wherever the handing rule's Statement covers it. This extends review's existing rule for an owner whose file is not loaded (`framework/reference/review.md`, *Report a defect under its owner*).
  - A disable never narrows what another rule requires (AC20).
- **Data model.** 008's data model extends item 6 of its Verification phrasing to say the same.
- **Tests.** Tests prove the deterministic part: each request carries the disabled IDs, and a rule naming a toggled owner is judged again (AC19). No test proves that a judge routes a given case correctly.

### A review judges no disabled rule (AC11)

- At a review, `discover-rule-files` emits the rule entries' notices, and its `disabled-rules` names the IDs the passes skip. The subagent brief (`framework/reference/review.md` §Passes in a subagent) and the `performReview` request name them too.
- `write-review` refuses a finding whose `rule` is disabled, writing nothing and naming `findings[{idx}].rule`. A rule counts as disabled by its own entry, or when every file defining it is disabled. This mirrors `write-analysis` refusing a verdict for a rule it does not load. So no review records a judgment of a disabled rule, whatever the passes returned.
- **Cost:** one lookup per finding, against the derivation the AC23 record reads anyway. It retires no existing check.

### A re-enabled rule or file owes a review (AC23)

- **Record.** `write-review` writes `disabled-rules` and `disabled-rule-files` on a spec's record: the derivation's sets, each sorted, derived and never accepted from the caller.
  - `disabled-rule-files` is written on every such record, as `[]` when nothing is disabled, as `unread: []` is, because its absence marks a record written before the field (below). `disabled-rules` is absent when empty, since absence and none mean the same there.
  - They hold every resolvable entry, whatever the stack, because the writer is given no selection.
  - Every primitive that rewrites `review.md`'s frontmatter keeps both fields as they stand. A rewrite that dropped `disabled-rule-files` would silently turn the record into a legacy one.
  - A run cut short, with a skipped pass or a budget stop (`recorded_run`'s `cut_short` in `compute_review_scope.rs`), records the union of these sets and those the record at `HEAD` names, the record its own replaces once committed, read as `compute-review-scope` reads it. Not the record on disk: at a fix-round loop's last write, where a budget stop is known, that is the run's own first write, which names only the current sets (the agent's recommendation, adopted by the operator, 2026-12-17). So a restricted run that skipped a re-enabled rule's pass never clears the debt, with one exception: when that record predates `disabled-rule-files` and its configuration cannot be read, the earlier set is unknown, so the union names only what the run judged under and the report's Summary says so (`unknown_disabled_summary` in `runtime/src/primitives/write_review.rs`; `QUAL-CLAIM-001`; the agent's recommendation, adopted by the operator, 2026-12-18). Its next review is a first review in any case (spec 079, AC5 and AC6).
  - A finished run whose `unread` names a code entry of its scope, one not among the project's artifacts, while `re-enabled` owes a review records the union too, since it has not read the spec's code against the re-enabled rules: any such entry, not only one of `re-enabled.paths`, because a first review's scope and the window hold the spec's code too (the agent's recommendation, adopted by the operator, 2026-12-17). An unread changed path otherwise owes no review of its own (spec 081), so without this a run could clear the debt by naming the code it did not read.
  - The project record carries neither field. AC23 binds a spec, and no gate holds the project record.
- **What was disabled.** `compute-review-scope` reads the sets from the record at `HEAD`, as `recorded_run` reads that record.
  - `ReviewBlock` defaults `disabled-rules` to none, because no rule could be disabled before the field existed.
  - A record with no `disabled-rule-files` field takes the set from the config committed at its `reviewed-against` (the agent's recommendation, adopted by the operator, 2026-12-17). It reads that config through `code_rule::config_in` on the commit's tree, leniently, as each walked commit's configuration is read (spec 081), and keeps each entry whose `file` names a file now in the rule-file directory.
  - If the repository does not hold that commit, or its config does not parse there, the set reads as none and `re-enabled`'s `reason` says so. It never reads as "nothing disabled" silently.
- **Owed.** The re-enabled set is what the record names minus what the current derivation disables. A rule whose file is also re-enabled is counted under the file. A non-empty set owes a review:
  - `ReviewScope` and the result gain `re-enabled`, and `owes_a_review` reads it.
  - `owed-at` is `before-done` below `done`, and `now` on a `done` spec, because 084's `owed-at` classifies a review owed for code as `now` whatever the spec's status (the agent's recommendation, adopted by the operator, 2026-12-17). `owed-at` labels when the review runs and changes nothing else: on a `done` spec, `review-owed` is `true` either way, so `/ductus:review`, targeted or with `--all`, reviews it (084's scenario `review-owed-on-a-done-spec`).
  - `check-review-gate`'s review-owed message names the re-enabled rules and files beside the paths and criteria.
- **Scope.** The spec's code scope joins `scope`: what `first_review_reads` adds on a first review, the plan's entries plus the files its attributed commits changed (`spec_ownership::of_spec_or_why`), less the project's artifacts, which a rule does not judge (spec 081).
  - `re-enabled` names `rules`, `rule-files`, and `paths`, the entries the scope holds for them alone.
  - The passes judge those paths only in the pass each re-enabled rule or file belongs to (`review_pass_for_rule_file`), and only against those rules (the agent's recommendation, adopted by the operator, 2026-12-17). Every other entry is read as usual.
  - The exec walker keeps `scope-files` the same in every pass, because it is the requests' cache-stable prefix (022's data model, `performReview`). Instead every pass's request names `re-enabled`, and a pass whose own files hold no re-enabled rule skips `re-enabled.paths`. The subagent brief names the block.
  - `write-review` accepts outcomes on those paths, since the scope holds them, and a path a pass owes and leaves unread goes to `unread`. One no pass owes, as when the stack does not select the re-enabled file, does not, so that review's record clears the debt (**Known limitations**).
- **Cleared.** The record a finished review writes names the current sets, unless it left a code entry unread (**Record** above). Once it is committed, the next scope finds nothing re-enabled, just as a review clears `review-owed` once its record is committed (`check-review-gate`'s description: a review clearing it once its record is committed).
- **A malformed setting halts the gate.** `check-review-gate` returns, as its own error naming the setting, each configuration error `compute-review-scope` raises from the working tree: a key the code rule reads of the wrong type, or a malformed `[[review.disabled-rules]]`, `[[review.disabled-rule-files]]` or `[[review.exempt-paths]]` entry or `[review] commit-tag` (`malformed_setting` in `check_review_gate.rs`). Passing with guidance, the form 079's plan gives a window that cannot be read, would skip the review a re-enable owes while an entry beside it stays malformed, though `/ductus:review` and `/ductus:analyze` halt on it (`CFG-ENV-008`). A halt, as the gate already halts on a malformed `[artifacts] read-size-bytes` (`PrimitiveError::InvalidReadSize`, named in `check_review_gate.rs`' doc comment), over a new `blocked-by` kind, which would add a value to the result's contract for a case every other reader treats as an error (the agent's recommendation, adopted by the operator, 2026-12-18). Every other error, an unreadable history among them, still passes with guidance, and so does a `re-enabled` block holding only a `reason`, which owes nothing by itself: the passing gate's guidance names what the last review ran with disabled as unread (`Unexamined` in `check_review_gate.rs`; `QUAL-CLAIM-001`, found by 025's review: the agent's recommendation, adopted by the operator, 2026-12-18). **Cost:** one match on an error the read already returned; it retires nothing.

### `scripts/lint-ductus-toml.sh` — out of scope

No such script exists (`git ls-files scripts` lists none), and `.ductus/config.toml` hygiene is a separate single-purpose tool's. Adding the script as part of 025 is scope creep — the runtime's stdout notices, and its halt on a malformed entry, already cover the operator-feedback path. Defer to a future spec when demand emerges.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `framework/commands/review.md` | edit | §Inputs (add `[[review.disabled-rule-files]]` Config bullet); Instructions step 2 (apply disabled-files filter after stack filter, emit per-entry notices), the notices and the override's adopter note being in `framework/reference/review.md`'s Output and Notes for adopters; since AC22 a `[[review.disabled-rules]]` Config bullet, and steps that name the disabled rules and the `re-enabled` block to the passes |
| `runtime/src/primitives/dashboard.rs` | edit | The dashboard carries the disabled files and, since AC18, the disabled rules, which the pipeline view's callouts render (`pipeline_view.rs`, spec 080) |
| `framework/constitution.md` | edit | §rules' filename-suffix paragraph: a project may disable a whole file or one rule from both commands' judging, never from citation checks; the Analyze and Review record tables' new fields |
| `framework/bootstrap/ductus.md` | edit | Example TOML block in §Project Configuration: commented-out `[[review.disabled-rule-files]]` and `[[review.disabled-rules]]` examples alongside `[pinned]` (and, at the time, `[workflows]`, since sunset by 043's `043-workflows-sunset` spec); each key's note names both readers |
| `runtime/src/primitives/discover_rule_files.rs` | edit | The one derivation of the disabled files and rules (`disabled_set`, `Disabled`), the rule entries' validation, resolution and notices; `disabled` under `all` and `disabled-rules` in both modes; `verdicts` without the disabled files' and rules' rules |
| `runtime/src/primitives/rule_verdicts.rs` | edit | `load_universe` leaves disabled files and rules out; `standing` reads the toggled rules (AC19) |
| `runtime/src/primitives/write_analysis.rs` | edit | Writes `disabled-rules` |
| `runtime/src/primitives/write_review.rs` | edit | Refuses a finding under a disabled rule; writes `disabled-rules` and `disabled-rule-files` on a spec's record, a cut-short run's as a union, and names in its Summary an earlier set it cannot read |
| `runtime/src/primitives/invalidate_review.rs`, `runtime/src/primitives/prune_review.rs`, `runtime/src/primitives/relocate_audit_records.rs` | edit, if needed | These rewrite `review.md`'s frontmatter (`INVALIDATE_REVIEW`, `PRUNE_REVIEW` and `RELOCATE_AUDIT_RECORDS` in `runtime/src/schema/descriptions.rs`), as may any other primitive a grep of the writers finds: each keeps `disabled-rules` and `disabled-rule-files` as they stand |
| `runtime/src/primitives/compute_review_scope.rs` | edit | The re-enabled set from the record at `HEAD`, a legacy record's from the config at its `reviewed-against`; its scope, `re-enabled`, `review-owed` and `owed-at` |
| `runtime/src/primitives/check_review_gate.rs` | edit | The review-owed message names the re-enabled rules and files; the gate halts on a malformed setting the window's read halts on, and a passing gate names what of the last review's disabled sets it could not read |
| `runtime/src/primitives/check_departures.rs` | edit | Tests: a disabled rule's departure entry raises no finding, and a malformed rule entry halts |
| `runtime/src/primitives/pipeline_view.rs` | edit | The `Disabled rules:` line and its cut (AC18) |
| `runtime/src/interpreter/payload.rs`, `runtime/src/interpreter/mod.rs` | edit | `load_rules` leaves disabled files and rules out and carries their notices, which the walk emits; `assessSpecQuality` and `performReview` requests carry `disabled-rules`; every review request names `re-enabled` |
| `runtime/src/schema/descriptions.rs`, `runtime/src/schema/primitives.rs`, `runtime/src/schema/config_keys.rs`, `runtime/src/primitives/mod.rs` | edit | The descriptions of `discover-rule-files`, `write-analysis`, `write-review`, `compute-review-scope`, `check-review-gate` and `dashboard`; the result, request and record fields; the `disabled-rules` registry entry; `InvalidDisabledRule` |
| `scripts/mutation/disabled-rules-025.py`, `scripts/mutation/disabled-rule-files-in-analysis-025.py` | create, edit | Mutants for the per-rule code; the AC10 list re-anchored where the derivation moved |
| `framework/commands/analyze.md`, `framework/reference/analyze.md` | edit | **§Rules (blocking and advisory)** in `framework/reference/analyze.md`: what a disabled file or rule is read for; steps 11 and 12: no disabled rule is judged, a hand-off to a disabled owner returns (AC12) and a disable narrows no other rule (AC20); step 14 skips a disabled rule's citation |
| `framework/reference/review.md` | edit | Item 5's selection, **Report a defect under its owner** (AC12), §Passes in a subagent and §Window and coverage (AC23) |
| `README.md`, `docs/rules.md`, `docs/configuration.md`, `docs/shared-constitution.md` | edit | The keys stand a file or a rule down from both commands' judging; `[[review.disabled-rules]]`' fields; the shared-constitution page's contrast with rule files |
| `specs/025-rule-opt-out/spec.md` | edit | AC7's corrected text; the section-placement Resolved Question, now with two readers; `cross-spec-impact:`; AC22's schema in the body |
| `specs/008-security-rules/data-model.md`, `specs/016-cross-cutting-rules/scenarios/applicable-rules-consistency-check.md` | edit | Item 6 of the Verification phrasing (AC12); step 14's skips (AC17) |
| `specs/020-code-review/spec.md`, `specs/022-deterministic-runtime/spec.md`, `specs/050-constitution/spec.md`, `specs/066-audit-records-and-the-completion-gate/spec.md`, `specs/073-decided-rule-departures-are-recorded/spec.md`, `specs/080-deterministic-runtime-efficiency/spec.md`, `specs/081-reviews-and-checks-follow-what-changed/spec.md`, `specs/082-rule-assessments-converge-across-runs/spec.md`, and the data models of 022, 066, 080 and 082 | edit | Signposts back-linking 025, 022's and 082's extended; each data model's new field (**Data Model** below) |
| `specs/037-observability-backend-rules/spec.md`, `specs/088-rule-judgments-cost-only-what-changed/spec.md`, `specs/033-rule-surface-setting/plan.md` | edit | Resolved Questions and a plan quoting the old rule, corrected by tense or re-pointed to the clause that holds (edited by commits `560052426` and `162aafa2d`) |
| `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`, `specs/069-accessibility-frontend-rules/spec.md`, `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md` | edit | Prose stating that no project excludes a file from an analysis, or that one judges every file (edited by commits `560052426` and `162aafa2d`) |

## Data Model

025 adds no `data-model.md`. Each shape that AC11 to AC23 change lives in its owner's data model, as `disabled` was put in 022's and 080's data models (commit `f0e441e60`):

- The `[[review.disabled-rules]]` entry, `rule` and `reason`, in this spec's body (AC22) and `docs/configuration.md`.
- `analysis.md`'s `disabled-rules` and `review.md`'s `disabled-rules` and `disabled-rule-files`: in 066's data model, under `write-analysis` and `write-review`, and in the constitution's record tables (050).
- The toggle comparison of stored verdicts: in 082's data model. Its `discover-rule-files` section also changes: a rule absent from `reusable`, `judge` and `rejudge` is current and did not fire only when `disabled-rules` does not name it (082's data model states it under `discover-rule-files`' `reason`).
- `compute-review-scope`'s `re-enabled`, and `check-review-gate`'s message: in 066's data model.
- `discover-rule-files`' `disabled-rules`, and the `disabled-rules` the exec requests carry: in 022's data model.
- The dashboard's `disabled-rules` and the status line: in 080's data model.

## Trade-offs

### Considered and rejected

- **Judging a re-enable's code scope in all five passes, as a first review does.** This reads the same files but judges them against every loaded rule, more than AC23 and its cost statement require (the agent's recommendation, adopted by the operator, 2026-12-17).
- **Labelling a `done` spec's re-enable review `next-reopening`.** 084 labels a review owed for code `now`, and keeps `next-reopening` for owing criteria alone. The label changes nothing else, since `review-owed` is `true` either way (the agent's recommendation, adopted by the operator, 2026-12-17).
- **Reading a review record with no `disabled-rule-files` as none.** A file disabled before this release and re-enabled before a spec's next review would then owe that spec nothing (the agent's recommendation, adopted by the operator, 2026-12-17).
- **Dropping a disabled rule from `rule-files`' rule lists.** Those lists are the read set `check-rule-ids` and the integrity checks read, so the rule's citations would stop resolving (AC17). Instead the hosts skip the IDs `disabled-rules` names, and both writers refuse a judgment of one.
- **A `Currency` or `NoReuse` member for a toggled rule.** That is a closed-set sweep (`.ductus/docs/agents/developing-ductus.md` §Adding a member to a closed set) for what the `names` test already expresses.
- **Taking the disabled sets from `write-review`'s caller.** A host could record a set it did not run under. The writer derives them, as `write-analysis` derives `rule-digest`.

- **Surface `.ductus/config.toml` parsing in a shared TOML reader module.** When this spec was planned, each command's markdown instructions told the agent to read the file ad-hoc, following the precedent set by [spec 020's](../020-code-review/spec.md) handling of `[review] tech-stack-verified`, so a shared module for one new key was premature. The entries are now read in the runtime: through `discover_rule_files.rs`' `validate_disabled_entries` by every reader but the dashboard (`discover-rule-files` and `disabled_set` are its only callers, and `disabled_set` serves `write_review`, `rule_verdicts::load_universe`, `re_enabled` and the exec walker's `load_rules`) (**Analysis honors the list (AC10)**), and by `dashboard.rs` for the callout.
- **Extend `framework/commands/analyze.md` to validate `.ductus/config.toml`.** A whole-file validator in analyze would couple two unrelated concerns (artifact-vs-artifact audits vs. config hygiene); single-purpose `scripts/lint-ductus-toml.sh` is the right home if and when it exists. Since AC10 an analysis validates the disabled entries only, as one of their readers (`CFG-ENV-008`).
- **Leaving a disabled file out of an analysis altogether** (AC10). Its rules' citations would then stop resolving in `check-rule-ids`: a shipped rule's would read as not installed and go unexamined, a project-authored file's as an unknown rule, which blocks (`check-rule-ids`' description; `framework/commands/analyze.md` step 5). Declined for judging only (the agent's recommendation, adopted by the operator, 2026-12-02).
- **Filtering in each reader of the rule files.** Three copies of one rule drift, and a reader that disagrees with the others reads `rule-files-changed` on every run or leaves the disabled rules unjudged, which holds `done` (`check-review-gate`'s check 13).
- **A new unexamined reason for a disabled rule's citation.** A closed-set member is a corpus sweep, for a state the run's notice and the record's `rule-digest` already state.
- **Create `scripts/lint-ductus-toml.sh` as part of this spec.** The spec's original Affected list marked the lint `(if it exists)`, a separate concern. The feature works without it — a malformed entry halts `/ductus:review` itself, naming the entry. Deferring keeps 025 narrow.
- **Verbose `/ductus:status` listing of disabled files with reasons.** The dashboard is meant to be glanceable; full reasons live in `.ductus/config.toml`. One-line callout with basenames is the AC6 contract.
- **Auto-removing malformed disabled entries.** Same posture as malformed waivers (`framework/reference/review.md` §Malformed and duplicate waivers): operator-authored state is not framework-collected garbage. The run halts naming the entry, and the operator fixes it.
- **Warning and skipping a malformed entry**, as malformed waivers do. This was the design until the owner's 2026-10-19 decision that `CFG-ENV-008` stands: a skipped entry leaves the rule file enforced while the operator believes it disabled, and a present value that does not parse fails fast rather than being dropped.

### Known limitations

- The disabled list is read once per run of each reader, with no in-process rescan or hot-reload: an edit to the entries takes effect on the next run.
- The no-op notice (`disabled-rule-file (no-op): ...`) depends on stack detection having produced a definite result. The existing tech-stack alignment gate (`review.md`, Instructions step 1) guarantees this either via `tech-stack-verified = true` or a fresh check; if both fail the run halts before step 2, so the no-op branch is never reached without a stack.
- Adopters who rename a rule file in their fork (e.g., `accessibility-frontend.md` → `a11y-frontend.md`) and forget to update `.ductus/config.toml` get the `unknown disabled-rule-file` warning and the rule file stays enforced. This is the AC3 design — quiet re-enablement would be a worse failure mode. A mistyped rule ID warns as unknown and leaves the rule judged, for the same reason (AC14).
- `write-review` and `compute-review-scope` are given no stack (neither `WriteReviewArgs` nor `ComputeReviewScopeArgs` in `runtime/src/schema/primitives.rs` carries one), so a re-enabled rule file that the project's stack does not select still owes each affected spec a review. That review loads nothing new for the file, and its record clears the debt. The cost is one review run per such spec. The same holds for a rule or rule file whose header gives it to `/ductus:analyze` alone, which no review loads (`discover-rule-files`' notice "judged by analysis alone", held by `a_review_leaves_out_each_rule_file_whose_header_names_analyze_alone`): the analysis judges it again (AC19), and the review it owes clears by its record (found by 025's review, 2026-12-18).
- A re-enable owes the project record's code no read. AC23 binds a spec, and no gate holds the project record, so it records no disabled set.
- Neither `/ductus:status` nor `check-unreviewed-code` reports a review a re-enable owes on a `done` spec. Both read commits (`check-unreviewed-code`'s description; the dashboard's unreviewed-code line is that primitive's counts), and a re-enable is no commit. The review surfaces at `compute-review-scope`, and so at `/ductus:review`, targeted or with `--all`, as an owing criterion does on a `done` spec (084's scenario `review-owed-on-a-done-spec`). AC23 puts the hold at `check-review-gate`, which a `done` spec has already passed.

## Cross-spec impact

Each owner is declared in the spec's `cross-spec-impact:` and discharged by a signpost in its own spec back-linking 025. A signpost owes no work, so it reopens no owner (§spec-lifecycle). The spec's Resolved Questions, *Which specs per-rule disabling's cross-spec impact names*, give the ten owners and their surfaces. Each signpost names the change to its owner's surface:

- **022**: `discover-rule-files`' `disabled-rules` and rule notices, the exec walker's rule load and requests, the `disabled-rules` registry entry, and the dashboard's list. It extends the signpost for AC10, which said `all` gains the notices, the halt and the `disabled` list, and that the analyze walk judges no disabled file's rule (022's spec, the signpost naming 025).
- **082**: a stored verdict is not reused for a rule re-enabled since, nor for one that names a rule toggled either way (AC19). It extends the signpost for AC10, which said the judged set leaves disabled files out (082's spec, the signpost naming 025).
- **066**: the record fields `disabled-rules` in `analysis.md` and `disabled-rules` and `disabled-rule-files` in `review.md`; `compute-review-scope`'s `re-enabled`; and `check-review-gate`'s review-owed hold (AC23).
- **050**: the Filename suffix sentence and the two record tables (AC22).
- **020**: review's selection notices, the refusal of a finding under a disabled rule, and the routing of a defect whose owner is disabled (AC12).
- **080**: the `Disabled rules:` line (AC18).
- **008**: item 6 of the Verification phrasing (AC12).
- **073**: `check-departures` halts on a malformed rule entry, and a departure for a disabled rule waives nothing until the rule is re-enabled (AC21).
- **016**: the `applicable-rules-consistency-check` scenario's skips name both the disabled file's rules (AC10) and the disabled rule (AC17).
- **081**: a re-enabled rule or file makes a review owed (AC23).

037's and 088's Resolved Questions quote the old rule and are corrected by tense. Neither owns a surface this change touches (`AGENTS.md`'s ownership line names 022, 066, 067 and a feature's own primitives; 088's comparison is its AC2, reused unchanged), so neither is declared.

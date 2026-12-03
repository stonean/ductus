# 067 — Analyze and Audit Checks Plan

Implements [067 — Analyze and Audit Checks](spec.md).

## Overview

The primitives this spec specifies shipped under 022, and the first work moved their contract here — twenty-five scenarios, the data-model sections for the checks, and four acceptance criteria — and gave `check-corpus-links` the documented shape it never had. Since then this spec's own scenarios have changed the runtime: `check-artifacts`' scenario-consistency history, skipped targets and body-path family and the logical-line reading they share (tasks 5–11); the review rounds' fixes to the derive splices, the reference prefixes and `check-promotion-coverage`'s refusal; `derive-dependencies`' and `derive-references`' `unwritable` list (tasks 14 and 25); the status-gated path families (task 17); `validate-frontmatter`'s row by path (task 18); `resolve-anchor`'s judgment of references into other documents, with Family 39 gating the whole spec corpus (task 19); the `read-deprecation-labels` primitive (task 21) and `check-rule-ids`' `retired` state (task 22); `spec-integrity` and `plan-consistency` (tasks 23 and 31); the reopen-reason check (task 28); the refusal of a link out of the project (tasks 29, 30 and 33); the bounded results (tasks 32 and 35); the write guard of the two derivations (task 36); and the `line-number-citations` family (task 37); a none list item read as no open question, `plan-consistency`'s plan headings matched without regard to case, the port hint on a bare `:N` span, the orphan check's exemption of git-ignored local state, and `check-promotion-coverage`'s header row that holds no key (tasks 38 to 42); an analysis's fix of its own design finding in the run, with `write-analysis`' refusal of the deferral that skips it (task 44); and `resolve-anchor`'s judgment of each scenario's references, interactively and under `ductus exec`, and its report of the forms it does not read (task 45). Each interface change is classified under `BE-COMPAT-001` below.

## Technical Decisions

### One subject per spec, and the dependency runs one way

067 holds the deterministic checks; [066](../066-audit-records-and-the-completion-gate/spec.md) holds the records their findings feed and the gate that reads them, and 022 the parser, the protocol, the severity tiers and the shared scanners. 067 depends on both. Each links it only from a blockquoted signpost at the head of its spec, a line `derive-dependencies` takes no edge from, and elsewhere names it as a backticked slug, so the derived graph is `067 → 066 → 022` (066's `dependencies: [022-deterministic-runtime]`, 022's `[021-runtime-boundary]`) and a `derive-dependencies` run reports no cycle.

### Scenarios move with `git mv`

Each scenario is moved, not copied, so its history follows it and the rename is visible in the log. A scenario changing contracts in two specs moves with the one whose contract its Behavior mostly changes and is not split. Its `section:` is remapped to a heading of this spec, and its links into 022 or 066 become `../../022-deterministic-runtime/` and `../../066-audit-records-and-the-completion-gate/` paths. `scripts/audit/marker-list-parity.sh` reads `criterion-path-existence-family.md` by path, so it changes in the same commit as the move.

### The data model states shapes and field meanings

The sections moved from 022 keep every argument and result shape and every field meaning, including `scenario-consistency`'s referencing-task rule, which the constitution's canonical-sources map names, and drop the rationale their scenarios already state. `check-corpus-links` gains its first documented shape, taken from `runtime/src/schema/primitives.rs`.

### The routing gate keeps offering 022

`derive-routing-candidates` offers the lowest-numbered spec whose plan claims a `runtime/` path (`runtime_home` in `runtime/src/primitives/derive_routing_candidates.rs`), which stays 022. Which spec owns a primitive is the routing decision, stated in `AGENTS.md`'s Workflow entry *A change to a shared runtime surface lands in the spec that requires it*. Listing this spec's runtime files below is what scopes its review.

### `check-promotion-coverage` refuses an empty `sections`, a breaking change

Since review round 1 (`2be18da6`) the primitive refuses an empty `sections` on both surfaces rather than reporting zero counts, and the CLI's repeatable `--section` parses as empty when omitted, so an optional argument became required. `BE-COMPAT-001` classes that as breaking; it shipped with the 0.60.0 minor bump (`runtime/CHANGELOG.md`, 0.60.0), the pre-1.0 boundary for a breaking change (071's plan). The one in-repo caller, `scripts/audit/promotion-coverage.sh`, passes four `--section` flags.

### A spec records a removed rule's retirement in `retired-rules:`

`check-rule-ids` reads the optional `retired-rules:` frontmatter list of a `spec.md` (`retired_rules_and_body` in `runtime/src/primitives/check_rule_ids.rs`) and reports a citation of a listed ID that no loaded rule file defines as `retired`, never `found` and never `missing`. Choices the scenario left open:

- **The list is not a citation.** The scan reads the body when the file has frontmatter, so a listed ID is checked only by the body citations it exempts and a mistyped entry exempts only its own mistyped citation. Scanning the whole file would report every listed ID `retired` from the list line alone.
- **Only a `spec.md` is read for the list**, so the same list in a `plan.md` exempts nothing, as the scenario's "any other artifact" requires.
- **A list that cannot be read fails closed.** A non-list value, a non-string entry, or frontmatter that does not parse yields no exemption, so the citation stays the blocking `missing`; `validate-frontmatter` treats `retired-rules` as an unknown field the open-schema rule admits and checks its shape nowhere (`ductus validate-frontmatter --help`), since a malformed list can only add findings, never hide one.
- **A loaded definition wins.** A listed ID a loaded rule file still defines is `found` (or `deprecated`), as today, so the list exempts nothing until the rule is gone.
- **Retired passes without an unexamined record.** The rule was removed, so there is no text to assess and nothing the run could not read; the step 5 tally counts `missing` alone.

### `check-artifacts` walks the feature directory and skips an outward link

022's walk (`validate_feature_argument`) refuses the whole call on the first link that leaves the project, which would break 067's promise that a linked target is skipped and the run continues. `check-artifacts` therefore calls `OutwardLinks::find` (`runtime/src/primitives/mod.rs`), which runs the same walk, `collect_outward_links`, and returns every such link instead of the first refusal. `validate_feature_contained` stays: `create-feature` and `decisions` call it, and `check-artifacts` checks its own argument with it before the walk.

- **Skips, under the family `outward-link`.** The skip's family is a name of its own rather than a borrowed one, because the guard is no check and the link may be a file no family reads; reason `target-unparseable`, path the link.
- **Nothing behind a link is opened, or stat'd first.** `read_spec::read_checked_unlinked` takes a predicate and skips a covered scenario and `review.md`; `tasks.md` and `plan.md` are skipped at the call; `scenario_slugs`, `scanned_artifacts` and `body_artifacts` drop a covered path, each testing `covers` before `is_file`, and list a `scenarios/` directory that is or lies under a link as empty (`unlinked_scenario_files`) rather than listing the directory behind it. `artifact-completeness` skips a covered `plan.md` or `tasks.md`: a link that leaves the project is a file that exists, one the run declined to open, which the outward-link skip says, so it is no missing artifact.
- **A linked `spec.md` ends the run.** There is no status to gate a family on, so the result carries the skip alone, status `unreadable`, `clean: true` with a non-empty `skipped` (partially examined, `QUAL-CLAIM-001`).
- **A feature directory that is itself a link out** is still refused whole, as the argument check refuses it for every primitive.

### A path that leaves the project is `outside-project`, not `root-absent`

Both path families resolve a candidate lexically before any probe (`lexical_in_project`, `resolve_body_path` in `runtime/src/primitives/check_artifacts.rs`) and record one that leaves the project, then judge one that stays by the shared link check (`leaves_project_by_link`) and record one passing through a symbolic link that resolves outside it, as `outside-project` too. `root-absent` said "a top-level segment this repository lacks", which sits in the excluded-by-construction class that recurs on every run and is correct, so a suspect citation read as benign. The new reason `outside-project` sits in the *could not be read* class, the one a stored decision is retained against (reference §Unexamined targets, step 18). It is named in the closed sets of this spec's data model and its `check-artifacts-skipped-targets` scenario, in 045's `data-model.md` and 066's class table, and in the compiled docs of `SkippedTarget` and `unexamined_by_reason`; 045's edit reopens it, a cost the owner accepted (2026-11-12). No runtime code sorts the reasons into the two classes (a search of `runtime/src` finds no class list); the one list is `EXCLUDED_BY_CONSTRUCTION` in `scripts/analyze/analyze_lib.py`, under which a reason it does not name, `outside-project` among them, reads as could not be read, so no code beyond the two sites changes.

### Step 15 judges the reasons behind recorded decisions, advisory, with its own exec reason

The owner's answer (c) to the reopen-avoidance audit (2026-11-12): a rule alone did not stop decisions resting on a reopen, so analyze reads it where it is recorded. It is host judgment, so it joins step 15's reading of the spec and plan as one more clause, without renumbering steps 16 to 21, which are cited by number in the walker's tally (`runtime/src/interpreter/analyze_tally.rs`), in `framework/commands/analyze.md` and `framework/reference/analyze.md`, and in `done` specs' plans, 041's, 063's and 082's among them (a search for `step 16` to `step 21` across `specs/*/plan.md`). The reference states it as **Decision reasons (advisory)**: a Resolved Question or plan Trade-off whose stated reason is the reopen or review run an option would start is a finding, and one that names it beside a correctness reason is not.

- **Advisory, never gating,** because it asks for a re-examination and proves no defect.
- **A reason of its own, `decision-reasons-not-checked`,** recorded once per exec run beside step 15's `grounding-not-checked` and `integrity-not-checked` (`HOST_DETECTION` in `runtime/src/interpreter/analyze_tally.rs`), in the *could not be read* class: a run that cannot judge decisions must not look like one that found none. Step 15 then owns three exec reasons.
- **Proof.** `a_walk_records_the_decision_reasons_check_unexamined_once` fails with the reason removed from `HOST_DETECTION`, and the `analyze-basic` parity golden still matches the walker.

### The integrity checks split between a primitive and step 15

§Spec integrity and §Plan consistency split their bullets by who can judge them. The deterministic ones run in `check-artifacts` as two families (`check_spec_integrity`, `check_plan_consistency` in `runtime/src/primitives/check_artifacts.rs`), and the semantic ones (implementation code in the spec, a decision without a rationale, a plan contradicting `system.md`, and, since AC7, a plan contradicting the spec's Behavior or acceptance criteria, each a Blocking finding) are added to step 15's host reading rather than a new step, because a new step renumbers steps 16–21, which the walker, both analyze documents and `done` specs' plans cite by number, as the step 15 decision above names. Step 15 therefore owns three exec reasons, `grounding-not-checked`, the new `integrity-not-checked` and `decision-reasons-not-checked` (below), each recorded once per exec run.

- **A placeholder criterion** is empty, a placeholder word, an ellipsis, or text wholly inside `<>` or `{}`, which is one bracketed span and nothing else (`is_placeholder_criterion`): a longer phrase merely containing `TBD`, or one that starts and ends with brackets, as `<b>bold</b> output … the <i>` does, is a real criterion.
- **A plan references its spec** by a link to its `spec.md`, or by naming its feature directory or number, which is the part before the first `-` of a sequential directory and `{identifier}.{n}` of a branch-scoped one (`parse_feature_dir` tells them apart; the identifier may hold a `-`): the plans of 13 specs predating the plan template's link (10 of them `done`, counted 2026-11-15 as plans with no markdown link to their own `spec.md`) name the spec only in the title, and requiring the link would block every analysis of them. The check is a floor, not proof the plan describes that spec.
- **Technical Decisions and Affected Files** are read after dropping comments, single-line ones included, so the template's own guidance comments never satisfy them. Each heading is matched without regard to case, and a heading that is absent is reported as absent, apart from a section that exists and holds nothing. Whether a decision has a rationale stays the host's. Affected Files lists a file when it holds a list item (a `-`, `*` or `+` bullet, or digits then `.` or `)`) or table body row with text, a code span, or a word holding a `/`: the template calls the section a non-exhaustive planning aid, so the check catches a section left empty or holding its scaffold and never judges a spelling, which an earlier rule (a backticked span with a `/` or an extension) did, flagging an unbackticked `- internal/widget.go` or a bare `- Makefile` as blocking (the parent's verification, 2026-11-12).
- **The existing `check_artifacts` tests run through a helper that drops these two families**, since their fixtures are sparse specs and plans written for the family each names; the new tests call the unfiltered one.
- **Measured** at this change over the 77 specs in `specs/` with the release binary: no finding from either family.

### An analysis fixes its own design finding in the run, and `write-analysis` refuses the deferral that skips it (AC6)

A hard-fail or blocking finding at a design subject of the spec in hand (`spec.md`, `plan.md`, `data-model.md` or a scenario, the set `is_design_subject` in `runtime/src/primitives/analyze_subjects.rs` names) is fixed by an edit the operator confirms in the run, so step 20's re-check judges the fix against every loaded rule and against AC7's plan-against-spec judgment. Only the code that edit owes becomes a task. Deferring the edit whole to the spec's own `tasks.md` left the fixed text unjudged until a later cycle, which is the failure the Resolved Question of 2026-11-21 records. `framework/commands/analyze.md` steps 19 and 20 and `framework/reference/analyze.md` §Finding dispositions say so; the primitive enforces what it can see in its arguments (`refuse_design_edit_deferrals` in `runtime/src/primitives/write_analysis.rs`), before any write, as two refusals:

- **A deferral of the whole finding to the spec's own `tasks.md` is refused**: a live hard-fail or blocking finding whose `path` is a design subject of the spec being recorded and whose deferral `target` is that spec's `tasks.md`. A task, a work item or a reason beside the target changes nothing. A deferral to another spec's work, to a rule file or to a work item alone is accepted, and a finding at a path that is no design subject (`tasks.md`, `review.md`, a code file) is accepted whatever it is deferred to.
- **An undispositioned gating finding at a subject a fix of the run edited is refused.** The arguments tell the primitive that a fix edited a subject from the itemization alone: a finding recorded `live: false` (gone from the re-check, therefore fixed, which `count_dispositions` enforces) whose `path` is that subject. No input is added. The known limit is that a fix editing a file other than the one its finding cites is not seen, and a run whose fixes are all unitemized is accepted, as its record never claimed them. A host that cannot dispose a new finding at an edited subject reverts that fix and records from a fresh re-check, as step 19 reverts a fix that proves wrong, so the refusal never leaves a run with no record.
- **A `path` names its subject** either repo-relative (`{specs-root}/{feature}/plan.md`) or relative to the feature directory (`plan.md`), as hosts and tests write it; a path under another feature is not this spec's design subject. A stored deferral matched in the run is judged like a new one, since the host can drop it through `expired-decisions`; no stored decision in this repository's records defers a finding to its own `tasks.md`, measured by comparing each `specs/*/analysis.md`'s `target:` lines with its own feature's `tasks.md` path at this change.
- **`ductus exec` is unaffected**: its walker records every live finding undispositioned and itemizes no fixed finding, so neither refusal fires.
- **Proof.** Tests in `runtime/src/primitives/write_analysis.rs` show each refusal and each accepted record, and `scripts/mutation/analysis-design-fix-067.py` lists a mutant for each, each killed.

### The derivations refuse a spec that changed since they read it

`derive-dependencies` and `derive-references` read each `spec.md`, splice its frontmatter and rename the result over it, so a writer landing in that window was dropped (`BE-TXN-002`). Each spec is now read through `ReadSnapshot` (`runtime/src/primitives/mod.rs`) before its first read and written through `write_if_unchanged`; `specs/022-deterministic-runtime/plan.md` §Compare before persist states the strategy and rationale (`BE-LOCK-001`), the lock order, timeout and hold bound (`BE-LOCK-002`) and the residual. Both walk many files, so a refusal does not abort: the spec goes in the result's new `refused` list, is never counted in `updated`, and the walk goes on (`BE-TXN-004`). The CLI's gate and stderr line read the whole derivation as they do for `unwritable`, so a hook under `set -e` stops and the operator runs it again. A test seam, `compute_between`, calls a hook between each spec's read and its write, which the tests use to change the file in that window.

### `line-number-citations` reports every citation, blocking (AC5)

`check_line_number_citations` in `runtime/src/primitives/check_artifacts.rs` reads `spec.md`, `plan.md`, `tasks.md`, `data-model.md`, `research.md` and each scenario, through the outward-link guard the other families use. It reports each citation `line_citations::find` returns, and each code span `find_set_apart` returns (a line number set apart from its file, a code span holding only `:N` after the span that names the file), as one blocking finding naming the citation and its line. The definition is `066-audit-records-and-the-completion-gate`'s (`runtime/src/primitives/line_citations.rs`), which §drift-prevention's mechanical-sweep rule reads too, so removing a citation the check flags is a mechanical edit.

- **Fenced code and blockquotes are skipped, nothing else.** A line the shared `SkipScanner` reports inside a fence is not read, nor is a line opening with `>`. An HTML comment is read, since AC5 excludes only fences and blockquotes.
- **Not status-gated.** The rule holds at every status, so a `draft` spec citing a line is as wrong as a `done` one.
- **An artifact it cannot read** is recorded as the other families record one (`record_unreadable_artifact`).
- **No history is read.** Nothing is grandfathered: `050-constitution`'s sweep removes this repository's citations before the family ships, and an adopter's are reported when that spec's analysis next runs, which neither the shipped CI template nor the hook does on its own, since neither `framework/templates/ci/adopter-generators.yml` nor `framework/bootstrap/hooks/ductus-pre-commit` calls `check-artifacts` (owner, 2026-11-17).

### `resolve-anchor` judges a scenario's references, and names the forms it does not read (AC8, AC9)

`/{project}:analyze` step 4 runs `resolve-anchor` on the spec and then on each file under `scenarios/`, each with `markers-path` set to the constitution, and reports a reference with the path of the file that holds it. A scenario file it scans counts as examined; a spec with no scenarios examines none, so that reads apart from scenarios left unscanned. `scripts/analyze/detect.py` runs the same calls. Under `ductus exec` the walker's step 4 makes the same scan in one dispatch (`run_with_scenarios`), merging the scans before the result is bounded so it meets the read size once: a scenario's references carry `path`, its unresolved anchors read `<path>: <anchor>`, the result carries `scenarios-examined`, and a scenario it cannot read, or a `scenarios/` that exists and cannot be listed or leaves the project, is counted in `anchor-target-unreadable`, which the walk's tally records unexamined.

- **A bare `spec.md` in a scenario names the parent's.** A file whose directory is named `scenarios` takes `spec.md` to mean the `spec.md` beside that directory, since none can sit beside a scenario (`Documents::load`'s `parent_spec`). Any other file reads `spec.md` as before, and `../spec.md` resolves as a path as before. Rejected: requiring `../spec.md`, which reopens the scenario template's owner and has adopters rewrite each citation (owner, 2026-11-21).
- **A quoted heading after `§` is reported, never left out.** `§"Cache invalidation"` is a reference of kind `quoted-heading`: `resolved` true, `unjudged` `anchor-target-unjudgeable` (a form the check does not read, excluded by construction), counted in `quoted-heading` and in `anchor-target-unjudgeable`. No new `unjudged` reason is added, since the reasons are a closed set `write-analysis` and the tally read.
- **An unresolved reference its next line completes is `wrapped`.** The text from the `§` to the line's end, a space and the next line, judged as the reference itself is, resolving to a heading makes the unresolved reference carry `wrapped: true`, counted in `wrapped`. It stays unresolved: the remedy is unwrapping the line, and a wrapped reference is never read as passing. An explicit `**§X** in` pair is not tried, its bold delimiting the name.
- **A path leaving the project stays unjudged inside a registered `[services]` checkout.** 030's services are read for a linked spec's `status:` alone; `RESOLVE_ANCHOR` says so (owner, 2026-11-21).

### Primitive interface changes, classified under `BE-COMPAT-001`

The rule counts a new value in a response set the schema documents as closed as breaking, and this plan reads a narrowed request or a changed exit status, the CLI's machine-readable contract, as breaking too, by the rule's own intent that schema changes be additive, though the Statement does not list them. The runtime is pre-1.0, so a breaking change ships with a minor bump; the ones unreleased when this plan was written shipped with 0.60.0, but for tasks 44 and 45's, which shipped with 0.61.0 (`runtime/CHANGELOG.md`, 0.60.0 and 0.61.0). Commits carrying 067's number that change no interface — the logical-line reading and its markers (`0e484e52`, `0a157563`, `cba81b63`, `3b6e6946`, `3b2f0856`, `830e90cb`), the reference-prefix rules of `check-orphaned-references` and `rewrite-spec-links` (`d1853444`, `3fc5755a`, `54715126`, `38fc39f6`), the derive splices (`2be18da6`), the five fixes of `2e66524d` (tasks 38 to 42: a none item skipped by the one open-question parser, case-insensitive plan headings, a port span's finding wording, ignored local state skipped by `check-orphaned-references`, a header row keeping the table's keys) and the reference sweeps (`13acc295`, `bd4da459`) — change which findings fire, not the shape or the contract.

| Commit | Primitive | Interface change | Class |
| --- | --- | --- | --- |
| `107e22fb` (task 5, in 0.59.9) | `check-artifacts` | scenario-consistency's message below `done` names the remedy | additive: no field or value changes |
| `49a5b5e1` (task 6, in 0.59.9) | `check-artifacts` | `skipped` carries the existing `no-readable-state` from one more family | additive |
| `abec64ab` (task 7, in 0.59.10) | `check-artifacts` | `family` gains `body-path-existence`, and the closed `reason` set gains `never-existed` | breaking: new values of response sets documented closed, shipped in a patch release without the bump |
| `2be18da6` | `check-promotion-coverage` | an empty `sections` is refused | breaking: an optional request field became required |
| `e38f5c1f` | `check-artifacts` | `disposition-drift` findings move from blocking to advisory | breaking: a response value's meaning changed, so a caller gating on it now passes |
| `77fff147` | `apply-manifest` | the result gains `modes-kept` | additive |
| `d90d2133`, `6b0f96fd` (tasks 14, 25) | `derive-dependencies`, `derive-references` | the result gains `unwritable`, and `derive-dependencies`' `unwritable-count` too, its list moved into the file form past the read size; both exit non-zero on an unwritable spec | breaking: a run that exited 0 now exits non-zero; the fields are additive |
| `63527403` (task 17) | `check-artifacts` | the closed `reason` set gains `status-gated` and `gitignored`; the path families report at `in-progress` | breaking: new values of a closed response set |
| `286c2c09` (task 18) | `validate-frontmatter` | a path of no schema row is refused; a scenario path takes the scenario row; a `spec.md` run reports its scenarios' findings | breaking: a request accepted before is refused |
| `8651d466` (task 19) | `resolve-anchor` | references gain `unjudged` and the result two counts; a `qualified` reference can be unresolved; a basename no longer names the markers file; a malformed registry is an error; a span citation is a reference | breaking: the fields are additive, the meaning of `qualified` and of the markers match is not |
| `0e3717ce` (task 21) | `read-deprecation-labels` | a new primitive, the deprecation labels of the rule files, which `/{project}:audit` Family 40 calls | additive: a new endpoint changes no existing request or response |
| (task 22) | `check-rule-ids` | `citations` entries gain `retired` and the result `retired`, both omitted when empty; a `spec.md`'s `retired-rules:` list passes its citation of a removed rule, and the list itself is no citation | additive: a new optional state, no closed set changes, and a spec with no list reads as before |
| (033 task 10) | `check-rule-ids` | `citations` entries gain `not-installed` and the result `not-installed`, both omitted when empty; the closed `reason` set gains `rule-not-installed` | breaking: a new value of a response set documented closed, and a citation that was `missing` is now informational |
| (task 23) | `check-artifacts` | `family` gains `spec-integrity` and `plan-consistency`; the closed `reason` set gains `integrity-not-checked` (recorded by the exec walker) | breaking: new values of response sets documented closed, and a spec the checks flag now carries a blocking finding |
| `a5e60856` (task 27) | `check-artifacts` | a body-path candidate whose `..` leaves the project is recorded as a `root-absent` skip, where the family dropped it silently; task 30 replaced the reason | additive: no field or value is new and a candidate dropped before is now recorded; the reason is task 30's row |
| `a54ef591` (task 28) | `write-analysis`, the exec analyze walk | `unexamined-by-reason` gains `decision-reasons-not-checked`, recorded once per exec walk in the could-not-be-read class | breaking: a new value of a response set documented closed |
| `a1170969` (task 29) | `check-artifacts` | `skipped` gains the family `outward-link`, and a linked `spec.md` ends the run with the status `unreadable` | breaking: new values of response sets documented closed |
| `05838d8c` (task 30) | `check-artifacts` | the closed `reason` set gains `outside-project`, which a candidate that leaves the project is recorded under, no longer `root-absent` | breaking: a new value of a closed response set, and a skip that read as excluded by construction now reads as could not be read |
| `0cc0cc1e` (task 31) | `check-artifacts` | `plan-consistency` records a `plan.md` it cannot read: an `artifact-unreadable` skip below `done`, and a blocking finding at it | breaking: a `done` spec whose plan the check passed over now carries a blocking finding |
| (task 32) | `derive-references` | the result gains a count for each list, `form` and `lists-file`; past the read size its lists move to the file `lists-file` names | breaking: past the read size a list a caller read inline is absent; the fields are additive |
| `7f40a52e` (task 33) | `check-corpus-links` | a target that leaves the base, lexically or through a symbolic link, is reported broken; a tracked file or spec-root directory that is or lies under such a link is skipped `outward-link`, a new value of the closed `reason` set; the CLI exits non-zero on either | breaking: a new value of a closed response set, and a run the shipped hook passed with exit 0 now exits non-zero |
| `7f40a52e` (task 33) | `check-artifacts` | `outside-project` also covers a path that passes through a symbolic link resolving outside the project | breaking by this plan's reading: a candidate that was probed and judged is now recorded unread, though no value is new |
| `7f40a52e` (task 35) | `resolve-anchor`, `read-deprecation-labels` | the results gain a count for each list, `form` and `lists-file`; past the read size the lists move to the file `lists-file` names | breaking: past the read size a list a caller read inline is absent, which is ceasing to populate a response field; the fields are additive |
| (task 36) | `derive-dependencies`, `derive-references` | under `write` a spec changed since it was read is left unwritten and the result gains `refused` and `refused-count`, both absent at zero and the list absent in the file form; the CLI exits non-zero on a refused spec | breaking: a writing run that exited 0 and overwrote the other writer's change now exits non-zero, and `updated` no longer holds every drifted spec it names; the fields are additive |
| (task 37) | `check-artifacts` | `family` gains `line-number-citations`, a blocking family, so a spec citing a line by number now blocks its advancement | breaking: a new value of a response set documented closed, and a spec the check passed now blocks |
| (task 45) | `resolve-anchor` | references gain kind `quoted-heading`, the optional `wrapped` and the optional `path` of the scenario holding one, the result `quoted-heading` and `wrapped` counts, and the exec walker's result `scenarios-examined`; a bare `spec.md` in a scenario is the parent's, so a reference judged unjudged or unresolved against no file is now judged | breaking: a new value of `kind`, documented closed, and a reference that read as unjudged now resolves or is unresolved; the fields are additive |
| (task 44) | `write-analysis` | a hard-fail or blocking finding at a design subject of the spec recorded as deferred to the spec's own `tasks.md`, or recorded undispositioned at a subject a fixed finding of the run names, is refused | breaking: a request accepted before is refused |

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `specs/067-analyze-and-audit-checks/spec.md` | Create | The spec |
| `specs/067-analyze-and-audit-checks/data-model.md` | Create | The checks' shapes |
| `specs/067-analyze-and-audit-checks/scenarios/*.md` | Move | The twenty-five scenarios moved from 022 |
| `scripts/audit/marker-list-parity.sh` | Modify | Reads `criterion-path-existence-family.md` at its new path |
| `framework/constitution.md` | Modify | The canonical-sources row for the scenario-to-task referencing rule names this data model |
| `runtime/src/primitives/check_artifacts.rs` | Specify | `check-artifacts` |
| `runtime/src/schema/descriptions.rs` | Modify | `CHECK_ARTIFACTS` names the `line-number-citations` family and its tier (task 37) |
| `runtime/src/schema/primitives.rs` | Modify | `ArtifactFinding.family`'s list names the family (task 37) |
| `framework/reference/analyze.md` | Modify | The family's section, its scope and severity (task 37); §Finding dispositions states the in-run design fix and §Plan consistency (blocking if plan exists) the plan-against-spec judgment (task 44) |
| `scripts/mutation/line-number-citations-067.py` | Create | The mutation list proving the family reports what it should and skips what AC5 excludes (task 37) |
| `runtime/src/primitives/validate_frontmatter.rs` | Specify | `validate-frontmatter` |
| `runtime/src/primitives/traverse_deps.rs` | Specify | `traverse-deps` |
| `runtime/src/primitives/resolve_anchor.rs` | Specify | `resolve-anchor` |
| `runtime/src/primitives/check_rule_ids.rs` | Specify | `check-rule-ids` |
| `runtime/src/primitives/read_deprecation_labels.rs` | Specify | `read-deprecation-labels` |
| `runtime/src/primitives/derive_dependencies.rs` | Specify | `derive-dependencies` |
| `runtime/src/primitives/derive_references.rs` | Specify | `derive-references` |
| `runtime/src/primitives/check_corpus_links.rs` | Specify | `check-corpus-links` |
| `runtime/src/primitives/check_orphaned_references.rs` | Specify | `check-orphaned-references` |
| `runtime/src/primitives/check_command_flags.rs` | Specify | `check-command-flags` |
| `runtime/src/primitives/check_promotion_coverage.rs` | Specify | `check-promotion-coverage` (a header row keeps the previous table's keys, task 42) |
| `runtime/src/primitives/read_spec.rs` | Modify | The one open-question parser skips a none list item (task 38) |
| `runtime/src/primitives/mod.rs` | Modify | `section_line_indices_by`, the case-insensitive heading scan `plan-consistency` uses (task 39) |
| `runtime/src/interpreter/mod.rs` | Modify | The exec walker dispatches step 4's `resolve-anchor` through `run_with_scenarios`, 022's core changed for this spec (task 45) |
| `scripts/mutation/owner-reviews-067.py` | Modify | M96 to M105, the mutants of tasks 38 to 42 |
| `scripts/analyze/detect.py` | Modify | Runs `resolve-anchor` on each scenario beside the spec (task 45) |
| `scripts/tests/test-analyze-scripts.py` | Modify | Proves the scenario calls (task 45) |
| `runtime/src/primitives/write_analysis.rs` | Modify | `refuse_design_edit_deferrals`, the two AC6 refusals (task 44) |
| `runtime/src/schema/descriptions.rs` | Modify | `WRITE_ANALYSIS` states the two refusals (task 44) |
| `scripts/mutation/analysis-design-fix-067.py` | Create | One mutant per refusal and per accepted record (task 44) |
| `framework/commands/analyze.md` | Modify | Step 4 runs `resolve-anchor` on each scenario and counts them examined (task 45); steps 15, 19 and 20 carry the plan-against-spec judgment and the in-run design fix (task 44) |
| `framework/reference/review.md` | Modify | §Fix-round loop's first paragraph names the design edit an analysis's re-check reads beside its chores (task 44) |
| `runtime/CHANGELOG.md` | Modify | Each breaking or additive interface change above, in Unreleased |
| `scripts/mutation/exec-scenario-anchors-067.py` | Create | The mutants of the walker's per-scenario scan (task 45) |
| `scripts/mutation/quoted-heading-forms-067.py` | Create | One mutant per form of a quoted heading `resolve-anchor` reports (AC9) |
| `specs/022-deterministic-runtime/spec.md` | Modify | A blockquote signpost back to this spec for the walker's step 4 |
| `specs/058-findings-route-at-discovery/spec.md` | Modify | The deferred disposition's routing list excepts a gating finding at a design subject of the spec in hand, with a signpost back (task 44) |
| `specs/066-audit-records-and-the-completion-gate/spec.md` and `specs/066-audit-records-and-the-completion-gate/data-model.md` | Modify | A signpost for `write-analysis`' two refusals, and the data model's statement of them (task 44) |
| `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md` | Modify | The fix-round loop's scope names analyze's in-run design edit, with a signpost back (task 44) |
| `specs/079-review-and-analysis-work-converges/spec.md` | Modify | AC17 admits an analysis's confirmed design edit, with a signpost back and a Resolved Question |
| `framework/constitution.md` | Modify | The Fixed and operator-contact bullets of Finding dispositions (§brownfield-inbox) admit the same edit |

## Data Model

[data-model.md](data-model.md) defines the argument and result shapes of `check-artifacts` and its families, `validate-frontmatter`, `traverse-deps`, `resolve-anchor`, `read-deprecation-labels`, `check-rule-ids`, `derive-dependencies` / `derive-references`, `check-corpus-links`, `check-orphaned-references`, `check-command-flags` and `check-promotion-coverage`.

## Trade-offs

- **One new spec for the checks and the records together**, which is keeping the checks with the records in 066 — rejected: the checks have readers the records do not, the `/{project}:audit` families and the pre-commit hook. Size does not decide it: one spec holding both would carry a data model of about 40 KB (the two as built, 19,775 and 20,201 bytes by `wc -c` on 2026-10-15), some 10 KB under the 50,000-byte read size, where two keep each near 20 KB; 022's 44,823 bytes are the same either way.
- **Splitting each mixed scenario across specs** — rejected: it would rewrite each such requirement document to move part of its Behavior, when a pointer serves every reader.
- **Reporting only a citation added since the spec's diff base** — rejected (owner, 2026-11-17): the family would read history to tell new from old and leave every existing citation unreported, where the strip removes them once.
- **Detecting a prose line reference** ("lines 100-103") — rejected: a pattern broad enough to find one also flags a requirement such as the shipped hook's `# managed-by: ductus` sentinel on line 2 (`framework/bootstrap/ductus-procedure.md` §Hook Installation), so prose stays the rule's alone.
- **Known limit:** a host whose last label is also a listed extension, such as `docs.rs` with a port, reads as a citation, the definition's own limit: `line_citations::find` takes a path with no `/` by its listed extension alone.

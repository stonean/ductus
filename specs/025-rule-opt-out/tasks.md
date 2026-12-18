---
next-task: 25
---

# 025 — Rule opt-out via `.ductus/config.toml` Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 11. AC10 in the runtime: an analysis judges no disabled rule file's rules

- [x] One function in `runtime/src/primitives/discover_rule_files.rs` validates the entries and derives the disabled set with its notices; `discover-rule-files` under `all`, `rule_verdicts::load_universe` and `payload::load_rules` call it
- [x] `discover-rule-files` under `all` emits the notices and lists `disabled`, its `verdicts` leaving their rules out, while `selected` and `rule-files` keep every file; the exec walk emits the notices as progress lines
- [x] Descriptions and doc comments: `discover-rule-files`, its `all` argument, `write-analysis`, `InvalidDisabledRuleFile`
- [x] Tests over one fixture with a project-authored disabled file, in both directions: no `verdicts` list, `rule-digest` or `unjudged-rules` holds its rules; `check-rule-ids` resolves a citation of one; the notice on both paths; a malformed entry halts each reader; an entry added then removed reads `rule-files-changed` once and then reuses
- [x] AC7's corrected text, in the commit that lands the halt
- [x] Mutation-list entries for the new code, each mutant killed, and any list the moved code anchors re-anchored

- **Done when**: an analysis on either path judges no rule of a file `[[review.disabled-rule-files]]` lists, names the file in its `disabled-rule-file:` notice, still resolves a citation of its rules, and halts on a malformed entry, each proven by a test that fails without its behavior; AC7 states the halt.

## 12. AC10 in the framework and the corpus: every description of the opt-out names both readers

- [x] `framework/commands/analyze.md` step 14 and the loaded files a yield reads; **§Rules (blocking and advisory)** in `framework/reference/analyze.md`
- [x] `framework/constitution.md` §rules' filename-suffix sentence
- [x] `framework/bootstrap/ductus.md`'s note on the key, `README.md`, `docs/rules.md`
- [x] 025's section-placement Resolved Question, now with two readers; 037's and 088's Resolved Questions corrected by tense
- [x] 017's `a-secret-at-rest-is-flagged-in-every-project-shape` edge case, which says no project can exclude a file from `/{project}:analyze`; 069's design-time paragraph and 022's `exec-analyze-derives-its-list-seeds` scenario, which say an analysis loads every file, name the disabled ones
- [x] Signposts in 022's and 082's specs back-linking 025
- [x] `scripts/stale-literals.sh` run over the change, each remaining hit updated or its reason named

- **Done when**: every live artifact describing `[[review.disabled-rule-files]]` says it binds review and an analysis's judging, never its citation checks, and `check-review-gate` finds 025's cross-spec impact discharged. Starts after task 11 lands, since these artifacts state its behavior; the constitution edit also waits until no other session holds `framework/constitution.md` staged.

## 13. AC10 follow-up: clippy on the walker test, the `disabled` bound's test, and the descriptions tasks 11 and 12 missed

- [x] The exec walk test's wildcard `match` arm, which fails `runtime.yml`'s clippy on 58770da5 and 56005242, becomes a `let ... else`
- [x] A test and two mutants for `disabled` moving to the list file past the read size
- [x] `framework/reference/review.md`: an entry stands a file down from analysis too, a file left to analysis included; 033's assessment-set answer; 022's and 080's data models name `disabled` and `disabled-count`
- [x] 025's opening paragraph and the plan's derivation sentence state the code as it stands

- **Done when**: clippy passes over all targets, the bound has a test that fails without it, and no live description says the opt-out binds review alone or that `all` validates no disabled entry.

## 14. AC11 and AC13–AC16 in the runtime: one derivation of the disabled files and rules

- [x] `ReviewSection` reads `[[review.disabled-rules]]`; each entry goes through `reasoned_entry(entry, "rule")`, and a malformed one halts with `PrimitiveError::InvalidDisabledRule` before any file is selected, which the exec walker maps to `ConfigUnreadable`
- [x] `disabled_for_analysis` becomes `disabled_set` and `AnalysisDisabled` becomes `Disabled`, holding the disabled rules beside the files; rule files are parsed for their IDs only when a rule entry exists
- [x] The four rule notices, in config order after the file entries' notices: `disabled-rule:`, `duplicate disabled-rule:`, `unknown disabled-rule:` and `disabled-rule (no-op):`. Each value passes through `flatten_line`, and the reason is whitespace-collapsed
- [x] `discover-rule-files` gains `disabled-rules` and `disabled-rules-count` in both modes, moved past the read size with `disabled`; `rule-files` keeps every rule
- [x] `disabled-rules` with `rule` and `reason` in the `config_keys` registry, and its section in `docs/configuration.md`, which `configuration_doc_mismatches` reads
- [x] Descriptions and doc comments: `discover-rule-files`, its `all` argument, `InvalidDisabledRule`
- [x] Tests over one fixture, in both directions: each malformed shape halts naming the index and the field; the unknown, duplicate and no-op notices; a MUST rule and a deprecated rule disabled; the file's other rules still judged; `rule-files` still lists the disabled rule
- [x] `scripts/mutation/disabled-rules-025.py` entries for the new code, each mutant killed; `scripts/mutation/disabled-rule-files-in-analysis-025.py` re-anchored where the derivation moved

- **Done when**: The derivation every reader shares names the rules `[[review.disabled-rules]]` disables, with AC11's notice. It halts on each malformed shape AC13 names, warns on an unknown or a duplicate entry, and notes a no-op one, each proven by a test that fails without its behavior. Neither command reports the key as unknown.

## 15. AC11, AC17, AC19 and AC21 in the runtime: an analysis judges no disabled rule

- [x] `rule_verdicts::load_universe`, `payload::load_rules` and `list_rules`' `loaded` leave disabled rules out of `rules` through `LoadedRuleFile::without`, which keeps them in `digest` and `texts`, and the walker's `assessable` through `Disabled::disables_rule`, both added here because nothing calls them before this task and clippy refuses an uncalled method
- [x] `write-analysis` writes `disabled-rules`, derived; `AnalyzeBlock` reads it, defaulting to none
- [x] `standing` takes the current disabled rules and makes `Stale` each rule in the toggled set and each rule whose `names` meets it
- [x] The `assessSpecQuality` request carries `disabled-rules` beside `loaded-rule-files` (AC12)
- [x] Tests: a disable reads as no `rule-files-changed`; a verdict for a disabled rule is refused and its stored one dropped; a re-enabled rule is judged, never read as not fired; a rule naming a toggled rule is judged again and every other verdict reused; `check-rule-ids` resolves the disabled rule's citation; its departure entry raises no `check-departures` finding, records no `waived` verdict, and waives again once the rule is re-enabled; a malformed rule entry halts `check-departures`
- [x] Descriptions: `write-analysis`, and `discover-rule-files`' `verdicts`; mutation-list entries, each mutant killed

- **Done when**: On either path, an analysis judges no disabled rule and records `disabled-rules`. It judges a re-enabled rule, and each rule naming a toggled one, while reusing every other stored verdict. Each of these is proven by a test that fails without its behavior. Starts after task 14, whose derivation it reads.

## 16. AC11, AC12 and AC18 at review and status: no review records a disabled rule's judgment, and the status view names the disabled rules

- [x] `write-review` refuses a finding whose `rule` is disabled, by its own entry or by every file defining it, writing nothing and naming `findings[{idx}].rule`
- [x] The `performReview` request carries `disabled-rules` beside `loaded-rule-files` (AC12)
- [x] `dashboard.rs` carries `disabled-rules` and its count, moved to the list file past the read size; `pipeline_view::config_items` renders the `Disabled rules:` line, and its collapsed form under its own cut
- [x] Tests, in both directions: the refusal, with a finding under an enabled rule of the same file accepted; the request's IDs; the status line, and its collapse past the view's bound
- [x] Descriptions: `write-review` and `dashboard`; mutation-list entries, each mutant killed

- **Done when**: `write-review` refuses a finding under a disabled rule. The review request names the disabled IDs. `/ductus:status` shows AC18's line and collapses it past its bound. Each is proven by a test that fails without its behavior. Starts after task 14.

## 17. AC23 in the runtime: a re-enabled rule or rule file owes a review

- [x] `ReviewBlock` gains `disabled-rules` and `disabled-rule-files`. `write-review` writes them on a spec's record from the derivation: `disabled-rule-files` always, as `[]` when empty; `disabled-rules` only when non-empty. A cut-short run writes the union with the record at `HEAD`. The project record carries neither
- [x] Every other primitive that rewrites `review.md`'s frontmatter, found by a grep of the writers (`invalidate-review`, `prune-review` and `relocate-audit-records` among them), keeps both fields as they stand, each proven by a test
- [x] `compute-review-scope` reads the sets from the record at `HEAD`. A record with no `disabled-rule-files` takes them from the config at its `reviewed-against`, through `code_rule::config_in`, leniently; `re-enabled`'s `reason` names a read that failed
- [x] A non-empty re-enabled set owes a review. `re-enabled` (`rules`, `rule-files`, `paths`, `reason`) joins `ReviewScope` and the result, bounded like its other lists. `owes_a_review` reads it, and `owed-at` is `now` on a `done` spec
- [x] The spec's code scope joins `scope` as `first_review_reads` derives it; `re-enabled.paths` lists the entries the scope holds for the re-enable alone
- [x] `check-review-gate`'s review-owed message names the re-enabled rules and files
- [x] Every `performReview` request names `re-enabled`, with `scope-files` kept the same in every pass as the cache-stable prefix
- [x] Tests: a re-enable owes a review before `done` on an `in-progress` spec, and now on a `done` one, and the review's committed record clears it; a rule whose file is re-enabled counts under the file; a legacy record reads its files from the config at `reviewed-against`, and a commit the repository lacks is named in `reason`; a cut-short run does not clear the debt; a run with nothing disabled writes `disabled-rule-files: []` and triggers no legacy read; the project record names no set; every review request names `re-enabled`
- [x] Descriptions: `write-review`, `compute-review-scope`, `check-review-gate`; mutation-list entries, each mutant killed

- **Done when**: A spec whose last review ran with a rule or rule file since re-enabled is held out of `done` as review-owed. It stays held until a review that reads its code scope in that rule's pass is committed. Each case above is proven by a test that fails without its behavior. Starts after task 14.

## 18. AC12, AC20, AC22 and AC23 in the framework: the commands, references and constitution state the per-rule opt-out

- [x] `framework/commands/review.md`: a `[[review.disabled-rules]]` Config bullet under Inputs, and steps that give the passes `disabled-rules` and the `re-enabled` block; `framework/reference/review.md`: item 5's selection, **Report a defect under its owner** (AC12, AC20), §Passes in a subagent, and §Window and coverage (AC23)
- [x] `framework/commands/analyze.md` steps 11, 12 and 14, and **§Rules (blocking and advisory)** in `framework/reference/analyze.md`: a disabled rule is read and never judged; a hand-off to a disabled owner returns to the handing rule; a disable narrows no other rule
- [x] `framework/constitution.md`: the Filename suffix sentence (AC22), and the Analyze and Review record tables
- [x] `framework/bootstrap/ductus.md`: the `review.disabled-rules` key note. The commented entry landed with task 14, because `the_installer_documents_the_registry` fails while the registry holds a table the installer's block does not show
- [x] 025's body states the `[[review.disabled-rules]]` schema (AC22)
- [x] `scripts/gen-claude-commands.sh` re-run; each Layout-derived row of `framework/bootstrap/ductus.md` §Derived values walked, with its layout's impact noted in the commit

- **Done when**: AC22 holds as written. Each command and reference states what tasks 14 to 17's runtime does. The generated command copies are in sync. Starts after tasks 14 to 17 land, since these artifacts state their behavior. The constitution edit also waits until no other session holds `framework/constitution.md` staged.

## 19. The prose sweep: every live description of the opt-out names the rule entries

- [x] Sweep the constitution sentence by meaning through `framework/reference/review.md`, `framework/reference/analyze.md`, the commented config block in `framework/bootstrap/ductus.md`, `docs/`, and the 024, 025, 033 and 037 bodies; correct 037's and 088's Resolved Questions by tense
- [x] `README.md`, `docs/rules.md`, and `docs/shared-constitution.md`'s contrast between a shared constitution and rule files
- [x] `scripts/stale-literals.sh` run over the change, each remaining hit updated or its reason named

- **Done when**: No live artifact says that only a whole rule file can be disabled, or that a review or an analysis judges every rule of a file it loads. Starts after task 18.

## 20. Cross-spec impact: signposts in the ten owners back-linking 025

- [x] 022 and 082: their AC10 signposts extended to name this change; the data models of 022, 066, 080 and 082 name their new fields, and 082's says a rule absent from `reusable`, `judge` and `rejudge` is current only when `disabled-rules` does not name it. 080's data model (the Summary's line order and the collapse list) and its plan (the collapse order) name the `Disabled rules:` line after `Disabled rule files:`, as task 16's `CUT_ORDER` places it
- [x] 066, 050, 020, 080, 073 and 081: one signpost each, naming the change to the owner's surface
- [x] 008: item 6 of the Verification phrasing in its data model, and a signpost
- [x] 016: the `applicable-rules-consistency-check` scenario names the disabled file's skip (AC10) and the disabled rule's (AC17)
- [x] 066's data model beyond the new fields, each passage stating what task 17 changed: `owed-at` reads `now` on a `done` spec when a re-enable owes the review; `ownership` is present on a later review a re-enable makes read the spec's code, not on a first review alone; `unreadable` names what a re-enable's ownership read gives the spec; the **Size** paragraph's list file holds `re-enabled`; `write-review`'s record carries `disabled-rules` and `disabled-rule-files`, and writes their union with the record at `HEAD` on a run cut short or one leaving a code entry unread while a re-enable is owed. 086's plan, **Not examined**, says `ownership` is absent on a later review: corrected by tense to name the later review a re-enable owes, pointing at 025 (086's ticked AC6, which says what a first review adds, still holds; found by task 17's sweep, 2026-12-17)

- **Done when**: `check-review-gate` finds 025's cross-spec impact discharged, and each signpost names its owner's changed surface. Starts after task 18, since the signposts point at what it documents.

## 21. Disposition: the plan template's Affected Files comment understates what reads the table

- [x] The finding: `framework/templates/spec/plan.md`'s Affected Files comment calls the table a "planning aid only". But `compute-review-scope` adds each path in a row's first cell to a spec's first-review scope (066's data model, `compute-review-scope`, `plan-affected`), and commit attribution gives such a path to the one open spec whose plan lists it (083's AC17). So a bare file name there becomes an entry that is no path, as 025's plan held until `03ad656a1` — fixed: the comment now names both readers and asks for repo-relative paths (the operator's decision, 2026-12-18)
- [x] Dispose of it: fix it as a chore, editing the template comment with the rule it aligns to (§template-rule-alignment) and running `framework-checks.yml`'s steps; or defer it, with the owner's agreement, to the spec that owns `plan-affected`

- **Done when**: The template comment states that `compute-review-scope` and commit attribution read the table's first cells as repo-relative paths, or the finding is deferred to a named spec's work. Found while planning 025 (2026-12-17). It is independent of tasks 14 to 20.

## 22. Disposition out-of-spec finding: shellcheck 0.12.0 reports SC2337 on 131 `printf | grep -q` pipes in 27 scripts

- [x] `.github/workflows/framework-checks.yml` step (j), Shell static analysis — shellcheck 0.12.0, the version installed here, adds SC2337: under `pipefail`, `grep -q`'s early exit can fail its pipe on the writer's SIGPIPE. It reports 131 sites in 27 files under `scripts/`: 9 sites in 8 files of `scripts/audit/`, 13 in `scripts/check-runtime-currency.sh`, 2 in `scripts/lint-frontmatter.sh`, and 107 in 17 files of `scripts/tests/`, 24 of them in `test-install.sh`. Every finding is SC2337. The step passed in CI on `b231ca6ec`, so the runner's shellcheck predates the rule, and the step fails there once GitHub's image moves. Found running landing step 2 for task 14 (2026-12-17); no file task 14 changed is among them — fixed: each of the 131 pipes became `grep ARGS < <(WRITER)`, 130 by rewrite and 1 by hand, so no pipeline holds the early-exiting grep and shellcheck 0.12.0 reports nothing over step (j)'s 92 files (the operator's decision, 2026-12-18)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

## 23. Disposition out-of-spec finding: check-review-gate passes the review-owed check with guidance when compute-review-scope halts on a malformed configuration entry

- [x] `runtime/src/primitives/check_review_gate.rs` — `review_half_block` maps every `compute-review-scope` error to passing guidance, the form 066 gives a window it could not read. A malformed `[[review.disabled-rules]]`, `[[review.disabled-rule-files]]` or `[[review.exempt-paths]]` entry, or `[review] commit-tag`, halts `/ductus:review` and `/ductus:analyze` (`CFG-ENV-008`), yet lets the gate pass its review-owed check with that guidance. So with a re-enable owed, AC23's hold is skipped while the entry stays malformed. A probe on task 17's commit `ac9d0044a` confirmed it: a re-enabled file with a malformed rule entry beside it reached the analyze check. The guidance is surfaced, since implement shows a passing gate's guidance before the `done` transition, and only a malformed entry reaches it (found by task 17's review, 2026-12-17). The pass came from 079 (`9129d914c`), whose plan gives it to a window that cannot be read; AC23 requires the hold and `CFG-ENV-008` the fail-fast, so the fix lands in 025, which reopens nothing — deferred to task 24 (the agent's recommendation, adopted by the operator, 2026-12-18)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

## 24. AC23: the gate halts on a configuration error compute-review-scope stops on

- [ ] `review_half_block` in `runtime/src/primitives/check_review_gate.rs` returns each configuration error `compute-review-scope` raises from the working tree's configuration as the gate's own error, naming the setting (`CFG-ENV-008`), as the gate already halts on a malformed `[artifacts] read-size-bytes`; every other error still passes with guidance, as 079's plan decides for a window that cannot be read (the agent's recommendation, adopted by the operator, 2026-12-18)
- [ ] Tests, both directions: a malformed `[[review.disabled-rules]]`, `[[review.disabled-rule-files]]` or `[[review.exempt-paths]]` entry, a malformed `[review] commit-tag`, and a configuration that does not parse each halt the gate; a window outside a repository still passes with guidance
- [ ] `check-review-gate`'s compiled description and `run`'s `# Errors` doc comment name the halt; 025's plan records the decision; 066's 025 signpost names the change; a prose-claim sweep by meaning for any artifact saying the gate passes on every scope error
- [ ] `scripts/mutation/disabled-rules-025.py` entries from M88 for the new code, each mutant killed

- **Done when**: `check-review-gate` halts, naming the setting, on each configuration error `compute-review-scope` raises, and still passes with guidance on a window it cannot read, each proven by a test that fails without its behavior.

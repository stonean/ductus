---
next-task: 58
---

# 079 — Review and analysis work converges Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 44. AC34 and AC32 hold in every home of the disposition rule

083's re-plan sweeps this spec's `spec.md` for attribution claims (AC6, its two signposts, and Edge Cases *A fold* and *Unusual commits*), passages this task does not edit. Pull before editing `spec.md`, and tell the session working 083 first; whichever change lands second rebases onto the other (agreed between the two sessions, 2026-12-04).

Until this task lands, a review or analysis applies AC34 and AC32 over the shipped commands' older rule, by the operator's decision of 2026-12-04, as 063's review of that day did: a real bug goes to the operator, and the rule waives only an observation showing no bug.

The exec case is settled: under `ductus exec`, a real bug a review cannot fix mechanically is recorded undispositioned and holds `done` until a person decides it in an interactive run, as a broken contract does (the agent's recommendation, adopted by the operator, 2026-12-04). Rejected: a new extension point asking the host per bug (breaking under `BE-COMPAT-001`, and the runtime cannot tell a person's answer from the host's), halting the walk (loses the run's other findings), and today's behavior (nothing forces an interactive run). An exec analysis itemizes no finding, so its real bugs reach a person only interactively. 079's plan §Dispositions ("Under `ductus exec` nothing changes") changes with this task.

- [x] Settle first what a real bug gets under `ductus exec`, which has no operator: today a gating finding there is recorded undispositioned and blocks
- [x] `performReview`'s observation and `write-review`'s carry an optional `real-bug` flag; `write-review` lists an unfixed, unwaived, unreleased real bug's path in `open-findings` as it does a broken contract's, so `check-review-gate` holds `done` on it; the gate's and `check-artifacts`' wording names it beside a broken contract; additive, no protocol message added, with tests that fail when the hold is removed
- [x] `write-review`'s `open-findings` and `check-review-gate` (066's code) release `done` for a real bug the operator recorded as an external work item, a gating finding's included, with tests that fail when the release is removed
- [x] `runtime/tests/review_command.rs`'s gate-confirm test admits a real bug's deferral (AC32)
- [x] The constitution's §brownfield-inbox Finding dispositions: "creates work only for a gating finding" and "only one to another spec's work releases one"; 48,999 of its 49,000 bytes at `04d72746`
- [x] `framework/commands/review.md` step 10, `framework/reference/review.md` §Observations (49,966 of 50,000 bytes) and `framework/reference/analyze.md` §Finding dispositions (49,996 of 50,000)
- [x] `AGENTS.md`'s machinery line and its closed-spec line (38,996 of 39,000 bytes)
- [x] 079's opening sentence, its Behavior bullet *A run creates work only where it is owed*, its Edge Cases *A broken contract* and *A rule-decided disposition*, and its Resolved Question on how a run's findings are dispositioned; 058's spec where it states the machinery rule
- [x] A Resolved Question on 079 records AC31 to AC33's decisions, each attributed as the criteria are

- **Done when**: every listed home states AC34 and AC32's rule and none states the one AC2 and AC17 held, the release is tested, and `scripts/lint-governing-size.sh` passes

## 45. After task 44, re-judge every stored waiver against AC34 (AC33)

Its writes go through task 46's primitive, so its judging waits on task 46 (the agent's recommendation, adopted by the operator, 2026-12-07; spec.md's Resolved Question on AC31 to AC33).

The judging is done and recorded in research.md §Re-judged stored waivers. What it owes is tasks 47 to 51, the fixes, and task 52, the operator's decisions; the last box here ticks when those are done.

- [x] Start only once task 44's rule has landed, since each waiver is judged against it
- [x] The population is pinned at `f8277b86`: each `outcome: waived` entry of the `decisions:` list in `specs/*/review.md` and `specs/review.md`, 1,606 in 71 records (837 `decided-by: rule`, 769 a person's), counted by splitting each record's frontmatter `decisions:` list at its `- key:` entries
- [x] Settle how a re-judged decision is written into its record (a review run per record, or a primitive) before judging, never by hand
- [x] Each rule waiver showing a real bug is fixed when mechanical and otherwise put to the operator one at a time; a person's waiver goes back only when its reason does not address the bug

- **Done when**: AC33 holds: no record keeps the rule's waiver of a real bug, each person's waiver put back has the operator's answer, and the count judged matches the pinned population

## 46. A primitive rewrites one named decision in a review record (AC33)

- [x] Design it in plan.md and data-model.md: its name, its arguments (the feature or the project record, the decision's key, the new disposition with its companion, the real-bug mark, decided-by), its result, its refusals, and the compare-before-persist guard (BE-TXN-002); and state in spec.md what a run of it costs and which primitive it retires, or why none
- [x] Register it at the seven sites .ductus/docs/agents/developing-ductus.md §Adding or removing a runtime primitive lists, with its one description in runtime/src/schema/descriptions.rs
- [x] Tests and mutants for the rewrite and each refusal, and a runtime/CHANGELOG.md entry

- **Done when**: the primitive rewrites one named decision in a review record and leaves every other byte as it was but the `open-findings` entry that decision derives (the agent's recommendation, adopted by the operator, 2026-12-07), refuses what it must, and each test's mutant is killed

## 47. Fix the real bugs task 45 found in artifact text (AC33)

Each was read against its stored reason and the source before its fix; the items the judges named here that proved no bug on that reading are no work.

- [x] 034's Boundaries bullet and `framework/rules/performance-backend.md` `BE-POOL-005` describe `BE-COORD-003` without its loss-tolerant and must-stay-consistent scoping
- [x] 066's data model Size paragraph says `performReview`'s request names every in-scope file whole, while 022's data model skips one the runtime cannot read
- [x] `.ductus/docs/agents/developing-ductus.md` §Adding or removing a runtime primitive left out a removed tool's allow entry in `RETIRED_ALLOW` and `framework/bootstrap/configure/claude.md` step 4; that no check catches the omission is task 52's
- [x] 013's AC3 said the schema applies to spec and scenario files only, while the constitution also requires it on the two audit records (found beside a stored waiver judged no bug)

- **Done when**: each is corrected on disk and each stored rule waiver of it is rewritten `fixed` through `rewrite-decision`; a reworded ticked criterion (013 AC3) stays ticked, its spec owing a review at its next close (AC4)

## 48. Fix the real bugs task 45 found in framework text (AC33)

- [x] `framework/rules/quality-cross.md` `QUAL-STUB-001` yields a published API schema to `api-backend.md`'s `BE-SCHEMA-002` with no load condition, which 008's data model (Verification phrasing, item 6) requires
- [x] `framework/commands/review.md` step 11 does not say that a fixed observation whose fix removed the file it names is recorded with no path, so a host passing the deleted path has the whole write refused (086's AC1)
- [x] 020's ticked AC3 says the command loads both security rule files, while 024's suffix rule and 033's `[rules]` surfaces select them by surface: correct it to that selection, owing 020 a review at its next close
- [x] 030 reads a `[services]` path from committed config uncontained, as 022's AC29 decides, but records no `departs: BE-INPUT-004`, as 055 does for `[constitutions.*]`: add the departure with 022 AC29 as its reason
- [x] `framework/bootstrap/configure/claude.md`'s Instructions call `merge-permissions` but carry no host-integration pointer, which the constitution's §runtime-host-integration requires of a command's Instructions
- [x] `framework/commands/review.md` step 7.1, `framework/commands/plan.md` step 1 and `framework/commands/clarify.md` steps 2 and 5 read `read-spec` or `traverse-deps` lists with no file-form clause, which 080's 2026-11-19 decision requires of a content reader; reachable under a smaller adopter read size

- **Done when**: each is corrected on disk, or, proving not mechanical, is put to the operator under task 52; `scripts/gen-claude-commands.sh` is run after a command edit; `scripts/lint-governing-size.sh` and the framework-checks steps pass; and each stored rule waiver of it is rewritten `fixed` through `rewrite-decision`

## 49. Fix the real bugs task 45 found in the installer (AC33)

Task 48's pointer in `framework/bootstrap/configure/claude.md` is a bootstrap change too, so the scratch-adopter bootstrap this task's done-when names covers it; the operator chose to run it (2026-12-07). Each item's waiver is rewritten as task 50's were: `rewrite-decision` with `fixed` and `by-rule`, the key and `decided-at` read from the `decisions:` entry of the record its item names, once the fix is on disk and its checks pass.

- [x] `framework/bootstrap/ductus.md`'s and `framework/bootstrap/configure/pi.md`'s command lines leave each `{tempdir}` operand and each path under it unquoted, so a `TMPDIR` holding whitespace splits them on Linux, where `mktemp -d -t` places it under `TMPDIR`. 048's plan held this unsupported by the operator's waiver of 2026-11-12, which the operator reversed: quote them, and correct that plan (the agent's recommendation, adopted by the operator, 2026-12-07) (waivers stored in 022's and 048's `review.md`)
- [x] `framework/bootstrap/hooks/ductus-pre-commit` and `ductus-pre-push` fall back to a bare `ductus` on `PATH`, where 048's Resolved Question says `PATH` is not a supported install location or fallback and the constitution says the runtime is never whatever `PATH` resolves: remove the fallback and its message's mention from both, with a Family 22 case that fails without it, and correct 067's scenario `adopter-generator-promotion`, which stated the fallback (waiver stored in 048's `review.md`)
- [x] This repository's own `.githooks/pre-commit` and `.githooks/pre-push`, `scripts/audit/lib.sh`'s `ductus_bin` (which `scripts/audit/command-flag-hint-parity.sh` now calls instead of its copy) and two `scripts/tests/` scripts fell back to a `ductus` on `PATH` as the shipped hooks did: the same fallback goes (found while landing this task; no stored waiver)

- **Done when**: each is corrected on disk, or, proving not mechanical, is put to the operator under task 52; a scratch-adopter bootstrap runs per `.ductus/docs/agents/developing-ductus.md`'s Exercising an installer change, unless the operator waives it; and each stored rule waiver of it is rewritten `fixed` through `rewrite-decision`

## 50. Fix the real bugs task 45 found in scripts and hooks, each with a test that fails without its fix (AC33)

- [x] `.githooks/pre-commit` swallows a markdownlint run that reached no verdict (the npx fallback, a local exit other than 1) without a word, so a lint that did not run looks like one that passed (constitution §design-principles); 017's task 46 decided only that it never blocks
- [x] `scripts/audit/permission-wildcard-position.sh`'s `mid_wildcard` misses a leading wildcard such as `Bash(* ls)` (023's scenario `configure-permission-pattern-safety`)
- [x] `scripts/audit/primitive-promotion-candidates.sh` expands an empty `legacy_files` under `set -u`, which bash 3.2 reports as unbound, so an emptied allowlist kills Family 9
- [x] `scripts/gen-configure-mcp.sh` replaces the configure file through `mv` from `mktemp`, leaving it at mode 0600
- [x] `scripts/gen-claude-commands.sh` lets a timeout of 20 or more digits, which `[ -lt ]` cannot compare, through to `sleep`, which fails without naming the setting (`CFG-ENV-008`)
- [x] `scripts/audit/migration-coverage.sh` Family 10 checks only that a `procedure_file` exists, where 027's AC19 requires it to be `framework/migrations/{id}.md`, and never tests the id against the guard's slug rule

- **Done when**: each is fixed with a test that fails without it, or, proving not mechanical, is put to the operator under task 52; the framework-checks and generators steps pass (`scripts/run-workflow-steps.py`); and each stored rule waiver of it is rewritten `fixed` through `rewrite-decision`

## 51. Fix the real bugs task 45 found in the runtime, each with a test that fails without its fix (AC33)

Land the items as one runtime change, by `.ductus/docs/agents/developing-ductus.md` §Landing a runtime change, and rebuild `runtime/target/release/ductus` after it. The last three items are decisions applied under the operator's delegation of 2026-12-07 (task 52); `RecordFreshness::Undeterminable`'s entries are a person's waivers, rewritten `fixed` like the rest. Each item's waiver is rewritten as task 50's were: `rewrite-decision` with `fixed` and `by-rule`, the key and `decided-at` read from the `decisions:` entry of the record its item names, once the fix is on disk and its checks pass; the `invalidate_review.rs` finding was stored under two keys, and only one is still in 022's record.

- [x] `runtime/src/schema/paths.rs` `newest_existing` probes with `exists()`, which follows a link, so a dangling config or session link at a tier reads as absent and an older tier or the defaults are used without a word, where `read_record` reads a dangling link as unreadable (waiver stored in 022's `review.md`)
- [x] `runtime/src/session.rs` `ignore_everything` replaces its ignore file by rename under non-exclusive locks, where `fix_rounds::ignore_everything` creates it exclusively (waiver stored in 022's `review.md`)
- [x] `runtime/src/interpreter/mod.rs` writes a host-supplied `request-id` raw into a stderr warning, where `runtime/src/io.rs` escapes a peer's value (`BE-INPUT-011`) (waiver stored in 022's `review.md`)
- [x] `runtime/src/primitives/invalidate_review.rs` keeps a removed field's column-0 sequence item as an orphan line, so it writes a record that does not parse and reports `invalidated: true` (two stored keys) (waiver stored in 022's `review.md`)
- [x] `runtime/src/schema/primitives.rs`'s served doc on `not_a_procedure` names only several numbered lists, while the code and its compiled description also count no numbered step and too few (waiver stored in 026's, 071's and 080's `review.md`)
- [x] `runtime/src/primitives/resolve_constitutions.rs` holds a test that returns early, passing, when run as root, where its siblings panic (waiver stored in 050's `review.md`)
- [x] `runtime/src/primitives/check_artifacts.rs` `compute` aborts on a `tasks.md` that is not UTF-8 instead of recording `artifact-unreadable`, which 067's AC3 requires for the spec's own artifact (waiver stored in 067's `review.md`)
- [x] `runtime/src/primitives/pipeline_view.rs` writes a `|` in a tag or status into a Markdown table cell unescaped, splitting it (waiver stored in 080's `review.md`)
- [x] `runtime/src/primitives/compute_review_scope.rs`: a first review that stopped early records `last-run`, so the next review is no first review and drops unchanged plan entries its skipped pass never read, against this spec's Resolved Question that stopping early leaves nothing permanently unread: a first review is one whose record names no finished run, and 066's data model and `COMPUTE_REVIEW_SCOPE` say so (the agent's recommendation, applied under the operator's delegation, 2026-12-07) (waiver stored in this spec's `review.md`)
- [x] `runtime/src/primitives/measure_reopenings.rs`: a spec renamed while `in-progress` counts a `last-run` carried from before the rename as a run, against `MEASURE_REOPENINGS`'s "a value carried in from before it is none": a `last-run` already present where the spec's path first appears is carried in (waiver stored in this spec's `review.md`)
- [x] `runtime/src/schema/primitives.rs`'s served doc on `RecordFreshness::Undeterminable` names only a missing digest, while an unreadable record answers it too (a person's waiver whose reason did not address it, decided under the operator's delegation) (waiver stored in 071's, 078's and 080's `review.md`)
- [x] `runtime/src/primitives/gate_confirm.rs` writes a host-supplied `request-id` raw into the mismatch error the CLI prints on stderr, the defect the interpreter's two warnings above had (`BE-INPUT-011`): escape it as they now do (found while landing this task; no stored waiver)

- **Done when**: each is fixed with a test that fails without it, or, proving not mechanical, is put to the operator under task 52; the landing follows `.ductus/docs/agents/developing-ductus.md` §Landing a runtime change, the whole `cargo test` included where a served schema's doc changes, and a mutation list holds each new test; and each stored rule waiver of it is rewritten `fixed` through `rewrite-decision`

## 52. Put each real bug task 45 found that has no mechanical fix to the operator, one at a time (AC34, AC33)

The operator delegated all 35 to the agent's recommendations, each verified against the artifacts it rests on (2026-12-07). Each deferral went to the spec whose requirement governs the code, by the groom decision tree, after that spec was reopened, and is recorded through `rewrite-decision` with `real-bug: true`; the 17 reopened specs are 002, 008, 011, 015, 017, 018, 022, 026, 041, 048, 059, 060, 061, 066, 067, 080 and 089.

- [x] 002: `framework/bootstrap/ductus.md`'s `.gitignore` template map states no header for a template two languages share, so a re-run can append it again — deferred to 002 task 8
- [x] 008: `BE-API-001`'s Statement requires frame protection on every HTTP response while its Verification table sets it on HTML responses only (a person's waiver whose reason defers the decision) — deferred to 008 task 52
- [x] 008: `BE-AUTHN-017` and `FE-STORAGE-004` warn on the same session-cookie `Domain` defect and neither names the other, as 008's data model (rule format, item 5) requires — deferred to 008 task 52
- [x] 008: `BE-ERR-001` and `BE-ERR-003` can both fire on one unhandled exception reaching a production client and neither names the other — deferred to 008 task 52
- [x] 008: `CFG-ENV-006` hands a build-injected personal-data value to `CFG-ENV-010`, which bars only secrets, so no rule owns it — deferred to 017 task 51; task 54 released it as no real bug under AC34 (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 008 and 022: `BE-ERR-002`'s correlation ID binds a stdio request-response protocol, the runtime records no departure, and `AGENTS.md` says it never fires — deferred to 022 task 82; task 54 kept it as a real bug under AC34 (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 008: `check-rule-ids` and `section_label_lines` read a fenced rule heading or `DEPRECATED` label while `parse_rule_sections` skips fenced content — deferred to 008 task 52
- [x] 015: `git archive HEAD`, the release page's source download, carries no `LICENSE` — deferred to 015 task 8; task 54 released it as no real bug under AC34 (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 017: `.githooks/pre-commit` matches quoted `--name-only` paths against the raw `-z` list, so a staged path git quotes is never carried; the full fix reads every staged-name list NUL-delimited, in a hook the owner reshaped on 2026-11-11 — deferred to 017 task 51; task 54 released it as no real bug under AC34 (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 017 and 018: in a path-list commit the shipped hook's `derive-dependencies --staged` and `derive-references --staged` skip the named spec without a word, since the runtime reads the repository's index and never `GIT_INDEX_FILE` — deferred to 018 task 13; task 54 kept it as a real bug under AC34 (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 020: its ticked AC3 loads both security rule files unconditionally, while 024 and 033 make loading surface-dependent — fixed in 079, task 48
- [x] 022: `runtime-release.yml`'s verify-installer reads `Retry-After` as digits only, ignoring an HTTP-date (`BE-RETRY-003`) — deferred to 061 task 26; task 54 released it as no real bug under AC34 (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 022: the `writeCode` secret guard's gitignore layer fails open on a libgit2 error, and is skipped with no work tree, without a word — deferred to 022 task 82; task 54 judged it no real bug under AC34 and kept it as a broken contract (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 022: `claim_rank` ranks a directory named without its trailing slash as an exact claim, where `compute-review-scope` and 022's scenario read it as a directory — deferred to 067 task 46; task 54 released it as no real bug under AC34 (the agent's recommendation, applied under the operator's delegation, 2026-12-09)
- [x] 022: `parse_atx_heading` trims an unspaced trailing `#` (`Port to C#` reads `Port to C`) while `resolve_anchor.rs` `heading_lines` keeps a closing run; CommonMark's closing-sequence rule changes `append-task`'s title dedup and its test (three stored keys) — deferred to 022 task 82; task 54 released it as no real bug under AC34 (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 022 and 030: a `[services]` path from committed config is read with no containment check and no `departs: BE-INPUT-004` entry, though 022's AC29 states the config-sourced boundary — fixed in 079, task 48 (022 AC29 decides the boundary; 030 records the departure)
- [x] 022: no check catches a removed tool missing from `RETIRED_ALLOW` and `framework/bootstrap/configure/claude.md` step 4, so retiring an allow entry rests on the procedure alone (two stored keys) — deferred to 022 task 82; task 54 released it as no real bug under AC34 (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 026: `scripts/audit/lib.sh` `specs_root` takes the first double-quoted `specs-root` line, while the runtime parses `[paths] specs-root` as TOML from the newest config tier — deferred to 026 task 9; task 54 released it as no real bug under AC34 (the agent's recommendation, applied under the operator's delegation, 2026-12-09)
- [x] 027: Family 10 checks only that a `procedure_file` exists, not that it is `framework/migrations/{id}.md` with a slug id, so a bad entry passes the audit and aborts every adopter's `/ductus` at the guard — fixed in 079, task 50 (027 AC19 names the exact path)
- [x] 041: after `prune --reset`, `/plan` numbers from 1 again, reissuing numbers AC21 and its scenario say are never reissued, while the owner's 2026-11-12 resolution binds `append-task`'s numbering — deferred to 041 task 31; task 54 judged it no real bug under AC34 and kept it as a broken contract (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 048: the shipped hook halts with "no subcommand" when its probe's `mktemp` fails or the probe hangs, naming the wrong cause — deferred to 048 task 37; task 54 released it as no real bug under AC34 (the agent's recommendation, applied under the operator's delegation, 2026-12-09)
- [x] 048: the shipped hook falls back to a bare `ductus` on `PATH`, where the constitution's runtime boundary says the runtime is never whatever `PATH` resolves — fixed in 079, task 49 (048's Resolved Question and the constitution decide it)
- [x] 048: `framework/bootstrap/configure/claude.md` carries no host-integration pointer, though the constitution's canonical-source table names configure files as command sources — fixed in 079, task 48 (the constitution decides it)
- [x] 059: `framework/bootstrap/ductus-procedure.md` §Hook Installation leaves `{H}` and `{P}` unquoted, so a subdirectory project whose path holds a space splits them, and quoting only that form is a choice the seed's exact rule forces — deferred to 059 task 23; task 54 released it as no real bug under AC34 (the agent's recommendation, applied under the operator's delegation, 2026-12-09)
- [x] 060: `scripts/analyze/split.py --rules-json` older than a rule-file edit records the current files' digest, so `check_rule_files_current` cannot see the stale shares — deferred to 060 task 16; task 54 released it as no real bug under AC34 (the agent's recommendation, applied under the operator's delegation, 2026-12-09)
- [x] 060: the scenario `rule-judging-runs-from-repo-scripts` says settling disagreeing cells is the host's, while `scripts/analyze/combine.py` settles an addressed answer beside a not-fired cell itself, as `.ductus/docs/agents/developing-ductus.md`'s merge rule states — deferred to 060 task 16; task 54 released it as no real bug under AC34 (the agent's recommendation, applied under the operator's delegation, 2026-12-09)
- [x] 066: the exec walk halts on a refused criterion tick, while 066's scenario `criteria-are-verified-in-review` reports a refused tick beside its verdict — deferred to 066 task 35; task 54 judged it no real bug under AC34 and kept it as a broken contract (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 066: the served doc on `RecordFreshness::Undeterminable` names only a missing digest, while an unreadable record answers it too (a person's waiver whose reason does not address it; its fix is mechanical) — fixed in 079, task 51
- [x] 067: `line_citations::find` skips any token after `:` or `@`, so a path in a URL or after a bare colon goes unreported, against 067's AC5 — deferred to 066 task 35 (066 owns the definition); task 54 judged it no real bug under AC34 and kept it as a broken contract (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 079: a first review that stopped early still drops unchanged plan entries from the next review's scope, so what its skipped pass never read stays unread, against `compute_review_scope.rs`'s module doc — fixed in 079, task 51
- [x] 079: `measure-reopenings` counts a renamed `in-progress` spec's carried-in runs as this reopening's, against `MEASURE_REOPENINGS`'s description — fixed in 079, task 51
- [x] 080: the Claude copy of `review.md`'s `select:` line omits `check-unreviewed-code`, which its project-review paragraph calls first, against 080's AC29 (three stored keys) — deferred to 080 task 66; task 54 judged it no real bug under AC34 and kept it as a broken contract (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] 080: `framework/commands/review.md` step 7.1 and `framework/commands/clarify.md` steps 5 and 6 read `read-spec`'s lists with no file-form clause, outside the steps the owner's 2026-11-19 decision names, reachable under a smaller read size — fixed in 079, task 48 (080's rule of 2026-11-19 decides it)
- [x] 084: `framework/commands/groom.md`'s spec route writes an open question into a `done` spec with no guard, where `amend.md` rejects that case — deferred to 011 task 6, groom's spec
- [x] 087 and 089: the four code conventions moved to `.ductus/docs/agents/developing-ductus.md`, which `framework/reference/review.md` §Load rules does not load as normative — deferred to 089 task 10; task 54 released it as no real bug under AC34 (the agent's recommendation, applied under the operator's delegation, 2026-12-09)

- **Done when**: each has the operator's answer, given one at a time with the reopen, review and analysis each option starts, and written through `rewrite-decision` on every record storing it, a deferral's task appended first and a `done` target reopened only where `check-owed-work` reports owed work; a removed entry's answer lands where it puts the work

## 53. Give a real bug one definition, AC34's, in the constitution, and point every other home at it (AC34)

- [x] `framework/constitution.md` §brownfield-inbox states the definition AC34 gives (its sentence "a real bug in any spec's code (§bug-handling) goes to the operator" points at §bug-handling's broader "unwritten or violated requirements" today), its ceiling raised from 49,000 bytes to the 50,000-byte read size to hold it, since no cut that dropped nothing paid for it (the operator's decision, 2026-12-09; 48,991 bytes at the amend)
- [x] `framework/commands/review.md` step 10 and `framework/reference/review.md`'s Observations rules under §Write `review.md` drop their inline definitions ("a requirement of a rule, spec or scenario that code in any spec violates or one that is missing") for a pointer to §brownfield-inbox
- [x] `framework/commands/analyze.md` step 19 and `framework/reference/analyze.md` §Finding dispositions point at §brownfield-inbox in place of §bug-handling
- [x] the served docs point at it: the `real_bug` field's in `runtime/src/schema/primitives.rs` ("or missing one"), `performReview`'s observation in `runtime/src/schema/extensions.rs` and `WRITE_REVIEW` in `runtime/src/schema/descriptions.rs`; grep `docs/` and `framework/` for any other restatement, by meaning
- [x] spec.md's Resolved Question on AC31 to AC33 records the narrowing and its attribution (the agent's recommendation, adopted by the operator, 2026-12-09), and plan.md's design record says where the definition lives
- [x] a test fails when a home restates the definition or drops the pointer, beside `a_fix_and_route_step_asks_a_person_only_about_a_gating_deferral` in `runtime/tests/review_command.rs`

- **Done when**: the constitution alone defines a real bug as AC34 does, every listed home points at it and none states the definition AC31 held, the test fails without the pointer, `scripts/lint-governing-size.sh` passes, and the landing follows `.ductus/docs/agents/developing-ductus.md` §Landing a runtime change; this task comes before task 54, whose verdicts read the definition it ships

## 54. Re-judge each deferred real bug against AC34 and put each verdict to the operator (AC33, AC34)

- [x] each of the 26 deferrals task 52 lists (its body names each with its home), and the two later ones of the same kind, 011's task 8 deferred to 014 task 10 and 011's review deferring `/specify`'s brownfield capture to 023 task 27, is judged against AC34's impact bar, its stored decision read where `rewrite-decision` wrote it (`real-bug: true`, decided-by the operator)
- [x] each verdict goes to the operator one at a time, since a person's stored decision wins over the rule: one still a real bug keeps its deferral; one no longer a real bug takes the operator's answer, a waiver with its reason written through `rewrite-decision` on every record storing it, or another disposition, and its task leaves the home it was appended to, which returns to `done` through `/{project}:implement`'s completion gate when it then owes nothing
- [x] the operator sees the whole impact first: the count kept, the count released, and each spec that would close again

- **Done when**: every one of the 28 has the operator's answer under AC34, written on every record storing it, and each released task is gone from its home, with that spec's status following its owed work (§spec-lifecycle)

## 55. Settle whether an external work item releases a broken contract AC34's impact bar puts outside real bugs (AC34)

- [x] `runtime/src/primitives/write_review.rs` `open_findings` and `runtime/src/primitives/rewrite_decision.rs` release any broken contract deferred to an external work item, "since both are real bugs", and `defers_to_a_work_item`'s doc in `runtime/src/primitives/decisions.rs` and the `contract_break` field's served doc in `runtime/src/schema/primitives.rs` say a broken contract is a real bug; under AC34 one that the project's normal use does not reach, or whose effect is only cosmetic, still counts as gating but is no real bug, and the constitution's §brownfield-inbox releases a work item's deferral only for a real bug
- [x] put the choice to the operator: hold the release to a broken contract also marked `real-bug`, or state in the definition that a broken contract is always a real bug; then land it with tests that fail without it, and correct every home that states the other

- **Done when**: the operator's answer holds in the runtime, its served docs and the constitution, each changed release or hold has a test that fails without it, and the landing follows `.ductus/docs/agents/developing-ductus.md` §Landing a runtime change

## 56. Let `rewrite-decision` turn a person's deferral of a real bug into a person's waiver (AC33, AC34)

- [x] `runtime/src/primitives/rewrite_decision.rs` rewrites a stored deferral marked `real-bug: true`, on an observation's key and not `contract-break: true`, into a person's waiver and nothing else, since a real bug counts in no tier; every other deferral stays refused (the agent's recommendation, adopted by the operator, 2026-12-09)
- [x] where the deferral left the key's file in `open-findings`, the waiver takes the file out when the record counts no MUST or SHOULD violation and no undispositioned finding and no other stored decision leaves that file open, and refuses the call otherwise, since only a review re-derives the list; the result names the file it took out
- [x] `REWRITE_DECISION`, the module doc, the result's schema, `runtime/CHANGELOG.md`, and plan.md's section on rewriting a decision say so; tests for each path and refusal, and mutants in `scripts/mutation/rewrite-decision-079.py`

- **Done when**: a person's real-bug deferral is rewritten as a waiver with `open-findings` as `write-review` would derive it, every other deferral and each unsafe case is refused, each test's mutant is killed, and the landing follows `.ductus/docs/agents/developing-ductus.md` §Landing a runtime change; task 54's rewrites wait for it

## 57. Dispose of AC1's miss on 011's reopening: a cross-spec edit to a checked task's text re-staled its analysis (AC1)

- [x] 079's task 54 appended its verdict to 011's checked task 8, and `check-review-gate` read the edit as an analysis-stale change to `specs/011-brownfield-process/tasks.md`, so 011 took a second analysis (37fc274f7) after a clean first (320f0cc6d) in one reopening, which AC1 counts over its bound (the operator's decision, 2026-12-09)
- [x] put the choice to the operator: have the analysis record's freshness read an edit to a checked task's text as no change, as the mechanical-sweep rule reads a sweep, or keep such an edit a re-analysis and record a disposition's verdict where no other spec's subject changes; then land it, with a test that fails without it where code changes — the operator chose the first (the agent's recommendation, adopted by the operator, 2026-12-09)

- **Done when**: the operator's answer holds in the runtime or the procedure, AC1's measurement reads 011's reopening as this task disposes of it, and a code change has a test that fails without it

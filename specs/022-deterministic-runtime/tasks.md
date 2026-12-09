---
next-task: 83
---

# 022 — Deterministic Runtime Tasks

Tasks derived from the [plan](plan.md). Complete in order. Each task is small enough to complete and verify in a single session; later tasks depend on earlier ones.

## 65. registerService is an extension point ductus exec serves

- [x] Implement the behavior described in `scenarios/link-registration-is-an-extension-point.md`

- **Done when**: `registerService` is in spec.md's §LLM extension points and the data model with its request and response schemas, `runtime/src/schema/extensions.rs` types and validates them, `build_extension_request` in `runtime/src/interpreter/payload.rs` builds its request, the scenario's open question is resolved, and a test walks `ductus exec link` to its end on a fixture with a canned response and holds the block the walk wrote, each as `scenarios/link-registration-is-an-extension-point.md` states.

## 66. `ductus exec implement` stops on a blocked completion gate and writes only each step's own transition

- [x] `runtime/src/interpreter/mod.rs`: a `check-review-gate` result with `passed: false` at `/{project}:implement` step 11 halts the walk with its message and guidance, before step 12's `gate-confirm`, as scenario `implement-completion-gate`'s Behavior states; deferred from 066 task 34, whose body item, kept in `e4b55346`'s tree and message once 066's tasks are pruned, holds the probe that showed a confirmed step 12 dispatching step 13's `set-status` past a gate blocked on `markdown-lint`
- [x] Step 4's `set-status` is skipped on a spec already `in-progress`, as `framework/commands/implement.md` step 4 says, and each `set-status` step binds its own transition, `planned` to `in-progress` at step 4 and `in-progress` to `done` at step 13, never the session's one `from` and `to`: seeded for completion, the probe's walk wrote `done` at step 4 before any task
- [x] Whether step 9 halts on an unchecked box, as the scenario's Edge Cases state, which 066 task 34's probe did not reach, is checked and, if it does not, fixed here
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): a confirmed step 12 over a blocked gate writes no status; a completion-seeded walk on an `in-progress` spec writes nothing at step 4; the `implement-basic` golden re-blessed alone

- **Done when**: no `ductus exec implement` walk writes `done` while `check-review-gate` blocks, and the tests above pass and fail with their behavior removed

## 67. `ductus exec implement` stops cleanly at step 4 on a spec that is draft, clarified or done

- [x] `runtime/src/interpreter/mod.rs`: `framework/commands/implement.md` step 4 says to stop before any task is walked on a `draft`, `clarified` or `done` spec, reporting the message it gives for each, and the walker, given task 66's status read at that step, instead dispatches `set-status` from `planned`, which halts with a status-mismatch error. Found while implementing task 66: the step's stop is a clean `complete` carrying `halted` and the step's message, as task 66's stops are
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): a walk on a `draft`, `clarified` and `done` spec each stops at step 4, writing nothing and emitting no `writeCode` request

- **Done when**: a `ductus exec implement` walk on a `draft`, `clarified` or `done` spec stops at step 4 with that step's message and writes nothing, and the tests pass and fail with the behavior removed

## 68. Disposition out-of-spec finding: 000's scenario states a done message implement.md no longer gives

- [x] `specs/000-slash-commands/scenarios/implement-stops-below-planned.md` — its Behavior says step 4 reports "Spec is `done`. Run `/{project}:amend` to capture new work as a scenario." on a `done` spec, but 000's task 21 (`78a6ff34`) changed `framework/commands/implement.md` step 4 to give §spec-lifecycle's *A `done` stop never says the request is built* message before the amend sentence and left the scenario stating the prior message (§decision-resolution). Found while implementing task 67, whose stop words the step's message. — fixed: the scenario's `done` line points at that rule as step 4 does (the agent's recommendation, adopted by the operator, 2026-11-30)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

## 69. `ductus exec clarify` follows step 2's branches, and each `set-status` step writes only its own transition

- [x] `runtime/src/interpreter/mod.rs`: `ductus exec clarify` dispatches step 3's recovery-branch `set-status` whatever the spec's status, so every walk halts at step 3 with `primitive-args-mismatch` (`missing field from`) before step 6 asks anything, and a session seeded with `from` and `to` would have the step write that status before any question is asked. Scenario `exec-clarify-asks-each-open-question` has steps 7–12 run after step 6, and `framework/commands/clarify.md` step 3 runs only on step 2's recovery branch. Deferred from 046 task 11, found while implementing 046 task 10 (AC33); that task's body item, kept in `8a7b0240`'s tree once 046's tasks are pruned, holds the probe on scratch `draft`, `in-progress` and `done` specs
- [x] As task 66 did for `/implement`, each `/clarify` `set-status` step binds its own transition, never the session's one `from` and `to`: step 3 dispatches only on step 2's recovery branch (a `clarified`, `planned` or `in-progress` spec with a body open question), to `draft`, behind the confirmation step 3 names; step 13 binds `draft` to `clarified`
- [x] On the branches that stop, `already {status}` and `done`, the walk ends after step 6's scenario walk with a clean `complete` carrying `halted` and the branch's message, as task 67's stops do, never reaching step 12's gate or step 13
- [x] A scenario-targeted walk asks its own scenario's open questions alone, as `framework/commands/clarify.md` steps 1, 6 and 14 say: `Walker::clarify_questions` (`runtime/src/interpreter/mod.rs`) asks the spec body's `open-questions` instead, kept by 046 task 10 and stated as "asks the body's list alone" in 046's `plan.md`, this spec's `data-model.md` `askClarifyQuestion` section and `runtime/CHANGELOG.md`, which are corrected with it, as are the test `a_scenario_targeted_exec_clarify_asks_no_scenario_question` and mutant M3 of `scripts/mutation/clarify-scenario-questions-046.py`. Deferred from 046's review (the agent's recommendation, adopted by the operator, 2026-11-30)
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): a walk on a `draft`, an `in-progress` and a `done` spec each reaches step 6; a walk on an `in-progress` or `done` spec writes no status and reaches no gate; a recovery walk writes `draft` only after its confirmation; a scenario-targeted walk asks its scenario's questions and no other

- **Done when**: no `ductus exec clarify` walk writes a status its branch does not name, a walk on any status reaches step 6, a scenario-targeted walk asks its own scenario's questions alone, and the tests above pass and fail with their behavior removed

## 70. `ductus exec clarify` binds `lint-markdown`'s paths at steps 11 and 14, and stops on a failed validation lint

- [x] `runtime/src/interpreter/mod.rs`: `ductus exec clarify` dispatches steps 11 and 14's `lint-markdown` with no `paths`, so the walk halts there with `primitive-args-mismatch` (`missing field paths`), where `framework/commands/clarify.md` step 11 lints the modified spec file and step 14 the modified scenario file. Found while implementing task 69: a scratch-clone probe of a `draft` spec, seeded with `from` and `to` to pass step 3, asked every question at step 6 and halted at step 11, so no exec walk reaches step 12's gate or step 13, and a scenario-targeted walk would halt at step 14 after asking
- [x] Whether a `lint-markdown` result with violations at step 11 stops the walk before step 12's gate, as step 11 says ("do not propose the transition"), is checked and, if it does not, fixed here: once `paths` binds, a confirmed step 12 would write `clarified` over a failed lint, task 66's defect class
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): a `draft` walk of the real `clarify.md` lints the spec file at step 11 and, confirmed, writes `clarified` at step 13; a scenario-targeted walk lints its scenario file at step 14; a lint violation at step 11 stops the walk with no gate asked and no status written

- **Done when**: a `ductus exec clarify` walk lints the spec file at step 11 and the targeted scenario file at step 14, a failed lint at step 11 writes no status, and the tests above pass and fail with their behavior removed

## 71. `ductus exec plan`, `specify` and `log` bind what a real session does not seed: `lint-markdown`'s paths and `plan`'s transition

- [x] `runtime/src/interpreter/mod.rs`: under a session `write-session` wrote, which names the target alone, `ductus exec plan` halts at step 2 with `primitive-args-mismatch` (`missing field paths`): probed in a scratch clone on a `clarified` spec. `framework/commands/plan.md` steps 2 and 11 lint the feature directory's markdown files, `specify.md` step 8 the new spec file and `log.md` step 3 the inbox file its step 2 wrote, and the `plan-basic` and `specify-basic` goldens pass only because their fixture sessions seed `paths`, which `write-session` never writes, where `derive_analyze_seeds` derives `/analyze`'s (spec 060). Found while implementing task 69; `specify` step 8 and `log` step 3, not probed, are checked and fixed with it
- [x] `plan.md` step 10's `set-status` binds `clarified` → `planned` itself, never the session's `from` and `to`, which the `plan-basic` fixture session seeds and a real session does not, task 66's defect class: checked and, if it reads them, fixed here
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): a walk of each command under a session naming only its target binds each `lint-markdown` step's subject, and `plan` writes `planned` at step 10; the `plan-basic` and `specify-basic` fixture sessions stop seeding `paths`, `from` and `to`, and their goldens are re-blessed alone

- **Done when**: `ductus exec plan`, `specify` and `log` walk past each `lint-markdown` step under a session `write-session` wrote, `plan` writes `clarified` → `planned` with no session `from` or `to`, and the tests above pass and fail with their behavior removed

## 72. A step that names a primitive it does not invoke dispatches it: `ductus exec log` appends its item twice

- [x] `framework/commands/log.md` step 4, its report, names `append-inbox`'s `item-count` result in backticks, and spec 022's procedure convention makes a backticked primitive name a call, so `ductus exec log` dispatches `append-inbox` again at step 4 and the inbox holds the item twice: probed through the release binary in a scratch clone once task 71 let the walk past step 3, where it had halted. Found while implementing task 71. Of every procedure `ductus exec` can walk (`framework/commands/*.md`, `framework/bootstrap/*.md`, and `framework/bootstrap/configure/claude.md`, which the installed `configure.md` copies), three other steps name a primitive their prose never invokes, each checked here and, where the dispatch is not the step's, fixed: `framework/commands/fold.md` step 2, whose host-responsibility `resolve-feature` halts the walk with `missing field identifier` (probed), and step 14, its report, which names `rewrite-spec-links`; and `framework/bootstrap/configure/claude.md` step 4, a list of retired entries, which names `merge-permissions`
- [x] A test holds every procedure `ductus exec` can walk to the convention, so a step whose prose names a primitive it does not invoke fails it rather than dispatching under `ductus exec`
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): a walk of the real `log.md` appends its item once

- **Done when**: no command source's step dispatches a primitive its prose does not invoke, `ductus exec log` appends its item once, and the tests above pass and fail with their behavior removed

## 73. Exec fold's writeSpecBody request carries the upstream spec and its target section

- [x] Give `build_write_spec_body_request` (`runtime/src/interpreter/payload.rs`) a fold branch that sends the upstream spec `folds-into` names and the section `routeFold` chose, as `framework/commands/fold.md` step 6 says the host receives them
- [x] A walker test drives `ductus exec fold` and asserts the request's upstream content and section, shown to fail without the branch
- [x] `read_existing_section`'s doc names fold beside plan and specify

- **Done when**: `ductus exec fold`'s writeSpecBody request carries the upstream spec's content and the target section, a test proves it, and no doc says only plan and specify carry the marker. Found by 022's review of 2026-12-04, deferred here by the operator.

## 74. The mutation harness proves its filters green before it mutates

- [x] `scripts/mutation/run.py` runs each selected mutation's filter on the unmutated tree first and errors the list, naming the filter and the failing test, when any test fails there, since a test already failing reads every mutant under its filter KILLED (found by 063's review, 2026-12-04: in a clone with no `node_modules`, `a_host_config_that_cannot_be_read_halts_a_clarify_stop_before_any_question` failed and `destination-checks.py`'s three expected survivors read KILLED)
- [x] `scripts/tests/test-mutation-run.py` has a case for a red baseline that fails with the check removed
- [x] `.ductus/docs/agents/developing-ductus.md`'s worktree steps say to run `npm ci` or link `node_modules` before a mutation run

- **Done when**: a mutation run over a filter whose tests fail on the unmutated tree reports an error rather than a kill, tested both ways; deferred here by the operator from 063's review, 2026-12-04, as 022's review had waived it

## 75. `ductus exec fold` sends step 6 only on the body-edit route and walks past steps 7 and 8

- [x] `runtime/src/interpreter/mod.rs`: a `ductus exec fold` walk of the real `framework/commands/fold.md` halts at step 7's `create-scenario` with `primitive-args-mismatch` (`missing field feature-path`) on either route, so no exec walk reaches step 11's `rewrite-spec-links` or step 12's `retire-feature`, and step 8's `append-task` binds no `feature-path` either. Steps 9, 10 and 13 say the walker cannot bind the upstream spec and dispatch nothing there; steps 7 and 8 say no such thing. Found while implementing task 73, probed by a walker test on a scratch fixture, 2026-12-04: each step binds what it names from the upstream spec `folds-into` names, or states the reduction as steps 9, 10 and 13 do. Decided: steps 7, 8, 11 and 12 state the reduction (the agent's recommendation, adopted by the operator, 2026-12-04), since with 7 and 8 skipped step 11 halts on `missing field from` and step 12 binds nothing, and retiring the directory before step 7 wrote its scenarios would delete their only copy
- [x] Step 6's `writeSpecBody` is sent on the scenario route too, since the walker reads no route, though `framework/commands/fold.md` step 6 says to skip it there: a scenario-route walk sends no `writeSpecBody` request
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): a scenario-route walk of the real `fold.md` sends no `writeSpecBody`; a walk of each route passes steps 7 and 8 without a binding error

- **Done when**: a `ductus exec fold` walk of the real `fold.md` sends step 6 only on the body-edit route and passes steps 7 and 8, binding what each names or dispatching nothing where the step says so, and the tests above pass and fail with their behavior removed

## 76. No mutation list says `run.py` runs unit tests only

- [x] Twelve mutation lists' docstrings say `run.py runs unit tests only`, false since task 38 (`7ba38698`, 2026-11-16) gave `scripts/mutation/run.py` its `--test NAME` and `--bin NAME` filters: `artifact-size-bounded.py`, `departures-bounded.py`, `merge-permissions-canonical.py`, `merge-status-hook.py`, `process-decisions-results-bounded.py`, `render-help.py`, `resolve-constitutions-size.py`, `review-departures-bounded.py`, `scope-results-bounded.py`, `status-view-identity.py`, `tool-loading.py` and `waivers-bounded.py`, all under `scripts/mutation/`. Found while implementing task 74, which corrected the same claim in `.ductus/docs/agents/developing-ductus.md`: each docstring states what its filters run and why an integration test it names is not one, or takes it as a killer through `--test`

- **Done when**: no live artifact says `run.py` runs unit tests only, and each of the twelve docstrings states what its own filters run

## 77. The tracked-file listing names every index path it cannot decode, and each caller reports it unread

- [x] `tracked_project_paths` (`runtime/src/primitives/mod.rs`) stops dropping an index entry whose path is not UTF-8 in silence: it returns each such path, named lossily, beside the decoded ones
- [x] Each caller reports those paths unread rather than as searched or absent, in the list it already keeps for a subject it did not read (the agent's recommendation, adopted by the operator, 2026-12-04): both prune-project searches (`prune_project.rs`' `search`, `prune_project/moves.rs`' `search`) in `unreadable`, the catalog search only when it reads at all, with 041's data model's `unreadable` clause widened to say so; `check_corpus_links.rs` in `skipped` as `path-not-utf8`; `derive-dependencies` and `derive-references`, through `list_tracked_specs`, in `unparseable`, as a spec linked out of the project is; each description saying so, and a test per caller, on an index entry written without a file since APFS refuses such a name, that fails when the paths are dropped again
- [x] A `runtime/CHANGELOG.md` entry classified under `BE-COMPAT-001`, and mutants for the new paths

- **Done when**: no caller of `tracked_project_paths` reads a non-UTF-8 tracked path as searched, absent or clean, each names it unread, and a test per caller proves it on a fixture tracking such a name. Found by 041's review of 2026-12-04 (`QUAL-CLAIM-001`); deferred here by the operator, as 022 owns the runtime's shared surfaces

## 78. The untracked-spec listing names every path it cannot decode

- [x] `list_untracked_specs` (`runtime/src/primitives/mod.rs`) stops dropping a status entry whose path is not UTF-8: a spec path among them, named lossily, joins `derive-dependencies`' and `derive-references`' `untracked-skipped`, and its comment, which says such a path cannot be a spec though `parse_sequential` leaves a sequential slug unchecked, is corrected. Found while pricing task 77 (the agent's recommendation, adopted by the operator, 2026-12-04)
- [x] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): an untracked spec whose directory name is not UTF-8 is named in each primitive's `untracked-skipped`. APFS refuses such a name, so the tests run where the filesystem accepts one (Linux), compiled out elsewhere by a `cfg` that says why

- **Done when**: no untracked spec whose path is not UTF-8 is left out of `untracked-skipped`, and the tests pass on Linux and fail there with the behavior removed

## 79. The feature-directory listing names every directory it cannot decode, and each caller reports it unread

- [x] `list_feature_dirs` (`runtime/src/primitives/mod.rs`) stops dropping a spec-root entry whose name is not UTF-8 in silence, so a sequential directory `parse_sequential` would accept is not invisible to every corpus reader, `create-feature`'s next number included. Found while pricing task 77 (the agent's recommendation, adopted by the operator, 2026-12-04)
- [x] Before any code, price what each of its callers under `runtime/src/` then owes the done specs whose contracts state its result, and ask the operator, as task 77 was priced. Priced and decided (the agent's recommendation, adopted by the operator, 2026-12-04): each caller names such a directory in the list it already keeps for a subject it did not read, as task 77's do: `check-owed-work` as `status-unreadable`, `check-audit-records` as a `spec-unreadable` finding, `prune-review` as `record-unreadable`, `backfill-section-digest` and `derive-routing-candidates` in their free-text lists, and `list_tracked_specs`' worktree walk in `unparseable`; `create-feature` counts its number so it is never reissued; `prune-plan` and `prune-tasks` take a new `SkipReason`, `name-not-utf8`, and `dashboard` with its `render-status` line, `resolve-feature` and the `routeInboxItem` request take an additive field, none having a list to reuse. 041's, 080's, 085's and 088's data model or plan say so, so each owes a re-analysis. `Attributor::new` is commit attribution's, deferred with its two sibling drops to a task on 083 (the agent's recommendation, adopted by the operator, 2026-12-04), and reads only the decoded names here
- [x] Each caller reports such a directory unread, with a test per caller that fails when it is dropped again, run where the filesystem accepts such a name (Linux) as task 78's are; a `runtime/CHANGELOG.md` entry classified under `BE-COMPAT-001`

- **Done when**: no caller of `list_feature_dirs` reads a spec-root directory whose name is not UTF-8 as absent or clean, each names it unread, and a test per caller proves it on Linux

## 80. Disposition out-of-spec finding: framework-checks' step (u) stops at the first mutation list with an invalid anchor

- [x] .github/workflows/framework-checks.yml step (u) — its loop runs `run.py --check` over every `scripts/mutation/*.py` and stops at the first failing list, so every later list goes unchecked and a broken anchor there stays hidden until the first is fixed: 022 task 77's run reported only `project-parts-087.py` M53, and `prune-project.py`'s M5, broken by the same commit, surfaced one run later (2026-12-04). Found while implementing 022 task 77. Owner: 073 task 15's step — fixed: the step checks every list, then fails naming each failing list and the count checked, proven in a scratch clone with two lists broken, where the old step stopped after 76 of 139 (the agent's recommendation, adopted by the operator, 2026-12-05)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

## 81. Disposition out-of-spec finding: the scenario listing reads a `scenarios/` it cannot list as empty

- [x] `runtime/src/primitives/mod.rs` `list_scenario_files` — `let Ok(entries) = std::fs::read_dir(scenarios_dir) else { return ListedScenarios::default() }` returns, for a `scenarios/` directory that exists and cannot be listed, the listing an absent one returns (`QUAL-CLAIM-001`, SHOULD, high confidence; 083's review of 2026-12-05, which deferred it here, the agent's recommendation, adopted by the operator). Probed in a `git clone --local` copy with `specs/022-deterministic-runtime/scenarios` at mode 000, the release build of `47a6d9478`: `read-spec` names `scenarios/` in `scenario-files-unreadable` and `check-artifacts` records it once, under its `scenario-open-questions` family, through that scan; `check-artifacts`' other families that list scenarios (`scenario_artifact_paths`, `scenario_slugs`) examine none and say nothing; `dashboard` reports `scenarios-count: 0`; and the fold payload's `load_fold_source_scenarios` (`runtime/src/interpreter/payload.rs`) gets the empty listing, by the code (not driven). `read-spec` and `validate-frontmatter` re-probe the directory themselves. Fix: name the directory in `ListedScenarios::unreadable` on any error but `NotFound`, retire the two callers' own probes, decide whether a fold names such a directory or halts, and keep `dashboard`'s discard a decision, with a test per caller and a mutant in `scripts/mutation/scenario-listing-drops-022.py`

- **Done when**: no caller of `list_scenario_files` reads a `scenarios/` directory it cannot list as one holding no scenario, each names it unread or halts, and a test per caller proves it fails with the behaviour removed

## 82. Fix the real bugs 079's re-judging of stored waivers deferred here (AC34)

- [ ] `BE-ERR-002`'s Verification reaches a request-response protocol a process serves over stdio, while `AGENTS.md`'s gotcha says its correlation ID never fires against the runtime and its stable code on `ductus exec`'s `Error.code` still does, and no departure is recorded: record what departs, with its reason, or amend the rule through 008
- [ ] The `writeCode` secret guard's `.gitignore` layer (`runtime/src/interpreter/payload.rs` `is_gitignored`) answers not ignored on a libgit2 error and is skipped with no work tree, without a word, though the scenario `writecode-payload-bundling` item 6 says the guard respects `.gitignore`: decide fail-closed or naming the skipped layer, state it in the scenario, and test it
- [ ] `runtime/src/primitives/mod.rs` `parse_atx_heading` trims an unspaced trailing `#` (`Port to C#` reads `Port to C`) while `runtime/src/primitives/resolve_anchor.rs` `heading_lines` keeps a closing run (`## Foo ##` reads `Foo ##`), and `tool_loading.rs`'s scanners disagree with both: take CommonMark's closing-sequence rule for every heading reader, `append-task`'s title dedup and its test with it
- [ ] No check catches a removed tool missing from `RETIRED_ALLOW` (`runtime/src/primitives/merge_permissions.rs`) and `framework/bootstrap/configure/claude.md` step 4, so retiring its allow entry rests on `.ductus/docs/agents/developing-ductus.md`'s procedure alone: add a check that fails on such a removal

- **Done when**: each is fixed or decided as its item says, each code change with a test that fails without it; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

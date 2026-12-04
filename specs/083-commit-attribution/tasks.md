---
next-task: 27
---

# 083 — Commit attribution Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 19. A commit's tag, read by the `[review] commit-tag` template (AC24, AC25, AC29)

The rename moved this directory's first commit to the rename's own, `sweep(083): 083 is renamed Commit attribution, …`, so `derive-boundary` now holds only 083's and 084's spec directories. A run under `ductus exec` seeds the session's `write-boundary` with the plan's Affected Files before its first runtime edit, or that edit halts; the operator accepted the plan's Affected Files as the boundary for a host walk on 2026-12-04.

Tasks 19, 20 and 21 land as one commit carrying all three tasks' ticks: task 19's reader has no caller until task 20, and `cargo clippy --all-targets -- -D warnings` refuses dead code, while one landing takes about 8 minutes (`.ductus/docs/agents/developing-ductus.md` §Landing a runtime change).

- [x] `runtime/src/primitives/commit_tag.rs`: `Template::parse`, refusing the three malformed forms with the setting, the value, the file and the accepted form, the default `{kind}({spec}){message}`, and `Template::tag`, per the plan's "Reading the tag"
- [x] `commit-tag` in `RuleReview` and among `runtime/src/schema/config_keys.rs`'s `[review]` keys, validated by `CodeRule::strict` and `Attributor::new` and not by `Attributor::at_tree`, and read leniently for each walked commit by `Attributor`'s memo keyed by configuration blob id, with `code_rule::config_in` shared
- [x] AC24's cases and AC25's fixture (a template set after a commit leaves it read by the default; a malformed one halts at the tree a primitive ends at and reads no tag in a walked commit's, a `--since` walk included), each proven to fail without its rule (`QUAL-TEST-001`), with mutants in `scripts/mutation/scope-attribution.py`
- [x] AC29: `docs/configuration.md`'s `## [review]`, `framework/bootstrap/ductus.md` §Project Configuration and `framework/commands/review.md`'s Inputs name `commit-tag`, `runtime/tests/config_unknown_keys.rs` reads it as known, the registry tests fail when either document omits it, and a new test in `runtime/src/schema/config_keys.rs` fails when `framework/commands/review.md`'s Inputs omits a `[review]` key the registry holds (the agent's recommendation, adopted by the operator, 2026-12-04); the bootstrap edit's Layout-derived rows of `framework/bootstrap/ductus.md` §Derived values are walked and a scratch-adopter run made per `.ductus/docs/agents/developing-ductus.md` §Exercising an installer change without a push

- **Done when**: AC24, AC25 and AC29's tests pass and fail without their rules, landed per `.ductus/docs/agents/developing-ductus.md` §Landing a runtime change with every new mutant killed, and the scratch adopter's run is reported in the commit.

## 20. The tag breaks the tree's ties (AC26, AC27)

- [x] `CommitClaims::tagged`, set by `Attributor::claims` only for a commit with two or more claimants that checks no box, or with no claimant, a merge's own paths included where a plan may give them; `SpecShare::split`, `gives_to`, `is_unclaimed` and `project_share` read it; `may_give` takes the commit and admits the spec its tag names when the commit's tree holds it, `may_claim` and `belongs_to` staying directory tests, per the plan's "A commit several directories claim and none marks" and "A plan, then a tag, gives a path of a commit no directory claims"
- [x] Rewrite each test the tag flips to assert it, keeping each test a tree decides as it is: in `runtime/src/primitives/commit_attribution.rs` `a_message_naming_a_spec_claims_nothing`, `a_branch_scoped_spec_claims_by_directory_and_not_by_a_message`, `may_claim_names_every_claimant_without_a_diff`, the `fix(034)` arms of `a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec` and `a_plan_or_spec_that_is_no_text_names_no_path_and_halts_nothing`; in `compute_review_scope.rs` `a_message_naming_a_spec_gives_it_no_path_its_plan_does_not_list` and the `feat(002)` arm of `a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects`; in `check_unreviewed_code.rs` the `fix(002)` arm of `a_path_an_open_specs_plan_alone_lists_is_not_unclaimed`, the `feat(001)` arm of `a_later_plan_edit_moves_no_path_of_an_earlier_commit` and `a_commit_naming_a_folded_staging_spec_but_not_its_directory_is_the_projects_to_review`; in `spec_ownership.rs` `a_file_a_commit_attributed_to_the_spec_changed_belongs`; and whatever else the whole `cargo test --no-fail-fast` shows the tag moves, each named in the commit
- [x] AC26's and AC27's fixtures, each proven to fail without its rule, with mutants in `scripts/mutation/scope-attribution.py` and `scripts/mutation/unreviewed-code-084.py` taking the subject reader's place (`may_give` admitting the tag's spec, a tag read over a checked box, a single directory or a single open plan, a tag read from the working tree's template), new ids only
- [x] `runtime/tests/fix_rounds.rs`'s `a_fix_committed_mid_round_naming_the_spec_leaves_its_round_for_the_projects` becomes a fix tagged to the spec staying in its round, with mutant M394 re-anchored
- [x] `HOW_A_COMMIT_IS_CLAIMED`, `COMPUTE_REVIEW_SCOPE` and `CHECK_UNREVIEWED_CODE` state the tag's two ties, and `runtime/tests/mcp.rs` pins it, its list of retired phrases dropped
- [x] Each comment under `runtime/` the plan's "The sweep" names, reworded to the tag rule
- [x] `runtime/CHANGELOG.md` Unreleased: tasks 11 to 13's entries become one change against 0.67.1, breaking within 0.x, with the key additive

- **Done when**: AC26 and AC27's fixtures pass and fail without their rules, the whole `cargo test --no-fail-fast` passes, every new or re-anchored mutant is killed and `run.py --check` passes on every list, and the descriptions and the CLI report state the tag.

## 21. A fold brings the paths a tag gave its staging spec (AC28)

- [x] `FoldTest::brought` reads the share a commit's own tree gives the staging spec through `tagged`, beside `planned`
- [x] AC28's fixture, with a project review between the tagged commit and the fold, proven to fail without the rule, with a mutant in `scripts/mutation/scope-attribution.py`

- **Done when**: AC28's fixture passes and fails without its rule, and `COMPUTE_REVIEW_SCOPE` says a fold brings a tag's paths.

## 17. Disposition out-of-spec finding: the code the tag rule leaves owed, then the push

Tasks 11 to 13's tree-only rule owed seven `done` specs a review of 30 code paths (`check-unreviewed-code`, release build of tasks 11 and 12, 2026-12-03), and the operator chose, 2026-12-04, to fix them by a `/ductus:review` of each spec, its record committed. That choice was made for the tree-only rule. The emulation in `spec.md`'s Motivation gives the tag rule one path, 079's deleted `docs/developing-ductus.md`, and 079 is `in-progress` since `28c909bb4`, so its own review reads it. Ask the operator again for whatever the measurement reports beyond that. The commits of tasks 11 to 13, the clarification and this spec's rename stay unpushed until it passes: the pre-push hook (`[review] unreviewed-push = "block"`) refuses them while it reports code, and is never bypassed. Run it right after tasks 19 to 21 land, since each unpushed runtime commit widens the conflict another session's pushes meet. Task 23 lands before the push. The rebase meets `origin/main` past `b9e25a96`, `b0affa60` and `dc43271a`: `runtime/CHANGELOG.md`'s Unreleased intro was edited on both sides, and `dc43271a` changed `scripts/mutation/run.py`, which now runs each filter once on the unmutated tree first, and `.ductus/docs/agents/developing-ductus.md`, so re-read §Landing a runtime change and re-run `run.py --check` on every list after it.

- [x] `check-unreviewed-code` with the release build of task 21's commit at `HEAD`: each `done` spec it reports owing code, and the project record, disposed of as the operator decides, asked one spec at a time. It reported none: at `6b9afed4e`, task 23's commit rebased onto `origin/main` `b657386d2`, the release build returned `state: none`, 78 subjects examined, none not examined and no path, so no `done` spec and not the project record owes a review, and no disposition was asked (2026-12-04)
- [x] Rebase onto `origin/main`, the landing checks of `.ductus/docs/agents/developing-ductus.md` §Landing a runtime change on the rebased tree, then the push gated on `git log --oneline origin/main..HEAD` in the same command, and every workflow run on the pushed head read. Pushed `b657386d2..6b9afed4e`, the pre-push hook passing unbypassed, after the rebased tree's landing: `cargo fmt --check` and clippy clean, the whole `cargo test --no-fail-fast` 4,344 passed and 0 failed in 42 binaries, the 80 mutants 083 adds or re-anchors against `origin/main` killed, framework-checks.yml's and generators.yml's steps passing but for the generator diff of this uncommitted tick, and `scripts/audit/run-all.sh` exiting 0. The three workflows a push to `main` runs, read: framework-checks run 47407329877 success, generators run 47407330035 success, runtime run 47407329932 success (2026-12-04)

- **Done when**: the pre-push hook passes unbypassed, every workflow run on the pushed head is read and green, and each reported spec's disposition is written on this task.

## 16. Measure the switch before it ships

Compares the tag rule's release build with the build of the parent of task 11's commit, the released rule's, each sha substituted from git when it runs; the emulation in `spec.md`'s Motivation gives the expected figures. Take each figure at a pushed commit (`.ductus/docs/agents/developing-ductus.md` §Measuring a run's cost), so this runs after task 17's push.

- [x] Release builds of the change and of its parent run `compute-review-scope` for each spec below `done` and `check-unreviewed-code` at the change's commit; the commit landing this states, per spec, the paths that moved into or out of its scope and the paths newly owed to the project record
- [x] `check-unreviewed-code --since` over the 150 first-parent commits to the change's parent, one run of each release build in a scratch clone, timed; the figures go in the commit and the plan's Cost

- **Done when**: the commit records both measurements with their method, and the plan's Cost states the timing.

## 14. 083 alone states the rule (AC22)

079 is `in-progress` since `28c909bb4`, worked by another session, so agree the AC6 edit with that session before making it. 081 is `done` since `f7d736ec7`. Ask the operator which way to remove its criteria before editing 081, since `/ductus:amend` deletes a criterion only as one a new criterion replaces. Either replace AC9, AC10 and AC13 with one criterion, which lands unticked, reopens 081 and owes it a review, or correct AC13's text in place, kept ticked, and delete AC9 and AC10 by hand, 081 staying `done` with the changed text judged at its next reopening. The tag makes AC9's subject rule partly true again, as a tie-breaker only, and 083 states it whole either way.

- [x] 079's AC6 keeps the scope composition and points at 083 for whose change a commit is, and its signpost links back
- [x] 081's AC9 and AC10 deleted and AC13 trimmed to a review record's `unread` crediting no path, the way the operator chose, and its AC5 and AC11, which also state attribution, pointing at 083
- [x] Rewrite each reference to 081's AC9 and AC10: the doc comment in `runtime/src/primitives/compute_review_scope.rs`, 084's `spec.md` and `plan.md`, and 081's signpost and references

- **Done when**: no criterion outside 083 states whose change a commit is, and `grep -rn "081's AC9\|081's AC10"` over the live artifacts finds only decision records.

## 15. Every current text states the tag rule or points at 083 (AC30)

The session working 079 agreed, 2026-12-04, that this sweep's 079 passages (AC6, its two signposts, Edge Cases *Unusual commits* and *A fold*) are not its task 44's, so this sweep may go first; it messages before starting its tasks 44 or 45. Cite 079's AC31 and AC32, never its deleted AC2 and AC17. The rename's title edit already changed the signposts of 020, 051, 066, 079, 081, 084 and 086 by more than a token, so their analyses read them as changed, as this sweep's edits to them will.

Task 14 left three constraints on this sweep. 081's AC11, as task 14 corrected it, says `framework/reference/review.md` §Window and coverage states the artifact set and the attribution rule as 083 states it, so a pointer-only edit there would make it false: state the rule there, or correct AC11 too. 081's AC5 says 079's signpost to 081 points at 081, so the sweep's rewording of that signpost keeps it pointing there. AC22 was checked against 079 and 081 alone, so the sweep names any criterion of 084, 086, 020, 051 or 066 that states whose change a commit is.

- [x] Read whole and sweep by meaning 079's, 081's, 084's and 086's `spec.md` and `plan.md`, 079's agreed with the session working its task 44 and made on the file as it then stands, with the other sites the plan's "The sweep" lists: `framework/reference/implement.md` step 8, `framework/reference/review.md` §Window and coverage, the signposts of 020, 051 and 066, and 066's data model on `commits-unclaimed`
- [x] 019's and 022's signposts link back to 083 for `[review] commit-tag`
- [x] `scripts/stale-literals.sh` and a grep for `subject names`, `no message`, `whatever its message`, `kind(scope)` and `naming it` over AC30's set, each remaining hit stating the tag rule, a tie the tree decides, or a record of what was measured or decided. Done 2026-12-04: the four specs read whole by four finders, each reporting every line read against `wc`; 081's AC11 corrected in place, kept ticked, so §Window and coverage points at 083 (the agent's recommendation, adopted by the operator); no criterion of 020, 051, 066, 084 or 086 states whose change a commit is; and, in a `git clone --local` copy with every box and criterion ticked, the release build's `check-review-gate` passed its cross-spec check for all nine declared specs and failed it naming 019 once 019's link was removed. The grep's counts and each kept hit are in the commit

- **Done when**: no file in AC30's set says that no commit message is read or that a subject's named specs review a commit's code beyond the ties a tag breaks, each hit the grep keeps is named in the commit with its reason, and `check-review-gate` finds every declared cross-spec impact discharged.

## 18. Disposition out-of-spec finding: 081's mutant M62 survives at `origin/main`

- [x] `scripts/mutation/reviews-follow-what-changed.py` — M62, "neither noting nor a join keeps a path to one entry" (`runtime/src/primitives/code_rule.rs`), survives at `f7d736ec7` before any 083 change (`run.py` in a worktree of `origin/main`, 2026-12-03), so its two `a_path_two_trees_exempt_under_different_entries_is_counted_once` tests do not fail without the behaviour it removes (`QUAL-TEST-001`) — fixed: each test's configurations ended exempting the path too, so `LeftOut::prefer` re-filed it under that configuration's entry and undid any double note; each now also ends at a configuration holding the path to be code and asserts one entry counting it once, and `run.py` reports M62 killed by both (2026-12-04)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

## 22. Disposition out-of-spec finding: `derive-boundary` loses a renamed spec's history

- [x] `runtime/src/primitives/derive_boundary.rs` — the boundary starts at `first_commit_for_prefix` of the directory's current name, so after 083's rename, `sweep(083): 083 is renamed Commit attribution, …`, it holds only `specs/063-oversized-artifacts-warn-with-a-fix/**`, `specs/083-commit-attribution/**` and `specs/084-reopen-for-owed-code-review-every-code-change/**`, none of the `runtime/`, `docs/` or `framework/` zones tasks 11 to 13 changed under the old slug, where `check-stuck` and `compute-review-scope` find a spec through history by its number (found by `/ductus:implement`'s setup, 2026-12-04) — waived: the derivation matches its description, "between that directory's first commit and HEAD", so it breaks no contract, and the boundary it feeds fails closed, a write outside it put to the operator before it lands, as task 15's writes under `framework/reference/` were, so a renamed spec costs a confirmation per zone lost and writes nothing unseen; `AGENTS.md` waives an observation on the pipeline's own machinery that shows no broken contract, since deferring it feeds the loop (the agent's recommendation, adopted by the operator, 2026-12-04)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

## 23. A merge's tag, and the two new tests no mutant names (AC24, AC27, AC29)

- [x] `runtime/src/primitives/commit_attribution.rs`: a merge touching no spec directory whose own path no plan alone gives reads its tag, and one touching a spec directory reads none, each a fixture with a taggable subject, and a mutant in `scripts/mutation/scope-attribution.py` reading no tag on the merge branch of `Attributor::claims` (spec Edge Cases, *A squash merge on the host*; task 20's first subtask). Every merge fixture of tasks 19 to 21's commit, `feat(083): a commit's tag breaks only the ties its tree leaves …`, carries an untaggable subject or no path, so that branch's tag is unproven (083's advisor read, 2026-12-04)
- [x] `a_tag_gives_its_spec_a_path_no_plan_lists` named by a killed mutant's tests, and `the_review_commands_inputs_name_every_review_key` proven to fail with `framework/commands/review.md`'s `commit-tag` bullet dropped, the proof recorded in the commit, since `run.py` restores only `runtime/src` and `runtime/tests`: the two `#[test]` functions tasks 19 to 21's commit added that no `KILLED` line names (`.ductus/docs/agents/developing-ductus.md` §Proving a test fails, 2026-12-04)

- **Done when**: both merge arms and the two tests pass and fail without their rules, every new mutant is killed, and the change is landed per `.ductus/docs/agents/developing-ductus.md` §Landing a runtime change before task 17's push

## 24. Weigh 022's review observations on 083's attribution code

- [ ] `runtime/src/primitives/commit_attribution.rs` — `Attributor::new` reads and parses the working tree's configuration on each construction (`commit_tag::working_tree`), and `compute-review-scope` builds two, so each call reads it twice: measured, then fixed or waived with the measurement (022's review, 2026-12-04, unmeasured)
- [ ] `runtime/src/primitives/commit_attribution.rs` — `read_tag` and `template_in` return `None` both where the spec reads no tag (a summary that is no UTF-8 text, a walked commit's malformed template) and where the template does not match, so a caller cannot tell the two apart (`QUAL-CLAIM-001`, low confidence, 022's review, 2026-12-04): fixed, or waived with the reason

- **Done when**: each observation is fixed, or waived with its reason written on the task

## 25. Correct the two doc slips 022's review found in 083's text

- [ ] `framework/commands/review.md` — the Inputs bullet `[review] commit-tag` names only `compute-review-scope` and `check-unreviewed-code`, says a malformed template "halts the scope" and omits a value that is not a string, where `docs/configuration.md` and `framework/bootstrap/ductus.md`'s comment (as 022's review corrected it) say it halts each check that attributes commits at the configuration it ends at (022's review, 2026-12-04)
- [ ] `runtime/src/primitives/spec_ownership.rs` — `of_specs`'s `# Errors` names `InvalidPath`, `Io` and `Git`, but its `Attributor::new` also returns `Toml` and `InvalidCommitTag` from `commit_tag::working_tree` (022's review, 2026-12-04)

- **Done when**: both are corrected, the runtime one landed per `.ductus/docs/agents/developing-ductus.md` §Landing a runtime change with task 24's fixes

## 26. Correct `[review] commit-tag`'s comment in the installer

- [ ] `framework/bootstrap/ductus.md` §Project Configuration — the comment's "a template with no `{spec}`, two, or a brace left open" reads "two" as a stray word; reword it as `runtime/CHANGELOG.md` does, "no `{spec}`, more than one, or a `{` with no `}` after it" (the ductus-2 session's scratch-adopter bootstrap for `d1e42ce3`, 2026-12-04), landed with task 25 and its scratch-adopter run per `.ductus/docs/agents/developing-ductus.md` §Exercising an installer change

- **Done when**: the comment is reworded and a scratch-adopter run's result is reported in the commit that lands it

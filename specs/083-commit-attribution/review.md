---
spec: 083-commit-attribution
last-run: 2026-12-05T17:47:05Z
reviewed-against: 9c25f924ce23a0c9445163e31124f9c6bc9f1ac3
diff-base: 170dd48f92d0da625717b927fd6b90ae30cae380
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 24
scope: 39
unread:
  - .ductus/reference/implement.md
  - .ductus/reference/review.md
  - framework/bootstrap/ductus.md
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/mod.rs
  - runtime/src/main.rs
  - runtime/src/primitives/check_review_gate.rs
  - runtime/src/primitives/check_unreviewed_code.rs
  - runtime/src/primitives/commit_attribution.rs
  - runtime/src/primitives/compute_review_scope.rs
  - runtime/src/primitives/mod.rs
  - runtime/src/primitives/write_review.rs
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
  - scripts/mutation/scope-attribution.py
excluded: 81
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest: {}
criteria-judged: 21
criteria-met: 21
criteria-verdicts:
  - label: AC10
    digest: c76d13fcd2bee68c8c2978e3013a620b2870cd0835df03cca9c9e9faa1229619
  - label: AC15
    digest: 4af10be2578c0c270bd2482b17ffbcaf9532adf7e93893802a59f95a2ab1b0fa
  - label: AC11
    digest: 841873f087297f5a45df7e3eff5fd0d4219f1f028142783f974e609458441f52
  - label: AC12
    digest: 60ad52f3a294e72c66b87d163a8db3685117bb4301483ac443d5f26a86c13e29
  - label: AC13
    digest: da9250c8cd43d46b9eca4914d15f05425e4f0b266842440d2f552e3df8215364
  - label: AC16
    digest: a902b8c8c98e430692929eaa7b3df6fa98cd7a57b1b807d8100cdabc8f4a4f4c
  - label: AC14
    digest: 83b4a04ace1d08145aaa5da72d152b456da726970e29fd5d6c6865c014f4f653
  - label: AC17
    digest: 816ed08c42a8f32de751705d3cd0c53ccf4eeec4e2cabe7c63097e2c62573305
  - label: AC18
    digest: 64f777c0e898bb2beef01b465fd97ec7ef415bbe03a36b0cfed25d8d0fa11808
  - label: AC19
    digest: 699c2bad4b1ad2d457cda342d74eca20163047493a755f056427906f08b09577
  - label: AC20
    digest: b26eda6a749c46b8b1088c801297a0cf1dc1c40e53efcef7184e540b74221d06
  - label: AC21
    digest: fc1331374de6a297ed1396226e6c1e0d6c1a312ec4fd313b58ae16527f891699
  - label: AC22
    digest: a32849a7d5a5c78bcb3bc838768c7fcad994c454d2d0d16893acff20658fbe11
  - label: AC24
    digest: 88190cf591aefce442f824e8fb2bc67ccc18a58afd9a32a869be50a74e481663
  - label: AC25
    digest: ff4aba98ec04474e7f4b4e67a40a82b9ed19c743a02d6849c241e74fd6f976a4
  - label: AC26
    digest: 935a1f8b4256fe9a3e0412d1cba3d1c4b592f549ec5b53461b8c2b76a0ab8f1e
  - label: AC27
    digest: 101969b4496ad20c20e0bb160e82b1661afc9f4d56c8cb851f559294099e2ca6
  - label: AC28
    digest: 08103dba314c944834eb13a226c85b5959c400e3c035edb678e30fd2a8b37d04
  - label: AC29
    digest: 34927a6a16cf225aa03614f51cd9ddea0f6afdd54cce502e702e93512e6fd5b4
  - label: AC30
    digest: 073ed7afae276032a3b64cf3a44cddbb99e2610bc5e249748c30a3b7146ac9f0
  - label: AC31
    digest: 1e50ea47b14735c182150f939a9ae645c167e3c844327f82e1d08e1863e80d90
blocking: false
dispositions:
  fixed: 19
  deferred: 0
  waived: 12
  undispositioned: 0
decisions:
  - key: "other: a spec retired or consolidated below `done` without a fold keeps each path its plan gave a commit no spec claimed, read by no review, since `FoldTest::brought` brings only a staging spec's — `specs/083-commit-attribution/spec.md`"
    outcome: waived
    reason: 083's Resolved Question on when a commit's plan claim is read keeps such a path the removed spec's as its own directory's commits stay, by 079's Resolved Question on what a review reads after a fold, which leaves a removed spec's commits excluded; the plan's paths follow the same rule.
    decided-at: 2026-12-02T02:37:20Z
    decided-by: rule
  - key: "other: test modules build plan tables inline or with a local helper, `plan_listing` in `check_unreviewed_code.rs` and `plan` in `commit_attribution.rs` among them, rather than through one shared builder — `runtime/src/primitives/check_unreviewed_code.rs`"
    outcome: waived
    reason: Inline plan tables are the test idiom across eight test modules, `derive_routing_candidates.rs`, `prune_review.rs`, `spec_ownership.rs` and `write_review.rs` among them, most holding one fixed row; one builder in `git_fixture` would refactor those specs' tests, not 083's code.
    decided-at: 2026-12-02T02:37:20Z
    decided-by: rule
  - key: "perf: `Attributor::claims` computes `planned` for callers that read only `paths` or `is_claimed_by`: `moved_scope`, `diff_cross_spec` and the `belongs_to` branch of `FoldTest::brought` — `runtime/src/primitives/commit_attribution.rs`"
    outcome: waived
    reason: "`open_plans_at` keeps each spec root's listing by its tree id and each spec directory's plan by the directory's tree id, so each version is read once per attributor and a commit no spec directory changed reuses its parent's reading, the bounded cost the plan's Cost states; an entry point for callers that ignore `planned` would split the one attribution answer `commit_attribution.rs` gives (spec 079, AC6)."
    decided-at: 2026-12-02T02:37:20Z
    decided-by: rule
  - key: "other: `Attributor::open_plans_at` reads each spec's status and plan from a commit's tree, as `held_elsewhere` in `compute_review_scope.rs` reads them from the working tree, with another set of specs and another error policy — `runtime/src/primitives/commit_attribution.rs`"
    outcome: waived
    reason: "The two loops read different sources for different requirements: attribution reads each commit's own tree (083's AC19), where a blob that is absent or not UTF-8 names no path and only a git error halts, while `held_elsewhere` reads uncommitted work on disk (084's AC23) and keeps specs at `planned` or `in-progress`, not every spec below `done`, so one loop would take a source, a set and an error policy as parameters."
    decided-at: 2026-12-02T02:37:20Z
    decided-by: rule
  - key: "perf: `check_at` attributes the `done` spec walk's commits through its own attributor and memo, and the project walk's `unclaimed_code` attributes the commits of its window again through another, reading each version of a spec's plan once in each — `runtime/src/primitives/check_unreviewed_code.rs`"
    outcome: waived
    reason: Each attributor reads a version of a spec directory once and the memo diffs a commit once per walk, the cost the plan's Cost measures (3.37 to 3.38 s a run at `c826dfd4`'s history against 2.90 s before the `done` spec walk read planned paths); the project walk is `project_scope_at`, which `write-review`'s project scope also reaches alone through `project_scope`, so sharing the `done` spec walk's attributor would tie that scope to a walk it does not run.
    decided-at: 2026-12-02T02:37:20Z
    decided-by: rule
  - key: "other: of a commit several spec directories claim that checks no box and carries no tag, every claimant `done` before it, `SpecShare::split` reads each claimant's plan from the attributor's source rather than the commit's own tree, so a later edit to one of those plans moves the commit's paths — `runtime/src/primitives/commit_attribution.rs`"
    outcome: waived
    reason: The Behavior bullet on whose change a commit is and the plan's 'A commit several directories claim and none marks' state that division with no tree, and `SpecShare`'s doc keeps 079's rule for it; AC19 binds the commit's own tree to commits no directory claims and AC21 to claimants below `done`, so reading the commit's tree here is a new requirement for the spec to take, not a slip, and it needs an untagged code commit claimed only by specs `done` before it (3 such since 2026-10-01 in 083's Resolved Questions) and a later edit to one of their plans.
    decided-at: 2026-12-05T01:57:19Z
    decided-by: rule
  - key: "other: `plan.md`'s Affected Files omits ten files 083's commits in this window changed, among them `runtime/src/interpreter/mod.rs`, `runtime/src/primitives/fix_rounds.rs`, `runtime/src/primitives/write_review/moved_scope.rs` and `runtime/tests/golden/review-basic.jsonl` — `specs/083-commit-attribution/plan.md`"
    outcome: waived
    reason: Affected Files lists the files the plan's decisions change; the ten carry call-site doc comments, test pins, a re-anchored mutant and the golden's fixture shas, each recorded by its commit, and listing shared files such as `runtime/src/interpreter/mod.rs` would give a code-only commit's path there to 083 while it is open (AC17).
    decided-at: 2026-12-05T01:57:19Z
    decided-by: rule
  - key: "other: `analysis.md` describes artifacts edited since it was written: its digests match none of the current `spec.md`, `plan.md` or `tasks.md`, and its sections lack AC20 to AC30 — `specs/083-commit-attribution/analysis.md`"
    outcome: waived
    reason: "`analysis.md` is `/ductus:analyze`'s record, which the analysis owed after this review regenerates whole; this review's analyze row reports it stale."
    decided-at: 2026-12-05T01:57:19Z
    decided-by: rule
  - key: "other: of a commit only a spec directory whose name is not UTF-8 claims, `project_share` leaves every decoded path in `others` and names none unread, so once that directory is removed the commit's code lies in no window and no result names it — `runtime/src/primitives/commit_attribution.rs`"
    outcome: waived
    reason: The trigger needs a spec directory whose name is not UTF-8, a commit it alone claims and the directory's later removal; while the tree holds the directory `check-unreviewed-code` names it not examined, and the spec's Behavior and Edge Cases do not decide where such a commit's code goes, so this is a requirement for the spec to take, not a broken contract or a mechanical fix.
    decided-at: 2026-12-05T17:47:05Z
    decided-by: rule
  - key: "security: `write-review`'s Summary of unreadable paths and `check-unreviewed-code`'s not-examined reason put each lossy name in a backticked span without `flatten_line`, so a committed name holding a newline could start a line of its own — `runtime/src/primitives/write_review.rs`"
    outcome: waived
    reason: "BE-INPUT-011 governs log output: the JSON results encode such a name, the CLI report escapes the reason through `display_text` (`runtime/src/main.rs`), and `review.md`'s Summary is a record a person reads, not a log, so no loaded rule fires and no contract breaks."
    decided-at: 2026-12-05T17:47:05Z
    decided-by: rule
  - key: "other: the `unreadable.is_empty()` clause of `nothing` in `process_waivers::run` has no test isolating it and no mutant, since the one test reaching it also drops a waiver — `runtime/src/primitives/process_waivers.rs`"
    outcome: waived
    reason: "No input makes the clause decide: `unreadable` is filled only once `LazyOwnership::belongs` has run (`runtime/src/primitives/spec_ownership.rs`), which happens only for a non-firing anchor that is then retained or dropped with a notice, so a result whose only list is `unreadable` cannot occur and a mutant removing the clause is equivalent; the clause keeps `nothing` meaning every list empty, as the description states."
    decided-at: 2026-12-05T17:47:05Z
    decided-by: rule
  - key: "other: 083's `cross-spec-impact:` omits 041 and 078, whose data models task 27 edited — `specs/083-commit-attribution/spec.md`"
    outcome: waived
    reason: "Task 27 edited 041's and 078's data models itself, as this run edits 041's again, so neither spec owes work for 083: an impact is declared for a change another spec must make (constitution §cross-spec-impact), and both data models' AC31 text is in place."
    decided-at: 2026-12-05T17:47:05Z
    decided-by: rule
  - key: "other: the plan's Cost states no measured cost for AC31's tree listing and `unreadable` fields — `specs/083-commit-attribution/plan.md`"
    outcome: waived
    reason: AC31 adds result fields to existing primitives, filled in walks they already make, so it adds no check, audit-record field or primitive, which is what the constitution's design-principles cost clause asks a spec to price.
    decided-at: 2026-12-05T17:47:05Z
    decided-by: rule
---

# Review — 083-commit-attribution

## Summary

The window runs from 083's last review, 170dd48f9 (base-source last-review), to 47a6d9478: 39 scope entries, task 27's and task 28's commits and 022's commits to files 083's plan lists. Reading depth was the operator's choice on 2026-12-05, with no option recommended: each file up to 95 KB read whole, each larger one at its window diff (`git diff -U8 170dd48f9 47a6d9478`). 24 entries were read whole. 15 are unread. Nine were read only at their hunks: `runtime/CHANGELOG.md`, `runtime/src/primitives/check_unreviewed_code.rs`, `commit_attribution.rs`, `compute_review_scope.rs`, `mod.rs` and `write_review.rs`, `runtime/src/schema/descriptions.rs` (its 28 changed constants read whole), `runtime/src/schema/primitives.rs` and `scripts/mutation/scope-attribution.py`. Four were unchanged in the window and unread by the last review too: `runtime/src/interpreter/mod.rs`, `runtime/src/main.rs`, `runtime/src/primitives/check_review_gate.rs` and `framework/bootstrap/ductus.md`. Two are generated copies, `.ductus/reference/implement.md` and `.ductus/reference/review.md`, which `scripts/gen-claude-commands.sh --check` reports in sync with their sources after this run regenerated the second. The record is written against 9c25f924c. 022's commits 0d952b61f, 640c60162 and 9c25f924c, after 47a6d9478, changed four scope entries the passes read only at their hunks, `runtime/CHANGELOG.md`, `runtime/src/schema/descriptions.rs`, `runtime/src/schema/primitives.rs` and `runtime/src/primitives/mod.rs`, which stay in `unread`, and none of the 24 entries read whole. The passes ran in five subagent parts by behaviour and the criteria step in a sixth. Each passes part read the five loaded rule files whole (232,248 bytes), and two were sent back once to finish their security reading. At 47a6d9478 the passes found one SHOULD: QUAL-CLAIM-001 at `list_scenario_files` in `runtime/src/primitives/mod.rs`, 022's shared scenario listing, which read a `scenarios/` directory it could not list as an empty one. A `chmod 000` probe in a `git clone --local` copy confirmed it. The operator deferred it to 022's task 81, committed alone as 31785228e. 022 then fixed it in 9c25f924c, whose ticked box makes that commit 022's. So the finding no longer fires at this record's head and is not counted; the operator chose to wait for that fix before writing this record. One observation showed 083's own code breaking AC31: `prune-review`'s `all` walk left out a record whose only content is an unreadable file. It was fixed in the run, with 041's data model, the description and the CHANGELOG corrected to match. Eighteen observations were fixed as chores. Most corrected stale doc counts and enumerations; one added a test that pins `SpecShare::owed_undecodable` to `split`'s division, killing mutants M53 to M55. Five were waived by the rule, among them the `unreadable.is_empty()` clause of `process_waivers::run`, which no input can make decide. Seven stored decisions matched. The eighth, on `analysis.md`, was retained, since the scope does not hold that file. The fixes passed `cargo fmt --check`, clippy and the whole `cargo test --no-fail-fast` in a worktree with its own target directory; new mutants M52 to M55 and re-anchored M63 were killed, and every mutation list's anchors check clean. AC31 was judged met only after the walk fix.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 17 commits in the window left a path to no spec.

21 of 21 acceptance criteria judged met.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

*None.*

## Low-confidence findings

*None.*

## Waived findings

*None.*

## Deferred findings

*None.*

## Acceptance criteria

- AC10 — met: `framework/reference/implement.md` §Walk through tasks step 8 commits the task's code with its `tasks.md` tick together, on its own with `--auto`, else once the operator confirms; `framework/commands/implement.md` lines for `--auto` and step 7 point at that step 8.
- AC15 — met: Step 8 of `framework/reference/implement.md` stages exactly the task's edited paths and `tasks.md`, shows the proposed subject (the operator may replace it), pushes nothing, commits nothing on a decline and goes on to step 9, and halts before the next task on a hook refusal, reporting it.
- AC11 — met: `a_ticked_commit_is_its_specs_whatever_its_subject` in `runtime/src/primitives/compute_review_scope.rs` commits `123 - 022: x` with code and a tick: 022's scope holds both paths, 034's holds neither and excludes `src/lib.rs`; `Attributor::claims` and `SpecShare::split` in `runtime/src/primitives/commit_attribution.rs` implement it.
- AC12 — met: `an_unticked_commit_under_the_same_subject_leaves_every_window` in `runtime/src/primitives/compute_review_scope.rs` has the same code under `123 - 022: x`, no tick, no plan listing it: neither spec's scope holds `src/lib.rs` and both exclude it (default template reads no tag from that subject, per `Template::tag` in `runtime/src/primitives/commit_tag.rs`).
- AC13 — met: `ComputeReviewScopeResult::commits_examined` and `commits_unclaimed` (`runtime/src/schema/primitives.rs`) are fed by `WindowCommits::of` (`runtime/src/primitives/compute_review_scope.rs`); tests `the_window_counts_its_commits_and_those_no_spec_claimed` (4 and 1, `excluded` holds the path), `a_window_whose_commits_are_all_claimed_reports_zero_unclaimed`, `a_clean_merge_is_examined_and_never_unclaimed` and `a_spec_with_no_window_reports_neither_commit_count` prove every direction, and the release `compute-review-scope --help` states both counts.
- AC16 — met: `commits_summary` in `runtime/src/primitives/write_review.rs` renders 'N of M commits in the window left a path to no spec.' or 'The scope had no window, so no commit was examined.'; `the_summary_counts_the_windows_unclaimed_commits` asserts both lines (1 of 4; no window) and that the record's frontmatter contains no `commits` field.
- AC14 — met: A search of `framework/commands/`, `framework/reference/`, `framework/templates/` and `framework/bootstrap/` for commit subject/message forms finds no instruction asking for one; `framework/reference/implement.md` step 8 says the framework prescribes no subject form, and the only subject mentions are the `[review] commit-tag` documentation in `framework/commands/review.md` and `framework/bootstrap/ductus.md`, which describe how a project's own form is read.
- AC17 — met: `Attributor::planned` in `runtime/src/primitives/commit_attribution.rs` gives a path to the one below-`done` spec whose plan names it, never to none or several; `a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec`, `a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects` (`runtime/src/primitives/compute_review_scope.rs`) and `a_path_an_open_specs_plan_alone_lists_is_not_unclaimed` (`runtime/src/primitives/check_unreviewed_code.rs`) prove each direction; both compiled descriptions and `HOW_A_COMMIT_IS_CLAIMED` in `runtime/src/main.rs` (printed after the unclaimed report) state how a commit is claimed.
- AC18 — met: `FoldTest::brought` in `runtime/src/primitives/compute_review_scope.rs` brings plan-given paths; `a_fold_below_done_brings_the_paths_its_staging_plan_gave` and `a_fold_from_done_brings_no_path_its_staging_plan_gave` prove `src/p.rs` is in the upstream scope after a project review, `src/early.rs` (changed before the staging spec) and another plan's `src/y.rs` are not, and a fold from `done` brings none; `a_path_a_staging_plan_gave_is_reported_under_the_upstream_a_fold_below_done_reached` in `runtime/src/primitives/check_unreviewed_code.rs` proves the `done` upstream reports it.
- AC19 — met: `open_plans_at`, `open_plan` and `read_tag` in `runtime/src/primitives/commit_attribution.rs` read specs, statuses, plans and template from `commit.tree()`; `a_later_plan_edit_moves_no_path_of_an_earlier_commit` (`runtime/src/primitives/check_unreviewed_code.rs`) proves, after a project review, a dropped entry and a second open plan each leave `src/p.rs` the first spec's and in its scope, and a plan listed after a committed review leaves it the project's, under an untagged and a tagged subject.
- AC20 — met: `Attributor::marked` plus `SpecShare::split` (`runtime/src/primitives/commit_attribution.rs`) give a marked claimant every path outside the others' directories and an unmarked claimant its own directory; `a_commit_checking_a_box_gives_its_spec_the_code_of_a_sweep_whatever_its_message` (`runtime/src/primitives/check_unreviewed_code.rs`, messages `x`, `feat(021): x`, `fix(030): x`, two `done` swept specs, check reports neither) and `a_commit_checking_a_box_in_two_specs_gives_each_its_code` (`runtime/src/primitives/compute_review_scope.rs`) prove it.
- AC21 — met: `Attributor::unmarked_division` reads each claimant's status in the commit's parent and its plan in the commit's own tree, and `SpecShare::split` applies `done_before` and `listed`; `a_spec_done_before_a_commit_keeps_its_directory_while_an_open_one_shares_it` (open+done and both-done), `a_commit_setting_a_spec_done_beside_an_open_one_gives_it_the_code_its_plan_lists` and `a_done_spec_a_commit_only_swept_keeps_its_directory_and_a_deletion_is_set_apart` (`runtime/src/primitives/check_unreviewed_code.rs`, nothing reported for the `done` spec) prove each direction.
- AC22 — met: `specs/079-review-and-analysis-work-converges/spec.md` AC6 reads 'by the attribution spec 083 states' and keeps only its own scope items; `specs/081-reviews-and-checks-follow-what-changed/spec.md` has no AC9 or AC10 (its labels run AC1 to AC8, AC11 to AC16), AC13 keeps only that `unread` credits no path, and its Signpost says its criteria state no attribution rule.
- AC24 — met: `Template::parse` and `Template::tag` in `runtime/src/primitives/commit_tag.rs`; tests `a_work_item_template_tags_the_spec_after_the_id` (`123 - 022: x` tags 22, `123 - x` none), `the_default_tags_the_first_spec_a_leading_scope_names` (`docs(agents, 063)` 63, `fix(022, 030)` 22) and `a_message_naming_a_spec_claims_nothing` in `runtime/src/primitives/commit_attribution.rs` (`fix(999, 012): x` none when the tree holds no 999) prove each example.
- AC25 — met: `Attributor::read_tag` and `template_in` read the template from the commit's own tree, `commit_tag::strict` halts on the end tree with `PrimitiveError::InvalidCommitTag` (names setting, value, file, accepted form); `a_commits_tag_is_read_by_the_template_its_own_tree_holds` (`runtime/src/primitives/commit_attribution.rs`) and `a_commits_tag_is_read_by_its_own_trees_template_and_a_malformed_one_halts_only_at_the_end` (`runtime/src/primitives/check_unreviewed_code.rs`) prove a later template leaves earlier commits on the default and both readings of a malformed one.
- AC26 — met: `CommitClaims::tagged` and the `tagged == self.form && !anothers` arm of `SpecShare::split` (`runtime/src/primitives/commit_attribution.rs`); `a_tag_breaks_the_tie_of_a_commit_several_directories_claim_and_none_marks` proves the `done`-tagged claimant, a non-claimant tag (each claimant keeps its directory) and a box in 012 beating a `fix(034)` tag, and `a_commit_two_open_directories_claim_tagged_a_done_spec_is_reported_under_it` (`runtime/src/primitives/check_unreviewed_code.rs`) proves it through the check.
- AC27 — met: `Attributor::claims` reads the tag when a no-claimant commit has a path no single open plan names and `CommitClaims::gives_path` gives it to the tagged spec whatever its status; `a_tag_gives_each_path_of_a_code_only_commit_no_single_open_plan_lists` (tags an open spec, a `done` spec, and 012 whose plan lists a path), `a_tag_gives_its_spec_a_path_no_plan_lists` (`runtime/src/primitives/compute_review_scope.rs`) and `a_path_an_open_specs_plan_alone_lists_is_not_unclaimed` (`runtime/src/primitives/check_unreviewed_code.rs`, `done` spec reports it, commit not unclaimed) prove it.
- AC28 — met: `FoldTest::brought` includes paths a tag naming the staging spec gave; `a_fold_below_done_brings_the_paths_its_staging_plan_gave` (the `feat(1234.1)` cases bring `src/tagged.rs`, the untagged ones do not) and `a_path_a_staging_plan_gave_is_reported_under_the_upstream_a_fold_below_done_reached` (`runtime/src/primitives/check_unreviewed_code.rs`) prove it with a project review before the fold.
- AC29 — met: `[review] commit-tag` is in `SECTIONS` in `runtime/src/schema/config_keys.rs`, in `docs/configuration.md`'s `[review]` list, the schema block of `framework/bootstrap/ductus.md` §Project Configuration and `framework/commands/review.md`'s Inputs; `the_installer_documents_the_registry`, `the_configuration_doc_documents_the_registry` and `the_review_commands_inputs_name_every_review_key` (which replaces the key and asserts `commit-tag` is reported missing) walk the registry and fail on an omission.
- AC30 — met: A meaning-level search of `framework/`, `.ductus/docs/`, `docs/`, `runtime/src/` and `AGENTS.md` for claims that no message is read or that a subject's named spec reviews beyond the ties finds only current statements ('whatever its message says', tag breaks only ties); the non-history sections of 020, 051, 066, 079, 081, 084 and 086 and `framework/reference/review.md` §Window and coverage (line 390) point at 083 or state this rule; the old rule appears only in Resolved Questions/Motivation (079's attribution answer, read as a record).
- AC31 — met: Names are read on their bytes by `CommitClaims::unnamed` and `undecodable`, `spec_place` and `SpecShare::split_beside_unnamed` in `runtime/src/primitives/commit_attribution.rs`: `an_undecodable_directory_claims_nothing_for_the_spec_of_its_number` and `a_decoded_directory_claims_through_an_undecodable_file_inside_it` there, `a_path_whose_name_is_not_utf8_is_unreadable_and_owes_one_review` in `runtime/src/primitives/compute_review_scope.rs` (Linux, green in runtime run 47542937914 at 47a6d9478) and `an_owned_undecodable_file_is_named_and_a_shared_undecodable_directory_is_not_examined` in `runtime/src/primitives/spec_ownership.rs` prove the fixture's four claims; `compute-review-scope`, `check-unreviewed-code` (`a_window_owing_an_unreadable_path_and_an_undecodable_directory_are_not_examined`), `diff-cross-spec`, `brief-re-read`, `check-prescriptions`, `process-waivers`, `process-decisions` and `prune-review` each name such a path unread, the last five read whole by this review's passes, and `prune-review`'s `all` walk does once this run's fix lists a record whose only content is one (`a_walk_lists_a_record_whose_only_content_is_an_unreadable_file` in `runtime/src/primitives/prune_review.rs`).

## Observations

- security: `write-review`'s Summary of unreadable paths and `check-unreviewed-code`'s not-examined reason put each lossy name in a backticked span without `flatten_line`, so a committed name holding a newline could start a line of its own — `runtime/src/primitives/write_review.rs` — **waived**: BE-INPUT-011 governs log output: the JSON results encode such a name, the CLI report escapes the reason through `display_text` (`runtime/src/main.rs`), and `review.md`'s Summary is a record a person reads, not a log, so no loaded rule fires and no contract breaks. (decided by the rule)
- other: a spec retired or consolidated below `done` without a fold keeps each path its plan gave a commit no spec claimed, read by no review, since `FoldTest::brought` brings only a staging spec's — `specs/083-commit-attribution/spec.md` — **waived**: 083's Resolved Question on when a commit's plan claim is read keeps such a path the removed spec's as its own directory's commits stay, by 079's Resolved Question on what a review reads after a fold, which leaves a removed spec's commits excluded; the plan's paths follow the same rule. (decided by the rule)
- other: test modules build plan tables inline or with a local helper, `plan_listing` in `check_unreviewed_code.rs` and `plan` in `commit_attribution.rs` among them, rather than through one shared builder — `runtime/src/primitives/check_unreviewed_code.rs` — **waived**: Inline plan tables are the test idiom across eight test modules, `derive_routing_candidates.rs`, `prune_review.rs`, `spec_ownership.rs` and `write_review.rs` among them, most holding one fixed row; one builder in `git_fixture` would refactor those specs' tests, not 083's code. (decided by the rule)
- perf: `Attributor::claims` computes `planned` for callers that read only `paths` or `is_claimed_by`: `moved_scope`, `diff_cross_spec` and the `belongs_to` branch of `FoldTest::brought` — `runtime/src/primitives/commit_attribution.rs` — **waived**: `open_plans_at` keeps each spec root's listing by its tree id and each spec directory's plan by the directory's tree id, so each version is read once per attributor and a commit no spec directory changed reuses its parent's reading, the bounded cost the plan's Cost states; an entry point for callers that ignore `planned` would split the one attribution answer `commit_attribution.rs` gives (spec 079, AC6). (decided by the rule)
- other: `Attributor::open_plans_at` reads each spec's status and plan from a commit's tree, as `held_elsewhere` in `compute_review_scope.rs` reads them from the working tree, with another set of specs and another error policy — `runtime/src/primitives/commit_attribution.rs` — **waived**: The two loops read different sources for different requirements: attribution reads each commit's own tree (083's AC19), where a blob that is absent or not UTF-8 names no path and only a git error halts, while `held_elsewhere` reads uncommitted work on disk (084's AC23) and keeps specs at `planned` or `in-progress`, not every spec below `done`, so one loop would take a source, a set and an error policy as parameters. (decided by the rule)
- perf: `check_at` attributes the `done` spec walk's commits through its own attributor and memo, and the project walk's `unclaimed_code` attributes the commits of its window again through another, reading each version of a spec's plan once in each — `runtime/src/primitives/check_unreviewed_code.rs` — **waived**: Each attributor reads a version of a spec directory once and the memo diffs a commit once per walk, the cost the plan's Cost measures (3.37 to 3.38 s a run at `c826dfd4`'s history against 2.90 s before the `done` spec walk read planned paths); the project walk is `project_scope_at`, which `write-review`'s project scope also reaches alone through `project_scope`, so sharing the `done` spec walk's attributor would tie that scope to a walk it does not run. (decided by the rule)
- other: of a commit several spec directories claim that checks no box and carries no tag, every claimant `done` before it, `SpecShare::split` reads each claimant's plan from the attributor's source rather than the commit's own tree, so a later edit to one of those plans moves the commit's paths — `runtime/src/primitives/commit_attribution.rs` — **waived**: The Behavior bullet on whose change a commit is and the plan's 'A commit several directories claim and none marks' state that division with no tree, and `SpecShare`'s doc keeps 079's rule for it; AC19 binds the commit's own tree to commits no directory claims and AC21 to claimants below `done`, so reading the commit's tree here is a new requirement for the spec to take, not a slip, and it needs an untagged code commit claimed only by specs `done` before it (3 such since 2026-10-01 in 083's Resolved Questions) and a later edit to one of their plans. (decided by the rule)
- other: `plan.md`'s Affected Files omits ten files 083's commits in this window changed, among them `runtime/src/interpreter/mod.rs`, `runtime/src/primitives/fix_rounds.rs`, `runtime/src/primitives/write_review/moved_scope.rs` and `runtime/tests/golden/review-basic.jsonl` — `specs/083-commit-attribution/plan.md` — **waived**: Affected Files lists the files the plan's decisions change; the ten carry call-site doc comments, test pins, a re-anchored mutant and the golden's fixture shas, each recorded by its commit, and listing shared files such as `runtime/src/interpreter/mod.rs` would give a code-only commit's path there to 083 while it is open (AC17). (decided by the rule)
- bug: under `all`, `prune-review`'s walk lists a feature only for a drop, a rewrite or ownership not examined, so a record whose only content is an owned file whose name is not UTF-8 is left out and the walk names that file nowhere, against AC31 and step 4 of `framework/commands/prune.md` — `runtime/src/primitives/prune_review.rs` (breaks the spec's contract) — **fixed**
- convention: `fn named` in the `commit_attribution.rs` tests is a one-line alias of the neighbouring `strings` helper — `runtime/src/primitives/commit_attribution.rs` — **fixed** (decided by the rule)
- other: `SpecShare::owed_undecodable` restates `split`'s per-path division for paths held as bytes, and no test put a decoded and an undecodable path of one marked, tagged or below-`done` commit in the same share, so the two copies could drift while mutants M375 and M392 anchor `split`'s alone — `runtime/src/primitives/commit_attribution.rs` — **fixed** (decided by the rule)
- other: of a commit only a spec directory whose name is not UTF-8 claims, `project_share` leaves every decoded path in `others` and names none unread, so once that directory is removed the commit's code lies in no window and no result names it — `runtime/src/primitives/commit_attribution.rs` — **waived**: The trigger needs a spec directory whose name is not UTF-8, a commit it alone claims and the directory's later removal; while the tree holds the directory `check-unreviewed-code` names it not examined, and the spec's Behavior and Edge Cases do not decide where such a commit's code goes, so this is a requirement for the spec to take, not a broken contract or a mechanical fix. (decided by the rule)
- convention: `spec_ownership.rs`'s module doc names two cases in which ownership is not examined, where `walk` makes a third, a commit the spec shares with a spec directory whose name is not UTF-8 — `runtime/src/primitives/spec_ownership.rs` — **fixed** (decided by the rule)
- convention: `UnreviewedNotExamined::reason`'s doc names only a window not placed and a record not read, where `check-unreviewed-code` also names a spec directory whose name is not UTF-8 and a window owing paths no review can read — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention: `UnreviewedDoneSpec::commits`' doc counts the commits that gave the spec a path listed in the entry, where `DoneSubject::code` also counts a commit that gave it only a path no review can read — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- other: the `unreadable.is_empty()` clause of `nothing` in `process_waivers::run` has no test isolating it and no mutant, since the one test reaching it also drops a waiver — `runtime/src/primitives/process_waivers.rs` — **waived**: No input makes the clause decide: `unreadable` is filled only once `LazyOwnership::belongs` has run (`runtime/src/primitives/spec_ownership.rs`), which happens only for a non-firing anchor that is then retained or dropped with a notice, so a result whose only list is `unreadable` cannot occur and a mutant removing the clause is equivalent; the clause keeps `nothing` meaning every list empty, as the description states. (decided by the rule)
- convention: `process_waivers.rs`'s module doc and `Classified`'s doc count `the five lists`, where the result also moves `unreadable` to the list file — `runtime/src/primitives/process_waivers.rs` — **fixed** (decided by the rule)
- convention: `check_prescriptions.rs`'s `bounded` doc names `differing`, `unprescribed` and `failed` as the lists the file form moves, omitting `unreadable` — `runtime/src/primitives/check_prescriptions.rs` — **fixed** (decided by the rule)
- convention: `diff_cross_spec.rs`'s `run` doc says only `cross-spec-paths` moves to the list file, omitting `unreadable` — `runtime/src/primitives/diff_cross_spec.rs` — **fixed** (decided by the rule)
- convention: `FixRoundCheck::Exempt`'s doc says each changed path of an exempt round is exempt or changed only by another spec's commits, omitting a round of paths whose names are not UTF-8 — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention: `BRIEF_RE_READ` says `kind` is `empty` when all three lists are, where its last sentence makes a round holding only `unreadable` paths `exempt` — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention: `COMPUTE_REVIEW_SCOPE` says the list file holds `all seven` lists, where the file form also moves `unreadable` there — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention: `PROCESS_WAIVERS` says the list file holds `all five` lists, each key present, and a result with all five empty reads no setting, and `CHECK_PRESCRIPTIONS` says `the three lists`, while the `lists_file` docs of process-waivers, process-decisions, brief-re-read and check-prescriptions omit `unreadable`, which each moves there when it holds a path — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention: `DERIVE_DEPENDENCIES` and `DERIVE_REFERENCES` carry the garbled clause `as is one whose path the index holds is not UTF-8` — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention: §Window and coverage says `whose owner such a spec directory leaves unknown`, with no antecedent for `such a spec directory` — `framework/reference/review.md` — **fixed** (decided by the rule)
- convention: §Fix-round loop says an exempt path is not re-read because `/{project}:analyze` reads each such edit again, where a round of paths whose names are not UTF-8 is exempt and read by neither — `framework/reference/review.md` — **fixed** (decided by the rule)
- convention: `plan.md`'s `Names that are not UTF-8` names the type `Undecodable`, where the code's is `PathBytes` — `specs/083-commit-attribution/plan.md` — **fixed** (decided by the rule)
- convention: `plan.md`'s Affected Files row for `runtime/src/schema/primitives.rs` says `unreadable` on nine results, where seven gained it — `specs/083-commit-attribution/plan.md` — **fixed** (decided by the rule)
- convention: `plan.md`'s 066 bullet says compute-review-scope's result keeps its fields and its `BE-COMPAT-001` paragraph says no field is added, where AC31 adds `unreadable` to seven results — `specs/083-commit-attribution/plan.md` — **fixed** (decided by the rule)
- other: 083's `cross-spec-impact:` omits 041 and 078, whose data models task 27 edited — `specs/083-commit-attribution/spec.md` — **waived**: Task 27 edited 041's and 078's data models itself, as this run edits 041's again, so neither spec owes work for 083: an impact is declared for a change another spec must make (constitution §cross-spec-impact), and both data models' AC31 text is in place. (decided by the rule)
- other: the plan's Cost states no measured cost for AC31's tree listing and `unreadable` fields — `specs/083-commit-attribution/plan.md` — **waived**: AC31 adds result fields to existing primitives, filled in walks they already make, so it adds no check, audit-record field or primitive, which is what the constitution's design-principles cost clause asks a spec to price. (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/consolidate.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/target.md`
- `.github/workflows/framework-checks.yml`
- `.pi/prompts/ductus-consolidate.md`
- `.pi/prompts/ductus-implement.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-target.md`
- `framework/commands/consolidate.md`
- `framework/commands/review.md`
- `framework/commands/target.md`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_unfolded_specs.rs`
- `runtime/src/primitives/create_feature.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/derive_dependencies.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/derive_routing_candidates.rs`
- `runtime/src/primitives/pipeline_view.rs`
- `runtime/src/primitives/prune_plan.rs`
- `runtime/src/primitives/prune_project.rs`
- `runtime/src/primitives/prune_project/moves.rs`
- `runtime/src/primitives/prune_tasks.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/resolve_feature.rs`
- `runtime/src/primitives/validate_frontmatter.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/tests/golden/review-basic.jsonl`
- `scripts/mutation/containment-and-bounds-067.py`
- `scripts/mutation/corpus-walk-visits-once-022.py`
- `scripts/mutation/outward-link-reads-067.py`
- `scripts/mutation/owner-reviews-067-checks.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-46.py`
- `scripts/mutation/review-022-task-48.py`
- `scripts/mutation/routing-status-and-slugs-022.py`
- `scripts/mutation/scenario-listing-drops-022.py`
- `scripts/mutation/status-view-fit-022.py`
- `scripts/mutation/undecodable-feature-dirs-022.py`
- `scripts/mutation/undecodable-tracked-paths-022.py`
- `scripts/mutation/undecodable-untracked-specs-022.py`
- `scripts/mutation/unlistable-spec-root-022.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/writecode-no-incomplete-task-022.py`
- `specs/019-config-decisions/analysis.md`
- `specs/020-code-review/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/dashboard-primitive.md`
- `specs/022-deterministic-runtime/scenarios/unreadable-scenario-is-reported.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-bundling.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/041-task-pruning/analysis.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/data-model.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `runtime/src/interpreter/payload.rs` — left out of fix round 1
- `runtime/src/primitives/check_artifacts.rs` — left out of fix round 1
- `runtime/src/primitives/dashboard.rs` — left out of fix round 1
- `runtime/src/primitives/mod.rs` — left out of fix round 1
- `runtime/src/primitives/read_spec.rs` — left out of fix round 1
- `runtime/src/primitives/validate_frontmatter.rs` — left out of fix round 1
- `scripts/mutation/containment-and-bounds-067.py` — left out of fix round 1
- `scripts/mutation/outward-link-reads-067.py` — left out of fix round 1
- `scripts/mutation/review-022-fixes-2026-11-19.py` — left out of fix round 1
- `scripts/mutation/scenario-listing-drops-022.py` — left out of fix round 1
- `scripts/mutation/unreadable-scenario-paths-046.py` — left out of fix round 1
- `specs/022-deterministic-runtime/data-model.md` — left out of fix round 1
- `specs/022-deterministic-runtime/scenarios/unreadable-scenario-is-reported.md` — left out of fix round 1
- `specs/022-deterministic-runtime/tasks.md` — left out of fix round 1

## Unexamined governance

*None.*

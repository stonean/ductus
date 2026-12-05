---
spec: 083-commit-attribution
last-run: 2026-12-05T01:57:19Z
reviewed-against: 42bad5bf71bd2ab6e295fa1458e7db6aeb0fd441
diff-base: 381aef38ebef27884dbbd31580e2bfeaac994464
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 33
scope: 47
unread:
  - .ductus/reference/implement.md
  - .ductus/reference/review.md
  - framework/bootstrap/ductus.md
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/mod.rs
  - runtime/src/main.rs
  - runtime/src/primitives/check_review_gate.rs
  - runtime/src/primitives/check_unreviewed_code.rs
  - runtime/src/primitives/compute_review_scope.rs
  - runtime/src/primitives/mod.rs
  - runtime/src/primitives/write_review.rs
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
  - scripts/mutation/scope-attribution.py
excluded: 284
contract-breaks: 0
skipped-passes: []
fix-rounds: 3
re-reads: 2
diff-checked: 1
not-re-read: 0
budget-stop: false
reviewed-digest: {}
criteria-judged: 20
criteria-met: 20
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
blocking: false
dispositions:
  fixed: 10
  deferred: 0
  waived: 8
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
---

# Review — 083-commit-attribution

## Summary

Window: the default, where 083's last review ended (`381aef38`, base-source last-review), to `42bad5bf`. Read plan, the agent's recommendation adopted by the operator, 2026-12-04: files up to 95 KB whole, `commit_attribution.rs` whole, and the larger files at 083's own commits' hunks with every item they touch read whole in the current file, by six passes parts and two criteria parts; each passes part read all five loaded rule files whole (232,248 bytes) and ran all five passes. Examined 33 of the record's 47 entries whole; the 48th, this record, `review.md`, was read too and is left out of its own denominator. Unread, by plan: `.ductus/reference/implement.md` and `.ductus/reference/review.md`, generated from their `framework/reference/` sources, read whole, `scripts/gen-claude-commands.sh --check` reporting them in sync; `runtime/CHANGELOG.md` past its Unreleased section, published history; `framework/bootstrap/ductus.md` past its `[review]` block and 083's hunks; `compute_review_scope.rs`, `check_unreviewed_code.rs` (125,298 of 137,990 bytes), `main.rs`, `mod.rs`, `write_review.rs`, `interpreter/mod.rs` and `check_review_gate.rs` past 083's hunks and the items they touch; `descriptions.rs` past the two constants 083 changed, `COMPUTE_REVIEW_SCOPE` and `CHECK_UNREVIEWED_CODE`; `schema/primitives.rs`, which 083 did not change here, past its window diff and the two result structs; and `scripts/mutation/scope-attribution.py` past the entries 083's hunks touch. Deleted, nothing to read: the five files of `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/`, the spec's directory before its rename. No rule finding. Criteria: all 20 judged met, AC12 and AC17 on texts this run corrected to name the default template and to leave a path no single open plan lists to AC27's tag; the criteria parts ran each criterion's fixtures (517 tests passed), five clone mutants each failing the criterion tests, and AC29's registry tests failing in a clone with the key removed from each of the three documents. All 76 mutants 083 added or changed were run in a clone and killed. Rule discovery left seven rule files to analysis alone by their headers: accessibility-frontend.md, api-backend.md, concurrency-backend.md, observability-backend.md, performance-backend.md, performance-frontend.md and reliability-backend.md. Outside the scope: `check_prescriptions::run`'s `# Errors` omitted `InvalidCommitTag` as `brief_re_read::run`'s did; fixed as a chore in this run, recorded nowhere else.

3 fix round(s): 2 re-read, 1 diff-checked, 0 exempt, 0 not re-read.

24 of 217 commits in the window left a path to no spec.

20 of 20 acceptance criteria judged met.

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

- AC10 — met: framework/reference/implement.md §Walk through tasks step 8 commits the task's code and its tasks.md tick in one commit, with --auto ('commit on your own') and without (confirmed); framework/commands/implement.md --auto Flags bullet and step 7 both point at step 8.
- AC15 — met: Step 8 without --auto: shows staged paths and a proposed subject, commits once the operator confirms under the subject the operator gives if any; stages only the task's paths and tasks.md; 'Never push'; a declined commit commits nothing and goes to step 9; a hook refusal halts, reports, leaves code and tick on disk, starts no next task.
- AC11 — met: compute_review_scope::tests::a_ticked_commit_is_its_specs_whatever_its_subject: `123 - 022: x` with code + tick puts src/lib.rs and 022's tasks.md in 022's scope, none in 034's (excluded); both directions asserted; passes.
- AC12 — met: compute_review_scope::tests::an_unticked_commit_under_the_same_subject_leaves_every_window: same change, no tick, no plan -> absent from both open specs' scope and in excluded (Attributor::claims leaves is_unclaimed); passes. Re-judged on its corrected text, which names the default `[review] commit-tag` the fixture runs under.
- AC13 — met: ComputeReviewScopeResult commits-examined/-unclaimed set from WindowCommits (attribute_window); tests the_window_counts_its_commits_and_those_no_spec_claimed (4/1, excluded holds the path), a_window_whose_commits_are_all_claimed_reports_zero_unclaimed (2/0), a_clean_merge_is_examined_and_never_unclaimed (4/0), a_spec_with_no_window_reports_neither_commit_count (None, keys absent), plus mcp.rs a_scope_past_the_read_size... inline counts; COMPUTE_REVIEW_SCOPE text states both counts (no test pins that sentence).
- AC16 — met: write_review::report_summary renders `{u} of {e} commits in the window left a path to no spec.` or `The scope had no window, so no commit was examined.`; test the_summary_counts_the_windows_unclaimed_commits asserts '1 of 4' and the no-window line and that the frontmatter holds no 'commits'; passes.
- AC14 — met: No framework command, reference, bootstrap file or template asks for a subject form: step 8 says 'the framework prescribes no subject form'; the only subject mentions are review.md Inputs, docs/configuration.md and bootstrap/ductus.md documenting the optional commit-tag template.
- AC17 — met: Attributor::planned/open_plans_at (exactly one plan below done, a done or unreadable-status plan gives none); fixtures commit_attribution::a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec, compute_review_scope::a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects, check_unreviewed_code::a_path_an_open_specs_plan_alone_lists_is_not_unclaimed cover each direction (one plan, none, two plans, done plan); both descriptions and main.rs HOW_A_COMMIT_IS_CLAIMED state the ways, pinned by mcp.rs descriptions_state_every_way_a_commit_is_claimed and main.rs the_unreviewed_code_report_names_each_subject_and_path; all pass; mutant allowing a done plan to give a path is killed. Re-judged on its corrected text, whose plans give no path no open plan or several list, leaving those to AC27's tag.
- AC18 — met: FoldTest::brought reads gives_path (planned or tagged) of each commit may_give admits; compute_review_scope::a_fold_below_done_brings_the_paths_its_staging_plan_gave and a_fold_from_done_brings_no_path_its_staging_plan_gave (project review between, early.rs not brought, done brings none) and check_unreviewed_code::a_path_a_staging_plan_gave_is_reported_under_the_upstream_a_fold_below_done_reached (002-b reports p.rs; done -> none); pass.
- AC19 — met: open_plans_at reads the commit's own tree, tag_of/template_in its own tree's config; check_unreviewed_code::a_later_plan_edit_moves_no_path_of_an_earlier_commit proves a plan dropping the entry and a second open plan each leave p.rs 001-a's and in its scope, and a plan listed after a committed review leaves it the project's (chore variant); a_path_a_plan_gave_a_spec_done_since_is_reported_under_it also passes.
- AC20 — met: Attributor::marked + SpecShare::split; check_unreviewed_code::a_commit_checking_a_box_gives_its_spec_the_code_of_a_sweep_whatever_its_message runs subjects `x`, `feat(021): x`, `fix(030): x`: 021 scope holds src/code.rs and tasks.md, not 030/040 spec.md, and done_specs is empty; compute_review_scope::a_commit_checking_a_box_in_two_specs_gives_each_its_code covers two marked specs; all pass; mutant disabling marked kills 8 tests.
- AC21 — met: unmarked_division (done_before from the parent's tree, listed from the commit's plans) + split; commit_attribution::a_spec_done_before_a_commit_keeps_its_directory_while_an_open_one_shares_it (open+done and both-done cases), a_commit_setting_a_spec_done_beside_an_open_one_gives_it_the_code_its_plan_lists, check_unreviewed_code::a_done_spec_a_commit_only_swept_keeps_its_directory... (done_specs empty) pass; mutant dropping the done_before exemption is killed (note: the check-side assertion alone does not distinguish it, since an in-progress sibling takes the path either way; commit_attribution's share assertions do).
- AC22 — met: 079 AC6 reads 'by the attribution spec 083 states' and restates no attribution rule; 081 has no AC9 or AC10 and its AC13 is only 'A review record's `unread` credits no path, whatever a spec's record lists there.'; 081 Behavior, Edge Cases and signposts point at 083, only Resolved Questions and Motivation keep the earlier rule.
- AC24 — met: commit_tag::Template::parse/tag; commit_tag::tests::a_work_item_template_tags_the_spec_after_the_id (`123 - 022: x` -> 022, `123 - x` -> none) and the_default_tags_the_first_spec_a_leading_scope_names (`docs(agents, 063)` -> 063, `fix(022, 030)` -> 022); commit_attribution::a_message_naming_a_spec_claims_nothing (`fix(999, 012)` -> no tag when tree holds no 999) and a_template_tags_a_work_item_subject_with_a_spec_the_tree_holds; all five cases covered, pass.
- AC25 — met: Attributor::template_in reads the commit's own tree's config (lenient), Attributor::new/CodeRule::strict halt with PrimitiveError::InvalidCommitTag (setting, value, file, accepted form); tests commit_attribution::a_commits_tag_is_read_by_the_template_its_own_tree_holds (template set after a commit leaves it read by the default; malformed halts new() and reads no tag at_tree) and check_unreviewed_code::a_commits_tag_is_read_by_its_own_trees_template_and_a_malformed_one_halts_only_at_the_end (halt at the end commit naming the setting, value, file; walked commit reads no tag, --since included); a throwaway probe test in my clone confirmed compute-review-scope also halts naming all four (no committed test names that primitive's halt).
- AC26 — met: SpecShare::split tagged branch + CommitClaims::tagged/gives_path; commit_attribution::a_tag_breaks_the_tie_of_a_commit_several_directories_claim_and_none_marks proves all three cases (tag a done claimant, tag a non-claimant spec each claimant keeping its directory, box in a claimant's tasks.md beats the other's tag) and check_unreviewed_code::a_commit_two_open_directories_claim_tagged_a_done_spec_is_reported_under_it; pass; mutant ignoring the tag in split is killed.
- AC27 — met: claims() sets tagged for a code-only commit with an unplanned path; commit_attribution::a_tag_gives_each_path_of_a_code_only_commit_no_single_open_plan_lists (tag an open spec, a done spec, and a spec other than the plan's: the plan's path stays the plan's spec's, rest to the tag; not unclaimed), compute_review_scope::a_tag_gives_its_spec_a_path_no_plan_lists and a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects (feat(002)), check_unreviewed_code::a_path_an_open_specs_plan_alone_lists_is_not_unclaimed (fix(002) -> reported under done 002-b, unclaimed absent); pass; mutant making is_unclaimed ignore the tag is killed (7 tests).
- AC28 — met: FoldTest::brought admits tagged paths via may_give/gives_path; compute_review_scope::a_fold_below_done_brings_the_paths_its_staging_plan_gave (feat(1234.1) brings src/tagged.rs, untagged does not, from-done brings none) and check_unreviewed_code::a_path_a_staging_plan_gave_is_reported_under_the_upstream_a_fold_below_done_reached (002-b reports p.rs and tagged.rs), each with a project review between; pass.
- AC29 — met: Key in config_keys.rs SECTIONS [review] keys, docs/configuration.md, framework/bootstrap/ductus.md §Project Configuration and framework/commands/review.md Inputs; omitting it from each in clone-C2 fails the_configuration_doc_documents_the_registry, the_installer_documents_the_registry and the_review_commands_inputs_name_every_review_key respectively (baseline 19 passed); each restored.
- AC30 — met: Whole-text read of the signposts, Behavior and Edge Cases of 020, 051, 066, 079, 081, 084 and 086 found no passage saying no commit message is read or that a subject-named spec reviews beyond tag ties; each attribution mention points at 083 or states the tag rule. Corpus greps of framework/, .ductus/docs/, docs/, runtime/src/ and AGENTS.md found only tag-rule statements, directory/box decisions and allowed records.

## Observations

- other: the `write_review.rs` test module adds its own `plan_listing` plan-table helper, another local builder beside those in `check_unreviewed_code.rs` and `commit_attribution.rs` — `runtime/src/primitives/write_review.rs` — **waived**: Inline plan tables are the test idiom across eight test modules, `derive_routing_candidates.rs`, `prune_review.rs`, `spec_ownership.rs` and `write_review.rs` among them, most holding one fixed row; one builder in `git_fixture` would refactor those specs' tests, not 083's code. (decided by the rule)
- perf: `Attributor::claims` now also reads tags and, for a tied commit, its parent's statuses and plans, which `diff_cross_spec::compute` and `refuse_a_moved_scope` compute and never use, reading only `paths` or `is_claimed_by` — `runtime/src/primitives/commit_attribution.rs` — **waived**: `open_plans_at` keeps each spec root's listing by its tree id and each spec directory's plan by the directory's tree id, so each version is read once per attributor and a commit no spec directory changed reuses its parent's reading, the bounded cost the plan's Cost states; an entry point for callers that ignore `planned` would split the one attribution answer `commit_attribution.rs` gives (spec 079, AC6). (decided by the rule)
- other: `SpecShare`'s doc comment says a commit only other specs claim gives the spec nothing, though under AC26 the spec such a commit's tag names takes every path outside the claimants' directories — `runtime/src/primitives/commit_attribution.rs` — **fixed** (decided by the rule)
- other: of a commit several spec directories claim that checks no box and carries no tag, every claimant `done` before it, `SpecShare::split` reads each claimant's plan from the attributor's source rather than the commit's own tree, so a later edit to one of those plans moves the commit's paths — `runtime/src/primitives/commit_attribution.rs` — **waived**: The Behavior bullet on whose change a commit is and the plan's 'A commit several directories claim and none marks' state that division with no tree, and `SpecShare`'s doc keeps 079's rule for it; AC19 binds the commit's own tree to commits no directory claims and AC21 to claimants below `done`, so reading the commit's tree here is a new requirement for the spec to take, not a slip, and it needs an untagged code commit claimed only by specs `done` before it (3 such since 2026-10-01 in 083's Resolved Questions) and a later edit to one of their plans. (decided by the rule)
- other: two comments in `commit_tag.rs`, its module doc and the doc of `the_default_tags_the_first_spec_a_leading_scope_names`, point at the retired `subject_scope_forms`, a name no live artifact holds — `runtime/src/primitives/commit_tag.rs` — **fixed** (decided by the rule)
- other: `ComputeReviewScopeResult::commits_unclaimed`'s doc comment, which renders into the result's published schema, says only a plan keeps a commit out of the count, omitting a tag (AC27) — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- other: `diff-cross-spec`, `brief-re-read` and `check-prescriptions` halt on a malformed `[review] commit-tag` in the working tree's configuration, through `Attributor::new`, and none of their descriptions says so — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention: test comments say a commit checks a box where it appends one already checked, which marks nothing, the commit being the spec's by its directory: `stage`, `changed_while_done`, `owed_at_with`, `a_fold_from_done_leaves_a_window_spanning_its_commits_excluding_them` and three in-body comments in `compute_review_scope.rs`, `Prep::Exempt` and `write_exempt` in `runtime/tests/result_sizes.rs`, and `another_specs_commit_between_rounds_leaves_the_round` and a project-round landing in `runtime/tests/fix_rounds.rs` — `runtime/src/primitives/compute_review_scope.rs` — **fixed** (decided by the rule)
- other: `brief_re_read::run`'s `# Errors` omits `InvalidCommitTag`, which `fix_rounds::round_paths` returns for a malformed `[review] commit-tag` once a commit lies between the round's base and snapshot — `runtime/src/primitives/brief_re_read.rs` — **fixed** (decided by the rule)
- other: `commit-counts.py`'s docstring says a commit with no tick and no path a plan lists leaves every window, which a tag naming a spec contradicts (AC27) — `scripts/mutation/commit-counts.py` — **fixed** (decided by the rule)
- other: `plan.md`'s Affected Files omits ten files 083's commits in this window changed, among them `runtime/src/interpreter/mod.rs`, `runtime/src/primitives/fix_rounds.rs`, `runtime/src/primitives/write_review/moved_scope.rs` and `runtime/tests/golden/review-basic.jsonl` — `specs/083-commit-attribution/plan.md` — **waived**: Affected Files lists the files the plan's decisions change; the ten carry call-site doc comments, test pins, a re-anchored mutant and the golden's fixture shas, each recorded by its commit, and listing shared files such as `runtime/src/interpreter/mod.rs` would give a code-only commit's path there to 083 while it is open (AC17). (decided by the rule)
- other: AC17 says a commit touching no spec directory gives no path that no open spec's plan lists or that several do, though AC27 gives each such path to the spec its tag names — `specs/083-commit-attribution/spec.md` — **fixed** (decided by the rule)
- other: AC12 says the unticked commit under `123 - 022: x` is claimed by no spec, which holds under the default `[review] commit-tag` only; under `{work item id} - {spec}: {message}` its tag names 022 — `specs/083-commit-attribution/spec.md` — **fixed** (decided by the rule)
- other: `analysis.md` describes artifacts edited since it was written: its digests match none of the current `spec.md`, `plan.md` or `tasks.md`, and its sections lack AC20 to AC30 — `specs/083-commit-attribution/analysis.md` — **waived**: `analysis.md` is `/ductus:analyze`'s record, which the analysis owed after this review regenerates whole; this review's analyze row reports it stale. (decided by the rule)
- convention: `plan.md`'s *Measured before the rule ships* reads as work still to do, though task 16, which carried it, is checked and the Cost paragraph records the timing — `specs/083-commit-attribution/plan.md` — **fixed** (decided by the rule)
- other: a spec retired or consolidated below `done` without a fold keeps each path its plan gave a commit no spec claimed, read by no review, since `FoldTest::brought` brings only a staging spec's — `specs/083-commit-attribution/spec.md` — **waived**: 083's Resolved Question on when a commit's plan claim is read keeps such a path the removed spec's as its own directory's commits stay, by 079's Resolved Question on what a review reads after a fold, which leaves a removed spec's commits excluded; the plan's paths follow the same rule. (decided by the rule)
- other: `Attributor::open_plans_at` reads each spec's status and plan from a commit's tree, as `held_elsewhere` in `compute_review_scope.rs` reads them from the working tree, with another set of specs and another error policy — `runtime/src/primitives/commit_attribution.rs` — **waived**: The two loops read different sources for different requirements: attribution reads each commit's own tree (083's AC19), where a blob that is absent or not UTF-8 names no path and only a git error halts, while `held_elsewhere` reads uncommitted work on disk (084's AC23) and keeps specs at `planned` or `in-progress`, not every spec below `done`, so one loop would take a source, a set and an error policy as parameters. (decided by the rule)
- perf: `check_at` attributes the `done` spec walk's commits through its own attributor and memo, and the project walk's `unclaimed_code` attributes the commits of its window again through another, reading each version of a spec's plan once in each — `runtime/src/primitives/check_unreviewed_code.rs` — **waived**: Each attributor reads a version of a spec directory once and the memo diffs a commit once per walk, the cost the plan's Cost measures (3.37 to 3.38 s a run at `c826dfd4`'s history against 2.90 s before the `done` spec walk read planned paths); the project walk is `project_scope_at`, which `write-review`'s project scope also reaches alone through `project_scope`, so sharing the `done` spec walk's attributor would tie that scope to a walk it does not run. (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.gitattributes`
- `.githooks/pre-commit`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `README.md`
- `docs/rules.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/govern.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
- `framework/commands/fold.md`
- `framework/commands/prune.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/rules/security-backend.md`
- `framework/templates/ci/adopter-generators.yml`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/legacy-prose-commands.txt`
- `runtime/src/host.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/installed_paths.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/prune_project.rs`
- `runtime/src/primitives/prune_project/moves.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/review_command.rs`
- `scripts/audit/README.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/departures-bounded.py`
- `scripts/mutation/destination-checks.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/exec-fold-write-spec-body-022.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/render-help.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/status-view-identity.py`
- `scripts/mutation/tool-loading.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-mutation-run.py`
- `scripts/tests/test-transitional-bootstrap-parity.sh`
- `specs/000-slash-commands/analysis.md`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/spec.md`
- `specs/000-slash-commands/tasks.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
- `specs/019-config-decisions/tasks.md`
- `specs/020-code-review/spec.md`
- `specs/021-runtime-boundary/review.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/apply-manifest-substitution-contract.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-canonicalize-paths.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/025-rule-opt-out/analysis.md`
- `specs/025-rule-opt-out/plan.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/025-rule-opt-out/spec.md`
- `specs/025-rule-opt-out/tasks.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/030-cross-service-references/plan.md`
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/spec.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/040-configurable-specs-dir/analysis.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/043-workflows-sunset/analysis.md`
- `specs/043-workflows-sunset/plan.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/048-govern-acquired-runtime/analysis.md`
- `specs/048-govern-acquired-runtime/plan.md`
- `specs/048-govern-acquired-runtime/review.md`
- `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
- `specs/048-govern-acquired-runtime/scenarios/pin-is-readable-when-acquisition-needs-it.md`
- `specs/048-govern-acquired-runtime/scenarios/release-halves-publish-together.md`
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/049-rename-govern-to-ductus/analysis.md`
- `specs/049-rename-govern-to-ductus/plan.md`
- `specs/049-rename-govern-to-ductus/review.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/049-rename-govern-to-ductus/tasks.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-hand-off-prompt-carries-the-closing-line.md`
- `specs/050-constitution/scenarios/artifacts-are-as-short-as-their-required-content.md`
- `specs/050-constitution/scenarios/reports-end-with-the-remaining-work.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/spec.md`
- `specs/056-bootstrap-archive-boundary-split/plan.md`
- `specs/056-bootstrap-archive-boundary-split/scenarios/the-walker-places-every-archive-half-section.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/analysis.md`
- `specs/057-analyze-artifact-and-record-relocation/plan.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/review.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/plan.md`
- `specs/064-pi-host-support/spec.md`
- `specs/065-configurable-source-repository/plan.md`
- `specs/065-configurable-source-repository/spec.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/070-performance-frontend-rules/analysis.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/spec.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/tasks.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

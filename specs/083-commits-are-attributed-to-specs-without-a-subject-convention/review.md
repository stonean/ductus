---
spec: 083-commits-are-attributed-to-specs-without-a-subject-convention
last-run: 2026-12-02T02:37:20Z
reviewed-against: c826dfd448c05fc31ca2387d6623e8a3e31e674c
diff-base: 7ff611167527e5c49e68e8ae4905cb557f2225ca
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 8
scope: 15
unread:
  - runtime/CHANGELOG.md
  - runtime/src/main.rs
  - runtime/src/primitives/compute_review_scope.rs
  - runtime/src/primitives/write_review.rs
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
  - scripts/mutation/scope-attribution.py
excluded: 36
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest: {}
criteria-judged: 10
criteria-met: 10
criteria-verdicts:
  - label: AC10
    digest: c76d13fcd2bee68c8c2978e3013a620b2870cd0835df03cca9c9e9faa1229619
  - label: AC15
    digest: 4af10be2578c0c270bd2482b17ffbcaf9532adf7e93893802a59f95a2ab1b0fa
  - label: AC11
    digest: 841873f087297f5a45df7e3eff5fd0d4219f1f028142783f974e609458441f52
  - label: AC12
    digest: 6475264f62639cd1747d9443ea5bec4ff6a46a0647938062c12e95a4935a9e27
  - label: AC13
    digest: da9250c8cd43d46b9eca4914d15f05425e4f0b266842440d2f552e3df8215364
  - label: AC16
    digest: a902b8c8c98e430692929eaa7b3df6fa98cd7a57b1b807d8100cdabc8f4a4f4c
  - label: AC14
    digest: 00a2d67a4fee1435d47438e6395345a90488f107329477fca986d241829cc78b
  - label: AC17
    digest: 3651b533af570fa3a364c49280e3153e2343198e3cd0f1d19434d43ca6010c38
  - label: AC18
    digest: db7249ed1da125cbb5fe3f39fce872584945db56c30408b14c30a2ae55705543
  - label: AC19
    digest: 4a2a942fd994d2bbdf65d9950a469847d4fe3e121fdb5724b02c56e72b00ba8d
blocking: false
dispositions:
  fixed: 15
  deferred: 0
  waived: 8
  undispositioned: 0
decisions:
  - key: "other: AC14 says attribution reads no project setting, but the attribution walk is handed `specs_root`, which `compute` and `write-review` read from the project's `[paths] specs-root` config (via `paths::Paths::load`), so the spec-root location is a configured value attribution depends on; no subject form or attribution setting is read. — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`"
    outcome: waived
    reason: The spec root locates the spec directories attribution reads, the resolution constitution §spec-phase gives every primitive for every spec path; attribution reads no setting of its own, and AC14 answers 083's Resolved Question on a declared commit-subject form, which nothing reads.
    decided-at: 2026-11-24T00:52:01Z
    decided-by: rule
  - key: "other: a spec retired or consolidated below `done` without a fold keeps each path its plan gave a commit no spec claimed, read by no review, since `FoldTest::brought` brings only a staging spec's — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`"
    outcome: waived
    reason: 083's Resolved Question on when a commit's plan claim is read keeps such a path the removed spec's as its own directory's commits stay, by 079's Resolved Question on what a review reads after a fold, which leaves a removed spec's commits excluded; the plan's paths follow the same rule.
    decided-at: 2026-12-02T02:37:20Z
    decided-by: rule
  - key: "other: test modules build plan tables inline or with a local helper, `plan_listing` in `check_unreviewed_code.rs` and `plan` in `commit_attribution.rs` among them, rather than through one shared builder — `runtime/src/primitives/check_unreviewed_code.rs`"
    outcome: waived
    reason: Inline plan tables are the test idiom across eight test modules, `derive_routing_candidates.rs`, `prune_review.rs`, `spec_ownership.rs` and `write_review.rs` among them, most holding one fixed row; one builder in `git_fixture` would refactor those specs' tests, not 083's code.
    decided-at: 2026-12-02T02:37:20Z
    decided-by: rule
  - key: "other: checked task 10 does not list the fixture `a_path_a_plan_gave_a_spec_done_since_is_reported_under_it` or the mutants M32 to M35 this review added — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`"
    outcome: waived
    reason: A task lists its own work; the fixes this review made in the run are recorded in its commit and in this record, not as a task's (constitution §tasks-phase).
    decided-at: 2026-12-02T02:37:20Z
    decided-by: rule
  - key: "other: `analysis.md` describes artifacts edited since it was written, and its `analyzed-against` names `7ffb119d`, a commit the history of `main` does not hold — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md`"
    outcome: waived
    reason: "`analysis.md` is `/ductus:analyze`'s record, which this review supersedes as its analyze row reports; the analysis owed before `done` regenerates it whole, `analyzed-against` included."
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
---

# Review — 083-commits-are-attributed-to-specs-without-a-subject-convention

## Summary

Review of 083's reopening for AC18 and AC19 from diff-base 7ff61116 (base-source last-review, no override) against c826dfd4, run in a `git clone --local` of c826dfd4 through the binary built there, since this session's MCP server predates 87418aa8. 083's own commits in the window are 98eee5aa, dd024635, 3a9869f6, 77b305e8, 978cea02, c26ac696, 5554ef0d and 87418aa8, each read with `git show`. Two passes readers each read whole the 83,457-byte list of the 166 rules of `configuration-cross.md`, `quality-cross.md`, `security-backend.md`, `security-cross.md` and `security-frontend.md`, one running the five passes over attribution, the done-spec walk and the fold, the other over the descriptions, the result schema, the Summary line, the changelog, the description pin and 083's artifacts; a third judged every criterion against its code, running its tests and mutants in a second clone. Read whole, 8 of the 15 scope entries: `commit_attribution.rs`, `check_unreviewed_code.rs`, `runtime/tests/mcp.rs`, `commit-counts.py` and 083's four artifacts. Unread, 7, read at every 083 hunk and its enclosing item, the coverage the operator chose (the agent's recommendation, adopted by the operator, 2026-12-02): `runtime/CHANGELOG.md` (its Unreleased section), `runtime/src/main.rs` (`unreviewed_code_blocks`, `HOW_A_COMMIT_IS_CLAIMED`, `unreviewed_code_lines` and their test), `runtime/src/primitives/compute_review_scope.rs` (`run`, `ReviewScope`, `WindowCommits`, `held_elsewhere`, `WindowClaims`, `attribute_window`, `FoldTest` and 083's tests), `runtime/src/primitives/write_review.rs` (`resolve_scope`, `Record`, `report_summary`, `commits_summary` and the tests asserting the commit line), `runtime/src/schema/descriptions.rs` (`CHECK_UNREVIEWED_CODE`, `COMPUTE_REVIEW_SCOPE`, `WRITE_REVIEW`), `runtime/src/schema/primitives.rs` (`ComputeReviewScopeResult`, `UnreviewedUnclaimed`) and `scripts/mutation/scope-attribution.py` (083's mutants). One SHOULD fixed in the run: `QUAL-TEST-001`, as mutant M26 survived because `a_merge_touching_a_spec_directory_gives_no_path_by_a_plan` wrote its plan after the merge, which AC19's own-tree read cannot see; the plan is now committed first and M26 is killed. One broken contract fixed in the run: `check-unreviewed-code`'s done-spec walk gave a spec `done` since no path a plan gave it while below `done`, so such a path was reported nowhere, driven on a fixture on one line of history and after a merge; AC19 was judged not met for it, and is met on the fixed tree, where the walk reads `may_give` and `gives_to`. At `c826dfd4`'s history the check reports nothing new with the fix, and one run takes 3.37 to 3.38 s against 2.90 s. Twenty-three observations: fifteen fixed in the run, eight waived by the rule, among them the stored AC14 decision and three whose stored reasons no longer held, waived afresh. Outside the scope, the run also corrected the done walk's skip filter in 084's `plan.md`, which as another spec's directory is not in this record. The fixes passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, the whole `cargo test --no-fail-fast` (43 binaries, 4,258 tests, none failed) and `run.py --check` on every mutation list; all 32 of `commit-counts.py`'s mutants, the new M32 to M35 among them, all 51 of `unreviewed-code-084.py`'s, and 18 in `scope-attribution.py` and `project-record-084.py` are killed, and the description pin fails with each of its three new clauses removed.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 25 commits in the window left a path to no spec.

10 of 10 acceptance criteria judged met.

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

- AC10 — met: `framework/reference/implement.md` §Walk through tasks step 8 commits the task's code and its `tasks.md` tick in one commit, `--auto` or not, and `framework/commands/implement.md` (`--auto` bullet and step 7) points at it; read, no runtime test applies.
- AC15 — met: `framework/reference/implement.md` step 8: without `--auto` it shows staged paths and a proposed subject the operator may replace, stages only the task's paths and `tasks.md`, never pushes, a declined commit commits nothing and goes to step 9, a hook refusal halts before the next task; `framework/commands/implement.md` repeats commit-not-push under `--auto`.
- AC11 — met: `compute_review_scope::tests::a_ticked_commit_is_its_specs_whatever_its_subject` commits `123 - 022: x` with code and a tick and asserts `src/lib.rs` and `specs/022-a/tasks.md` in 022's scope and out of 034's (the second added in this run), by `Attributor::claims` and `SpecShare::split`; passed, M9 killed.
- AC12 — met: `compute_review_scope::tests::an_unticked_commit_under_the_same_subject_leaves_every_window` commits the same code under `123 - 022: x` with no tick and no plan, and `src/lib.rs` leaves both 022's and 034's scope into `excluded`; `scope-attribution.py` M351 kills it (5 tests).
- AC13 — met: `compute_review_scope::tests::the_window_counts_its_commits_and_those_no_spec_claimed`, `a_window_whose_commits_are_all_claimed_reports_zero_unclaimed`, `a_clean_merge_is_examined_and_never_unclaimed`, `a_spec_with_no_window_reports_neither_commit_count` prove 4/1, 2/0, merge 4/0 and absent counts and `excluded` holds the path; `COMPUTE_REVIEW_SCOPE` in `runtime/src/schema/descriptions.rs` states both counts; `commit-counts.py` M1 to M7 and M16 killed.
- AC16 — met: `write_review::tests::the_summary_counts_the_windows_unclaimed_commits` asserts `1 of 4 commits in the window left a path to no spec.`, the no-window sentence with no `commits in the window` text, and no `commits` in the frontmatter, via `commits_summary` in `runtime/src/primitives/write_review.rs`; M11 to M15 killed.
- AC14 — met: `runtime/src/primitives/commit_attribution.rs` reads no config, env or setting (only the `specs_root` its caller passes, the stored decision), and a grep of `framework/` finds no command asking for a subject form, only `framework/reference/implement.md` step 8 saying none is prescribed; no test pins either half.
- AC17 — met: `commit_attribution::tests::a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec`, `compute_review_scope::tests::a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects` and `check_unreviewed_code::tests::a_path_an_open_specs_plan_alone_lists_is_not_unclaimed` prove each direction under `PROJ-42 fix foo for spec 101`, `descriptions_state_every_way_a_commit_is_claimed` and `the_unreviewed_code_report_names_each_subject_and_path` the wording; `commit-counts.py` M17 to M35 killed, M26 once this run committed its test's plan before the merge.
- AC18 — met: `FoldTest::brought` in `runtime/src/primitives/compute_review_scope.rs` brings from each commit of the history the paths its own tree's plans gave a staging spec alone; `a_fold_below_done_brings_the_paths_its_staging_plan_gave` (a project review between, a path changed before the staging spec existed not brought), `a_fold_from_done_brings_no_path_its_staging_plan_gave` and `check_unreviewed_code::tests::a_path_a_staging_plan_gave_is_reported_under_the_upstream_a_fold_below_done_reached` pass; M365, M370, M371, M161 to M170 and M201 killed.
- AC19 — met: `Attributor::open_plans_at` in `runtime/src/primitives/commit_attribution.rs` reads each commit's own tree, and `DoneSubject::code` in `runtime/src/primitives/check_unreviewed_code.rs` now reads `may_give` and `gives_to` (fixed in this run), so a path a plan gave a spec below `done` stays its once it is `done`; `a_later_plan_edit_moves_no_path_of_an_earlier_commit` and `a_path_a_plan_gave_a_spec_done_since_is_reported_under_it`, linear and merged, pass; M31, M32 and M33 killed.

## Observations

- bug: the `done` spec walk of `check-unreviewed-code` (`DoneSubject::code`) skipped a commit no spec claims by its subject or a directory, though AC19 gives such a commit's path to the spec whose plan alone listed it while below `done` in that commit's own tree, so a path a spec `done` since was given, in its scope by `compute-review-scope`, was reported under neither that spec nor the project, on one line of history or after a merge of a branch that set the spec `done` — `runtime/src/primitives/check_unreviewed_code.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention: the doc comment of `SpecShare` said a commit no spec claims gives a `done` spec no path, which since AC19 holds only of a spec `done` in that commit's own tree — `runtime/src/primitives/commit_attribution.rs` — **fixed** (decided by the rule)
- convention: the module doc of `check_unreviewed_code.rs` and the doc of `unclaimed_code` said every plan is read from the checked commit's tree, though a plan's claim on a path is read from the walked commit's own tree — `runtime/src/primitives/check_unreviewed_code.rs` — **fixed** (decided by the rule)
- other: no test or mutant proved that a spec whose number two directories carry is given a path both its plans list, the guard in `Attributor::planned` — `runtime/src/primitives/commit_attribution.rs` — **fixed** (decided by the rule)
- other: no test or mutant proved that a `plan.md` or `spec.md` a commit's tree holds as no UTF-8 text names no path and halts nothing, the rule `Attributor::open_plan` reads since AC19 — `runtime/src/primitives/commit_attribution.rs` — **fixed** (decided by the rule)
- other: a spec retired or consolidated below `done` without a fold keeps each path its plan gave a commit no spec claimed, read by no review, since `FoldTest::brought` brings only a staging spec's — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md` — **waived**: 083's Resolved Question on when a commit's plan claim is read keeps such a path the removed spec's as its own directory's commits stay, by 079's Resolved Question on what a review reads after a fold, which leaves a removed spec's commits excluded; the plan's paths follow the same rule. (decided by the rule)
- convention: the doc comment of `code_a_staging_spec_folded_below_done_brought_is_reported_under_its_upstream` opened with 084's `AC19:` unqualified, in a file that also cites 083's AC19 — `runtime/src/primitives/check_unreviewed_code.rs` — **fixed** (decided by the rule)
- convention: the docstring of `scripts/mutation/commit-counts.py` named AC17 alone, though its M31 anchors AC19 — `scripts/mutation/commit-counts.py` — **fixed** (decided by the rule)
- other: test modules build plan tables inline or with a local helper, `plan_listing` in `check_unreviewed_code.rs` and `plan` in `commit_attribution.rs` among them, rather than through one shared builder — `runtime/src/primitives/check_unreviewed_code.rs` — **waived**: Inline plan tables are the test idiom across eight test modules, `derive_routing_candidates.rs`, `prune_review.rs`, `spec_ownership.rs` and `write_review.rs` among them, most holding one fixed row; one builder in `git_fixture` would refactor those specs' tests, not 083's code. (decided by the rule)
- convention: the `listed` parameter of `plan_edit_after_a_review` was `true` at both of its callers, so its `false` branch was dead — `runtime/src/primitives/check_unreviewed_code.rs` — **fixed** (decided by the rule)
- convention: checked task 10 named M369 among 083's mutants in `scripts/mutation/scope-attribution.py`, which is 084's; 083's are M365, M370 and M371 — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md` — **fixed** (decided by the rule)
- convention: checked task 9 still stated a last-held commit kept per folded spec and that a path changed before the staging spec existed is brought, both superseded by AC19 and by AC18's text — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md` — **fixed** (decided by the rule)
- other: `a_ticked_commit_is_its_specs_whatever_its_subject` asserted only `src/lib.rs`, though AC11 says every path the commit changed is 022's and no other open spec's — `runtime/src/primitives/compute_review_scope.rs` — **fixed** (decided by the rule)
- other: the pin `descriptions_state_every_way_a_commit_is_claimed` asserted AC17's and AC19's clauses but not AC18's, so either description could drop the fold's clause with every test passing — `runtime/tests/mcp.rs` — **fixed** (decided by the rule)
- convention: `COMPUTE_REVIEW_SCOPE` said a `done` spec's plan gives no path and a `done` spec is given none, unqualified beside AC19, though it holds only of a spec `done` in the commit's own tree — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention: the Behavior bullet on a plan's claim said a `done` spec's plan gives no such path, unqualified, though it holds only of a spec `done` when the commit was made — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md` — **fixed** (decided by the rule)
- other: checked task 10 does not list the fixture `a_path_a_plan_gave_a_spec_done_since_is_reported_under_it` or the mutants M32 to M35 this review added — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md` — **waived**: A task lists its own work; the fixes this review made in the run are recorded in its commit and in this record, not as a task's (constitution §tasks-phase). (decided by the rule)
- convention: `WRITE_REVIEW` said the Summary's commit counts come from `compute-review-scope`, though a project record's come from its own window's walk (`resolve_project_scope`) — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- other: `analysis.md` describes artifacts edited since it was written, and its `analyzed-against` names `7ffb119d`, a commit the history of `main` does not hold — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md` — **waived**: `analysis.md` is `/ductus:analyze`'s record, which this review supersedes as its analyze row reports; the analysis owed before `done` regenerates it whole, `analyzed-against` included. (decided by the rule)
- other: AC14 says attribution reads no project setting, yet `Attributor::new` and `Attributor::at_tree` take the spec root their callers read from `[paths] specs-root`; no subject form or attribution setting is read — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md` — **waived**: The spec root locates the spec directories attribution reads, the resolution constitution §spec-phase gives every primitive for every spec path; attribution reads no setting of its own, and AC14 answers 083's Resolved Question on a declared commit-subject form, which nothing reads. (decided by the rule)
- perf: `Attributor::claims` computes `planned` for callers that read only `paths` or `is_claimed_by`: `moved_scope`, `diff_cross_spec` and the `belongs_to` branch of `FoldTest::brought` — `runtime/src/primitives/commit_attribution.rs` — **waived**: `open_plans_at` keeps each spec root's listing by its tree id and each spec directory's plan by the directory's tree id, so each version is read once per attributor and a commit no spec directory changed reuses its parent's reading, the bounded cost the plan's Cost states; an entry point for callers that ignore `planned` would split the one attribution answer `commit_attribution.rs` gives (spec 079, AC6). (decided by the rule)
- other: `Attributor::open_plans_at` reads each spec's status and plan from a commit's tree, as `held_elsewhere` in `compute_review_scope.rs` reads them from the working tree, with another set of specs and another error policy — `runtime/src/primitives/commit_attribution.rs` — **waived**: The two loops read different sources for different requirements: attribution reads each commit's own tree (083's AC19), where a blob that is absent or not UTF-8 names no path and only a git error halts, while `held_elsewhere` reads uncommitted work on disk (084's AC23) and keeps specs at `planned` or `in-progress`, not every spec below `done`, so one loop would take a source, a set and an error policy as parameters. (decided by the rule)
- perf: `check_at` attributes the `done` spec walk's commits through its own attributor and memo, and the project walk's `unclaimed_code` attributes the commits of its window again through another, reading each version of a spec's plan once in each — `runtime/src/primitives/check_unreviewed_code.rs` — **waived**: Each attributor reads a version of a spec directory once and the memo diffs a commit once per walk, the cost the plan's Cost measures (3.37 to 3.38 s a run at `c826dfd4`'s history against 2.90 s before the `done` spec walk read planned paths); the project walk is `project_scope_at`, which `write-review`'s project scope also reaches alone through `project_scope`, so sharing the `done` spec walk's attributor would tie that scope to a walk it does not run. (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/audit.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/reference/audit.md`
- `runtime/src/mcp/server.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_stuck.rs`
- `specs/014-reclarify-backedge/analysis.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/uncommitted-paths-in-another-specs-directory.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`

## Unexamined governance

*None.*

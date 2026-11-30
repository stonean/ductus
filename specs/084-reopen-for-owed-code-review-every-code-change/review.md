---
spec: 084-reopen-for-owed-code-review-every-code-change
last-run: 2026-11-30T02:05:28Z
reviewed-against: e04edd5097b4863897ec932d22864c82b3a87c91
diff-base: 096265ef9c6f012e27db7f4a7bc782f5dcb1bea4
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 5
scope: 123
unread:
  - .claude/commands/ductus/amend.md
  - .claude/commands/ductus/analyze.md
  - .claude/commands/ductus/configure.md
  - .claude/commands/ductus/consolidate.md
  - .claude/commands/ductus/fold.md
  - .claude/commands/ductus/groom.md
  - .claude/commands/ductus/help.md
  - .claude/commands/ductus/prune.md
  - .claude/commands/ductus/review.md
  - .claude/commands/ductus/status.md
  - .ductus/reference/analyze.md
  - .ductus/reference/audit.md
  - .ductus/reference/fold.md
  - .ductus/reference/groom.md
  - .ductus/reference/implement.md
  - .ductus/reference/prune.md
  - .ductus/reference/review.md
  - .pi/prompts/ductus-amend.md
  - .pi/prompts/ductus-analyze.md
  - .pi/prompts/ductus-consolidate.md
  - .pi/prompts/ductus-fold.md
  - .pi/prompts/ductus-groom.md
  - .pi/prompts/ductus-help.md
  - .pi/prompts/ductus-prune.md
  - .pi/prompts/ductus-review.md
  - .pi/prompts/ductus-status.md
  - 011-*
  - 013-*
  - 014-*
  - 016-*
  - 020-*
  - 022-*
  - 023-*
  - 026-*
  - 030-*
  - 035-*
  - 041-*
  - 046-*
  - 047-*
  - 049-*
  - 050-*
  - 051-*
  - 054-*
  - 057-*
  - 063-*
  - 066-*
  - 067-*
  - 073-*
  - 079-*
  - 080-*
  - 081-*
  - 083-*
  - AGENTS.md
  - framework/bootstrap/ductus-procedure.md
  - framework/bootstrap/ductus.md
  - framework/bootstrap/govern.md
  - framework/constitution.md
  - framework/reference/analyze.md
  - framework/reference/review.md
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/mod.rs
  - runtime/src/main.rs
  - runtime/src/mcp/server.rs
  - runtime/src/primitives/analyze_subjects.rs
  - runtime/src/primitives/append_question.rs
  - runtime/src/primitives/brief_re_read.rs
  - runtime/src/primitives/check_artifact_size.rs
  - runtime/src/primitives/check_artifacts.rs
  - runtime/src/primitives/check_review_gate.rs
  - runtime/src/primitives/check_stuck.rs
  - runtime/src/primitives/commit_attribution.rs
  - runtime/src/primitives/compute_review_scope.rs
  - runtime/src/primitives/dashboard.rs
  - runtime/src/primitives/decisions.rs
  - runtime/src/primitives/derive_references.rs
  - runtime/src/primitives/fix_rounds.rs
  - runtime/src/primitives/measure_reopenings.rs
  - runtime/src/primitives/merge_permissions.rs
  - runtime/src/primitives/mod.rs
  - runtime/src/primitives/pipeline_view.rs
  - runtime/src/primitives/process_decisions.rs
  - runtime/src/primitives/process_waivers.rs
  - runtime/src/primitives/prune_plan.rs
  - runtime/src/primitives/relocate_audit_records.rs
  - runtime/src/primitives/resolve_constitutions.rs
  - runtime/src/primitives/write_analysis.rs
  - runtime/src/primitives/write_review.rs
  - runtime/src/primitives/write_review/
  - runtime/src/primitives/write_review/departure_waivers.rs
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
  - runtime/tests/
  - runtime/tests/golden/review-basic.jsonl
  - runtime/tests/mcp.rs
  - runtime/tests/walker.rs
  - scripts/audit/README.md
  - scripts/mutation/scope-attribution.py
  - scripts/tests/test-audit-path-containment.sh
  - specs/000-slash-commands/scenarios/a-done-stop-says-the-request-is-not-built.md
  - specs/008-*
  - specs/018-*
  - specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md
  - specs/026-framework-self-audit/spec.md
  - specs/039-reliability-backend-rules/plan.md
  - specs/048-govern-acquired-runtime/spec.md
  - specs/054-remove-supersession/spec.md
  - specs/059-project-in-a-repository-subdirectory/plan.md
  - specs/060-exec-analyze-assesses-each-loaded-rule/plan.md
  - specs/061-updates-track-the-latest-release-tag/spec.md
  - specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md
  - specs/079-review-and-analysis-work-converges/spec.md
  - specs/081-reviews-and-checks-follow-what-changed/plan.md
  - specs/082-rule-assessments-converge-across-runs/plan.md
  - specs/082-rule-assessments-converge-across-runs/spec.md
  - specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md
  - specs/084-reopen-for-owed-code-review-every-code-change/analysis.md
  - specs/084-reopen-for-owed-code-review-every-code-change/plan.md
  - specs/084-reopen-for-owed-code-review-every-code-change/spec.md
excluded: 496
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 33baf4c643bd116e563c46d2caecad4965c259bd2d1f40c752a6f93d1a9669e5
  scenarios/review-owed-on-a-done-spec.md: 6b337ca146ecc499306629720e7c47481fa8caeb70696693ba6b01bb7de09790
criteria-judged: 23
criteria-met: 23
criteria-verdicts:
  - label: AC1
    digest: fd86aed91f61a8973a1d90ca6b7bb59c80306766b9138a4c59567b4315188f6d
  - label: AC2
    digest: ce1d0dc7699fad02962337e2cad8c3810de4663de5629e9c87128175abfcbc6e
  - label: AC3
    digest: 6d91a28115a4f57c664da545ebf96aa1dabe18df2ab54766be296b866963e416
  - label: AC4
    digest: 493e30d6130a2ae56e2f3720a53938699a91126e42e1cd80e239586a1904ae71
  - label: AC5
    digest: 3f4de126fcb8a464b14a22f808fac97e734f53051d1899a78fcc2eeab9d073df
  - label: AC6
    digest: 0419595a1023f3aede7091ba720dbc6ed0fbe68d4567a2cc667a1cff88d021f0
  - label: AC14
    digest: 28ae177c20239ba55d9439b876dde890878f46daa8e391382c47ecb09ee02844
  - label: AC7
    digest: df4eeb41d531f3639d9f74f2a4512a96fb6f810889194bb2a608f87c4af23f1a
  - label: AC8
    digest: c3406bf611c2b0f8b211e4f8aab1d135dfaaa0d4da812fa9450419cf5fa941e3
  - label: AC9
    digest: 25c2f246b0a2b085325604e503bd98e47a891d9b21c4f2f83475bbcb58b07ee7
  - label: AC15
    digest: a169366f6b370723c9ff32b8528a6eb5ca01a8b7f2df55ad5c247814795af263
  - label: AC16
    digest: 58e168bb7fe676632485e452e0c864c484ee4d0b229553fdeb1da987f280088c
  - label: AC17
    digest: b90acd4eb438e69c36928c1665500662487ac1536d7bca471a35ebbc48cbd17c
  - label: AC10
    digest: 93627e8165c0b53a73a02f01069e906d2fba836ea967097f240763fae92b4cc3
  - label: AC11
    digest: 76b6363841e5e61932dfb382a17bb17ae55441df47f8f300e66cca9802af77e2
  - label: AC12
    digest: 9c56c7e4e48a813945b024e93d28866fd6d85071a0432298b2625e63de40aa78
  - label: AC18
    digest: 887304e4b683c27660ba10f294a993a55423bd3b3d0573b52c8a10eae5b868c1
  - label: AC13
    digest: 82f1266d5a2a966b7b5c620217d2ea40859ea4a979e091c0ee616c15604e4cac
  - label: AC19
    digest: 84234bace105c99e23fd17fe6ac0584574a7b28b5428cf47f45c9a0581f865f9
  - label: AC20
    digest: 619624285f8a9177cf91d551ae8afecd8e10a044e9f4f79b00c4da800537faa5
  - label: AC21
    digest: 35991e80a7a7f4d32d14d7ccb1ab71b3cf101214e576e1851577cb0a3a87f2c1
  - label: AC22
    digest: 688f59da56f8130ee6d9cc3081adb90fd89106776747278adcf6ceecff744dac
  - label: AC23
    digest: 7100afe55833fd28679814fac2cd68884253a7acae98a571946c47245dc58c04
blocking: false
dispositions:
  fixed: 1
  deferred: 0
  waived: 7
  undispositioned: 0
decisions:
  - key: "convention: `framework/commands/fold.md` step 10 resets an upstream spec already `in-progress` that the fold did not reopen — `framework/commands/fold.md`"
    outcome: waived
    reason: AC19 governs a `done` upstream spec; resetting an `in-progress` one's review on a fold is the behavior the plan keeps from before 084
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: a groom spec edit adding an open question to a `done` spec leaves it `done` — `framework/commands/groom.md`"
    outcome: waived
    reason: "not 084's change: §spec-lifecycle's edge to `draft` is `/amend`'s, and `/ductus:analyze` reports a `done` spec's open question"
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "bug: a `done` spec with no review recorded loses the code committed while `done` from its window once reopened — `runtime/src/primitives/compute_review_scope.rs`"
    outcome: waived
    reason: "`framework/reference/review.md` §Window and coverage names this case and its override, and `check-unreviewed-code` reports that code, holding its push, while the spec is `done`"
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "convention: AC23's text omits that an uncommitted path stays when a commit of the spec's own changed it — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`"
    outcome: waived
    reason: AC23 states a necessary condition the code meets, and `COMPUTE_REVIEW_SCOPE` states the own-commit clause; rewording a criterion is not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `project`, the project record's `spec`, is not refused as a feature directory name — `runtime/src/primitives/review_subject.rs`"
    outcome: waived
    reason: §numbering gives every feature directory a number, and `ReviewSubject::resolve` accepting an unnumbered one predates 084; refusing it changes how such directories resolve, not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `check_unreviewed_code::unreviewed_push` repeats `fix_rounds::re_reads_off`'s config-read steps — `runtime/src/primitives/check_unreviewed_code.rs`"
    outcome: waived
    reason: a shared reader would refactor 078's `re_reads_off`, outside 084's change, and is not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `framework/bootstrap/hooks/ductus-pre-push` copies `ductus-pre-commit`'s `probe` and `installed_version` — `framework/bootstrap/hooks/ductus-pre-push`"
    outcome: waived
    reason: sharing them needs a third shipped file and its manifest row, not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: no test covers the adopter CI template's step on a subject it cannot examine — `scripts/tests/test-done-spec-owed-work.sh`"
    outcome: waived
    reason: a shallow-clone fixture is new authoring, not a mechanical fix; the step's `sed` was checked against a real shallow report
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: the shipped pre-push hook's too-old-runtime halt, version echo and watchdog have no fixture — `scripts/audit/adopter-shell-behavior.sh`"
    outcome: waived
    reason: new fixtures are authoring, not a mechanical fix; AC8's cases each have one
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: no unit test pins that `measure-reopenings` reads a reopening's start and closing commits for owed work — `runtime/src/primitives/measure_reopenings.rs`"
    outcome: waived
    reason: new fixtures are authoring, not a mechanical fix; the code reads both commits and AC16's fixtures prove both directions
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: the status count's test holds one not-examined subject, so joining several is unproved — `runtime/src/primitives/check_unreviewed_code.rs`"
    outcome: waived
    reason: a new fixture is authoring, not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "perf: `dashboard` walks history twice, once for reopenings and once for unreviewed code — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: AC9 requires the count on every `/ductus:status` run; measured at 3.8 s, an upper bound, over 5,115 commits
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `COMPUTE_REVIEW_SCOPE`'s summary in `ductus -h` is cut inside its opening parenthetical — `runtime/src/schema/descriptions.rs`"
    outcome: waived
    reason: the cut predates 084, and restructuring a 6,300-byte opening sentence is not a mechanical fix
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `framework/reference/analyze.md`'s suggested fix for a dead criterion path unticks or corrects with no owner question — `framework/reference/analyze.md`"
    outcome: waived
    reason: analyze's rule fixes only mechanical observations, so it unticks no criterion itself, and a renamed path's correction is §drift-prevention's mechanical sweep, allowed on a ticked criterion
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `dashboard`'s `unreviewed-code.reason` stays inline whole, so on a shallow checkout with a small `[artifacts] read-size-bytes` the payload passes the bound — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: "`DASHBOARD` moves the lists it names past the bound and promises no total size, and 084's `data-model.md` specifies `reason` naming each subject; the view, which promises a bound, now cuts the row"
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
  - key: "other: `framework/templates/ci/adopter-generators.yml` pins `DUCTUS_VERSION: 0.64.0`, whose runtime serves neither new primitive — `framework/templates/ci/adopter-generators.yml`"
    outcome: waived
    reason: "release-gated: the release commit moves the pin with the version, and the test header says so"
    decided-at: 2026-11-25T22:55:14Z
    decided-by: rule
---

# Review — 084-reopen-for-owed-code-review-every-code-change

## Summary

Review of 084 after its reopen for task 34 (`owed-at`), over the window `096265ef..e04edd50` (`base-source: last-review`), run from a clean worktree of `e04edd50`. Reading depth was the operator's call (the agent's recommendation, adopted by the operator, 2026-11-29): the window's own change was read in depth, and the 104 entries carried from the last review's `unread` stay unread for the reasons its Summary gave: generated copies, plan patterns naming other specs' directories, and files read at their hunks. One passes part ran all five passes, reading the five loaded rule files whole (231,962 bytes), over `e04edd50`'s diff and 084's artifact changes since `096265ef`, and again over this run's fix diff. Two criteria parts judged all 23 criteria against the code, running the tests that prove them.

`examined` is 5 of 123 scope entries. The passes read `scripts/mutation/owed-at-084.py`, the scenario `review-owed-on-a-done-spec`, `data-model.md`, `tasks.md` and `specs/inbox.md` whole. They read `runtime/src/primitives/compute_review_scope.rs`, `runtime/src/schema/primitives.rs`, `runtime/src/schema/descriptions.rs`, `runtime/CHANGELOG.md`, `runtime/tests/mcp.rs` and the `review-basic` golden at `e04edd50`'s hunks and the symbols around them, `spec.md` and `plan.md` at their diff since `096265ef`, and `analysis.md` not at all, as the record the next analysis rewrites. The nine files this run's AC11 fixes changed joined the scope as uncommitted work and were read at their corrected sections.

No MUST or SHOULD violation was found. One observation was fixed in the run by the rule: `is_done`'s doc comment said a `spec.md` that cannot be read had already failed the call, which holds only for an I/O or encoding failure. Seven stored decisions on in-scope files were checked at their sites, still stand, and dispose of their observations as stored. One stored decision on `specs/077-security-cross-rules/plan.md`, a file 084 does not own, is dropped (spec 086).

Two criteria were judged not met, fixed in the run and judged met again. AC13's list of what a release ships omitted `install.sh`, `framework/migrations/` and `framework/migrations.toml`, through which 084's installer seed and seed migration ship; its text is corrected (the operator's decision, 2026-11-29). AC11 found ten sites in nine `done` specs' artifacts still stating the pre-084 reopen rule as current: the 039, 059, 060 and 076 plans, the 054, 061, 079 and 082 specs, and a 000 scenario. Each is corrected by tense or by the owed-work rule (the agent's recommendation, adopted by the operator, 2026-11-29), and none leaves its spec owing work (`check-owed-work --all`: 82 `done` specs examined, none owing). The AC11 sweep read 185 of 263 candidate sentences in their sections. The other 78 are `runtime/CHANGELOG.md` release notes and path lists in review and analysis records, which stay as written, and 136 sentences with no `done`, `in-progress` or `spec` word beside a reopen word were not read.

Out of scope and recorded nowhere: `runtime/src/primitives/mechanical_sweep.rs`'s module doc counts three callers of the sweep rule where AC12 and `runtime/tests/mechanical_sweep_parity.rs` name two readers. Both are true, and AC12 is met.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

15 of 195 commits in the window no spec claimed.

23 of 23 acceptance criteria judged met.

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

- AC1 — met: framework/constitution.md §spec-lifecycle 'Backward via owed code' bullet states the exact owed-work rule, keeps 'Backward via new questions' to draft, names /review's untick/deferral reopen as its one status write; no correction/mechanical classes remain; no test (prose criterion), read whole.
- AC2 — met: framework/commands/{amend,groom,fold,prune}.md each call check-owed-work before set-status; runtime/src/primitives/check_owed_work.rs run via owed_work::owed_work; proven both directions by check_owed_work::tests::only_an_added_criterion_or_an_appended_task_makes_a_done_spec_owe_work (ok when run).
- AC3 — met: framework/commands/amend.md criterion route step 3 and framework/commands/review.md step 7.3 (+ reference/review.md §Criteria step) ask which side is correct, decide-and-say-so only under explicit instruction; code-correct keeps tick and 'done'; prose procedure, read whole, no runnable test.
- AC4 — met: runtime/src/primitives/check_unreviewed_code.rs check_at/DoneSubject::code (in-progress share dropped via in_hand; Checked::state separates found/none/not-examined); proven by tests a_done_specs_code_and_unclaimed_code_are_reported_and_an_open_specs_is_not, a_shallow_clone_cut_at_the_seed_places_no_window (all ok when run).
- AC5 — met: framework/commands/review.md step 1 (runs on done, only halts on unchecked box), step 7.3 (owner first, correct-and-record-met vs untick then check-owed-work + set-status), step 10 (no gating finding undisposed on a done spec); prose procedure, no runnable test.
- AC6 — met: SpecShare::split (commit_attribution.rs) sends an unclaimed commit's paths to others so compute_review_scope::attribute_window/split_changes excludes them; project record via review_subject.rs ReviewSubject::Project + write_review.rs refuse_what_only_a_spec_has (no criteria/scenario); tests a_code_commit_naming_no_spec_leaves_an_open_specs_scope, an_unclaimed_commit_leaves_every_window, write_review::project_record::a_project_review_records_the_unclaimed_commit_in_the_spec_roots_record (ok when run).
- AC14 — met: runtime/src/primitives/fix_rounds.rs round_paths filters ReviewSubject::of(subject.feature).record_rel; test tests/fix_rounds.rs a_project_reviews_rounds_leave_out_its_record_and_what_a_spec_claims (ok when run).
- AC7 — met: compute_review_scope.rs base_at (Finished -> commit, or transition_parent only when that commit leaves done) and unreviewed_base (ReachedDone); tests a_reopen_keeps_the_code_committed_while_done_in_the_window, a_done_specs_window_starts_where_its_last_review_ended, an_unreviewed_done_spec_starts_at_the_commit_that_set_it_done, check_unreviewed_code::an_unreviewed_done_spec_reports_its_code_after_the_commit_that_set_it_done (ok when run).
- AC8 — met: framework/bootstrap/hooks/ductus-pre-push (+ pre-push stub, installed per ductus-procedure.md/ductus.md manifest); proved by scripts/audit/adopter-shell-behavior.sh check_pre_push (block, absent=block, warn, invalid value, unparsed config, deleted ref, shallow clone block+warn, no runtime) which ran exit 0 with no findings, and cargo test --test check_unreviewed_code_cli 8 passed.
- AC9 — met: framework/templates/ci/adopter-generators.yml 'No code is left unreviewed' step with fetch-depth: 0, key read by runtime, ::warning:: per path under warn; scripts/tests/test-done-spec-owed-work.sh cases D,G,H,I passed; /status count: runtime/src/primitives/pipeline_view.rs 'Unreviewed code:' row + dashboard.rs tests (render-status --help states it).
- AC15 — met: framework/templates/ci/adopter-generators.yml 'Done specs owe no work' step (check-owed-work --all, names each box/criterion) and scripts/audit/done-spec-criteria.sh (check-owed-work based, reports unchecked box); scripts/tests/test-done-spec-owed-work.sh A-F all PASS, exit 0.
- AC16 — met: runtime/src/primitives/measure_reopenings.rs OpenPass.held_owed via History::owes_work at each commit, never_owed_count counts !held_owed_work and Some(false), without_a_start gives None (neither way); tests never_owed_counts_each_closed_reopening_that_held_no_work, a_box_open_at_a_middle_commit_is_owed_work_though_ticked_by_the_end, a_criterion_unticked_at_a_middle_commit_is_owed_work_though_ticked_by_the_end, tests/measure_reopenings.rs every_kind_of_reopening_is_reported_and_status_shows_the_counts (ok when run).
- AC17 — met: check_unreviewed_code.rs compute(): args.at runs check_at at a ref and args.since walks first-parent commits (simplify_first_parent) counting reporting/not_examined; test since_counts_the_first_parent_commits_reporting_code (ok when run).
- AC10 — met: framework/constitution.md §bug-handling decision-tree route 4: 'adding a scenario only when the requirement needs more precision; a fix to code an existing criterion describes is reviewed without one'; read, no stale copy elsewhere (grep).
- AC11 — met: All ten corrected sites (12 edits in 9 files, read on disk and in fix-diff.patch) now date the old rule ('under the rule then', 'would have', 'was') or point at owed work; none states it as current; the earlier limits (136 triage-dropped sentences, path-list lines, paragraph-not-whole-file reads) still apply.
- AC12 — met: no classify_spec_edit.rs and no registration (grep of runtime/src, tests, framework/runtime-tools.txt; release binary: 'unrecognized subcommand'); merge_permissions.rs RETIRED_ALLOW holds mcp__ductus__classify-spec-edit (test the_retired_set_is_configure_claudes_step_4 ok); mechanical_sweep.rs module doc names analysis freshness and review digest (plus a third respells reader, see out-of-scope observation).
- AC18 — met: runtime/src/primitives/check_artifact_size.rs DONE_RULE appended once to a done spec's warning ('reopens this done spec only if it leaves an unchecked box ... or an unticked criterion'), no per-fix reopen text; test a_done_specs_warning_states_the_owed_work_rule_once (ok when run).
- AC13 — met: Every non-spec/non-repo-tooling path 084's 65 commits touch lies in the new list: runtime, install.sh (release asset, runtime-release.yml stages it), framework/{commands,reference,constitution.md,bootstrap,templates,migrations,migrations.toml}; framework/runtime-tools.txt (not listed) only feeds scripts/gen-configure-mcp.sh into framework/bootstrap/configure, which is listed.
- AC19 — met: framework/commands/fold.md steps 9, 10, 14 and framework/reference/fold.md §Reopening a done upstream spec (check-owed-work gates set-status; invalidate-review only when in-progress); check reports staging code under upstream: cargo test --lib check_unreviewed_code 28 passed incl. code_a_staging_spec_folded_below_done_brought_is_reported_under_its_upstream.
- AC20 — met: framework/migrations/project-review-record.md step 2 runs check-unreviewed-code once, reports each done spec with path count + [review] unreviewed-push with both values, 'Write no configuration'; registered in framework/migrations.toml; done-specs path counts proved by check_unreviewed_code.rs tests (28 pass); my scratch-adopter end-to-end run was denied by the permission classifier, so config-unchanged rests on the procedure text and write-review --seed's description ('writes the project record's seed and nothing else').
- AC21 — met: framework/reference/analyze.md §Scenario open questions ('--fix reverts nothing'), framework/commands/analyze.md step 22; gate: check_review_gate.rs scenario-question blocks; deferrals use check-owed-work in analyze.md step 19, review.md step 10, reference/implement.md disposition task; cargo test --lib scenario_question tests 11 passed.
- AC22 — met: runtime/src/primitives/check_artifacts.rs check_task_consistency reports a repeated TaskNumber as blocking and checks no order; tests a_repeated_task_number_yields_blocking_finding and task_numbers_out_of_order_yield_no_finding (ok when run).
- AC23 — met: compute_review_scope.rs held_elsewhere (other spec planned/in-progress read from disk, plan.names by name or pattern, own plan and window.own keep the path) feeding split_changes into excluded; tests an_uncommitted_path_another_open_plan_holds_leaves_the_scope_and_owes_no_review, an_uncommitted_path_no_other_open_plan_holds_alone_joins_and_owes_a_review, a_planned_specs_plan_holds_an_uncommitted_path_too (ok when run).

## Observations

- other: `is_done`'s doc comment said a `spec.md` that cannot be read had already failed the call, which holds only for an I/O or non-UTF-8 failure; an absent `spec.md`, or one whose status does not parse, reads `before-done` — `runtime/src/primitives/compute_review_scope.rs` — **fixed** (decided by the rule)
- bug: a `done` spec with no review recorded loses the code committed while `done` from its window once reopened — `runtime/src/primitives/compute_review_scope.rs` — **waived**: `framework/reference/review.md` §Window and coverage names this case and its override, and `check-unreviewed-code` reports that code, holding its push, while the spec is `done` (decided by the rule)
- convention: AC23's text omits that an uncommitted path stays when a commit of the spec's own changed it — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: AC23 states a necessary condition the code meets, and `COMPUTE_REVIEW_SCOPE` states the own-commit clause; rewording a criterion is not a mechanical fix (decided by the rule)
- other: no unit test pins that `measure-reopenings` reads a reopening's start and closing commits for owed work — `runtime/src/primitives/measure_reopenings.rs` — **waived**: new fixtures are authoring, not a mechanical fix; the code reads both commits and AC16's fixtures prove both directions (decided by the rule)
- perf: `dashboard` walks history twice, once for reopenings and once for unreviewed code — `runtime/src/primitives/dashboard.rs` — **waived**: AC9 requires the count on every `/ductus:status` run; measured at 3.8 s, an upper bound, over 5,115 commits (decided by the rule)
- other: `COMPUTE_REVIEW_SCOPE`'s summary in `ductus -h` is cut inside its opening parenthetical — `runtime/src/schema/descriptions.rs` — **waived**: the cut predates 084, and restructuring a 6,300-byte opening sentence is not a mechanical fix (decided by the rule)
- other: `framework/reference/analyze.md`'s suggested fix for a dead criterion path unticks or corrects with no owner question — `framework/reference/analyze.md` — **waived**: analyze's rule fixes only mechanical observations, so it unticks no criterion itself, and a renamed path's correction is §drift-prevention's mechanical sweep, allowed on a ticked criterion (decided by the rule)
- other: `dashboard`'s `unreviewed-code.reason` stays inline whole, so on a shallow checkout with a small `[artifacts] read-size-bytes` the payload passes the bound — `runtime/src/primitives/dashboard.rs` — **waived**: `DASHBOARD` moves the lists it names past the bound and promises no total size, and 084's `data-model.md` specifies `reason` naming each subject; the view, which promises a bound, now cuts the row (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/plan.md`
- `.claude/commands/ductus/target.md`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/plan.md`
- `.githooks/pre-commit`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-plan.md`
- `.pi/prompts/ductus-target.md`
- `README.md`
- `docs/analyze.md`
- `docs/cross-service-references.md`
- `docs/runtime.md`
- `docs/slash-commands.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/commands/analyze.md`
- `framework/commands/help.md`
- `framework/commands/link.md`
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/target.md`
- `framework/migrations.toml`
- `framework/migrations/report-project-file-links-into-docs.md`
- `framework/migrations/section-digest-backfill.md`
- `framework/reference/implement.md`
- `framework/reference/plan.md`
- `framework/reference/prune.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `install.sh`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/rust-toolchain.toml`
- `runtime/src/interpreter/analyze_tally.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/prune_project.rs`
- `runtime/src/primitives/prune_project/moves.rs`
- `runtime/src/primitives/prune_review.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/check_audit_records_cli.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/cross_service.rs`
- `runtime/tests/derive_references_golden.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fixtures/cross-service-basic/checkouts/api/specs/003-user/scenarios/edge.md`
- `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md`
- `runtime/tests/fixtures/review-basic/specs/007-review/plan.md`
- `runtime/tests/fixtures/review-basic/specs/007-review/spec.md`
- `runtime/tests/golden/cross-service-targets.jsonl`
- `runtime/tests/golden/derive-generators/refs-branch-refs.md`
- `runtime/tests/golden/derive-generators/refs-directory-link.md`
- `runtime/tests/golden/derive-generators/refs-mistyped-file.md`
- `runtime/tests/golden/derive-generators/refs-no-feature-dir.md`
- `runtime/tests/golden/derive-generators/refs-scenario-link.md`
- `runtime/tests/golden/derive-generators/refs-unreachable-anchored-only.md`
- `runtime/tests/golden/derive-generators/refs-wrong-root-harvested.md`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/size_hook.rs`
- `scripts/analyze/analyze_lib.py`
- `scripts/analyze/briefs.py`
- `scripts/analyze/check.py`
- `scripts/analyze/combine.py`
- `scripts/analyze/detect.py`
- `scripts/analyze/record.py`
- `scripts/analyze/scenario-brief.md`
- `scripts/analyze/split.py`
- `scripts/analyze/step15-brief.md`
- `scripts/check-runtime-currency.sh`
- `scripts/lint-governing-size.sh`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
- `scripts/mutation/compare-and-set-041.py`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departure-waivers.py`
- `scripts/mutation/exec-arguments.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/run.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/stale-literals.sh`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-stale-literals.sh`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/target-clear-flag.md`
- `specs/000-slash-commands/spec.md`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/003-bootstrap-automation/analysis.md`
- `specs/003-bootstrap-automation/plan.md`
- `specs/003-bootstrap-automation/review.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/spec.md`
- `specs/007-govern-workflow/tasks.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/review.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/spec.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/scenarios/settings-template-bash-allowlist.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/012-multi-agent-govern/tasks.md`
- `specs/013-text-first-artifacts/plan.md`
- `specs/013-text-first-artifacts/scenarios/criterion-identifiers.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/016-cross-cutting-rules/plan.md`
- `specs/016-cross-cutting-rules/review.md`
- `specs/016-cross-cutting-rules/spec.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/data-model.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/review.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/spec.md`
- `specs/020-code-review/analysis.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/plan.md`
- `specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md`
- `specs/020-code-review/scenarios/waiver-expiry.md`
- `specs/020-code-review/spec.md`
- `specs/020-code-review/tasks.md`
- `specs/021-runtime-boundary/plan.md`
- `specs/021-runtime-boundary/review.md`
- `specs/021-runtime-boundary/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md`
- `specs/022-deterministic-runtime/scenarios/append-primitive-marker-normalization.md`
- `specs/022-deterministic-runtime/scenarios/ask-consolidation.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/coverage-expansion-primitives.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
- `specs/022-deterministic-runtime/scenarios/parser-walker-conventions.md`
- `specs/022-deterministic-runtime/scenarios/resolve-references-cli-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/routing-ranks-by-claimed-path.md`
- `specs/022-deterministic-runtime/scenarios/runtime-review-019-hardening.md`
- `specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/write-session-primitive.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
- `specs/024-rule-loader/plan.md`
- `specs/024-rule-loader/review.md`
- `specs/024-rule-loader/spec.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/analysis.md`
- `specs/027-bootstrap-migration-registry/plan.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/027-bootstrap-migration-registry/tasks.md`
- `specs/029-bootstrap-runtime-autowire/plan.md`
- `specs/029-bootstrap-runtime-autowire/review.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/archive-fetch-direct-codeload.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/project-inputs-asked-once.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/runtime-probe-parity-audit.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/state-a-deterministic-path-forcing.md`
- `specs/029-bootstrap-runtime-autowire/spec.md`
- `specs/029-bootstrap-runtime-autowire/tasks.md`
- `specs/030-cross-service-references/analysis.md`
- `specs/030-cross-service-references/data-model.md`
- `specs/030-cross-service-references/plan.md`
- `specs/030-cross-service-references/review.md`
- `specs/030-cross-service-references/scenarios/malformed-and-scenario-links-are-reported.md`
- `specs/030-cross-service-references/scenarios/referenced-service-spec-root.md`
- `specs/030-cross-service-references/scenarios/registration-writes-through-a-primitive.md`
- `specs/030-cross-service-references/scenarios/unreachable-services-keep-their-entries.md`
- `specs/030-cross-service-references/spec.md`
- `specs/030-cross-service-references/tasks.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/034-performance-backend-rules/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/035-groom-session-target/review.md`
- `specs/036-quality-cross-rules/analysis.md`
- `specs/036-quality-cross-rules/review.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/review.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/tasks.md`
- `specs/039-reliability-backend-rules/review.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/tasks.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/040-configurable-specs-dir/scenarios/command-prose-resolves-spec-root.md`
- `specs/040-configurable-specs-dir/spec.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/scenarios/prune-walks-the-project-files.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/analysis.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/review.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
- `specs/043-workflows-sunset/review.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/044-relocate-constitution-under-govern-directory/plan.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/plan.md`
- `specs/045-decision-state-drift-detection/review.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/047-analyze-findings-durability/plan.md`
- `specs/047-analyze-findings-durability/review.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-record-freshness.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-run-durability.md`
- `specs/047-analyze-findings-durability/spec.md`
- `specs/048-govern-acquired-runtime/data-model.md`
- `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
- `specs/048-govern-acquired-runtime/scenarios/pin-is-readable-when-acquisition-needs-it.md`
- `specs/048-govern-acquired-runtime/scenarios/pointer-follows-the-store.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/049-rename-govern-to-ductus/review.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-canonical-source-is-pointed-at-not-copied.md`
- `specs/050-constitution/scenarios/a-decision-is-attributed-to-whoever-made-it.md`
- `specs/050-constitution/scenarios/a-declared-cross-spec-impact-gates-done.md`
- `specs/050-constitution/scenarios/a-primitive-is-probed-in-a-local-clone.md`
- `specs/050-constitution/scenarios/a-retired-filename-leaves-a-decision-record.md`
- `specs/050-constitution/scenarios/adopter-practices-classified-for-promotion.md`
- `specs/050-constitution/scenarios/findings-route-by-scope.md`
- `specs/050-constitution/scenarios/knowledge-routes-by-population-not-by-kind.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/052-spec-supersession-and-consolidation/analysis.md`
- `specs/052-spec-supersession-and-consolidation/review.md`
- `specs/052-spec-supersession-and-consolidation/scenarios/stranded-session-after-removal.md`
- `specs/052-spec-supersession-and-consolidation/tasks.md`
- `specs/054-remove-supersession/plan.md`
- `specs/054-remove-supersession/review.md`
- `specs/055-shared-constitution/data-model.md`
- `specs/055-shared-constitution/review.md`
- `specs/055-shared-constitution/spec.md`
- `specs/055-shared-constitution/tasks.md`
- `specs/056-bootstrap-archive-boundary-split/analysis.md`
- `specs/056-bootstrap-archive-boundary-split/review.md`
- `specs/056-bootstrap-archive-boundary-split/tasks.md`
- `specs/057-analyze-artifact-and-record-relocation/data-model.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/review.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/analysis.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/scenarios/rule-judging-runs-from-repo-scripts.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/review.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/analysis.md`
- `specs/064-pi-host-support/scenarios/the-bridge-closes-its-server-at-shutdown.md`
- `specs/064-pi-host-support/spec.md`
- `specs/064-pi-host-support/tasks.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-commit-after-the-scope-was-resolved-refuses-the-write.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-multi-number-renumber-is-one-rewrite.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-renamed-file-contributes-its-rewrites.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-review-states-what-it-read.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-base-includes-the-transition-commit.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-staleness-on-done-specs.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-cross-spec-impact-gate.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/review.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/review.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/068-api-backend-rules/tasks.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/tasks.md`
- `specs/070-performance-frontend-rules/review.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/review.md`
- `specs/071-command-reference-split/spec.md`
- `specs/071-command-reference-split/tasks.md`
- `specs/072-governing-documents-stay-within-one-read/plan.md`
- `specs/072-governing-documents-stay-within-one-read/spec.md`
- `specs/073-decided-rule-departures-are-recorded/plan.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/073-decided-rule-departures-are-recorded/spec.md`
- `specs/073-decided-rule-departures-are-recorded/tasks.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/tasks.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/077-security-cross-rules/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/research.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/082-rule-assessments-converge-across-runs/data-model.md`
- `specs/082-rule-assessments-converge-across-runs/tasks.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/review.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/analysis.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/data-model.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/plan.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/review.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/spec.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/review.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/tasks.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/analysis.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/review.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/088-rule-judgments-cost-only-what-changed/tasks.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/analysis.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/README.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

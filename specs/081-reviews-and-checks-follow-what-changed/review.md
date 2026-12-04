---
spec: 081-reviews-and-checks-follow-what-changed
last-run: 2026-12-04T01:31:42Z
reviewed-against: 35a0d8e4557f4cd88bdda3eb41a3c2ed56b3ce83
diff-base: f5a58d0a597e890cc32fc16211c79c6d6050b8fa
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 26
scope: 39
unread:
  - framework/bootstrap/ductus.md
  - runtime/CHANGELOG.md
  - runtime/src/main.rs
  - runtime/src/primitives/apply_manifest.rs
  - runtime/src/primitives/check_artifacts.rs
  - runtime/src/primitives/compute_review_scope.rs
  - runtime/src/primitives/discover_rule_files.rs
  - runtime/src/primitives/host_config.rs
  - runtime/src/primitives/mod.rs
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
  - scripts/mutation/destination-checks.py
  - scripts/mutation/scope-attribution.py
excluded: 696
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest: {}
criteria-judged: 16
criteria-met: 16
criteria-verdicts:
  - label: AC1
    digest: f3644e25462c77ccbaf8d6faee062f9081478be2eb7dd5efc3cdb7f030b64c28
  - label: AC2
    digest: 84506f0447315a4fba0fef5653724ab1e2fbef2440903c438d06dd8a9058923b
  - label: AC3
    digest: 58d582a146e0c170cf16c877bdea2621b8f2eaf21c3dfba194f6b947750ffaf3
  - label: AC4
    digest: 4d5c321d70a4f8f4fcb5aabb1d1ad949dc2c66f280b0815282319e1dc1f2f3b2
  - label: AC5
    digest: bc210137c1c7a5268f391b5b45f28c96642bc4ff8e9964d7d0f50dc4c967558c
  - label: AC6
    digest: 0d5be3eb979e5fa9199394466a0dea3794c313d55585d448e610e2d267e14bfe
  - label: AC7
    digest: 59c12298f241c2e322bed0c8c509f84989dc1cb5a9b44a18caa843d577c5ab9f
  - label: AC8
    digest: 4f0e4c108821b74607064b3ad9d1e9f857d4045a60f11507eb0987ca1efcd309
  - label: AC9
    digest: ddef81d8aeee4267824839a53a0b8a197a69c0a8ed64eb41cb7fb45e12622fac
  - label: AC10
    digest: f3542f7d2090238bb387eba6497c6eff0569ea0ba5517cdcacc049d4dedfc0af
  - label: AC11
    digest: 99f30dcaebee3b9d8022d5befb784d581b358d10e19c608e089a9d19ca468382
  - label: AC12
    digest: 8f7fb7dbd7b9528ece61066f9efa371e1c90ed5ee5bb1b35a35eaf720b86021c
  - label: AC13
    digest: 7dcdff38ab0303b20c0d33d3866c1e2bb57b0becf8bb409d16662bd28590c9e6
  - label: AC14
    digest: eca919f18e66aa83b9eab2152dcad3bcf5100a09cf21b092ce03280b53558d69
  - label: AC15
    digest: 71068dcef2e4d44eb67c8b0a619040978c04c9d65bd2831f28f9e2a04eda1bac
  - label: AC16
    digest: d1db7d54e96ffb3bd2bd1335ee845309905a2e3259f1d22a3ae5cfa9883fe127
blocking: false
dispositions:
  fixed: 16
  deferred: 0
  waived: 16
  undispositioned: 0
decisions:
  - key: "other — on a run with an empty `diff-base` (a spec never `in-progress`), `write-review` refuses every non-empty `unread` as outside the scope, though `compute-review-scope` returns the plan entries as that scope (`scope: [src/a.rs]`, fixture repo3): the message tells the host to list only entries compute returned, and the entry is one. `resolve_scope` returns `BTreeSet::new()` for the empty base before any scope is derived, while its own doc says that scope still holds a first review's plan entries. AC12 refuses \"an entry the run's scope does not hold\"; this one is held. — `runtime/src/primitives/write_review.rs:828-831`"
    outcome: waived
    reason: "No contract break: an empty diff-base records scope 0 (spec 079; resolve_scope's doc says so), so the run's scope holds no entry and AC12's refusal applies as written; such a record credits nothing, since the credit needs its diff-base to be a commit; and framework/reference/review.md §Window and coverage tells the host to pass the current commit as the base. Only the refusal's wording, which points at compute-review-scope's list, misleads here."
    decided-at: 2026-11-13T17:38:07Z
    decided-by: rule
  - key: "other — a credited path that the window deleted is not listed in `excluded`: `split_changes` skips deleted paths, so the credit shows only as `review-owed: false` and the path stays in `deleted`. AC13 says a credited path 'is listed in `excluded` under the spec whose review read it'. Driven: fixtures-A/f8 (chore deletes src/old.rs, record `unread: []`) answers `excluded: [specs/002-y/review.md]`, `deleted: [src/old.rs]`, `review-owed: false`; f9 (record names it unread) answers `review-owed: true`. The same holds for another spec's deleted path under 079, so the behavior is the existing one. — `runtime/src/primitives/compute_review_scope.rs:351-377`"
    outcome: waived
    reason: A deletion has nothing to read and was never listed in `excluded` under 079 either; the gate's answer (no review owed) is the one AC13 asks for, so only the sentence's reach is loose. Observation about the pipeline's machinery, not a break of what the criterion protects.
    decided-at: 2026-11-13T17:38:07Z
    decided-by: rule
  - key: "other — `invalidate-review` keeps `unread` on an invalidated record (its 24-entry SCALARS list does not name it), so a record reading `last-run: null` still states what the run it disowns read; confirmed on fixture (`unread:\\n  - src/mine.rs` survives beside `last-run: null`). `read_records` requires `last_run.is_some()`, so no credit follows. — `runtime/src/primitives/invalidate_review.rs:117-142`"
    outcome: waived
    reason: a pipeline-machinery observation outside 081's plan files; the credit's `last-run` guard makes the kept field inert, and 066 owns the invalidation surface
    decided-at: 2026-11-13T17:38:07Z
    decided-by: rule
  - key: other — `unread` accepts duplicate entries and writes each (`[src/mine.rs, src/mine.rs]` rendered twice); `compute-review-scope` reads the list as a set, so nothing differs. — `runtime/src/primitives/write_review.rs:1360-1375`
    outcome: waived
    reason: harmless to every reader; deduplicating adds a requirement the spec does not state
    decided-at: 2026-11-13T17:38:07Z
    decided-by: rule
  - key: other — no test pins `--unread-json` hydration (`hydrate_write_review`) or that a run's two writes carry one `unread`; both hold on the built binary (loop-open write then final write each render the same list), as the sibling `--*-json` flags are equally unpinned. — `runtime/src/main.rs:380`
    outcome: waived
    reason: verified by driving the built binary; the sibling write-review flags have no hydration test either, so a pin here is a new test surface, not a fix to 081's code
    decided-at: 2026-11-13T17:38:07Z
    decided-by: rule
  - key: "other — write-review records `unread: []` beside `examined: 1` and `scope: 4` (driven on a fixture): the two self-reported claims contradict each other, and the record then credits every path of another spec's commit in its window as read. Nothing compares `examined` plus the length of `unread` with `scope`. AC12 asks for the in-scope refusal only, and the `examined` doc already says nothing proves the passes ran, so this is the same self-report the pipeline has always taken. — `runtime/src/primitives/write_review.rs:496-497`"
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work: AC12 requires the scope-membership refusal and a run that states nothing writing nothing, both of which hold, and `examined` is documented as a caller's unverified claim (write_review.rs and WriteReviewArgs::examined); a consistency refusal would be a new requirement on 081, not a breach of its contract, and does not make this review's own result wrong."
    decided-at: 2026-11-13T17:38:07Z
    decided-by: rule
  - key: other — render_unread repeats render_open_findings' block-list loop (`key:` then `  - {yaml_string}` per entry). A shared helper would serve both, but the two differ in the empty case (`[]` against omitted), and it would edit 079's renderer for a three-line loop. — `runtime/src/primitives/write_review.rs:1360-1384`
    outcome: waived
    reason: "an observation about the pipeline's own machinery that adds no requirement: two three-line loops whose empty cases differ, and extracting one touches spec 079's render_open_findings for no behavior change."
    decided-at: 2026-11-13T17:38:07Z
    decided-by: rule
  - key: other — The credit's conditions (a record committed in the window, its window holding the commit, no skipped pass, budget stop or open fix-round loop, no unread means no credit) are restated in COMPUTE_REVIEW_SCOPE, framework/reference/review.md, the 020 and 066 data models, the CHANGELOG entry and the plan. Constitution drift-prevention prefers a pointer to the canonical source (the primitive's compiled description) over copies, and each copy can drift. The copies agree today (checked against read_records in compute_review_scope.rs). — `specs/066-audit-records-and-the-completion-gate/data-model.md:123`
    outcome: waived
    reason: Task 9 of 081 and AC11/AC12 require the reference and both data models to state unread and the credit; the copies match the code now. Pipeline-machinery observation on framework work, waived rather than deferred per AGENTS.md Workflow.
    decided-at: 2026-11-13T17:38:07Z
    decided-by: rule
  - key: 079's `AC6` sentence on a commit belonging to no spec is not annotated with 081's read credit of 2026-11-13 (AC13), though 081's AC5 asks only for the 2026-11-11 changes — `specs/079-review-and-analysis-work-converges/spec.md`
    outcome: waived
    reason: 081's AC5 is met as written; the fix lies in 079's criteria, a spec this run must not reopen, and is reported to the parent.
    decided-at: 2026-11-19T22:36:52Z
    decided-by: rule
  - key: other — `AGENT_CONFIG_DIRS` repeats `AGENT_LAYOUTS`' first column and `CONFIG_DIRS` in `host_config.rs` is a bare alias of it — `runtime/src/host.rs`
    outcome: waived
    reason: a mutant-killed registry test holds the two in step; merging them is a refactor of 022's registry surface adding no behavior
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: other — `LeftOut::keeps` tests `is_project_artifact` and then `classify` tests it again — `runtime/src/primitives/code_rule.rs`
    outcome: waived
    reason: no behavior or measurable cost; the early test only says an artifact is never noted
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: other — the commit that adds a pin or an exempt entry is judged by its own tree, so it can leave its own paths out — `runtime/src/primitives/code_rule.rs`
    outcome: waived
    reason: "spec 081's Edge Cases record this as decided: an entry reaches no commit before its own"
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: other — `CodeRule::at_tree` names an unknown key against the working tree's configuration path even when the key came from an older `--at` tree — `runtime/src/primitives/code_rule.rs`
    outcome: waived
    reason: chosen so a key both hold is named once; the code comment states it, and the warning still names the key and the file name
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: other — a path an `in-progress` sibling's share holds is dropped before it is noted, so `check-unreviewed-code`'s `installed-path-count` can be smaller than `compute-review-scope`'s for it — `runtime/src/primitives/check_unreviewed_code.rs`
    outcome: waived
    reason: each result counts what it left out by AC15; a path a sibling's gate reviews is not left out by this check
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: "other — an exempt entry's `path` holding ` was not examined: ` would match the second `sed` pattern of `adopter-generators.yml`'s unreviewed-code step — `runtime/src/main.rs`"
    outcome: waived
    reason: no project writes such a path; the effect would be one extra annotation line in a CI log
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: other — a path trees leave out differently is counted under the first class or entry met, newest commit first, which can be an entry the ending configuration no longer holds — `runtime/src/primitives/code_rule.rs`
    outcome: waived
    reason: the rule spec 081's Edge Cases, both descriptions and the `LeftOut` doc state; the counts still sum to the paths exempted
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: other — `leave_out`, `divide` and `records_hand_on` pass positional tuples, `Divided` among them, where a named struct would read plainer — `runtime/src/primitives/compute_review_scope.rs`
    outcome: waived
    reason: the module's existing style; a struct adds no behavior
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: perf — `installed_paths::installed` rebuilds each entry's placeholder strings on every call — `runtime/src/primitives/installed_paths.rs`
    outcome: waived
    reason: "no measured cost: a few short string replacements per path, over a window's own paths only"
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: other — `runtime/tests/mcp.rs` asserts nothing of `installed-path-count` or `exempt-paths` on a `compute-review-scope` result — `runtime/tests/mcp.rs`
    outcome: waived
    reason: "`runtime/tests/result_sizes.rs` and the unit tests pin both, and the MCP schema is generated from the same result type"
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: other — `spec_ownership`'s walk keeps a path whose commit's rule cannot be read as code — `runtime/src/primitives/spec_ownership.rs`
    outcome: waived
    reason: it can only widen what a first review reads, and the module doc states it
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: "other — 081's `analysis.md` is stale against the reopened spec: every digest differs and two cites name a plan heading that is gone — `specs/081-reviews-and-checks-follow-what-changed/analysis.md`"
    outcome: waived
    reason: "`/ductus:analyze` regenerates the record after this review, as the gate requires"
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: convention — 081's plan Affected Files omits files its commits changed, `host_config.rs`, `bounded_lists.rs` and six mutation lists among them — `specs/081-reviews-and-checks-follow-what-changed/plan.md`
    outcome: waived
    reason: the plan template says the table need not be exhaustive, and each of those commits names 081, which attributes the files
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
  - key: convention — the artifact set and AC15's rule are restated in the constitution, the review reference, both descriptions, `docs/configuration.md`, the installer, and 081's spec and plan — `framework/reference/review.md`
    outcome: waived
    reason: each statement is required by a criterion (AC4, AC11, AC15) and the description is canonical; pipeline machinery, waived per AGENTS.md
    decided-at: 2026-12-04T01:29:22Z
    decided-by: rule
---

# Review — 081-reviews-and-checks-follow-what-changed

## Summary

Reviewed 081's change since its last review ended at `f5a58d0a` (`base-source: last-review`), read at `35a0d8e4` with this run's fixes uncommitted: AC15's installer-written paths and AC16's `[[review.exempt-paths]]` (`a56c7fa9`, `176aa024`, `924e3f14`, `64055cac`, `35a0d8e4`), and the six entries the last record left unread. Read depth was the agent's recommendation, adopted by the operator, 2026-12-03: four passes parts, each running all five passes over all five loaded rule files read whole (232,248 bytes), read every in-scope file up to 95 KB, and `runtime/src/primitives/check_unreviewed_code.rs`, whole, and the 13 larger entries at 081's own hunks with their enclosing items, so those 13 are in `unread`: `framework/bootstrap/ductus.md`, `runtime/CHANGELOG.md`, `runtime/src/main.rs`, `runtime/src/primitives/apply_manifest.rs`, `runtime/src/primitives/check_artifacts.rs`, `runtime/src/primitives/compute_review_scope.rs`, `runtime/src/primitives/discover_rule_files.rs`, `runtime/src/primitives/host_config.rs`, `runtime/src/primitives/mod.rs`, `runtime/src/schema/descriptions.rs`, `runtime/src/schema/primitives.rs`, `scripts/mutation/destination-checks.py` and `scripts/mutation/scope-attribution.py`; `examined` counts the other 26 of the 39 entries, the 40 `compute-review-scope` returned less this record, which the run writes and does not count. The two `deleted` paths, `docs/developing-ductus.md` and `runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md`, were deleted by 087's and 030's commits, and no pass could read them. One SHOULD finding, `CFG-ENV-012` at `CodeRule::strict` (a misspelt `[pinned]` key or exempt-entry field silently ignored), was fixed in the run: both strict builds now name each unknown key in `[host]`, `[pinned]` and `[review]` on stderr. Four broken contracts were fixed in the run: the module doc's working-tree inputs (AC15), a path counted under two entries across trees (Edge Cases), and a first review's held files and a fold's brought paths judged by the ending configuration rather than by their commits' trees (AC15); each fix's test was shown to fail under its mutant, and the whole `cargo test` passed (4,307 tests). All 16 criteria were judged met on the fixed tree, AC15 after its fix, each driven on fixtures with the release binary built from it. The reuse pass read `specs/system.md`; no `specs/errors.md` exists.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

46 of 470 commits in the window left a path to no spec.

16 of 16 acceptance criteria judged met.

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

- AC1 — met: `runtime/src/primitives/compute_review_scope.rs` owes_a_review/criteria_owing; driven on fixtures: scenario-only and data-model-only reopenings report review-owed false, an unticked or unjudged ticked criterion, open-findings or no dispositions owes one; test `a_reopening_that_changed_code_owes_a_review_and_a_contract_edit_does_not` [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC2 — met: driven `check-review-gate`: a scenario-only reopening (and one with a stale reviewed-digest) blocks only on not-analyzed, never a review check, while a `src/c.rs` change blocks on review-owed; test `a_contract_change_since_the_review_holds_done_only_on_the_analysis` in `runtime/src/primitives/check_review_gate.rs` [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC3 — met: `ductus check-review-freshness` is an unrecognized subcommand; `scripts/audit/run-all.sh` registers Family 18 then 20 with no 19; `mcp__ductus__check-review-freshness` is in `RETIRED_ALLOW` of `runtime/src/primitives/merge_permissions.rs`, held equal to `framework/bootstrap/configure/claude.md` step 4 by `the_retired_set_is_configure_claudes_step_4` (merge-permissions itself not driven: the sandbox denied writing a settings fixture) [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC4 — met: `framework/constitution.md` §grounding rule 'Pick a change's checks by its blast radius' states review reads code, analyze the artifacts, and no build/test/lint/CI for a confined change; `framework/reference/review.md` says a changed contract owes an analysis and the digest decides no staleness [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC5 — met: `specs/079-review-and-analysis-work-converges/spec.md` holds the 081 Signpost, the Resolved Questions on scenario edits and on attribution naming spec 081, and AC6's named-commit and several-claimants clauses citing (081) [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC6 — met: `.github/workflows/framework-checks.yml` and `generators.yml` key `runtime/target` on `hashFiles` of the runtime sources, touch sources back on a cache hit and echo that a miss compiles; `runtime.yml` filters list `specs/066-audit-records-and-the-completion-gate/data-model.md` (read by `runtime/src/primitives/write_analysis.rs`) and no other spec path; the sources hold one `include_str!` (`runtime/src/primitives/shipped_rule_ids.txt`, under the hashed tree), no `include_bytes!`, no `runtime/build.rs`; `AGENTS.md` local-checks rule asks no build for artifacts [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC7 — met: the behavior lives in the runtime (`runtime/src/primitives/compute_review_scope.rs`, its compiled description), `framework/constitution.md`, `framework/reference/review.md` and `framework/bootstrap/ductus.md`; the only repo-only surfaces are CI cache keys and the `AGENTS.md` local-checks rule, which are this repository's CI, not pipeline behavior; the release itself is the owner's step [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC8 — met: driven on fixtures: `.ductus/`, `AGENTS.md`, `CLAUDE.md`, `specs/inbox.md`, committed or uncommitted, and a deleted scenario owe no review; `docs/guide.md`, `sub/AGENTS.md`, `README.md` do; same under `[paths] specs-root = "reqs"` (`specs/x.md` is code) and in a project in repository subdirectory `proj`; tests `a_configured_spec_root_is_the_artifact_root`, `a_subdirectory_project_reads_its_artifacts_from_the_project_root` [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC9 — met: driven: `feat(001): ...` touching `src/a.rs` and `specs/002-y/plan.md` puts `src/a.rs` in 001's scope and only `specs/002-y/plan.md` in 002's (002 excludes `src/a.rs`); `feat(001, 002)` gives both specs the code; tests `a_subject_naming_none_leaves_each_claimants_directory_to_it`, `a_named_commits_code_goes_to_every_named_spec_whatever_the_plans_list` [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC10 — met: driven: an unnamed `feat: implement` touching no spec directory leaves `src/u.rs` in `excluded` of both specs and owes no review; with 002's plan listing `src/p.rs`, only 002 holds it; a commit touching 002's directory is attributed by 079's rule (002 holds `src/u.rs`, 001 excludes it); test `a_code_commit_naming_no_spec_leaves_an_open_specs_scope` [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC11 — met: `COMPUTE_REVIEW_SCOPE` in `runtime/src/schema/descriptions.rs` (printed by `compute-review-scope --help`) states the three-way claim, the attribution rule and the artifact set; `framework/reference/review.md` §Window and coverage states both [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC12 — met: driven `write-review` on a fixture: `--unread-json []` writes `unread: []`, `["src/a.rs"]` records it, an entry outside the scope is refused ('src/zzz.rs is not in the run's scope'), no flag writes no `unread`; `framework/commands/review.md` step 11 passes it; `framework/constitution.md` record table, `specs/020-code-review/data-model.md` and `specs/066-audit-records-and-the-completion-gate/data-model.md` list it [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC13 — met: driven: an unnamed commit touching no spec directory leaves `src/x.rs` out of 001's scope into `excluded` and owes no review with another spec's record stating unread `[]`, naming it, nothing, or a skipped pass, and with none; one of 001's own later commits brings it back (`a_later_change_of_the_specs_own_brings_an_unclaimed_path_back`); a DELETED such path leaves scope and owes no review but is listed in `deleted`, not `excluded`, which AC13 does not distinguish (existing behavior, see observations) [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC14 — met: `another_specs_record_neither_keeps_nor_credits_an_unclaimed_path` in `runtime/src/primitives/compute_review_scope.rs` exists, loops the four record shapes the criterion lists and asserts excluded, out of scope and no review owed; the same four shapes driven on the release binary give scope [] and src/x.rs excluded [re-judged 2026-12-03 on the rebuilt binary over the uncommitted fixes: same result]
- AC15 — met: all clauses met on the fixed tree: `runtime/src/primitives/installed_paths.rs` set, `runtime/src/primitives/code_rule.rs` per-tree rule, `check_unreviewed_code.rs` module doc now names all four working-tree inputs; parity test `installed_paths::tests::the_set_is_the_manifests_update_destinations` fails again in my patched clone with a set entry removed and with an added manifest row
- AC16 — met: all clauses met on the fixed tree: `runtime/src/primitives/code_rule.rs` `exempt_entries`/`CodeRule::classify`, `runtime/src/main.rs` `unreviewed_code_lines`; nine malformed shapes still halt with entry, field and file, an earlier commit's exempts nothing, a path two trees exempt under different entries is now counted once (fixture fh: one count of 1; test `a_path_two_trees_exempt_under_different_entries_is_counted_once`)

## Observations

- bug — `check-unreviewed-code`'s module doc named two working-tree inputs, leaving out `[artifacts] read-size-bytes`, which `bound` reads through `bounded_lists::place`, and the checkout directory's name `{project}` falls back to (AC15) — `runtime/src/primitives/check_unreviewed_code.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- bug — one path commits' trees left out under two `[[review.exempt-paths]]` entries, or as installer-written in one and exempt in another, was counted under each, so `exempt-paths` summed past the paths exempted (Edge Case `A path several rules leave out`); `LeftOut::leaves_out` and `join` now note a path once — `runtime/src/primitives/code_rule.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- bug — a first review judged the files its spec's commits changed by the working tree's rule, so a later unpin or entry dropped a file an earlier commit held as code and a later pin re-added one it left out (AC15, Resolved Question on which tree); `spec_ownership`'s walk now judges each by its changing commit's tree — `runtime/src/primitives/compute_review_scope.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- bug — a staging spec's fold-brought paths were judged by the configuration a primitive ends at, not by the commits that brought them, so a later unpin carried a pinned hook's edit out of review (AC15); `FoldTest::brought` now judges each by its bringing commit's tree — `runtime/src/primitives/check_unreviewed_code.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention — the registry's reader comments for `[host] project` and `[pinned]` did not name `CodeRule`, which reads both — `runtime/src/schema/config_keys.rs` — **fixed** (decided by the rule)
- convention — `the_registry_recognizes_every_key_this_reader_reads`, `a_configured_spec_roots_commit_is_read_through_its_own_tree`, `a_project_holding_a_wildcard_is_matched_as_its_text`, `an_update_row_the_set_lacks_is_a_disagreement` and `a_pinned_path_an_entry_names_is_left_out_by_the_entry` were named by no mutant; M50 to M53 added and M22's filter extended, each killed — `scripts/mutation/reviews-follow-what-changed.py` — **fixed** (decided by the rule)
- convention — M56's filter named two integration tests M56 alone cannot fail, since `LeftOut::join` also dedupes; M62 removes both guards and is killed by them — `scripts/mutation/reviews-follow-what-changed.py` — **fixed** (decided by the rule)
- convention — the block counting a fold's brought installer-written and exempt paths had no test or mutant; it is replaced by per-commit judgement under `a_folds_brought_paths_are_judged_by_the_commits_that_brought_them` and M55 — `runtime/src/primitives/check_unreviewed_code.rs` — **fixed** (decided by the rule)
- perf — a `done` spec with a fold in its window walked the fold's history twice, once for code and once for left-out paths; one `FoldTest::brought` call now serves both — `runtime/src/primitives/check_unreviewed_code.rs` — **fixed** (decided by the rule)
- convention — a test's doc comment said the read size moves three lists where four move — `runtime/src/primitives/check_unreviewed_code.rs` — **fixed** (decided by the rule)
- convention — 081's Unreleased entry said two result fields where each primitive gains three, and read as if `exempt-paths-count` moves to `lists-file` — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- convention — both `installed_path_count` docs said every counted path is a changed one in `excluded`, though a plan entry, a held file or a brought path is counted and listed in neither — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — 081's plan stated the constitution's and 066's data model's sizes with no commit, and said two result fields where there are three — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- convention — 081's spec rejected an option for embedding about 490 KB of framework sources, a figure with no method that the installer's sources do not reproduce; restated as 523,008 bytes at `0ad25064` with its method — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- convention — §Window and coverage said an installer-written or exempt path goes into `excluded`, though a deleted one stays in `deleted` — `framework/reference/review.md` — **fixed** (decided by the rule)
- convention — 086's mutant M7 built `Owned` with two fields, which no longer compiles now that it has four, so it could prove nothing; it now builds one through `Gathered::owned`, and is killed — `scripts/mutation/spec-ownership-086.py` — **fixed** (decided by the rule)
- other — `AGENT_CONFIG_DIRS` repeats `AGENT_LAYOUTS`' first column and `CONFIG_DIRS` in `host_config.rs` is a bare alias of it — `runtime/src/host.rs` — **waived**: a mutant-killed registry test holds the two in step; merging them is a refactor of 022's registry surface adding no behavior (decided by the rule)
- other — `LeftOut::keeps` tests `is_project_artifact` and then `classify` tests it again — `runtime/src/primitives/code_rule.rs` — **waived**: no behavior or measurable cost; the early test only says an artifact is never noted (decided by the rule)
- other — the commit that adds a pin or an exempt entry is judged by its own tree, so it can leave its own paths out — `runtime/src/primitives/code_rule.rs` — **waived**: spec 081's Edge Cases record this as decided: an entry reaches no commit before its own (decided by the rule)
- other — `CodeRule::at_tree` names an unknown key against the working tree's configuration path even when the key came from an older `--at` tree — `runtime/src/primitives/code_rule.rs` — **waived**: chosen so a key both hold is named once; the code comment states it, and the warning still names the key and the file name (decided by the rule)
- other — a path an `in-progress` sibling's share holds is dropped before it is noted, so `check-unreviewed-code`'s `installed-path-count` can be smaller than `compute-review-scope`'s for it — `runtime/src/primitives/check_unreviewed_code.rs` — **waived**: each result counts what it left out by AC15; a path a sibling's gate reviews is not left out by this check (decided by the rule)
- other — an exempt entry's `path` holding ` was not examined: ` would match the second `sed` pattern of `adopter-generators.yml`'s unreviewed-code step — `runtime/src/main.rs` — **waived**: no project writes such a path; the effect would be one extra annotation line in a CI log (decided by the rule)
- other — a path trees leave out differently is counted under the first class or entry met, newest commit first, which can be an entry the ending configuration no longer holds — `runtime/src/primitives/code_rule.rs` — **waived**: the rule spec 081's Edge Cases, both descriptions and the `LeftOut` doc state; the counts still sum to the paths exempted (decided by the rule)
- other — `leave_out`, `divide` and `records_hand_on` pass positional tuples, `Divided` among them, where a named struct would read plainer — `runtime/src/primitives/compute_review_scope.rs` — **waived**: the module's existing style; a struct adds no behavior (decided by the rule)
- perf — `installed_paths::installed` rebuilds each entry's placeholder strings on every call — `runtime/src/primitives/installed_paths.rs` — **waived**: no measured cost: a few short string replacements per path, over a window's own paths only (decided by the rule)
- other — `runtime/tests/mcp.rs` asserts nothing of `installed-path-count` or `exempt-paths` on a `compute-review-scope` result — `runtime/tests/mcp.rs` — **waived**: `runtime/tests/result_sizes.rs` and the unit tests pin both, and the MCP schema is generated from the same result type (decided by the rule)
- other — `spec_ownership`'s walk keeps a path whose commit's rule cannot be read as code — `runtime/src/primitives/spec_ownership.rs` — **waived**: it can only widen what a first review reads, and the module doc states it (decided by the rule)
- other — 081's `analysis.md` is stale against the reopened spec: every digest differs and two cites name a plan heading that is gone — `specs/081-reviews-and-checks-follow-what-changed/analysis.md` — **waived**: `/ductus:analyze` regenerates the record after this review, as the gate requires (decided by the rule)
- convention — 081's plan Affected Files omits files its commits changed, `host_config.rs`, `bounded_lists.rs` and six mutation lists among them — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **waived**: the plan template says the table need not be exhaustive, and each of those commits names 081, which attributes the files (decided by the rule)
- convention — the artifact set and AC15's rule are restated in the constitution, the review reference, both descriptions, `docs/configuration.md`, the installer, and 081's spec and plan — `framework/reference/review.md` — **waived**: each statement is required by a criterion (AC4, AC11, AC15) and the description is canonical; pipeline machinery, waived per AGENTS.md (decided by the rule)
- other — `--unread-json` hydration is pinned by no test, as the sibling `--*-json` flags are not — `runtime/src/main.rs` — **waived**: verified by driving the built binary; the sibling write-review flags have no hydration test either, so a pin here is a new test surface, not a fix to 081's code (decided by the rule)
- other — a deleted path an unclaimed commit changed leaves the scope and owes no review, but is listed in `deleted`, not `excluded`, as AC13's wording reads — `runtime/src/primitives/compute_review_scope.rs` — **waived**: A deletion has nothing to read and was never listed in `excluded` under 079 either; the gate's answer (no review owed) is the one AC13 asks for, so only the sentence's reach is loose. Observation about the pipeline's machinery, not a break of what the criterion protects. (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/help.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/log.md`
- `.claude/commands/ductus/plan.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/target.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/plan.md`
- `.ductus/reference/prune.md`
- `.gitattributes`
- `.githooks/pre-commit`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-help.md`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-log.md`
- `.pi/prompts/ductus-plan.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `README.md`
- `docs/analyze.md`
- `docs/cross-service-references.md`
- `docs/rules.md`
- `docs/runtime.md`
- `docs/slash-commands.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/govern.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
- `framework/commands/clarify.md`
- `framework/commands/fold.md`
- `framework/commands/help.md`
- `framework/commands/link.md`
- `framework/commands/log.md`
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/target.md`
- `framework/migrations.toml`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/migrations/report-project-file-links-into-docs.md`
- `framework/migrations/section-digest-backfill.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/implement.md`
- `framework/reference/plan.md`
- `framework/reference/prune.md`
- `framework/rules/observability-backend.md`
- `framework/rules/security-backend.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `install.sh`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/README.md`
- `runtime/legacy-prose-commands.txt`
- `runtime/rust-toolchain.toml`
- `runtime/src/interpreter/analyze_tally.rs`
- `runtime/src/interpreter/mod.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/analyze_subjects.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/check_artifact_size.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
- `runtime/src/primitives/pipeline_view.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/process_waivers.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/prune_project.rs`
- `runtime/src/primitives/prune_project/moves.rs`
- `runtime/src/primitives/prune_review.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/relocate_audit_records.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/review_subject.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/check_audit_records_cli.rs`
- `runtime/tests/check_unreviewed_code_cli.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/cross_service.rs`
- `runtime/tests/derive_references_golden.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fixtures/cross-service-basic/checkouts/api/specs/003-user/scenarios/edge.md`
- `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md`
- `runtime/tests/fixtures/implement-basic/.govern.session.toml`
- `runtime/tests/fixtures/implement-basic/stdin.jsonl`
- `runtime/tests/fixtures/plan-basic/.govern.session.toml`
- `runtime/tests/fixtures/review-basic/specs/007-review/plan.md`
- `runtime/tests/fixtures/review-basic/specs/007-review/spec.md`
- `runtime/tests/fixtures/specify-basic/.govern.session.toml`
- `runtime/tests/golden/cross-service-targets.jsonl`
- `runtime/tests/golden/derive-generators/refs-branch-refs.md`
- `runtime/tests/golden/derive-generators/refs-directory-link.md`
- `runtime/tests/golden/derive-generators/refs-mistyped-file.md`
- `runtime/tests/golden/derive-generators/refs-no-feature-dir.md`
- `runtime/tests/golden/derive-generators/refs-scenario-link.md`
- `runtime/tests/golden/derive-generators/refs-unreachable-anchored-only.md`
- `runtime/tests/golden/derive-generators/refs-wrong-root-harvested.md`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/plan-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/size_hook.rs`
- `runtime/tests/walker.rs`
- `scripts/analyze/analyze_lib.py`
- `scripts/analyze/briefs.py`
- `scripts/analyze/check.py`
- `scripts/analyze/combine.py`
- `scripts/analyze/detect.py`
- `scripts/analyze/record.py`
- `scripts/analyze/scenario-brief.md`
- `scripts/analyze/split.py`
- `scripts/analyze/step15-brief.md`
- `scripts/audit/README.md`
- `scripts/audit/check-zero.sh`
- `scripts/audit/cross-doc-consistency.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/lint-tool-coverage.sh`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/compare-and-set-041.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departure-waivers.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/exec-arguments.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/loop-inputs-screened.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/status-count-084.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/stale-literals.sh`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-done-spec-owed-work.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-stale-literals.sh`
- `scripts/tests/test-transitional-bootstrap-parity.sh`
- `specs/000-slash-commands/analysis.md`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/a-done-stop-says-the-request-is-not-built.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/implement-stops-below-planned.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/scenarios/target-clear-flag.md`
- `specs/000-slash-commands/spec.md`
- `specs/000-slash-commands/tasks.md`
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
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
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
- `specs/014-reclarify-backedge/analysis.md`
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
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/review.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
- `specs/019-config-decisions/tasks.md`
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
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
- `specs/022-deterministic-runtime/scenarios/parser-nested-list-continuation.md`
- `specs/022-deterministic-runtime/scenarios/parser-walker-conventions.md`
- `specs/022-deterministic-runtime/scenarios/resolve-references-cli-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/routing-ranks-by-claimed-path.md`
- `specs/022-deterministic-runtime/scenarios/runtime-review-019-hardening.md`
- `specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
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
- `specs/025-rule-opt-out/analysis.md`
- `specs/025-rule-opt-out/plan.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/025-rule-opt-out/spec.md`
- `specs/025-rule-opt-out/tasks.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/analysis.md`
- `specs/027-bootstrap-migration-registry/plan.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md`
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
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/033-rule-surface-setting/spec.md`
- `specs/034-performance-backend-rules/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/035-groom-session-target/review.md`
- `specs/036-quality-cross-rules/analysis.md`
- `specs/036-quality-cross-rules/review.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/038-concurrency-backend-rules/review.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/tasks.md`
- `specs/039-reliability-backend-rules/plan.md`
- `specs/039-reliability-backend-rules/review.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/tasks.md`
- `specs/040-configurable-specs-dir/analysis.md`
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
- `specs/043-workflows-sunset/analysis.md`
- `specs/043-workflows-sunset/plan.md`
- `specs/043-workflows-sunset/review.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/044-relocate-constitution-under-govern-directory/plan.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/plan.md`
- `specs/045-decision-state-drift-detection/review.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/046-scenario-open-question-visibility/tasks.md`
- `specs/047-analyze-findings-durability/plan.md`
- `specs/047-analyze-findings-durability/review.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-record-freshness.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-run-durability.md`
- `specs/047-analyze-findings-durability/spec.md`
- `specs/048-govern-acquired-runtime/analysis.md`
- `specs/048-govern-acquired-runtime/data-model.md`
- `specs/048-govern-acquired-runtime/plan.md`
- `specs/048-govern-acquired-runtime/review.md`
- `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
- `specs/048-govern-acquired-runtime/scenarios/pin-is-readable-when-acquisition-needs-it.md`
- `specs/048-govern-acquired-runtime/scenarios/pointer-follows-the-store.md`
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
- `specs/050-constitution/scenarios/a-canonical-source-is-pointed-at-not-copied.md`
- `specs/050-constitution/scenarios/a-decision-is-attributed-to-whoever-made-it.md`
- `specs/050-constitution/scenarios/a-declared-cross-spec-impact-gates-done.md`
- `specs/050-constitution/scenarios/a-hand-off-prompt-carries-the-closing-line.md`
- `specs/050-constitution/scenarios/a-primitive-is-probed-in-a-local-clone.md`
- `specs/050-constitution/scenarios/a-retired-filename-leaves-a-decision-record.md`
- `specs/050-constitution/scenarios/adopter-practices-classified-for-promotion.md`
- `specs/050-constitution/scenarios/artifacts-are-as-short-as-their-required-content.md`
- `specs/050-constitution/scenarios/findings-route-by-scope.md`
- `specs/050-constitution/scenarios/knowledge-routes-by-population-not-by-kind.md`
- `specs/050-constitution/scenarios/reports-end-with-the-remaining-work.md`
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
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/data-model.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/review.md`
- `specs/055-shared-constitution/spec.md`
- `specs/055-shared-constitution/tasks.md`
- `specs/056-bootstrap-archive-boundary-split/analysis.md`
- `specs/056-bootstrap-archive-boundary-split/plan.md`
- `specs/056-bootstrap-archive-boundary-split/review.md`
- `specs/056-bootstrap-archive-boundary-split/scenarios/the-walker-places-every-archive-half-section.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/056-bootstrap-archive-boundary-split/tasks.md`
- `specs/057-analyze-artifact-and-record-relocation/analysis.md`
- `specs/057-analyze-artifact-and-record-relocation/data-model.md`
- `specs/057-analyze-artifact-and-record-relocation/plan.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/review.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/analysis.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/scenarios/rule-judging-runs-from-repo-scripts.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/review.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/analysis.md`
- `specs/064-pi-host-support/plan.md`
- `specs/064-pi-host-support/scenarios/the-bridge-closes-its-server-at-shutdown.md`
- `specs/064-pi-host-support/spec.md`
- `specs/064-pi-host-support/tasks.md`
- `specs/065-configurable-source-repository/plan.md`
- `specs/065-configurable-source-repository/spec.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-commit-after-the-scope-was-resolved-refuses-the-write.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-multi-number-renumber-is-one-rewrite.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-renamed-file-contributes-its-rewrites.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-review-states-what-it-read.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-supplied-summary-carries-the-loops-account.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-base-includes-the-transition-commit.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-staleness-on-done-specs.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/scope-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-cross-spec-impact-gate.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/review.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/review.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/068-api-backend-rules/tasks.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/tasks.md`
- `specs/070-performance-frontend-rules/analysis.md`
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
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/tasks.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/077-security-cross-rules/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/research.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/082-rule-assessments-converge-across-runs/data-model.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/082-rule-assessments-converge-across-runs/tasks.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/review.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/review-owed-on-a-done-spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/uncommitted-paths-in-another-specs-directory.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/tasks.md`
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
- `specs/inbox.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

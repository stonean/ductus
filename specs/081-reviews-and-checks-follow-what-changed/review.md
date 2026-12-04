---
spec: 081-reviews-and-checks-follow-what-changed
last-run: 2026-12-04T03:05:21Z
reviewed-against: 728534f6b5f6fe56a1fc10c978db5c2ef57e9d28
diff-base: c906f7e4123e1e6efe82609c2d87041e42cd473c
must-violations: 0
should-violations: 0
low-confidence: 2
examined: 21
scope: 21
unread: []
excluded: 2
contract-breaks: 0
skipped-passes: []
fix-rounds: 2
re-reads: 2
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
  fixed: 10
  deferred: 0
  waived: 26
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
  - key: bug — body-path-existence reads a transition marker inside the cited path's own name (`scripts/remove-old.sh`) as a non-assertion and skips the line, so a stale citation of such a path is never flagged — `runtime/src/primitives/check_artifacts.rs`
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: matching markers over the whole line, code spans included, is 067's and 045's recorded behavior, so the fix is a change to it and not mechanical; the line is recorded as a `not-a-live-claim` skip, never hidden"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: convention — `write_atomic_bytes` and `write_new_atomic` repeat the stage-a-tempfile sequence, differing only in how they persist — `runtime/src/primitives/mod.rs`
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: extracting a helper is a refactor of 022's write path adding no behavior"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: other — `apply_substitutions`' doc, its test's name and 022's apply-manifest scenario say substitution is non-recursive, while the code applies keys in order to the running text, so a value naming a later key's placeholder is substituted again, as the test pins — `runtime/src/primitives/apply_manifest.rs`
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: which side is right is 022's contract decision, not a mechanical edit; the trigger, a project description naming `{project}`, is improbable, and 081 changed neither"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: other — `report_unwritable`, `report_refused` and `report_refused_sizes` repeat `io::warn`'s drop-on-failure stderr write — `runtime/src/main.rs`
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: a refactor of 067's and 087's reporters adding no behavior"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: other — `apply-manifest`'s `run` counts actions through a match whose catch-all no action reaches, so a seventh action would go uncounted — `runtime/src/primitives/apply_manifest.rs`
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: the arm is what lets a match on `&str` compile, and `process_entry` returns only the six constants; an enum is a refactor of 022's apply-manifest adding no behavior"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: convention — `AGENTS.md`'s sentence on 083's ownership of commit attribution reads (adopted by the operator, 2026-12-03), where §recommendations words an adopted recommendation as the agent's recommendation, adopted by the operator, DATE — `AGENTS.md`
    outcome: waived
    reason: the full wording takes AGENTS.md 17 bytes past `scripts/lint-governing-size.sh`'s 39,000-byte ceiling, so the fix needs a cut elsewhere, a judgment and not mechanical; 083's Resolved Question records the full attribution, and 083's session owns the sentence
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: perf — the installer procedure, 169,725 bytes that every `/ductus` run loads, carries decision history git keeps (an incident account, run IDs, a placeholder history) — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: trimming the installer's claims is a judgment for the bootstrap specs, not mechanical, and the window did not grow it"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: convention — M175 and M176 inject a hand copy of `judge_names` older than its protected-file checks, so each mutant removes more than its name says — `scripts/mutation/destination-checks.py`
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: the intended test still kills both, run in a clone this run, so the list proves what it names; refreshing 022's mutant text changes no verdict"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: other — 41 of `destination-checks.py`'s 159 mutations repeat a runtime helper as a string literal, 48% of the file — `scripts/mutation/destination-checks.py`
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: `run.py` reads literals only, by design; a shared helper table is a change to the mutation-list format adding no behavior"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: convention — `**` in an exempt or plan entry matches one or more path segments, never none, so `src/**/*.rs` does not name `src/a.rs` — `runtime/src/primitives/compute_review_scope.rs`
    outcome: waived
    reason: "`docs/configuration.md` states `**` matches across segments, the direction keeps a path reviewed, never skipped, and the matcher is 079's plan matcher, which 081's Resolved Question adopted for AC16"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: other — the blob-to-frontmatter read and the `spec.md` status read each repeat in `compute_review_scope.rs` — `runtime/src/primitives/compute_review_scope.rs`
    outcome: waived
    reason: "an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: a refactor across 066's, 079's and 084's helpers adding no behavior"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: perf — `compute` runs two working-tree diffs that each scan untracked files — `runtime/src/primitives/compute_review_scope.rs`
    outcome: waived
    reason: "no measured cost: the part measured nothing, and the scan is over the operator's own work tree once per call"
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: other — 081's spec states the ending-configuration counting rule in Edge Cases alone, not in AC15, AC16 or a Resolved Question — `specs/081-reviews-and-checks-follow-what-changed/spec.md`
    outcome: waived
    reason: Edge Cases is where the spec states the rule, with the decision attributed there; AC15 and AC16 hold as written, and a criterion for it would add a requirement nobody asked for
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: other — the 0.42.0 Removed entry gives the tool count as 71 → 69, where the tags' `runtime-tools.txt` lists 54 → 53, `check-step-references` having joined unlisted — `runtime/CHANGELOG.md`
    outcome: waived
    reason: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entry is history and changes no behavior
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: other — the 0.46.0 Added entry says only the first half of the write-analysis record and its gate left a trace before it, though 0.44.0 shipped both — `runtime/CHANGELOG.md`
    outcome: waived
    reason: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entry is history and changes no behavior
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
  - key: other — the 0.60.0 Changed entry says the release ships 310 rules, the count at `79cd59a3`, where `ductus-v0.60.0` ships 308 after the same release's Removed entry — `runtime/CHANGELOG.md`
    outcome: waived
    reason: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entry is history and changes no behavior
    decided-at: 2026-12-04T03:05:21Z
    decided-by: rule
---

# Review — 081-reviews-and-checks-follow-what-changed

## Summary

Reviewed 081's change since its last review ended at `c906f7e4` (`base-source: last-review`), read at `728534f6` with this run's fixes uncommitted: `728534f6`'s `LeftOut::prefer` (the owner's decision on a path commits' trees leave out differently), `AGENTS.md` as 083's `7bf94773` and `ee10ad83` left it, 081's `analysis.md` from `bc7b3197`, and the 13 entries the last record left unread. Read depth was the agent's recommendation, adopted by the operator, 2026-12-03: all 21 entries whole, divided among 13 passes parts (`runtime/CHANGELOG.md` over three, `runtime/src/schema/primitives.rs` over two), each running all five passes over all five loaded rule files read to their last line (232,248 bytes), so `examined` is 21 of 21 and `unread` is empty; two criteria parts judged every criterion. Within those whole reads, what went unchecked: of `runtime/src/schema/descriptions.rs`'s 60 descriptions, three (`COMPUTE_REVIEW_SCOPE`, `CHECK_UNREVIEWED_CODE`, `DISCOVER_RULE_FILES`) were checked against code; the changelog's released entries were checked against tags only where a count could be, and none before 0.28.0; the parts reading `compute_review_scope.rs`, `main.rs` and `apply_manifest.rs` were refused a fixture shell and judged by reading; one changelog part did not read the review reference's pass sections; of the two mutation lists' 459 mutants, M175 and M176 were run and every anchor checked. `728534f6`'s own mutants, M63 to M66, were run in a clone and each killed. No MUST or SHOULD finding; two low-confidence SHOULDs in `check_artifacts.rs`, on 067's and 045's code. Ten observations were chores fixed in the run, all documentation: the result field docs, `docs/configuration.md` and `COMPUTE_REVIEW_SCOPE`, which `728534f6`'s sweep or an earlier change left stale, and doc drift in other specs' code; 16 were waived by the rule and ten matched stored decisions; none is a broken contract. The whole `cargo test` passed on the fixed tree, 4,310 tests with 2 ignored; its first run failed one, `no_primitive_description_states_a_bounded_lists_emptiness_by_the_list`, on this run's own wording of a lists-file doc, which the second fix round restated by the count. All 16 criteria were judged met, AC9 to AC16 by both criteria parts, driven on fixtures with the release binary built from `728534f6` and by their unit tests. The reuse pass read `specs/system.md`; no `specs/errors.md` exists. Out of scope and recorded nowhere: 084's `data-model.md` rows for `installed-path-count` and `exempt-paths`, and 022's `plan.md` count of the writers the destination check covers, carry claims this run fixed in the code; `scripts/audit/run-all.sh`'s header names Family 3's gap and not Family 19's; `scripts/mutation/run.py` reads a filter that matches no test as survived; `runtime/src/host.rs` keeps two config-directory literals, a stored decision; and 079's Resolved Question on attribution still sends a multi-spec commit's unplanned path to the spec named first.

2 fix round(s): 2 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 4 commits in the window left a path to no spec.

16 of 16 acceptance criteria judged met.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

*None.*

## Low-confidence findings

### LOW-CONFIDENCE: QUAL-CLAIM-001 — A spec with scenarios and no tasks.md reads clean with no scenario-consistency skip

- **File**: `runtime/src/primitives/check_artifacts.rs:825-827`
- **Site**: check_scenario_consistency
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*.
- **Finding**: When tasks.md is absent the function returns before examining any scenario and records nothing, so at draft or clarified status the result is clean with an empty skipped list over scenarios the family never examined; its other branch, an unreadable history, records a no-readable-state skip per scenario. 067's scenario scenario-consistency-reads-tasks-history says the family does not run without tasks.md, so the silence is documented, hence low confidence.
- **Auto-fixable**: no
- **Suggested fix**: Record a scenario-consistency no-readable-state skip per scenario when tasks.md is absent, and change 067's scenario text in the same edit.

### LOW-CONFIDENCE: QUAL-TEST-001 — The test's prose carries no tell and its fixture changes no section, so it passes whatever the family does with a changed section

- **File**: `runtime/src/primitives/check_artifacts.rs:5038-5049`
- **Site**: a_changed_section_behind_a_working_link_is_not_flagged
- **Rule**: A test SHOULD fail when the behavior it names is removed or broken. A test that passes whether or not the code under test behaves as named SHOULD NOT be added or counted as coverage.
- **Finding**: The sentence 'See the note in [tasks](tasks.md) about the retry budget.' holds none of the six tells and seed_for_drift changes no cited section, so the family's tell-free path and a section-checking one give the same empty result. The test records a non-goal, an absence no implementation can remove, hence low confidence.
- **Auto-fixable**: no
- **Suggested fix**: Give the prose a tell the cited file's state would contradict were the section read, so the test separates the non-goal from a section check.

## Waived findings

*None.*

## Deferred findings

*None.*

## Acceptance criteria

- AC1 — met: compute_review_scope.rs compute's owed rule over is_project_artifact and the criteria check; tests a_reopening_that_changed_code_owes_a_review_and_a_contract_edit_does_not and an_artifact_only_window_owes_a_review_while_a_criterion_is_unjudged pass; driven: scenario, data model, AGENTS.md, CLAUDE.md and .ductus edits owe no review, src/code.rs and an unticked or unjudged criterion owe one before done
- AC2 — met: check_review_gate.rs: driven, a contract-only window blocks at not-analyzed with no review check, and adding src/code.rs blocks at review-owed naming it; no review-is-stale check remains in runtime/src
- AC3 — met: check-review-freshness is no subcommand and absent from --help; scripts/audit/run-all.sh goes from Family 18 to 20; RETIRED_ALLOW in merge_permissions.rs holds its entry, and merge-permissions --revoke and --canonical each removed it when driven
- AC4 — met: framework/constitution.md's grounding rule 'Pick a change's checks by its blast radius' states review for code and analyze for the artifacts; framework/reference/review.md says a contract edit owes an analysis and stales no review
- AC5 — met: specs/079-review-and-analysis-work-converges/spec.md holds the signpost to 081, the Resolved Questions on scenario edits and on attribution citing 081, and AC6's clauses for a named and a multi-spec commit
- AC6 — met: runtime.yml's paths hold no artifact path but the data model a test reads; framework-checks.yml and generators.yml key runtime-cache on Cargo.lock, Cargo.toml, rust-toolchain.toml and runtime/src/** and echo the miss line; artifact-only pushes ee10ad83 and bc7b3197 rebuilt in 0-4 s from cache and runtime.yml did not run
- AC7 — met: 081's behavior lives in the runtime (compute_review_scope.rs, code_rule.rs, installed_paths.rs, check_unreviewed_code.rs, check_review_gate.rs), the constitution, the review reference, the installer and the Unreleased entry; the cache key is this repository's own CI
- AC8 — met: is_project_artifact with the configured root; tests a_configured_spec_root_is_the_artifact_root and a_subdirectory_project_reads_its_artifacts_from_the_project_root pass; driven with specs-root reqs and with a project in a subdirectory
- AC9 — met: compute_review_scope.rs named-commit attribution; tests a_named_commits_code_goes_to_every_spec_it_names and a_spec_claiming_a_named_commit_only_by_its_directory_reviews_only_that_directory pass; driven: a feat(001) or fix(002) commit's code goes to the named spec, and the spec claiming it by directory reads that directory only
- AC10 — met: split_changes and commit_attribution.rs; tests a_code_commit_naming_no_spec_leaves_an_open_specs_scope and a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects pass; driven: an unnamed commit's unplanned path leaves both specs' scope into excluded (commits-unclaimed 1) and its planned path goes to that plan's spec
- AC11 — met: COMPUTE_REVIEW_SCOPE states the three claims, the plan rule, the project record, the artifact set and the AC15 and AC16 classes with the prefer rule; framework/reference/review.md §Window and coverage states the attribution rule and the artifact set
- AC12 — met: write_review.rs render_unread and refuse_unread_outside_the_scope; tests unread_is_written_whenever_the_run_states_it and an_unread_entry_outside_the_scope_is_refused pass; framework/commands/review.md step 11 passes unread, and the constitution's record table and 020's and 066's data models list it
- AC13 — met: test another_specs_record_neither_keeps_nor_credits_an_unclaimed_path passes; driven: a path in no plan, named by no subject and touching no spec directory, leaves every open spec's scope into excluded and owes them no review
- AC14 — met: another_specs_record_neither_keeps_nor_credits_an_unclaimed_path loops over the four records the criterion lists (unread naming the path, unread empty, skipped passes, no unread), asserting excluded and not in scope, and passes
- AC15 — met: installed_paths.rs is_installer_written over SHARED, CLAUDE_STYLE, PI and AGENT_LAYOUTS with pinned_match; tests the_set_is_the_manifests_update_destinations, a_pinned_hook_stays_code and a_deleted_installer_path_owes_no_review pass; driven on both primitives: unpinned installer paths left out and counted, others and pinned ones code, each commit judged by its own tree; check_unreviewed_code.rs's module doc names its four working-tree inputs
- AC16 — met: code_rule.rs exempt_entries, classify and LeftOut with MIN_REASON_LEN 16; tests each_malformed_entry_halts_naming_the_entry_the_field_and_the_file, a_pin_or_an_entry_added_after_a_commit_reaches_none_of_its_paths, prefer_moves_a_path_to_the_ending_rules_class_or_entry and both call sites' a_path_trees_leave_out_differently tests pass; driven on both primitives, a path two trees exempt differently counted once under the ending configuration's entry

## Observations

- convention — the field docs of `installed-path-count` and `exempt-paths` on both results, and `ExemptPathCount`'s `count`, did not say that a path commits' trees leave out differently is counted under the ending configuration's class or entry (728534f6's sweep missed them) — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — `docs/configuration.md`'s `[[review.exempt-paths]]` paragraph named only a path two entries exempt, not one a commit's tree left out as installer-written and another's by an entry, which `LeftOut::prefer` also moves — `docs/configuration.md` — **fixed** (decided by the rule)
- convention — `compute`'s `# Errors` doc omitted `ShallowHistory`, `Toml`, `InvalidExemptPath` and the error `criterion_verdicts::owing_in` returns — `runtime/src/primitives/compute_review_scope.rs` — **fixed** (decided by the rule)
- convention — COMPUTE_REVIEW_SCOPE said what the scope leaves out is in excluded, and `ReviewScope::left_out` called its paths changed ones, though a brought path, a held file or a plan entry AC15 or AC16 leaves out is in neither list, as the result's field doc says — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention — two checks in `check_artifacts.rs` are both labelled (d3), and `check_text_families`' doc omits the line-number citations family it runs — `runtime/src/primitives/check_artifacts.rs` — **fixed** (decided by the rule)
- convention — `CheckReviewGateResult`'s doc named two of the three lists the file form moves, omitting `analyze-stale-paths` — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — `bound`'s doc and `DiscoverRuleFilesResult`'s `lists-file` doc named only `reusable` and `judge` of the five verdict lists the file form moves — `runtime/src/primitives/discover_rule_files.rs` — **fixed** (decided by the rule)
- convention — DISCOVER_RULE_FILES named `selected` twice in its file-form sentence, and its `absent at zero` read as every count's though it is `unreadable-count`'s alone — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention — `host_config.rs`'s module doc counted six writers through the destination check, omitting `merge-status-hook`'s `check_no_protected` — `runtime/src/primitives/host_config.rs` — **fixed** (decided by the rule)
- convention — `main.rs`'s `gate-confirm` arm said the MCP surface is wired up in task 6, a point-in-time claim the server's `gate_confirm` long since made false — `runtime/src/main.rs` — **fixed** (decided by the rule)
- bug — body-path-existence reads a transition marker inside the cited path's own name (`scripts/remove-old.sh`) as a non-assertion and skips the line, so a stale citation of such a path is never flagged — `runtime/src/primitives/check_artifacts.rs` — **waived**: an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: matching markers over the whole line, code spans included, is 067's and 045's recorded behavior, so the fix is a change to it and not mechanical; the line is recorded as a `not-a-live-claim` skip, never hidden (decided by the rule)
- convention — `write_atomic_bytes` and `write_new_atomic` repeat the stage-a-tempfile sequence, differing only in how they persist — `runtime/src/primitives/mod.rs` — **waived**: an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: extracting a helper is a refactor of 022's write path adding no behavior (decided by the rule)
- other — `apply_substitutions`' doc, its test's name and 022's apply-manifest scenario say substitution is non-recursive, while the code applies keys in order to the running text, so a value naming a later key's placeholder is substituted again, as the test pins — `runtime/src/primitives/apply_manifest.rs` — **waived**: an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: which side is right is 022's contract decision, not a mechanical edit; the trigger, a project description naming `{project}`, is improbable, and 081 changed neither (decided by the rule)
- other — `report_unwritable`, `report_refused` and `report_refused_sizes` repeat `io::warn`'s drop-on-failure stderr write — `runtime/src/main.rs` — **waived**: an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: a refactor of 067's and 087's reporters adding no behavior (decided by the rule)
- other — `apply-manifest`'s `run` counts actions through a match whose catch-all no action reaches, so a seventh action would go uncounted — `runtime/src/primitives/apply_manifest.rs` — **waived**: an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: the arm is what lets a match on `&str` compile, and `process_entry` returns only the six constants; an enum is a refactor of 022's apply-manifest adding no behavior (decided by the rule)
- convention — `AGENTS.md`'s sentence on 083's ownership of commit attribution reads (adopted by the operator, 2026-12-03), where §recommendations words an adopted recommendation as the agent's recommendation, adopted by the operator, DATE — `AGENTS.md` — **waived**: the full wording takes AGENTS.md 17 bytes past `scripts/lint-governing-size.sh`'s 39,000-byte ceiling, so the fix needs a cut elsewhere, a judgment and not mechanical; 083's Resolved Question records the full attribution, and 083's session owns the sentence (decided by the rule)
- perf — the installer procedure, 169,725 bytes that every `/ductus` run loads, carries decision history git keeps (an incident account, run IDs, a placeholder history) — `framework/bootstrap/ductus.md` — **waived**: an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: trimming the installer's claims is a judgment for the bootstrap specs, not mechanical, and the window did not grow it (decided by the rule)
- convention — M175 and M176 inject a hand copy of `judge_names` older than its protected-file checks, so each mutant removes more than its name says — `scripts/mutation/destination-checks.py` — **waived**: an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: the intended test still kills both, run in a clone this run, so the list proves what it names; refreshing 022's mutant text changes no verdict (decided by the rule)
- other — 41 of `destination-checks.py`'s 159 mutations repeat a runtime helper as a string literal, 48% of the file — `scripts/mutation/destination-checks.py` — **waived**: an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: `run.py` reads literals only, by design; a shared helper table is a change to the mutation-list format adding no behavior (decided by the rule)
- convention — `**` in an exempt or plan entry matches one or more path segments, never none, so `src/**/*.rs` does not name `src/a.rs` — `runtime/src/primitives/compute_review_scope.rs` — **waived**: `docs/configuration.md` states `**` matches across segments, the direction keeps a path reviewed, never skipped, and the matcher is 079's plan matcher, which 081's Resolved Question adopted for AC16 (decided by the rule)
- other — the blob-to-frontmatter read and the `spec.md` status read each repeat in `compute_review_scope.rs` — `runtime/src/primitives/compute_review_scope.rs` — **waived**: an observation about the pipeline's own machinery made while reviewing framework work, waived per AGENTS.md: a refactor across 066's, 079's and 084's helpers adding no behavior (decided by the rule)
- perf — `compute` runs two working-tree diffs that each scan untracked files — `runtime/src/primitives/compute_review_scope.rs` — **waived**: no measured cost: the part measured nothing, and the scan is over the operator's own work tree once per call (decided by the rule)
- other — 081's spec states the ending-configuration counting rule in Edge Cases alone, not in AC15, AC16 or a Resolved Question — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **waived**: Edge Cases is where the spec states the rule, with the decision attributed there; AC15 and AC16 hold as written, and a criterion for it would add a requirement nobody asked for (decided by the rule)
- other — the 0.42.0 Removed entry gives the tool count as 71 → 69, where the tags' `runtime-tools.txt` lists 54 → 53, `check-step-references` having joined unlisted — `runtime/CHANGELOG.md` — **waived**: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entry is history and changes no behavior (decided by the rule)
- other — the 0.46.0 Added entry says only the first half of the write-analysis record and its gate left a trace before it, though 0.44.0 shipped both — `runtime/CHANGELOG.md` — **waived**: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entry is history and changes no behavior (decided by the rule)
- other — the 0.60.0 Changed entry says the release ships 310 rules, the count at `79cd59a3`, where `ductus-v0.60.0` ships 308 after the same release's Removed entry — `runtime/CHANGELOG.md` — **waived**: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entry is history and changes no behavior (decided by the rule)
- other — a credited path the window deleted stays in `deleted` and is not listed in `excluded` — `runtime/src/primitives/compute_review_scope.rs` — **waived**: A deletion has nothing to read and was never listed in `excluded` under 079 either; the gate's answer (no review owed) is the one AC13 asks for, so only the sentence's reach is loose. Observation about the pipeline's machinery, not a break of what the criterion protects. (decided by the rule)
- other — no test pins `--unread-json` hydration or that a run's two writes carry one `unread` — `runtime/src/main.rs` — **waived**: verified by driving the built binary; the sibling write-review flags have no hydration test either, so a pin here is a new test surface, not a fix to 081's code (decided by the rule)
- other — `LeftOut::keeps` tests `is_project_artifact` before `classify` tests it again — `runtime/src/primitives/code_rule.rs` — **waived**: no behavior or measurable cost; the early test only says an artifact is never noted (decided by the rule)
- other — the commit adding a pin or an exempt entry is judged by its own tree, so it can leave its own paths out — `runtime/src/primitives/code_rule.rs` — **waived**: spec 081's Edge Cases record this as decided: an entry reaches no commit before its own (decided by the rule)
- other — `CodeRule::at_tree` names an unknown key against the working tree's configuration path, whatever tree it came from — `runtime/src/primitives/code_rule.rs` — **waived**: chosen so a key both hold is named once; the code comment states it, and the warning still names the key and the file name (decided by the rule)
- other — a path an in-progress sibling's share holds is dropped before it is noted, so the check's `installed-path-count` can be smaller than compute-review-scope's — `runtime/src/primitives/check_unreviewed_code.rs` — **waived**: each result counts what it left out by AC15; a path a sibling's gate reviews is not left out by this check (decided by the rule)
- other — an exempt entry's `path` holding ` was not examined: ` would match the CI step's second `sed` pattern — `runtime/src/main.rs` — **waived**: no project writes such a path; the effect would be one extra annotation line in a CI log (decided by the rule)
- other — `leave_out`, `divide` and `records_hand_on` pass positional tuples where a named struct would read plainer — `runtime/src/primitives/compute_review_scope.rs` — **waived**: the module's existing style; a struct adds no behavior (decided by the rule)
- other — 081's `analysis.md` predates 728534f6's edits to the spec and plan, so its digests are stale — `specs/081-reviews-and-checks-follow-what-changed/analysis.md` — **waived**: `/ductus:analyze` regenerates the record after this review, as the gate requires (decided by the rule)
- convention — 081's plan Affected Files omits files its commits changed, `host_config.rs` among them — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **waived**: the plan template says the table need not be exhaustive, and each of those commits names 081, which attributes the files (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`

## Unexamined governance

*None.*

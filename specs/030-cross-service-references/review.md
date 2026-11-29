---
spec: 030-cross-service-references
last-run: 2026-11-29T04:19:34Z
reviewed-against: 864c6dc62150863385b368c804bc993321af3f5a
diff-base: c90666c674c15432db5c5b8ad59789f6f7e2cb09
must-violations: 0
should-violations: 1
low-confidence: 0
examined: 26
scope: 32
unread:
  - runtime/CHANGELOG.md
  - runtime/src/schema/primitives.rs
  - runtime/src/primitives/mod.rs
  - runtime/src/interpreter/mod.rs
  - runtime/src/schema/descriptions.rs
  - runtime/src/main.rs
excluded: 0
contract-breaks: 2
open-findings:
  - runtime/src/primitives/derive_references.rs
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 08359dc480199a43ec7b1e78875f39d61adf343fd2ac155cd20418c5394c15a1
  scenarios/malformed-and-scenario-links-are-reported.md: b62cc75a8420737616b0a95507360c422bf59a8f9d890db764ab4f6f56825de8
  scenarios/referenced-service-spec-root.md: cdaaf08b56019e111993367e071ac67efb84524d5a4e784700e8d099572933f3
  scenarios/registration-writes-through-a-primitive.md: b13f9c155b491f0b5b25e2a87efce7841e676f205f1ca2f5d28496d0176ae388
  scenarios/unreachable-services-keep-their-entries.md: 684b5db02d1c521c0456a66f68e6ed9789c778e248e44602545c2a474daa67e3
criteria-judged: 12
criteria-met: 8
criteria-not-met:
  - AC4
  - AC6
  - AC7
  - AC8
criteria-verdicts:
  - label: AC1
    digest: a71467b49d379fe3fda8e1fc696eb48ca8509c15cd67fb3711ee9fb5ceae63d0
  - label: AC2
    digest: 85607e939112af4b6c13c20a68ec6085e5e89f3702640524e5f95e1cf9708ae4
  - label: AC3
    digest: 02147e0835c5ed21b9c1858b07331015378f73a1aac22b8e6d2512684a770863
  - label: AC5
    digest: fc7e3240150b48c0306be7fa18722056a19d3b62b47f96d624c0b1423ae1d443
  - label: AC9
    digest: 81435b0041d2daa3e7efef991a8b65e0b5887f68b4101a67ec72885c4e12ca50
  - label: AC10
    digest: ab824866eab165cbcee9704b70678d43476e03f4c633d22849d13e197d102903
  - label: AC11
    digest: 1d2a5e2b68edcb9f7332acfe34d57c834c0f3d1614af3cbbaf0abad07336d0f4
  - label: AC12
    digest: d44a0eec3239c8256baf936dd4aeb6df9adfa797b4b4cfefe7faca186448020b
blocking: true
dispositions:
  fixed: 7
  deferred: 2
  waived: 4
  undispositioned: 0
decisions:
  - key: "other — round 1's re-read (NOTE): under `--all` step 13 runs per feature, so one duplicated repo is reported once per spec whose references resolve through the registry — `framework/commands/analyze.md`"
    outcome: waived
    reason: each spec's analysis is its own record, and the duplicate bears on every spec resolving a reference through that registry; the finding is advisory, and one registry edit clears every record
    decided-at: 2026-11-08T00:25:23Z
    decided-by: rule
  - key: "other — round 1's re-read (NOTE): step 13 is skipped for a spec declaring no references, so a duplicated repo is reported only through a spec that has some — `framework/commands/analyze.md`"
    outcome: waived
    reason: with no reference nothing resolves through either alias, so the silent choice the finding names cannot occur; the data model and docs state what resolution reports, which holds
    decided-at: 2026-11-08T00:25:23Z
    decided-by: rule
  - key: "other — round 2's re-read (NOTE): `normalize_repo` trims every trailing `/` before one `.git`, so `a trailing /`, as `link.md`, the data model, the description and the reference say, under-describes a URL ending `//` — `framework/commands/link.md`"
    outcome: waived
    reason: contrived input; `normalize_repo`'s doc comment states it exactly, and editing four copies for a `//` URL would start another round for no registry a person writes
    decided-at: 2026-11-08T00:25:23Z
    decided-by: rule
  - key: "other — round 1's re-read (NOTE): `/link --list` reads the registry with host file tools and would list a hand-edited empty path as resolving, since it resolves to this repository — `framework/commands/link.md`"
    outcome: waived
    reason: only a hand edit writes an empty path now that `/link` rejects one, and every runtime reader halts naming it on the next command, so the listing's line cannot stand unnoticed
    decided-at: 2026-11-08T01:17:41Z
    decided-by: rule
  - key: "security: `register-service` accepts a repo URL carrying userinfo credentials (`https://user:token@host/…`) and writes it verbatim to the committed config, echoing it in its `block` — `runtime/src/primitives/register_service.rs`"
    outcome: waived
    reason: the URL is the operator's own answer, written to their own project config and never fetched; refusing or warning on userinfo is a new validation rule for a scenario, not a chore
    decided-at: 2026-11-28T18:35:39Z
    decided-by: rule
  - key: "convention: `validate_repo` hand-rolls the scheme-and-host split `constitutions::is_url_shaped` makes through `reqwest::Url::parse`, and the two disagree on `https:///acme/gov` and `https://:8080/g` — `runtime/src/primitives/register_service.rs`"
    outcome: waived
    reason: the scenario states register-service's own repo rule (a scheme, `://` and a host); the inputs on which the two disagree name no repository an operator registers, and adopting the shared parse changes which URLs `/link` accepts, a requirement change rather than a chore
    decided-at: 2026-11-28T18:35:39Z
    decided-by: rule
  - key: "bug: `link.md` step 2 says to re-prompt the field on a refusal, and names no handling for the refusals no re-prompt fixes: a config that does not parse, cannot take the table, or changed since the read — `framework/commands/link.md`"
    outcome: waived
    reason: each such refusal names the file and its cause and writes nothing, so a host reports it as it reports any primitive's refusal and the `ductus exec` walk halts there; naming a host behavior for it is a requirement change, not a chore
    decided-at: 2026-11-28T18:35:39Z
    decided-by: rule
  - key: "other: `register-service`'s `path` and `created` result fields are read by no step: `link.md` step 3 echoes only `block` and `warnings` — `framework/commands/link.md`"
    outcome: waived
    reason: the result states what the write did for any caller, as the primitive's description says; `link.md` step 3 needs only the block and the warnings, and naming the file there is a new host behavior, not a chore
    decided-at: 2026-11-28T18:35:39Z
    decided-by: rule
  - key: "bug: `derive-references` derives a different `references:` index where it cannot read a registered service's checkout, so the shipped adopter CI's sync check (`derive-references --write` in `framework/templates/ci/adopter-generators.yml`, then a failure on a dirty tree) fails on a runner without the checkout once a contributor with it commits a `target` entry, and a contributor's pre-commit run without it strips that entry, against the scenario `referenced-service-spec-root`'s requirement that the index not depend on who runs it — `runtime/src/primitives/derive_references.rs`"
    outcome: deferred
    target: specs/030-cross-service-references/tasks.md
    task: "18"
    contract-break: true
    decided-at: 2026-11-29T04:19:34Z
    decided-by: andy@stone.dev
  - key: "bug: `strip_branch_ref` drops only a one-segment branch ref, so a link to a registered, reachable service on a ref holding a `/` (`/blob/release/1.2/specs/003-user/spec.md`) derives `service: null` and its scenario link is not harvested, against the data model's `branch-ref` row and the scenario `referenced-service-spec-root`'s *Branch ref unaffected* edge case — `runtime/src/primitives/derive_references.rs`"
    outcome: deferred
    target: specs/030-cross-service-references/tasks.md
    task: "19"
    contract-break: true
    decided-at: 2026-11-29T04:19:34Z
    decided-by: andy@stone.dev
  - key: "other: a link under a wrong root that names a file existing in the checkout is `status-unreadable`, not `broken`, since `classify_target` decides by existence alone, while the scenario gives “since it holds no status” as status-unreadable's reason, which a stray spec outside the root does not meet — `runtime/src/primitives/resolve_references.rs`"
    outcome: waived
    reason: the data model's `status-unreadable` row decides by whether the path exists (another existing file there) and `a_target_that_is_another_existing_file_is_status_unreadable` pins it; calling an existing file outside the spec root broken is a new requirement, a root-membership test, not a chore
    decided-at: 2026-11-29T04:19:34Z
    decided-by: rule
  - key: "bug: `classify_target` tests the target with `Path::exists`, so on a case-insensitive filesystem a link differing from the checkout only in case (`Specs/003-user/spec.md`) is `status-unreadable` there and `broken` on a case-sensitive one — `runtime/src/primitives/resolve_references.rs`"
    outcome: waived
    reason: classification is existence-based as the data model states, the divergence needs a mis-cased link on a case-insensitive filesystem, and an existence test comparing directory entries exactly is a new requirement, not a chore
    decided-at: 2026-11-29T04:19:34Z
    decided-by: rule
  - key: "other: the fixture's `references:` lists the scenario target before the `docs/` one, while `derive-references` would order them lexicographically — `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md`"
    outcome: waived
    reason: the fixture is `resolve-references`' input and its golden pins resolution in index order, which any order exercises; no test derives over it, so reordering it, its list and the golden is churn
    decided-at: 2026-11-29T04:19:34Z
    decided-by: rule
  - key: "perf: `resolve_references_readout` calls `resolve_references::resolve` for every spec, re-walking each feature directory and re-reading `spec.md` and the config that `load_specs` already read — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: predates task 17 (`8b8527d7`), the cost is a few file reads per spec, and avoiding it changes the dashboard payload, which is 022's and 080's, not a chore; no performance rule file is loaded
    decided-at: 2026-11-29T04:19:34Z
    decided-by: rule
  - key: rule QUAL-CLAIM-001 at runtime/src/primitives/derive_references.rs in `compute`
    outcome: deferred
    target: specs/030-cross-service-references/tasks.md
    task: "18"
    covers: 1
    gating: true
    decided-at: 2026-11-29T04:19:34Z
    decided-by: andy@stone.dev
---

# Review — 030-cross-service-references

## Summary

A review of 030's window from `c90666c6` (`--since c90666c6`, the agent's recommendation, adopted by the operator, 2026-11-28), whose code commit is `864c6dc6` (task 17). The default start, `d9332741`, held because `c90666c6`'s record left seven entries unread; the 17 entries the narrower window leaves out are unchanged since `c90666c6`, 15 of them read whole by its passes, `runtime/src/schema/paths.rs` read whole outside its scope, and `review.md` the record this run replaces. Two passes parts, one over the code and one over the governing documents and specs, ran all five passes over the five loaded rule files, read whole (231,962 bytes), and read 26 of the 32 scope entries whole; both re-ran their passes over this run's 30,486-byte fix diff and the new scenario. The six large shared files (`runtime/CHANGELOG.md`, `runtime/src/schema/primitives.rs`, `runtime/src/primitives/mod.rs`, `runtime/src/interpreter/mod.rs`, `runtime/src/schema/descriptions.rs`, `runtime/src/main.rs`) were read only at task 17's change (the agent's recommendation, adopted by the operator, 2026-11-28) and are listed unread: the diff of the CHANGELOG, `primitives.rs` and `descriptions.rs`, with `ResolveReferencesArgs` to `ResolveReferencesResult` and the `DERIVE_REFERENCES` and `RESOLVE_REFERENCES` descriptions whole, while the other three hold no change in the window. `specs/errors.md` does not exist, and `specs/system.md` names no part bearing on this code. One SHOULD, `QUAL-CLAIM-001` at `derive_references.rs` `compute`, deferred to task 18. Thirteen observations: seven fixed, two contract breaks deferred, four waived by the rule. The operator decided four questions, each the agent's recommendation, adopted by the operator, 2026-11-28: the scenario `referenced-service-spec-root`'s index that does not depend on who runs it stands, so `/ductus:amend`'s scenario route recorded the scenario `unreachable-services-keep-their-entries` and task 18, to which the checkout-dependent harvest and the SHOULD are deferred; the spec now quotes the readout's `unknown (service not checked out)` and `unknown (status unreadable)`; AC7 and the Broken-reference bullet now state Q1's definition of a reference; and the slash-bearing branch ref `strip_branch_ref` misreads is deferred to task 19. The criteria step judged all twelve: AC4, AC6, AC7 and AC8 are not met, since a link to a registered service on a branch ref holding a `/` (`release/1.2`) derives `service: null` and resolves `unregistered`, as a fixture the host drove shows, and task 19 holds the fix. The stored deferral to task 17 on `data-model.md` expired, task 17 having fixed it, and the eight other stored decisions are retained, their files outside the window. Recorded nowhere, being out of scope: `framework/commands/analyze.md` says step 13 reads the registry and the checkouts' linked `spec.md` files and nothing else, while `resolve-references` also reads each checkout's `.ductus/config.toml`, which predates the window, and tests a `target` path's existence, which task 17 added.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 2 commits in the window no spec claimed.

8 of 12 acceptance criteria judged met; not met, holding `done`: AC4, AC6, AC7, AC8.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

### SHOULD: QUAL-CLAIM-001 — derive-references reports in sync without naming the specs whose links to a registered service with no readable checkout it could not examine

- **File**: `runtime/src/primitives/derive_references.rs`
- **Site**: compute
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so — a distinct return variant, an accompanying status or guidance field, or a message naming what was not examined — not a bare zero, empty collection, or success string.
- **Finding**: Where a registered service's checkout cannot be read, `load_registry` gives it no spec root and the harvest takes only the `spec.md`-anchored shape, so a scenario, plan, mistyped-file or wrong-root link to it derives no entry; `compute` then returns `drift: false`, and `DeriveReferencesResult` carries `registered-services` but nothing naming the services or specs not examined. The unit tests `a_scenario_link_carries_its_path_after_the_branch_ref` and `an_unreachable_or_unregistered_repo_keeps_the_anchored_rule_and_no_target` show one body deriving two indexes.
- **Auto-fixable**: no
- **Suggested fix**: Task 18 (scenario `unreachable-services-keep-their-entries`): the result names each spec holding a link to a registered service whose checkout the run could not read, with its count.
- **Deferred**: to `specs/030-cross-service-references/tasks.md` task 18

## Low-confidence findings

*None.*

## Waived findings

*None.*

## Deferred findings

*None.*

## Acceptance criteria

- AC1 — met: `runtime/src/primitives/derive_references.rs` `absolute_link_urls`/`reference_of` harvest a standard markdown link by href string only; neither it nor `runtime/src/primitives/resolve_references.rs` opens a network client (std::fs reads of the local checkout); `cargo test --test derive_references_golden` 28 pass.
- AC2 — met: Readers of `references:` in `runtime/src/`: `resolve_references::resolve` (`ConsumerFrontmatter`, the only parser; feeds `resolve-references`, the `dashboard` `resolve_references_readout` and `render-status` display lines, and analyze's Advisory finding) and the writer `derive_references::splice_references`; `rewrite_spec_links` only skips the key; `traverse_deps.rs` and `derive_dependencies.rs` read only `dependencies` (no `references` hit), `check_owed_work.rs` discards frontmatter, and `check_review_gate.rs`/`check_artifacts.rs`/`set_status.rs` have no `references` read, so none gates; `dependencies_frontmatter_is_never_touched` and `relative_sibling_links_are_never_references` pass.
- AC3 — met: `reference_of` is direction-agnostic (any registered/unregistered repo link in any spec body) and nothing enumerates or requires consumers; `runtime/src/primitives/derive_references.rs` harvests only links present in a spec body, tests `unregistered_repo_records_a_null_service`, `registered_service_with_matching_root_agrees` pass.
- AC4 — **not met**: Fails for a registered reference on a branch ref holding a `/`: the probe's `https://github.com/acme/api/blob/release/1.2/specs/003-user/spec.md` derives `service: null` and resolves `unregistered`, no status, because `runtime/src/primitives/derive_references.rs` `strip_branch_ref` drops a one-segment ref only; on `main` it is `ok` with status `done` (`resolve_references::classify`, test `ok_when_registered_reachable_and_status_in_set`); fix is task 19 in `specs/030-cross-service-references/tasks.md`.
- AC5 — met: `classify` returns `ReferenceOutcome::Unregistered` for a null or unknown alias without any read; `unregistered_when_service_is_null`/`unregistered_when_alias_absent_from_registry` pass; the dashboard line `— status not attempted (unregistered; run /ductus:link ...)` is informational and `framework/reference/analyze.md` §Cross-service references lists it as not a finding.
- AC6 — **not met**: Fails for a registered, not-checked-out reference on `release/1.2`: the probe's `web` link derives `service: null` and resolves `unregistered`, never `unknown (service not checked out)` (`strip_branch_ref` in `runtime/src/primitives/derive_references.rs`); on `main` it is `not-checked-out` and `reference_line` prints the criterion's string (tests `a_reference_to_a_service_not_checked_out_reads_unknown`, `not_checked_out_when_path_missing`); fix is task 19.
- AC7 — **not met**: Fails for a registered, reachable wrong-root link on `release/1.2`: the probe's `docs/003-user/spec.md` link derives no entry for `api` and no broken-reference finding is possible (`strip_branch_ref` in `runtime/src/primitives/derive_references.rs`); on `main` it is `broken` (`resolve_references::classify_target`, tests `reachable_checkout_harvests_the_wrong_root_segment_with_a_target`, `a_target_that_does_not_exist_is_broken`); fix is task 19, and task 18 also lets a run without the checkout strip the committed `target` entry.
- AC8 — **not met**: Fails for a scenario link on `release/1.2`: the probe's `specs/003-user/scenarios/edge.md` link is not harvested, so it gets no status line (`strip_branch_ref` in `runtime/src/primitives/derive_references.rs`); on `main` it is `status-unreadable` and prints `unknown (status unreadable)` (`resolve_references::classify_target`, test `a_target_that_is_another_existing_file_is_status_unreadable`); fix is task 19, and task 18 also lets a run without the checkout strip the committed entry.
- AC9 — met: `derive_references::splice_references`/`build_block` regenerate the frontmatter `references:` block from body links, separate from `dependencies:`, and `a_second_run_is_a_no_op`, `a_stale_block_is_removed_when_the_last_link_goes`, `dependencies_frontmatter_is_never_touched` pass; `data-model.md` states it is derived and never hand-authored.
- AC10 — met: `runtime/tests/golden/cross-service-basic.jsonl` (5 records, all outcomes) is pinned by `runtime/tests/cross_service.rs`, `runtime/tests/derive_references_golden.rs` pins `derive-references`' output over 28 tests (all pass), both primitives are listed in `framework/runtime-tools.txt`, no shell generator remains under `scripts/`, and `.github/workflows/runtime-acquisition.yml` fetches, verifies the sha256 sidecar, installs and executes the binary on four targets, failing on any miss; the workflow itself was read, not run.
- AC11 — met: `runtime/src/primitives/check_owed_work.rs` `spec_owed`/`judge` call `split_frontmatter`, drop the frontmatter (`_frontmatter`) and pass only body and `tasks.md` to `owed_work`, so a link or a `references:` change can owe no work; `check_owed_work::tests::only_an_added_criterion_or_an_appended_task_makes_a_done_spec_owe_work` (ran: ok) shows prose, scenario, data-model and other-file edits leave `owes` false and only an added criterion or appended task sets it.
- AC12 — met: `resolve_references::load_services` returns `Services::default()` for an absent config and writes nothing (`absent_ductus_toml_makes_named_service_unregistered` passes); `runtime/src/primitives/dashboard.rs` test `rendered_no_target_preamble_table_and_counts` (ran: ok) asserts `!rendered.contains("References:")` for a project with no references.

## Observations

- bug: `derive-references` derives a different `references:` index where it cannot read a registered service's checkout, so the shipped adopter CI's sync check (`derive-references --write` in `framework/templates/ci/adopter-generators.yml`, then a failure on a dirty tree) fails on a runner without the checkout once a contributor with it commits a `target` entry, and a contributor's pre-commit run without it strips that entry, against the scenario `referenced-service-spec-root`'s requirement that the index not depend on who runs it — `runtime/src/primitives/derive_references.rs` (breaks the spec's contract) — **deferred** to `specs/030-cross-service-references/tasks.md` task 18
- bug: `strip_branch_ref` drops only a one-segment branch ref, so a link to a registered, reachable service on a ref holding a `/` (`/blob/release/1.2/specs/003-user/spec.md`) derives `service: null` and its scenario link is not harvested, against the data model's `branch-ref` row and the scenario `referenced-service-spec-root`'s *Branch ref unaffected* edge case — `runtime/src/primitives/derive_references.rs` (breaks the spec's contract) — **deferred** to `specs/030-cross-service-references/tasks.md` task 19
- bug: `reference_line` renders `unknown (service not checked out)` and `unknown (status unreadable)` where the spec's AC6 and AC8, its Behavior and Resolved Questions, and the scenario `referenced-service-spec-root` quoted `unknown — not checked out` and `unknown — status unreadable`, and no test rendered the NotCheckedOut arm; the spec and the scenario now quote the readout (the agent's recommendation, adopted by the operator, 2026-11-28) and `a_reference_to_a_service_not_checked_out_reads_unknown` renders it — `runtime/src/primitives/dashboard.rs` (breaks the spec's contract) — **fixed**
- other: a link under a wrong root that names a file existing in the checkout is `status-unreadable`, not `broken`, since `classify_target` decides by existence alone, while the scenario gives “since it holds no status” as status-unreadable's reason, which a stray spec outside the root does not meet — `runtime/src/primitives/resolve_references.rs` — **waived**: the data model's `status-unreadable` row decides by whether the path exists (another existing file there) and `a_target_that_is_another_existing_file_is_status_unreadable` pins it; calling an existing file outside the spec root broken is a new requirement, a root-membership test, not a chore (decided by the rule)
- bug: `classify_target` tests the target with `Path::exists`, so on a case-insensitive filesystem a link differing from the checkout only in case (`Specs/003-user/spec.md`) is `status-unreadable` there and `broken` on a case-sensitive one — `runtime/src/primitives/resolve_references.rs` — **waived**: classification is existence-based as the data model states, the divergence needs a mis-cased link on a case-insensitive filesystem, and an existence test comparing directory entries exactly is a new requirement, not a chore (decided by the rule)
- convention: task 17 inserted `a_target_is_written_after_spec_and_only_when_present` between the block-form `dependencies:` doc comment and `block_is_inserted_after_a_block_form_dependencies_entry`, so the comment documented the wrong test — `runtime/src/primitives/derive_references.rs` — **fixed** (decided by the rule)
- convention: the module doc said every golden was blessed from `.ductus/scripts/gen-cross-service-refs.sh`, but the six goldens task 17 added or renamed were blessed from the primitive, the script having been retired with `f4c3bbd3` — `runtime/tests/derive_references_golden.rs` — **fixed** (decided by the rule)
- convention: the last Behavior bullet said the interpolated root is safe to splice into the matcher's regex, but `reference_of` compares segments as strings and the Rust matcher never used a regex — `specs/030-cross-service-references/scenarios/referenced-service-spec-root.md` — **fixed** (decided by the rule)
- convention: the Context described the harvest task 17 replaced in the present tense, naming `find_spec_segment`, which no longer exists; it now reads in the past tense, keeping the names as the account of what was fixed — `specs/030-cross-service-references/scenarios/malformed-and-scenario-links-are-reported.md` — **fixed** (decided by the rule)
- other: the fixture's `references:` lists the scenario target before the `docs/` one, while `derive-references` would order them lexicographically — `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md` — **waived**: the fixture is `resolve-references`' input and its golden pins resolution in index order, which any order exercises; no test derives over it, so reordering it, its list and the golden is churn (decided by the rule)
- perf: `resolve_references_readout` calls `resolve_references::resolve` for every spec, re-walking each feature directory and re-reading `spec.md` and the config that `load_specs` already read — `runtime/src/primitives/dashboard.rs` — **waived**: predates task 17 (`8b8527d7`), the cost is a few file reads per spec, and avoiding it changes the dashboard payload, which is 022's and 080's, not a chore; no performance rule file is loaded (decided by the rule)
- convention: the task 17 entry tells an adopter to run `derive-references --dry-run`, a flag the primitive does not have; it is report-only by default — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- convention: the Affected Files table named none of the files task 17 changed outside the spec directory but `derive_references.rs`, `resolve_references.rs`, `primitives.rs`, the constitution and the `cross-service-*.jsonl` goldens — `specs/030-cross-service-references/plan.md` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

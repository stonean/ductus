---
spec: 030-cross-service-references
last-run: 2026-11-29T18:37:00Z
reviewed-against: 864c83230cf04e85ccdff1a77b02b60f903a15d8
diff-base: 00c54be625f2b461115ee49eebed2bf5a1492c66
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 17
scope: 23
unread:
  - runtime/CHANGELOG.md
  - runtime/src/schema/primitives.rs
  - runtime/src/primitives/mod.rs
  - runtime/src/interpreter/mod.rs
  - runtime/src/schema/descriptions.rs
  - runtime/src/main.rs
excluded: 0
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: b740572c415889b731fefbf482f91315fbbcf4fbd8a7867b581a8eeadcb069c6
  scenarios/malformed-and-scenario-links-are-reported.md: c172f4ce6fb2039c127f2a0767b1e289977fafdd4facfc3e5a65d092f1a8f30e
  scenarios/referenced-service-spec-root.md: bc1bdcbfac6d001a4592a20dec35f9976cefa4e17df43ae7eb961bab4283c166
  scenarios/registration-writes-through-a-primitive.md: b13f9c155b491f0b5b25e2a87efce7841e676f205f1ca2f5d28496d0176ae388
  scenarios/unreachable-services-keep-their-entries.md: 859f50743f4ba9a1f0a6cf57b0fc2fa075abb822e0858442d917d4a1c11b775c
criteria-judged: 12
criteria-met: 12
criteria-verdicts:
  - label: AC1
    digest: a71467b49d379fe3fda8e1fc696eb48ca8509c15cd67fb3711ee9fb5ceae63d0
  - label: AC2
    digest: 85607e939112af4b6c13c20a68ec6085e5e89f3702640524e5f95e1cf9708ae4
  - label: AC3
    digest: 02147e0835c5ed21b9c1858b07331015378f73a1aac22b8e6d2512684a770863
  - label: AC4
    digest: be32c69860a655184865e8e9c53018c13277260c8cdfc469da3eb2e9929b988c
  - label: AC5
    digest: fc7e3240150b48c0306be7fa18722056a19d3b62b47f96d624c0b1423ae1d443
  - label: AC6
    digest: e584d53aa21e6b2c017f71300c6411aac7ff70ea2ad937573e14a897919fbd42
  - label: AC7
    digest: 77448331e3843d4de998b9d3a0f15a4603e34aa293af8e0f0c431396d164dba1
  - label: AC8
    digest: b378c63a8c8442eb0a5085889c7aaac075be75f3c6be2795f9edbdf92904faa0
  - label: AC9
    digest: 81435b0041d2daa3e7efef991a8b65e0b5887f68b4101a67ec72885c4e12ca50
  - label: AC10
    digest: ab824866eab165cbcee9704b70678d43476e03f4c633d22849d13e197d102903
  - label: AC11
    digest: 1d2a5e2b68edcb9f7332acfe34d57c834c0f3d1614af3cbbaf0abad07336d0f4
  - label: AC12
    digest: d44a0eec3239c8256baf936dd4aeb6df9adfa797b4b4cfefe7faca186448020b
blocking: false
dispositions:
  fixed: 9
  deferred: 0
  waived: 10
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
  - key: "perf: `compute_between` parses each spec's frontmatter a second time through `held_references` on every run, though the held block is read only for a registered service whose checkout the run cannot read — `runtime/src/primitives/derive_references.rs`"
    outcome: waived
    reason: a report-only run over this repository's 83 specs took 0.037 s, one small YAML parse per spec; skipping the parse changes no result and no performance rule file is loaded, so it is no chore
    decided-at: 2026-11-29T18:28:08Z
    decided-by: rule
  - key: "other: `covers` lets an untargeted held entry cover a link to that spec's directory under any one segment (`…/api/blob/main/wrong/003-user`), so a run without the checkout keeps an entry a run with it drops — `runtime/src/primitives/derive_references.rs`"
    outcome: waived
    reason: the scenario `unreachable-services-keep-their-entries` states that coverage in its first Behavior bullet and the code meets it; the next run reading the checkout reports the drift and drops the entry, and narrowing the rule is a requirement change, not a chore
    decided-at: 2026-11-29T18:28:08Z
    decided-by: rule
  - key: "other: `resolve-references` reads a consumer spec's `spec.md` alone, so a legacy consumer in the single-file `spec-and-plan.md` form, whose block `derive-references` still derives through the shared membership rule, is refused with an I/O error naming the missing `spec.md` — `runtime/src/primitives/resolve_references.rs`"
    outcome: waived
    reason: the single-file form was retired with 023's lightweight-track removal (`dd8f7b41`), `render-status` already reports such a feature as missing its `spec.md`, and the refusal names the file rather than reading as a clean result; reading a retired form as a consumer is a new requirement, not a chore
    decided-at: 2026-11-29T18:28:08Z
    decided-by: rule
  - key: "other — round 1's re-read (NOTE): the `DERIVE_REFERENCES` description says only a checkout's `.ductus/config.toml` `specs-root` is read, though `usable_checkout` now also tests that the root is a directory — `runtime/src/schema/descriptions.rs`"
    outcome: waived
    reason: the sentence names what is read from the uncontained checkout path, for `BE-INPUT-004`, and testing that a directory exists reads no file, as the checkout's own directory test did before the fix; the sentence beside it states the usable-checkout rule
    decided-at: 2026-11-29T18:37:00Z
    decided-by: rule
---

# Review — 030-cross-service-references

## Summary

A review of 030's window from `00c54be6` (`--since 00c54be6`, the agent's recommendation, adopted by the operator, 2026-11-29), whose code commits are tasks 18 to 21 (`adab9430`, `188a808f`, `157a81b1`, `864c8323`). The default start, `d9332741`, held because the fourth record left six entries unread; the 30 entries the narrower window leaves out are unchanged since `00c54be6`, 14 of them read whole by the fourth review's passes and 16 as its Summary accounts for them. Two passes parts, one over the code and one over the governing documents and specs, ran all five passes over the five loaded rule files, read whole (231,962 bytes; the code part showed `security-backend.md` and `security-frontend.md` through pipes that dropped only blank lines, and printed every cut tail again), and both re-ran their passes over this run's 87,120-byte fix diff; a criteria part judged every criterion. The six large shared files were read by 030's code (the agent's recommendation, adopted by the operator, 2026-11-29) and are listed unread: `runtime/CHANGELOG.md`'s `[Unreleased]` section whole, its released history unread as published notes; `runtime/src/schema/primitives.rs`'s derive-references, resolve-references and register-service sections whole; the three 030 descriptions in `runtime/src/schema/descriptions.rs` whole; and each passage naming one of those primitives, with 12 lines of context, in `runtime/src/main.rs`, `runtime/src/primitives/mod.rs` and `runtime/src/interpreter/mod.rs`. The fix's edit to `framework/commands/link.md` brought it and its generated copies `.claude/commands/ductus/link.md` and `.pi/prompts/ductus-link.md` into the scope, each read whole. `specs/errors.md` does not exist, and `specs/system.md` names no part bearing on this code. No MUST or SHOULD finding: the fourth review's `QUAL-CLAIM-001` at `derive_references.rs` `compute` is fixed by `not-examined`. Nineteen observations, nine fixed and ten waived, round 1's NOTE among the waived. Two broke the spec's contract and are fixed in the run: a linked spec holding only `spec-and-plan.md` resolved `broken`, and a registered path that is a directory holding no spec root, an empty one as an uninitialised submodule leaves included, read as a reachable checkout, so every reference resolved `broken` and a `derive-references` run there rewrote the held block. A usable checkout is now a directory holding the spec root its own config names (the agent's recommendation, adopted by the operator, 2026-11-29), in both primitives, the spec's Behavior and Resolved Questions, the data model, plan D3, the guide and `link.md`'s listing line. The criteria step judged AC4, AC7 and AC8 not met at `864c8323` on the `spec-and-plan.md` shape and AC6 on the empty directory, all four met on the fixed tree, driven on `blob/release/1.2`, `-/tree/feature/x` and `blob/main`, and the other eight met. The fix adds four tests and mutants M74 to M78 and re-anchors M29, M30 and M33, all eight killed; the worktree's whole `cargo test --no-fail-fast` passed 4,170 tests. Each of the 14 tests tasks 18 to 21 added fails without its behaviour: 13 are named by a `KILLED` line, and the golden `an_index_derived_with_the_checkout_passes_the_sync_check_without_it` failed under M52's and M48's changes applied by hand. Round 1's re-read, sent back once to read the contract and the edited prose whole, found no MUST or SHOULD. The fourth review's three deferrals to tasks 18 and 19 expired, their issues fixed; six stored decisions matched issues that still fire, and six on files outside the scope are retained. Recorded nowhere, being out of scope: `register-service` still warns only on a path that resolves to no directory, its stated contract, so a directory holding no spec root registers without a warning though it now reads `not-checked-out`; and the pre-commit hooks send `derive-references`' output to `/dev/null`, so a contributor without a checkout never sees `not-examined`.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 4 commits in the window no spec claimed.

12 of 12 acceptance criteria judged met.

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

- AC1 — met: `runtime/src/primitives/derive_references.rs` `absolute_link_urls` and `harvest` read link text only, and `derive_references.rs` and `runtime/src/primitives/resolve_references.rs` hold no network client (grep clean, files read whole); driven on gitlab and github links; `runtime/tests/derive_references_golden.rs` `unregistered_repo_records_a_null_service` and `registered_service_with_matching_root_agrees` (read, run, pass) prove harvesting by link, and no test asserts the absence of a fetch, which the code read shows.
- AC2 — met: every reader of frontmatter `references:` under `runtime/src/` is `resolve_references.rs` `resolve`/`held_entries` (callers: `derive_references.rs` `held_references`, `runtime/src/primitives/dashboard.rs` `resolve_references_readout` for the display, the `resolve-references` entry points in `runtime/src/main.rs` and `runtime/src/mcp/server.rs`) plus `runtime/src/primitives/rewrite_spec_links.rs` which skips the key as derived; `check_review_gate.rs`, `traverse_deps.rs`, `check_owed_work.rs`, `set_status.rs` and `check_artifacts.rs` never read it (grep, and `check_owed_work.rs` drops frontmatter); driven `check-review-gate`, `traverse-deps` and `check-artifacts` on a `done` spec holding `references:` ignored it; `runtime/tests/derive_references_golden.rs` `dependencies_frontmatter_is_never_touched` (read, run, pass) proves `dependencies:` is untouched.
- AC3 — met: `derive_references.rs` `harvest` takes the body links of one spec with no scan of other repos, and a link harvests the same in either direction (driven on an `api` and a `web` link in one spec); no consumer list exists in `resolve_references.rs` `resolve`; the test proving the claim is `runtime/tests/derive_references_golden.rs` `registered_service_with_matching_root_agrees` (read, run, pass), which shows harvesting from the body alone, and there is no test for the negative claims, which the code read shows.
- AC4 — met: driven with this run's fixed binary on `blob/release/1.2`, `-/tree/feature/x` and `blob/main`: `specs/003-user/spec.md` and a spec holding only `spec-and-plan.md` (linked by its file and by its directory, one entry) both resolve `ok`/`done` and `render-status` prints `api/003-user → done`; `runtime/src/primitives/resolve_references.rs` `classify` now reads `SPEC_FILES` (`spec.md`, then `spec-and-plan.md`); proving tests `resolve_references.rs` `a_spec_and_plan_spec_resolves_by_its_own_status` and `ok_when_registered_reachable_and_status_in_set` (read; both pass in this run's whole `cargo test` on the fixed tree, and M74 kills the first).
- AC5 — met: `resolve_references.rs` `classify` returns `Unregistered` before any status read, and `dashboard.rs` `reference_line` renders `status not attempted`; driven on `https://gitlab.com/other/proj/…`; tests (read, run, pass): `resolve_references.rs` `unregistered_when_service_is_null` and `unregistered_when_alias_absent_from_registry`, `dashboard.rs` `rendered_references_readout_covers_outcomes_and_descriptions`, `runtime/tests/golden/cross-service-basic.jsonl` `050-unregistered` via `runtime/tests/cross_service.rs`.
- AC6 — met: driven on `blob/release/1.2`, `-/tree/feature/x` and `blob/main` plus a missing path, an empty directory, a directory holding only `README.md` and `src/`, and a checkout whose config names `governance` but holds only `specs/`: every reference resolves `not-checked-out` and `render-status` prints `unknown (service not checked out)`, never broken; `resolve_references.rs` `usable_checkout` (a directory holding its own config's spec root) is used by `classify` and `derive_references.rs` `load_registry`; proving tests `resolve_references.rs` `a_directory_holding_no_spec_root_is_not_checked_out` and `derive_references.rs` `a_directory_holding_no_spec_root_is_no_reachable_checkout` (read; both pass in this run's whole `cargo test` on the fixed tree, and M75 and M76 kill them).
- AC7 — met: driven on `blob/release/1.2`, `-/tree/feature/x` and `blob/main`: wrong root, mistyped file, mistyped slug resolve `broken` (and `governance`-root checkout: `specs/003-user/spec.md` is `broken`), a `spec-and-plan.md`-only spec resolves `ok` not broken, and with the checkout moved aside or an empty directory left there nothing is reported broken; `resolve_references.rs` `classify`/`classify_target`; tests `resolve_references.rs` `a_target_that_does_not_exist_is_broken` and `a_spec_and_plan_spec_resolves_by_its_own_status` (read); the analyze chain (`framework/commands/analyze.md` step 13, `framework/reference/analyze.md` §Cross-service references) is read, not driven.
- AC8 — met: driven on `blob/release/1.2`, `-/tree/feature/x` and `blob/main`: a scenario link, `spec.md` with no frontmatter, unclosed YAML, `status: bogus`, no `status`, and a `spec-and-plan.md` with no frontmatter all resolve `status-unreadable` (and `render-status` prints `unknown (status unreadable)`); `resolve_references.rs` `classify`, `classify_target` and `read_target_status`; tests `resolve_references.rs` `status_unreadable_when_no_frontmatter` and `a_spec_and_plan_spec_resolves_by_its_own_status` (read).
- AC9 — met: `derive_references.rs` `splice_references`/`build_block` now quote each value through `yaml_string`; driven: aliases `null` and `42` and a target ending in `:` derive as `service: "null"`, `service: "42"` and `target: "specs/003-user/scenarios/x.md:"`, `resolve-references` reads them back as the same strings (`ok`/`done`, `broken`, `ok`/`planned`), a second `derive-references` reports no drift, and the previous binary reported the same spec unwritable; a spec with no links keeps no `references:` key and `dependencies:` is untouched; tests `derive_references.rs` `a_value_a_plain_scalar_would_retype_is_quoted_and_reads_back` and `runtime/tests/derive_references_golden.rs` `a_stale_block_is_removed_when_the_last_link_goes` (read; both pass in this run's whole `cargo test` on the fixed tree, and M77 and M78 kill the first).
- AC10 — met: `runtime/src/primitives/derive_references.rs` and `resolve_references.rs` are the harvest and classify path (driven through the binary), `framework/runtime-tools.txt` lists `derive-references` and `resolve-references`, `runtime/tests/cross_service.rs` (read whole, run, 2 pass) compares `resolve_references::run` to `runtime/tests/golden/cross-service-basic.jsonl` and `cross-service-targets.jsonl`, `runtime/tests/derive_references_golden.rs` (29 pass) pins the derive output, and `.github/workflows/runtime-acquisition.yml` (read whole, not run) fetches `ductus-${target}.tar.gz` and its `.sha256` from the release, checks the digest before install (`sha256sum -c`), installs one listed file into a `mktemp` store, executes `$store/ductus --version`, and fails on any miss (`set -euo pipefail`, a version-mismatch `exit 1`, a failure step).
- AC11 — met: `runtime/src/primitives/check_owed_work.rs` `spec_owed` and `judge` pass only the spec body (frontmatter dropped by `split_frontmatter`) and `tasks.md` to `owed_work`, so a `references:` change or a body link owes nothing; driven: a `done` spec gained two links and a derived `references:` block and `check-owed-work` stayed `owes: false` for `--feature` and `--all`; `check_owed_work.rs` `only_an_added_criterion_or_an_appended_task_makes_a_done_spec_owe_work` (read, run, pass) proves a prose or other-file edit owes nothing, but edits no link or `references:`.
- AC12 — met: `resolve_references.rs` `load_services` returns an empty registry on an absent config (read whole) and nothing in `derive_references.rs` or `resolve_references.rs` writes a config; `dashboard.rs` `resolve_references_readout` renders nothing when no spec declares references; driven: `016-none` kept no `references:` key and no file was created; tests (read, run, pass): `runtime/tests/derive_references_golden.rs` `no_config_means_every_reference_is_null_and_the_registry_is_reported_empty`, `resolve_references.rs` `empty_index_yields_no_records` and `absent_ductus_toml_makes_named_service_unregistered`.

## Observations

- bug: `classify` resolved an entry with no `target`, or one naming the spec's own file, by the spec's `spec.md` alone, so a linked spec holding only `spec-and-plan.md` was `broken`, a false analyze finding, against AC4, AC7 and AC8 and the scenario `malformed-and-scenario-links-are-reported`; it now reads `spec.md`, else `spec-and-plan.md`, which `a_spec_and_plan_spec_resolves_by_its_own_status` and M74 prove — `runtime/src/primitives/resolve_references.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- bug: a registered `path` that is a directory holding no spec root, an empty one as an uninitialised submodule leaves included, read as a reachable checkout, so `resolve-references` reported every reference `broken` and `derive-references` rewrote the held block against the default root, against AC6 and the scenario `unreachable-services-keep-their-entries`; `usable_checkout` now requires the spec root the checkout's own config names in both primitives, the spec, data model, plan, guide and `link.md` say so (the agent's recommendation, adopted by the operator, 2026-11-29), and two tests and M75 and M76 prove it — `runtime/src/primitives/resolve_references.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- bug: `build_block` wrote a `service` alias and a `target` unquoted, so a link whose path ends in `:` made its spec `unwritable` with advice to hand-edit a derived key, and an alias `null` read back as `unregistered`; each value now goes through `write_review::yaml_string`, which `a_value_a_plain_scalar_would_retype_is_quoted_and_reads_back` and M77 and M78 prove — `runtime/src/primitives/derive_references.rs` — **fixed** (decided by the rule)
- convention: `load_registry` hand-rolled `resolve_path` (absolute as is, else `repo.join`) for the `[services]` `path` the other readers resolve through it; it now calls `resolve_path` — `runtime/src/primitives/derive_references.rs` — **fixed** (decided by the rule)
- convention: a spec's own file names were spelled four ways across `slug_positions` and both `is_own_spec` predicates, so adding a file to one list drifted the harvest from the resolution, as the `spec-and-plan.md` break showed; `SPEC_FILES` in `resolve_references.rs` is now the one list both modules read — `runtime/src/primitives/derive_references.rs` — **fixed** (decided by the rule)
- convention: `spec_with` had no caller but a `let _ = spec_with("")` that kept it alive; both are removed — `runtime/tests/derive_references_golden.rs` — **fixed** (decided by the rule)
- other: the task 17 `### Changed` entry said a link whose path holds a feature-directory segment directly under the checkout's spec root enters the index, which task 20 made false; it now says the path begins with that segment after the repo and any branch ref — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- convention: the Affected Files table named neither `scripts/mutation/owner-reviews-067.py`, which task 18 changed, nor `runtime/tests/golden/derive-generators/refs-branch-refs.md`, which tasks 19 and 21 changed; both rows are added — `specs/030-cross-service-references/plan.md` — **fixed** (decided by the rule)
- other: the guide's `Opt-outs are honored` list omitted the one `derive-references` adds of its own, a link inside an inline code span; it now names it — `docs/cross-service-references.md` — **fixed** (decided by the rule)
- perf: `compute_between` parses each spec's frontmatter a second time through `held_references` on every run, though the held block is read only for a registered service whose checkout the run cannot read — `runtime/src/primitives/derive_references.rs` — **waived**: a report-only run over this repository's 83 specs took 0.037 s, one small YAML parse per spec; skipping the parse changes no result and no performance rule file is loaded, so it is no chore (decided by the rule)
- other: `covers` lets an untargeted held entry cover a link to that spec's directory under any one segment (`…/api/blob/main/wrong/003-user`), so a run without the checkout keeps an entry a run with it drops — `runtime/src/primitives/derive_references.rs` — **waived**: the scenario `unreachable-services-keep-their-entries` states that coverage in its first Behavior bullet and the code meets it; the next run reading the checkout reports the drift and drops the entry, and narrowing the rule is a requirement change, not a chore (decided by the rule)
- other: `resolve-references` reads a consumer spec's `spec.md` alone, so a legacy consumer in the single-file `spec-and-plan.md` form, whose block `derive-references` still derives through the shared membership rule, is refused with an I/O error naming the missing `spec.md` — `runtime/src/primitives/resolve_references.rs` — **waived**: the single-file form was retired with 023's lightweight-track removal (`dd8f7b41`), `render-status` already reports such a feature as missing its `spec.md`, and the refusal names the file rather than reading as a clean result; reading a retired form as a consumer is a new requirement, not a chore (decided by the rule)
- other: a link under a wrong root that names a file existing in the checkout is `status-unreadable`, not `broken`, since `classify_target` decides by existence alone, while the scenario gives “since it holds no status” as status-unreadable's reason, which a stray spec outside the root does not meet — `runtime/src/primitives/resolve_references.rs` — **waived**: the data model's `status-unreadable` row decides by whether the path exists (another existing file there) and `a_target_that_is_another_existing_file_is_status_unreadable` pins it; calling an existing file outside the spec root broken is a new requirement, a root-membership test, not a chore (decided by the rule)
- bug: `classify_target` tests the target with `Path::exists`, so on a case-insensitive filesystem a link differing from the checkout only in case (`Specs/003-user/spec.md`) is `status-unreadable` there and `broken` on a case-sensitive one — `runtime/src/primitives/resolve_references.rs` — **waived**: classification is existence-based as the data model states, the divergence needs a mis-cased link on a case-insensitive filesystem, and an existence test comparing directory entries exactly is a new requirement, not a chore (decided by the rule)
- other — round 2's re-read (NOTE): `normalize_repo` trims every trailing `/` before one `.git`, so `a trailing /`, as `link.md`, the data model, the description and the reference say, under-describes a URL ending `//` — `framework/commands/link.md` — **waived**: contrived input; `normalize_repo`'s doc comment states it exactly, and editing four copies for a `//` URL would start another round for no registry a person writes (decided by the rule)
- other — round 1's re-read (NOTE): `/link --list` reads the registry with host file tools and would list a hand-edited empty path as resolving, since it resolves to this repository — `framework/commands/link.md` — **waived**: only a hand edit writes an empty path now that `/link` rejects one, and every runtime reader halts naming it on the next command, so the listing's line cannot stand unnoticed (decided by the rule)
- bug: `link.md` step 2 says to re-prompt the field on a refusal, and names no handling for the refusals no re-prompt fixes: a config that does not parse, cannot take the table, or changed since the read — `framework/commands/link.md` — **waived**: each such refusal names the file and its cause and writes nothing, so a host reports it as it reports any primitive's refusal and the `ductus exec` walk halts there; naming a host behavior for it is a requirement change, not a chore (decided by the rule)
- other: `register-service`'s `path` and `created` result fields are read by no step: `link.md` step 3 echoes only `block` and `warnings` — `framework/commands/link.md` — **waived**: the result states what the write did for any caller, as the primitive's description says; `link.md` step 3 needs only the block and the warnings, and naming the file there is a new host behavior, not a chore (decided by the rule)
- other — round 1's re-read (NOTE): the `DERIVE_REFERENCES` description says only a checkout's `.ductus/config.toml` `specs-root` is read, though `usable_checkout` now also tests that the root is a directory — `runtime/src/schema/descriptions.rs` — **waived**: the sentence names what is read from the uncontained checkout path, for `BE-INPUT-004`, and testing that a directory exists reads no file, as the checkout's own directory test did before the fix; the sentence beside it states the usable-checkout rule (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

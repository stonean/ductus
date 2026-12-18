---
spec: 025-rule-opt-out
last-run: 2026-12-18T16:23:01Z
reviewed-against: 1d8b6276ca58d465344a57fb2514d3382ddbe1d8
diff-base: 4f0511ef8878617bc75914fce757cc7bc1665d83
must-violations: 0
should-violations: 0
low-confidence: 3
examined: 86
scope: 86
unread: []
excluded: 540
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  scenarios/a-malformed-disabled-entry-fails-fast.md: 2c8cdef7961d88bdad1855cc774ca812583a0ae13d74ee033efd7c36a1c7575f
criteria-judged: 23
criteria-met: 23
criteria-verdicts:
  - label: AC1
    digest: 61499e8de27ad6cb09a5562ce0d0208987f8dd76d0ffa1772f8b13b30f3d3a91
  - label: AC2
    digest: 18df5d4d2b0d1bebcdfeeabe7f3ecacf5357c65574c0f2e4498cd0cd46064ee7
  - label: AC3
    digest: b2c5a672ba88001e5bab44a35276eec5eee654bf099db9bfcece33e5f88e20b2
  - label: AC4
    digest: 9390359cb9f7088c7fcd297092d0c7975f229f0d4e3d16ed995782cec0c76b03
  - label: AC5
    digest: 0b7363f23d4b74ff6cd920b239a8f684328a0d53b4e108d35d8ba0eac2cebb8c
  - label: AC6
    digest: 8751965404b472dc2ad9ff0771b0ef5951a6cc42762541050f22e829261f403b
  - label: AC7
    digest: 78ea011c5d1d46183acf84a5f35360b7aa95357fbefa29907114233f2c8b5538
  - label: AC8
    digest: 5c95594585558604fc785557d4dc9609c94492f484963277ed234843fff0e765
  - label: AC9
    digest: 9153d9ceed82f60297c98c3ad2a677668c6cc8371425e47c545764debcad8e2b
  - label: AC10
    digest: 0c197e5324f7f3cd09edcc284b38de150687aca574ddd926c4fca0430b0c3072
  - label: AC11
    digest: 36689ce14739137736093a65256649cf682411ec6659eaefcd6ff5084ac3384e
  - label: AC12
    digest: c7548182d3ea5c5b87f8ca33219f10f252c8f12abb6a02efb487bc8db38d81e0
  - label: AC13
    digest: ea40bc3523440ee07fbeee00a139f48ceb658dbb2a9d1d794fa53bc786ebed21
  - label: AC14
    digest: 62ca53d0d5485efa8d5e083133eb5d1b7d143b62373b349ead7875b5a15f019f
  - label: AC15
    digest: afb980c5b3aef9cb979479dfb41a535ed491ecc7d22d16d00f81f859b0dd9257
  - label: AC16
    digest: ee873fa6d0db116148784ebb09dd730f2fae1764ea83c3803b8ee1b8f2c3ea9c
  - label: AC17
    digest: b7a6fb0b6f35f9338d11f65b6c45685d016632e894c0535e0aac09069ab3a32c
  - label: AC18
    digest: f0e7a28d7fec7f5b5dff3c9341f72861ee89be1d90dae9c05e308b30da9cf9cd
  - label: AC19
    digest: dd48f6bccdd3ad25f9856e90c8347bb09a1a1717309dd24f02712a2a3d732b42
  - label: AC20
    digest: c3c5195d9da3b15985fd4f47874498b25a7d0353db5672493c91758977267cb5
  - label: AC21
    digest: b13f20f3b33a8546a609c72317d5ff2eebb428461427e472ff03fe28ace257d9
  - label: AC22
    digest: 093c0209df36db91c40b23773ea88b828ec1779f5e920a2e6b1180798bca10ee
  - label: AC23
    digest: e491cf9a92957d88cf14195e5eb7d70bff944a0c0f9bd3656053000ac1467bd6
blocking: false
dispositions:
  fixed: 43
  deferred: 0
  waived: 15
  undispositioned: 0
decisions:
  - key: "other: [rules] surfaces is validated only when a rule directory exists, while disabled entries are validated always — `runtime/src/primitives/discover_rule_files.rs`"
    outcome: waived
    reason: with no rule directory nothing is selected, so the unread surfaces value changes no result; when it is validated is 033's degenerate-surfaces contract, not this change
    decided-at: 2026-10-20T02:46:29Z
    decided-by: andy@stone.dev
  - key: "other: FE-SEMHTML-001 and FE-ARIA-001 both forbid a div with role=button — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: consistent overlap of two MUSTs with no contradiction; consolidating them changes rule ownership, which 069's clarify owns
    decided-at: 2026-10-20T02:46:29Z
    decided-by: andy@stone.dev
  - key: "other: FE-KBD-002 and FE-CONTRAST-001 both require 3:1 for focus indicators — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: the owner decided FE-KBD-002's MUST carries the 3:1 ratio (069 Resolved Questions, 2026-10-19); the overlap is consistent
    decided-at: 2026-10-20T02:46:29Z
    decided-by: andy@stone.dev
  - key: "other: accessibility-frontend.md's first header paragraph is long — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: style only; the content is accurate, and 069's first open question owns what the header claims about conformance
    decided-at: 2026-10-20T02:46:29Z
    decided-by: andy@stone.dev
  - key: "other: BE-REPR-001's Verification names specs/system.md for the API-wide representation — `framework/rules/api-backend.md`"
    outcome: waived
    reason: the Statement's one representation across the API needs a declared one to be checkable; the Verification names where it is declared
    decided-at: 2026-10-20T02:46:29Z
    decided-by: andy@stone.dev
  - key: "other: BE-SCHEMA-001's SDL-versus-introspection split and BE-ERRENV-001's overlap with BE-ERR-002 — `framework/rules/api-backend.md`"
    outcome: waived
    reason: both splits are recorded as intended in 068; low
    decided-at: 2026-10-20T02:46:29Z
    decided-by: andy@stone.dev
  - key: "other: `RuleEdits::between` builds `defined` from the judged files only, so while another file is judged whole a loaded rule naming an ID defined only in a disabled project-authored file is judged again — `runtime/src/primitives/rule_verdicts.rs`"
    outcome: waived
    reason: the effect is one extra judgment of that rule, never a missed or wrong verdict, since judging again is the side spec 082's reuse errs to; the trigger needs a disabled project-authored file another loaded rule cites while a file is judged whole
    decided-at: 2026-12-02T23:24:33Z
    decided-by: rule
  - key: "other: the dashboard lists every disabled entry's `file` as written, a duplicate twice and one with a short `reason` included, where discover-rule-files halts on the second and applies only the first of a duplicate — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: the dashboard shows the config as written, which is AC6's visibility; validation belongs to discover-rule-files, which halts review and analysis on a malformed entry (AC4, AC7) and warns on a duplicate (AC5), so no run acts on what the line shows
    decided-at: 2026-12-02T23:24:33Z
    decided-by: rule
  - key: "other: \"loaded\" means read in §Rules (a disabled file is read for its IDs) and judged in step 11's load-conditioned yields and the record's rule-digest — `framework/reference/analyze.md`"
    outcome: waived
    reason: §Rules' next sentence says a disabled file is read for its rule IDs and judged by neither command, and step 11 names the file discover-rule-files lists under disabled as excluded where it means the judged set, so each use says which set it means
    decided-at: 2026-12-02T23:24:33Z
    decided-by: rule
  - key: "other: no exec-walk test sends a citation of a disabled file's rule through check-rule-ids — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: the walk seeds check-rule-ids from the unfiltered rule-files list, which only payload::load_rules filters, and the host-path test pins a disabled file's rule resolving through check_rule_ids::run; pinning it through the walker needs a procedure with the citation step the walker test does not run
    decided-at: 2026-12-02T23:24:33Z
    decided-by: rule
  - key: "bug: re-enabling a rule or rule file that `/ductus:review` never loads (a file whose header gives it to analysis, which is 7 of the 12 shipped rule files, including the spec's own motivating `BE-METRIC-001` in `observability-backend.md`) owes each affected spec a review no pass can discharge by judging it — `runtime/src/primitives/discover_rule_files.rs:1003`"
    outcome: waived
    reason: a re-enable no review pass judges owes one review, whose committed record clears the debt, as the plan's Known limitations now state for a rule or file left to analysis beside the stack-unselected case; the analysis judges it again (AC19), and leaving such rules out of the debt is a design change, not a chore
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
  - key: "bug: a whitespace-padded `file` or `rule` is matched as written but its notice shows the trimmed text, so the operator is told that a rule or file which exists is defined by no file — `runtime/src/primitives/discover_rule_files.rs:876`"
    outcome: waived
    reason: only an entry whose value is padded with whitespace reaches it; the notice then names it unknown, so the operator sees the entry applied to nothing, and matching the trimmed value is a behaviour change, not a chore
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
  - key: "other: three copies of the 'which file defines which rule ID, and which files could not be read' read, in `disabled_rules_among`, `Disabled::judged_again` and `Disabled::defined_only_by_disabled_files`; each re-lists and re-parses every rule file, and each review-side reader calls `disabled_set` again — `runtime/src/primitives/discover_rule_files.rs:854`"
    outcome: waived
    reason: each reader answers a different question over the same parsed files (which entries name a rule, which recorded rules are judged again, which rules only disabled files define); one shared map changes no behaviour and is a refactor across three callers, not a mechanical fix
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
  - key: "other: `DisabledEntry`, `DisabledRuleEntry`, `validate_disabled_entries`, `validate_disabled_rule_entries` and the one-line `validate_disabled_entry` wrapper are the same shape twice, differing in the first field's name and the error variant — `runtime/src/primitives/discover_rule_files.rs:620`"
    outcome: waived
    reason: two entry kinds with different fields and error variants; a generic over both adds indirection for two call sites and changes no behaviour
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
  - key: "other: `load_rules` strips the disabled rules from each file it digests with `.without(&disabled.rules)`, and no test or mutant needs it: removing the call changes nothing the walk can observe — `runtime/src/interpreter/payload.rs:1931`"
    outcome: waived
    reason: "`.without` keeps load_rules' loaded files the same as rule_verdicts::load_universe, the derivation every analysis reader shares (plan, Analysis honors the list), and the walker's assessable filter is its second guard; removing it changes no result"
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
  - key: "other: a `performReview` request keeps the `re-enabled` block inline past the read size, though `re-enabled.paths` grows with the spec's code scope, where every other list that grows with entries moves to the request's lists file — `runtime/src/interpreter/payload.rs:565`"
    outcome: waived
    reason: the request's re-enabled block grows past the read size only beyond about 800 re-enabled paths at the default, a scope no project here produces; bounding it moves a structured block, not a list, which is a design change for 080's bound
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
  - key: "perf: under `ductus exec review` a pass's finding under a disabled rule is accepted into the walk and refused only by the last step, write-review, which halts the walk and discards every pass's output — `runtime/src/interpreter/mod.rs:1315`"
    outcome: waived
    reason: the request names the disabled rules, so a pass returning a finding under one is a pass ignoring its request; write-review's refusal then halts the walk loudly, with nothing recorded wrong
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
  - key: "other: the walker's halt-with-an-error-envelope sequence (take the code, render the message, emit_error, return Errored) is written out at six sites rather than once — `runtime/src/interpreter/mod.rs:367`"
    outcome: waived
    reason: the four-line halt sequence differs at each site by its error code and message; one helper changes no behaviour and is a refactor of walker code this change did not touch
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
  - key: "perf: the review record at HEAD is read and parsed three times per compute-review-scope call before the one `load_review_record` reads from disk — `runtime/src/primitives/compute_review_scope.rs:554-556`"
    outcome: waived
    reason: three parses of one record's frontmatter, a few dozen lines, per compute-review-scope call; threading one parse through three readers changes no result
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
  - key: "bug: ReadSnapshot::read (via read_observed) takes a dangling symbolic link inside the project for an absent file, so a guarded rewrite creates a new file over the link, though is_missing's own contract in the same module says a dangling link is a file that exists and cannot be read, which no caller may take for never written; read_text_if_present and read_record honour it — `runtime/src/primitives/mod.rs:1846`"
    outcome: waived
    reason: only a dangling symbolic link where a pipeline file belongs reaches it, a layout no command writes; answering it as an error changes the read guard of about twenty primitives, a behaviour change, not a chore
    decided-at: 2026-12-18T16:23:01Z
    decided-by: rule
---

# Review — 025-rule-opt-out

## Summary

The review after AC11 to AC23 and tasks 14 to 24, over the window from 4f0511ef (base-source last-review) to 1d8b6276: every one of the 86 scope entries read whole (the operator's choice, 2026-12-18), so `unread` is empty; the run's own record is no entry of that denominator, and the record it replaces was read whole too, by the part reading the spec's artifacts. The scope held 84 entries, that record among them, when the passes began; framework/commands/implement.md, runtime/tests/golden/implement-basic.jsonl and scripts/mutation/gate-body-questions-066.py joined it uncommitted through this run's own fixes and were read whole by one more part. Sixteen parts divided the first 84 by behaviour (rule selection and the disabled derivation; analysis judging; the exec requests; the exec walker; write-review; the scope and AC23; the gate and the record rewriters; the shared core; the status view and the descriptions; the governing documents; task 22's 27 scripts; the spec's own artifacts), each reading the four loaded rule files whole (182,812 bytes) and running all five passes; runtime/src/schema/primitives.rs (lines 1-6406 and 6407-12951) and runtime/CHANGELOG.md (lines 1-5299 and 5300-9614) were each read whole across two parts, and the generated copies .claude/commands/ductus/analyze.md, .pi/prompts/ductus-analyze.md, .ductus/reference/review.md and .ductus/reference/analyze.md were read whole by follow-ups after a first pass compared them by diff. The criteria part judged all 23 criteria against the code, ran cargo test --lib (4,229 passed) and the walker, review_command, config_unknown_keys, result_sizes, status_view_bound, parity and mcp integration suites, and drove the release binary at 1d8b6276 in a clone. One SHOULD, QUAL-CLAIM-001 at check_review_gate.rs review_half_block (a re-enabled block holding only a reason passed with no notice), was fixed in the run (the agent's recommendation, adopted by the operator, 2026-12-18), with a test in both directions; one low-confidence QUAL-TEST-001 was fixed by correcting the test comment, and three low-confidence findings stand. Of 58 observations, 43 were fixed in the run, 10 waived by the rule and 5 matched stored waivers; none was a broken contract or a real bug. The fixes were checked with cargo fmt --check 0, cargo clippy --all-targets -D warnings 0, cargo test --lib 4,230 passed, the parity suite with implement-basic's golden re-blessed (identical once its fixture shas are masked), and 71 mutants across 11 lists, each killed (M24 of fix-round-record repaired, M23, M87, M3, M127 and M224 re-anchored, M95, M96, M65 and M66 new); one more part re-ran the five passes over the fix diff (224,856 bytes, read whole) and found it clean but for one attribution, fixed, and an independent re-read of the fix round found nothing. The gate fix's prose sweep also updated framework/commands/implement.md step 11's list of what a passing gate's guidance names, and its two generated copies. The five deleted paths, specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md, plan.md, review.md, spec.md and tasks.md, were removed by 083's rename in the window, and no pass could read them. AGENTS.md was read from the session's project instructions; no shared constitution is registered.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

37 of 405 commits in the window left a path to no spec.

23 of 23 acceptance criteria judged met.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

*None.*

## Low-confidence findings

### LOW-CONFIDENCE: QUAL-CLAIM-001 — A cut-short run drops the 'unknown' reason of a legacy record at HEAD and writes the sets as if nothing earlier were disabled

- **File**: `runtime/src/primitives/re_enabled.rs:205-212`
- **Site**: to_record
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so — a distinct return variant, an accompanying status or guidance field, or a message naming what was not examined — not a bare zero, empty collection, or success string.
- **Finding**: On a cut-short run, `to_record` calls `recorded(&project, &record)` for the record at HEAD and unions only `before.files` and `before.rules`; `before.reason`, which `recorded` sets when a legacy record's `reviewed-against` commit is not held or its config does not parse, is discarded and the returned `Recorded` carries `reason: None`. The new record then names `disabled-rule-files` (possibly `[]`), so the files the earlier run had disabled, which could not be read, are forgotten and a later re-enable of one owes nothing, with no sign that the earlier set was unknown. `since` handles the same state by naming it in `re-enabled.reason`.
- **Auto-fixable**: no
- **Suggested fix**: When `before.reason` is Some on a cut-short run, surface it (return it in `Recorded.reason` and have `write_review` name it in the report's Summary or an unread note), or refuse to clear the legacy record's unknown files by keeping the record's own `disabled-rule-files` absent so it still reads as a legacy record.

### LOW-CONFIDENCE: QUAL-CLAIM-001 — status shows a malformed, duplicate or unknown [[review.disabled-rules]] entry as a disabled rule

- **File**: `runtime/src/primitives/dashboard.rs:536-555`
- **Site**: load_config
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so — a distinct return variant, an accompanying status or guidance field, or a message naming what was not examined — not a bare zero, empty collection, or success string.
- **Finding**: load_config carries every entry's `rule` as written and reads no `reason`, so the `Disabled rules: N` line names an entry whose too-short reason halts every review and analysis, a duplicate the runtime ignores (AC15) and an unknown ID that leaves its rule enforced (AC14). A reader cannot tell that line from the set the runs judge.
- **Auto-fixable**: no
- **Suggested fix**: Low confidence because plan.md (`/ductus:status` integration) and the DASHBOARD description record the decision that the dashboard validates none of the entries, and AC18 states the line as `Disabled rules: {N} ... — {rule IDs}`. If the owner wants it closed, state in the line that it lists entries as written, or share `reasoned_entry` and mark an entry the runs would refuse.

### LOW-CONFIDENCE: QUAL-CLAIM-001 — the lint exits 0 and prints nothing when it examined no spec or scenario file

- **File**: `scripts/lint-frontmatter.sh:55-131`
- **Site**: (top level)
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so — a distinct return variant, an accompanying status or guidance field, or a message naming what was not examined — not a bare zero, empty collection, or success string.
- **Finding**: The script reports no count of what it examined. A glob that matches nothing, or a feature-directory filter that drops every candidate, ends in `exit 0` with no output, the same as a corpus of N well-formed files, so a caller cannot tell 'examined and clean' from 'examined nothing'. Sibling lints (lint-tool-coverage.sh) print an examined count and exit 2 on an empty subject.
- **Auto-fixable**: no
- **Suggested fix**: Count the files that passed the feature-directory filter, print `lint-frontmatter: N spec and scenario file(s) examined` on success, and exit non-zero (or at least say so) when N is 0.

## Waived findings

*None.*

## Deferred findings

*None.*

## Acceptance criteria

- AC1 — met: runtime/src/primitives/discover_rule_files.rs reasoned_entry (strings, trimmed chars().count() under MIN_REASON_LEN) and apply_disabled_filter (exact basename, a path falls to unknown); tests every_malformed_entry_halts_naming_its_index_and_field and the_reason_length_counts_codepoints_not_bytes pass, and the spec's 15-codepoint example measures 15
- AC2 — met: discover_rule_files.rs apply_disabled_filter emits `disabled-rule-file: <f> — <reason> (<config>)` with collapse_whitespace and the `(no-op)` form; tests disabled_rule_file_drops_selected_file_with_notice, disabled_rule_file_non_selected_is_a_no_op_notice and reason_whitespace_is_collapsed_in_the_notice pass, and the release binary printed the notice
- AC3 — met: apply_disabled_filter's unknown branch warns `unknown disabled-rule-file: <f> (no such file in the rule-file directory)` and continues, the reworded text AC3's note records; test disabled_rule_file_unknown_warns passes
- AC4 — met: validate_disabled_entries runs in compute before selection and returns InvalidDisabledRuleFile naming index and field, never setting blocking; tests every_malformed_entry_halts_naming_its_index_and_field, a_malformed_entry_halts_after_well_formed_ones and a_malformed_entry_halts_with_no_rule_directory pass, and the binary exits 1 naming entry [2] and its 15-character reason
- AC5 — met: apply_disabled_filter's seen list pushes `duplicate disabled-rule-file: <f> — entry [N] ignored` and applies the first; test duplicate_disabled_rule_file_first_applies_rest_warn passes
- AC6 — met: dashboard.rs load_config carries disabled-rule-files and pipeline_view.rs config_items renders the line; tests ductus_toml_disabled_rule_files_extracted and the_file_form_moves_the_disabled_rule_files pass, and the binary's render-status printed `Disabled rule files: 1 (.ductus/config.toml) — api-backend.md`
- AC7 — met: config_keys.rs registers disabled-rule-files and disabled-rules (the_registry_answers_for_sections_keys_entries_and_tables, tests/config_unknown_keys.rs pass); a malformed entry halts all_validates_the_disabled_entries_and_not_the_surfaces, a_malformed_entry_halts_the_analysis_record and load_rules_halts_on_a_config_that_does_not_parse, a well-formed one stops nothing
- AC8 — met: no carve-out in discover_rule_files.rs apply_disabled_filter, which matches any basename; test all_selects_every_file_past_surfaces_and_the_disabled_filter disables security-backend.md and passes
- AC9 — met: framework/commands/review.md Inputs (lines 64 to 74) documents [[review.disabled-rule-files]] with file, a reason of at least 16 codepoints, exclusion from step 2's selection and a failing-fast malformed entry, and the schema is in this spec's body (AC1 to AC5)
- AC10 — met: discover_rule_files.rs disabled_set/derive, rule_verdicts::load_universe and payload::load_rules leave a listed file's rules out while selected and rule-files keep them; tests a_disabled_file_is_read_and_never_judged_and_its_entry_toggles_the_judged_set and an_exec_analysis_asks_about_no_rule_of_a_disabled_file pass, the notice is emitted on both paths and check_rule_ids still resolves a citation of its rules
- AC11 — met: discover_rule_files.rs disabled_rules_among emits `disabled-rule: <ID> — <reason> (<config>)` (whitespace collapsed) and rule_verdicts/payload/list_rules drop only that rule; tests a_rule_entry_disables_its_rule_alone_with_its_notice and a_finding_under_a_disabled_rule_is_refused_and_one_beside_it_recorded pass, and the binary printed the notice with the file's other rules still listed
- AC12 — met: framework/commands/analyze.md step 11, framework/reference/review.md Report a defect under its owner and the assessSpecQuality and performReview requests carry disabled-rules (an_exec_analysis_names_a_disabled_rule_and_halts_on_a_malformed_rule_entry, perform_review_names_the_disabled_rules_in_every_pass pass); the routing itself is a judge's reasoning, so no test drives it, as the plan states
- AC13 — met: discover_rule_files.rs validate_disabled_rule_entries through reasoned_entry returns InvalidDisabledRule naming index and field, read by discover-rule-files, write-analysis, the exec walker and check-departures (a_disabled_rule_is_still_defined_and_a_malformed_rule_entry_halts passes), key registered in config_keys.rs; the binary halted on a 15-character reason naming entry [2]
- AC14 — met: discover_rule_files.rs disabled_rules_among warns `unknown disabled-rule: <ID> (no rule file ... defines it)` and continues, matches a deprecated rule like any other; tests unknown_duplicate_and_no_op_rule_entries_each_get_their_notice and a_rule_entry_disables_its_rule_alone_with_its_notice (QUAL-TEST-002 deprecated, successor QUAL-TEST-003 still listed) pass, and the binary warned on NOPE-XX-001
- AC15 — met: disabled_rules_among pushes `duplicate disabled-rule: <ID> — entry [N] ignored` and `disabled-rule (no-op): <ID> — <file> is not judged by this run` for a disabled or unselected file; test unknown_duplicate_and_no_op_rule_entries_each_get_their_notice passes, and the binary gave the no-op for BE-REPR-001 in a disabled api-backend.md
- AC16 — met: disabled_rules_among reads no tier: a_rule_entry_disables_its_rule_alone_with_its_notice disables the MUST rule QUAL-TEST-001 and unknown_duplicate_and_no_op_rule_entries_each_get_their_notice the MUST FE-A11Y-001, both pass; the binary disabled MUST rules BE-AUTHN-001 and QUAL-TEST-001
- AC17 — met: rule-files keeps every rule of a disabled one (rule_files assertion in a_rule_entry_disables_its_rule_alone_with_its_notice), check_rule_ids resolves its citation with missing_count 0 (a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it), and framework/commands/analyze.md step 14 skips a rule discover-rule-files names under disabled-rules
- AC18 — met: pipeline_view.rs config_items renders `Disabled rules: {N} ({config}) — {IDs}` after the files line and collapses to the count under Cut::DisabledRules; tests the_disabled_rules_line_names_the_ids_and_collapses_to_its_count and the_disabled_rules_are_carried_and_the_file_form_moves_them pass, and the binary's render-status printed `Disabled rules: 2 (.ductus/config.toml) — QUAL-TEST-001, BE-AUTHN-001`
- AC19 — met: rule_verdicts.rs standing makes Stale each rule in the toggled set (symmetric difference with the record's disabled-rules) and each rule whose names meet it, write_analysis writes disabled-rules; test a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it passes (no rule-verdicts or unjudged-rules entry, re-enable judges TS-RULE-001 and TS-TEAM-001, others reused); a stored decision's expiry rests on process-decisions' not-firing rule, which no test names for a disabled rule
- AC20 — met: a disable keeps the rule in digest, texts and rule-files (LoadedRuleFile::without) and the references state the whole-Statement rule (framework/commands/analyze.md step 11, framework/reference/review.md Report a defect under its owner); the judging itself is a model's, so no test drives it, as the plan states
- AC21 — met: write_analysis.rs and check_departures.rs leave a disabled rule's departure entry with no finding and no waived verdict; tests a_departure_for_a_disabled_rule_waives_nothing_until_it_is_re_enabled and a_disabled_rule_is_still_defined_and_a_malformed_rule_entry_halts pass, the former waiving again after the re-enable
- AC22 — met: this spec's body states the schema (AC11, AC13), framework/commands/review.md Inputs documents [[review.disabled-rules]], framework/bootstrap/ductus.md shows `rule = "BE-METRIC-001"` in its commented block (the_installer_documents_the_registry passes), and framework/constitution.md's Filename suffix paragraph reads `A project may disable a whole file or one rule from both commands' judging, with a mandatory reason, never from citation checks`
- AC23 — met: re_enabled.rs since and compute_review_scope.rs owes_a_review/owed_at, write_review records the sets, check_review_gate.rs review_half_block names re_enabled and halts via malformed_setting on a configuration error (task 24); tests a_re_enabled_rule_file_owes_a_review_until_one_is_committed, a_re_enabled_rule_file_holds_done_until_a_review_is_committed, a_specs_record_names_what_its_run_had_disabled and a_malformed_setting_halts_the_gate_rather_than_passing_with_guidance (five cases, each a distinct error) pass, and a window that cannot be read still passes (a_passing_gate_says_when_it_could_not_tell_whether_a_review_is_owed)

## Observations

- bug: re-enabling a rule or rule file that `/ductus:review` never loads (a file whose header gives it to analysis, which is 7 of the 12 shipped rule files, including the spec's own motivating `BE-METRIC-001` in `observability-backend.md`) owes each affected spec a review no pass can discharge by judging it — `runtime/src/primitives/discover_rule_files.rs:1003` — **waived**: a re-enable no review pass judges owes one review, whose committed record clears the debt, as the plan's Known limitations now state for a rule or file left to analysis beside the stack-unselected case; the analysis judges it again (AC19), and leaving such rules out of the debt is a design change, not a chore (decided by the rule)
- bug: a whitespace-padded `file` or `rule` is matched as written but its notice shows the trimmed text, so the operator is told that a rule or file which exists is defined by no file — `runtime/src/primitives/discover_rule_files.rs:876` — **waived**: only an entry whose value is padded with whitespace reaches it; the notice then names it unknown, so the operator sees the entry applied to nothing, and matching the trimmed value is a behaviour change, not a chore (decided by the rule)
- other: three copies of the 'which file defines which rule ID, and which files could not be read' read, in `disabled_rules_among`, `Disabled::judged_again` and `Disabled::defined_only_by_disabled_files`; each re-lists and re-parses every rule file, and each review-side reader calls `disabled_set` again — `runtime/src/primitives/discover_rule_files.rs:854` — **waived**: each reader answers a different question over the same parsed files (which entries name a rule, which recorded rules are judged again, which rules only disabled files define); one shared map changes no behaviour and is a refactor across three callers, not a mechanical fix (decided by the rule)
- other: `DisabledEntry`, `DisabledRuleEntry`, `validate_disabled_entries`, `validate_disabled_rule_entries` and the one-line `validate_disabled_entry` wrapper are the same shape twice, differing in the first field's name and the error variant — `runtime/src/primitives/discover_rule_files.rs:620` — **waived**: two entry kinds with different fields and error variants; a generic over both adds indirection for two call sites and changes no behaviour (decided by the rule)
- convention: the registry comment above `SECTIONS`' `review` entry names the readers of `disabled-rule-files` as `discover-rule-files` and `dashboard` and of `disabled-rules` as `discover-rule-files` alone, but the dashboard reads `disabled-rules` too (AC18) and `disabled_set` is read by `write-review`, `write-analysis`, `compute-review-scope`, `check-review-gate`, `check-departures` and the exec walker for both keys — `runtime/src/schema/config_keys.rs:91` — **fixed** (decided by the rule)
- convention: the doc comment of `MIN_REASON_LEN` says it is the minimum of a disabled-rule-file reason, but it is also the bound of `[[review.disabled-rules]]`, `[[review.exempt-paths]]` (through `reasoned_entry`) and `[review] re-reads-off` (fix_rounds.rs) — `runtime/src/primitives/discover_rule_files.rs:50` — **fixed** (decided by the rule)
- convention: the JSON sample in docs/shared-constitution.md step 5 omits `parts`, `parts-count` and `form`, which `resolve-constitutions` now returns, so the page's authoritative-looking output has drifted from what the tool writes — `docs/shared-constitution.md:82` — **fixed** (decided by the rule)
- convention: docs/configuration.md says a malformed `[[review.exempt-paths]]` entry halts 'either primitive' and a malformed disabled entry halts 'either command', but since task 24 `check-review-gate` (so the `done` transition) halts on each of them too, through `compute-review-scope` — `docs/configuration.md:91` — **fixed** (decided by the rule)
- convention: `every_recognized_key_reports_nothing` is named for every recognized key but its sample holds no `[[review.disabled-rules]]` or `[[review.exempt-paths]]` entry, so removing either table from the registry leaves it green — `runtime/src/schema/config_keys.rs:453` — **fixed** (decided by the rule)
- other: the module doc says a stored verdict is current while "five things hold" and lists them, but `standing` also requires that neither the rule nor a rule it names was toggled (AC19), a sixth condition the list omits — `runtime/src/primitives/rule_verdicts.rs:15` — **fixed** (decided by the rule)
- other: the test helper's doc says each test here "but those of spec 025's toggles" calls the four-argument `standing` with no rule disabled, but no toggle test lives in this module; the toggle tests are in discover_rule_files.rs — `runtime/src/primitives/rule_verdicts.rs:905` — **fixed** (decided by the rule)
- other: `run`'s and `derive_rule_fields`' `# Errors` sections omit the halt on a malformed `[[review.disabled-rules]]` or `[[review.disabled-rule-files]]` entry, which `load_universe`'s doc and `write-analysis --help` both state — `runtime/src/primitives/write_analysis.rs:157` — **fixed** (decided by the rule)
- other: docs/analyze.md says the operator confirms only a hard-fail or blocking finding's deferral, and that "a person confirms every gating deferral and the rule decides the rest"; the command also puts a gating finding's design-subject edit and an advisory real bug to the operator — `docs/analyze.md:13` — **fixed** (decided by the rule)
- other: analyze.md step 21 says `decided-by` is required "when any live finding is newly deferred or waived", but the writer requires it only for a new decision a person made; a decision the rule made (step 19's default for an advisory waiver) is stored as `decided-by: rule` with no author, and step 21 also never names the `by-rule` flag step 19 says to mark — `framework/commands/analyze.md:88` — **fixed** (decided by the rule)
- other: `load_rules` strips the disabled rules from each file it digests with `.without(&disabled.rules)`, and no test or mutant needs it: removing the call changes nothing the walk can observe — `runtime/src/interpreter/payload.rs:1931` — **waived**: `.without` keeps load_rules' loaded files the same as rule_verdicts::load_universe, the derivation every analysis reader shares (plan, Analysis honors the list), and the walker's assessable filter is its second guard; removing it changes no result (decided by the rule)
- other: the `disabled-rules` entries in the two `bound_lists` lists that 025 added (performReview at payload.rs:605, assessSpecQuality at :1813) have no test and no mutant, so past the read size nothing proves the list moves to the request's lists file with a `disabled-rules-count` — `runtime/src/interpreter/payload.rs:605` — **fixed** (decided by the rule)
- other: a `performReview` request keeps the `re-enabled` block inline past the read size, though `re-enabled.paths` grows with the spec's code scope, where every other list that grows with entries moves to the request's lists file — `runtime/src/interpreter/payload.rs:565` — **waived**: the request's re-enabled block grows past the read size only beyond about 800 re-enabled paths at the default, a scope no project here produces; bounding it moves a structured block, not a list, which is a design change for 080's bound (decided by the rule)
- other: the `PayloadError::ConfigUnreadable` variant doc says the config 'cannot be read or parsed, or its specs-root is invalid', yet a malformed `[[review.disabled-rules]]` or `[[review.disabled-rule-files]]` entry in a config that parses now halts `load_rules` through it too — `runtime/src/interpreter/payload.rs:103` — **fixed** (decided by the rule)
- perf: under `ductus exec review` a pass's finding under a disabled rule is accepted into the walk and refused only by the last step, write-review, which halts the walk and discards every pass's output — `runtime/src/interpreter/mod.rs:1315` — **waived**: the request names the disabled rules, so a pass returning a finding under one is a pass ignoring its request; write-review's refusal then halts the walk loudly, with nothing recorded wrong (decided by the rule)
- convention: the PerformReviewRequest doc comment states the field order and which fields follow `pass`, and omits `disabled-rules` and `re-enabled`, which 025 put between `loaded-rule-files` and `passes-run` — `runtime/src/schema/extensions.rs:385` — **fixed** (decided by the rule)
- convention: the AssessSpecQualityRequest `loaded-rule-files` doc says only a listed file the walk could not read is absent; a file a `[[review.disabled-rule-files]]` entry disables is absent too — `runtime/src/schema/extensions.rs:82` — **fixed** (decided by the rule)
- convention: the module doc and the handle_assessments doc say an assessSpecQuality step asks about each loaded rule of its tier once; since 082 a rule with a current verdict is not asked, and since 025 a disabled rule is not asked — `runtime/src/interpreter/mod.rs:12` — **fixed** (decided by the rule)
- other: the walker's halt-with-an-error-envelope sequence (take the code, render the message, emit_error, return Errored) is written out at six sites rather than once — `runtime/src/interpreter/mod.rs:367` — **waived**: the four-line halt sequence differs at each site by its error code and message; one helper changes no behaviour and is a refactor of walker code this change did not touch (decided by the rule)
- other: `run`'s `# Errors` doc stops at the pre-025 refusals: it omits the refusal of a finding under a disabled rule (`findings[idx].rule`, AC11), the halts `discover_rule_files::disabled_set` raises on a malformed `[[review.disabled-rules]]` / `[[review.disabled-rule-files]]` entry (`InvalidDisabledRule`, `InvalidDisabledRuleFile`, `Toml`), and the `Git` error `re_enabled::to_record` returns when a cut-short run's HEAD or record cannot be read — `runtime/src/primitives/write_review.rs:547` — **fixed** (decided by the rule)
- simplicity: `entries.contains(entry)` in `resolve_scope`'s `re_enable_unread` is always true, since `refuse_unread_outside_the_scope(args, &entries)?` has already refused every `unread` entry the scope does not hold, so the conjunct is a dead branch that no test can kill — `runtime/src/primitives/write_review.rs:1065` — **fixed** (decided by the rule)
- bug: mutant M24 of fix-round-record.py no longer compiles since task 24 wrapped review_half_block's return type, so run.py reports it ERROR (never killed) and the list exits non-zero — `scripts/mutation/fix-round-record.py:184-190` — **fixed** (decided by the rule)
- other: the mutation list's header says the result's `ownership` is absent on a later review, but since task 17 a later review that a re-enabled rule or file owes reports it — `scripts/mutation/first-review-scope-086.py:7-8` — **fixed** (decided by the rule)
- other: compute's `# Errors` section does not name the errors `re_enabled::since` can return, which check-review-gate's `malformed_setting` now depends on — `runtime/src/primitives/compute_review_scope.rs:213-229` — **fixed** (decided by the rule)
- perf: the review record at HEAD is read and parsed three times per compute-review-scope call before the one `load_review_record` reads from disk — `runtime/src/primitives/compute_review_scope.rs:554-556` — **waived**: three parses of one record's frontmatter, a few dozen lines, per compute-review-scope call; threading one parse through three readers changes no result (decided by the rule)
- convention: review_owed_block joins every re-enabled rule file and rule name uncapped, where the file's own render_paths caps a named list at three with `(+N more)`, so a project that disabled many rules singly gets a message that grows with its entries — `runtime/src/primitives/check_review_gate.rs:459` — **fixed** (decided by the rule)
- perf: scenario_question_block reloads `Host` (two config reads) to take a project name `run_with_lint` already holds — `runtime/src/primitives/check_review_gate.rs:1593` — **fixed** (decided by the rule)
- convention: ReviewBlock's `disabled-rules` and `disabled-rule-files` docs say each is what the run "stood down when the run was recorded", but a run cut short (a skipped pass, a budget stop, or an unread code entry while a re-enable is owed) records the union of the current derivation and what the record at HEAD names, so the field can name a rule or file that was not disabled in that run — `runtime/src/schema/primitives.rs:200` — **fixed** (decided by the rule)
- convention: ReEnabled.reason's doc enumerates why what a record names disabled could not be read (repository lacks the `reviewed-against`, configuration there does not parse, a rule file unreadable) but omits the two other cases `re_enabled::recorded` reports, a record that names no `reviewed-against` and one whose `reviewed-against` names no commit; compute-review-scope's description repeats the same list — `runtime/src/schema/primitives.rs:1620` — **fixed** (decided by the rule)
- convention: OwedAt::Now's doc says a done spec owing a review "for code, or holding what only a review clears" is owed now, but task 17 also makes a re-enabled rule or rule file owe one `now` on a done spec; the enum doc, which renders into the result's schema, was not updated, while compute-review-scope's description was — `runtime/src/schema/primitives.rs:1430` — **fixed** (decided by the rule)
- convention: `ReviewGateBlock::ReviewOwed`'s doc comment, which renders as the type's schema contract, lists only three causes of a review owed (code changed since the last review, a record holding what only a review clears, an unjudged criterion) and omits the one spec 025 AC23 added: a rule file or rule the last review ran with disabled that is judged again since. `CHECK_REVIEW_GATE`'s description (runtime/src/schema/descriptions.rs) and `review_owed_block` already name it. The neighbouring `CheckReviewGateResult` doc says 'A blocked gate is a domain outcome ... never an operational error' and does not say a malformed setting halts the gate as an error (task 24, CFG-ENV-008); the statement stays true of a block, but the contract is silent on the halt. — `runtime/src/schema/primitives.rs:8466` — **fixed** (decided by the rule)
- bug: ReadSnapshot::read (via read_observed) takes a dangling symbolic link inside the project for an absent file, so a guarded rewrite creates a new file over the link, though is_missing's own contract in the same module says a dangling link is a file that exists and cannot be read, which no caller may take for never written; read_text_if_present and read_record honour it — `runtime/src/primitives/mod.rs:1846` — **waived**: only a dangling symbolic link where a pipeline file belongs reaches it, a layout no command writes; answering it as an error changes the read guard of about twenty primitives, a behaviour change, not a chore (decided by the rule)
- convention: collapse_whitespace's doc comment names its sharers as the disabled-rule-file notice, the shared-constitution description and append-question's comparison key, but 025's per-rule notice (discover_rule_files.rs, the disabled-rule notice) and fix_rounds.rs's re-reads-off reason call it too, so the enumeration is stale — `runtime/src/primitives/mod.rs:3508` — **fixed** (decided by the rule)
- convention: the RENDER_STATUS description lists the summary items rendered_markdown carries and leaves out the `Disabled rules:` line AC18 added, so the canonical contract of the view omits one of its lines — `runtime/src/schema/descriptions.rs:54` — **fixed** (decided by the rule)
- convention: the CHECK_DEPARTURES description says only a malformed `[[review.disabled-rule-files]]` entry halts the call, but a malformed `[[review.disabled-rules]]` entry halts it too (AC13, which 025's plan names for 073) — `runtime/src/schema/descriptions.rs:43` — **fixed** (decided by the rule)
- convention: the DASHBOARD description says each disabled-rules entry's `rule` is carried `as written and none validated`, but an entry with no `rule`, a non-string `rule` or a non-table value fails the read with a bare TOML parse error (no entry index), halting `dashboard` and `render-status` — `runtime/src/schema/descriptions.rs:53` — **fixed** (decided by the rule)
- convention: two doc comments omit what 025 added: `config_items` documents `the disabled rule files and the unknown config keys` and no `Disabled rules:` item, and `run_as` lists the lists the file form moves without `config`'s `disabled-rule-files` and `disabled-rules` — `runtime/src/primitives/pipeline_view.rs:613` — **fixed** (decided by the rule)
- convention: dashboard.rs's `the_registry_recognizes_every_key_this_reader_reads` checks `DuctusConfig`, `ReviewConfig` and `DisabledRuleFile` against the config-key registry but not the `DisabledRule` struct the dashboard now reads, so `rule` is the one field this reader reads that the test does not hold to the registry — `runtime/src/primitives/dashboard.rs:1705` — **fixed** (decided by the rule)
- convention: framework/reference/review.md's Window and coverage `unread` bullet says to pass `[]` only when every entry was read, with no exception, while step 3 of framework/commands/review.md says a `re-enabled.paths` entry no pass owes (as when the stack does not select the re-enabled file) is not unread at step 11; and the re-enabled bullet above it credits write-review's description with 'a code entry a pass owes and leaves unread keeps the debt', which neither the description nor the code says — `framework/reference/review.md:389` — **fixed** (decided by the rule)
- convention: framework/reference/analyze.md:215 writes the installer as `/{project}`, so the installer's `{project}` substitution turns it into the adopter's project name in the installed copy ('`/myapp` installs only the surfaces' files'), where the command that installs is always `/ductus`; .ductus/reference/analyze.md reads '`/ductus` installs' only because this repository's project is named ductus — `framework/reference/analyze.md:215` — **fixed** (decided by the rule)
- convention: [Unreleased] is empty although 025's runtime changes since ductus-v0.68.0 landed with no changelog entry, unlike the specs 022, 041 and 066 whose impl commits each wrote theirs — `runtime/CHANGELOG.md:5` — **fixed** (decided by the rule)
- convention: the spec's Resolved Question on a category entry says `BE-AUTHN` is "the largest of 70 categories", a count its stated method does not give: at dbd1cad75, IDs matching `[A-Z]+-[A-Z]+-[0-9]+` fall in 69 categories (294 IDs) and all 307 headings in 72, with BE-AUTHN's 19 the largest in both — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- convention: the Non-goals entry on a CLI shortcut says `/ductus:status` (AC) surfaces the list, the criterion number left out; it is AC6 (and AC18 for rules) — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- convention: the spec's Affected files table names sections and files the change did not touch: `framework/commands/review.md` has no Behavior or Output section (Instructions step 2 holds the selection; Output and Notes for adopters are in `framework/reference/review.md`), `framework/commands/status.md` says nothing of disabled files (the `render-status` primitive renders the line), and `framework/templates/project/ductus-toml.md` does not exist — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- convention: the plan's Overview (`§Behavior step 5`), its Affected Files row for `framework/commands/review.md` (§Behavior step 5, §Output, §Notes for adopters) and its Exit code invariance paragraph (`the Output section of the updated review.md`) name sections the command file does not have; selection is Instructions step 2 and the rest is in `framework/reference/review.md`, which has its own row — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- convention: the plan's Trade-offs cite `Spec body line 68's (if it exists) qualifier` and `the Q3 resolution`, both stale: the qualifier is now a row of the Affected files table, far from line 68 (a line number in a plan), and the spec's Resolved Questions hold no question about a lint script — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- convention: the plan's Technical Decisions item 3 words the unknown-file warning `(no such file in framework/rules/)`; the code and AC3's own note say `no such file in the rule-file directory` — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- convention: the spec's Resolved Question on `reason`'s minimum and AC1 state the 16-codepoint bound as a figure, and the plan's validation bullet says only `AC1's minimum`; neither names the constant that holds it, `MIN_REASON_LEN` in `runtime/src/primitives/discover_rule_files.rs`, which `configuration-cross.md` `CFG-CONST-004` asks a plan introducing a ranged value to name (the code complies: reasoned_entry compares against MIN_REASON_LEN and the doc comments name it) — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- other: [rules] surfaces is validated only when a rule directory exists, while disabled entries are validated always — `runtime/src/primitives/discover_rule_files.rs` — **waived**: with no rule directory nothing is selected, so the unread surfaces value changes no result; when it is validated is 033's degenerate-surfaces contract, not this change
- other: `RuleEdits::between` builds `defined` from the judged files only, so while another file is judged whole a loaded rule naming an ID defined only in a disabled project-authored file is judged again — `runtime/src/primitives/rule_verdicts.rs` — **waived**: the effect is one extra judgment of that rule, never a missed or wrong verdict, since judging again is the side spec 082's reuse errs to; the trigger needs a disabled project-authored file another loaded rule cites while a file is judged whole (decided by the rule)
- other: the dashboard lists every disabled entry's `file` as written, a duplicate twice and one with a short `reason` included, where discover-rule-files halts on the second and applies only the first of a duplicate — `runtime/src/primitives/dashboard.rs` — **waived**: the dashboard shows the config as written, which is AC6's visibility; validation belongs to discover-rule-files, which halts review and analysis on a malformed entry (AC4, AC7) and warns on a duplicate (AC5), so no run acts on what the line shows (decided by the rule)
- other: "loaded" means read in §Rules (a disabled file is read for its IDs) and judged in step 11's load-conditioned yields and the record's rule-digest — `framework/reference/analyze.md` — **waived**: §Rules' next sentence says a disabled file is read for its rule IDs and judged by neither command, and step 11 names the file discover-rule-files lists under disabled as excluded where it means the judged set, so each use says which set it means (decided by the rule)
- other: no exec-walk test sends a citation of a disabled file's rule through check-rule-ids — `runtime/src/interpreter/mod.rs` — **waived**: the walk seeds check-rule-ids from the unfiltered rule-files list, which only payload::load_rules filters, and the host-path test pins a disabled file's rule resolving through check_rule_ids::run; pinning it through the walker needs a procedure with the citation step the walker test does not run (decided by the rule)
- convention: plan.md's gate bullet attributes the pass-with-notice design to "the operator's decision in 025's review, 2026-12-18", but the operator chose the recommended disposition (fix in this run) of a finding; the notice design is the agent's, so the constitution's §recommendations form is "the agent's recommendation, adopted by the operator, 2026-12-18" — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/consolidate.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/groom.md`
- `.claude/commands/ductus/help.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/plan.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/specify.md`
- `.claude/commands/ductus/target.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/groom.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/plan.md`
- `.githooks/pre-commit`
- `.githooks/pre-push`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-configure.md`
- `.pi/prompts/ductus-consolidate.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-groom.md`
- `.pi/prompts/ductus-help.md`
- `.pi/prompts/ductus-implement.md`
- `.pi/prompts/ductus-plan.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-specify.md`
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `README.md`
- `docs/runtime.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/configure/pi.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/bootstrap/hooks/ductus-pre-push`
- `framework/commands/amend.md`
- `framework/commands/clarify.md`
- `framework/commands/consolidate.md`
- `framework/commands/fold.md`
- `framework/commands/groom.md`
- `framework/commands/help.md`
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/specify.md`
- `framework/commands/target.md`
- `framework/reference/audit.md`
- `framework/reference/fold.md`
- `framework/reference/groom.md`
- `framework/reference/implement.md`
- `framework/reference/plan.md`
- `framework/rules/performance-backend.md`
- `framework/rules/quality-cross.md`
- `framework/rules/security-backend.md`
- `framework/rules/security-frontend.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `install.sh`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/src/host.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/primitives/analyze_subjects.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifact_size.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unfolded_specs.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/code_rule.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/commit_tag.rs`
- `runtime/src/primitives/create_feature.rs`
- `runtime/src/primitives/create_plan_artifacts.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/derive_dependencies.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/derive_routing_candidates.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/gate_confirm.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/installed_paths.rs`
- `runtime/src/primitives/line_citations.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/process_waivers.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/prune_plan.rs`
- `runtime/src/primitives/prune_project.rs`
- `runtime/src/primitives/prune_project/moves.rs`
- `runtime/src/primitives/prune_tasks.rs`
- `runtime/src/primitives/read_deprecation_labels.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_feature.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/rewrite_spec_links.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/shipped_rule_ids.txt`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/tasks_counter.rs`
- `runtime/src/primitives/validate_frontmatter.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/commit_kinds_hook.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/config_unknown_keys.rs`
- `runtime/tests/consolidate_hook.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/groom_command.rs`
- `runtime/tests/index_file_env_startup.rs`
- `runtime/tests/mcp.rs`
- `runtime/tests/mixed_corpus.rs`
- `runtime/tests/plan_command.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/size_hook.rs`
- `runtime/tests/specify_command.rs`
- `runtime/tests/walker.rs`
- `scripts/audit/README.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/command-flag-hint-parity.sh`
- `scripts/audit/lib.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/primitive-promotion-candidates.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/gen-claude-commands.sh`
- `scripts/gen-configure-mcp.sh`
- `scripts/gen-help-tables.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-rule-ids.sh`
- `scripts/measure-command-cost.py`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/checked-task-prose-079.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/compare-and-set-041.py`
- `scripts/mutation/containment-and-bounds-067.py`
- `scripts/mutation/corpus-walk-visits-once-022.py`
- `scripts/mutation/criterion-ticks-outside-the-digest.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departures-bounded.py`
- `scripts/mutation/destination-checks.py`
- `scripts/mutation/dotted-sequential-names-051.py`
- `scripts/mutation/exec-fold-write-spec-body-022.py`
- `scripts/mutation/gitignore-layer-named-022.py`
- `scripts/mutation/line-citation-strip-066.py`
- `scripts/mutation/line-number-citations-067.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/outward-link-reads-067.py`
- `scripts/mutation/owner-reviews-067-checks.py`
- `scripts/mutation/pending-commit-index-018.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/pruned-task-number.py`
- `scripts/mutation/quoted-heading-forms-067.py`
- `scripts/mutation/real-bug-definition-079.py`
- `scripts/mutation/render-help.py`
- `scripts/mutation/reopen-measure.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-022-task-43.py`
- `scripts/mutation/review-022-task-46.py`
- `scripts/mutation/review-022-task-48.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/rewrite-decision-079.py`
- `scripts/mutation/routing-status-and-slugs-022.py`
- `scripts/mutation/rule-headings-fences-008.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scenario-listing-drops-022.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/session-file-containment.py`
- `scripts/mutation/site-anchors-020.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-view-fit-022.py`
- `scripts/mutation/status-view-identity.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/stored-waiver-fixes-079-a.py`
- `scripts/mutation/stored-waiver-fixes-079-b.py`
- `scripts/mutation/suffixed-task-number.py`
- `scripts/mutation/tool-loading.py`
- `scripts/mutation/undecodable-attribution-083.py`
- `scripts/mutation/undecodable-feature-dirs-022.py`
- `scripts/mutation/undecodable-tracked-paths-022.py`
- `scripts/mutation/undecodable-untracked-specs-022.py`
- `scripts/mutation/unlistable-spec-root-022.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/unreviewed-code-084.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/mutation/writecode-no-incomplete-task-022.py`
- `scripts/stale-literals.sh`
- `scripts/tests/test-audit-family-cases.sh`
- `scripts/tests/test-departure-attribution.sh`
- `scripts/tests/test-gen-claude-commands.sh`
- `scripts/tests/test-gen-help-tables.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-lint-rule-ids.sh`
- `scripts/tests/test-mutation-run.py`
- `specs/000-slash-commands/analysis.md`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/spec.md`
- `specs/000-slash-commands/tasks.md`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/review.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/002-project-scaffolding/tasks.md`
- `specs/003-bootstrap-automation/review.md`
- `specs/003-bootstrap-automation/scenarios/a-language-with-no-template-of-its-name.md`
- `specs/007-govern-workflow/spec.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/data-model.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/independent-review-findings-await-the-owner.md`
- `specs/008-security-rules/scenarios/x-frame-options-carries-one-strength.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/010-agent-autonomy/review.md`
- `specs/011-brownfield-process/analysis.md`
- `specs/011-brownfield-process/plan.md`
- `specs/011-brownfield-process/review.md`
- `specs/011-brownfield-process/spec.md`
- `specs/011-brownfield-process/tasks.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/013-text-first-artifacts/plan.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/tasks.md`
- `specs/015-tarball-fetch/analysis.md`
- `specs/015-tarball-fetch/plan.md`
- `specs/015-tarball-fetch/review.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/016-cross-cutting-rules/scenarios/applicable-rules-consistency-check.md`
- `specs/016-cross-cutting-rules/spec.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/analysis.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/review.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/018-adopter-owned-pre-commit/tasks.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
- `specs/019-config-decisions/tasks.md`
- `specs/020-code-review/analysis.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/spec.md`
- `specs/021-runtime-boundary/review.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/apply-manifest-substitution-contract.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/config-readers-name-unknown-keys.md`
- `specs/022-deterministic-runtime/scenarios/constitution-excerpts-as-skill-resources.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/dashboard-primitive.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/extension-request-hygiene.md`
- `specs/022-deterministic-runtime/scenarios/mcp-arg-unknown-field-strictness.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/runtime-primitive-structural-bugs.md`
- `specs/022-deterministic-runtime/scenarios/unreadable-scenario-is-reported.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-bundling.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-canonicalize-paths.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/analysis.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
- `specs/024-rule-loader/spec.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/review.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md`
- `specs/026-framework-self-audit/scenarios/family-23-sweep-target-manifest-parity.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/030-cross-service-references/plan.md`
- `specs/030-cross-service-references/spec.md`
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/033-rule-surface-setting/spec.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/036-quality-cross-rules/spec.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/review.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/040-configurable-specs-dir/analysis.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/041-task-pruning/analysis.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/a-pruned-task-number-is-never-reissued.md`
- `specs/041-task-pruning/scenarios/a-suffixed-task-number-is-a-task.md`
- `specs/041-task-pruning/scenarios/plan-records-the-design-as-it-stands.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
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
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/049-rename-govern-to-ductus/analysis.md`
- `specs/049-rename-govern-to-ductus/plan.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-hand-off-prompt-carries-the-closing-line.md`
- `specs/050-constitution/scenarios/reports-end-with-the-remaining-work.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/analysis.md`
- `specs/051-branch-scoped-spec-numbering/data-model.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/review.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/055-shared-constitution/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/analysis.md`
- `specs/057-analyze-artifact-and-record-relocation/plan.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/data-model.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/analysis.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/review.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/059-project-in-a-repository-subdirectory/tasks.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/analysis.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/review.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/061-updates-track-the-latest-release-tag/tasks.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/review.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/spec.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-review-states-what-it-read.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-supplied-summary-carries-the-loops-account.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/process-decisions-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-reads-every-cell-path-and-sets-deleted-files-apart.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-union.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/scope-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/review.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/deprecation-labels-are-read-by-the-runtime.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
- `specs/067-analyze-and-audit-checks/scenarios/frontmatter-severity-tiers-on-both-sides.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-link-grammar-is-the-shared-one.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/070-performance-frontend-rules/analysis.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/review.md`
- `specs/072-governing-documents-stay-within-one-read/spec.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/073-decided-rule-departures-are-recorded/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/079-review-and-analysis-work-converges/analysis.md`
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
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/tasks.md`
- `specs/082-rule-assessments-converge-across-runs/data-model.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/083-commit-attribution/analysis.md`
- `specs/083-commit-attribution/plan.md`
- `specs/083-commit-attribution/review.md`
- `specs/083-commit-attribution/spec.md`
- `specs/083-commit-attribution/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/data-model.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/review.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/analysis.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/inbox.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

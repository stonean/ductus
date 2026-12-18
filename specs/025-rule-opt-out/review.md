---
spec: 025-rule-opt-out
last-run: 2026-12-18T17:06:27Z
reviewed-against: 7249e6a39819da25d34a6646a5d14863fa0eb42b
diff-base: 7249e6a39819da25d34a6646a5d14863fa0eb42b
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 2
scope: 2
unread: []
excluded: 0
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 0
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
    digest: f3edc5054e34296fca3e338d4e207d4169915a962c406c18ea3ad6ab0ed67db0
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
    digest: ca81366e6df34e389ef89a0094e72f9416e1e32a580f7ad19efdeb5c773eaee3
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
  fixed: 5
  deferred: 0
  waived: 0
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

The review AC3's and AC9's added citations owed, over the window from 7249e6a3 (base-source last-review, the run that judged all 23 criteria and read every scope entry whole): the scope is the two uncommitted artifacts, specs/025-rule-opt-out/spec.md and plan.md, edited by /ductus:analyze's step-15 grounding (40 claims listed by its reader, 34 grounded, 3 corrected, the 3 in AC3's note and AC9 cited in the criteria's text by the operator's decision, 2026-12-18). Both were read whole by the criteria part, which had read the four loaded rule files whole (182,812 bytes) and ran all five passes over them: no finding, and five observations, slips the grounding edits made (a symbol that does not exist, a rule-file count, the readers of disabled_set, a tense, a section's location), each fixed in the run. The fix round is exempt: its paths, spec.md and plan.md, are design subjects /ductus:analyze reads again before done. The criteria step judged all 23 criteria again at 7249e6a3 against the code the first run's fixes changed (git diff 1d8b6276..7249e6a3 -- runtime/src), with cargo test --lib (4,230 passed) and the walker, review_command, config_unknown_keys, result_sizes, status_view_bound, parity and mcp integration suites passing; all 23 are met. No code is in the window, so no code pass had a file to read. AGENTS.md was read from the session's project instructions; no shared constitution is registered.

1 fix round(s): 0 re-read, 0 diff-checked, 1 exempt, 0 not re-read. Exempt: round 1.

0 of 0 commits in the window left a path to no spec.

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

- AC1 — met: discover_rule_files.rs reasoned_entry (trimmed chars().count() against MIN_REASON_LEN = 16) and apply_disabled_filter (exact basename); every_malformed_entry_halts_naming_its_index_and_field and the_reason_length_counts_codepoints_not_bytes pass at 7249e6a39; the 15-codepoint example measures 15
- AC2 — met: discover_rule_files.rs apply_disabled_filter emits the disabled-rule-file and (no-op) notices with collapse_whitespace; disabled_rule_file_drops_selected_file_with_notice, disabled_rule_file_non_selected_is_a_no_op_notice and reason_whitespace_is_collapsed_in_the_notice pass
- AC3 — met: AC3 re-read whole: its note's claims hold (Inputs in framework/commands/review.md names the rule-file directory for each repository; a grep of specs/*/spec.md finds the unknown-file warning only in 025); apply_disabled_filter warns `no such file in the rule-file directory`, non-fatal; disabled_rule_file_unknown_warns passes
- AC4 — met: validate_disabled_entries runs in compute before selection and returns InvalidDisabledRuleFile naming index and field, never setting blocking; every_malformed_entry_halts_naming_its_index_and_field, a_malformed_entry_halts_after_well_formed_ones and a_malformed_entry_halts_with_no_rule_directory pass
- AC5 — met: apply_disabled_filter's seen list pushes `duplicate disabled-rule-file: <f> — entry [N] ignored` and applies the first; duplicate_disabled_rule_file_first_applies_rest_warn passes
- AC6 — met: dashboard.rs load_config carries disabled-rule-files and pipeline_view.rs config_items renders the line; ductus_toml_disabled_rule_files_extracted, the_file_form_moves_the_disabled_rule_files and the status_view_bound integration suite pass at HEAD (dashboard.rs and pipeline_view.rs changed by doc comments only)
- AC7 — met: config_keys.rs registers both keys (the_registry_answers_for_sections_keys_entries_and_tables, tests/config_unknown_keys.rs pass at HEAD, whose diff adds a disabled-rules fields assertion); a malformed entry halts a_malformed_entry_halts_the_analysis_record, all_validates_the_disabled_entries_and_not_the_surfaces and load_rules_halts_on_a_config_that_does_not_parse
- AC8 — met: no carve-out in apply_disabled_filter, which matches any basename; all_selects_every_file_past_surfaces_and_the_disabled_filter disables security-backend.md and passes
- AC9 — met: AC9 re-read whole: framework/commands/review.md Inputs documents [[review.disabled-rule-files]] (file, reason of at least 16 codepoints, exclusion from step 2, a malformed entry failing fast), the schema is in this spec's body, and 020's AC11 is the tech-stack-verified gate it cites
- AC10 — met: disabled_set/derive, rule_verdicts::load_universe and payload::load_rules leave a listed file's rules out while selected and rule-files keep them; a_disabled_file_is_read_and_never_judged_and_its_entry_toggles_the_judged_set and an_exec_analysis_asks_about_no_rule_of_a_disabled_file pass; check_rule_ids still resolves a citation
- AC11 — met: discover_rule_files.rs disabled_rules_among emits `disabled-rule: <ID> — <reason> (<config>)` and rule_verdicts/payload/list_rules drop only that rule; a_rule_entry_disables_its_rule_alone_with_its_notice and a_finding_under_a_disabled_rule_is_refused_and_one_beside_it_recorded pass (payload.rs and write_review.rs changed since, tests still pass)
- AC12 — met: framework/commands/analyze.md step 11 and framework/reference/review.md Report a defect under its owner state the return of a hand-off; the assessSpecQuality and performReview requests carry disabled-rules (an_exec_analysis_names_a_disabled_rule_and_halts_on_a_malformed_rule_entry, perform_review_names_the_disabled_rules_in_every_pass, which now also covers the list-file form, pass); a judge's routing is no test's
- AC13 — met: validate_disabled_rule_entries through reasoned_entry returns InvalidDisabledRule naming index and field, read by discover-rule-files, write-analysis, the exec walker, check-departures (a_disabled_rule_is_still_defined_and_a_malformed_rule_entry_halts) and write_review; key registered in config_keys.rs, tests pass
- AC14 — met: disabled_rules_among warns `unknown disabled-rule: <ID> ...` and continues, and matches a deprecated rule like any other; unknown_duplicate_and_no_op_rule_entries_each_get_their_notice and a_rule_entry_disables_its_rule_alone_with_its_notice (QUAL-TEST-002 deprecated, successor still listed) pass
- AC15 — met: disabled_rules_among pushes the duplicate and the (no-op) notices for a disabled or unselected file; unknown_duplicate_and_no_op_rule_entries_each_get_their_notice passes
- AC16 — met: disabled_rules_among reads no tier; a_rule_entry_disables_its_rule_alone_with_its_notice (MUST QUAL-TEST-001) and unknown_duplicate_and_no_op_rule_entries_each_get_their_notice (MUST FE-A11Y-001) pass
- AC17 — met: rule-files keeps a disabled rule, check_rule_ids resolves its citation with missing_count 0 (a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it passes), and framework/commands/analyze.md step 14 skips a rule named under disabled-rules
- AC18 — met: pipeline_view.rs config_items renders `Disabled rules: {N} ({config}) — {IDs}` and collapses under Cut::DisabledRules; the_disabled_rules_line_names_the_ids_and_collapses_to_its_count and the_disabled_rules_are_carried_and_the_file_form_moves_them pass; not re-driven by the binary at HEAD, whose last build predates the review fixes, the first review's probe having printed the line
- AC19 — met: rule_verdicts.rs standing makes Stale each toggled rule and each rule whose names meet the toggled set (its module doc now says six conditions), write_analysis writes disabled-rules; a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it passes; a stored decision's expiry rests on process-decisions' not-firing rule, which no test names for a disabled rule
- AC20 — met: a disable keeps the rule in digest, texts and rule-files (LoadedRuleFile::without) and analyze.md step 11 and reference/review.md state the whole-Statement rule; the judging is a model's, so no test drives it, as the plan states
- AC21 — met: write_analysis.rs and check_departures.rs leave a disabled rule's departure entry with no finding and no waived verdict; a_departure_for_a_disabled_rule_waives_nothing_until_it_is_re_enabled and a_disabled_rule_is_still_defined_and_a_malformed_rule_entry_halts pass
- AC22 — met: this spec's body states the schema (AC11, AC13), framework/commands/review.md Inputs documents [[review.disabled-rules]], framework/bootstrap/ductus.md shows `rule = "BE-METRIC-001"` (the_installer_documents_the_registry passes), and framework/constitution.md's Filename suffix paragraph states a project may disable a whole file or one rule, with a mandatory reason, never from citation checks
- AC23 — met: re_enabled.rs since, compute_review_scope.rs owes_a_review/owed_at and write_review record the sets; check_review_gate.rs review_half_block names re_enabled, halts via malformed_setting, and since 7249e6a39 passes a `re-enabled` block holding only a reason with the Unexamined::Disabled notice; a_re_enabled_rule_file_owes_a_review_until_one_is_committed, a_re_enabled_rule_file_holds_done_until_a_review_is_committed, a_malformed_setting_halts_the_gate_rather_than_passing_with_guidance, a_passing_gate_names_what_it_could_not_read_of_the_last_review_s_disabled_sets (both directions) and the capped-names assertion in review_owed_block's test pass

## Observations

- convention: the Resolved Question on stored verdicts cites `Currency::RuleFilesChanged` in `runtime/src/primitives/rule_verdicts.rs`, a symbol that does not exist; the member is `NoReuse::RuleFilesChanged` (the plan says no `Currency` or `NoReuse` member was added) — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- convention: the *A rule ID, never a category* answer says its counts were taken `over the 12 rule files` of each ref, but `ductus-v0.49.7` holds 11 rule files (12 at `dbd1cad75`); the 187, 294, 109 and 81 themselves re-derive exactly — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- convention: the *What per-rule disabling costs* answer says `discover_rule_files`, `rule_verdicts::load_universe` and `write_review` each read the entries through `disabled_set`; `discover-rule-files` validates through `validate_disabled_entries` and builds through `derive`, as the plan's One derivation section says, and only the other readers call `disabled_set` — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- convention: the *A re-enabled rule or file owes a review* answer says `runtime/src/primitives/write_review.rs` names no disabled rule or file, which was true when decided and is false now (it refuses a finding under a disabled rule and writes both disabled sets) — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- convention: the plan's Exit code invariance paragraph says the malformed-entry halt is `called out again in the Output section of the updated review.md`; the Output section of `framework/reference/review.md` holds the stdout summary only, and the configuration-error and `blocking` statement is in item 5 of Resolve target and scope — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

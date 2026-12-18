"""Mutation list for spec 025's AC11 and AC13 to AC16: the one derivation of
what `.ductus/config.toml` disables names the rules `[[review.disabled-rules]]`
stands down. Every entry is validated through the check the file entries
share, a malformed one halting `discover-rule-files` and the derivation the
other readers call with `InvalidDisabledRule` naming its index and field; each
entry gets one notice in config order, its reason collapsed, a duplicate, an
unknown rule (naming any rule file that could not be read) or a no-op one
worded as such; a rule is disabled only where a file the run judges defines
it, matched exactly; `disabled-rules` lists them sorted, its count beside it,
and moves to the list file past the read size
(`runtime/src/primitives/discover_rule_files.rs`); and the shared registry
holds the key, so no reader reports it unknown
(`runtime/src/schema/config_keys.rs`).

From M20, AC11, AC12, AC17 and AC19 at an analysis: each reader that judges
a rule leaves a disabled one out of the rules it judges while its file's
digest and texts keep it (`rule_verdicts.rs`' `without` and `load_universe`,
`discover_rule_files.rs`' `list_rules`, the exec walker's `load_rules`);
`standing` judges each rule toggled since the record and each rule naming
one; `write-analysis` records `disabled-rules` and compares against it; the
exec request names the disabled rules; and `rule-files` keeps them, so a
citation resolves.

From M35, AC11, AC12 and AC18 at a review and at status: `write-review`
refuses a finding under a rule an entry disables or only disabled files
define (`write_review.rs`, `discover_rule_files.rs`'
`defined_only_by_disabled_files`); the review request names the disabled
rules (`interpreter/payload.rs`); and the dashboard carries them, moved to
the list file past the read size, for the status view's `Disabled rules:`
line (`dashboard.rs`, `pipeline_view.rs`).

From M44, AC23: a spec's review record names the rule files and rules its run
had disabled, `[]` when no file is, the project's none, and a run cut short by
a skipped pass or a budget stop, or leaving a code entry unread while a
re-enable is owed, the union with the record at `HEAD`
(`write_review.rs`, `re_enabled.rs`' `to_record`); `compute-review-scope`
reads what the record at `HEAD` names, a record from before the field from
the configuration at its `reviewed-against`, naming a failed read in
`reason` (`re_enabled.rs`' `recorded` and `since`), and what of it the
configuration judges again (`discover_rule_files.rs`' `judged_again`), which
owes a review, now on a `done` spec, and joins the spec's code to the scope
after `owed_by` (`compute_review_scope.rs`); the gate names it
(`check_review_gate.rs`); every review request carries it
(`interpreter/payload.rs`); and `invalidate-review`, `prune-review`,
`relocate-audit-records` and `rewrite-decision` keep the sets.

From M88, AC23 beside a malformed setting: `check-review-gate` halts on each
configuration error `compute-review-scope` raises from the working tree's
configuration, as `/ductus:review` and `/ductus:analyze` halt on it, and still
passes with guidance on a window it cannot read (`check_review_gate.rs`'
`review_half_block` and `malformed_setting`; `CFG-ENV-008`).

From M97, AC23 on a run cut short over a record at `HEAD` whose disabled set
cannot be read: `to_record` carries that record's `reason`, and the report's
Summary, generated or supplied, names the set unknown rather than reading as a
complete union (`re_enabled.rs`, `write_review.rs`' `unknown_disabled_summary`;
`QUAL-CLAIM-001`).

Run with `python3 scripts/mutation/run.py scripts/mutation/disabled-rules-025.py
[ID ...]`; see run.py for the format. This file is data, read with
ast.literal_eval: keep every value a literal. An id is never reused: a
mutation that no longer applies is removed, and the next one takes the next
free number. When the code a mutation anchors on changes, update the anchor in
the same change; `run.py --check` names every anchor that no longer matches
exactly once.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    (
        'M1 a review or an analysis validates no rule entry',
        'src/primitives/discover_rule_files.rs',
        '    let disabled_rules = validate_disabled_rule_entries(config.review.as_ref(), &config_path)?;',
        '    let disabled_rules =\n        validate_disabled_rule_entries(config.review.as_ref(), &config_path).unwrap_or_default();',
        'discover_rule_files::tests::every_malformed_rule_entry_halts_naming_its_index_and_field',
    ),
    (
        'M2 the shared derivation validates no rule entry',
        'src/primitives/discover_rule_files.rs',
        '    let rule_entries = validate_disabled_rule_entries(config.review.as_ref(), &config_path)?;',
        '    let rule_entries =\n        validate_disabled_rule_entries(config.review.as_ref(), &config_path).unwrap_or_default();',
        'discover_rule_files::tests::every_malformed_rule_entry_halts_naming_its_index_and_field',
    ),
    (
        'M3 a rule entry is read for a file',
        'src/primitives/discover_rule_files.rs',
        '            reasoned_entry(entry, RULE)',
        '            reasoned_entry(entry, FILE)',
        'discover_rule_files::tests::every_malformed_rule_entry_halts_naming_its_index_and_field',
    ),
    (
        'M4 a malformed rule entry is named as a file entry',
        'src/primitives/discover_rule_files.rs',
        '                .map_err(|problem| PrimitiveError::InvalidDisabledRule {',
        '                .map_err(|problem| PrimitiveError::InvalidDisabledRuleFile {',
        'discover_rule_files::tests::every_malformed_rule_entry_halts_naming_its_index_and_field',
    ),
    (
        'M5 a repeated rule entry applies again',
        'src/primitives/discover_rule_files.rs',
        '        if seen.contains(&rule) {',
        '        if false && seen.contains(&rule) {',
        'discover_rule_files::tests::unknown_duplicate_and_no_op_rule_entries_each_get_their_notice',
    ),
    (
        'M6 a rule only unjudged files define is disabled',
        'src/primitives/discover_rule_files.rs',
        '        if files.iter().any(|file| judged.iter().any(|j| j == file)) {',
        '        if !files.is_empty() {',
        'discover_rule_files::tests::unknown_duplicate_and_no_op_rule_entries_each_get_their_notice',
    ),
    (
        'M7 an unreadable rule file goes unnamed',
        'src/primitives/discover_rule_files.rs',
        '            notices.push(if unread.is_empty() {',
        '            notices.push(if true {',
        'discover_rule_files::tests::an_unreadable_rule_file_is_named_in_the_unknown_warning',
    ),
    (
        'M8 disabled-rules keeps config order',
        'src/primitives/discover_rule_files.rs',
        '    disabled.sort();\n    disabled\n',
        '    disabled\n',
        'discover_rule_files::tests::unknown_duplicate_and_no_op_rule_entries_each_get_their_notice',
    ),
    (
        'M9 a rule notice keeps the reason as written',
        'src/primitives/discover_rule_files.rs',
        '                "disabled-rule: {shown} — {} ({config_name})",\n                super::collapse_whitespace(&flatten_line(reason))',
        '                "disabled-rule: {shown} — {} ({config_name})",\n                flatten_line(reason)',
        'discover_rule_files::tests::a_rule_entry_disables_its_rule_alone_with_its_notice',
    ),
    (
        'M10 a review resolves rules against every file',
        'src/primitives/discover_rule_files.rs',
        '                &all,\n                &selected,\n                &mut notices,',
        '                &all,\n                &all,\n                &mut notices,',
        'discover_rule_files::tests::unknown_duplicate_and_no_op_rule_entries_each_get_their_notice',
    ),
    (
        'M11 an analysis resolves rules against a disabled file',
        'src/primitives/discover_rule_files.rs',
        '        .filter(|name| !files.contains(name))',
        '        .filter(|_| true)',
        'discover_rule_files::tests::unknown_duplicate_and_no_op_rule_entries_each_get_their_notice',
    ),
    (
        'M12 an analysis names no disabled rule',
        'src/primitives/discover_rule_files.rs',
        '            rules_out = derived.rules;',
        '            drop(derived.rules);',
        'discover_rule_files::tests::a_rule_entry_disables_its_rule_alone_with_its_notice',
    ),
    (
        'M13 disabled-rules-count reads zero',
        'src/primitives/discover_rule_files.rs',
        '        disabled_rules_count: rules_out.len(),',
        '        disabled_rules_count: 0,',
        'discover_rule_files::tests::a_rule_entry_disables_its_rule_alone_with_its_notice',
    ),
    (
        'M14 past the read size disabled-rules stays inline',
        'src/primitives/discover_rule_files.rs',
        '        result.disabled_rules = Vec::new();\n',
        '',
        'discover_rule_files::tests::past_the_read_size_disabled_rules_moves_to_the_file',
    ),
    (
        'M15 the list file holds no disabled-rules',
        'src/primitives/discover_rule_files.rs',
        '    if !result.disabled_rules.is_empty() {\n        lists["disabled-rules"] = serde_json::json!(&result.disabled_rules);\n    }\n',
        '',
        'discover_rule_files::tests::past_the_read_size_disabled_rules_moves_to_the_file',
    ),
    (
        'M16 the registry does not hold the key',
        'src/schema/config_keys.rs',
        '            ("disabled-rules", &["rule", "reason"]),\n',
        '',
        'discover_rule_files::tests::the_registry_recognizes_every_key_this_reader_reads',
    ),
    (
        'M17 the shared derivation emits no rule notice',
        'src/primitives/discover_rule_files.rs',
        '    let rules = disabled_rules_among(rule_entries, dir, all, &judged, &mut notices, config_name);',
        '    let rules = disabled_rules_among(rule_entries, dir, all, &judged, &mut Vec::new(), config_name);',
        'discover_rule_files::tests::a_rule_entry_disables_its_rule_alone_with_its_notice',
    ),
    (
        'M18 a category prefix disables its rules',
        'src/primitives/discover_rule_files.rs',
        '        let Some(files) = defined.get(rule) else {',
        '        let Some(files) = defined\n            .iter()\n            .find(|(id, _)| id.starts_with(rule))\n            .map(|(_, files)| files)\n        else {',
        'discover_rule_files::tests::unknown_duplicate_and_no_op_rule_entries_each_get_their_notice',
    ),
    (
        'M19 the exec walk carries on past a malformed rule entry',
        'src/primitives/discover_rule_files.rs',
        '    let rule_entries = validate_disabled_rule_entries(config.review.as_ref(), &config_path)?;',
        '    let rule_entries =\n        validate_disabled_rule_entries(config.review.as_ref(), &config_path).unwrap_or_default();',
        'interpreter::tests::an_exec_analysis_names_a_disabled_rule_and_halts_on_a_malformed_rule_entry',
    ),
    (
        'M20 a loaded file keeps its disabled rules among those judged',
        'src/primitives/rule_verdicts.rs',
        '        self.rules.retain(|rule| !disabled.contains(&rule.id));\n',
        '',
        'discover_rule_files::tests::a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it',
    ),
    (
        'M21 write-analysis judges over a disabled rule',
        'src/primitives/rule_verdicts.rs',
        '                LoadedRuleFile::read(&format!("{rel}/{name}"), &content).without(&disabled.rules),',
        '                LoadedRuleFile::read(&format!("{rel}/{name}"), &content),',
        'discover_rule_files::tests::a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it',
    ),
    (
        'M22 discover-rule-files lists a disabled rule in its verdicts',
        'src/primitives/discover_rule_files.rs',
        '            loaded.push(LoadedRuleFile::read(&file, &content).without(&result.disabled_rules));',
        '            loaded.push(LoadedRuleFile::read(&file, &content));',
        'discover_rule_files::tests::a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it',
    ),
    (
        'M23 the exec walk asks about a disabled rule',
        'src/interpreter/payload.rs',
        '            if disabled.disables_rule(&section.id) {\n                continue;\n            }\n',
        '',
        'interpreter::tests::an_exec_analysis_names_a_disabled_rule_and_halts_on_a_malformed_rule_entry',
    ),
    (
        'M24 a re-enabled rule reads as not fired',
        'src/primitives/rule_verdicts.rs',
        '                && !toggled.contains(&rule.id)\n',
        '',
        'discover_rule_files::tests::a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it',
    ),
    (
        'M25 a rule naming a toggled rule is reused',
        'src/primitives/rule_verdicts.rs',
        '                && rule.names.is_disjoint(&toggled)\n',
        '',
        'discover_rule_files::tests::a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it',
    ),
    (
        'M26 a re-enable toggles nothing',
        'src/primitives/rule_verdicts.rs',
        '        .chain(\n            prior\n                .disabled_rules\n                .iter()\n                .filter(|id| !disabled.contains(id)),\n        )\n',
        '',
        'discover_rule_files::tests::a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it',
    ),
    (
        'M27 write-analysis records no disabled rule',
        'src/primitives/write_analysis.rs',
        '        disabled: universe.disabled_rules.clone(),\n',
        '',
        'discover_rule_files::tests::a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it',
    ),
    (
        'M28 the record leaves disabled-rules unwritten',
        'src/primitives/write_analysis.rs',
        '        out.push_str("disabled-rules:\\n");',
        '        out.push_str("disabled-rule:\\n");',
        'write_analysis::tests::the_rule_fields_read_back_through_the_loader',
    ),
    (
        'M29 write-analysis compares against no disabled rule',
        'src/primitives/write_analysis.rs',
        '        rule_verdicts::standing(repo, feature_dir, &universe.files, &universe.disabled_rules);',
        '        rule_verdicts::standing(repo, feature_dir, &universe.files, &[]);',
        'discover_rule_files::tests::a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it',
    ),
    (
        'M30 the exec walk compares against no disabled rule',
        'src/interpreter/payload.rs',
        '        rule_verdicts::standing(repo, feature_dir, &digested, &loaded.disabled_rules)',
        '        rule_verdicts::standing(repo, feature_dir, &digested, &[])',
        'interpreter::tests::an_exec_analysis_names_a_disabled_rule_and_halts_on_a_malformed_rule_entry',
    ),
    (
        'M31 the request names no disabled rule',
        'src/interpreter/payload.rs',
        '        loaded_rule_files: string_array(context, LOADED_RULE_FILES_KEY),\n        disabled_rules: string_array(context, DISABLED_RULES_KEY),',
        '        loaded_rule_files: string_array(context, LOADED_RULE_FILES_KEY),\n        disabled_rules: Vec::new(),',
        'interpreter::tests::an_exec_analysis_names_a_disabled_rule_and_halts_on_a_malformed_rule_entry',
    ),
    (
        'M32 the walk seeds no disabled rule',
        'src/interpreter/mod.rs',
        '                payload::DISABLED_RULES_KEY.into(),',
        '                "no-such-key".into(),',
        'interpreter::tests::an_exec_analysis_names_a_disabled_rule_and_halts_on_a_malformed_rule_entry',
    ),
    (
        'M33 rule-files leaves a disabled rule out, so its citation stops resolving',
        'src/primitives/discover_rule_files.rs',
        '        let rules = parse_rule_sections(&content)\n            .into_iter()\n',
        '        let rules = parse_rule_sections(&content)\n            .into_iter()\n            .filter(|section| !result.disabled_rules.contains(&section.id))\n',
        'discover_rule_files::tests::a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it',
    ),
    (
        'M34 a departure waives a disabled rule',
        'src/primitives/rule_verdicts.rs',
        '                LoadedRuleFile::read(&format!("{rel}/{name}"), &content).without(&disabled.rules),',
        '                LoadedRuleFile::read(&format!("{rel}/{name}"), &content),',
        'write_analysis::tests::a_departure_for_a_disabled_rule_waives_nothing_until_it_is_re_enabled',
    ),
    (
        'M35 write-review records a finding under a rule an entry disables',
        'src/primitives/write_review.rs',
        '        if disabled.disables_rule(&finding.rule) || only_in_disabled_files.contains(&finding.rule) {',
        '        if only_in_disabled_files.contains(&finding.rule) {',
        'write_review::tests::a_finding_under_a_disabled_rule_is_refused_and_one_beside_it_recorded',
    ),
    (
        'M36 write-review records a finding only a disabled file defines',
        'src/primitives/write_review.rs',
        '        if disabled.disables_rule(&finding.rule) || only_in_disabled_files.contains(&finding.rule) {',
        '        if disabled.disables_rule(&finding.rule) {',
        'write_review::tests::a_finding_under_a_disabled_rule_is_refused_and_one_beside_it_recorded',
    ),
    (
        'M37 write-review refuses nothing under a disabled rule',
        'src/primitives/write_review.rs',
        '    refuse_a_finding_under_a_disabled_rule(args, repo)\n',
        '    discover_rule_files::disabled_set(repo)\n',
        'write_review::tests::a_finding_under_a_disabled_rule_is_refused_and_one_beside_it_recorded',
    ),
    (
        'M38 a rule an enabled file also defines reads as disabled',
        'src/primitives/discover_rule_files.rs',
        '        inside.retain(|id| !outside.contains(id));\n',
        '',
        'write_review::tests::a_finding_under_a_disabled_rule_is_refused_and_one_beside_it_recorded',
    ),
    (
        'M39 an unreadable enabled file is read as defining nothing',
        'src/primitives/discover_rule_files.rs',
        '                return std::collections::BTreeSet::new();\n',
        '                continue;\n',
        'write_review::tests::a_finding_under_a_disabled_rule_is_refused_and_one_beside_it_recorded',
    ),
    (
        'M40 the review request names no disabled rule',
        'src/interpreter/payload.rs',
        '        loaded_rule_files,\n        disabled_rules: string_array(context, DISABLED_RULES_KEY),',
        '        loaded_rule_files,\n        disabled_rules: Vec::new(),',
        'interpreter::payload::tests::perform_review_names_the_disabled_rules_in_every_pass',
    ),
    (
        'M41 the dashboard reads no disabled rule',
        'src/primitives/dashboard.rs',
        '    let disabled_rules: Vec<String> = review.disabled_rules.into_iter().map(|d| d.rule).collect();',
        '    let disabled_rules: Vec<String> = review.disabled_rules.into_iter().map(|_| String::new()).take(0).collect();',
        'dashboard::tests::the_disabled_rules_are_carried_and_the_file_form_moves_them',
    ),
    (
        'M42 past the read size the dashboard keeps disabled-rules inline',
        'src/primitives/dashboard.rs',
        '        result.config.disabled_rules = None;\n',
        '',
        'dashboard::tests::the_disabled_rules_are_carried_and_the_file_form_moves_them',
    ),
    (
        'M43 the status view shows no Disabled rules line',
        'src/primitives/pipeline_view.rs',
        '    if config.present && !disabled_rules.is_empty() {',
        '    if false && !disabled_rules.is_empty() {',
        'pipeline_view::tests::the_disabled_rules_line_names_the_ids_and_collapses_to_its_count',
    ),
    (
        'M44 a record stating disabled-rule-files is read as one from before the field',
        'src/primitives/re_enabled.rs',
        '    if let Some(files) = &record.disabled_rule_files {',
        '    if let Some(files) = &None::<Vec<String>> {',
        'compute_review_scope::tests::a_record_from_before_the_field_reads_the_configuration_it_ran_under',
    ),
    (
        'M45 a record from before the field names no file its configuration disabled',
        'src/primitives/re_enabled.rs',
        '        .filter_map(|entry| reasoned_entry(entry, "file").ok())\n',
        '        .filter_map(|entry| reasoned_entry(entry, "file").ok())\n        .take(0)\n',
        'compute_review_scope::tests::a_record_from_before_the_field_reads_the_configuration_it_ran_under',
    ),
    (
        'M46 a reviewed-against the repository lacks reads as nothing disabled',
        'src/primitives/re_enabled.rs',
        '            return Ok(unknown(format!(\n                "the repository does not hold its `reviewed-against` {shown}"\n            )));',
        '            return Ok(Recorded::default());',
        'compute_review_scope::tests::a_legacy_read_that_fails_is_named_and_owes_nothing_by_itself',
    ),
    (
        'M47 a configuration that does not parse there reads as nothing disabled',
        'src/primitives/re_enabled.rs',
        '        return Ok(unknown(format!("{name} does not parse at {shown}")));',
        '        let _ = name;\n        return Ok(Recorded::default());',
        'compute_review_scope::tests::a_legacy_read_that_fails_is_named_and_owes_nothing_by_itself',
    ),
    (
        'M48 a rule file that could not be read is not named',
        'src/primitives/re_enabled.rs',
        '        if !unread.is_empty() {',
        '        if false && !unread.is_empty() {',
        'compute_review_scope::tests::a_rule_file_that_cannot_be_read_is_named_in_the_reason',
    ),
    (
        'M49 a re-enable is returned only with a reason',
        'src/primitives/re_enabled.rs',
        '    Ok((block.owes() || block.reason.is_some()).then_some(block))',
        '    Ok(block.reason.is_some().then_some(block))',
        'compute_review_scope::tests::a_re_enabled_rule_file_owes_a_review_until_one_is_committed',
    ),
    (
        'M50 a record naming no run names what it had disabled',
        'src/primitives/re_enabled.rs',
        '    let Some(record) = record.filter(|record| record.last_run.is_some()) else {',
        '    let Some(record) = record else {',
        'compute_review_scope::tests::a_record_naming_no_run_names_nothing_re_enabled',
    ),
    (
        'M51 a file the directory no longer holds reads as judged again',
        'src/primitives/discover_rule_files.rs',
        '            .filter(|file| all.contains(file) && !self.files.contains(file))',
        '            .filter(|file| !self.files.contains(file))',
        'compute_review_scope::tests::what_no_run_judges_now_is_not_re_enabled',
    ),
    (
        'M52 a file an entry still disables reads as judged again',
        'src/primitives/discover_rule_files.rs',
        '            .filter(|file| all.contains(file) && !self.files.contains(file))',
        '            .filter(|file| all.contains(file))',
        'compute_review_scope::tests::a_re_enabled_rule_file_owes_a_review_until_one_is_committed',
    ),
    (
        'M53 a rule its own entry still disables reads as judged again',
        'src/primitives/discover_rule_files.rs',
        '                !self.disables_rule(rule)\n                    && defined',
        '                defined',
        'compute_review_scope::tests::what_no_run_judges_now_is_not_re_enabled',
    ),
    (
        'M54 a rule only disabled files define reads as judged again',
        'src/primitives/discover_rule_files.rs',
        '                        by.iter().any(|file| !self.files.iter().any(|d| d == file))\n',
        '                        !by.is_empty()\n',
        'compute_review_scope::tests::what_no_run_judges_now_is_not_re_enabled',
    ),
    (
        'M55 a rule of a re-enabled file is named under its own ID too',
        'src/primitives/discover_rule_files.rs',
        '                            && !by.iter().any(|file| again.iter().any(|a| a == file))\n',
        '',
        'compute_review_scope::tests::a_rule_whose_file_is_also_re_enabled_is_counted_under_the_file',
    ),
    (
        'M56 a rule no file defines reads as judged again',
        'src/primitives/discover_rule_files.rs',
        '                    && defined.get(rule.as_str()).is_some_and(|by| {',
        '                    && defined.get(rule.as_str()).is_none_or(|by| {',
        'compute_review_scope::tests::what_no_run_judges_now_is_not_re_enabled',
    ),
    (
        'M57 a run cut short names only what is disabled now',
        'src/primitives/re_enabled.rs',
        '    if cut_short && let Ok(project) = ProjectRepository::discover(repo) {',
        '    if false && cut_short && let Ok(project) = ProjectRepository::discover(repo) {',
        'write_review::tests::a_cut_short_run_names_the_union_with_the_record_at_head',
    ),
    (
        'M58 a finished run names the union with the record at HEAD too',
        'src/primitives/re_enabled.rs',
        '    if cut_short && let Ok(project) = ProjectRepository::discover(repo) {',
        '    if let Ok(project) = ProjectRepository::discover(repo) {',
        'write_review::tests::a_cut_short_run_names_the_union_with_the_record_at_head',
    ),
    (
        'M59 a budget stop does not cut a run short',
        'src/primitives/write_review.rs',
        '    let keeps = window.re_enable_unread || loop_record.as_ref().is_some_and(|r| r.budget_stop);',
        '    let keeps = window.re_enable_unread || loop_record.as_ref().is_some_and(|_| false);',
        'write_review::tests::a_cut_short_run_names_the_union_with_the_record_at_head',
    ),
    (
        'M60 a skipped pass does not cut a run short',
        'src/primitives/write_review.rs',
        '    let union = !args.skipped_passes.is_empty() || keeps;',
        '    let union = keeps;',
        'write_review::tests::a_cut_short_run_names_the_union_with_the_record_at_head',
    ),
    (
        'M61 the project record names the disabled sets',
        'src/primitives/write_review.rs',
        '    if subject.feature().is_none() {\n        return Ok(None);\n    }\n    let union =',
        '    let union =',
        'write_review::project_record::a_project_review_records_the_unclaimed_commit_in_the_spec_roots_record',
    ),
    (
        'M62 nothing disabled writes no disabled-rule-files',
        'src/primitives/write_review.rs',
        '        let _ = writeln!(fm, "disabled-rule-files: []");',
        '',
        'write_review::tests::a_specs_record_names_what_its_run_had_disabled',
    ),
    (
        'M63 a disabled rule is never written',
        'src/primitives/write_review.rs',
        '    if !disabled.rules.is_empty() {\n        let _ = writeln!(fm, "disabled-rules:");',
        '    if false {\n        let _ = writeln!(fm, "disabled-rules:");',
        'write_review::tests::a_specs_record_names_what_its_run_had_disabled',
    ),
    (
        'M64 a re-enable owes no review',
        'src/primitives/compute_review_scope.rs',
        '        || re_enabled.is_some_and(ReEnabled::owes)\n',
        '',
        'compute_review_scope::tests::a_re_enabled_rule_file_owes_a_review_until_one_is_committed',
    ),
    (
        'M65 a re-enable on a done spec waits for its next reopening',
        'src/primitives/compute_review_scope.rs',
        '        && !re_enabled.is_some_and(ReEnabled::owes)\n',
        '',
        'compute_review_scope::tests::a_re_enabled_rule_file_owes_a_review_until_one_is_committed',
    ),
    (
        'M66 a re-enable reads none of the spec code on a later review',
        'src/primitives/compute_review_scope.rs',
        '    } else if block.as_ref().is_some_and(ReEnabled::owes) {',
        '    } else if false && block.as_ref().is_some_and(ReEnabled::owes) {',
        'compute_review_scope::tests::a_re_enabled_rule_file_owes_a_review_until_one_is_committed',
    ),
    (
        'M67 the code a re-enable reads is named as changed',
        'src/primitives/compute_review_scope.rs',
        '            (&mut reads, &mut dropped),',
        '            (scope, excluded),',
        'compute_review_scope::tests::a_re_enabled_rule_file_owes_a_review_until_one_is_committed',
    ),
    (
        'M68 the code a re-enable reads stays excluded',
        'src/primitives/compute_review_scope.rs',
        '        for path in &block.paths {\n            excluded.remove(path);\n',
        '        for path in &block.paths {\n',
        'compute_review_scope::tests::a_re_enables_code_leaves_excluded_and_names_only_what_nothing_else_holds',
    ),
    (
        'M69 a path the scope holds already is named in paths',
        'src/primitives/compute_review_scope.rs',
        '            .filter(|path| !scope.contains(path))\n            .collect();',
        '            .collect();',
        'compute_review_scope::tests::a_re_enables_code_leaves_excluded_and_names_only_what_nothing_else_holds',
    ),
    (
        'M70 the gate names no re-enabled rule',
        'src/primitives/check_review_gate.rs',
        '    if let Some(block) = re_enabled.filter(|block| block.owes()) {',
        '    if let Some(block) = re_enabled.filter(|_| false) {',
        'check_review_gate::tests::a_review_owed_for_a_re_enable_names_what_is_judged_again',
    ),
    (
        'M71 a block naming only a reason is named in the gate',
        'src/primitives/check_review_gate.rs',
        '    if let Some(block) = re_enabled.filter(|block| block.owes()) {',
        '    if let Some(block) = re_enabled {',
        'check_review_gate::tests::a_review_owed_for_a_re_enable_names_what_is_judged_again',
    ),
    (
        'M72 the gate is given no re-enabled block',
        'src/primitives/check_review_gate.rs',
        '            scope.re_enabled.as_ref(),',
        '            None,',
        'check_review_gate::tests::a_re_enabled_rule_file_holds_done_until_a_review_is_committed',
    ),
    (
        'M73 the result carries no re-enabled block',
        'src/primitives/compute_review_scope.rs',
        '        re_enabled: scope.re_enabled.clone(),',
        '        re_enabled: None,',
        'compute_review_scope::tests::a_re_enabled_block_past_the_read_size_is_in_the_list_file',
    ),
    (
        'M74 the list file holds no re-enabled block',
        'src/primitives/compute_review_scope.rs',
        '        object.insert("re-enabled".into(), serde_json::json!(block));',
        '        let _ = (object, block);',
        'compute_review_scope::tests::a_re_enabled_block_past_the_read_size_is_in_the_list_file',
    ),
    (
        'M75 past the read size re-enabled stays inline',
        'src/primitives/compute_review_scope.rs',
        '        result.re_enabled = None;\n',
        '',
        'compute_review_scope::tests::a_re_enabled_block_past_the_read_size_is_in_the_list_file',
    ),
    (
        'M76 the review request names no re-enabled block',
        'src/interpreter/payload.rs',
        '            .and_then(|block| serde_json::from_value(block.clone()).ok()),',
        '            .and_then(|_| None),',
        'interpreter::tests::every_review_request_names_the_re_enabled_block',
    ),
    (
        'M77 a malformed entry is read past when the record names something disabled',
        'src/primitives/re_enabled.rs',
        '        let current = discover_rule_files::disabled_set(repo)?;',
        '        let current = discover_rule_files::disabled_set(repo).unwrap_or_default();',
        'compute_review_scope::tests::a_malformed_entry_halts_a_re_enable_read',
    ),
    (
        'M78 the configuration is read when the record names nothing disabled',
        'src/primitives/re_enabled.rs',
        '    if !recorded.files.is_empty() || !recorded.rules.is_empty() {',
        '    if true {',
        'compute_review_scope::tests::a_malformed_entry_halts_a_re_enable_read',
    ),
    (
        'M79 a rule re-enabled alone owes nothing',
        'src/schema/primitives.rs',
        '        !self.rules.is_empty() || !self.rule_files.is_empty()',
        '        !self.rule_files.is_empty()',
        'compute_review_scope::tests::a_rule_whose_file_is_also_re_enabled_is_counted_under_the_file',
    ),
    (
        'M80 an invalidation drops what its run had disabled',
        'src/primitives/invalidate_review.rs',
        '        "captured-issues",\n',
        '        "disabled-rule-files",\n',
        'invalidate_review::tests::the_disabled_sets_are_kept_as_they_stand',
    ),
    (
        'M81 a cut-short run reads a record at HEAD from before the field as naming nothing',
        'src/primitives/re_enabled.rs',
        '            let before = recorded(&project, &record)?;\n            files.extend(before.files);',
        '            let before = recorded(&project, &record)?;\n            files.extend(record.disabled_rule_files.clone().unwrap_or_default());\n            let _ = before.files;',
        'write_review::tests::a_cut_short_run_over_a_record_from_before_the_field_keeps_what_it_owes',
    ),
    (
        'M82 a re-enable reads the spec own artifacts as code',
        'src/primitives/compute_review_scope.rs',
        '        reads.retain(|path| !is_project_artifact(path, specs_root));\n',
        '',
        'compute_review_scope::tests::a_re_enabled_rule_file_owes_a_review_until_one_is_committed',
    ),
    (
        'M83 a prune drops the disabled sets',
        'src/primitives/prune_review.rs',
        "        .filter(|(at, _)| !removed.contains(at))",
        "        .filter(|(at, line)| !removed.contains(at) && !line.starts_with(\"disabled-\"))",
        'prune_review::tests::an_apply_leaves_the_disabled_sets_as_they_stand',
    ),
    (
        'M84 a relocation drops the disabled sets the artifact holds',
        'src/primitives/relocate_audit_records.rs',
        '            let block_key = legacy_alias(entry.key).unwrap_or(entry.key);',
        '            if entry.key.starts_with("disabled-") {\n                continue;\n            }\n            let block_key = legacy_alias(entry.key).unwrap_or(entry.key);',
        'relocate_audit_records::tests::a_merge_keeps_the_disabled_sets_as_they_stand',
    ),
    (
        'M85 a decision rewrite drops the disabled sets',
        'src/primitives/rewrite_decision.rs',
        '        if !dropped.contains(&at) {\n            spliced.push_str(line);',
        '        if !dropped.contains(&at) && !line.starts_with("disabled-") {\n            spliced.push_str(line);',
        'rewrite_decision::tests::a_rewrite_leaves_the_disabled_sets_as_they_stand',
    ),
    (
        'M86 a run leaving a re-enable code unread clears the debt',
        'src/primitives/write_review.rs',
        '    let keeps = window.re_enable_unread || loop_record.as_ref().is_some_and(|r| r.budget_stop);',
        '    let keeps = loop_record.as_ref().is_some_and(|r| r.budget_stop);',
        'compute_review_scope::tests::a_run_leaving_a_re_enables_code_unread_keeps_the_debt',
    ),
    (
        'M87 an artifact left unread keeps a re-enable debt',
        'src/primitives/write_review.rs',
        '            .any(|entry| !crate::primitives::is_project_artifact(entry, &specs_root));',
        '            .next().is_some();',
        'compute_review_scope::tests::a_run_leaving_a_re_enables_code_unread_keeps_the_debt',
    ),
    (
        'M88 the gate passes with guidance on a malformed setting',
        'src/primitives/check_review_gate.rs',
        '        Err(error) if malformed_setting(&error) => Err(error),\n',
        '',
        'primitives::check_review_gate::tests::a_malformed_setting_halts_the_gate_rather_than_passing_with_guidance',
    ),
    (
        'M89 the gate halts on a window it cannot read',
        'src/primitives/check_review_gate.rs',
        '        Err(error) if malformed_setting(&error) => Err(error),',
        '        Err(error) => Err(error),',
        'primitives::check_review_gate::tests::a_passing_gate_says_when_it_could_not_tell_whether_a_review_is_owed',
    ),
    (
        'M90 the gate passes on a configuration of the wrong type',
        'src/primitives/check_review_gate.rs',
        '        PrimitiveError::Toml { .. }\n            | PrimitiveError::InvalidDisabledRule { .. }',
        '        PrimitiveError::InvalidDisabledRule { .. }',
        'primitives::check_review_gate::tests::a_malformed_setting_halts_the_gate_rather_than_passing_with_guidance',
    ),
    (
        'M91 the gate passes on a malformed disabled rule',
        'src/primitives/check_review_gate.rs',
        '            | PrimitiveError::InvalidDisabledRule { .. }\n',
        '',
        'primitives::check_review_gate::tests::a_malformed_setting_halts_the_gate_rather_than_passing_with_guidance',
    ),
    (
        'M92 the gate passes on a malformed disabled rule file',
        'src/primitives/check_review_gate.rs',
        '            | PrimitiveError::InvalidDisabledRuleFile { .. }\n',
        '',
        'primitives::check_review_gate::tests::a_malformed_setting_halts_the_gate_rather_than_passing_with_guidance',
    ),
    (
        'M93 the gate passes on a malformed exempt path',
        'src/primitives/check_review_gate.rs',
        '            | PrimitiveError::InvalidExemptPath { .. }\n',
        '',
        'primitives::check_review_gate::tests::a_malformed_setting_halts_the_gate_rather_than_passing_with_guidance',
    ),
    (
        'M94 the gate passes on a malformed commit tag',
        'src/primitives/check_review_gate.rs',
        '            | PrimitiveError::InvalidCommitTag { .. }\n',
        '',
        'primitives::check_review_gate::tests::a_malformed_setting_halts_the_gate_rather_than_passing_with_guidance',
    ),
    (
        'M95 a passing gate drops what it could not read of the last review\'s disabled sets',
        'src/primitives/check_review_gate.rs',
        '            .and_then(|block| block.reason)\n            .map(Unexamined::Disabled))),',
        '            .and_then(|block| block.reason)\n            .and(None::<Unexamined>))),',
        'primitives::check_review_gate::tests::a_passing_gate_names_what_it_could_not_read_of_the_last_review_s_disabled_sets',
    ),
    (
        'M96 the review-owed message names every re-enabled rule uncapped',
        'src/primitives/check_review_gate.rs',
        '            render_paths(&named)',
        '            named.join(", ")',
        'primitives::check_review_gate::tests::a_review_owed_for_a_re_enable_names_what_is_judged_again',
    ),
    (
        'M97 a run cut short drops the reason the record at HEAD names its set unknown',
        'src/primitives/re_enabled.rs',
        '            reason = before.reason;\n',
        '',
        'primitives::write_review::tests::a_cut_short_run_names_an_unknown_earlier_set_in_its_summary',
    ),
    (
        'M98 a generated Summary leaves out an unknown earlier disabled set',
        'src/primitives/write_review.rs',
        "    if let Some(unknown) = unknown_disabled_summary(record.disabled.as_ref()) {\n        summary.push(' ');\n        summary.push_str(&unknown);\n    }\n",
        '',
        'primitives::write_review::tests::a_cut_short_run_names_an_unknown_earlier_set_in_its_summary',
    ),
    (
        'M99 a supplied Summary leaves out an unknown earlier disabled set',
        'src/primitives/write_review.rs',
        '        if let Some(unknown) = unknown_disabled_summary(record.disabled.as_ref()) {\n            let _ = write!(summary, "\\n\\n{unknown}");\n        }\n',
        '',
        'primitives::write_review::tests::a_cut_short_run_names_an_unknown_earlier_set_in_its_summary',
    ),
]

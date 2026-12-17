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
        '        disabled_rules: string_array(context, DISABLED_RULES_KEY),',
        '        disabled_rules: Vec::new(),',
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
]

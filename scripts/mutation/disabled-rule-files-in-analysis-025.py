"""Mutation list for spec 025's AC10: an analysis honors
`[[review.disabled-rule-files]]`. `discover-rule-files` under `all`
validates the entries, halting on a malformed one, names each file they
disable under `disabled` and in its notice, keeps it in `selected`, lists
none of its rules in `verdicts`, leaves it out of the closing line, and
moves `disabled` to the list file past the read size
(`runtime/src/primitives/discover_rule_files.rs`); `write-analysis`'s rule
universe leaves it out and halts on a malformed entry
(`rule_verdicts.rs`'s `load_universe`); and the exec walk asks about none of
its rules, names it in the stream and halts on a malformed entry
(`interpreter/payload.rs`'s `load_rules`, `interpreter/mod.rs`'s
`load_rules_once`); `check-departures`, reading the rule files through the
same selection, still knows a disabled file's rules and halts on a malformed
entry (`check_departures.rs`'s `RuleFacts::load`). With no rule-file
directory nothing is said of an entry.

Run with `python3 scripts/mutation/run.py
scripts/mutation/disabled-rule-files-in-analysis-025.py [ID ...]`; see run.py
for the format. This file is data, read with ast.literal_eval: keep every
value a literal. An id is never reused: a mutation that no longer applies is
removed, and the next one takes the next free number. When the code a
mutation anchors on changes, update the anchor in the same change;
`run.py --check` names every anchor that no longer matches exactly once.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    (
        'M1 an analysis validates no disabled entry',
        'src/primitives/discover_rule_files.rs',
        '    let disabled = validate_disabled_entries(config.review.as_ref(), &config_path)?;\n',
        '    let disabled = if args.all {\n        Vec::new()\n    } else {\n        validate_disabled_entries(config.review.as_ref(), &config_path)?\n    };\n',
        'discover_rule_files::tests::all_validates_the_disabled_entries_and_not_the_surfaces',
    ),
    (
        'M2 an analysis disables nothing',
        'src/primitives/discover_rule_files.rs',
        '    let files = disabled_among(file_entries, all, &mut notices, config_name);',
        '    let files: Vec<String> = {\n        let _ = disabled_among(file_entries, all, &mut notices, config_name);\n        Vec::new()\n    };',
        'discover_rule_files::',
    ),
    (
        'M3 the closing line names a disabled file',
        'src/primitives/discover_rule_files.rs',
        '        .filter(|name| !judged_out.iter().any(|out| out == name))',
        '        .filter(|name| !name.is_empty() || judged_out.is_empty())',
        'discover_rule_files::tests::all_selects_every_file_past_surfaces_and_the_disabled_filter',
    ),
    (
        'M4 the result names no disabled file',
        'src/primitives/discover_rule_files.rs',
        '        disabled: args.all.then_some(judged_out),',
        '        disabled: args.all.then(Vec::new),',
        'discover_rule_files::tests::all_selects_every_file_past_surfaces_and_the_disabled_filter',
    ),
    (
        'M5 the stored verdicts judge a disabled file',
        'src/primitives/discover_rule_files.rs',
        '        if index < selected && !disabled.iter().any(|name| *name == chosen[index]) {',
        '        if index < selected {',
        'discover_rule_files::tests::a_disabled_file_is_read_and_never_judged_and_its_entry_toggles_the_judged_set',
    ),
    (
        'M6 with no rule directory every entry reads as unknown',
        'src/primitives/discover_rule_files.rs',
        '    let Some(dir) = dir else {\n        return Ok(Disabled {\n            rules_dir,\n            ..Disabled::default()\n        });\n    };\n    let all = list_rule_files(&dir)?;',
        '    let dir = dir.unwrap_or_default();\n    let all = if dir.as_os_str().is_empty() {\n        Vec::new()\n    } else {\n        list_rule_files(&dir)?\n    };',
        'discover_rule_files::tests::with_no_rule_directory_an_analysis_says_nothing_of_the_entries',
    ),
    (
        'M7 write-analysis judges over a disabled file',
        'src/primitives/rule_verdicts.rs',
        '        if disabled.files.contains(&name) {\n            continue;\n        }\n',
        '',
        'discover_rule_files::tests::a_disabled_file_is_read_and_never_judged_and_its_entry_toggles_the_judged_set',
    ),
    (
        'M8 write-analysis records past a malformed entry',
        'src/primitives/rule_verdicts.rs',
        '    let disabled = discover_rule_files::disabled_set(repo)?;',
        '    let disabled = discover_rule_files::disabled_set(repo).unwrap_or_default();',
        'discover_rule_files::tests::a_malformed_entry_halts_the_analysis_record',
    ),
    (
        'M9 the exec walk asks about a disabled file',
        'src/interpreter/payload.rs',
        '        if disabled.disables(&rel) {\n            continue;\n        }\n',
        '',
        'interpreter::tests::an_exec_analysis_asks_about_no_rule_of_a_disabled_file',
    ),
    (
        'M10 the exec walk carries on past a malformed entry',
        'src/interpreter/payload.rs',
        '    let mut disabled = crate::primitives::discover_rule_files::disabled_set(repo)?;',
        '    let mut disabled =\n        crate::primitives::discover_rule_files::disabled_set(repo).unwrap_or_default();',
        'interpreter::tests::an_exec_analysis_asks_about_no_rule_of_a_disabled_file',
    ),
    (
        'M11 the exec walk names no disabled file',
        'src/interpreter/mod.rs',
        '            self.emit_progress(notice, step.cloned(), None)?;',
        '            drop((notice, step));',
        'interpreter::tests::an_exec_analysis_asks_about_no_rule_of_a_disabled_file',
    ),
    (
        'M12 past the read size disabled stays inline',
        'src/primitives/discover_rule_files.rs',
        '        result.disabled = None;\n',
        '',
        'discover_rule_files::tests::past_the_read_size_disabled_moves_to_the_file',
    ),
    (
        'M13 the list file holds no disabled list',
        'src/primitives/discover_rule_files.rs',
        '    if let Some(disabled) = &result.disabled {\n        lists["disabled"] = serde_json::json!(disabled);\n    }\n',
        '',
        'discover_rule_files::tests::past_the_read_size_disabled_moves_to_the_file',
    ),
    (
        'M14 check-departures reads no disabled file',
        'src/primitives/check_departures.rs',
        '            .flatten()\n            .map(|name| format!("{}/{name}", discovered.rules_dir))',
        '            .flatten()\n            .filter(|name| !discovered.disabled.iter().flatten().any(|d| d == *name))\n            .map(|name| format!("{}/{name}", discovered.rules_dir))',
        'check_departures::tests::a_disabled_file_still_defines_its_rules_and_a_malformed_entry_halts',
    ),
    (
        'M15 check-departures swallows a malformed entry',
        'src/primitives/check_departures.rs',
        '            repo,\n        )?;\n        let files: Vec<String> = discovered',
        '            repo,\n        )\n        .unwrap_or_default();\n        let files: Vec<String> = discovered',
        'check_departures::tests::a_disabled_file_still_defines_its_rules_and_a_malformed_entry_halts',
    ),
]

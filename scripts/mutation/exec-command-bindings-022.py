"""Mutation list for spec 022 task 71: under a session `write-session` wrote,
which names the target alone, `ductus exec plan`, `specify` and `log` bind
what their steps name and no session seeds. Each `lint-markdown` step binds
its subject: `plan`'s the feature directory's markdown files, `specify`'s the
spec file of the feature the walk targets, `log`'s the inbox file its
`append-inbox` step reports writing. `plan`'s `set-status` binds `clarified`
-> `planned`, never the session's `from` and `to`. Each mutation drops,
widens or moves one part of that rule; a test kills each.

Run with `python3 scripts/mutation/run.py scripts/mutation/exec-command-bindings-022.py
[ID ...]`; see run.py for the format. This file is data, read with
ast.literal_eval: keep every value a literal. An id is never reused: a
mutation that no longer applies is removed, and the next one takes the next
free number. When the code a mutation anchors on changes, update the anchor
in the same change; `run.py --check` names every anchor that no longer
matches exactly once.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    (
        "M1 plan's lint steps bind no subject",
        'src/interpreter/stops.rs',
        '        "plan" => Some(LintSubject::FeatureMarkdown),\n',
        '',
        'interpreter::stops::tests::each_command_binds_the_subject_and_transition_its_steps_name interpreter::tests::a_plan_walk_lints_the_feature_directory_and_writes_its_own_transition',
    ),
    (
        "M2 specify's lint step lints the feature directory, not the spec file",
        'src/interpreter/stops.rs',
        '        "specify" => Some(LintSubject::Spec),\n',
        '        "specify" => Some(LintSubject::FeatureMarkdown),\n',
        'interpreter::stops::tests::each_command_binds_the_subject_and_transition_its_steps_name interpreter::tests::a_specify_walk_lints_the_spec_file_alone',
    ),
    (
        "M3 log's lint step binds no subject",
        'src/interpreter/stops.rs',
        '        "log" => Some(LintSubject::Inbox),\n',
        '',
        'interpreter::stops::tests::each_command_binds_the_subject_and_transition_its_steps_name interpreter::tests::a_log_walk_lints_the_inbox_its_append_wrote',
    ),
    (
        "M4 the walk keeps no record of the inbox append-inbox wrote",
        'src/interpreter/mod.rs',
        '            self.inbox_written = Some(path.to_string());\n',
        '            let _ = path;\n',
        'interpreter::tests::a_log_walk_lints_the_inbox_its_append_wrote',
    ),
    (
        "M5 plan's set-status binds the session's from and to",
        'src/interpreter/stops.rs',
        '    (command == "plan").then_some(StatusStep::Bind {\n',
        '    (command == "never").then_some(StatusStep::Bind {\n',
        'interpreter::stops::tests::each_command_binds_the_subject_and_transition_its_steps_name interpreter::tests::a_plan_walk_lints_the_feature_directory_and_writes_its_own_transition',
    ),
    (
        "M6 another command's lint step binds nothing",
        'src/interpreter/mod.rs',
        '                lint_paths = self.lint_subject(subject);\n',
        '                let _ = subject;\n',
        'interpreter::tests::a_plan_walk_lints_the_feature_directory_and_writes_its_own_transition interpreter::tests::a_specify_walk_lints_the_spec_file_alone interpreter::tests::a_log_walk_lints_the_inbox_its_append_wrote',
    ),
    (
        "M7 plan lints the spec file alone, not the feature's markdown",
        'src/interpreter/stops.rs',
        '    Some(crate::primitives::lint_markdown::feature_markdown_glob(\n        &format!("{root}/{feature}"),\n    ))\n',
        '    Some(format!("{root}/{feature}/spec.md"))\n',
        'interpreter::tests::a_plan_walk_lints_the_feature_directory_and_writes_its_own_transition',
    ),
    (
        "M8 every command's set-status binds plan's transition",
        'src/interpreter/stops.rs',
        '    (command == "plan").then_some(StatusStep::Bind {\n',
        '    (!command.is_empty()).then_some(StatusStep::Bind {\n',
        'interpreter::stops::tests::each_command_binds_the_subject_and_transition_its_steps_name interpreter::tests::each_set_status_step_writes_its_own_transition_not_the_sessions',
    ),
    (
        "M9 specify's lint step lints the session's earlier spec, not the one the walk created",
        'src/interpreter/mod.rs',
        '        let retargets_session = (name == "create-feature"\n',
        '        let retargets_session = (name == "never"\n',
        'interpreter::tests::a_specify_walk_lints_the_spec_its_create_feature_step_created',
    ),
]

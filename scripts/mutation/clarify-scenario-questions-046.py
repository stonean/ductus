"""Mutation list for spec 046 task 10 (AC33): a feature-targeted `ductus exec
clarify` walk asks the scenarios' open questions after the spec body's, each
request naming the scenario file its answer goes to as `scenario-path`, without
merging them into the body's list, and a scenario-targeted walk asks the body's
list alone. Each mutation drops, moves, merges or widens one part of that rule;
a test kills each.

Run with `python3 scripts/mutation/run.py scripts/mutation/clarify-scenario-questions-046.py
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
        'M1 the walk asks no scenario question',
        'src/interpreter/mod.rs',
        '            questions.extend(scenarios.iter().cloned());\n',
        '            let _ = scenarios;\n',
        'interpreter::tests::an_exec_clarify_asks_each_scenario_question_after_the_bodys_naming_its_file interpreter::tests::an_exec_clarify_with_only_a_scenario_question_asks_it',
    ),
    (
        "M2 the scenarios' questions are asked before the body's",
        'src/interpreter/mod.rs',
        '            questions.extend(scenarios.iter().cloned());\n',
        '            questions.splice(0..0, scenarios.iter().cloned());\n',
        'interpreter::tests::an_exec_clarify_asks_each_scenario_question_after_the_bodys_naming_its_file',
    ),
    (
        'M3 a scenario-targeted walk asks the scenario questions too',
        'src/interpreter/mod.rs',
        '        if !scenario_targeted\n            && let Some(Value::Array(scenarios)) = self.context.get("scenario-open-questions")\n',
        '        if let Some(Value::Array(scenarios)) = self.context.get("scenario-open-questions")\n',
        'interpreter::tests::a_scenario_targeted_exec_clarify_asks_no_scenario_question',
    ),
    (
        "M4 a scenario question's request names no file",
        'src/interpreter/payload.rs',
        '                    .and_then(|slug| scenario_file(spec_path, slug)),\n',
        '                    .and_then(|_slug: &str| None::<String>),\n',
        'interpreter::tests::an_exec_clarify_asks_each_scenario_question_after_the_bodys_naming_its_file interpreter::tests::an_exec_clarify_with_only_a_scenario_question_asks_it interpreter::payload::tests::ask_clarify_question_names_the_scenario_file_a_scenario_question_lives_in',
    ),
    (
        'M5 a slug that is no plain file name still names a file',
        'src/interpreter/payload.rs',
        "    if slug.is_empty() || slug.starts_with('.') || slug.contains(['/', '\\\\']) {\n        return None;\n    }\n",
        '',
        'interpreter::payload::tests::ask_clarify_question_names_the_scenario_file_a_scenario_question_lives_in',
    ),
    (
        "M6 the scenarios' questions join the body's list",
        'src/interpreter/mod.rs',
        '        let seeded = self.context.remove(payload::CLARIFY_QUESTION_KEY);\n',
        '        self.context.insert("open-questions".into(), Value::Array(questions.clone()));\n        let seeded = self.context.remove(payload::CLARIFY_QUESTION_KEY);\n',
        'interpreter::tests::an_exec_clarify_asks_each_scenario_question_after_the_bodys_naming_its_file',
    ),
]

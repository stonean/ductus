"""Mutation list for spec 022 task 66: `ductus exec implement` stops on a
blocked `check-review-gate` and on an unchecked box at step 9, each a clean
`complete` carrying `halted`, and its two `set-status` steps each bind their
own transition: `planned` -> `in-progress` before a confirmed gate, skipped on
a spec already `in-progress`, and `in-progress` -> `done` after one. Each
mutation drops, widens or moves one part of that rule; a test kills each.

Run with `python3 scripts/mutation/run.py scripts/mutation/exec-implement-stops-022.py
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
        'M1 a blocked gate does not stop the walk',
        'src/interpreter/stops.rs',
        '        "check-review-gate" if result.get("passed") == Some(&Value::Bool(false)) => {\n',
        '        "check-review-gate" if false => {\n',
        'interpreter::stops::tests::a_blocked_gate_stops_and_a_passing_one_does_not interpreter::tests::a_blocked_gate_stops_the_walk_before_its_confirmation_and_writes_no_status',
    ),
    (
        'M2 a passing gate stops the walk too',
        'src/interpreter/stops.rs',
        '        "check-review-gate" if result.get("passed") == Some(&Value::Bool(false)) => {\n',
        '        "check-review-gate" if result.get("passed").is_some() => {\n',
        'interpreter::stops::tests::a_blocked_gate_stops_and_a_passing_one_does_not',
    ),
    (
        'M3 the tally step never stops',
        'src/interpreter/stops.rs',
        '        "read-tasks" if prose.to_lowercase().contains(HALT_ON_UNCHECKED) => {\n',
        '        "read-tasks" if false => {\n',
        'interpreter::stops::tests::an_unchecked_box_stops_only_the_step_carrying_the_phrase interpreter::tests::the_tally_step_stops_on_an_unchecked_box_and_the_first_read_does_not',
    ),
    (
        'M4 every read-tasks step stops, the first read included',
        'src/interpreter/stops.rs',
        '        "read-tasks" if prose.to_lowercase().contains(HALT_ON_UNCHECKED) => {\n',
        '        "read-tasks" => {\n',
        'interpreter::stops::tests::an_unchecked_box_stops_only_the_step_carrying_the_phrase interpreter::tests::the_tally_step_stops_on_an_unchecked_box_and_the_first_read_does_not',
    ),
    (
        'M5 an unchecked done-when clause is rounded up to complete',
        'src/interpreter/stops.rs',
        '            let done_when_open = task.get("done-when-checked") == Some(&Value::Bool(false));\n',
        '            let done_when_open = false;\n',
        'interpreter::stops::tests::an_unchecked_box_stops_only_the_step_carrying_the_phrase',
    ),
    (
        'M6 step 4 does not skip a spec already in-progress',
        'src/interpreter/stops.rs',
        '    if status == Some("in-progress") {\n        return StatusStep::Skip;\n    }\n',
        '',
        'interpreter::stops::tests::each_status_step_binds_its_own_transition interpreter::tests::each_set_status_step_writes_its_own_transition_not_the_sessions',
    ),
    (
        "M7 a confirmed gate's set-status binds step 4's transition",
        'src/interpreter/stops.rs',
        '    if gate_confirmed {\n',
        '    if false {\n',
        'interpreter::stops::tests::each_status_step_binds_its_own_transition interpreter::tests::each_set_status_step_writes_its_own_transition_not_the_sessions',
    ),
    (
        "M8 the walk binds the session's from and to, not the step's",
        'src/interpreter/mod.rs',
        '            if let Some(stops::StatusStep::Bind { from, to }) = transition {\n                bindings.insert("from".into(), Value::String(from.into()));\n                bindings.insert("to".into(), Value::String(to.into()));\n            }\n',
        '',
        'interpreter::tests::each_set_status_step_writes_its_own_transition_not_the_sessions',
    ),
    (
        'M9 the walk merges a stop and goes on',
        'src/interpreter/mod.rs',
        '        let stop = stop_prose.and_then(|prose| stops::domain_stop(name, prose, &result));\n',
        '        let stop: Option<Map<String, Value>> = None;\n',
        'interpreter::tests::a_blocked_gate_stops_the_walk_before_its_confirmation_and_writes_no_status interpreter::tests::the_tally_step_stops_on_an_unchecked_box_and_the_first_read_does_not',
    ),
    (
        'M10 the walk dispatches a skipped set-status step',
        'src/interpreter/mod.rs',
        '        if transition == Some(stops::StatusStep::Skip) {\n',
        '        if false {\n',
        'interpreter::tests::each_set_status_step_writes_its_own_transition_not_the_sessions',
    ),
    (
        "M11 the tally phrase no longer names implement.md's step 9",
        'src/interpreter/stops.rs',
        'pub(super) const HALT_ON_UNCHECKED: &str = "halt with the incomplete-tasks report";\n',
        'pub(super) const HALT_ON_UNCHECKED: &str = "halt with the unfinished-tasks report";\n',
        'interpreter::tests::implement_md_keeps_the_steps_the_stops_and_transitions_read',
    ),
]

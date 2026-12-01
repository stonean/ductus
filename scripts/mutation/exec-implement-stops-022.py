"""Mutation list for spec 022 tasks 66 and 67: `ductus exec implement` stops
on a blocked `check-review-gate`, on an unchecked box at step 9, and, read
before step 1, on a spec that is `draft`, `clarified` or `done`, which step 4
stops on with its message (M12 on), each a clean `complete` carrying
`halted`, and its two `set-status` steps each bind their own transition:
`planned` -> `in-progress` before a confirmed gate, skipped on a spec already
`in-progress`, and `in-progress` -> `done` after one. Each mutation drops,
widens or moves one part of that rule; a test kills each.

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
        'interpreter::stops::tests::an_unchecked_box_stops_only_the_step_carrying_the_phrase interpreter::tests::the_tally_step_stops_on_an_unchecked_done_when_clause_read_tasks_reports',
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
    (
        'M12 the walk never reads step 4\'s stop before step 1',
        'src/interpreter/mod.rs',
        '        if let Some(outcome) = self.stop_before_any_step()? {\n            return Ok(outcome);\n        }\n',
        '',
        'interpreter::tests::step_four_stops_a_draft_clarified_or_done_spec_before_any_step interpreter::tests::the_real_implement_md_stops_a_clarified_spec_at_step_four interpreter::tests::a_host_config_that_cannot_be_read_halts_step_fours_stop',
    ),
    (
        'M13 step 4\'s stop applies to every command',
        'src/interpreter/mod.rs',
        '        if self.procedure.command != "implement" {\n            return Ok(None);\n        }\n        let Some((label, name, location)) =\n',
        '        let Some((label, name, location)) =\n',
        'interpreter::tests::step_four_walks_past_a_planned_or_in_progress_spec_and_other_commands',
    ),
    (
        'M14 step 4 stops a planned or in-progress spec too',
        'src/interpreter/stops.rs',
        '            DONE_QUALIFIER.replace("{slug}", feature)\n        )),\n        _ => None,\n',
        '            DONE_QUALIFIER.replace("{slug}", feature)\n        )),\n        _ => Some(DRAFT_STOP.into()),\n',
        'interpreter::stops::tests::step_four_gives_a_message_only_for_the_statuses_it_stops_on interpreter::tests::step_four_walks_past_a_planned_or_in_progress_spec_and_other_commands',
    ),
    (
        'M15 a draft spec is given the clarified message',
        'src/interpreter/stops.rs',
        '        "draft" => Some(DRAFT_STOP.into()),\n',
        '        "draft" => Some(CLARIFIED_STOP.into()),\n',
        'interpreter::stops::tests::step_four_gives_a_message_only_for_the_statuses_it_stops_on interpreter::tests::step_four_stops_a_draft_clarified_or_done_spec_before_any_step',
    ),
    (
        'M16 a done stop drops the qualifier',
        'src/interpreter/stops.rs',
        '        "done" => Some(format!(\n            "{} {DONE_STOP}",\n            DONE_QUALIFIER.replace("{slug}", feature)\n        )),\n',
        '        "done" => Some(DONE_STOP.into()),\n',
        'interpreter::stops::tests::step_four_gives_a_message_only_for_the_statuses_it_stops_on interpreter::tests::step_four_stops_a_draft_clarified_or_done_spec_before_any_step',
    ),
    (
        "M17 the message keeps the namespace placeholder",
        'src/interpreter/mod.rs',
        '            Value::String(message.replace("{project}", &project)),\n',
        '            Value::String(message),\n',
        'interpreter::tests::step_four_stops_a_draft_clarified_or_done_spec_before_any_step',
    ),
    (
        'M18 an unreadable host config is read as a default namespace',
        'src/interpreter/mod.rs',
        '            Err(err) => {\n                let code = "config-unreadable".to_string();\n                let message = err.to_string();\n                self.emit_error(\n                    code.clone(),\n                    message.clone(),\n                    Some(self.error_location(location)),\n                )?;\n                return Ok(Some(WalkOutcome::Errored { code, message }));\n            }\n        };\n        self.emit_progress(\n            format!("the spec is `{status}`',
        '            Err(_) => String::from("ductus"),\n        };\n        self.emit_progress(\n            format!("the spec is `{status}`',
        'interpreter::tests::a_host_config_that_cannot_be_read_halts_step_fours_stop',
    ),
    (
        "M19 the stop phrase no longer names implement.md's step 4",
        'src/interpreter/stops.rs',
        'pub(super) const STOP_BEFORE_TASKS: &str = "before any task is walked, changing nothing";\n',
        'pub(super) const STOP_BEFORE_TASKS: &str = "before any task runs, changing nothing";\n',
        'interpreter::tests::implement_md_keeps_the_steps_the_stops_and_transitions_read interpreter::tests::the_real_implement_md_stops_a_clarified_spec_at_step_four interpreter::stops::tests::step_four_messages_are_the_ones_implement_md_and_the_constitution_give',
    ),
    (
        "M20 the draft message drifts from implement.md's",
        'src/interpreter/stops.rs',
        'const DRAFT_STOP: &str = "Spec has unresolved open questions. Run `/{project}:clarify` first.";\n',
        'const DRAFT_STOP: &str = "Spec has open questions. Run `/{project}:clarify` first.";\n',
        'interpreter::stops::tests::step_four_messages_are_the_ones_implement_md_and_the_constitution_give',
    ),
    (
        "M21 the done qualifier drifts from the constitution's",
        'src/interpreter/stops.rs',
        '    "`{slug}` is `done` for what it specifies; this request is not part of it.";\n',
        '    "`{slug}` is `done`; this request is not part of it.";\n',
        'interpreter::stops::tests::step_four_messages_are_the_ones_implement_md_and_the_constitution_give',
    ),
    (
        "M22 the stop drops the spec's status",
        'src/interpreter/mod.rs',
        '        fields.insert("status".into(), Value::String(status));\n',
        '',
        'interpreter::tests::step_four_stops_a_draft_clarified_or_done_spec_before_any_step interpreter::tests::the_real_implement_md_stops_a_clarified_spec_at_step_four',
    ),
    (
        'M23 an unreadable status stops the walk as a draft',
        'src/interpreter/mod.rs',
        '        let Some(status) = stops::spec_status(&self.repo, &self.context) else {\n            return Ok(None);\n        };\n',
        '        let status = stops::spec_status(&self.repo, &self.context).unwrap_or_else(|| "draft".into());\n',
        'interpreter::tests::an_unreadable_status_leaves_the_walk_to_run_its_steps',
    ),
    (
        'M24 the tally stop is judged on the result before its lists are restored',
        'src/interpreter/mod.rs',
        '        let restored = match payload::restore_lists(name, &mut result, &self.repo) {\n',
        '        let restored = match payload::restore_lists(name, &mut result.clone(), &self.repo) {\n',
        'interpreter::tests::the_tally_step_stops_on_a_read_tasks_result_in_its_list_file_form',
    ),
]

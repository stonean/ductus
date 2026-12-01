"""Mutation list for spec 022 tasks 69 and 70: `ductus exec clarify` follows the branch
its step 2 takes. Step 3's `set-status` dispatches only on the recovery branch,
after its confirmation, from the spec's own status to `draft`; step 13's binds
`draft` -> `clarified`; neither reads the session's `from` and `to`. A branch
that stops asks the scenarios' questions alone at step 6 and ends the walk
there with `halted` naming step 2's `read-spec`, its status and the Gate
table's message under the project's namespace. A scenario-targeted walk walks
steps 1, 6 and 14 alone and asks its own scenario's questions, read from the
file its session names, and a feature-targeted walk skips step 14 (task 69).
Each `lint-markdown` step binds the file it lints, never the session's `paths`:
step 11 the spec file, step 14 the targeted scenario's; and step 11, its
validation gate, stops the walk on a lint that is not clean (task 70, M30 on).
Each mutation drops, widens or moves one part of that rule; a test kills each.

Run with `python3 scripts/mutation/run.py scripts/mutation/exec-clarify-branches-022.py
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
        "M1 step 3 dispatches off the recovery branch, as before task 69",
        'src/interpreter/stops.rs',
        '        _ => ClarifyStep::Skip(NO_RECOVERY_SKIP),\n',
        '        _ => ClarifyStep::Walk,\n',
        'interpreter::stops::tests::clarify_steps_walk_what_the_target_and_branch_walk interpreter::tests::every_walk_of_the_real_clarify_md_reaches_step_six interpreter::tests::each_clarify_set_status_step_writes_its_own_transition_not_the_sessions',
    ),
    (
        'M2 the recovery revert asks no confirmation',
        'src/interpreter/mod.rs',
        '        let (gate, confirmed) = self.ask_gate(number, prose)?;\n        if confirmed {\n            return Ok(None);\n        }\n        self.deny_gate(&gate)\n',
        '        let _ = (number, prose);\n        Ok(None)\n',
        'interpreter::tests::a_declined_recovery_of_the_real_clarify_md_writes_nothing interpreter::tests::a_confirmed_recovery_reverts_to_draft_only_after_its_confirmation',
    ),
    (
        'M3 a declined recovery walks on',
        'src/interpreter/mod.rs',
        '        if confirmed {\n            return Ok(None);\n        }\n        self.deny_gate(&gate)\n',
        '        let _ = (confirmed, gate);\n        Ok(None)\n',
        'interpreter::tests::a_declined_recovery_of_the_real_clarify_md_writes_nothing',
    ),
    (
        "M4 the revert binds the session's from and to",
        'src/interpreter/mod.rs',
        '                    bound = Some(stops::StatusStep::Bind { from, to: "draft" });\n',
        '                    let _ = from;\n',
        'interpreter::tests::a_confirmed_recovery_reverts_to_draft_only_after_its_confirmation',
    ),
    (
        "M5 step 13 binds the session's from and to",
        'src/interpreter/mod.rs',
        '                    bound = Some(stops::StatusStep::Bind {\n                        from: "draft",\n                        to: "clarified",\n                    });\n',
        '',
        'interpreter::tests::each_clarify_set_status_step_writes_its_own_transition_not_the_sessions',
    ),
    (
        'M6 a branch that stops walks steps 3-5',
        'src/interpreter/stops.rs',
        '            ClarifyStep::Skip(STOP_BRANCH_SKIP)\n',
        '            ClarifyStep::Walk\n',
        'interpreter::stops::tests::clarify_steps_walk_what_the_target_and_branch_walk interpreter::tests::a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there',
    ),
    (
        'M7 a branch that stops does not end the walk',
        'src/interpreter/mod.rs',
        '                return self.end_a_stop_branch();\n',
        '                let _ = Self::end_a_stop_branch;\n',
        'interpreter::tests::a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there',
    ),
    (
        "M8 a branch that stops asks the body's questions too",
        'src/interpreter/mod.rs',
        '        if let Some((stops::ClarifyBranch::Stop { .. }, ..)) = walk.and_then(|w| w.branch.as_ref())\n        {\n            let scenarios = match self.context.get("scenario-open-questions") {\n                Some(Value::Array(scenarios)) => scenarios.clone(),\n                _ => Vec::new(),\n            };\n            return Ok(Some(scenarios));\n        }\n',
        '',
        'interpreter::tests::a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there',
    ),
    (
        "M9 a scenario-targeted walk asks the feature's questions",
        'src/interpreter/mod.rs',
        '        if walk.is_some_and(|walk| walk.scenario_targeted) {\n            return payload::targeted_scenario_questions(&self.context, &self.repo).map(Some);\n        }\n',
        '',
        'interpreter::tests::a_scenario_targeted_exec_clarify_asks_its_own_scenarios_questions_alone interpreter::tests::a_scenario_targeted_exec_clarify_halts_on_a_scenario_it_cannot_read interpreter::tests::a_scenario_targeted_walk_of_the_real_clarify_md_walks_steps_one_six_and_fourteen',
    ),
    (
        'M10 a scenario-targeted walk walks every step',
        'src/interpreter/stops.rs',
        '    if scenario_targeted {\n        return if lint && wrap_up {\n',
        '    if false {\n        return if lint && wrap_up {\n',
        'interpreter::stops::tests::clarify_steps_walk_what_the_target_and_branch_walk interpreter::tests::a_scenario_targeted_walk_of_the_real_clarify_md_walks_steps_one_six_and_fourteen',
    ),
    (
        'M11 a feature-targeted walk runs the scenario wrap-up',
        'src/interpreter/stops.rs',
        '    if wrap_up {\n        return ClarifyStep::Skip(FEATURE_TARGETED_SKIP);\n    }\n',
        '',
        'interpreter::stops::tests::clarify_steps_walk_what_the_target_and_branch_walk interpreter::tests::a_feature_targeted_clarify_skips_the_scenario_wrap_up',
    ),
    (
        'M12 a spec with a body question stops instead of recovering',
        'src/interpreter/stops.rs',
        '    if questions > 0 {\n        ClarifyBranch::Recovery { from, questions }\n',
        '    if false {\n        ClarifyBranch::Recovery { from, questions }\n',
        'interpreter::stops::tests::clarify_branches_as_the_gate_table_says interpreter::tests::a_declined_recovery_of_the_real_clarify_md_writes_nothing interpreter::tests::a_confirmed_recovery_reverts_to_draft_only_after_its_confirmation',
    ),
    (
        'M13 a done spec takes the draft branch',
        'src/interpreter/stops.rs',
        '        "done" => {\n            return ClarifyBranch::Stop {\n',
        '        "done-never" => {\n            return ClarifyBranch::Stop {\n',
        'interpreter::stops::tests::clarify_branches_as_the_gate_table_says interpreter::tests::a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there',
    ),
    (
        'M14 the stop names step 6, not step 2',
        'src/interpreter/mod.rs',
        '        self.emit_halted(&label, "read-spec", fields)\n',
        '        let _ = &label;\n        self.emit_halted("6", "askClarifyQuestion", fields)\n',
        'interpreter::tests::a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there',
    ),
    (
        'M15 the stop message keeps the namespace placeholder',
        'src/interpreter/mod.rs',
        '                            message: message.replace("{project}", &project),\n',
        '                            message: {\n                                let _ = &project;\n                                message\n                            },\n',
        'interpreter::tests::a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there',
    ),
    (
        "M16 an unreadable config is read past at a clarify stop",
        'src/interpreter/mod.rs',
        '                        Err(outcome) => return Ok(Some(outcome)),\n                    }\n                }\n                other => other,\n',
        '                        Err(_) => Some(stops::ClarifyBranch::Stop { status, message }),\n                    }\n                }\n                other => other,\n',
        'interpreter::tests::a_host_config_that_cannot_be_read_halts_a_clarify_stop_before_any_question',
    ),
    (
        "M17 the recovery phrase no longer names clarify.md's step 3",
        'src/interpreter/stops.rs',
        'pub(super) const RECOVERY_REVERT: &str = "only when step 2 took the recovery branch";\n',
        'pub(super) const RECOVERY_REVERT: &str = "only when step 2 took the recovery path";\n',
        'interpreter::tests::clarify_md_keeps_the_steps_the_branches_read interpreter::tests::every_walk_of_the_real_clarify_md_reaches_step_six interpreter::tests::a_declined_recovery_of_the_real_clarify_md_writes_nothing',
    ),
    (
        "M18 the wrap-up phrase no longer names clarify.md's step 14",
        'src/interpreter/stops.rs',
        'pub(super) const SCENARIO_WRAP_UP: &str = "scenario-targeted runs only";\n',
        'pub(super) const SCENARIO_WRAP_UP: &str = "scenario runs only";\n',
        'interpreter::tests::clarify_md_keeps_the_steps_the_branches_read interpreter::tests::a_scenario_targeted_walk_of_the_real_clarify_md_walks_steps_one_six_and_fourteen',
    ),
    (
        "M19 the already sentence drifts from clarify.md's",
        'src/interpreter/stops.rs',
        'const ALREADY_STOP: &str = "Spec is already `{status}`.";\n',
        'const ALREADY_STOP: &str = "Spec is `{status}`.";\n',
        'interpreter::stops::tests::clarify_stop_messages_are_the_ones_clarify_md_and_the_constitution_give interpreter::stops::tests::each_clarify_stop_gives_its_status_message',
    ),
    (
        "M20 the planned and in-progress next step drifts from clarify.md's",
        'src/interpreter/stops.rs',
        'const IMPLEMENT_NEXT: &str = "Run `/{project}:implement` to continue implementation.";\n',
        'const IMPLEMENT_NEXT: &str = "Run `/{project}:implement` to continue.";\n',
        'interpreter::stops::tests::clarify_stop_messages_are_the_ones_clarify_md_and_the_constitution_give interpreter::stops::tests::each_clarify_stop_gives_its_status_message',
    ),
    (
        "M21 the done stop gives implement's sentence",
        'src/interpreter/stops.rs',
        'const CLARIFY_DONE_STOP: &str = "Run `/{project}:amend` to capture this as a scenario instead.";\n',
        'const CLARIFY_DONE_STOP: &str = "Run `/{project}:amend` to capture new work as a scenario.";\n',
        'interpreter::stops::tests::clarify_stop_messages_are_the_ones_clarify_md_and_the_constitution_give interpreter::stops::tests::each_clarify_stop_gives_its_status_message',
    ),
    (
        "M22 a scenario-path outside the feature's scenarios is read",
        'src/interpreter/payload.rs',
        "    let Some(name) = path\n        .strip_prefix(&dir)\n        .filter(|name| !matches!(*name, \"\" | \".\" | \"..\") && !name.contains(['/', '\\\\']))\n    else {\n",
        '    let Some(name) = Path::new(path).file_name().and_then(|name| name.to_str()) else {\n',
        'interpreter::tests::a_scenario_targeted_exec_clarify_halts_on_a_scenario_it_cannot_read',
    ),
    (
        'M23 a session naming no scenario-path asks nothing',
        'src/interpreter/payload.rs',
        '    if path.is_empty() {\n        return Err(unreadable(\n            "the session targets a scenario but names no scenario-path".into(),\n        ));\n    }\n',
        '    if path.is_empty() {\n        return Ok(Vec::new());\n    }\n',
        'interpreter::tests::a_scenario_targeted_exec_clarify_halts_on_a_scenario_it_cannot_read',
    ),
    (
        'M24 a scenario that cannot be read asks nothing',
        'src/interpreter/payload.rs',
        '    let questions = crate::primitives::read_spec::scenario_file_questions(&file, name)\n        .map_err(|err| unreadable(err.to_string()))?;\n',
        '    let questions = crate::primitives::read_spec::scenario_file_questions(&file, name)\n        .unwrap_or_default();\n',
        'interpreter::tests::a_scenario_targeted_exec_clarify_halts_on_a_scenario_it_cannot_read',
    ),
    (
        'M25 a feature holding a link that leaves the project has its scenario read',
        'src/interpreter/payload.rs',
        '    crate::primitives::validate_feature_argument(repo, &root, feature).map_err(\n        |err| match err {\n            crate::primitives::PrimitiveError::InvalidPath { path, .. } => {\n                PayloadError::PathOutsideProject { path }\n            }\n            other => unreadable(other.to_string()),\n        },\n    )?;\n',
        '',
        'interpreter::tests::a_scenario_targeted_exec_clarify_reads_no_scenario_of_a_feature_holding_an_outward_link',
    ),
    (
        "M26 a link under the feature reads as a scenario that cannot be read",
        'src/interpreter/payload.rs',
        '            crate::primitives::PrimitiveError::InvalidPath { path, .. } => {\n                PayloadError::PathOutsideProject { path }\n            }\n',
        '',
        'interpreter::tests::a_scenario_targeted_exec_clarify_reads_no_scenario_that_leaves_the_project',
    ),
    (
        "M27 a targeted scenario's question names no file",
        'src/interpreter/payload.rs',
        '        .map(|question| serde_json::to_value(question).unwrap_or(Value::Null))\n',
        '        .map(|question| serde_json::json!({ "text": question.text }))\n',
        'interpreter::tests::a_scenario_targeted_exec_clarify_asks_its_own_scenarios_questions_alone interpreter::tests::a_scenario_targeted_walk_of_the_real_clarify_md_walks_steps_one_six_and_fourteen',
    ),
    (
        'M28 the branch takes no read-spec result',
        'src/interpreter/mod.rs',
        '            let branch = match stops::clarify_branch_of(&result, feature) {\n',
        '            let branch = match None::<stops::ClarifyBranch> {\n',
        'interpreter::tests::a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there interpreter::tests::a_declined_recovery_of_the_real_clarify_md_writes_nothing',
    ),
    (
        'M29 a read-spec result with no count takes a branch',
        'src/interpreter/stops.rs',
        '    let questions = result.get("open-questions-count")?.as_u64()?;\n',
        '    let questions = result\n        .get("open-questions-count")\n        .and_then(Value::as_u64)\n        .unwrap_or(0);\n',
        'interpreter::stops::tests::a_read_spec_result_names_the_branch_its_status_and_count_give',
    ),
    (
        "M30 a lint step binds the session's paths, not its own subject",
        'src/interpreter/mod.rs',
        '                stops::ClarifyStep::Lint(subject) => lint_paths = self.lint_subject(subject),\n',
        '                stops::ClarifyStep::Lint(subject) => {\n                    let _ = subject;\n                }\n',
        'interpreter::tests::a_draft_walk_of_the_real_clarify_md_lints_the_spec_file_and_writes_clarified interpreter::tests::a_scenario_targeted_walk_of_the_real_clarify_md_lints_its_scenario_at_step_fourteen',
    ),
    (
        'M31 a lint that is not clean does not stop step 11',
        'src/interpreter/stops.rs',
        '                && result.get("clean") != Some(&Value::Bool(true)) =>\n',
        '                && false =>\n',
        'interpreter::stops::tests::a_lint_that_is_not_clean_stops_only_the_step_requiring_a_clean_result interpreter::tests::a_lint_violation_at_step_eleven_stops_the_walk_before_its_gate',
    ),
    (
        'M32 every lint step stops on a lint that is not clean',
        'src/interpreter/stops.rs',
        '            if prose.to_lowercase().contains(REQUIRES_A_CLEAN_LINT)\n',
        '            if true\n',
        'interpreter::stops::tests::a_lint_that_is_not_clean_stops_only_the_step_requiring_a_clean_result interpreter::tests::a_scenario_targeted_walk_of_the_real_clarify_md_lints_its_scenario_at_step_fourteen',
    ),
    (
        'M33 a lint result that does not say it is clean reads as a pass',
        'src/interpreter/stops.rs',
        '                && result.get("clean") != Some(&Value::Bool(true)) =>\n',
        '                && result.get("clean") == Some(&Value::Bool(false)) =>\n',
        'interpreter::stops::tests::a_lint_that_is_not_clean_stops_only_the_step_requiring_a_clean_result',
    ),
    (
        "M34 step 11 lints the feature's directory, not its spec file",
        'src/interpreter/stops.rs',
        '    Some(format!("{root}/{feature}/spec.md"))\n',
        '    Some(format!("{root}/{feature}"))\n',
        'interpreter::tests::a_draft_walk_of_the_real_clarify_md_lints_the_spec_file_and_writes_clarified',
    ),
    (
        'M35 the wrap-up lints the spec file, not its scenario',
        'src/interpreter/stops.rs',
        '        return if lint && wrap_up {\n            ClarifyStep::Lint(LintSubject::Scenario)\n',
        '        return if lint && wrap_up {\n            ClarifyStep::Lint(LintSubject::Spec)\n',
        'interpreter::stops::tests::clarify_steps_walk_what_the_target_and_branch_walk interpreter::tests::a_scenario_targeted_walk_of_the_real_clarify_md_lints_its_scenario_at_step_fourteen',
    ),
    (
        'M36 a feature-targeted lint step dispatches unbound',
        'src/interpreter/stops.rs',
        '    if lint {\n        return ClarifyStep::Lint(LintSubject::Spec);\n    }\n',
        '',
        'interpreter::stops::tests::clarify_steps_walk_what_the_target_and_branch_walk interpreter::tests::a_draft_walk_of_the_real_clarify_md_lints_the_spec_file_and_writes_clarified',
    ),
    (
        "M37 the clean-lint phrase no longer names clarify.md's step 11",
        'src/interpreter/stops.rs',
        'pub(super) const REQUIRES_A_CLEAN_LINT: &str = "requiring a clean result";\n',
        'pub(super) const REQUIRES_A_CLEAN_LINT: &str = "requiring a clean lint";\n',
        'interpreter::tests::clarify_md_keeps_the_steps_the_branches_read interpreter::tests::a_lint_violation_at_step_eleven_stops_the_walk_before_its_gate',
    ),
    (
        "M38 the lint stop drops the lint's violations",
        'src/interpreter/stops.rs',
        '            for key in ["clean", "exit-code", "violations-count", "violations"] {\n',
        '            for key in ["clean", "exit-code", "violations-count"] {\n',
        'interpreter::stops::tests::a_lint_that_is_not_clean_stops_only_the_step_requiring_a_clean_result interpreter::tests::a_lint_violation_at_step_eleven_stops_the_walk_before_its_gate',
    ),
    (
        "M39 a scenario-path naming `.` or `..` reads as a scenario",
        'src/interpreter/payload.rs',
        '        .filter(|name| !matches!(*name, "" | "." | "..") && !name.contains([\'/\', \'\\\\\']))\n',
        '        .filter(|name| !name.is_empty() && !name.contains([\'/\', \'\\\\\']))\n',
        'interpreter::tests::a_scenario_targeted_exec_clarify_halts_on_a_scenario_it_cannot_read',
    ),
    (
        "M40 a scenario inside an unlistable directory that leaves the project is read",
        'src/interpreter/payload.rs',
        '    let file = crate::primitives::contained_path(repo, path).map_err(|_| {\n        PayloadError::PathOutsideProject {\n            path: path.to_string(),\n        }\n    })?;\n',
        '    let file = repo.join(path);\n',
        'interpreter::tests::a_scenario_targeted_exec_clarify_reads_no_outward_link_in_an_unlistable_scenarios_directory',
    ),
]

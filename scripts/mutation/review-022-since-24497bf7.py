"""Mutation list for spec 022's review of 2026-11-29 (window since 24497bf7): the template
candidate a link leaves the project by reads as absent (M1), `ductus exec link` reports a
registration's warnings as `progress` envelopes (M2), `append-task` refuses a marker-only item
(M3) and an empty title or done-when (M4), `create-scenario`'s conflict names the
project-relative path (M5), and a `registerService` request omits an `alias` the walk was not
given (M6); and a report line that carries a committed name shows it escaped (M7 to M13), the
template error names a candidate refused for leaving the project (M14).

Run with `python3 scripts/mutation/run.py scripts/mutation/review-022-since-24497bf7.py
[ID ...]`; see run.py for the format. This file is data, read with ast.literal_eval: keep every
value a literal. An id is never reused: a mutation that no longer applies is removed, and the
next one takes the next free number. When the code a mutation anchors on changes, update the
anchor in the same change; `run.py --check` names every anchor that no longer matches exactly
once.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    (
        'M1 a template candidate linked outside the project is followed',
        'src/primitives/mod.rs',
        '        if leaves_project(repo, rel) {\n            refused.push(rel.as_str());\n            continue;\n        }\n',
        '        if false {\n            refused.push(rel.as_str());\n            continue;\n        }\n',
        'primitives::tests::a_template_linked_outside_the_project_is_not_used',
    ),
    (
        "M2 a registration's warnings are not emitted as progress",
        'src/interpreter/mod.rs',
        '        if let Ok(result) = &dispatched {\n            let warnings = result',
        '        if let (false, Ok(result)) = (true, &dispatched) {\n            let warnings = result',
        '--test exec_subprocess exec_link_emits_a_registrations_warnings_as_progress',
    ),
    (
        'M3 a body item that is only its marker is accepted',
        'src/primitives/append_task.rs',
        '            validate_not_empty(&argument, &strip_bullet_marker(item))?;\n',
        '',
        'primitives::append_task::tests::rejects_an_item_title_or_done_when_with_no_text',
    ),
    (
        'M4 an empty title and an empty done-when are accepted',
        'src/primitives/append_task.rs',
        '    validate_not_empty("title", &args.title)?;\n    validate_not_empty("done-when", &args.done_when)?;\n',
        '',
        'primitives::append_task::tests::rejects_an_item_title_or_done_when_with_no_text',
    ),
    (
        "M5 create-scenario's conflict names the absolute path",
        'src/primitives/create_scenario.rs',
        '            path: PathBuf::from(rel_path(&dest, repo)),\n',
        '            path: dest,\n',
        'primitives::create_scenario::tests::refuses_when_slug_already_exists',
    ),
    (
        'M6 a registerService request sends an alias the walk was not given',
        'src/schema/extensions.rs',
        '    /// The `alias=` argument, absent when the walk was given none.\n    #[serde(default, skip_serializing_if = "Option::is_none")]\n',
        '    /// The `alias=` argument, absent when the walk was given none.\n    #[serde(default)]\n',
        'schema::extensions::tests::register_service_request_omits_unsupplied_fields',
    ),
    (
        'M7 a broken link line shows its path raw',
        'src/main.rs',
        '            "broken link: {}:{} -> `{}` — {}",\n            display_text(&link.path),',
        '            "broken link: {}:{} -> `{}` — {}",\n            link.path.clone(),',
        '--bin ductus report_lines_escape_a_control_character_in_a_committed_name',
    ),
    (
        'M8 a skipped link line shows its reason raw',
        'src/main.rs',
        '            display_text(&skip.path),\n            display_text(&skip.reason)\n',
        '            display_text(&skip.path),\n            skip.reason.clone()\n',
        '--bin ductus report_lines_escape_a_control_character_in_a_committed_name',
    ),
    (
        'M9 a cycle line shows its members raw',
        'src/main.rs',
        '            let members: Vec<String> = cycle.iter().map(|member| display_text(member)).collect();',
        '            let members: Vec<String> = cycle.iter().cloned().collect();',
        '--bin ductus report_lines_escape_a_control_character_in_a_committed_name',
    ),
    (
        'M10 a refused-spec line shows the spec raw',
        'src/main.rs',
        'changed while the derived `{key}:` was being written, so it was left as it is; run again.",\n                display_text(spec)',
        'changed while the derived `{key}:` was being written, so it was left as it is; run again.",\n                spec',
        '--bin ductus report_lines_escape_a_control_character_in_a_committed_name',
    ),
    (
        'M11 an unwritable-spec line shows the spec raw',
        'src/main.rs',
        'edit that key by hand.",\n                display_text(spec)',
        'edit that key by hand.",\n                spec',
        '--bin ductus report_lines_escape_a_control_character_in_a_committed_name',
    ),
    (
        'M12 a size report shows a skipped reason raw',
        'src/main.rs',
        '            display_text(&skipped.path),\n            display_text(&skipped.reason)\n',
        '            display_text(&skipped.path),\n            skipped.reason\n',
        '--bin ductus report_lines_escape_a_control_character_in_a_committed_name',
    ),
    (
        'M13 a broken-link report shows its specs root raw',
        'src/main.rs',
        '            result.broken.len(),\n            display_text(&result.specs_root)',
        '            result.broken.len(),\n            result.specs_root',
        '--bin ductus report_lines_escape_a_control_character_in_a_committed_name',
    ),
    (
        'M14 the template error does not name a candidate refused for leaving the project',
        'src/primitives/mod.rs',
        '                format!("{rel} leaves the project")',
        '                rel.clone()',
        'primitives::tests::a_template_linked_outside_the_project_is_not_used',
    ),
]

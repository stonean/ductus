"""Mutation list for spec 022 task 73: under `ductus exec fold`, step 6's
`writeSpecBody` request carries the upstream spec the branch-scoped spec's own
`folds-into` names, whole and contained, as `fold-target` and
`target-content` (`target-path` past the read size), the section step 4's
`routeFold` answer chose on the body-edit route, and that section's current
body read from the upstream spec, never from the branch-scoped spec the
session's `path` names. `/plan` and `/specify` carry none of the fold fields.
Task 75: the walk asks step 6 only on the body-edit route, and dispatches
nothing at steps 7 to 13, the host's. Each mutation drops, widens or moves
one part of those rules; a test kills each.

Run with `python3 scripts/mutation/run.py scripts/mutation/exec-fold-write-spec-body-022.py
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
        'M1 a fold request carries no upstream spec',
        'src/interpreter/payload.rs',
        '    let fold = if command_name == "fold" {',
        '    let fold = if command_name == "no-such-command" {',
        'interpreter::payload::tests::a_fold_write_spec_body_ interpreter::tests::a_walk_of_the_real_fold_md_',
    ),
    (
        "M2 a fold request takes its section from the step's prose",
        'src/interpreter/payload.rs',
        '        Some(_) => routed_fold_section(context),',
        '        Some(_) => extract_section_name(step_prose).unwrap_or_default(),',
        'interpreter::payload::tests::a_fold_write_spec_body_ interpreter::tests::a_walk_of_the_real_fold_md_',
    ),
    (
        'M3 a scenario answer still names a section',
        'src/interpreter/payload.rs',
        '    if !routed_to_a_body_edit(context) {\n        return String::new();\n    }\n    context["llm:routeFold"]',
        '    if !context.contains_key("llm:routeFold") {\n        return String::new();\n    }\n    context["llm:routeFold"]',
        'interpreter::payload::tests::a_fold_write_spec_body_names_no_section_off_the_body_edit_route',
    ),
    (
        "M4 a fold reads the section from the branch-scoped spec",
        'src/interpreter/payload.rs',
        '        Some(upstream) => upstream\n            .body\n            .as_deref()\n            .and_then(|body| section_with_content(body, &section))\n            .map(|body| (body, Some(upstream.rel.clone()))),',
        '        Some(_) => read_existing_section(&section, context.get("feature").and_then(Value::as_str), context.get("path").and_then(Value::as_str), repo, "specify")?,',
        'interpreter::payload::tests::a_fold_write_spec_body_carries_the_upstream_spec_and_its_routed_section interpreter::tests::a_walk_of_the_real_fold_md_',
    ),
    (
        'M5 a fold that names no upstream reads a spec anyway',
        'src/interpreter/payload.rs',
        '    let body = if target.is_empty() {\n        None\n    } else {\n        read_repo_file(repo, &rel)\n    };',
        '    let body = read_repo_file(repo, &rel);',
        'interpreter::payload::tests::a_fold_write_spec_body_reads_no_section_but_the_upstream_specs',
    ),
    (
        'M6 a fold reads no section of the upstream spec',
        'src/interpreter/payload.rs',
        '            .and_then(|body| section_with_content(body, &section))\n            .map(|body| (body, Some(upstream.rel.clone()))),',
        '            .and_then(|_| None::<String>)\n            .map(|body| (body, Some(upstream.rel.clone()))),',
        'interpreter::payload::tests::a_fold_write_spec_body_carries_the_upstream_spec_and_its_routed_section interpreter::tests::a_walk_of_the_real_fold_md_',
    ),
    (
        'M7 the upstream spec is read through a path leaving the project',
        'src/interpreter/payload.rs',
        '        read_repo_file(repo, &rel)\n    };\n    FoldUpstream { target, rel, body }',
        '        std::fs::read_to_string(repo.join(&rel)).ok()\n    };\n    FoldUpstream { target, rel, body }',
        'interpreter::payload::tests::a_fold_write_spec_body_reads_no_section_but_the_upstream_specs',
    ),
    (
        'M8 past the read size a fold request still carries the upstream body',
        'src/interpreter/payload.rs',
        '            typed.target_content = None;\n            typed.target_path = Some(upstream.rel);',
        '            typed.target_path = Some(upstream.rel);',
        'interpreter::payload::tests::a_fold_write_spec_body_past_the_read_size_names_the_upstream_spec',
    ),
    (
        'M9 past the read size a fold request names no upstream file',
        'src/interpreter/payload.rs',
        '            typed.target_content = None;\n            typed.target_path = Some(upstream.rel);',
        '            typed.target_content = None;',
        'interpreter::payload::tests::a_fold_write_spec_body_past_the_read_size_names_the_upstream_spec',
    ),
    (
        'M10 an upstream spec alone never moves a fold request to the path form',
        'src/interpreter/payload.rs',
        '    if !fits(repo, &value)? && (template_read || existing_path.is_some() || target_read) {',
        '    if !fits(repo, &value)? && (template_read || existing_path.is_some()) {',
        'interpreter::payload::tests::a_fold_write_spec_body_past_the_read_size_names_the_upstream_spec',
    ),
    (
        'M11 a plan or specify request carries a fold target',
        'src/interpreter/payload.rs',
        '        fold_target: fold.as_ref().map(|upstream| upstream.target.clone()),',
        '        fold_target: Some(fold.as_ref().map(|upstream| upstream.target.clone()).unwrap_or_default()),',
        'interpreter::payload::tests::a_fold_write_spec_body_carries_the_upstream_spec_and_its_routed_section',
    ),
    (
        'M12 past the read size a fold request names no file for its section',
        'src/interpreter/payload.rs',
        '            .map(|body| (body, Some(upstream.rel.clone()))),',
        '            .map(|body| (body, None)),',
        'interpreter::payload::tests::a_fold_write_spec_body_past_the_read_size_names_the_upstream_spec',
    ),
    (
        'M13 a fold walk asks its body edit on the scenario route',
        'src/interpreter/stops.rs',
        '    .then_some(NOT_A_BODY_EDIT)',
        '    .then_some(NOT_A_BODY_EDIT)\n    .filter(|_| false)',
        'interpreter::tests::a_walk_of_the_real_fold_md_',
    ),
    (
        'M14 the walker never reads the fold skip',
        'src/interpreter/mod.rs',
        '        if let Some(reason) = stops::fold_skip(&self.procedure.command, step, &self.context) {\n            return self.skip_step(step, reason);\n        }\n',
        '',
        'interpreter::tests::a_walk_of_the_real_fold_md_',
    ),
    (
        'M15 any routeFold answer reads as a body edit',
        'src/interpreter/payload.rs',
        '        .and_then(Value::as_str)\n        == Some("body-edit")',
        '        .and_then(Value::as_str)\n        .is_some()',
        'interpreter::tests::a_walk_of_the_real_fold_md_ interpreter::payload::tests::a_fold_write_spec_body_',
    ),
    (
        "M16 a fold's scenario slug keeps an extension of another case",
        'src/interpreter/payload.rs',
        '                slug: crate::primitives::read_spec::scenario_slug(&name),',
        '                slug: name.trim_end_matches(".md").to_string(),',
        'interpreter::payload::tests::fold_scenario_slugs_',
    ),
]

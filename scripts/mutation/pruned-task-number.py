"""Mutation list for the pruned task number (spec 041, scenario
`a-pruned-task-number-is-never-reissued`): `prune-tasks` writes a `next-task:`
frontmatter counter past the highest number before it removes a section,
`append-task` assigns the larger of the counter and the highest number present
plus one and advances it, a reset keeps the frontmatter block, and
`create-plan-artifacts`' replace keeps the counter, raised past the replaced
file's highest number, in the template's line ending, refusing a template that
is not UTF-8. Each
mutation removes one of those behaviours, so a kill shows its own test holds it.

Run with `python3 scripts/mutation/run.py scripts/mutation/pruned-task-number.py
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
        'M1 append-task ignores the counter and numbers from the highest present',
        'src/primitives/append_task.rs',
        'Ok(past.max(counter.unwrap_or(0)))',
        'Ok(past)',
        'a_counter_past_the_highest',
    ),
    (
        'M2 append-task does not advance the counter',
        'src/primitives/append_task.rs',
        'Some(_) => super::tasks_counter::set(\n            &new_content,\n            super::tasks_counter::after(next_number, &tasks_path)?,\n            &tasks_path,\n        )?,',
        'Some(_) => new_content,',
        'a_counter_past_the_highest',
    ),
    (
        'M3 append-task lets a counter below the highest present win',
        'src/primitives/append_task.rs',
        'Ok(past.max(counter.unwrap_or(0)))',
        'Ok(counter.unwrap_or(past))',
        'a_counter_at_or_below',
    ),
    (
        'M4 append-task creates a counter in a file that has none',
        'src/primitives/append_task.rs',
        'None => new_content,',
        'None => super::tasks_counter::set(&new_content, next_number + 1, &tasks_path)?,',
        'a_file_without_a_counter_gains_none',
    ),
    (
        'M5 prune-tasks writes no counter',
        'src/primitives/prune_tasks.rs',
        'if removed > 0 {',
        'if false {',
        'a_pruned_top_number',
    ),
    (
        'M11 prune-tasks rewrites a lagging counter when it removes nothing',
        'src/primitives/prune_tasks.rs',
        'if removed > 0 {',
        'if removed > 0 || held.is_some() {',
        'a_lagging_counter_is_not_rewritten',
    ),
    (
        'M6 prune-tasks lowers a counter already past the highest number',
        'src/primitives/prune_tasks.rs',
        'past.max(held.unwrap_or(0))',
        'past',
        'a_prune_never_lowers',
    ),
    (
        'M7 a reset drops the frontmatter block',
        'src/primitives/prune_tasks.rs',
        'let frontmatter = super::tasks_counter::frontmatter(content, tasks_path)?;',
        'let frontmatter = "";',
        'a_reset_keeps_the_frontmatter_block',
    ),
    (
        'M8 the highest number is read at the flat level only',
        'src/primitives/tasks_counter.rs',
        'iter_task_numbers_at_levels(content, &[2, 3])',
        'iter_task_numbers_at_levels(content, &[2])',
        'a_phased_prune_counts',
    ),
    (
        'M9 a zero counter is accepted',
        'src/primitives/tasks_counter.rs',
        'Ok(value) if value >= 1 => Ok(Some(value)),',
        'Ok(value) => Ok(Some(value)),',
        'an_unreadable_counter',
    ),
    (
        'M10 a counter that cannot be read stops no append',
        'src/primitives/append_task.rs',
        'let counter = super::tasks_counter::read(&existing, &tasks_path)?;',
        'let counter = super::tasks_counter::read(&existing, &tasks_path).unwrap_or(None);',
        'an_unreadable_counter_stops_the_append',
    ),
    (
        'M12 a counter block added to a CRLF file keeps its LF',
        'src/primitives/prune_tasks.rs',
        'super::with_line_ending(&counted, super::line_ending_of(&content))',
        'counted',
        'a_crlf_file_gets_its_counter_block',
    ),
    (
        'M13 create-plan-artifacts replace drops the counter',
        'src/primitives/create_plan_artifacts.rs',
        'let counter = replaced_counter(&snapshot, &abs)?;',
        'let counter = { let _ = replaced_counter(&snapshot, &abs)?; None };',
        'a_replaced_tasks_file_keeps_its_counter',
    ),
    (
        'M14 create-plan-artifacts replace keeps a counter below the highest task',
        'src/primitives/create_plan_artifacts.rs',
        'Ok(Some(stored.max(past_highest)))',
        'Ok(Some(stored))',
        'a_replaced_tasks_counter_is_raised',
    ),
    (
        'M15 create-plan-artifacts replace adds a counter to a file with none',
        'src/primitives/create_plan_artifacts.rs',
        '    let Some(stored) = tasks_counter::read(existing, abs)? else {\n        return Ok(None);',
        '    let Some(stored) = tasks_counter::read(existing, abs)? else {\n        return Ok(Some(1));',
        'a_replaced_tasks_file_without_a_counter',
    ),
    (
        'M16 create-plan-artifacts writes the counter block it adds to a CRLF template in LF',
        'src/primitives/create_plan_artifacts.rs',
        'Ok(super::with_line_ending(&stamped, super::line_ending_of(&text)).into_bytes())',
        'Ok(stamped.into_bytes())',
        'a_counter_carried_into_a_crlf_template',
    ),
    (
        'M17 create-plan-artifacts rewrites a template that is not UTF-8 lossily',
        'src/primitives/create_plan_artifacts.rs',
        '    let text = String::from_utf8(bytes).map_err(|err| PrimitiveError::Io {\n        path: template_abs.to_path_buf(),\n        source: std::io::Error::new(std::io::ErrorKind::InvalidData, err),\n    })?;',
        '    let text = String::from_utf8_lossy(&bytes).into_owned();',
        'a_template_that_is_not_utf8',
    ),
    (
        'M18 create-plan-artifacts leaves a bare LF in a CRLF checkout\'s replaced tasks.md',
        'src/primitives/create_plan_artifacts.rs',
        'Ok(super::with_line_ending(&stamped, super::line_ending_of(&text)).into_bytes())',
        'Ok(stamped.into_bytes())',
        '--test crlf_preservation create_plan_artifacts_replace_preserves_crlf',
    ),
    (
        'M19 create-plan-artifacts decodes a template it carries no counter into',
        'src/primitives/create_plan_artifacts.rs',
        '    let Some(value) = counter else {\n        return Ok(bytes);\n    };',
        '    let bytes = String::from_utf8(bytes)\n        .map_err(|err| PrimitiveError::Io {\n            path: template_abs.to_path_buf(),\n            source: std::io::Error::new(std::io::ErrorKind::InvalidData, err),\n        })?\n        .into_bytes();\n    let Some(value) = counter else {\n        return Ok(bytes);\n    };',
        'a_template_carrying_no_counter_is_copied_byte_for_byte',
    ),
    (
        'M20 create-plan-artifacts reads an unreadable replaced counter as none',
        'src/primitives/create_plan_artifacts.rs',
        'tasks_counter::read(existing, abs)?',
        'tasks_counter::read(existing, abs).unwrap_or(None)',
        'a_replaced_tasks_file_that_cannot_be_read_refuses',
    ),
    (
        'M21 create-plan-artifacts reads a replaced tasks.md that is not UTF-8 as holding no counter',
        'src/primitives/create_plan_artifacts.rs',
        'let Some(existing) = snapshot.text()? else {',
        'let Some(existing) = snapshot.text().unwrap_or(None) else {',
        'a_replaced_tasks_file_that_cannot_be_read_refuses',
    ),
    (
        'M22 create-plan-artifacts names the feature\'s tasks.md for a template whose frontmatter never closes',
        'src/primitives/create_plan_artifacts.rs',
        'let stamped = super::tasks_counter::set(&text, value, template_abs)?;',
        'let stamped = super::tasks_counter::set(&text, value, Path::new("tasks.md"))?;',
        'a_template_whose_frontmatter_never_closes_is_named',
    ),
]

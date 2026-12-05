"""Mutation list for spec 022: `load_current_task` names no task when the walk
seeds no task number and every task is complete, with a `task-unexaminable`
reason, rather than the first task, which `writeCode` would then ask to be
implemented. Each mutation removes one part of that.

Run with `python3 scripts/mutation/run.py scripts/mutation/writecode-no-incomplete-task-022.py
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
        'M1 a complete tasks.md falls back to its first task',
        'src/interpreter/payload.rs',
        '            .find(|t| t.subtasks.iter().any(|s| !s.checked))\n    } else {',
        '            .find(|t| t.subtasks.iter().any(|s| !s.checked))\n            .or_else(|| result.tasks.first())\n    } else {',
        'interpreter::payload::tests::write_code_names_why_its_task_was_not_read',
    ),
    (
        'M2 the no-incomplete-task case gives the no-task reason',
        'src/interpreter/payload.rs',
        '        None if task_number.is_empty() && result.tasks.is_empty() => {',
        '        None if task_number.is_empty() => {',
        'interpreter::payload::tests::write_code_names_why_its_task_was_not_read',
    ),
]

"""Mutation list for spec 079's task 51, items B1 to B3: `invalidate-review`
keeps a column-0 sequence item with the key above it, `check-artifacts`
records a `tasks.md` it cannot read as an unreadable artifact, and the
markdown pipeline table escapes a `|` in a cell. B4 and B5 are served-doc
corrections with no behavior to mutate.

Run with `python3 scripts/mutation/run.py scripts/mutation/stored-waiver-fixes-079-b.py
[ID ...]`; see run.py for the format. This file is data, read with
ast.literal_eval: keep every value a literal. An id is never reused: a mutation
that no longer applies is removed, and the next one takes the next free number.
When the code a mutation anchors on changes, update the anchor in the same
change; `run.py --check` names every anchor that no longer matches exactly
once.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    (
        "M1 a column-0 sequence item starts its own key, so a dropped key's list is orphaned",
        'src/primitives/invalidate_review.rs',
        '        let sequence_item = line == "-" || line.starts_with("- ");',
        '        let sequence_item = false;',
        'primitives::invalidate_review::tests::a_list_at_its_keys_own_indent_goes_or_stays_with_its_key',
    ),
    (
        'M2 an unreadable tasks.md is read as no tasks, silently',
        'src/primitives/check_artifacts.rs',
        '        Err(_) => record_unreadable_artifact(\n            findings,\n            skipped,\n            "task-consistency",\n            status,\n            rel_path(tasks_md, repo),\n        ),',
        '        Err(_) => {}',
        'primitives::check_artifacts::tests::an_unreadable_tasks_file_is_skipped_below_done_not_an_abort primitives::check_artifacts::tests::an_unreadable_tasks_file_blocks_a_done_spec_under_task_consistency',
    ),
    (
        'M3 the markdown table writes a pipe in a cell as it is',
        'src/primitives/pipeline_view.rs',
        '.map(|c| c.replace(\'|\', "\\\\|"))',
        '.map(|c| c.clone())',
        'primitives::pipeline_view::tests::a_pipe_in_a_slug_status_or_dependency_stays_in_its_markdown_cell',
    ),
]

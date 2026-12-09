"""Mutation list for spec 079's task 57: the analysis record's digest of
`tasks.md` leaves out each checked task's prose (`without_checked_task_prose` in
`runtime/src/primitives/analyze_subjects.rs`), keeping its heading, a checked
marker for each box, the scenario pointers it names, a fixed `Done when` marker
for each Done-when line and, whole, each line `line_citations::flagged` flags,
which blocking checks read, so a note with no such citation added to a checked
task leaves the analysis current; a record that digested the file whole stays
current while the text is the same, and the rename exemption compares an
uncommitted edit as the digest does.

Run with `python3 scripts/mutation/run.py scripts/mutation/checked-task-prose-079.py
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
        'M1 tasks.md is digested whole',
        'src/primitives/analyze_subjects.rs',
        '        "tasks.md" => without_checked_task_prose(text).into(),\n',
        '',
        'primitives::analyze_subjects::tests::a_checked_tasks_prose_does_not_move_the_tasks_digest primitives::analyze_subjects::tests::a_checked_tasks_note_leaves_the_analysis_current',
    ),
    (
        'M2 a task with any checked box reads as checked',
        'src/primitives/analyze_subjects.rs',
        "                .all(|&(line, marker)| lines[line].as_bytes()[marker] != b' ');",
        "                .any(|&(line, marker)| lines[line].as_bytes()[marker] != b' ');",
        'primitives::analyze_subjects::tests::a_checked_tasks_prose_does_not_move_the_tasks_digest',
    ),
    (
        'M3 a task with no box reads as checked',
        'src/primitives/analyze_subjects.rs',
        '        let checked = !boxes.is_empty()\n            && boxes',
        '        let checked = boxes',
        'primitives::analyze_subjects::tests::a_checked_tasks_prose_does_not_move_the_tasks_digest',
    ),
    (
        "M4 a checked task's scenario pointers are dropped",
        'src/primitives/analyze_subjects.rs',
        '            let pointers = scenario_pointers(lines[line]);',
        '            let pointers: Vec<&str> = Vec::new();',
        'primitives::analyze_subjects::tests::a_checked_tasks_prose_does_not_move_the_tasks_digest',
    ),
    (
        "M5 a checked task's box without a pointer is dropped",
        'src/primitives/analyze_subjects.rs',
        '                Some(_) => out.push_str("- [x]"),',
        '                Some(_) if !pointers.is_empty() => out.push_str("- [x]"),\n                Some(_) => continue,',
        'primitives::analyze_subjects::tests::a_checked_tasks_prose_does_not_move_the_tasks_digest',
    ),
    (
        'M6 a fenced line in a checked task is dropped',
        'src/primitives/analyze_subjects.rs',
        '            if !checked || skipped[line] {',
        '            if !checked {',
        'primitives::analyze_subjects::tests::a_checked_tasks_prose_does_not_move_the_tasks_digest',
    ),
    (
        "M7 a task's heading is dropped",
        'src/primitives/analyze_subjects.rs',
        "                .all(|&(line, marker)| lines[line].as_bytes()[marker] != b' ');\n        out.push_str(lines[at]);",
        "                .all(|&(line, marker)| lines[line].as_bytes()[marker] != b' ');",
        'primitives::analyze_subjects::tests::a_checked_tasks_prose_does_not_move_the_tasks_digest',
    ),
    (
        'M8 a task runs to the end of the file',
        'src/primitives/analyze_subjects.rs',
        '            .unwrap_or(lines.len());\n        let boxes',
        '            .map(|_| lines.len())\n            .unwrap_or(lines.len());\n        let boxes',
        'primitives::analyze_subjects::tests::a_checked_tasks_prose_does_not_move_the_tasks_digest',
    ),
    (
        'M9 a whole-file digest of the same text reads as stale',
        'src/primitives/analyze_subjects.rs',
        '        if recorded.get(path) != Some(digest) && !whole_file_matches(&dir, path, recorded.get(path))',
        '        if recorded.get(path) != Some(digest)',
        'primitives::analyze_subjects::tests::a_checked_tasks_note_leaves_the_analysis_current',
    ),
    (
        "M10 an uncommitted checked task's note reads as a change",
        'src/primitives/analyze_subjects.rs',
        '    let digested = |text: &str| digested_text(rel, &text.replace("\\r\\n", "\\n")).into_owned();',
        '    let digested = |text: &str| text.replace("\\r\\n", "\\n");',
        'primitives::analyze_subjects::tests::a_checked_tasks_note_left_uncommitted_keeps_the_strip_exempt',
    ),
    (
        'M11 a pointer need not end .md',
        'src/primitives/analyze_subjects.rs',
        '            .is_some_and(|ext| ext == "md")\n        {',
        '            .is_some_and(|_| true)\n        {',
        'primitives::analyze_subjects::tests::a_line_names_only_its_scenario_pointers',
    ),
    (
        "M12 a checked task's Done-when line is dropped",
        'src/primitives/analyze_subjects.rs',
        '                None if pointers.is_empty() && !done_when => continue,',
        '                None if pointers.is_empty() => continue,',
        'primitives::analyze_subjects::tests::a_checked_tasks_done_when_clause_is_kept_as_a_marker',
    ),
    (
        "M13 a checked box's Done-when marker is dropped",
        'src/primitives/analyze_subjects.rs',
        '            if done_when {\n                out.push_str(" Done when");',
        '            if done_when && checkbox(line).is_none() {\n                out.push_str(" Done when");',
        'primitives::analyze_subjects::tests::a_checked_tasks_done_when_clause_is_kept_as_a_marker',
    ),
    (
        "M14 a checked task's line with a line-number citation is dropped",
        'src/primitives/analyze_subjects.rs',
        '            if !crate::primitives::line_citations::flagged(bare).is_empty() {',
        '            if false && !crate::primitives::line_citations::flagged(bare).is_empty() {',
        'primitives::analyze_subjects::tests::a_line_number_citation_in_a_checked_task_moves_the_tasks_digest',
    ),
]

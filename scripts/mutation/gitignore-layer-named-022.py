"""Mutation list for spec 022 task 82: the `.gitignore` layer of the
`writeCode` secret guard names what it could not check in the request's
`gitignore-unchecked`, never passing a file in silence. A project in no work
tree the runtime can open is `no-work-tree`; each `.gitignore` on a sent
file's path that exists and cannot be read, which libgit2 reads as holding no
rule, is `gitignore-unreadable: {name}`, named once and from the work tree's
root; and a file whose ignore query errors is `query-failed: {path}`, still
not ignored. Only a file the request sends is named, the list sits in the
stable prefix before `write-boundary`, and past the read size it moves to the
request's lists file. Each mutation drops, widens or moves one part of those
rules; a test kills each.

Run with `python3 scripts/mutation/run.py scripts/mutation/gitignore-layer-named-022.py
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
        'M1 a project in no work tree sends its files without a word',
        'src/interpreter/payload.rs',
        '    if git_repo.is_none() && !out.is_empty() {\n        gitignore_unchecked.push("no-work-tree".into());\n    }',
        '',
        'interpreter::payload::tests::a_project_in_no_work_tree_names_the_gitignore_layer_it_skipped',
    ),
    (
        'M2 no work tree is named when the request sends no file',
        'src/interpreter/payload.rs',
        '    if git_repo.is_none() && !out.is_empty() {',
        '    if git_repo.is_none() {',
        'interpreter::payload::tests::a_skipped_layer_is_named_only_for_a_file_the_request_sends',
    ),
    (
        'M3 a file the request does not send is named',
        'src/interpreter/payload.rs',
        '        let Ok(content) = std::fs::read_to_string(&canon_abs) else {\n            continue;\n        };\n        for note in notes {',
        '        gitignore_unchecked.extend(notes.clone());\n        let Ok(content) = std::fs::read_to_string(&canon_abs) else {\n            continue;\n        };\n        for note in notes {',
        'interpreter::payload::tests::a_skipped_layer_is_named_only_for_a_file_the_request_sends',
    ),
    (
        'M4 an ignore query error passes the file in silence',
        'src/interpreter/payload.rs',
        '        notes.push(format!("query-failed: {rel}"));\n        false',
        '        false',
        'interpreter::payload::tests::an_ignore_query_error_names_the_file_and_ignores_nothing',
    ),
    (
        'M5 an ignore query error refuses the file',
        'src/interpreter/payload.rs',
        '        notes.push(format!("query-failed: {rel}"));\n        false',
        '        notes.push(format!("query-failed: {rel}"));\n        true',
        'interpreter::payload::tests::an_ignore_query_error_names_the_file_and_ignores_nothing',
    ),
    (
        'M6 an unreadable .gitignore is not named',
        'src/interpreter/payload.rs',
        '            if !readable {',
        '            if false {',
        'interpreter::payload::tests::an_unreadable_gitignore_is_named_once_and_its_files_still_sent interpreter::payload::tests::an_unreadable_gitignore_in_a_subdirectory_project',
    ),
    (
        'M7 an unreadable .gitignore is named once per file it governs',
        'src/interpreter/payload.rs',
        '            if !gitignore_unchecked.contains(&note) {',
        '            if true {',
        'interpreter::payload::tests::an_unreadable_gitignore_is_named_once_and_its_files_still_sent',
    ),
    (
        'M8 a directory named .gitignore reads as a readable file',
        'src/interpreter/payload.rs',
        '            .is_ok_and(|metadata| metadata.is_file()),',
        '            .is_ok(),',
        'interpreter::payload::tests::an_unreadable_gitignore_is_named_once_and_its_files_still_sent interpreter::payload::tests::an_unreadable_gitignore_in_a_subdirectory_project',
    ),
    (
        "M9 the .gitignore files are looked for under the project root, not the work tree's",
        'src/interpreter/payload.rs',
        '        .map(|project| IgnoreFiles::new(project.work_tree_root(&canon_repo)));',
        '        .map(|_| IgnoreFiles::new(canon_repo.clone()));',
        'interpreter::payload::tests::an_unreadable_gitignore_in_a_subdirectory_project_is_named_as_git_names_it',
    ),
    (
        "M10 only the work tree root's .gitignore is checked",
        'src/interpreter/payload.rs',
        '            dir.push_str(part);\n            dir.push(\'/\');\n            names.push(format!("{dir}.gitignore"));',
        '            dir.push_str(part);\n            dir.push(\'/\');',
        'interpreter::payload::tests::an_unreadable_gitignore_is_named_once_and_its_files_still_sent',
    ),
    (
        'M11 an absent .gitignore is named unreadable',
        'src/interpreter/payload.rs',
        '        Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,',
        '        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,',
        'interpreter::payload::tests::an_unreadable_gitignore_in_a_subdirectory_project_is_named_as_git_names_it',
    ),
    (
        'M12 past the read size the skipped layer stays inline',
        'src/interpreter/payload.rs',
        '            "plan-relevant-files",\n            "gitignore-unchecked",\n            "write-boundary",',
        '            "plan-relevant-files",\n            "write-boundary",',
        'interpreter::payload::tests::write_code_past_the_bound_with_paths_moves_its_lists_and_its_tail',
    ),
    (
        'M13 the skipped layer follows write-boundary out of the stable prefix',
        'src/schema/extensions.rs',
        '    #[serde(default, skip_serializing_if = "Vec::is_empty")]\n    pub gitignore_unchecked: Vec<String>,\n    /// Runtime write boundary (glob patterns and concrete paths).\n    pub write_boundary: Vec<String>,',
        '    /// Runtime write boundary (glob patterns and concrete paths).\n    pub write_boundary: Vec<String>,\n    #[serde(default, skip_serializing_if = "Vec::is_empty")]\n    pub gitignore_unchecked: Vec<String>,',
        'schema::extensions::tests::write_code_request_serializes_with_cache_anchor_field_order',
    ),
]

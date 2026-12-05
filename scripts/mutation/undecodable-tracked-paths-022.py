"""Mutation list for spec 022 task 77: no reader of the git index's tracked
paths drops one that is not UTF-8 in silence. `tracked_project_paths` names
each such path lossily, apart from the decoded ones, and each caller names it
in the list it keeps for a subject it did not read: `prune-project`'s two
searches in `unreadable`, `check-corpus-links` in `skipped` as
`path-not-utf8`, and `derive-dependencies` and `derive-references`, through
`list_tracked_specs`, in `unparseable`. Each mutation removes one of those.

Run with `python3 scripts/mutation/run.py scripts/mutation/undecodable-tracked-paths-022.py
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
        'M1 the tracked listing drops a path that is not UTF-8',
        'src/primitives/mod.rs',
        '            Err(err) => tracked\n                .undecodable\n                .push(String::from_utf8_lossy(err.as_bytes()).into_owned()),',
        '            Err(_) => {}',
        'primitives::spec_corpus_tests::tracked_project_paths_names_a_path_that_is_not_utf8_apart',
    ),
    (
        'M2 two undecodable paths sharing a lossy name are named once',
        'src/primitives/mod.rs',
        '    Ok(Some(tracked))\n}',
        '    tracked.undecodable.dedup();\n    Ok(Some(tracked))\n}',
        'primitives::spec_corpus_tests::two_undecodable_paths_with_one_lossy_name_are_each_named',
    ),
    (
        "M3 a path is placed in no project, so another project's path is named",
        'src/primitives/mod.rs',
        '        .filter_map(|entry| project.to_project_bytes(&entry.path).map(<[u8]>::to_vec))',
        '        .filter_map(|entry| project.to_project_bytes(&entry.path).map(<[u8]>::to_vec).or_else(|| Some(entry.path.clone())))',
        'primitives::spec_corpus_tests::an_undecodable_path_is_placed_in_its_project_by_its_bytes',
    ),
    (
        'M4 the tracked-spec listing drops an undecodable spec path',
        'src/primitives/mod.rs',
        '            undecodable: keep(tracked.undecodable),',
        '            undecodable: Vec::new(),',
        'primitives::spec_corpus_tests::list_tracked_specs_names_an_undecodable_spec_path_apart',
    ),
    (
        'M5 the catalog search names no undecodable path unread',
        'src/primitives/prune_project.rs',
        '        unreadable.extend(\n            tracked\n                .undecodable\n                .into_iter()',
        '        unreadable.extend(\n            Vec::<String>::new()\n                .into_iter()',
        'primitives::prune_project::tests::the_search_names_a_tracked_path_that_is_not_utf8_unread',
    ),
    (
        'M6 the catalog search names an undecodable path under the spec root',
        'src/primitives/prune_project.rs',
        '                .undecodable\n                .into_iter()\n                .filter(|path| !path.starts_with(&prefix))\n',
        '                .undecodable\n                .into_iter()\n',
        'primitives::prune_project::tests::the_search_names_a_tracked_path_that_is_not_utf8_unread',
    ),
    (
        'M7 the catalog search names undecodable paths when it reads nothing',
        'src/primitives/prune_project.rs',
        '    if !wanted.is_empty() {\n        for path in &candidates {',
        '    if true {\n        for path in candidates.iter().filter(|_| !wanted.is_empty()) {',
        'primitives::prune_project::tests::with_no_identifier_the_search_names_no_path_unread',
    ),
    (
        'M8 the move search names no undecodable path unread',
        'src/primitives/prune_project/moves.rs',
        '    unreadable.extend(tracked.undecodable);\n',
        '',
        'primitives::prune_project::tests::the_moves_search_names_a_tracked_path_that_is_not_utf8_unread',
    ),
    (
        'M9 check-corpus-links drops an undecodable markdown path',
        'src/primitives/check_corpus_links.rs',
        '    undecodable.extend(tracked.undecodable.into_iter().filter(|rel| markdown(rel)));',
        '',
        'primitives::check_corpus_links::tests::a_tracked_markdown_path_that_is_not_utf8_is_skipped_unread',
    ),
    (
        'M10 check-corpus-links skips an undecodable path it excludes by construction',
        'src/primitives/check_corpus_links.rs',
        '    for relative in undecodable {\n        if is_excluded(&relative, &specs_root, args.scope, generates_references) {',
        '    for relative in undecodable {\n        if false {',
        'primitives::check_corpus_links::tests::a_tracked_markdown_path_that_is_not_utf8_is_skipped_unread',
    ),
    (
        'M11 check-corpus-links skips an undecodable path that is not markdown',
        'src/primitives/check_corpus_links.rs',
        '    undecodable.extend(tracked.undecodable.into_iter().filter(|rel| markdown(rel)));',
        '    undecodable.extend(tracked.undecodable);',
        'primitives::check_corpus_links::tests::a_tracked_markdown_path_that_is_not_utf8_is_skipped_unread',
    ),
    (
        'M12 derive-dependencies drops an undecodable spec path',
        'src/primitives/derive_dependencies.rs',
        '    unparseable.extend(tracked.undecodable);\n',
        '',
        'primitives::derive_dependencies::tests::a_tracked_spec_path_that_is_not_utf8_is_unparseable_not_dropped',
    ),
    (
        'M13 derive-references drops an undecodable spec path',
        'src/primitives/derive_references.rs',
        '    unparseable.extend(tracked.undecodable);\n',
        '',
        'primitives::derive_references::tests::a_tracked_spec_path_that_is_not_utf8_is_unparseable_not_dropped',
    ),
]

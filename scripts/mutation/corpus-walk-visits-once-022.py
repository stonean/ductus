"""Mutation list for spec 022 review R7: the spec-corpus walk of
`check-corpus-links` enters each directory once, by its canonical path, in
sorted name order, so a link to an ancestor does not multiply a file's
examination or its reports. Each mutation removes one part of that.

Run with `python3 scripts/mutation/run.py scripts/mutation/corpus-walk-visits-once-022.py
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
        'M1 a directory already walked is walked again',
        'src/primitives/check_corpus_links.rs',
        '    if !visited.insert(canonical) {\n        return true;',
        '    if !visited.insert(canonical) && false {\n        return true;',
        'primitives::check_corpus_links::tests::a_link_to_an_ancestor_examines_a_file_once',
    ),
    (
        'M2 a directory is remembered by its literal path, not its canonical one',
        'src/primitives/check_corpus_links.rs',
        '    let Ok(canonical) = dir.canonicalize() else {',
        '    let Ok(canonical) = Ok::<PathBuf, ()>(dir.to_path_buf()) else {',
        'primitives::check_corpus_links::tests::two_links_to_an_ancestor_finish_with_the_same_counts',
    ),
    (
        'M3 the entries are visited in reverse name order',
        'src/primitives/check_corpus_links.rs',
        '    entries.sort_by_key(std::fs::DirEntry::file_name);',
        '    entries.sort_by_key(|entry| std::cmp::Reverse(entry.file_name()));',
        'primitives::check_corpus_links::tests::a_link_to_an_unwalked_directory_in_the_base_is_still_followed',
    ),
    (
        'M4 a link to a directory is never followed',
        'src/primitives/check_corpus_links.rs',
        '        if path.is_dir() {\n            if depth_budget == 0 {',
        '        if path.is_dir() && !linked {\n            if depth_budget == 0 {',
        'primitives::check_corpus_links::tests::a_link_to_an_unwalked_directory_in_the_base_is_still_followed',
    ),
]

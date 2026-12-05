"""Mutation list for spec 022 task 78: `list_untracked_specs` names an
untracked spec path that is not UTF-8 lossily, apart from the decoded ones,
and `derive-dependencies` and `derive-references` name it in
`untracked-skipped`. Each mutation removes one of those.

Run it on Linux: each killing test is compiled only where the filesystem
accepts a name that is not UTF-8, and APFS refuses one, so on macOS each
filter runs no test and `run.py` reports an ERROR, never a verdict. From a
macOS checkout, run it in a Linux container over a copy of the tree, as
`undecodable-feature-dirs-022.py`'s docstring shows.

Run with `python3 scripts/mutation/run.py scripts/mutation/undecodable-untracked-specs-022.py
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
        'M1 the untracked listing drops an undecodable spec path',
        'src/primitives/mod.rs',
        '                if is_spec_path(&lossy, specs_root) {\n                    listed.undecodable.push(lossy);',
        '                if is_spec_path(&lossy, specs_root) {\n                    drop(lossy);',
        'primitives::spec_corpus_tests::list_untracked_specs_names_an_undecodable_spec_path_apart',
    ),
    (
        'M2 derive-dependencies drops an untracked undecodable spec path',
        'src/primitives/derive_dependencies.rs',
        '    let untracked = [untracked.decoded, untracked.undecodable].concat();',
        '    let untracked = untracked.decoded;',
        'primitives::derive_dependencies::tests::an_untracked_spec_path_that_is_not_utf8_is_skipped_not_dropped',
    ),
    (
        'M3 derive-references drops an untracked undecodable spec path',
        'src/primitives/derive_references.rs',
        '    let untracked = [untracked.decoded, untracked.undecodable].concat();',
        '    let untracked = untracked.decoded;',
        'primitives::derive_references::tests::an_untracked_spec_path_that_is_not_utf8_is_skipped_not_dropped',
    ),
]

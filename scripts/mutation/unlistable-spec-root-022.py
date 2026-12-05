"""Mutation list for spec 022's review of 2026-12-05, finding G1:
`list_feature_dirs` (`runtime/src/primitives/mod.rs`) answers a spec root that
exists and cannot be listed with an error naming the root, never an empty
listing, so no caller reads an unexamined root as one with no features, while a
missing root stays an empty list. M1 reads an unlistable root as empty, tested
at the listing, M2 the same as `check-owed-work --all` reports it (zero specs
examined, none owing) and M3 as the `routeInboxItem` request builder does
(`available-specs` empty); M4 turns a missing root into an error and M5 leaves
the root unnamed.

The three tests that make a root unlistable by its permission bits fail where
the permission does not bind (running as root), as their own message says; that
is the environment, not the change.

Run with `python3 scripts/mutation/run.py scripts/mutation/unlistable-spec-root-022.py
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
        'M1 the listing reads a spec root it cannot list as one with no features',
        'src/primitives/mod.rs',
        '        Err(source) => return Err(PrimitiveError::Io { path: dir, source }),',
        '        Err(_) => return Ok(ListedPaths::default()),',
        'primitives::spec_corpus_tests::an_unlistable_spec_root_is_an_error_naming_it_and_a_missing_one_is_empty',
    ),
    (
        'M2 check-owed-work reads a spec root it cannot list as no spec examined',
        'src/primitives/mod.rs',
        '        Err(source) => return Err(PrimitiveError::Io { path: dir, source }),',
        '        Err(_) => return Ok(ListedPaths::default()),',
        'primitives::check_owed_work::tests::an_unlistable_spec_root_is_an_error_not_zero_specs',
    ),
    (
        'M3 the routing request offers no feature for a spec root it cannot list',
        'src/primitives/mod.rs',
        '        Err(source) => return Err(PrimitiveError::Io { path: dir, source }),',
        '        Err(_) => return Ok(ListedPaths::default()),',
        'interpreter::payload::tests::available_specs_halt_on_a_spec_root_that_cannot_be_listed',
    ),
    (
        'M4 the listing fails a spec root that is missing',
        'src/primitives/mod.rs',
        '        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {',
        '        Err(source) if false && source.kind() == std::io::ErrorKind::NotFound => {',
        'primitives::spec_corpus_tests::an_unlistable_spec_root_is_an_error_naming_it_and_a_missing_one_is_empty',
    ),
    (
        'M5 the listing error does not name the spec root',
        'src/primitives/mod.rs',
        '        Err(source) => return Err(PrimitiveError::Io { path: dir, source }),',
        '        Err(source) => return Err(PrimitiveError::Io { path: PathBuf::new(), source }),',
        'primitives::spec_corpus_tests::an_unlistable_spec_root_is_an_error_naming_it_and_a_missing_one_is_empty',
    ),
]

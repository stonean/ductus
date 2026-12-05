"""Mutation list for spec 022 task 79: `list_feature_dirs` names a feature
directory whose name is not UTF-8 lossily, apart from the decoded ones, and
each caller names it in the list it keeps for a subject it did not read, or,
for `create-feature`, counts its number. Each mutation removes one of those.

Run it on Linux: every killing test but the pipeline view's is compiled only
where the filesystem accepts a name that is not UTF-8, and APFS refuses one,
so on macOS those filters run no test and `run.py` reports an ERROR, never a
verdict. From a macOS checkout, run it in a Linux container over a copy of
the tree, made outside the APFS bind mount so the fixtures can create such
names (022 task 79, 2026-12-04):

    git ls-files -z --cached --others --exclude-standard \
      | COPYFILE_DISABLE=1 tar --no-xattrs --null -T - -cf "$S/tree.tar"
    docker run --rm -v "$S":/in:ro -v "$S":/out \
      -v ductus-rustup:/usr/local/rustup -v ductus-cargo:/usr/local/cargo/registry \
      -v ductus-target:/target -e CARGO_TARGET_DIR=/target rust:1.99.1 bash -c \
      'mkdir /work && tar -xf /in/tree.tar -C /work && cd /work &&
       python3 scripts/mutation/run.py scripts/mutation/<this list>.py'

The image's rustup installs the toolchain `runtime/rust-toolchain.toml` pins,
and the named volumes keep it and the build between runs. The container runs
as root, so a test that makes a file unreadable by its permissions fails
there, as its own message says; that is the environment, not the change.

Run with `python3 scripts/mutation/run.py scripts/mutation/undecodable-feature-dirs-022.py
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
        'M1 the listing drops an undecodable feature directory',
        'src/primitives/mod.rs',
        '                if is_feature_slug(&lossy) {\n                    listed.undecodable.push(lossy);',
        '                if is_feature_slug(&lossy) {\n                    drop(lossy);',
        'primitives::spec_corpus_tests::list_feature_dirs_names_an_undecodable_feature_apart',
    ),
    (
        'M2 the listing names an undecodable directory that is no feature directory',
        'src/primitives/mod.rs',
        '                if is_feature_slug(&lossy) {\n                    listed.undecodable.push(lossy);',
        '                if true {\n                    listed.undecodable.push(lossy);',
        'primitives::spec_corpus_tests::list_feature_dirs_names_an_undecodable_feature_apart',
    ),
    (
        'M3 the worktree walk names no undecodable feature',
        'src/primitives/mod.rs',
        '    let undecodable = listed\n        .undecodable\n        .iter()',
        '    let undecodable = Vec::<String>::new()\n        .iter()',
        'primitives::spec_corpus_tests::the_worktree_walk_names_an_undecodable_feature_by_its_spec_path',
    ),
    (
        'M4 check-owed-work drops an undecodable feature directory',
        'src/primitives/check_owed_work.rs',
        '        .extend(listed.undecodable.into_iter().map(|feature| OwedWorkSkip {',
        '        .extend(Vec::<String>::new().into_iter().map(|feature| OwedWorkSkip {',
        'primitives::check_owed_work::tests::an_undecodable_feature_directory_is_skipped_as_status_unreadable',
    ),
    (
        'M5 check-audit-records passes over an undecodable feature directory',
        'src/primitives/check_audit_records.rs',
        '        .extend(listed.undecodable.iter().map(|feature| AuditRecordFinding {',
        '        .extend(Vec::<String>::new().iter().map(|feature| AuditRecordFinding {',
        'primitives::check_audit_records::tests::an_undecodable_feature_directory_is_a_spec_unreadable_finding',
    ),
    (
        'M6 dashboard names no unread spec',
        'src/primitives/dashboard.rs',
        '    Ok((entries, questions, listed.undecodable))',
        '    Ok((entries, questions, Vec::new()))',
        'primitives::dashboard::tests::an_undecodable_feature_directory_is_named_unread_and_in_no_entry',
    ),
    (
        'M7 dashboard keeps its unread specs inline past the read size',
        'src/primitives/dashboard.rs',
        '            result.specs_unread_count = Some(result.specs_unread.len());\n            result.specs_unread = Vec::new();\n',
        '',
        'primitives::dashboard::tests::an_undecodable_feature_directory_is_named_unread_and_in_no_entry',
    ),
    (
        'M8 the view shows no Unread specs line',
        'src/primitives/pipeline_view.rs',
        '    if !data.unread_specs.is_empty() {',
        '    if false {',
        'primitives::pipeline_view::tests::a_newline_in_any_hand_written_value_cannot_forge_a_view_line',
    ),
    (
        'M9 resolve-feature names no unread match',
        'src/primitives/resolve_feature.rs',
        '    let unread = match match_identifier(&listed.undecodable, identifier) {',
        '    let unread = match match_identifier(&Vec::new(), identifier) {',
        'primitives::resolve_feature::tests::an_undecodable_feature_the_identifier_matches_is_named_unread',
    ),
    (
        "M10 create-feature reissues an undecodable directory's number",
        'src/primitives/create_feature.rs',
        '        .chain(&listed.undecodable)\n',
        '',
        'primitives::create_feature::tests::an_undecodable_directorys_number_is_never_issued_again',
    ),
    (
        'M11 the path-claim source reads past an undecodable plan',
        'src/primitives/derive_routing_candidates.rs',
        '    for slug in &listed.undecodable {',
        '    for slug in &Vec::<String>::new() {',
        'primitives::derive_routing_candidates::tests::an_undecodable_feature_directory_is_skipped_by_each_corpus_source',
    ),
    (
        'M12 the runtime-work source names no undecodable plan',
        'src/primitives/derive_routing_candidates.rs',
        '    skipped.extend(undecodable.into_iter().map(|slug| RoutingSkip {',
        '    skipped.extend(Vec::<String>::new().into_iter().map(|slug| RoutingSkip {',
        'primitives::derive_routing_candidates::tests::an_undecodable_feature_directory_is_skipped_by_each_corpus_source',
    ),
    (
        'M13 the spec-corpus source names no undecodable directory',
        'src/primitives/derive_routing_candidates.rs',
        '    skipped.extend(listed.undecodable.iter().map(|slug| RoutingSkip {',
        '    skipped.extend(Vec::<String>::new().iter().map(|slug| RoutingSkip {',
        'primitives::derive_routing_candidates::tests::an_undecodable_feature_directory_is_skipped_by_each_corpus_source',
    ),
    (
        'M14 the routeInboxItem request names no unread spec',
        'src/interpreter/payload.rs',
        '    Ok((specs, listed.undecodable))',
        '    Ok((specs, Vec::new()))',
        'interpreter::payload::tests::an_undecodable_feature_directory_is_an_unread_spec_and_no_target',
    ),
    (
        "M15 prune-plan's walk drops an undecodable feature directory",
        'src/primitives/prune_plan.rs',
        '    skipped.extend(name_not_utf8(&listed.undecodable));\n',
        '',
        'primitives::prune_plan::tests::a_walk_skips_an_undecodable_feature_directory',
    ),
    (
        "M16 prune-tasks' walk drops an undecodable feature directory",
        'src/primitives/prune_tasks.rs',
        '    skipped.extend(super::prune_plan::name_not_utf8(&listed.undecodable));\n',
        '',
        'primitives::prune_tasks::tests::a_walk_skips_an_undecodable_feature_directory',
    ),
    (
        "M17 prune-review's walk drops an undecodable feature directory",
        'src/primitives/prune_review.rs',
        '    for feature in &listed.undecodable {',
        '    for feature in &Vec::<String>::new() {',
        'primitives::prune_review::tests::a_walk_skips_an_undecodable_feature_directory_as_unread',
    ),
    (
        'M18 backfill-section-digest drops an undecodable feature directory',
        'src/primitives/backfill_section_digest.rs',
        '    unreadable.extend(\n        listed\n            .undecodable\n',
        '    unreadable.extend(\n        Vec::<String>::new()\n',
        'primitives::backfill_section_digest::tests::an_undecodable_feature_directory_is_named_unreadable',
    ),
    (
        'M19 check-unfolded-specs leaves an undecodable feature directory uncounted',
        'src/primitives/check_unfolded_specs.rs',
        '    let mut examined = u32::try_from(listed.undecodable.len()).unwrap_or(u32::MAX);',
        '    let mut examined = 0_u32;',
        'primitives::check_unfolded_specs::tests::an_undecodable_feature_directory_is_counted_and_never_unfolded',
    ),
    (
        'M20 routeInboxItem keeps its unread specs inline past the read size',
        'src/interpreter/payload.rs',
        '            "unclaimed-paths",\n            "unread-specs",\n',
        '            "unclaimed-paths",\n',
        'interpreter::payload::tests::route_inbox_item_past_the_bound_moves_its_unread_specs',
    ),
]

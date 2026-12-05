"""Mutation list for spec 022's review of 2026-12-05: `derive-routing-candidates`
reads a spec's status as the rest of the runtime does and takes a feature
directory's slug words after either form's prefix, and a report-only
`derive-dependencies` run is shown to write and refuse nothing. Each mutation
removes one of those.

Run with `python3 scripts/mutation/run.py scripts/mutation/routing-status-and-slugs-022.py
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
        'M1 the status is read by a line prefix, not the shared reader',
        'src/primitives/derive_routing_candidates.rs',
        '    frontmatter_status(&content, &spec).unwrap_or_default()\n',
        '    let (frontmatter, _) = crate::primitives::split_frontmatter(&content, &spec).unwrap_or_default();\n    frontmatter\n        .lines()\n        .find_map(|line| line.strip_prefix("status:"))\n        .map(|value| value.trim().to_string())\n        .unwrap_or_default()\n',
        'primitives::derive_routing_candidates::tests::the_status_is_read_as_the_shared_reader_reads_it',
    ),
    (
        'M2 a branch-scoped directory drops its first four bytes, as a sequential one drops its number',
        'src/primitives/derive_routing_candidates.rs',
        '        Some(FeatureForm::BranchScoped { .. }) => {\n            name.split_once(\'.\').and_then(|(_, rest)| after_dash(rest))\n        }\n',
        '        Some(FeatureForm::BranchScoped { .. }) => name.get(4..),\n',
        'primitives::derive_routing_candidates::tests::slug_words_are_the_slug_after_either_forms_prefix',
    ),
    (
        'M3 the identifier of a branch-scoped directory counts as slug words',
        'src/primitives/derive_routing_candidates.rs',
        '        Some(FeatureForm::BranchScoped { .. }) => {\n            name.split_once(\'.\').and_then(|(_, rest)| after_dash(rest))\n        }\n',
        '        Some(FeatureForm::BranchScoped { .. }) => Some(name),\n',
        'primitives::derive_routing_candidates::tests::a_branch_scoped_directory_is_offered_for_the_words_of_its_slug',
    ),
    (
        'M4 a sequential directory keeps its number as slug words',
        'src/primitives/derive_routing_candidates.rs',
        '        Some(FeatureForm::Sequential { .. }) => after_dash(name),\n',
        '        Some(FeatureForm::Sequential { .. }) => Some(name),\n',
        'primitives::derive_routing_candidates::tests::slug_words_are_the_slug_after_either_forms_prefix',
    ),
    (
        'M5 a report-only run reaches the write path',
        'src/primitives/derive_dependencies.rs',
        '        if args.write {\n            before_write(spec);',
        '        if true {\n            before_write(spec);',
        'primitives::derive_dependencies::tests::a_report_only_run_refuses_nothing_and_writes_nothing',
    ),
]

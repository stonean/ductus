"""Mutation list for spec 079's task 51, items C1 and C2: a first review is one
whose record at `HEAD` names no finished run (a run that recorded a skipped pass
or a budget stop is not finished), and a `last-run` already present where a
spec's path first appears (a rename moved the records with the directory) is
carried in, not a run of the reopening (`measure-reopenings`). From spec 079's
review of 2026-12-07: each of a spec's own files is contained before it is
probed, in order, so a `spec-and-plan.md` that leaves the checkout is never
read and a `spec.md` that does makes the reference broken (M4, M5,
`resolve-references`); the default reopening window is the 30 days
`MEASURE_REOPENINGS` states (M6).

Run with `python3 scripts/mutation/run.py scripts/mutation/stored-waiver-fixes-079-c.py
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
        'M1 a run that stopped early still ends the first review',
        'src/primitives/compute_review_scope.rs',
        '        .is_none_or(|run| run.cut_short)\n',
        '        .is_none_or(|_run| false)\n',
        'primitives::compute_review_scope::tests::a_run_that_stopped_early_leaves_the_next_review_a_first_review',
    ),
    (
        'M2 every recorded run leaves the next review a first review',
        'src/primitives/compute_review_scope.rs',
        '        .is_none_or(|run| run.cut_short)\n',
        '        .is_none_or(|_run| true)\n',
        'primitives::compute_review_scope::tests::a_finished_run_leaves_the_next_review_a_later_one primitives::compute_review_scope::tests::an_unchanged_plan_entry_stays_only_on_the_first_review',
    ),
    (
        'M3 a last-run present where the path first appears counts as a run',
        'src/primitives/measure_reopenings.rs',
        '                if parents.iter().all(|parent| !parent.contains_key(feature)) {',
        '                if false {',
        'primitives::measure_reopenings::tests::a_record_carried_across_a_rename_is_no_run_of_the_reopening primitives::measure_reopenings::tests::a_rename_alone_leaves_the_carried_record_uncounted',
    ),
    (
        'M4 only spec.md is contained before it is probed',
        'src/primitives/resolve_references.rs',
        '        if super::validate_contained(&specs_dir, &format!("{}/{name}", entry.spec)).is_err() {',
        '        if super::validate_contained(&specs_dir, &format!("{}/spec.md", entry.spec)).is_err() {',
        'primitives::resolve_references::tests::a_spec_and_plan_linked_outside_the_checkout_is_broken_not_read',
    ),
    (
        'M5 a spec.md that leaves the spec root is passed over for spec-and-plan.md',
        'src/primitives/resolve_references.rs',
        '        if super::validate_contained(&specs_dir, &format!("{}/{name}", entry.spec)).is_err() {\n            return Ok((ReferenceOutcome::Broken, None));\n        }',
        '        if super::validate_contained(&specs_dir, &format!("{}/{name}", entry.spec)).is_err() {\n            continue;\n        }',
        'primitives::resolve_references::tests::a_spec_linked_outside_the_checkout_is_broken_beside_a_spec_and_plan',
    ),
    (
        'M6 the default reopening window is not the 30 days the description states',
        'src/primitives/measure_reopenings.rs',
        'const REOPENING_WINDOW_DAYS: u64 = 30;',
        'const REOPENING_WINDOW_DAYS: u64 = 31;',
        'primitives::measure_reopenings::tests::the_default_window_counts_back_from_now',
    ),
]

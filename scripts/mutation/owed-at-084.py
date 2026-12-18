"""Mutation list for 084's scenario `review-owed-on-a-done-spec`:
`compute-review-scope`'s `owed-at` (`owed_at`, `is_done` and its two uses in
`runtime/src/primitives/compute_review_scope.rs`).

Run with `python3 scripts/mutation/run.py scripts/mutation/owed-at-084.py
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
        'M1 a spec below done reads as done',
        'src/primitives/compute_review_scope.rs',
        '    if !done {\n        OwedAt::BeforeDone\n',
        '    if false {\n        OwedAt::BeforeDone\n',
        'primitives::compute_review_scope::tests::owed_at_says_when_the_owed_review_runs',
    ),
    (
        'M2 code owed under a done spec waits for its next reopening',
        'src/primitives/compute_review_scope.rs',
        '    } else if owed_by.is_empty()\n        && !re_enabled.is_some_and(ReEnabled::owes)\n',
        '    } else if !re_enabled.is_some_and(ReEnabled::owes)\n',
        'primitives::compute_review_scope::tests::owed_at_says_when_the_owed_review_runs',
    ),
    (
        'M3 an absent or held record waits for its next reopening',
        'src/primitives/compute_review_scope.rs',
        '        && !re_enabled.is_some_and(ReEnabled::owes)\n        && run.is_some_and(|run| !holds_done_until_reviewed(run))\n',
        '        && !re_enabled.is_some_and(ReEnabled::owes)\n',
        'primitives::compute_review_scope::tests::owed_at_says_when_the_owed_review_runs',
    ),
    (
        'M4 any readable status reads as done',
        'src/primitives/compute_review_scope.rs',
        '        .as_deref()\n        == Some("done")\n',
        '        .is_some()\n',
        'primitives::compute_review_scope::tests::owed_at_says_when_the_owed_review_runs',
    ),
    (
        'M5 owed-at is present though no review is owed',
        'src/primitives/compute_review_scope.rs',
        '    let owed_at = review_owed.then(|| owed_at(is_done(&feature_dir), run, owing));',
        '    let owed_at = Some(owed_at(is_done(&feature_dir), run, owing));',
        'primitives::compute_review_scope::tests::owed_at_is_absent_unless_a_review_is_owed_and_inline_in_either_form',
    ),
    (
        'M6 the result drops owed-at',
        'src/primitives/compute_review_scope.rs',
        '        owed_at: scope.owed_at,\n',
        '        owed_at: None,\n',
        'primitives::compute_review_scope::tests::owed_at_is_absent_unless_a_review_is_owed_and_inline_in_either_form',
    ),
]

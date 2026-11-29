"""Mutation list for spec 022's review of 2026-11-29 (window since 1a71b69f): `append-task`
refuses an empty `body` with no `slug`, which would write a task with no item (M1).

Run with `python3 scripts/mutation/run.py scripts/mutation/review-022-since-1a71b69f.py
[ID ...]`; see run.py for the format. This file is data, read with ast.literal_eval: keep every
value a literal. An id is never reused: a mutation that no longer applies is removed, and the
next one takes the next free number. When the code a mutation anchors on changes, update the
anchor in the same change; `run.py --check` names every anchor that no longer matches exactly
once.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    (
        'M1 an empty body with no slug is accepted',
        'src/primitives/append_task.rs',
        '    if args.slug.is_none() && args.body.as_ref().is_some_and(Vec::is_empty) {\n',
        '    if false {\n',
        'primitives::append_task::tests::an_empty_body_without_a_slug_is_refused',
    ),
]

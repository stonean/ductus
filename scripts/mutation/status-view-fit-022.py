"""Mutation list for spec 022 (review of 2026-12-05, item R6): the pipeline
view's `render` tries every open row on its own before it cuts any, since the
line counting the cut rows is gone once none is cut and the view with every
row can be shorter than the view with one fewer, so a bisection over the row
count alone returns too few rows. Each mutation removes one part of that.

Run with `python3 scripts/mutation/run.py scripts/mutation/status-view-fit-022.py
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
        'M1 render never tries every open row on its own',
        'src/primitives/pipeline_view.rs',
        '        if fits(&view(&every_row)) {\n            return view(&every_row);',
        '        if false {\n            return view(&every_row);',
        'primitives::pipeline_view::tests::a_bound_that_holds_every_open_row_keeps_every_open_row',
    ),
    (
        'M2 render tries every open row only when no row at all fits',
        'src/primitives/pipeline_view.rs',
        '        if fits(&view(&every_row)) {\n            return view(&every_row);',
        '        if fits(&view(&rowless)) && fits(&view(&every_row)) {\n            return view(&every_row);',
        'primitives::pipeline_view::tests::a_bound_that_holds_every_open_row_keeps_every_open_row',
    ),
    (
        'M3 render keeps no row of the rows below every one',
        'src/primitives/pipeline_view.rs',
        '            let rows = largest(open.saturating_sub(1), |rows| {',
        '            let rows = largest(0, |rows| {',
        'primitives::pipeline_view::tests::still_over_the_bound_the_rows_past_it_are_cut_and_counted',
    ),
]

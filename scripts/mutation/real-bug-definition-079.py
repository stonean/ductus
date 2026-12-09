"""Mutation list for spec 079's AC34, task 53: the constitution's
§brownfield-inbox alone defines a real bug, and each other home points at it.
`a_real_bug_is_defined_once_in_the_constitution_and_every_home_points_at_it`
(`runtime/tests/review_command.rs`) holds the served docs below and the four
markdown homes: `framework/commands/review.md` step 10,
`framework/commands/analyze.md` step 19, and the review and analyze
references. This list mutates only the served docs, since run.py writes under
runtime/ alone; the markdown homes' mutants were run by hand when the test
landed, each one killed.

Run with `python3 scripts/mutation/run.py scripts/mutation/real-bug-definition-079.py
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
        'M1 write-review\'s real-bug field drops its pointer',
        'src/schema/primitives.rs',
        "    /// The observation shows a real bug, as the constitution's §brownfield-inbox defines\n    /// it (spec 079, AC34). The rule never waives it.\n",
        "    /// The observation shows a real bug (spec 079, AC34). The rule never waives it.\n",
        '--test review_command a_real_bug_is_defined_once_in_the_constitution_and_every_home_points_at_it',
    ),
    (
        'M2 write-review\'s real-bug field restates the broader definition',
        'src/schema/primitives.rs',
        "    /// it (spec 079, AC34). The rule never waives it.\n",
        "    /// it, or missing one (spec 079, AC34). The rule never waives it.\n",
        '--test review_command a_real_bug_is_defined_once_in_the_constitution_and_every_home_points_at_it',
    ),
    (
        'M3 performReview\'s real-bug field drops its pointer',
        'src/schema/extensions.rs',
        "    /// The observation shows a real bug, as the constitution's §brownfield-inbox\n    /// defines it (spec 079, AC34), so the record lists its `path`, then required,\n",
        "    /// The observation shows a real bug (spec 079, AC34), so the record lists its\n    /// `path`, then required,\n",
        '--test review_command a_real_bug_is_defined_once_in_the_constitution_and_every_home_points_at_it',
    ),
    (
        'M4 write-review\'s description drops its pointer',
        'src/schema/descriptions.rs',
        "real-bug when it shows a real bug as the constitution's §brownfield-inbox defines it, which",
        "real-bug when it shows a real bug, which",
        '--test review_command a_real_bug_is_defined_once_in_the_constitution_and_every_home_points_at_it',
    ),
]

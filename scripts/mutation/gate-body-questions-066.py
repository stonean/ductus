"""Mutation list for spec 066 task 33 (AC7): `check-review-gate` blocks `done`
while the spec body's `## Open Questions` holds an unresolved question, counted
by `read-spec`'s parser, after the markdown lint and ahead of the scenarios'
questions and every record check, so no record, deferral or waiver releases
it. Each mutation drops, widens or moves one part of that rule; a test kills
each.

Run with `python3 scripts/mutation/run.py scripts/mutation/gate-body-questions-066.py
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
        'M1 a body question does not block',
        'src/primitives/check_review_gate.rs',
        '    if let Some(blocked) = spec_question_block(body, &rel_dir, &project) {\n        return Ok(blocked);\n    }\n',
        '',
        'primitives::check_review_gate::tests::a_body_question_holds_done_though_its_analysis_finding_is_deferred primitives::check_review_gate::tests::a_body_question_reads_after_the_lint_and_before_scenarios_and_records',
    ),
    (
        'M2 a resolved question counts as open',
        'src/primitives/check_review_gate.rs',
        '    let questions = read_spec::parse_open_questions(body, "Open Questions");\n',
        '    let mut questions = read_spec::parse_open_questions(body, "Open Questions");\n    questions.extend(read_spec::parse_open_questions(body, "Resolved Questions"));\n',
        'primitives::check_review_gate::tests::a_body_question_moved_to_resolved_questions_holds_nothing',
    ),
    (
        "M3 a body question reads after the scenarios' questions",
        'src/primitives/check_review_gate.rs',
        '    if let Some(blocked) = spec_question_block(body, &rel_dir, &project) {\n        return Ok(blocked);\n    }\n    if let Some(blocked) = scenario_question_block(&feature_dir, &args.feature, &project) {\n        return Ok(blocked);\n    }\n',
        '    if let Some(blocked) = scenario_question_block(&feature_dir, &args.feature, &project) {\n        return Ok(blocked);\n    }\n    if let Some(blocked) = spec_question_block(body, &rel_dir, &project) {\n        return Ok(blocked);\n    }\n',
        'primitives::check_review_gate::tests::a_body_question_reads_after_the_lint_and_before_scenarios_and_records',
    ),
    (
        'M4 a body question reads after the review record',
        'src/primitives/check_review_gate.rs',
        [
            '    if let Some(blocked) = spec_question_block(body, &rel_dir, &project) {\n        return Ok(blocked);\n    }\n',
            '    if review.blocking {\n        return Ok(must_violations_block(\n',
        ],
        [
            '',
            '    if let Some(blocked) = spec_question_block(body, &rel_dir, &project) {\n        return Ok(blocked);\n    }\n    if review.blocking {\n        return Ok(must_violations_block(\n',
        ],
        'primitives::check_review_gate::tests::a_body_question_reads_after_the_lint_and_before_scenarios_and_records',
    ),
    (
        'M5 a body question reads ahead of the markdown lint',
        'src/primitives/check_review_gate.rs',
        [
            '    if let Some(blocked) = spec_question_block(body, &rel_dir, &project) {\n        return Ok(blocked);\n    }\n',
            '    if let Some(blocked) = markdown_lint_block(&rel_dir, repo, lint)? {\n',
        ],
        [
            '',
            '    if let Some(blocked) = spec_question_block(body, &rel_dir, &project) {\n        return Ok(blocked);\n    }\n    if let Some(blocked) = markdown_lint_block(&rel_dir, repo, lint)? {\n',
        ],
        'primitives::check_review_gate::tests::a_body_question_reads_after_the_lint_and_before_scenarios_and_records',
    ),
]

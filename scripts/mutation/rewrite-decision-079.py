"""Mutation list for spec 079's `rewrite-decision`
(`runtime/src/primitives/rewrite_decision.rs`, task 46): it replaces one stored
waiver in a review record, named by its key, flattened, and by the
`decided-at` its judgment read, with a person's deferral or waiver, or removes
it for a fixed finding, keeping the entry's `covers`, `contract-break`,
`real-bug` mark and open-schema fields; it lists a real bug or a broken
contract its deferral leaves open in `open-findings` where it sorts, refuses
what would move a count, the rule's waiver and a record with an open fix-round
loop, splices the record line by line keeping its line endings, and writes it
only while it holds the bytes it read (`BE-TXN-002`).

Run with `python3 scripts/mutation/run.py scripts/mutation/rewrite-decision-079.py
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
        'M1 a record holding an open fix-round loop is rewritten',
        'src/primitives/rewrite_decision.rs',
        '    if block.fix_rounds_open == Some(true) {',
        '    if false {',
        'primitives::rewrite_decision::tests::an_absent_or_open_record_is_refused',
    ),
    (
        'M2 a deferral is rewritten',
        'src/primitives/rewrite_decision.rs',
        '    if applied.outcome != DecisionOutcome::Waived {',
        '    if false {',
        'primitives::rewrite_decision::tests::the_key_names_a_waiver_as_it_was_judged',
    ),
    (
        'M3 a decision re-decided since it was judged is overwritten',
        'src/primitives/rewrite_decision.rs',
        '    if decided_at != Some(args.from_decided_at.trim()) {',
        '    if false {',
        'primitives::rewrite_decision::tests::the_key_names_a_waiver_as_it_was_judged',
    ),
    (
        'M4 a violation takes a real-bug mark',
        'src/primitives/rewrite_decision.rs',
        '    if violation && args.real_bug {',
        '    if false {',
        'primitives::rewrite_decision::tests::a_violation_is_rewritten_only_where_no_count_moves',
    ),
    (
        'M5 a violation deferred to work that releases nothing is written uncounted',
        'src/primitives/rewrite_decision.rs',
        '    if violation && deferred && !released {',
        '    if false {',
        'primitives::rewrite_decision::tests::a_violation_is_rewritten_only_where_no_count_moves',
    ),
    (
        'M6 every deferral reads as released',
        'src/primitives/rewrite_decision.rs',
        '    let released = deferred && decisions::releases(repo, root, feature, disposition);',
        '    let released = deferred;',
        'primitives::rewrite_decision::tests::a_real_bug_deferred_to_its_own_spec_is_listed_open primitives::rewrite_decision::tests::a_violation_is_rewritten_only_where_no_count_moves',
    ),
    (
        'M7 a work item releases no real bug',
        'src/primitives/rewrite_decision.rs',
        '        && !decisions::defers_to_a_work_item(disposition);',
        '        ;',
        'primitives::rewrite_decision::tests::a_real_bug_released_is_not_listed_open',
    ),
    (
        'M8 a broken contract left open is not listed',
        'src/primitives/rewrite_decision.rs',
        '        && (real_bug || contract_break)',
        '        && real_bug',
        'primitives::rewrite_decision::tests::the_entry_keeps_its_marks_covers_and_extras',
    ),
    (
        'M9 a stored real-bug mark is not read',
        'src/primitives/rewrite_decision.rs',
        '    let real_bug = args.real_bug || entry.real_bug == Some(true);',
        '    let real_bug = args.real_bug;',
        'primitives::rewrite_decision::tests::a_stored_real_bug_mark_is_kept_without_the_flag',
    ),
    (
        'M10 the contract-break mark is dropped',
        'src/primitives/rewrite_decision.rs',
        '        contract_break: judged.contract_break.then_some(true),',
        '        contract_break: None,',
        'primitives::rewrite_decision::tests::the_entry_keeps_its_marks_covers_and_extras',
    ),
    (
        'M11 the real-bug mark is not written',
        'src/primitives/rewrite_decision.rs',
        '        real_bug: judged.real_bug.then_some(true),',
        '        real_bug: None,',
        'primitives::rewrite_decision::tests::a_rules_waiver_becomes_a_persons_leaving_every_other_byte primitives::rewrite_decision::tests::a_stored_real_bug_mark_is_kept_without_the_flag',
    ),
    (
        "M12 a violation's covers is dropped",
        'src/primitives/rewrite_decision.rs',
        '        covers: entry.covers,\n        gating: None,',
        '        covers: None,\n        gating: None,',
        'primitives::rewrite_decision::tests::the_entry_keeps_its_marks_covers_and_extras',
    ),
    (
        'M13 an open-schema field is dropped',
        'src/primitives/rewrite_decision.rs',
        '        extra: entry.extra.clone(),',
        '        extra: BTreeMap::new(),',
        'primitives::rewrite_decision::tests::the_entry_keeps_its_marks_covers_and_extras',
    ),
    (
        "M14 the rewrite keeps the old decided-at",
        'src/primitives/rewrite_decision.rs',
        '        decided_at: Some(now.to_string()),',
        '        decided_at: entry.decided_at.clone(),',
        'primitives::rewrite_decision::tests::a_rules_waiver_becomes_a_persons_leaving_every_other_byte',
    ),
    (
        'M15 the rewrite keeps the old decider',
        'src/primitives/rewrite_decision.rs',
        '        decided_by: author,',
        '        decided_by: entry.decided_by.clone(),',
        'primitives::rewrite_decision::tests::a_rules_waiver_becomes_a_persons_leaving_every_other_byte',
    ),
    (
        'M16 a fixed finding keeps its first entry',
        'src/primitives/rewrite_decision.rs',
        '        .filter(|index| written.is_none() || *index != judged.first)',
        '        .filter(|index| *index != judged.first)',
        'primitives::rewrite_decision::tests::a_fixed_finding_removes_its_entry',
    ),
    (
        'M17 a later duplicate stays',
        'src/primitives/rewrite_decision.rs',
        '        .filter(|index| written.is_none() || *index != judged.first)',
        '        .filter(|_| written.is_none())',
        'primitives::rewrite_decision::tests::a_later_duplicate_goes_and_a_malformed_entry_stays',
    ),
    (
        'M18 a file already listed open is listed again',
        'src/primitives/rewrite_decision.rs',
        '        .filter(|file| !open.iter().any(|path| path == file));',
        '        .filter(|_| true);',
        'primitives::rewrite_decision::tests::an_open_finding_sorts_into_the_list_once',
    ),
    (
        'M19 an open finding goes first rather than where it sorts',
        'src/primitives/rewrite_decision.rs',
        '        let at = open.iter().filter(|path| path.as_str() < file).count();',
        '        let at = open.iter().filter(|_| false).count();',
        'primitives::rewrite_decision::tests::an_open_finding_sorts_into_the_list_once',
    ),
    (
        'M20 a list emptied keeps its key',
        'src/primitives/rewrite_decision.rs',
        '    if edit.removed.len() == edit.entries {',
        '    if false {',
        'primitives::rewrite_decision::tests::fixing_the_only_entry_drops_the_list_with_its_key',
    ),
    (
        "M21 the written entry's lines end in LF whatever the record's do",
        'src/primitives/rewrite_decision.rs',
        "        inserted.insert(item.start, lines.replace('\\n', ending));",
        '        inserted.insert(item.start, lines.to_string());',
        '--test crlf_preservation rewrite_decision_preserves_crlf',
    ),
    (
        'M22 a list already there gains a second open-findings key',
        'src/primitives/rewrite_decision.rs',
        '        if edit.listed_before == 0 {',
        '        if true {',
        'primitives::rewrite_decision::tests::an_open_finding_sorts_into_the_list_once',
    ),
    (
        "M23 an edit at the frontmatter's last line doubles the newline before the fence",
        'src/primitives/rewrite_decision.rs',
        "    if !fm.ends_with('\\n') && spliced.ends_with('\\n') {",
        '    if false {',
        'primitives::rewrite_decision::tests::fixing_the_only_entry_drops_the_list_with_its_key',
    ),
    (
        'M24 an undispositioned outcome is accepted',
        'src/primitives/rewrite_decision.rs',
        '        DispositionOutcome::Undispositioned => {',
        '        DispositionOutcome::Undispositioned if false => {',
        'primitives::rewrite_decision::tests::a_rewrite_records_a_persons_decision_or_a_fix',
    ),
    (
        "M25 the rule's waiver is accepted",
        'src/primitives/rewrite_decision.rs',
        '        DispositionOutcome::Waived if disposition.by_rule => {',
        '        DispositionOutcome::Waived if false => {',
        'primitives::rewrite_decision::tests::a_rewrite_records_a_persons_decision_or_a_fix',
    ),
    (
        'M26 `rule` is accepted as a decider',
        'src/primitives/rewrite_decision.rs',
        '    if who == RULE_DECIDER {',
        '    if false {',
        'primitives::rewrite_decision::tests::a_rewrite_records_a_persons_decision_or_a_fix',
    ),
    (
        'M27 a fixed finding asks who decided it',
        'src/primitives/rewrite_decision.rs',
        '    if disposition.outcome == DispositionOutcome::Fixed {\n        return Ok(None);\n    }',
        '    if false {\n        return Ok(None);\n    }',
        'primitives::rewrite_decision::tests::a_rewrite_records_a_persons_decision_or_a_fix',
    ),
    (
        'M28 a companion spanning lines is accepted',
        'src/primitives/rewrite_decision.rs',
        '        validate_single_line(PRIMITIVE, &argument, companion)?;',
        '        let _ = (&argument, companion);',
        'primitives::rewrite_decision::tests::a_rewrite_records_a_persons_decision_or_a_fix',
    ),
    (
        'M29 a decider spanning lines is accepted',
        'src/primitives/rewrite_decision.rs',
        '    validate_single_line(PRIMITIVE, "decided-by", who)?;',
        '    let _ = who.len();',
        'primitives::rewrite_decision::tests::a_rewrite_records_a_persons_decision_or_a_fix',
    ),
    (
        'M30 a call naming both records rewrites the feature\'s',
        'src/primitives/rewrite_decision.rs',
        '        (Some(_), true) => Err(invalid(',
        '        (Some(_), true) if false => Err(invalid(',
        'primitives::rewrite_decision::tests::a_call_names_one_record',
    ),
    (
        'M31 a call that lost its feature rewrites the project record',
        'src/primitives/rewrite_decision.rs',
        '        (None, false) => Err(PrimitiveError::MissingArgument {',
        '        (None, false) if false => Err(PrimitiveError::MissingArgument {',
        'primitives::rewrite_decision::tests::a_call_names_one_record',
    ),
    (
        "M32 a deferral's missing work is accepted",
        'src/primitives/rewrite_decision.rs',
        '    )?;\n    let deferred = disposition.outcome == DispositionOutcome::Deferred;',
        '    )\n    .ok();\n    let deferred = disposition.outcome == DispositionOutcome::Deferred;',
        'primitives::rewrite_decision::tests::a_deferral_names_work_that_exists_and_an_open_bug_its_file',
    ),
    (
        'M33 a real bug left open naming no file is listed under an empty path',
        'src/primitives/rewrite_decision.rs',
        '        let file = decisions::key_anchor(&applied.key).ok_or_else(|| {',
        '        let file = decisions::key_anchor(&applied.key).or(Some("")).ok_or_else(|| {',
        'primitives::rewrite_decision::tests::a_deferral_names_work_that_exists_and_an_open_bug_its_file',
    ),
    (
        'M34 the record is written unguarded',
        'src/primitives/rewrite_decision.rs',
        '    guarded::write_guarded(&snapshot, &after)?;',
        '    std::fs::write(repo.join(&rel), &after).map_err(|source| PrimitiveError::Io {\n        path: rel.clone().into(),\n        source,\n    })?;',
        'primitives::rewrite_decision::tests::a_record_changed_since_its_read_is_left_as_the_other_writer_made_it',
    ),
    (
        'M35 no key is read as a violation\'s',
        'src/primitives/decisions.rs',
        'pub(crate) fn is_violation_key(key: &str) -> bool {\n    key.strip_prefix("rule ")',
        'pub(crate) fn is_violation_key(key: &str) -> bool {\n    key.is_empty() && key.strip_prefix("rule ")',
        'primitives::rewrite_decision::tests::a_violation_is_rewritten_only_where_no_count_moves',
    ),
    (
        'M36 a key is matched exactly rather than flattened',
        'src/primitives/rewrite_decision.rs',
        '        .filter(|(_, decision)| decisions::same_key(&decision.key, &args.key))',
        '        .filter(|(_, decision)| decision.key == args.key)',
        'primitives::rewrite_decision::tests::a_key_is_matched_as_one_line',
    ),
    (
        'M37 a list not split into one item per entry is spliced as though it were',
        'src/primitives/rewrite_decision.rs',
        '            .filter(|span| span.items.len() == entries)',
        '            .filter(|_| true)',
        'primitives::rewrite_decision::tests::a_list_that_does_not_split_is_refused_unwritten',
    ),
    (
        'M38 the read-back compares no field beside the two lists',
        'src/primitives/rewrite_decision.rs',
        '    if others_than(before_fm, &edited)? != others_than(after_fm, &edited)? {',
        '    if false {',
        'primitives::rewrite_decision::tests::a_splice_that_would_change_anything_but_the_edit_is_refused',
    ),
    (
        'M39 the read-back takes any entry for one it keeps',
        'src/primitives/rewrite_decision.rs',
        '            (Some(Some(kept)), Some(entry)) if kept == entry => {}',
        '            (Some(Some(_)), Some(_)) => {}',
        'primitives::rewrite_decision::tests::a_splice_that_would_change_anything_but_the_edit_is_refused',
    ),
    (
        'M40 the read-back takes any entry for the one written',
        'src/primitives/rewrite_decision.rs',
        '                    == edit.written => {}',
        '                    == edit.written\n                    || true => {}',
        'primitives::rewrite_decision::tests::a_splice_that_would_change_anything_but_the_edit_is_refused',
    ),
    (
        'M41 the read-back takes any open-findings list',
        'src/primitives/rewrite_decision.rs',
        '    if listed != open {',
        '    if false {',
        'primitives::rewrite_decision::tests::a_splice_that_would_change_anything_but_the_edit_is_refused primitives::rewrite_decision::tests::an_open_finding_with_nowhere_to_go_is_refused_unwritten',
    ),
    (
        'M42 a blank key is looked up',
        'src/primitives/rewrite_decision.rs',
        '    if args.key.trim().is_empty() {',
        '    if false {',
        'primitives::rewrite_decision::tests::a_blank_key_or_judgment_is_missing',
    ),
    (
        'M43 a blank judgment is compared',
        'src/primitives/rewrite_decision.rs',
        '    if args.from_decided_at.trim().is_empty() {',
        '    if false {',
        'primitives::rewrite_decision::tests::a_blank_key_or_judgment_is_missing',
    ),
    (
        'M44 a record with no skipped-passes line gains open-findings at its first line',
        'src/primitives/rewrite_decision.rs',
        '                .position(|line| content(line).starts_with(AFTER_OPEN_FINDINGS))',
        '                .position(|_| true)',
        'primitives::rewrite_decision::tests::an_open_finding_with_nowhere_to_go_is_refused_unwritten',
    ),
]

"""Mutation list for spec 066's AC6 and AC2 (`f65ef759`, `680e4739`) and task 35: a removed line-number citation is a
mechanical edit, through the one definition in
`runtime/src/primitives/line_citations.rs` that `mechanical_sweep` reads, each citation on a line stripped or kept on its
own, and nothing else becomes mechanical; and `write-analysis` refuses an
unexamined reason outside the data model's closed set. Task 35: only a URL's
authority or a `user@host`'s host is a host, whose `:N` is a port, so a path
past the authority or after a bare colon is cited; and on the `ductus exec`
path a refused tick is reported beside its verdict, on the walk's stream too, while the rest are
marked.
Each mutation widens or drops one part of those rules; a test kills each.

Run with `python3 scripts/mutation/run.py scripts/mutation/line-citation-strip-066.py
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
        'M1 a line whose only change strips a citation is judged token by token',
        'src/primitives/mechanical_sweep.rs',
        '        if line_citations::strips_to(old_line, new_line) {\n            continue;\n        }\n',
        '',
        'primitives::mechanical_sweep::tests::a_stripped_citation_is_no_rewrite primitives::analyze_subjects::tests::a_strip_only_commit_leaves_the_records_current',
    ),
    (
        'M2 a stripped token beside another change is a rewrite',
        'src/primitives/mechanical_sweep.rs',
        '            if a != b && line_citations::strip(a) != b {\n',
        '            if a != b {\n',
        'primitives::mechanical_sweep::tests::a_strip_beside_another_change_is_judged_on_that_change',
    ),
    (
        'M3 the added side is stripped too, so a renumbered citation is exempt',
        'src/primitives/mechanical_sweep.rs',
        '            if a != b && line_citations::strip(a) != b {\n',
        '            if a != b && line_citations::strip(a) != line_citations::strip(b) {\n',
        'primitives::mechanical_sweep::tests::an_added_or_renumbered_citation_is_a_rewrite',
    ),
    (
        'M4 any extension makes a bare token a path, so a host and port is a citation',
        'src/primitives/line_citations.rs',
        "        && (token.contains('/') || EXTENSIONS.iter().any(|e| e.eq_ignore_ascii_case(extension)))\n",
        '',
        'primitives::line_citations::tests::hosts_ports_and_other_colons_are_not_citations primitives::mechanical_sweep::tests::a_port_removed_from_a_host_is_a_rewrite',
    ),
    (
        'M5 a host takes a colon suffix',
        'src/primitives/line_citations.rs',
        "            Some(b':') if !names_a_host(bytes, start, token) => colon_suffix_end(line, at),\n",
        "            Some(b':') => colon_suffix_end(line, at),\n",
        'primitives::line_citations::tests::hosts_ports_and_other_colons_are_not_citations',
    ),
    (
        'M6 a suffix that runs on into a word or a path still ends a citation',
        'src/primitives/line_citations.rs',
        "    !line[end..]\n        .chars()\n        .next()\n        .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '/'))\n",
        '    !line[end..].is_empty() || line.len() >= end\n',
        'primitives::line_citations::tests::hosts_ports_and_other_colons_are_not_citations',
    ),
    (
        'M11 a colon range is cut at its first number',
        'src/primitives/line_citations.rs',
        "        end = range_end;\n    }\n    if line[end..].starts_with(':')\n",
        "        let _ = range_end;\n    }\n    if line[end..].starts_with(':')\n",
        'primitives::line_citations::tests::each_citation_form_is_found',
    ),
    (
        'M12 an en dash does not join a range',
        'src/primitives/line_citations.rs',
        "        .filter(|c| matches!(c, '-' | '–'))\n",
        "        .filter(|c| matches!(c, '-'))\n",
        'primitives::line_citations::tests::each_citation_form_is_found',
    ),
    (
        'M13 a column is cut off',
        'src/primitives/line_citations.rs',
        '        end = column_end;\n',
        '        let _ = column_end;\n',
        'primitives::line_citations::tests::each_citation_form_is_found',
    ),
    (
        'M14 a line anchor is no citation',
        'src/primitives/line_citations.rs',
        "            Some(b'#') => anchor_suffix_end(line, at),\n",
        '',
        'primitives::line_citations::tests::each_citation_form_is_found',
    ),
    (
        'M15 a line anchor range is cut at its first line',
        'src/primitives/line_citations.rs',
        '        && let Some(range_end) = digits_end(line, end + 2)\n    {\n        end = range_end;\n',
        '        && let Some(range_end) = digits_end(line, end + 2)\n    {\n        let _ = range_end;\n',
        'primitives::line_citations::tests::each_citation_form_is_found',
    ),
    (
        'M16 an edit left uncommitted over a committed strip is exempted with it',
        'src/primitives/analyze_subjects.rs',
        '            uncommitted_change_digested(repository, &head_tree, &git_path, &repo.join(path), rel)\n                || index.changed_beyond_spelling(&git_path)\n',
        '            index.changed_beyond_spelling(&git_path)\n',
        'primitives::analyze_subjects::tests::an_uncommitted_edit_over_a_committed_strip_still_stales',
    ),
    (
        'M17 a criterion tick left uncommitted over a committed strip is an uncommitted change',
        'src/primitives/analyze_subjects.rs',
        '    let digested = |text: &str| digested_text(rel, &text.replace("\\r\\n", "\\n")).into_owned();',
        '    let digested = |text: &str| text.replace("\\r\\n", "\\n");',
        'primitives::analyze_subjects::tests::a_tick_left_uncommitted_over_a_committed_strip_keeps_the_analysis_current',
    ),
    (
        'M18 line endings a checkout converted are an uncommitted change',
        'src/primitives/analyze_subjects.rs',
        '    let digested = |text: &str| digested_text(rel, &text.replace("\\r\\n", "\\n")).into_owned();',
        '    let digested = |text: &str| digested_text(rel, text).into_owned();',
        'primitives::analyze_subjects::tests::converted_line_endings_over_a_committed_strip_keep_the_exemption',
    ),
    (
        'M20 a citation cannot be kept beside a stripped one',
        'src/primitives/line_citations.rs',
        '    kept || aligns(old, new, rest, first.suffix.end, new_at)\n',
        '    let _ = kept;\n    aligns(old, new, rest, first.suffix.end, new_at)\n',
        'primitives::line_citations::tests::a_strip_of_some_citations_is_a_strip',
    ),
    (
        'M21 no bound on the citations tried one by one',
        'src/primitives/line_citations.rs',
        '    if citations.len() > MAX_ONE_BY_ONE {\n        return strip(old) == new;\n    }\n',
        '',
        'primitives::line_citations::tests::past_the_bound_only_a_whole_strip_counts',
    ),
    (
        'M22 a reason outside the closed set is recorded',
        'src/primitives/write_analysis.rs',
        '    refuse_unknown_reasons(args)?;\n',
        '',
        'primitives::write_analysis::tests::a_reason_outside_the_closed_set_is_refused',
    ),
    (
        "M23 a range anchor's second L is optional",
        'src/primitives/line_citations.rs',
        '    if line[end..].starts_with("-L")\n        && let Some(range_end) = digits_end(line, end + 2)\n',
        "    if line[end..].starts_with('-')\n        && let Some(range_end) =\n            digits_end(line, end + 1 + usize::from(line[end + 1..].starts_with('L')))\n",
        'primitives::line_citations::tests::a_range_anchor_needs_its_second_l',
    ),
    (
        'M24 any token after a colon is a host, as before task 35',
        'src/primitives/line_citations.rs',
        "        Some(b':') => token\n            .strip_prefix(\"//\")\n            .is_some_and(|authority| !authority.contains('/')),",
        "        Some(b':') => true,",
        'primitives::line_citations::tests::each_citation_form_is_found',
    ),
    (
        "M25 a URL's path past its authority is a host",
        'src/primitives/line_citations.rs',
        "            .is_some_and(|authority| !authority.contains('/')),",
        "            .is_some(),",
        'primitives::line_citations::tests::each_citation_form_is_found',
    ),
    (
        'M26 any token after an at sign is a host',
        'src/primitives/line_citations.rs',
        "        Some(b'@') => !token.contains('/'),",
        "        Some(b'@') => true,",
        'primitives::line_citations::tests::each_citation_form_is_found',
    ),
    (
        'M27 a refused tick halts the walk with the earlier verdicts ticked',
        'src/interpreter/mod.rs',
        "            Err(error) => marked.push(serde_json::json!({\n                \"index\": verdict.index,\n                \"met\": verdict.met,\n                \"refused\": error.to_string(),\n            })),",
        "            Err(error) => return Err(error.into()),",
        'interpreter::tests::a_refused_tick_is_reported_and_the_rest_are_marked',
    ),
    (
        'M28 the host after an at sign is a path',
        'src/primitives/line_citations.rs',
        "        Some(b'@') => !token.contains('/'),",
        "        Some(b'@') => false,",
        'primitives::line_citations::tests::hosts_ports_and_other_colons_are_not_citations',
    ),
    (
        'M29 a refused tick is named nowhere on the walk\'s stream',
        'src/interpreter/mod.rs',
        "        for line in refused_tick_lines(name, &result) {\n            self.emit_progress(line, Some(step_label.to_owned()), Some(name.into()))?;\n        }\n",
        '',
        'interpreter::tests::a_refused_tick_is_reported_on_the_exec_stream',
    ),
]

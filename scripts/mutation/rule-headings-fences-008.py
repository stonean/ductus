"""Mutation list for spec 008 task 52: every reader of a rule file sees the
same rules. A heading or a `**DEPRECATED` label inside a fenced block is the
block's content and defines, ends or labels nothing, and a heading a tab
follows the `#` run of defines no rule, as `parse_rule_sections` reads them
(`runtime/src/primitives/rule_sections.rs` `rule_headings` and
`section_label_lines`, `check_rule_ids.rs` `compute`,
`read_deprecation_labels.rs` `read_file`). Each behavior is mutated once and
killed by the test that names it.

Run with `python3 scripts/mutation/run.py scripts/mutation/rule-headings-fences-008.py
[ID ...]`; see run.py for the format. This file is data, read with
ast.literal_eval: keep every value a literal. An id is never reused: a
mutation that no longer applies is removed, and the next one takes the next
free number. When the code a mutation anchors on changes, update the anchor
in the same change; `run.py --check` names every anchor that no longer
matches exactly once.
"""

EXPECTED_SURVIVORS = {}

# M4 and M5 rebuild the whole-file scan the readers used before 008 task 52,
# the rule-ID grammar under the multi-line flag heading_id_regex no longer
# carries, since every caller now passes it one line.

MUTATIONS = [
    (
        'M1 a fenced rule heading defines a rule',
        'src/primitives/rule_sections.rs',
        '        if !fences.holds(line.trim())\n            && parse_atx_heading(line).is_some()\n',
        '        if !(fences.holds(line.trim()) && false)\n            && parse_atx_heading(line).is_some()\n',
        'primitives::rule_sections::tests::every_reader_sees_the_same_rules primitives::check_rule_ids::tests::a_fenced_heading_or_label_defines_nothing primitives::read_deprecation_labels::tests::a_fenced_heading_or_label_is_the_fences_content',
    ),
    (
        'M2 a heading a tab follows the # run of defines a rule',
        'src/primitives/rule_sections.rs',
        '            && parse_atx_heading(line).is_some()\n            && let Some(cap) = heading_id_regex().captures(line)\n',
        '            && let Some(cap) = heading_id_regex().captures(line)\n',
        'primitives::rule_sections::tests::every_reader_sees_the_same_rules primitives::check_rule_ids::tests::a_fenced_heading_or_label_defines_nothing',
    ),
    (
        'M3 a fenced line ends a section or labels its rule',
        'src/primitives/rule_sections.rs',
        '        if fences.holds(line.trim()) {\n            continue;\n        }\n        if let Some((level, _)) = parse_atx_heading(line)\n',
        '        if let Some((level, _)) = parse_atx_heading(line)\n',
        'primitives::rule_sections::tests::every_reader_sees_the_same_rules primitives::check_rule_ids::tests::a_fenced_heading_or_label_defines_nothing',
    ),
    (
        'M4 check-rule-ids reads rule headings by its own whole-file scan',
        'src/primitives/check_rule_ids.rs',
        '        for (heading_start, id) in rule_headings(&content) {\n',
        '        for cap in regex::Regex::new(r"(?m)^#{2,4}\\s+([A-Z]{2,5}-[A-Z][A-Z0-9]+-\\d{3,4})\\b").unwrap().captures_iter(&content) {\n            let (heading_start, id) = (cap.get(0).map_or(0, |m| m.start()), cap[1].to_string());\n',
        'primitives::check_rule_ids::tests::a_fenced_heading_or_label_defines_nothing',
    ),
    (
        'M5 read-deprecation-labels reads rule headings by its own whole-file scan',
        'src/primitives/read_deprecation_labels.rs',
        '    for (heading_start, id) in rule_headings(content) {\n',
        '    for cap in regex::Regex::new(r"(?m)^#{2,4}\\s+([A-Z]{2,5}-[A-Z][A-Z0-9]+-\\d{3,4})\\b").unwrap().captures_iter(content) {\n        let (heading_start, id) = (cap.get(0).map_or(0, |m| m.start()), cap[1].to_string());\n',
        'primitives::read_deprecation_labels::tests::a_fenced_heading_or_label_is_the_fences_content',
    ),
    (
        'M6 read-deprecation-labels lists a fenced label',
        'src/primitives/read_deprecation_labels.rs',
        '        .filter(|&(index, line)| !in_fence[index] && line.contains("**DEPRECATED"))\n',
        '        .filter(|&(index, line)| in_fence[index] || line.contains("**DEPRECATED"))\n',
        'primitives::read_deprecation_labels::tests::a_fenced_heading_or_label_is_the_fences_content',
    ),
]

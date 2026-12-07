"""Mutation list for spec 051 task 40: a sequential directory whose slug holds a
`.` is a feature, a name both forms read stays branch-scoped, and a name that
may be a file's (a path's last component, a link segment no `/` follows, a
tree entry that is no tree) is read without that reading, so a spec-root file
such as `001-notes.md` is no spec. Each mutation removes the reading or one of
its file guards, or one of the screens 051's review of 2026-12-07 put on a
fold target taken from text; the test it names fails without it.

Run with `python3 scripts/mutation/run.py scripts/mutation/dotted-sequential-names-051.py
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
        'M1 a sequential name holding a dot is read as neither form',
        'src/primitives/mod.rs',
        '    parse_feature_leaf(name).or_else(|| parse_sequential(name))\n',
        '    parse_feature_leaf(name)\n',
        'primitives::tests::parse_feature_dir_reads_a_dotted_sequential_slug',
    ),
    (
        'M2 a name both forms read is sequential',
        'src/primitives/mod.rs',
        '    parse_feature_leaf(name).or_else(|| parse_sequential(name))\n',
        '    parse_sequential(name).or_else(|| parse_feature_leaf(name))\n',
        'primitives::tests::parse_feature_dir_reads_a_dotted_sequential_slug',
    ),
    (
        'M3 a name that may be a file reads a dotted slug as sequential',
        'src/primitives/mod.rs',
        '        Some((identifier, rest)) => parse_branch_scoped(identifier, rest),\n        None => parse_sequential(name),\n    }\n}\n\n/// [`parse_feature_dir`] of a tree entry',
        '        Some((identifier, rest)) => {\n            parse_branch_scoped(identifier, rest).or_else(|| parse_sequential(name))\n        }\n        None => parse_sequential(name),\n    }\n}\n\n/// [`parse_feature_dir`] of a tree entry',
        'primitives::tests::parse_feature_leaf_reads_no_file_as_a_spec',
    ),
    (
        'M4 a tree entry that is no tree is read as a directory',
        'src/primitives/mod.rs',
        '    if entry.kind() == Some(git2::ObjectType::Tree) {\n        parse_feature_dir(name)\n',
        '    if entry.kind().is_some() {\n        parse_feature_dir(name)\n',
        'check_stuck::tests::a_file_beside_the_directories_holds_no_specs_file',
    ),
    (
        'M5 a spec-root file is owned by the spec its name opens with',
        'src/primitives/mod.rs',
        '        None => parse_feature_leaf(rest).map(|_| rest.to_string()),\n',
        '        None => Some(rest.to_string()),\n',
        'primitives::tests::spec_feature_slug_names_no_spec_root_file',
    ),
    (
        'M6 a spec-root file lies in the spec directory its name opens with',
        'src/primitives/commit_attribution.rs',
        '    let parse = if component.len() < rest.len() {\n        parse_feature_dir\n    } else {\n        parse_feature_leaf\n    };\n',
        '    let parse = parse_feature_dir;\n',
        'commit_attribution::tests::a_spec_root_file_is_no_specs_directory',
    ),
    (
        "M7 a file beside the directories is taken for a spec's directory by a commit's membership",
        'src/primitives/commit_attribution.rs',
        '                .filter(|entry| parse_feature_entry(entry).is_some())\n',
        '',
        'commit_attribution::tests::a_spec_root_file_is_no_specs_directory',
    ),
    (
        "M8 a file beside the directories is taken for a spec's directory by the rename lookup",
        'src/primitives/check_stuck.rs',
        '        .filter(|entry| parse_feature_entry(entry).is_some())\n',
        '',
        'check_stuck::tests::a_file_beside_the_directories_holds_no_specs_file',
    ),
    (
        "M9 a file beside the directories is listed as a spec's directory",
        'src/primitives/check_stuck.rs',
        '            if let Some(form) = parse_feature_entry(&entry) {\n',
        '            if let Some(form) = crate::primitives::parse_feature_dir(name) {\n',
        'check_stuck::tests::a_file_beside_the_directories_holds_no_specs_file',
    ),
    (
        'M10 a link to a spec-root file derives a dependency',
        'src/primitives/derive_dependencies.rs',
        "    let form = if s[end..].starts_with('/') {\n        super::parse_feature_dir(seg)\n    } else {\n        super::parse_feature_leaf(seg)\n    };\n",
        '    let form = super::parse_feature_dir(seg);\n',
        'derive_dependencies::tests::a_dotted_sequential_directory_is_an_edge_and_a_spec_root_file_none',
    ),
    (
        'M11 a link into a dotted sequential directory derives no dependency',
        'src/primitives/derive_dependencies.rs',
        "    let form = if s[end..].starts_with('/') {\n        super::parse_feature_dir(seg)\n    } else {\n        super::parse_feature_leaf(seg)\n    };\n",
        '    let form = super::parse_feature_leaf(seg);\n',
        'derive_dependencies::tests::a_dotted_sequential_directory_is_an_edge_and_a_spec_root_file_none',
    ),
    (
        'M12 a cross-service link to a spec-root file is aimed at a spec',
        'src/primitives/derive_references.rs',
        '    let form = if directory {\n        super::parse_feature_dir(slug)\n    } else {\n        super::parse_feature_leaf(slug)\n    };\n',
        '    let form = super::parse_feature_dir(slug);\n',
        'derive_references::tests::a_dotted_sequential_directory_is_aimed_at_and_a_spec_root_file_stays_out',
    ),
    (
        'M13 a cross-service link into a dotted sequential directory is not aimed at a spec',
        'src/primitives/derive_references.rs',
        '    let form = if directory {\n        super::parse_feature_dir(slug)\n    } else {\n        super::parse_feature_leaf(slug)\n    };\n',
        '    let form = super::parse_feature_leaf(slug);\n',
        'derive_references::tests::a_dotted_sequential_directory_is_aimed_at_and_a_spec_root_file_stays_out',
    ),
    (
        'M15 the corpus readers drop a sequential directory whose slug holds a dot',
        'src/primitives/mod.rs',
        '    parse_feature_leaf(name).or_else(|| parse_sequential(name))\n',
        '    parse_feature_leaf(name)\n',
        '--test mixed_corpus a_sequential_directory_whose_slug_holds_a_dot_is_listed_and_resolved',
    ),
    (
        'M16 a cross-spec-impact entry climbing out after three digits reaches the containment',
        'src/primitives/check_review_gate.rs',
        '    if super::parse_feature_dir(target).is_none() || super::validate_no_traversal(target).is_err() {\n',
        '    if super::parse_feature_dir(target).is_none() {\n',
        'check_review_gate::tests::a_traversing_entry_shaped_as_a_sequential_name_reads_nothing',
    ),
    (
        "M17 a commit tag's word holding a dot after a number names no spec",
        'src/primitives/mod.rs',
        '    parse_feature_leaf(name).or_else(|| parse_sequential(name))\n',
        '    parse_feature_leaf(name)\n',
        'commit_tag::tests::a_word_holding_a_dot_after_a_number_names_that_spec',
    ),
    (
        'M18 create-feature writes a fold target holding a path separator or a control character',
        'src/primitives/create_feature.rs',
        '    if !super::is_plain_name(target)\n        || !matches!(\n',
        '    if !matches!(\n',
        'create_feature::tests::a_fold_target_holding_a_separator_or_a_control_character_is_refused',
    ),
    (
        'M19 validate-frontmatter passes a fold target holding a path separator or a control character',
        'src/primitives/validate_frontmatter.rs',
        '    if !super::is_plain_name(target)\n        || !matches!(\n',
        '    if !matches!(\n',
        'validate_frontmatter::tests::a_fold_target_holding_a_separator_or_a_control_character_is_blocking',
    ),
    (
        "M20 the generators' spec listing drops a sequential directory whose slug holds a dot",
        'src/primitives/mod.rs',
        '    is_feature_slug(feature) && matches!(file, "spec.md" | "spec-and-plan.md")\n',
        '    parse_feature_leaf(feature).is_some() && matches!(file, "spec.md" | "spec-and-plan.md")\n',
        'spec_corpus_tests::spec_path_recognition_is_scoped_to_the_root_and_shape',
    ),
    (
        'M21 the fold-target screen lets through a noncharacter, which no control or whitespace test catches',
        'src/primitives/mod.rs',
        "            .any(|c| c == '/' || c == '\\\\' || c.is_whitespace() || is_line_hazard(c))\n",
        "            .any(|c| c == '/' || c == '\\\\' || c.is_whitespace() || c.is_control())\n",
        'create_feature::tests::a_fold_target_holding_a_separator_or_a_control_character_is_refused',
    ),
    (
        'M22 the fold-target screen lets through whitespace, which cuts short or spoils an unquoted folds-into line',
        'src/primitives/mod.rs',
        "            .any(|c| c == '/' || c == '\\\\' || c.is_whitespace() || is_line_hazard(c))\n",
        "            .any(|c| c == '/' || c == '\\\\' || is_line_hazard(c))\n",
        'a_fold_target_holding_a_separator_or_a_control_character',
    ),
    (
        'M23 the fold-target screen lets through a trailing colon, which YAML reads as a mapping indicator',
        'src/primitives/mod.rs',
        "    !name.ends_with(':')\n        && !name\n",
        "    !name\n",
        'a_fold_target_holding_a_separator_or_a_control_character',
    ),
]

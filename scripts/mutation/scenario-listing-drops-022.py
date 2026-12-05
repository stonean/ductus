"""Mutation list for spec 022's scenario `unreadable-scenario-is-reported`:
`list_scenario_files` returns the `.md` entries it could not offer as scenarios
beside the files it listed, and a `scenarios/` that refuses a listing, with
its error, and each caller reports them in the list it keeps for a subject it
did not read, scenario-consistency included, or halts, as an exec fold does
(task 81); `refuse_outward_link` prints a link's name and
resolved path on one line; `feature_artifacts` hands the body-path,
line-number and link-adjacent-drift families those entries, a `scenarios/`
that refuses a listing, and each fixed-name artifact that exists as any
entry, a dangling link included; `read_spec` tells an unreadable `review.md`
from an absent one. Each mutation removes one of those.

M2 is run in the Linux container, as `undecodable-feature-dirs-022.py`'s
docstring describes: its killing test is compiled only where the filesystem
accepts a name that is not UTF-8, and APFS refuses one, so on macOS its filter
runs no test and `run.py` reports an ERROR, never a verdict. The others run
anywhere.

Run with `python3 scripts/mutation/run.py scripts/mutation/scenario-listing-drops-022.py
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
        'M1 the listing drops a .md entry that is not a regular file',
        'src/primitives/mod.rs',
        '            _ => {\n                listed.unreadable.push(path);\n                continue;\n            }',
        '            _ => {\n                continue;\n            }',
        'primitives::tests::list_scenario_files_names_a_dangling_link_unread',
    ),
    (
        'M2 the listing drops a .md name that is not UTF-8',
        'src/primitives/mod.rs',
        '            Err(_) => listed.unreadable.push(path),',
        '            Err(_) => {}',
        'primitives::tests::list_scenario_files_names_a_non_utf8_name_unread',
    ),
    (
        'M3 the listing names a subdirectory called .md as unread',
        'src/primitives/mod.rs',
        '            Ok(meta) if meta.is_dir() => continue,\n',
        '',
        'primitives::tests::list_scenario_files_matches_md_case_insensitively',
    ),
    (
        'M4 read-spec names no entry the listing could not offer',
        'src/primitives/read_spec.rs',
        '    for path in listed.unreadable {',
        '    for path in Vec::<std::path::PathBuf>::new() {',
        'primitives::read_spec::tests::a_dangling_scenario_link_is_reported_not_read_as_clean',
    ),
    (
        'M5 check-artifacts scans no entry the listing could not offer',
        'src/primitives/check_artifacts.rs',
        '        .chain(listed.unreadable)\n',
        '',
        'primitives::check_artifacts::tests::a_dangling_scenario_link_is_recorded_as_unreadable',
    ),
    (
        'M6 check-artifacts records a dangling scenario link under no family',
        'src/primitives/read_spec.rs',
        '        unreadable_paths.push(path);\n    }\n    for name in listed.files {',
        '    }\n    for name in listed.files {',
        'primitives::check_artifacts::tests::a_dangling_scenario_link_blocks_a_done_spec',
    ),
    (
        'M7 validate-frontmatter checks no entry the listing could not offer',
        'src/primitives/validate_frontmatter.rs',
        '    for path in &listed.unreadable {',
        '    for path in &Vec::<std::path::PathBuf>::new() {',
        'primitives::validate_frontmatter::tests::a_dangling_scenario_link_is_a_hard_fail',
    ),
    (
        'M8 the fold keeps no entry the listing could not offer',
        'src/interpreter/payload.rs',
        '        .chain(unreadable)\n',
        '',
        'interpreter::payload::tests::fold_scenarios_keep_a_dangling_link_detail_less',
    ),
    (
        'M9 an outward link refusal prints the link name raw',
        'src/primitives/mod.rs',
        '    let shown = flatten_line(\n        &link\n            .strip_prefix(base)\n            .unwrap_or(link)\n            .display()\n            .to_string(),\n    );',
        '    let shown = link\n        .strip_prefix(base)\n        .unwrap_or(link)\n        .display()\n        .to_string();',
        'primitives::tests::an_outward_link_with_a_newline_in_its_name_is_refused_on_one_line',
    ),
    (
        'M10 an outward link refusal prints the resolved path raw',
        'src/primitives/mod.rs',
        '            flatten_line(&resolved.display().to_string()),\n',
        '            resolved.display(),\n',
        'primitives::tests::an_outward_link_whose_target_has_a_newline_in_its_name_is_refused_on_one_line',
    ),
    (
        'M11 the families reading through feature_artifacts list no entry the listing could not offer',
        'src/primitives/check_artifacts.rs',
        '        .filter(|path| !outward.covers(path) && path.symlink_metadata().is_ok())\n        .collect();\n    out.extend(scenario_artifact_paths(\n        &feature_dir.join("scenarios"),\n        outward,\n    ));',
        '        .filter(|path| !outward.covers(path) && path.symlink_metadata().is_ok())\n        .collect();\n    out.extend(\n        unlinked_scenario_files(&feature_dir.join("scenarios"), outward)\n            .files\n            .iter()\n            .map(|name| feature_dir.join("scenarios").join(name))\n            .filter(|path| !outward.covers(path)),\n    );',
        'primitives::check_artifacts::tests::a_dangling_scenario_link_blocks_a_done_spec',
    ),
    (
        'M12 the families reading through feature_artifacts drop a fixed-name artifact that is a dangling link',
        'src/primitives/check_artifacts.rs',
        '        .filter(|path| !outward.covers(path) && path.symlink_metadata().is_ok())',
        '        .filter(|path| !outward.covers(path) && path.is_file())',
        'primitives::check_artifacts::tests::a_dangling_optional_artifact_link_blocks_a_done_spec',
    ),
    (
        'M13 the same families drop it below done as well',
        'src/primitives/check_artifacts.rs',
        '        .filter(|path| !outward.covers(path) && path.symlink_metadata().is_ok())',
        '        .filter(|path| !outward.covers(path) && path.is_file())',
        'primitives::check_artifacts::tests::a_dangling_optional_artifact_link_is_recorded_as_unreadable',
    ),
    (
        'M14 read-spec collapses an unreadable review record into an absent one',
        'src/primitives/read_spec.rs',
        '                crate::primitives::RecordLoad::Unreadable(_) => (None, true),',
        '                crate::primitives::RecordLoad::Unreadable(_) => (None, false),',
        'primitives::check_artifacts::tests::an_unparseable_review_record_is_recorded_as_unreadable',
    ),
    (
        'M15 check-artifacts applies the grandfather exemption to an unreadable review record',
        'src/primitives/check_artifacts.rs',
        '    if spec.review_unreadable {',
        '    if false {',
        'primitives::check_artifacts::tests::an_unparseable_review_record_is_recorded_as_unreadable',
    ),
    (
        'M16 link-adjacent-drift drops a plan.md or tasks.md that is a dangling link',
        'src/primitives/check_artifacts.rs',
        '    feature_artifacts(feature_dir, outward, &["spec.md", "plan.md", "tasks.md"])\n',
        '    let mut out: Vec<PathBuf> = ["spec.md", "plan.md", "tasks.md"]\n        .iter()\n        .map(|name| feature_dir.join(name))\n        .filter(|path| !outward.covers(path) && path.is_file())\n        .collect();\n    out.extend(scenario_artifact_paths(\n        &feature_dir.join("scenarios"),\n        outward,\n    ));\n    out\n',
        'primitives::check_artifacts::tests::a_dangling_scanned_artifact_link_blocks_a_done_spec',
    ),
    (
        'M17 the same family drops it below done as well',
        'src/primitives/check_artifacts.rs',
        '    feature_artifacts(feature_dir, outward, &["spec.md", "plan.md", "tasks.md"])\n',
        '    let mut out: Vec<PathBuf> = ["spec.md", "plan.md", "tasks.md"]\n        .iter()\n        .map(|name| feature_dir.join(name))\n        .filter(|path| !outward.covers(path) && path.is_file())\n        .collect();\n    out.extend(scenario_artifact_paths(\n        &feature_dir.join("scenarios"),\n        outward,\n    ));\n    out\n',
        'primitives::check_artifacts::tests::a_dangling_scanned_artifact_link_is_recorded_as_unreadable',
    ),
    (
        'M18 the families reading scenarios drop the scenarios/ the listing names unlistable',
        'src/primitives/check_artifacts.rs',
        '        .filter(|path| path.as_path() != scenarios_dir || scenarios_dir.is_dir())\n',
        '        .filter(|path| path.as_path() != scenarios_dir)\n',
        'primitives::check_artifacts::tests::a_scenarios_directory_that_refuses_a_listing_blocks_a_done_spec_in_each_family',
    ),
    (
        'M19 the same families read it so below done as well',
        'src/primitives/check_artifacts.rs',
        '        .filter(|path| path.as_path() != scenarios_dir || scenarios_dir.is_dir())\n',
        '        .filter(|path| path.as_path() != scenarios_dir)\n',
        'primitives::check_artifacts::tests::a_scenarios_directory_that_refuses_a_listing_is_recorded_by_each_family_reading_scenarios',
    ),
    (
        'M20 the listing reads a scenarios/ that refuses a listing as one with no scenario',
        'src/primitives/mod.rs',
        '        Err(err) => {\n            return ListedScenarios {\n                files: Vec::new(),\n                unreadable: vec![scenarios_dir.to_path_buf()],\n                refusal: Some(err.to_string()),\n            };\n        }\n',
        '        Err(_) => {\n            return ListedScenarios::default();\n        }\n',
        'primitives::tests::list_scenario_files_names_a_directory_that_refuses_a_listing',
    ),
    (
        'M21 read-spec reads it so once its own probe is retired',
        'src/primitives/mod.rs',
        '        Err(err) => {\n            return ListedScenarios {\n                files: Vec::new(),\n                unreadable: vec![scenarios_dir.to_path_buf()],\n                refusal: Some(err.to_string()),\n            };\n        }\n',
        '        Err(_) => {\n            return ListedScenarios::default();\n        }\n',
        'primitives::read_spec::tests::a_scenarios_directory_that_refuses_a_listing_is_reported_not_read_as_clean',
    ),
    (
        'M22 validate-frontmatter reads it so',
        'src/primitives/mod.rs',
        '        Err(err) => {\n            return ListedScenarios {\n                files: Vec::new(),\n                unreadable: vec![scenarios_dir.to_path_buf()],\n                refusal: Some(err.to_string()),\n            };\n        }\n',
        '        Err(_) => {\n            return ListedScenarios::default();\n        }\n',
        'primitives::validate_frontmatter::tests::an_unlistable_scenarios_directory_is_a_hard_fail',
    ),
    (
        'M23 validate-frontmatter loses the refusal and its error text',
        'src/primitives/validate_frontmatter.rs',
        '    if let Some(source) = &listed.refusal {\n',
        '    if let Some(source) = &None::<String> {\n',
        'primitives::validate_frontmatter::tests::an_unlistable_scenarios_directory_is_a_hard_fail',
    ),
    (
        'M24 scenario-consistency reads a scenarios/ that refuses a listing as one holding none',
        'src/primitives/check_artifacts.rs',
        '    if listed.refusal.is_some() {\n',
        '    if false {\n',
        'primitives::check_artifacts::tests::a_scenarios_directory_that_refuses_a_listing_blocks_a_done_spec_in_each_family',
    ),
    (
        'M25 an exec fold routes and retires a scenarios/ it could not list',
        'src/interpreter/payload.rs',
        '    if listed.unreadable.contains(&scenarios_dir) {\n',
        '    if false {\n',
        'interpreter::payload::tests::fold_scenarios_halt_on_a_directory_that_refuses_a_listing',
    ),
    (
        'M26 the dashboard counts a scenarios/ it could not list, its discard undone',
        'src/primitives/dashboard.rs',
        '    u32::try_from(list_scenario_files(scenarios_dir).files.len()).unwrap_or(u32::MAX)\n',
        '    let listed = list_scenario_files(scenarios_dir);\n    u32::try_from(listed.files.len() + listed.unreadable.len()).unwrap_or(u32::MAX)\n',
        'primitives::dashboard::tests::an_unlistable_scenarios_directory_counts_no_scenario_by_decision',
    ),
]

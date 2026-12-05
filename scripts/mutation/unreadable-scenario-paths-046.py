"""Mutation list for spec 046 task 12: check-artifacts records an unreadable
scenario at the path read-spec's scan read, the listed file (its `.MD`
extension's case included) or the `scenarios/` directory itself when it
refuses a listing, never a path rebuilt from the slug. Each mutation rebuilds,
misplaces or drops one part of that rule; a test kills each.

Run with `python3 scripts/mutation/run.py scripts/mutation/unreadable-scenario-paths-046.py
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
        "M1 an unreadable scenario's path is rebuilt from its slug",
        'src/primitives/read_spec.rs',
        '            unreadable_paths.push(scenario_path);\n',
        '            unreadable_paths.push(scenarios_dir.join(format!("{}.md", Path::new(&name).file_stem().and_then(|stem| stem.to_str()).unwrap_or(name.as_str()))));\n',
        'primitives::check_artifacts::tests::an_unreadable_scenario_is_recorded_at_its_listed_name',
    ),
    (
        'M2 a directory that refuses a listing is recorded as a file under it',
        'src/primitives/mod.rs',
        '                unreadable: vec![scenarios_dir.to_path_buf()],\n',
        '                unreadable: vec![scenarios_dir.join("scenarios/.md")],\n',
        'primitives::check_artifacts::tests::a_scenarios_directory_that_refuses_a_listing_is_recorded_as_itself',
    ),
    (
        'M3 check-artifacts records no unreadable scenario',
        'src/primitives/check_artifacts.rs',
        '    for target in &spec.scenario_unreadable_paths {\n',
        '    for target in spec.scenario_unreadable_paths.iter().take(0) {\n',
        'primitives::check_artifacts::tests::an_unreadable_scenario_is_recorded_at_its_listed_name',
    ),
]

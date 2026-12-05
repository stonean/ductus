"""Mutation list for spec 067 task 29: `check-artifacts` reads no file in a
feature directory through a link that leaves the project. Each mutation drops
one guard at a read the family-wide test could not see: `plan.md` in
`check_plan_consistency`, the filter of the fixed names that
`scanned_artifacts` and `body_artifacts` share through `feature_artifacts`,
the filter of `scenario_artifact_paths`, the scenario walk both share, and
the `scenario_slugs` filter. The test
that kills them, `a_linked_body_is_read_by_no_family`, links a body every
reading family would flag and runs every family.

Run with `python3 scripts/mutation/run.py scripts/mutation/outward-link-reads-067.py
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
        'M1 check_plan_consistency reads a plan.md linked outside the project',
        'src/primitives/check_artifacts.rs',
        '    if outward.covers(&plan) {\n        return;\n    }\n    let path = format!("{root}/{feature}/plan.md");',
        '    let path = format!("{root}/{feature}/plan.md");',
        'check_artifacts::tests::a_linked_body_is_read_by_no_family',
    ),
    (
        'M3 scenario_artifact_paths, which scanned_artifacts and body_artifacts share, lists a scenario linked outside the project',
        'src/primitives/check_artifacts.rs',
        '        .filter(|path| path.as_path() != scenarios_dir || scenarios_dir.is_dir())\n        .filter(|path| !outward.covers(path))\n',
        '        .filter(|path| path.as_path() != scenarios_dir || scenarios_dir.is_dir())\n',
        'check_artifacts::tests::a_linked_body_is_read_by_no_family',
    ),
    (
        'M4 the fixed-name walk scanned_artifacts and body_artifacts share lists a file linked outside the project',
        'src/primitives/check_artifacts.rs',
        '    let mut out: Vec<PathBuf> = names\n        .iter()\n        .map(|name| feature_dir.join(name))\n        .filter(|path| !outward.covers(path) && path.symlink_metadata().is_ok())',
        '    let mut out: Vec<PathBuf> = names\n        .iter()\n        .map(|name| feature_dir.join(name))\n        .filter(|path| path.symlink_metadata().is_ok())',
        'check_artifacts::tests::a_linked_body_is_read_by_no_family',
    ),
    (
        'M6 scenario_slugs lists a scenario linked outside the project',
        'src/primitives/check_artifacts.rs',
        '        .iter()\n        .filter(|name| !outward.covers(&scenarios_dir.join(name)))\n        .filter_map(|name| {',
        '        .iter()\n        .filter_map(|name| {',
        'check_artifacts::tests::a_linked_body_is_read_by_no_family',
    ),
]

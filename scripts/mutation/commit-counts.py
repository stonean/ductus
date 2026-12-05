"""Mutation list for 083's window commit counts and tick attribution:
`compute-review-scope` counts the commits its window walked and those no spec
claimed although they changed a path, reports neither
without a window and keeps both inline in the file form; a commit holding a
task's tick is its spec's to review whatever its subject, while one holding
none, no plan listing its paths and no tag naming a spec, leaves every window
(spec 084); and `write-review`'s Summary states both counts,
or that the scope had no window
(`runtime/src/primitives/compute_review_scope.rs`,
`runtime/src/primitives/commit_attribution.rs`,
`runtime/src/primitives/write_review.rs`); and a commit no spec claims gives
each path exactly one plan lists to that plan's spec, the rest to the spec its
tag names (AC27), else to no spec, counted path by path (AC17), as the commit's own tree holds the specs and
their plans, so a spec `done` since is still given its paths (AC19:
`commit_attribution.rs`, `check_unreviewed_code.rs`).

Run with `python3 scripts/mutation/run.py scripts/mutation/commit-counts.py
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
        'M1 a clean merge counts as unclaimed',
        'src/primitives/commit_attribution.rs',
        '            && self.tagged.is_none()\n            && (!self.undecodable.is_empty()\n                || self\n                    .paths\n                    .iter()\n                    .any(|path| !self.planned.contains_key(path)))',
        '            && self.tagged.is_none()',
        'compute_review_scope::tests::a_clean_merge_is_examined_and_never_unclaimed',
    ),
    (
        'M2 no commit counts as unclaimed',
        'src/primitives/compute_review_scope.rs',
        '.filter(|(_, claims)| claims.is_unclaimed())',
        '.filter(|_| false)',
        'compute_review_scope::tests::the_window_counts_its_commits_and_those_no_spec_claimed',
    ),
    (
        'M3 the walk examines no commit',
        'src/primitives/compute_review_scope.rs',
        'examined: commits.len(),',
        'examined: 0,',
        'compute_review_scope::tests::a_window_whose_commits_are_all_claimed_reports_zero_unclaimed',
    ),
    (
        'M4 the walk keeps no counts',
        'src/primitives/compute_review_scope.rs',
        'window.commits = Some(WindowCommits::of(&commits));',
        'window.commits = None;',
        'compute_review_scope::tests::a_window_whose_commits_are_all_claimed_reports_zero_unclaimed',
    ),
    (
        'M5 the result drops commits-examined',
        'src/primitives/compute_review_scope.rs',
        'commits_examined: scope.commits.map(|commits| commits.examined),',
        'commits_examined: None,',
        'compute_review_scope::tests::the_window_counts_its_commits_and_those_no_spec_claimed',
    ),
    (
        'M6 the result reports examined commits as unclaimed',
        'src/primitives/compute_review_scope.rs',
        'commits_unclaimed: scope.commits.map(|commits| commits.unclaimed),',
        'commits_unclaimed: scope.commits.map(|commits| commits.examined),',
        'compute_review_scope::tests::the_window_counts_its_commits_and_those_no_spec_claimed',
    ),
    (
        'M7 a spec with no window reports zero counts',
        'src/primitives/compute_review_scope.rs',
        '    if diff_base.is_empty() {\n        return Ok(Default::default());\n    }\n    let specs_root = &layout.specs_root;',
        '    if diff_base.is_empty() {\n        let window = WindowClaims {\n            commits: Some(WindowCommits::default()),\n            ..WindowClaims::default()\n        };\n        return Ok((window, BTreeSet::new(), BTreeSet::new()));\n    }\n    let specs_root = &layout.specs_root;',
        'compute_review_scope::tests::a_spec_with_no_window_reports_neither_commit_count',
    ),
    (
        'M9 touching a spec directory claims no commit',
        'src/primitives/commit_attribution.rs',
        '.filter_map(|slug| parse_feature_dir(&slug))',
        '.filter_map(|_slug| None::<FeatureForm>)',
        'compute_review_scope::tests::a_ticked_commit_is_its_specs_whatever_its_subject',
    ),
    (
        'M11 a supplied Summary leaves out the commit line',
        'src/primitives/write_review.rs',
        '        let _ = write!(summary, "\\n\\n{}", commits_summary(record.window.commits));\n',
        '',
        'write_review::tests::a_supplied_summary_carries_the_loops_account',
    ),
    (
        'M12 a generated Summary leaves out the commit line',
        'src/primitives/write_review.rs',
        "    summary.push(' ');\n    summary.push_str(&commits_summary(record.window.commits));\n",
        '',
        'write_review::tests::the_summary_counts_the_windows_unclaimed_commits',
    ),
    (
        'M13 write-review drops the window counts',
        'src/primitives/write_review.rs',
        '            commits: result.commits,\n            unreadable: result.unreadable,',
        '            commits: None,\n            unreadable: result.unreadable,',
        'write_review::tests::the_summary_counts_the_windows_unclaimed_commits',
    ),
    (
        'M14 a scope with no window reads as one fully attributed',
        'src/primitives/write_review.rs',
        'None => "The scope had no window, so no commit was examined.".to_string(),',
        'None => "0 of 0 commits in the window left a path to no spec.".to_string(),',
        'write_review::tests::the_summary_counts_the_windows_unclaimed_commits',
    ),
    (
        'M15 the Summary swaps the two counts',
        'src/primitives/write_review.rs',
        'commits.unclaimed, commits.examined',
        'commits.examined, commits.unclaimed',
        'write_review::tests::the_summary_counts_the_windows_unclaimed_commits',
    ),
    (
        'M16 the file form drops the commit counts',
        'src/primitives/compute_review_scope.rs',
        '        result.form = ListsForm::File;\n',
        '        result.form = ListsForm::File;\n        result.commits_examined = None;\n        result.commits_unclaimed = None;\n',
        '--test mcp a_scope_past_the_read_size_reaches_the_host_through_its_list_file_via_mcp',
    ),
    (
        'M17 no plan gives a path of a commit no spec claims',
        'src/primitives/commit_attribution.rs',
        '        let planned = if claimed {',
        '        let planned = if true {',
        'compute_review_scope::tests::a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects',
    ),
    (
        "M18 a path several plans list is the first one's",
        'src/primitives/commit_attribution.rs',
        '            if let [form] = naming.as_slice() {',
        '            if let [form, ..] = naming.as_slice() {',
        'compute_review_scope::tests::a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects',
    ),
    (
        'M19 a commit every path of which a plan gives counts as unclaimed',
        'src/primitives/commit_attribution.rs',
        '                .any(|path| !self.planned.contains_key(path))',
        '                .any(|_| true)',
        'compute_review_scope::tests::a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects',
    ),
    (
        "M20 the project's share keeps a path a plan gives",
        'src/primitives/commit_attribution.rs',
        '        .partition(|path| !planned.contains_key(path))',
        '        .partition(|_: &String| true)',
        'check_unreviewed_code::tests::a_path_an_open_specs_plan_alone_lists_is_not_unclaimed',
    ),
    (
        "M21 a spec's share takes no path its plan gives",
        'src/primitives/commit_attribution.rs',
        '                .partition(|path| claims.gives_path(form, path, specs_root));',
        '                .partition(|_: &String| false);',
        'compute_review_scope::tests::a_path_one_plan_lists_is_its_specs_and_the_rest_the_projects',
    ),
    (
        'M22 a plan gives a spec no path of a commit no spec claims',
        'src/primitives/commit_attribution.rs',
        '            || self.tagged.as_ref() == Some(form)\n            || self.planned.values().any(|planned| planned == form)',
        '            || self.tagged.as_ref() == Some(form)',
        'primitives::spec_ownership::tests::a_file_the_specs_plan_alone_names_is_its_when_no_spec_claims_the_commit',
    ),
    (
        'M23 a walk skips the diff of a commit naming no spec on disk',
        'src/primitives/commit_attribution.rs',
        '        if may_claim.contains(form)\n            || !may_claim\n                .iter()\n                .any(|claimant| self.directory_of(claimant).is_some())\n        {',
        '        if may_claim.contains(form) {',
        'primitives::spec_ownership::tests::a_file_the_specs_plan_alone_names_is_its_when_no_spec_claims_the_commit',
    ),
    (
        'M25 a merge gives no path by a plan',
        'src/primitives/commit_attribution.rs',
        '            return Ok(CommitClaims {\n                paths,\n                planned,\n',
        '            return Ok(CommitClaims {\n                paths,\n                planned: BTreeMap::new(),\n',
        'commit_attribution::tests::a_merges_own_path_one_plan_lists_is_that_specs',
    ),
    (
        'M26 a merge touching a spec directory gives a path by a plan',
        'src/primitives/commit_attribution.rs',
        '        let planned = if claimed {',
        '        let planned = if claimed && commit.parent_count() < 2 {',
        'commit_attribution::tests::a_merge_touching_a_spec_directory_gives_no_path_by_a_plan',
    ),
    (
        'M27 the report of code no spec claims says nothing of how a commit is claimed',
        'src/main.rs',
        '        lines.push(format!("{name}: {HOW_A_COMMIT_IS_CLAIMED}"));\n',
        '',
        '--bin ductus the_unreviewed_code_report_names_each_subject_and_path',
    ),
    (
        "M28 a done spec's plan gives a path of a commit no spec claims",
        'src/primitives/commit_attribution.rs',
        '        if status.is_none_or(|status| status == "done") {',
        '        if status.is_none() {',
        'commit_attribution::tests::a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec',
    ),
    (
        'M29 a spec whose status cannot be read gives a path by its plan',
        'src/primitives/commit_attribution.rs',
        '        if status.is_none_or(|status| status == "done") {',
        '        if status.is_some_and(|status| status == "done") {',
        'commit_attribution::tests::a_commit_no_spec_claims_gives_a_path_one_plan_lists_to_its_spec',
    ),
    (
        'M30 may_give passes only a commit naming the spec',
        'src/primitives/commit_attribution.rs',
        '        if may_claim.contains(form)\n            || !may_claim\n                .iter()\n                .any(|claimant| self.directory_of(claimant).is_some())\n        {',
        '        if may_claim.contains(form) {',
        'commit_attribution::tests::may_give_reads_a_commit_naming_no_spec_on_disk',
    ),
    (
        "M31 a commit is attributed by the plans HEAD holds, not its own tree's",
        'src/primitives/commit_attribution.rs',
        'let Some(listing) = spec_root_listing(repository, &commit.tree()?, &root) else {',
        'let Some(listing) = spec_root_listing(repository, &repository.head()?.peel_to_commit()?.tree()?, &root) else {',
        'check_unreviewed_code::tests::a_later_plan_edit_moves_no_path_of_an_earlier_commit',
    ),
    (
        'M32 the done spec walk takes no path a plan gave a spec done since',
        'src/primitives/check_unreviewed_code.rs',
        '            if !claims.gives_to(&spec.form) {',
        '            if !claims.is_claimed_by(&spec.form) {',
        'check_unreviewed_code::tests::a_path_a_plan_gave_a_spec_done_since_is_reported_under_it',
    ),
    (
        'M33 the done spec walk skips the diff of a commit naming no spec on disk',
        'src/primitives/check_unreviewed_code.rs',
        '                && !self.attributor.may_give(\n                    &commit,\n                    &memo.may_claim(self.attributor, &commit)?,\n                    &spec.form,\n                )?\n',
        '                && !memo\n                    .may_claim(self.attributor, &commit)?\n                    .contains(&spec.form)\n',
        'check_unreviewed_code::tests::a_path_a_plan_gave_a_spec_done_since_is_reported_under_it',
    ),
    (
        'M34 a spec two directories carry counts twice among the plans naming a path',
        'src/primitives/commit_attribution.rs',
        '                if plan.names(path) && !naming.contains(&form) {',
        '                if plan.names(path) {',
        'commit_attribution::tests::a_spec_two_directories_carry_is_given_a_path_both_its_plans_list',
    ),
    (
        'M35 a plan or spec.md that is no UTF-8 text halts attribution',
        'src/primitives/mod.rs',
        '    Ok(std::str::from_utf8(blob.content()).ok().map(str::to_string))',
        '    Ok(Some(String::from_utf8(blob.content().to_vec()).map_err(|_| git2::Error::from_str("not UTF-8"))?))',
        'commit_attribution::tests::a_plan_or_spec_that_is_no_text_names_no_path_and_halts_nothing',
    ),
]

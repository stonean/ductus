"""Mutation list for spec 081: the project's artifacts owe no review
(`is_project_artifact` in `runtime/src/primitives/mod.rs`, read by
`compute_review_scope.rs`'s owed rule), and a commit whose subject names a spec
has its code reviewed by the specs it names (`CommitClaims::named` in
`commit_attribution.rs`, `attribute_window` in `compute_review_scope.rs`),
while a commit naming no spec that touches spec directories keeps 079's
attribution.

Each mutation removes the behavior one new or rewritten unit test names, and
its filter selects that test. The owed-rule and attribution mutations 079's
list already holds are in `scripts/mutation/scope-attribution.py`.

Run with `python3 scripts/mutation/run.py
scripts/mutation/reviews-follow-what-changed.py [ID ...]`; see run.py for the
format. This file is data, read with ast.literal_eval: keep every value a
literal. An id is never reused: a mutation that no longer applies is removed,
and the next one takes the next free number. When the code a mutation anchors
on changes, update the anchor in the same change; `run.py --check` names
every anchor that no longer matches exactly once.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    # -- the artifact set -------------------------------------------------
    (
        'M1 the spec root is code',
        'src/primitives/mod.rs',
        '    under(specs_root) || under(DUCTUS_DIR) || matches!(path, "AGENTS.md" | "CLAUDE.md")',
        '    under(DUCTUS_DIR) || matches!(path, "AGENTS.md" | "CLAUDE.md")',
        'project_artifact_tests compute_review_scope::tests::a_reopening_that_changed_code_owes_a_review_and_a_contract_edit_does_not compute_review_scope::tests::a_path_under_the_spec_root_that_is_in_no_spec_owes_no_review compute_review_scope::tests::a_path_in_another_specs_directory_owes_no_review',
    ),
    (
        'M2 .ductus/ is code',
        'src/primitives/mod.rs',
        '    under(specs_root) || under(DUCTUS_DIR) || matches!(path, "AGENTS.md" | "CLAUDE.md")',
        '    under(specs_root) || matches!(path, "AGENTS.md" | "CLAUDE.md")',
        'project_artifact_tests compute_review_scope::tests::an_artifact_outside_the_spec_root_owes_no_review_and_code_does',
    ),
    (
        'M3 the agent files are code',
        'src/primitives/mod.rs',
        '    under(specs_root) || under(DUCTUS_DIR) || matches!(path, "AGENTS.md" | "CLAUDE.md")',
        '    under(specs_root) || under(DUCTUS_DIR)',
        'project_artifact_tests compute_review_scope::tests::an_artifact_outside_the_spec_root_owes_no_review_and_code_does compute_review_scope::tests::a_subdirectory_project_reads_its_artifacts_from_the_project_root',
    ),
    (
        'M4 the spec root is always specs',
        'src/primitives/mod.rs',
        '    under(specs_root) || under(DUCTUS_DIR)',
        '    under("specs") || under(DUCTUS_DIR)',
        'project_artifact_tests compute_review_scope::tests::a_configured_spec_root_is_the_artifact_root',
    ),
    (
        'M5 a root matches without its separator',
        'src/primitives/mod.rs',
        '            .is_some_and(|rest| rest.starts_with(\'/\'))',
        '            .is_some()',
        'project_artifact_tests',
    ),
    (
        'M6 an artifact at any depth matches the agent files',
        'src/primitives/mod.rs',
        'matches!(path, "AGENTS.md" | "CLAUDE.md")',
        '(path.ends_with("AGENTS.md") || path.ends_with("CLAUDE.md"))',
        'project_artifact_tests compute_review_scope::tests::an_artifact_outside_the_spec_root_owes_no_review_and_code_does',
    ),
    # -- the owed rule ----------------------------------------------------
    (
        'M7 a scenario edit owes a review',
        'src/primitives/compute_review_scope.rs',
        '.filter(|path| !is_project_artifact(path, specs_root))',
        '.filter(|path| !is_project_artifact(path, specs_root) || path.contains("/scenarios/"))',
        'compute_review_scope::tests::a_reopening_that_changed_code_owes_a_review_and_a_contract_edit_does_not',
    ),
    (
        'M8 a stale digest holds the record again',
        'src/primitives/compute_review_scope.rs',
        'let review_owed = owes_a_review(run, &owed_by, &criteria_owing);',
        'let review_owed = run.is_none_or(|record| holds_done_until_reviewed(record) || matches!(review_freshness(repo, &rel_dir, Some(record)), RecordFreshness::Stale { .. })) || !owed_by.is_empty() || !criteria_owing.is_empty();',
        'compute_review_scope::tests::a_stale_digest_puts_its_contract_in_scope_and_owes_no_review compute_review_scope::tests::a_stale_digest_whose_contract_is_gone_owes_no_review compute_review_scope::tests::a_contract_changed_before_the_window_joins_the_scope',
    ),
    # -- attribution of a named commit --------------------------------------
    (
        'M9 the subject names no spec',
        'src/primitives/commit_attribution.rs',
        '            named,\n            paths,',
        '            named: Vec::new(),\n            paths,',
        'commit_attribution::tests',
    ),
    (
        'M10 a named commit is attributed as one naming none',
        'src/primitives/commit_attribution.rs',
        'let by_subject = if claims.named.is_empty() {',
        'let by_subject = if true {',
        'compute_review_scope::tests::a_named_commits_code_goes_to_every_named_spec_whatever_the_plans_list compute_review_scope::tests::a_spec_claiming_a_named_commit_only_by_its_directory_reviews_only_that_directory',
    ),
    (
        'M11 a spec claiming a named commit by its directory takes its code',
        'src/primitives/commit_attribution.rs',
        '                named_here && !anothers\n',
        '                !anothers\n',
        'compute_review_scope::tests::a_spec_claiming_a_named_commit_only_by_its_directory_reviews_only_that_directory',
    ),
    (
        "M12 a named spec takes another claimant's directory",
        'src/primitives/commit_attribution.rs',
        '                named_here && !anothers\n',
        '                named_here\n',
        'compute_review_scope::tests::a_subject_naming_none_leaves_each_claimants_directory_to_it compute_review_scope::tests::a_path_in_another_specs_directory_owes_no_review',
    ),
    (
        'M13 only the first named spec takes the code',
        'src/primitives/commit_attribution.rs',
        'let named_here = claims.named.contains(self.form);',
        'let named_here = claims.named.first() == Some(self.form);',
        'compute_review_scope::tests::a_named_commits_code_goes_to_every_spec_it_names compute_review_scope::tests::a_named_commits_code_goes_to_every_named_spec_whatever_the_plans_list',
    ),
    # -- the gate reads the owed rule ------------------------------------------
    (
        'M15 a contract edit owes a review at the gate',
        'src/primitives/compute_review_scope.rs',
        '.filter(|path| !is_project_artifact(path, specs_root))',
        '.filter(|path| !is_project_artifact(path, specs_root) || path.contains("/scenarios/"))',
        'check_review_gate::tests::a_contract_change_since_the_review_holds_done_only_on_the_analysis',
    ),
    (
        'M16 a code change owes no review at the gate',
        'src/primitives/compute_review_scope.rs',
        '.filter(|path| !is_project_artifact(path, specs_root))',
        '.filter(|_| false)',
        'check_review_gate::tests::a_contract_change_since_the_review_holds_done_only_on_the_analysis',
    ),
    # -- AC15: the agents' layouts ----------------------------------------
    (
        "M17 an agent's layout differs from the registry's",
        'src/host.rs',
        '    &[(".claude", Layout::ClaudeStyle), (".pi", Layout::Pi)];',
        '    &[(".claude", Layout::ClaudeStyle), (".pi", Layout::ClaudeStyle)];',
        'host::tests::agent_config_dirs_match_the_registry',
    ),
    # -- AC15: the compiled set of installer-written paths ----------------
    (
        'M18 an update destination left out of the set',
        'src/primitives/installed_paths.rs',
        '    ".githooks/ductus-pre-commit",\n    ".githooks/ductus-pre-push",\n    ".markdownlint-cli2.jsonc",\n];',
        '    ".githooks/ductus-pre-commit",\n    ".markdownlint-cli2.jsonc",\n];',
        'installed_paths::tests::the_set_is_the_manifests_update_destinations',
    ),
    (
        'M19 a set entry no update destination names',
        'src/primitives/installed_paths.rs',
        '    ".githooks/ductus-pre-commit",\n    ".githooks/ductus-pre-push",\n    ".markdownlint-cli2.jsonc",\n];',
        '    ".githooks/ductus-pre-commit",\n    ".githooks/ductus-pre-push",\n    ".markdownlint-cli2.jsonc",\n    ".githooks/ductus-extra",\n];',
        'installed_paths::tests::the_set_is_the_manifests_update_destinations',
    ),
    (
        "M20 Pi's prompt namespace left out of the set",
        'src/primitives/installed_paths.rs',
        '    "{config_dir}/prompts/{project}-*.md",\n',
        '',
        'installed_paths::tests::the_set_is_the_manifests_update_destinations installed_paths::tests::a_pi_prompt_is_installer_written_only_in_the_projects_namespace',
    ),
    (
        "M21 a Pi agent takes the claude-style layout's entries",
        'src/primitives/installed_paths.rs',
        '        Layout::Pi => PI,',
        '        Layout::Pi => CLAUDE_STYLE,',
        'installed_paths::tests::a_pi_prompt_is_installer_written_only_in_the_projects_namespace',
    ),
    (
        'M22 a pinned path is installer-written',
        'src/primitives/installed_paths.rs',
        '    !pinned_match(pinned, path) && installed(path, project)',
        '    installed(path, project)',
        'installed_paths::tests::a_pinned_hook_stays_code code_rule::tests::a_pinned_path_an_entry_names_is_left_out_by_the_entry',
    ),
    (
        "M23 a prompt pattern's wildcard crosses a segment",
        'src/primitives/installed_paths.rs',
        "            && !path[head.len()..path.len() - tail.len()].contains('/');",
        '            ;',
        'installed_paths::tests::a_pi_prompt_is_installer_written_only_in_the_projects_namespace',
    ),
    (
        'M24 a command directory names itself',
        'src/primitives/installed_paths.rs',
        "            .is_some_and(|rest| rest.len() > 1 && rest.starts_with('/')),",
        "            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/')),",
        'installed_paths::tests::a_path_under_a_command_directory_is_installer_written_whatever_its_name',
    ),
    # -- AC16: the `[[review.exempt-paths]]` entries ----------------------
    (
        'M25 an exempt entry whose pattern does not compile is read as text',
        'src/primitives/compute_review_scope.rs',
        '    Regex::new(&pattern).map(Some)',
        '    Ok(Regex::new(&pattern).ok())',
        'code_rule::tests::each_malformed_entry_halts_naming_the_entry_the_field_and_the_file',
    ),
    (
        "M26 an exempt entry's reason has no minimum",
        'src/primitives/discover_rule_files.rs',
        '    if length < MIN_REASON_LEN {',
        '    if length < 1 {',
        'code_rule::tests::each_malformed_entry_halts_naming_the_entry_the_field_and_the_file',
    ),
    (
        "M27 an exempt entry's paths are read from `file`",
        'src/primitives/code_rule.rs',
        'const PATH: &str = "path";',
        'const PATH: &str = "file";',
        'code_rule::tests::a_literal_path_a_directory_and_a_glob_are_accepted',
    ),
    (
        'M28 a literal exempt entry names the paths it prefixes',
        'src/primitives/code_rule.rs',
        '            None => self.path == path,',
        '            None => path.starts_with(&self.path),',
        'code_rule::tests::a_literal_path_a_directory_and_a_glob_are_accepted',
    ),
    # -- one rule per tree: `CodeRule` ------------------------------------
    (
        'M29 an artifact is asked after the entries',
        'src/primitives/code_rule.rs',
        '        if is_project_artifact(path, specs_root) {',
        '        if false {',
        'code_rule::tests::a_path_is_classified_artifact_then_installed_then_exempt_then_code',
    ),
    (
        'M30 a path two entries name joins the last',
        'src/primitives/code_rule.rs',
        '        match self.exempt.iter().position(|entry| entry.names(path)) {',
        '        match self.exempt.iter().rposition(|entry| entry.names(path)) {',
        'code_rule::tests::a_path_two_entries_name_is_counted_by_the_first_in_file_order',
    ),
    (
        "M31 a walked commit's malformed configuration still exempts installer paths",
        'src/primitives/code_rule.rs',
        '        Self::strict(text, file, repo).unwrap_or_else(|_| Self::exempting_nothing())',
        '        Self::strict(text, file, repo).unwrap_or_else(|_| Self::strict(None, file, repo).unwrap())',
        'code_rule::tests::a_malformed_configuration_halts_strictly_and_exempts_nothing_leniently',
    ),
    (
        'M32 the end commit\'s malformed configuration exempts nothing instead of halting',
        'src/primitives/code_rule.rs',
        '        Self::strict(Some(text), Path::new(name), repo)',
        '        Ok(Self::lenient(Some(text), Path::new(name), repo))',
        'code_rule::tests::a_walked_commits_malformed_configuration_exempts_nothing_and_its_end_halts',
    ),
    (
        "M33 a commit's configuration is read at the repository root",
        'src/primitives/code_rule.rs',
        '        match tree.get_path(Path::new(&project.to_git(name))) {',
        '        match tree.get_path(Path::new(name)) {',
        'code_rule::tests::a_subdirectory_projects_commit_is_read_through_its_own_tree',
    ),
    (
        'M34 each commit reads its configuration again',
        'src/primitives/code_rule.rs',
        '        if let Some(rule) = self.rules.borrow().get(&key) {',
        '        if let Some(rule) = self.rules.borrow().get(&key).filter(|_| false) {',
        'code_rule::tests::a_subdirectory_projects_commit_is_read_through_its_own_tree',
    ),
    (
        'M35 a tree with no `[host] project` takes `ductus`',
        'src/primitives/code_rule.rs',
        '            .unwrap_or_else(|| host::default_project(repo));',
        '            .unwrap_or_else(|| "ductus".to_owned());',
        'code_rule::tests::a_subdirectory_projects_commit_is_read_through_its_own_tree code_rule::tests::a_tree_with_no_configuration_applies_ac15_with_no_pins',
    ),
    # -- `check-unreviewed-code` classifies by each commit's rule ---------
    (
        "M36 code no spec claims is judged by the end commit's rule",
        'src/primitives/check_unreviewed_code.rs',
        '        let rule = rules.of(&repository.find_commit(oid)?.tree()?)?;',
        '        let rule = rules.of(&at.tree()?)?;',
        'check_unreviewed_code::tests::an_entry_leaves_out_what_it_names_and_reaches_no_commit_before_its_own check_unreviewed_code::tests::a_pin_added_after_a_commit_leaves_that_commits_path_no_code',
    ),
    (
        "M37 a done spec's share is judged by the end commit's rule",
        'src/primitives/check_unreviewed_code.rs',
        '            let rule = self.ends.rules.of(&commit.tree()?)?;',
        '            let rule = self.ends.rules.of(self.tree)?;',
        'check_unreviewed_code::tests::a_done_specs_share_is_judged_by_each_commits_own_rule',
    ),
    (
        "M38 a malformed configuration at `at` exempts nothing instead of halting",
        'src/primitives/check_unreviewed_code.rs',
        '    let end = CodeRule::at_tree(&project, repo, &at.tree()?)?;',
        '    let end = (*CommitRules::new(&project, repo).of(&at.tree()?)?).clone();',
        'check_unreviewed_code::tests::a_malformed_entry_at_the_end_halts_and_an_earlier_one_exempts_nothing',
    ),
    (
        "M39 a `since` walk halts on an earlier commit's malformed configuration",
        'src/primitives/check_unreviewed_code.rs',
        '                    let end = rules.of(&commit.tree()?)?;',
        '                    let end = std::rc::Rc::new(CodeRule::at_tree(&project, repo, &commit.tree()?)?);',
        'check_unreviewed_code::tests::a_malformed_entry_at_the_end_halts_and_an_earlier_one_exempts_nothing',
    ),
    (
        'M40 a reported path is also counted as left out',
        'src/primitives/check_unreviewed_code.rs',
        '        left_out.forget(|path| reported.contains(path));',
        '        left_out.forget(|_| false);',
        'check_unreviewed_code::tests::an_entry_leaves_out_what_it_names_and_reaches_no_commit_before_its_own',
    ),
    (
        'M41 the CLI report names no entry that left a path out',
        'src/main.rs',
        '    lines.extend(checked.left_out.exempt_counts().into_iter().map(|entry| {',
        '    lines.extend(checked.left_out.exempt_counts().into_iter().take(0).map(|entry| {',
        '--bin ductus the_unreviewed_code_report_names_each_entry_that_left_a_path_out',
    ),
    # -- `compute-review-scope` classifies by each commit's rule ----------
    (
        "M42 a spec's window is judged by HEAD's rule",
        'src/primitives/compute_review_scope.rs',
        '            let rule = rules.of(&commit.tree()?)?;',
        '            let rule = rules.of(&repository.head()?.peel_to_commit()?.tree()?)?;',
        'compute_review_scope::tests::a_pin_or_an_entry_added_after_a_commit_reaches_none_of_its_paths',
    ),
    (
        'M43 a path a later commit kept as code leaves the scope',
        'src/primitives/compute_review_scope.rs',
        '    for path in changed.iter().filter(|path| !window.kept.contains(*path)) {',
        '    for path in changed.iter() {',
        'compute_review_scope::tests::a_path_one_commit_exempts_and_a_later_commits_tree_does_not_is_still_owed',
    ),
    (
        "M44 an uncommitted path ignores the working tree's rule",
        'src/primitives/compute_review_scope.rs',
        '            match working.classify(path, specs_root) {',
        '            match PathClass::Code {',
        'compute_review_scope::tests::an_uncommitted_change_is_judged_by_the_working_trees_rule',
    ),
    (
        "M45 a first review's plan entries re-add what the rule leaves out",
        'src/primitives/compute_review_scope.rs',
        '        if !left_out.leaves_out(working, path, specs_root) {',
        '        if true {',
        'compute_review_scope::tests::a_first_reviews_held_files_re_add_no_installer_written_or_exempt_path',
    ),
    (
        "M46 a first review's held files re-add what their commits' rules left out",
        'src/primitives/compute_review_scope.rs',
        '        hold_in_scope(owned.kept().iter(), repo, scope, excluded);',
        '        hold_in_scope(owned.changed().iter(), repo, scope, excluded);',
        'compute_review_scope::tests::a_first_reviews_held_files_re_add_no_installer_written_or_exempt_path compute_review_scope::tests::a_first_reviews_files_are_judged_by_the_trees_of_the_commits_that_changed_them',
    ),
    (
        'M47 a deletion the rule leaves out owes a review',
        'src/primitives/compute_review_scope.rs',
        '    let not_its_own = elsewhere.union(&leaving).cloned().collect();',
        '    let not_its_own = elsewhere.clone();',
        'compute_review_scope::tests::a_deleted_installer_path_owes_no_review',
    ),
    (
        'M48 a path held in scope is still counted as left out',
        'src/primitives/compute_review_scope.rs',
        '    left_out.forget(|path| scope.contains(path));',
        '    left_out.forget(|_| false);',
        'compute_review_scope::tests::an_open_finding_on_an_exempt_path_is_held_in_scope',
    ),
    (
        "M49 the working tree's malformed configuration exempts nothing instead of halting",
        'src/primitives/compute_review_scope.rs',
        '    let working = CodeRule::working_tree(repo)?;',
        '    let working = CodeRule::working_tree(repo).unwrap_or_else(|_| CodeRule::lenient(None, Path::new(""), repo));',
        'compute_review_scope::tests::a_malformed_entry_in_the_working_tree_halts',
    ),
    # -- tests no mutant above named ----------------------------------------
    (
        'M50 the registry leaves out the `exempt-paths` table',
        'src/schema/config_keys.rs',
        '            ("exempt-paths", &["path", "reason"]),\n',
        '',
        'code_rule::tests::the_registry_recognizes_every_key_this_reader_reads',
    ),
    (
        'M51 a configured spec root is ignored in favour of specs',
        'src/primitives/code_rule.rs',
        '        if is_project_artifact(path, specs_root) {\n            return PathClass::Artifact;',
        '        if is_project_artifact(path, "specs") {\n            return PathClass::Artifact;',
        'code_rule::tests::a_configured_spec_roots_commit_is_read_through_its_own_tree',
    ),
    (
        'M52 a `{project}` holding a wildcard is matched as a pattern',
        'src/primitives/installed_paths.rs',
        "    if let Some((head, tail)) = entry.split_once('*') {\n        let (head, tail) = (resolve(head), resolve(tail));",
        "    if let Some((head, tail)) = resolve(entry).split_once('*') {\n        let (head, tail) = (head.to_owned(), tail.to_owned());",
        'installed_paths::tests::a_project_holding_a_wildcard_is_matched_as_its_text',
    ),
    (
        'M53 the parity check never reports an update destination no entry covers',
        'src/primitives/installed_paths.rs',
        '            if !covered {',
        '            if false && !covered {',
        'installed_paths::tests::an_update_row_the_set_lacks_is_a_disagreement',
    ),
    # -- a first review's files and a fold's paths, by their commits' rules --
    (
        "M54 a first review's files are judged by HEAD's rule",
        'src/primitives/spec_ownership.rs',
        '                let rule = commit.tree().ok().and_then(|tree| rules.of(&tree).ok());',
        '                let rule = rules.of(&repository.head()?.peel_to_commit()?.tree()?).ok();',
        'compute_review_scope::tests::a_first_reviews_files_are_judged_by_the_trees_of_the_commits_that_changed_them',
    ),
    (
        "M55 a fold's brought paths are judged by the tip's rule",
        'src/primitives/compute_review_scope.rs',
        '            let bringing = rules.of(&commit.tree()?)?;',
        '            let bringing = rules.of(&repository.find_commit(tip)?.tree()?)?;',
        'compute_review_scope::tests::a_folds_brought_paths_are_judged_by_the_commits_that_brought_them check_unreviewed_code::tests::a_folds_brought_paths_are_judged_by_the_commits_that_brought_them',
    ),
    # -- each path left out is counted once, across trees --------------------
    (
        'M56 a path is noted again under a second tree\'s entry',
        'src/primitives/code_rule.rs',
        '            PathClass::Exempt(index) => {\n                if !self.holds(path) {',
        '            PathClass::Exempt(index) => {\n                if true {',
        'code_rule::tests::a_path_two_trees_leave_out_differently_is_counted_once',
    ),
    (
        'M57 a path an entry holds is noted again as installer-written',
        'src/primitives/code_rule.rs',
        '            PathClass::Installed => {\n                if !self.holds(path) {',
        '            PathClass::Installed => {\n                if true {',
        'code_rule::tests::a_path_two_trees_leave_out_differently_is_counted_once',
    ),
    (
        "M58 a join notes again under another entry a path these hold",
        'src/primitives/code_rule.rs',
        '            let fresh: Vec<String> = paths.into_iter().filter(|path| !self.holds(path)).collect();',
        '            let fresh: Vec<String> = paths.into_iter().collect();',
        'code_rule::tests::a_path_two_trees_leave_out_differently_is_counted_once',
    ),
    (
        'M59 a join notes again as installer-written a path an entry holds',
        'src/primitives/code_rule.rs',
        '        for path in other.installed {\n            if !self.holds(&path) {',
        '        for path in other.installed {\n            if true {',
        'code_rule::tests::a_path_two_trees_leave_out_differently_is_counted_once',
    ),
    (
        'M62 neither noting nor a join keeps a path to one entry',
        'src/primitives/code_rule.rs',
        [
            '            PathClass::Exempt(index) => {\n                if !self.holds(path) {',
            '            let fresh: Vec<String> = paths.into_iter().filter(|path| !self.holds(path)).collect();',
        ],
        [
            '            PathClass::Exempt(index) => {\n                if true {',
            '            let fresh: Vec<String> = paths.into_iter().collect();',
        ],
        'compute_review_scope::tests::a_path_two_trees_exempt_under_different_entries_is_counted_once check_unreviewed_code::tests::a_path_two_trees_exempt_under_different_entries_is_counted_once',
    ),
    # -- a count names the ending configuration's class or entry ------------
    (
        "M63 compute-review-scope counts a path under the first entry met",
        'src/primitives/compute_review_scope.rs',
        '    left_out.prefer(&working, &layout.specs_root);\n',
        '',
        'compute_review_scope::tests::a_path_trees_leave_out_differently_is_counted_under_the_ending_configurations_entry',
    ),
    (
        "M64 check-unreviewed-code counts a path under the first entry met",
        'src/primitives/check_unreviewed_code.rs',
        '    checked.left_out.prefer(ends.end, specs_root);\n',
        '',
        'check_unreviewed_code::tests::a_path_trees_leave_out_differently_is_counted_under_the_ending_configurations_entry',
    ),
    (
        "M65 prefer leaves a path the ending rule exempts where it was first met",
        'src/primitives/code_rule.rs',
        '                PathClass::Exempt(index) => {\n                    self.unnote(&path);\n                    self.entry(&end.exempt[index].path).insert(path);\n                }',
        '                PathClass::Exempt(index) => {\n                    let _ = index;\n                }',
        'code_rule::tests::prefer_moves_a_path_to_the_ending_rules_class_or_entry',
    ),
    (
        "M66 prefer leaves a path the ending rule holds installer-written where it was first met",
        'src/primitives/code_rule.rs',
        '                PathClass::Installed => {\n                    self.unnote(&path);\n                    self.installed.insert(path);\n                }',
        '                PathClass::Installed => {}',
        'code_rule::tests::prefer_moves_a_path_to_the_ending_rules_class_or_entry',
    ),
    # -- an unknown key in the sections a rule reads is named (CFG-ENV-012) ---
    (
        "M60 the working tree's rule names no unknown key",
        'src/primitives/code_rule.rs',
        '            config_keys::warn_unknown_keys(&file, text, RULE_SECTIONS);',
        '            let _ = (&file, text);',
        '--test config_unknown_keys the_code_rule_names_the_unknown_keys_of_the_sections_it_reads',
    ),
    (
        "M61 the rule of the commit a check runs at names no unknown key",
        'src/primitives/code_rule.rs',
        '        config_keys::warn_unknown_keys(&repo.join(name), text, RULE_SECTIONS);',
        '',
        '--test config_unknown_keys the_code_rule_names_the_unknown_keys_of_the_sections_it_reads',
    ),
]

"""Mutation list for spec 083 task 27 (AC31): commit attribution reads a name
that is not UTF-8 on its bytes and never decodes it, and each primitive whose
result attribution decides names what it cannot read. Each mutation removes
one of those.

Run it on Linux: the killing tests of M16 to M23, M31, M32, M34 to M40,
M42, M43, M47, M48 and M50 diff the working tree, so their names must be on
disk, and are compiled only where the filesystem accepts a name that is not
UTF-8; APFS refuses one, so on macOS those filters run no test and `run.py`
reports an ERROR, never a verdict. The container recipe is the docstring of
scripts/mutation/undecodable-feature-dirs-022.py. The others read commits
alone, made from index entries with no file behind them
(`git_fixture::track_bytes`, `commit_all_keeping_bytes`), so they run
anywhere: a working-tree diff would read such an entry as a deletion.

Run with `python3 scripts/mutation/run.py scripts/mutation/undecodable-attribution-083.py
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
        "M1 a commit's path that is not UTF-8 is decoded lossily",
        'src/primitives/compute_review_scope.rs',
        '                        undecodable.insert(PathBytes::new(inside));',
        '                        decoded.insert(String::from_utf8_lossy(inside).into_owned());',
        'primitives::commit_attribution::tests::an_undecodable_directory_claims_nothing_for_the_spec_of_its_number',
    ),
    (
        'M2 a directory that is not UTF-8 is no claimant',
        'src/primitives/commit_attribution.rs',
        '            SpecPlace::Unnamed(PathBytes::new(&path.bytes[..length]))',
        '            SpecPlace::Elsewhere',
        'primitives::commit_attribution::tests::an_undecodable_directory_claims_nothing_for_the_spec_of_its_number',
    ),
    (
        'M3 a decoded directory does not claim through an undecodable file',
        'src/primitives/commit_attribution.rs',
        '                SpecPlace::Decoded(form) if !touched.contains(&form) => touched.push(form),',
        '                SpecPlace::Decoded(_) => {}',
        'primitives::commit_attribution::tests::a_decoded_directory_claims_through_an_undecodable_file_inside_it',
    ),
    (
        'M4 a commit an undecodable directory claims reads its boxes and tag',
        'src/primitives/commit_attribution.rs',
        '        if !unnamed.is_empty() {\n            return Ok(CommitClaims {',
        '        if false {\n            return Ok(CommitClaims {',
        'primitives::commit_attribution::tests::a_commit_an_undecodable_directory_shares_leaves_its_other_paths_unreadable',
    ),
    (
        'M5 a claimant beside an undecodable directory takes the paths outside it',
        'src/primitives/commit_attribution.rs',
        '        if !claims.unnamed.is_empty() {',
        '        if false {',
        'primitives::commit_attribution::tests::a_commit_an_undecodable_directory_shares_leaves_its_other_paths_unreadable',
    ),
    (
        'M6 a claimant is owed no undecodable path',
        'src/primitives/commit_attribution.rs',
        '                path.is_under(&self.own_prefix) || by_share\n',
        '                let _ = by_share;\n                false\n',
        'primitives::commit_attribution::tests::a_decoded_directory_claims_through_an_undecodable_file_inside_it',
    ),
    (
        'M7 a tag gives no undecodable path',
        'src/primitives/commit_attribution.rs',
        '        self.tagged.as_ref() == Some(form)\n            && !matches!(',
        '        false\n            && !matches!(',
        'primitives::commit_attribution::tests::an_undecodable_path_goes_where_a_path_no_plan_names_goes',
    ),
    (
        'M8 the project is owed no undecodable path',
        'src/primitives/commit_attribution.rs',
        '        unreadable: claims.undecodable,',
        '        unreadable: Vec::new(),',
        'primitives::commit_attribution::tests::an_undecodable_path_goes_where_a_path_no_plan_names_goes',
    ),
    (
        'M9 an undecodable path leaves its commit claimed',
        'src/primitives/commit_attribution.rs',
        '            && (!self.undecodable.is_empty()',
        '            && (false',
        'primitives::commit_attribution::tests::an_undecodable_path_goes_where_a_path_no_plan_names_goes',
    ),
    (
        'M10 an undecodable path reads no tag',
        'src/primitives/commit_attribution.rs',
        '            && (!undecodable.is_empty() || paths.iter().any(|path| !planned.contains_key(path)));',
        '            && (false || paths.iter().any(|path| !planned.contains_key(path)));',
        'primitives::commit_attribution::tests::an_undecodable_path_goes_where_a_path_no_plan_names_goes',
    ),
    (
        "M11 a tree's attributor names no undecodable directory",
        'src/primitives/commit_attribution.rs',
        '                            unnamed.push((entry.name_bytes().to_vec(), lossy));',
        '                            drop(lossy);',
        'primitives::commit_attribution::tests::a_trees_attributor_names_each_undecodable_spec_directory_it_holds',
    ),
    (
        'M12 an undecodable directory the tree holds is examined',
        'src/primitives/check_unreviewed_code.rs',
        '        .extend(unnamed_not_examined(attributor.unnamed_specs()));',
        '        .extend(unnamed_not_examined(&[]));',
        'primitives::check_unreviewed_code::tests::a_window_owing_an_unreadable_path_and_an_undecodable_directory_are_not_examined',
    ),
    (
        "M13 a done spec's unreadable path leaves it examined",
        'src/primitives/check_unreviewed_code.rs',
        '                note_unreadable(&mut checked.not_examined, &spec.directory, &unreadable);',
        '                drop(unreadable);',
        'primitives::check_unreviewed_code::tests::a_window_owing_an_unreadable_path_and_an_undecodable_directory_are_not_examined',
    ),
    (
        "M14 the project's unreadable path leaves it examined",
        'src/primitives/check_unreviewed_code.rs',
        '            note_unreadable(&mut checked.not_examined, PROJECT, &scope.unreadable);',
        '',
        'primitives::check_unreviewed_code::tests::a_window_owing_an_unreadable_path_and_an_undecodable_directory_are_not_examined',
    ),
    (
        "M15 the project's window gathers no unreadable path",
        'src/primitives/check_unreviewed_code.rs',
        '        code.unreadable.extend(unreadable);',
        '        drop(unreadable);',
        'primitives::check_unreviewed_code::tests::a_window_owing_an_unreadable_path_and_an_undecodable_directory_are_not_examined',
    ),
    (
        'M16 an unreadable path owes no review',
        'src/primitives/compute_review_scope.rs',
        '    owed_by.extend(unreadable.iter().cloned());',
        '',
        'primitives::compute_review_scope::tests::a_first_review_names_an_owned_undecodable_file_unreadable',
    ),
    (
        'M17 an uncommitted undecodable path is not named',
        'src/primitives/compute_review_scope.rs',
        '    unreadable.extend(window.uncommitted_unreadable.iter().cloned());',
        '',
        'primitives::compute_review_scope::tests::a_path_whose_name_is_not_utf8_is_unreadable_and_owes_one_review',
    ),
    (
        "M18 a fold's unreadable path is not named",
        'src/primitives/compute_review_scope.rs',
        '    unreadable.extend(window.folded_unreadable.iter().cloned());',
        '',
        'primitives::compute_review_scope::tests::a_fold_below_done_brings_an_undecodable_path_as_unreadable',
    ),
    (
        "M19 a first review's owned undecodable file is not named",
        'src/primitives/compute_review_scope.rs',
        '    unreadable.extend(owned.into_iter().flatten().cloned());',
        '    let _ = owned;',
        'primitives::compute_review_scope::tests::a_first_review_names_an_owned_undecodable_file_unreadable',
    ),
    (
        'M20 a path a commit left unreadable stays in scope',
        'src/primitives/compute_review_scope.rs',
        '        } else if committed_elsewhere\n',
        '        } else if false\n',
        'primitives::compute_review_scope::tests::a_path_whose_name_is_not_utf8_is_unreadable_and_owes_one_review',
    ),
    (
        'M21 the window gathers no unreadable path',
        'src/primitives/compute_review_scope.rs',
        '        window.unreadable.extend(unreadable);',
        '        drop(unreadable);',
        'primitives::compute_review_scope::tests::a_path_whose_name_is_not_utf8_is_unreadable_and_owes_one_review',
    ),
    (
        'M22 a fold brings no undecodable path of a staging commit',
        'src/primitives/compute_review_scope.rs',
        '                brought.unreadable.extend(\n                    claims\n',
        '                drop(\n                    claims\n',
        'primitives::compute_review_scope::tests::a_fold_below_done_brings_an_undecodable_path_as_unreadable',
    ),
    (
        'M23 a fold brings no undecodable path a tag gave',
        'src/primitives/compute_review_scope.rs',
        '                    brought.unreadable.extend(\n                        claims\n',
        '                    drop(\n                        claims\n',
        'primitives::compute_review_scope::tests::a_fold_below_done_brings_an_undecodable_path_as_unreadable',
    ),
    (
        'M24 ownership names no owned undecodable file',
        'src/primitives/spec_ownership.rs',
        '                    None => spec.unreadable.extend(unreadable),',
        '                    None => drop(unreadable),',
        'primitives::spec_ownership::tests::an_owned_undecodable_file_is_named_and_a_shared_undecodable_directory_is_not_examined',
    ),
    (
        'M25 a commit shared with an undecodable directory leaves ownership examined',
        'src/primitives/spec_ownership.rs',
        '                    Some(directory) if spec.unknown.is_none() => {',
        '                    Some(directory) if false => {',
        'primitives::spec_ownership::tests::an_owned_undecodable_file_is_named_and_a_shared_undecodable_directory_is_not_examined',
    ),
    (
        'M26 an examined ownership names no unreadable file',
        'src/primitives/spec_ownership.rs',
        '            Self::Examined(owned) => owned.unreadable(),',
        '            Self::Examined(_) => Vec::new(),',
        'primitives::prune_review::tests::an_owned_file_whose_name_is_not_utf8_is_named_unreadable primitives::process_decisions::tests::an_owned_file_whose_name_is_not_utf8_is_named_unreadable primitives::process_waivers::tests::an_owned_file_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M27 process-waivers names no unreadable file',
        'src/primitives/process_waivers.rs',
        '        classified.unreadable = ownership.unreadable();',
        '',
        'primitives::process_waivers::tests::an_owned_file_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M28 process-decisions names no unreadable file',
        'src/primitives/process_decisions.rs',
        '        result.unreadable = ownership.unreadable();',
        '',
        'primitives::process_decisions::tests::an_owned_file_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M29 prune-review names no unreadable file',
        'src/primitives/prune_review.rs',
        '        let unreadable = ownership.map(Ownership::unreadable).unwrap_or_default();',
        '        let unreadable: Vec<String> = Vec::new();',
        'primitives::prune_review::tests::an_owned_file_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M30 a supplied Summary names no unreadable path',
        'src/primitives/write_review.rs',
        '        let _ = write!(summary, "\\n\\n{}", commits_summary(record.window.commits));\n        if let Some(unreadable) = unreadable_summary(&record.window.unreadable) {',
        '        let _ = write!(summary, "\\n\\n{}", commits_summary(record.window.commits));\n        if let Some(unreadable) = unreadable_summary(&[]) {',
        'primitives::check_unreviewed_code::tests::a_window_owing_an_unreadable_path_and_an_undecodable_directory_are_not_examined',
    ),
    (
        'M31 the generated Summary names no unreadable path',
        'src/primitives/write_review.rs',
        '    summary.push_str(&commits_summary(record.window.commits));\n    if let Some(unreadable) = unreadable_summary(&record.window.unreadable) {',
        '    summary.push_str(&commits_summary(record.window.commits));\n    if let Some(unreadable) = unreadable_summary(&[]) {',
        'primitives::compute_review_scope::tests::a_path_whose_name_is_not_utf8_is_unreadable_and_owes_one_review',
    ),
    (
        "M32 a spec's review record names no unreadable path",
        'src/primitives/write_review.rs',
        '        unreadable: result.unreadable,',
        '        unreadable: Vec::new(),',
        'primitives::compute_review_scope::tests::a_path_whose_name_is_not_utf8_is_unreadable_and_owes_one_review',
    ),
    (
        "M33 the project's review record names no unreadable path",
        'src/primitives/write_review.rs',
        '        unreadable: scope.unreadable.into_iter().map(|path| path.name).collect(),',
        '        unreadable: Vec::new(),',
        'primitives::check_unreviewed_code::tests::a_window_owing_an_unreadable_path_and_an_undecodable_directory_are_not_examined',
    ),
    (
        'M34 diff-cross-spec drops an undecodable sibling path',
        'src/primitives/diff_cross_spec.rs',
        '                        if (siblings.undecodable)(&path) {',
        '                        if false {',
        'primitives::diff_cross_spec::tests::a_sibling_path_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        "M35 a directory of this spec's number that is not UTF-8 is its own",
        'src/primitives/diff_cross_spec.rs',
        '            SpecPlace::Decoded(directory) if form == Some(&directory)',
        '            SpecPlace::Unnamed(_)',
        'primitives::diff_cross_spec::tests::a_sibling_path_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M36 a fix round sets no undecodable path apart',
        'src/primitives/fix_rounds.rs',
        '        .partition(|path| others_undecodable.contains(path));',
        '        .partition(|_| false);',
        'primitives::brief_re_read::tests::a_changed_path_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M37 a fix round names no undecodable path',
        'src/primitives/fix_rounds.rs',
        '        unreadable: unreadable.into_iter().map(|path| path.name).collect(),',
        '        unreadable: Vec::new(),',
        'primitives::brief_re_read::tests::a_changed_path_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M38 a round holding only undecodable paths is empty',
        'src/primitives/brief_re_read.rs',
        '    } else if exempt.is_empty() && excluded.is_empty() && unreadable.is_empty() {',
        '    } else if exempt.is_empty() && excluded.is_empty() {',
        'primitives::brief_re_read::tests::a_changed_path_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M39 the brief names no undecodable path',
        'src/primitives/brief_re_read.rs',
        '            unreadable: &round.unreadable,',
        '            unreadable: &[],',
        'primitives::brief_re_read::tests::a_changed_path_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M40 check-prescriptions names no undecodable file',
        'src/primitives/check_prescriptions.rs',
        '            unreadable: round.unreadable,',
        '            unreadable: Vec::new(),',
        'primitives::check_prescriptions::tests::a_changed_file_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M41 a list file never names unreadable paths',
        'src/primitives/bounded_lists.rs',
        '        object.insert("unreadable".to_string(), Value::from(unreadable.to_vec()));',
        '        let _ = (object, unreadable);',
        'primitives::bounded_lists::tests::unreadable_joins_a_list_file_only_when_there_is_one',
    ),
    (
        'M42 compute-review-scope keeps unreadable inline past the read size',
        'src/primitives/compute_review_scope.rs',
        '        result.unreadable = Vec::new();',
        '',
        'primitives::compute_review_scope::tests::a_first_review_names_an_owned_undecodable_file_unreadable',
    ),
    (
        'M43 diff-cross-spec keeps unreadable inline past the read size',
        'src/primitives/diff_cross_spec.rs',
        '        result.unreadable = Vec::new();',
        '',
        'primitives::diff_cross_spec::tests::a_sibling_path_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M44 process-waivers keeps unreadable inline past the read size',
        'src/primitives/process_waivers.rs',
        '        result.unreadable = Vec::new();',
        '',
        'primitives::process_waivers::tests::an_owned_file_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M45 process-decisions keeps unreadable inline past the read size',
        'src/primitives/process_decisions.rs',
        '        result.unreadable = Vec::new();',
        '',
        'primitives::process_decisions::tests::an_owned_file_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M46 prune-review keeps unreadable inline past the read size',
        'src/primitives/prune_review.rs',
        '            summary.unreadable = Vec::new();',
        '',
        'primitives::prune_review::tests::an_owned_file_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M47 brief-re-read keeps unreadable inline past the read size',
        'src/primitives/brief_re_read.rs',
        '        result.unreadable = Vec::new();',
        '',
        'primitives::brief_re_read::tests::a_changed_path_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M48 check-prescriptions keeps unreadable inline past the read size',
        'src/primitives/check_prescriptions.rs',
        '        result.unreadable = Vec::new();',
        '',
        'primitives::check_prescriptions::tests::a_changed_file_whose_name_is_not_utf8_is_named_unreadable',
    ),
    (
        'M50 a first review gathers no owned undecodable file',
        'src/primitives/compute_review_scope.rs',
        '        unreadable.extend(owned.unreadable_paths().iter().cloned());',
        '',
        'primitives::compute_review_scope::tests::a_first_review_names_an_owned_undecodable_file_unreadable',
    ),
    (
        'M51 the Summary names unreadable paths when there are none',
        'src/primitives/write_review.rs',
        '    if unreadable.is_empty() {\n        return None;\n    }\n    let names: Vec<String> = unreadable.iter().map(|path| format!("`{path}`")).collect();',
        '    let names: Vec<String> = unreadable.iter().map(|path| format!("`{path}`")).collect();',
        'primitives::write_review::tests::the_summary_names_each_path_no_review_can_read',
    ),
    (
        'M52 a walk lists no record whose only content is an unreadable file',
        'src/primitives/prune_review.rs',
        '            || summary.unreadable_count > 0\n',
        '',
        'primitives::prune_review::tests::a_walk_lists_a_record_whose_only_content_is_an_unreadable_file',
    ),
    (
        'M53 an undecodable path of a commit a box marks goes to every claimant',
        'src/primitives/commit_attribution.rs',
        '                    marked_here && outside\n',
        '                    outside\n',
        'primitives::commit_attribution::tests::an_undecodable_path_of_a_shared_commit_goes_where_a_decoded_one_goes',
    ),
    (
        'M54 an undecodable path of a tagged commit goes to every claimant',
        'src/primitives/commit_attribution.rs',
        '                    tagged == self.form && outside\n',
        '                    outside\n',
        'primitives::commit_attribution::tests::an_undecodable_path_of_a_shared_commit_goes_where_a_decoded_one_goes',
    ),
    (
        'M55 an undecodable path goes to a claimant done before the commit',
        'src/primitives/commit_attribution.rs',
        '                    !claims.done_before.contains(self.form) && outside\n',
        '                    outside\n',
        'primitives::commit_attribution::tests::an_undecodable_path_of_a_shared_commit_goes_where_a_decoded_one_goes',
    ),
]

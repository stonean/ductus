"""Mutation list for spec 030's registry and `resolve-references`' result:
`duplicate-repos`, each repo the `[services]` registry holds under two or more
aliases, grouped by `Services::duplicate_repos` (`runtime/src/schema/services.rs`)
under the harvester's own identity, `normalize_repo` (M1, M2); the registry's
validation of an absent or empty `repo` or `path`, which every reader shares
through `resolve_references::load_services` (M3, M4); `derive-references`
halting on a registry it cannot read (M5); and the bound on
`resolve-references`' result (M6); and `register-service`
(`runtime/src/primitives/register_service.rs`), `/{project}:link`'s write: its
field and duplicate-alias refusals (M7, M9 to M11), the read-back (M8), the
append's seam and line endings (M12 to M14), escaping (M15, M16), the empty
description (M17), its warnings (M18, M19), the guarded write (M20), the
active file (M21) and `created` (M22); and the harvest and resolution of a link
that is not the spec's own file (spec 030, scenario
`malformed-and-scenario-links-are-reported`): which links a reachable checkout
harvests (M23 to M25, M31), the `target` it writes (M26 to M30), the dedup and
its block (M32, M33), its resolution (M34 to M36), the record (M37, M38) and
the readout (M39, M40); and the entries a run that cannot read a service's
checkout keeps (scenario `unreachable-services-keep-their-entries`): the keep
(M41, M42, M52), which held entries cover a link (M43 to M47), and the
not-examined list (M48, M49, M51, M53, M54) and its reader (M72); and the
repo a link is to and where its path begins, whatever segments its branch ref
holds (M61 to M71), its path ending at a query or an anchor (M73); and the
fifth review's fixes: a spec holding only `spec-and-plan.md` resolving by its
status (M74), a usable checkout holding its spec root, in the resolution
and the harvest (M75, M76), and the derived block quoting a value a plain
scalar would not read back (M77, M78). M1 and M2
are task 14's, M3 to M6 task 15's, M7 to M22 task 16's, M23 to M39 task 17's,
M40 the fourth review's, M41 to M54 task 18's, M61 to M72 tasks 19's and 20's,
M73 task 21's, and M74 to M78 the fifth review's.

Run with `python3 scripts/mutation/run.py
scripts/mutation/cross-service-references.py [ID ...]`; see run.py for the
format. This file is data, read with ast.literal_eval: keep every value a
literal. An id is never reused: a mutation that no longer applies is removed,
and the next one takes the next free number. When the code a mutation anchors
on changes, update the anchor in the same change; `run.py --check` names every
anchor that no longer matches exactly once.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    (
        'M1 the registry\'s duplicated repos are not reported',
        'src/primitives/resolve_references.rs',
        '    let duplicate_repos = services\n        .duplicate_repos()\n        .into_iter()\n        .map(|(repo, aliases)| DuplicateRepo { repo, aliases })\n        .collect();\n',
        '    let duplicate_repos = Vec::new();\n',
        'resolve_references::tests::a_repo_under_two_aliases_is_reported_with_both',
    ),
    (
        'M2 duplicated repos are grouped by the raw string, not the harvester\'s identity',
        'src/schema/services.rs',
        '                .entry(normalize_repo(&entry.repo))\n',
        '                .entry(entry.repo.clone())\n',
        'resolve_references::tests::a_repo_under_two_aliases_is_reported_with_both',
    ),
    (
        'M3 an entry with an absent or empty repo or path is accepted',
        'src/schema/services.rs',
        '        registry.validate()?;\n',
        '',
        'resolve_references::tests::an_entry_without_a_path_halts_naming_the_alias_the_field_and_the_file',
    ),
    (
        'M4 a whitespace-only repo is not read as empty',
        'src/schema/services.rs',
        '            if entry.repo.trim().is_empty() {',
        '            if entry.repo.is_empty() {',
        'services::tests::an_absent_or_empty_repo_or_path_names_the_alias_and_the_field',
    ),
    (
        'M5 derive-references reads a registry it cannot read as no registry',
        'src/primitives/derive_references.rs',
        '    let services = load_services(repo)?;\n    let mut registry = BTreeMap::new();',
        '    let services = load_services(repo).unwrap_or_default();\n    let mut registry = BTreeMap::new();',
        'derive_references::tests::a_registry_that_cannot_be_read_halts_and_writes_nothing',
    ),
    (
        'M6 resolve-references returns its lists inline past the read size',
        'src/primitives/resolve_references.rs',
        '        super::bounded_lists::place(repo, "resolve-references", &args.feature, &result, &lists)?\n',
        '        None::<String>\n',
        'resolve_references::tests::a_result_past_the_read_size_names_a_file_holding_both_lists',
    ),
    (
        'M7 an alias the registry already holds is written over',
        'src/primitives/register_service.rs',
        '    if before.0.contains_key(&args.alias) {',
        '    if false {',
        'register_service::tests::a_registered_alias_is_refused_before_any_write',
    ),
    (
        'M8 the appended table is not read back before the write',
        'src/primitives/register_service.rs',
        '    match Services::from_toml_str(&content) {',
        '    match Ok::<Services, crate::schema::services::ServicesError>(expected.clone()) {',
        'register_service::tests::an_inline_table_services_is_refused',
    ),
    (
        'M9 an alias that is no bare TOML key is not refused as an argument',
        'src/primitives/register_service.rs',
        '    if !alias\n        .chars()',
        '    if false && !alias\n        .chars()',
        'register_service::tests::a_rejected_field_is_refused_naming_it',
    ),
    (
        'M10 a repo that is not URL-shaped is accepted',
        'src/primitives/register_service.rs',
        '    if !shaped || repo',
        '    if false && repo',
        'register_service::tests::a_rejected_field_is_refused_naming_it',
    ),
    (
        'M11 an empty path is not refused as an argument',
        'src/primitives/register_service.rs',
        '    if path.trim().is_empty() {',
        '    if path.is_empty() && false {',
        'register_service::tests::a_rejected_field_is_refused_naming_it',
    ),
    (
        'M12 no blank line separates the table from the file before it',
        'src/primitives/register_service.rs',
        '    if !blank_already {',
        '    if false && !blank_already {',
        'register_service::tests::appends_the_table_and_keeps_every_other_byte',
    ),
    (
        'M13 an unterminated last line is not closed',
        'src/primitives/register_service.rs',
        '    if !out.is_empty() && !out.ends_with',
        '    if false && !out.ends_with',
        'register_service::tests::an_unterminated_last_line_is_closed_before_the_blank_line',
    ),
    (
        'M14 the table is written in LF whatever the file uses',
        'src/primitives/register_service.rs',
        '    let ending = existing.map_or("\\n", super::line_ending_of);',
        '    let ending = existing.map_or("\\n", |_| "\\n");',
        'register_service::tests::a_crlf_config_gets_a_crlf_table',
    ),
    (
        'M15 a double quote in a value is not escaped',
        'src/primitives/register_service.rs',
        '            \'"\' => out.push_str("\\\\\\""),',
        '            \'"\' => out.push(\'"\'),',
        'register_service::tests::values_are_escaped_and_read_back_as_given',
    ),
    (
        'M16 a control character in a value is written raw',
        'src/primitives/register_service.rs',
        '            c if c.is_control() => {',
        '            c if c.is_control() && false => {',
        'register_service::tests::values_are_escaped_and_read_back_as_given',
    ),
    (
        'M17 an empty description is written',
        'src/primitives/register_service.rs',
        '        .filter(|text| !text.trim().is_empty());',
        '        .filter(|_| true);',
        'register_service::tests::an_empty_description_writes_none',
    ),
    (
        'M18 a duplicate repo is compared as the raw string',
        'src/primitives/register_service.rs',
        '        .filter(|(_, entry)| normalize_repo(&entry.repo) == identity)',
        '        .filter(|(_, entry)| entry.repo == args.repo && !identity.is_empty())',
        'register_service::tests::a_duplicate_repo_and_a_missing_checkout_warn_without_refusing',
    ),
    (
        'M19 an existing checkout is warned of as missing',
        'src/primitives/register_service.rs',
        '    if !resolve_path(repo, &args.path).is_dir() {',
        '    if true {',
        'register_service::tests::an_existing_checkout_and_a_new_repo_warn_nothing',
    ),
    (
        'M20 the write is not guarded against a change since the read',
        'src/primitives/register_service.rs',
        '    guarded::write_guarded(&snapshot, &content)?;',
        '    super::write_atomic(&repo.join(&rel), &content)?;',
        'register_service::tests::a_config_changed_after_the_read_is_refused_and_kept',
    ),
    (
        'M21 the table goes to .ductus/config.toml beside a legacy file',
        'src/primitives/register_service.rs',
        '    let config = paths::config_path_for_write(repo);',
        '    let config = repo.join(".ductus/config.toml");',
        'register_service::tests::writes_the_legacy_file_when_only_it_exists',
    ),
    (
        'M22 a created config is reported as existing',
        'src/primitives/register_service.rs',
        '        created: existing.is_none(),',
        '        created: false,',
        'register_service::tests::creates_the_config_when_none_exists',
    ),
    (
        'M23 a reachable checkout harvests only the spec-anchored shape, even under its own root',
        'src/primitives/derive_references.rs',
        '            }) if root_seg == root || anchored => {',
        '            }) if anchored => {',
        'derive_references::tests::a_link_to_the_specs_own_file_or_directory_carries_no_target derive_references::tests::a_scenario_link_carries_its_path_after_the_branch_ref',
    ),
    (
        'M24 a reachable checkout harvests only links under its own root',
        'src/primitives/derive_references.rs',
        '            }) if root_seg == root || anchored => {',
        '            }) if root_seg == root => {',
        'derive_references::tests::a_wrong_root_link_is_harvested_with_its_path_as_target',
    ),
    (
        'M25 a reachable checkout harvests every link whatever its path',
        'src/primitives/derive_references.rs',
        '            }) if root_seg == root || anchored => {',
        '            }) => {',
        'derive_references::tests::a_link_with_no_feature_directory_under_the_root_stays_out',
    ),
    (
        "M26 the spec's own file or directory carries a target",
        'src/primitives/derive_references.rs',
        "                let target = (!is_own_spec(path, root, slug))\n                    .then(|| path.trim_end_matches('/').to_string());",
        "                let target = Some(path.trim_end_matches('/').to_string());",
        'derive_references::tests::a_link_to_the_specs_own_file_or_directory_carries_no_target',
    ),
    (
        'M27 a target keeps the anchor and query of its link',
        'src/primitives/derive_references.rs',
        "            let file_end = tail.find(['#', '?']).unwrap_or(tail.len());",
        '            let file_end = tail.len();',
        'derive_references::tests::a_scenario_link_carries_its_path_after_the_branch_ref',
    ),
    (
        'M28 a target keeps its trailing slash',
        'src/primitives/derive_references.rs',
        "                    .then(|| path.trim_end_matches('/').to_string());",
        '                    .then(|| path.to_string());',
        'derive_references::tests::a_link_to_another_directory_keeps_its_path_without_the_trailing_slash',
    ),
    (
        "M29 a bare link to the spec's directory is not its own entry",
        'src/primitives/derive_references.rs',
        '            rest.is_empty()\n                || rest\n',
        '            rest\n',
        'derive_references::tests::a_link_to_the_specs_own_file_or_directory_carries_no_target',
    ),
    (
        "M30 a link to the spec's spec-and-plan.md is not its own entry",
        'src/primitives/resolve_references.rs',
        'pub(crate) const SPEC_FILES: [&str; 2] = ["spec.md", "spec-and-plan.md"];',
        'pub(crate) const SPEC_FILES: [&str; 1] = ["spec.md"];',
        'derive_references::tests::a_link_to_the_specs_own_file_or_directory_carries_no_target',
    ),
    (
        'M31 a registered service that is not checked out harvests a link that is not spec-anchored',
        'src/primitives/derive_references.rs',
        '            Some(entry) if anchored => {',
        '            Some(entry) => {',
        'derive_references::tests::an_unreachable_or_unregistered_repo_keeps_the_anchored_rule_and_no_target',
    ),
    (
        'M32 entries deduplicate on service and spec, not target',
        'src/primitives/derive_references.rs',
        '                seen.insert(reference);',
        '                if !seen\n                    .iter()\n                    .any(|seen| seen.0 == reference.0 && seen.1 == reference.1)\n                {\n                    seen.insert(reference);\n                }',
        'derive_references::tests::entries_deduplicate_on_service_spec_and_target',
    ),
    (
        'M33 the references block never writes a target',
        'src/primitives/derive_references.rs',
        '            lines.push(format!("    target: {}", yaml_string(target)));',
        '            let _ = target;',
        'derive_references::tests::a_target_is_written_after_spec_and_only_when_present',
    ),
    (
        'M34 a target that does not exist is status-unreadable',
        'src/primitives/resolve_references.rs',
        '    if checkout.join(target).exists() {',
        '    if true {',
        'resolve_references::tests::a_target_that_does_not_exist_is_broken',
    ),
    (
        'M35 a target that leaves the checkout is read',
        'src/primitives/resolve_references.rs',
        '    if super::validate_contained(checkout, target).is_err() {',
        '    if false {',
        'resolve_references::tests::a_target_that_leaves_the_checkout_is_broken_and_unread',
    ),
    (
        "M36 a target naming the spec's own file or directory is not resolved by its status",
        'src/primitives/resolve_references.rs',
        '        && !is_own_spec(&specs_dir, &checkout, &entry.spec, target)\n',
        '',
        'resolve_references::tests::a_target_naming_the_specs_own_file_or_directory_gives_its_status',
    ),
    (
        "M37 a resolution record drops its entry's target",
        'src/primitives/resolve_references.rs',
        '                target: entry.target.clone(),',
        '                target: None,',
        'resolve_references::tests::a_target_that_is_another_existing_file_is_status_unreadable',
    ),
    (
        'M38 a record without a target serializes target: null',
        'src/schema/primitives.rs',
        '    /// directory, so such a record serializes as it always has.\n    #[serde(default, skip_serializing_if = "Option::is_none")]\n    pub target: Option<String>,',
        '    /// directory, so such a record serializes as it always has.\n    #[serde(default)]\n    pub target: Option<String>,',
        'resolve_references::tests::a_record_without_a_target_serializes_without_the_key',
    ),
    (
        'M39 the readout does not name a target',
        'src/primitives/dashboard.rs',
        '            name = format!("{name} ({target})");',
        '            let _ = target;',
        'dashboard::tests::a_reference_with_a_target_names_it_in_the_readout',
    ),
    (
        'M40 the readout reads a service not checked out as status unreadable',
        'src/primitives/dashboard.rs',
        '        ReferenceOutcome::NotCheckedOut => format!("{name} → unknown (service not checked out)"),',
        '        ReferenceOutcome::NotCheckedOut => format!("{name} → unknown (status unreadable)"),',
        'dashboard::tests::a_reference_to_a_service_not_checked_out_reads_unknown',
    ),
    (
        'M41 a held entry for a service whose checkout the run cannot read is never kept',
        'src/primitives/derive_references.rs',
        '            if kept.peek().is_some() {',
        '            if false {',
        'derive_references::tests::a_held_entry_is_kept_while_a_link_covers_it_and_the_link_adds_nothing',
    ),
    (
        'M42 a link a held entry covers also adds the entry the anchored rule gives it',
        'src/primitives/derive_references.rs',
        '                seen.extend(kept.cloned());\n            } else if let Some(reference) = reference_of(url, registry) {',
        '                seen.extend(kept.cloned());\n                seen.extend(reference_of(url, registry));\n            } else if let Some(reference) = reference_of(url, registry) {',
        'derive_references::tests::a_held_entry_is_kept_while_a_link_covers_it_and_the_link_adds_nothing',
    ),
    (
        'M43 a held entry for a service whose checkout the run reads is kept',
        'src/primitives/derive_references.rs',
        '        RegisteredService { alias: held, specs_root: None } if held == alias',
        '        RegisteredService { alias: held, .. } if held == alias',
        'derive_references::tests::a_reachable_service_derives_from_its_links_beside_an_unreachable_one_kept',
    ),
    (
        "M44 a held entry is kept under an alias that is not its service's",
        'src/primitives/derive_references.rs',
        '        RegisteredService { alias: held, specs_root: None } if held == alias',
        '        RegisteredService { specs_root: None, .. }',
        'derive_references::tests::only_an_entry_under_an_unreachable_services_current_alias_is_kept',
    ),
    (
        "M45 a held entry with a target covers a link whatever the link's path",
        'src/primitives/derive_references.rs',
        "                Some(target) => position.path.trim_end_matches('/') == target,",
        '                Some(_) => true,',
        'derive_references::tests::an_uncovered_entry_is_removed_and_an_uncovered_link_takes_the_anchored_rule',
    ),
    (
        'M46 a held entry without a target covers any link to its spec, not only its own file or directory',
        'src/primitives/derive_references.rs',
        '                None => is_own_spec(position.path, position.root_seg, spec),',
        '                None => true,',
        'derive_references::tests::an_uncovered_entry_is_removed_and_an_uncovered_link_takes_the_anchored_rule',
    ),
    (
        'M47 a held entry covers a link whatever spec it names',
        'src/primitives/derive_references.rs',
        '            && position.slug == spec\n',
        '',
        'derive_references::tests::an_uncovered_entry_is_removed_and_an_uncovered_link_takes_the_anchored_rule',
    ),
    (
        'M48 a spec holding a link to a service whose checkout the run cannot read is never named not examined',
        'src/primitives/derive_references.rs',
        '            unread.extend(unread_service(url, registry).map(str::to_string));\n',
        '',
        'derive_references::tests::every_link_to_an_unreachable_service_names_it_unread',
    ),
    (
        'M49 a service whose checkout the run reads is named not examined',
        'src/primitives/derive_references.rs',
        '            specs_root: None,\n        } => Some(alias.as_str()),',
        '            ..\n        } => Some(alias.as_str()),',
        'derive_references::tests::every_link_to_an_unreachable_service_names_it_unread',
    ),
    (
        'M51 not-examined stays inline in the file form',
        'src/primitives/derive_references.rs',
        '        result.not_examined = None;\n',
        '',
        'derive_references::tests::a_not_examined_spec_is_listed_inline_and_moves_to_the_list_file_past_the_read_size',
    ),
    (
        "M52 the spec's own references: block is not read",
        'src/primitives/derive_references.rs',
        '        let harvested = harvest(content, &registry, &held_references(content));',
        '        let harvested = harvest(content, &registry, &[]);',
        'derive_references::tests::an_index_derived_with_the_checkout_survives_a_run_without_it',
    ),
    (
        'M53 an empty not-examined list is serialized',
        'src/primitives/derive_references.rs',
        '        not_examined: Some(derived.not_examined).filter(|list| !list.is_empty()),',
        '        not_examined: Some(derived.not_examined),',
        'derive_references::tests::a_not_examined_spec_is_listed_inline_and_moves_to_the_list_file_past_the_read_size',
    ),
    (
        'M54 a zero not-examined-count is serialized',
        'src/schema/primitives.rs',
        '    /// Entries in `not-examined`, in either form; absent when zero.\n    #[serde(default, skip_serializing_if = "is_zero")]',
        '    /// Entries in `not-examined`, in either form; absent when zero.\n    #[serde(default)]',
        'derive_references::tests::a_not_examined_spec_is_listed_inline_and_moves_to_the_list_file_past_the_read_size',
    ),
    (
        'M61 a branch ref holding a / ends at its first segment',
        'src/primitives/derive_references.rs',
        '            idx >= self.path_from',
        '            idx == self.path_from',
        'derive_references::tests::a_branch_ref_holding_a_slash_derives_what_a_one_segment_ref_does',
    ),
    (
        'M62 any text after a registered repo starts a link to it',
        'src/primitives/derive_references.rs',
        "            if !(rest.is_empty() || rest.starts_with(['/', '#', '?'])) {\n                return None;\n            }\n",
        '',
        'derive_references::tests::a_link_is_to_the_repo_it_starts_with_and_its_path_begins_after_it',
    ),
    (
        'M63 a link to the repo with a .git suffix is not to it',
        'src/primitives/derive_references.rs',
        '            let rest = rest.strip_prefix(".git").unwrap_or(rest);\n',
        '',
        'derive_references::tests::a_link_is_to_the_repo_it_starts_with_and_its_path_begins_after_it',
    ),
    (
        'M64 the shortest registered repo a link starts with wins',
        'src/primitives/derive_references.rs',
        '        .max_by_key(|(len, _)| *len)',
        '        .min_by_key(|(len, _)| *len)',
        'derive_references::tests::the_longest_registered_repo_naming_a_link_wins',
    ),
    (
        "M65 GitLab's /-/blob/ and /-/tree/ open no branch ref",
        'src/primitives/derive_references.rs',
        '            let ref_start = ["/blob/", "/tree/", "/-/blob/", "/-/tree/"]',
        '            let ref_start = ["/blob/", "/tree/"]',
        'derive_references::tests::a_link_is_to_the_repo_it_starts_with_and_its_path_begins_after_it',
    ),
    (
        "M66 a registered service's link is read at any position, not by its path from the repo",
        'src/primitives/derive_references.rs',
        '        if link.as_ref().is_some_and(|link| !link.admits(idx)) {\n            continue;\n        }\n',
        '',
        'derive_references::tests::a_link_to_a_registered_repo_is_read_by_its_path_from_the_repo',
    ),
    (
        'M67 a link with no branch ref may begin its path past the repo',
        'src/primitives/derive_references.rs',
        '            idx == self.path_from',
        '            idx >= self.path_from',
        'derive_references::tests::a_link_to_a_registered_repo_is_read_by_its_path_from_the_repo',
    ),
    (
        'M68 an empty branch ref is read as a ref',
        'src/primitives/derive_references.rs',
        "                (Some(start), Some(end)) if end > start && !url[start..].starts_with('/') => {",
        '                (Some(start), Some(end)) if end > start => {',
        'derive_references::tests::a_link_is_to_the_repo_it_starts_with_and_its_path_begins_after_it',
    ),
    (
        "M69 a branch ref's text runs past an anchor",
        'src/primitives/derive_references.rs',
        "                url[start..]\n                    .find(['#', '?'])\n                    .map_or(url.len(), |end| start + end)",
        '                url.len()',
        'derive_references::tests::a_link_is_to_the_repo_it_starts_with_and_its_path_begins_after_it',
    ),
    (
        'M70 a branch ref with no / begins its path after its marker',
        'src/primitives/derive_references.rs',
        '                            .map_or(url.len(), |seg| start + seg),',
        '                            .map_or(start, |seg| start + seg),',
        'derive_references::tests::a_link_is_to_the_repo_it_starts_with_and_its_path_begins_after_it',
    ),
    (
        'M71 a link past a branch-ref marker is read as holding no ref',
        'src/primitives/derive_references.rs',
        '                        has_ref: true,',
        '                        has_ref: false,',
        'derive_references::tests::a_branch_ref_holding_a_slash_derives_what_a_one_segment_ref_does',
    ),
    (
        "M72 a held entry's target is dropped as it is read",
        'src/primitives/derive_references.rs',
        '        .map(|entry| (entry.service, entry.spec, entry.target))',
        '        .map(|entry| (entry.service, entry.spec, None))',
        'derive_references::tests::the_held_block_is_read_as_resolve_references_reads_it',
    ),
    (
        'M73 a / in a link\'s query or anchor is read as a path segment',
        'src/primitives/derive_references.rs',
        "        .filter(move |&(idx, c)| c == '/' && idx < path_end)",
        "        .filter(move |&(_, c)| c == '/')",
        'derive_references::tests::no_position_after_a_links_query_or_anchor_derives_an_entry',
    ),
    (
        'M74 a spec holding only spec-and-plan.md is not resolved by its status',
        'src/primitives/resolve_references.rs',
        '    let Some(target) = SPEC_FILES\n        .into_iter()\n',
        '    let Some(target) = ["spec.md"]\n        .into_iter()\n',
        'resolve_references::tests::a_spec_and_plan_spec_resolves_by_its_own_status',
    ),
    (
        'M75 a directory holding no spec root is a usable checkout',
        'src/primitives/resolve_references.rs',
        '    Ok(checkout.join(&root).is_dir().then_some(root))\n',
        '    Ok(Some(root))\n',
        'resolve_references::tests::a_directory_holding_no_spec_root_is_not_checked_out',
    ),
    (
        'M76 derive-references reads any directory as a reachable checkout',
        'src/primitives/derive_references.rs',
        '        let specs_root = usable_checkout(&resolve_path(repo, &entry.path))?;\n',
        '        let resolved = resolve_path(repo, &entry.path);\n        let specs_root = resolved\n            .is_dir()\n            .then(|| paths::Paths::load(&resolved).map(|layout| layout.specs_root))\n            .transpose()?;\n',
        'derive_references::tests::a_directory_holding_no_spec_root_is_no_reachable_checkout',
    ),
    (
        'M77 a service alias is written bare',
        'src/primitives/derive_references.rs',
        '            Some(alias) => lines.push(format!("  - service: {}", yaml_string(alias))),\n',
        '            Some(alias) => lines.push(format!("  - service: {alias}")),\n',
        'derive_references::tests::a_value_a_plain_scalar_would_retype_is_quoted_and_reads_back',
    ),
    (
        'M78 a target is written bare',
        'src/primitives/derive_references.rs',
        '            lines.push(format!("    target: {}", yaml_string(target)));\n',
        '            lines.push(format!("    target: {target}"));\n',
        'derive_references::tests::a_value_a_plain_scalar_would_retype_is_quoted_and_reads_back',
    ),
]

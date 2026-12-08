"""Mutation list for spec 079 task 51, items A1 to A3: a dangling link at the
newest config or session tier is the tier chosen and is reported by its reader
(`runtime/src/schema/paths.rs` `newest_existing`, `primitives::read_text_if_present`
and the readers that probed a resolved config with `is_file`/`exists`); the
session lock directory's self-ignoring `.gitignore` is created exclusively
(`runtime/src/session.rs`); an ignored response's host-supplied request-id is
escaped on stderr (`runtime/src/interpreter/mod.rs`), as is a mismatched one in
`gate-confirm`'s error (`runtime/src/primitives/gate_confirm.rs`, M17). A4 is
test-only: no mutant. From spec 079's review of 2026-12-07: a dangling own
record or shared default is a record, probed by its own metadata, so a write
and a retarget name it unreadable and a resolution, a peek and the exec seed
halt naming it rather than reading it as absent (M18 to M22).

Run with `python3 scripts/mutation/run.py scripts/mutation/stored-waiver-fixes-079-a.py
[ID ...]`; see run.py for the format. This file is data, read with
ast.literal_eval: keep every value a literal. An id is never reused.
"""

EXPECTED_SURVIVORS = {}

MUTATIONS = [
    (
        'M1 the newest tier is probed following a link, so a dangling one reads as absent',
        'src/schema/paths.rs',
        '        .find(|rel| holds_entry(repo, rel))\n        .copied()\n        .unwrap_or(chain[TIERS - 1])',
        '        .find(|rel| repo.join(rel).exists())\n        .copied()\n        .unwrap_or(chain[TIERS - 1])',
        'schema::paths::tests::a_dangling_link_at_the_newest_config_tier_is_the_tier_chosen_and_reported schema::paths::tests::a_dangling_link_at_the_newest_session_tier_is_the_tier_chosen',
    ),
    (
        'M2 the tier a write targets is probed following a link',
        'src/schema/paths.rs',
        'chain.iter().find(|rel| holds_entry(repo, rel)).copied();',
        'chain.iter().find(|rel| repo.join(rel).exists()).copied();',
        'schema::paths::tests::a_dangling_link_at_the_newest_config_tier_is_the_tier_chosen_and_reported schema::paths::tests::a_dangling_link_at_the_newest_session_tier_is_the_tier_chosen',
    ),
    (
        'M3 read_text_if_present reads a dangling link as absent',
        'src/primitives/mod.rs',
        'if err.kind() == std::io::ErrorKind::NotFound && is_missing(path) => Ok(None),',
        'if err.kind() == std::io::ErrorKind::NotFound => Ok(None),',
        'primitives::tests::read_text_if_present_reports_a_dangling_link schema::paths::tests::a_dangling_link_at_the_newest_config_tier_is_the_tier_chosen_and_reported',
    ),
    (
        'M4 the shared default read for a resolution takes a dangling link for absent',
        'src/session.rs',
        '    if crate::primitives::is_missing(&path) {\n        return Ok(None);',
        '    if !path.is_file() {\n        return Ok(None);',
        'session::tests::a_dangling_shared_default_is_reported_naming_the_file',
    ),
    (
        'M5 a write over a dangling default does not name it replaced',
        'src/session.rs',
        '            !crate::primitives::is_missing(path),',
        '            path.exists(),',
        'session::tests::a_write_over_a_dangling_default_names_it_replaced_not_created',
    ),
    (
        'M6 a write over a dangling default reports it created',
        'src/session.rs',
        'let created = crate::primitives::is_missing(&default_path);',
        'let created = !default_path.exists();',
        'session::tests::a_write_over_a_dangling_default_names_it_replaced_not_created',
    ),
    (
        'M7 check_artifact_size reads a dangling config as absent',
        'src/primitives/check_artifact_size.rs',
        '    if super::is_missing(&path) {\n        return Ok((DEFAULT_THRESHOLD',
        '    if !path.is_file() {\n        return Ok((DEFAULT_THRESHOLD',
        'primitives::check_artifact_size::tests::a_dangling_config_link_halts_the_threshold_naming_it',
    ),
    (
        'M8 discover_rule_files reads a dangling config as absent',
        'src/primitives/discover_rule_files.rs',
        '    if super::is_missing(&path) {\n        return Ok((DuctusToml::default()',
        '    if !path.is_file() {\n        return Ok((DuctusToml::default()',
        'primitives::discover_rule_files::tests::a_dangling_config_is_reported_not_read_as_absent',
    ),
    (
        'M9 check_unreviewed_code reads a dangling config as absent',
        'src/primitives/check_unreviewed_code.rs',
        '    if super::is_missing(&path) {\n        return Ok(UnreviewedPushMode::Block);',
        '    if !path.is_file() {\n        return Ok(UnreviewedPushMode::Block);',
        'primitives::check_unreviewed_code::tests::a_dangling_config_is_reported_not_read_as_absent',
    ),
    (
        'M10 fix_rounds reads a dangling config as absent',
        'src/primitives/fix_rounds.rs',
        '    if super::is_missing(&path) {\n        return Ok(None);',
        '    if !path.is_file() {\n        return Ok(None);',
        'primitives::fix_rounds::tests::a_dangling_config_is_reported_not_read_as_absent',
    ),
    (
        'M11 dashboard reads a dangling config as absent',
        'src/primitives/dashboard.rs',
        '    if super::is_missing(&toml_path) {\n        return Ok((\n            DashboardConfig {',
        '    if !toml_path.is_file() {\n        return Ok((\n            DashboardConfig {',
        'primitives::dashboard::tests::a_dangling_config_is_reported_not_read_as_absent',
    ),
    (
        'M12 resolve_references reads a dangling config as absent',
        'src/primitives/resolve_references.rs',
        '    if super::is_missing(&toml_path) {\n        return Ok(Services::default());',
        '    if !toml_path.exists() {\n        return Ok(Services::default());',
        'primitives::resolve_references::tests::a_dangling_config_is_reported_not_read_as_absent',
    ),
    (
        'M13 resolve_constitutions reads a dangling config as absent',
        'src/primitives/resolve_constitutions.rs',
        '    if super::is_missing(&toml_path) {\n        return Ok(Constitutions::default());',
        '    if !toml_path.exists() {\n        return Ok(Constitutions::default());',
        'primitives::resolve_constitutions::tests::a_dangling_config_is_reported_not_read_as_absent',
    ),
    (
        'M14 the session lock directory ignore file is replaced by rename after an exists() check',
        'src/session.rs',
        '                crate::primitives::fix_rounds::ignore_everything(dir)?;',
        '                let ignore = dir.join(".gitignore");\n                if !ignore.exists() {\n                    write_atomic(&ignore, "*\\n")?;\n                }',
        'session::tests::a_lock_directorys_ignore_file_is_created_exclusively_and_never_replaced',
    ),
    (
        'M15 an ignored llm-response request-id is written raw to stderr',
        'src/interpreter/mod.rs',
        '                        "runtime: ignoring llm-response for request-id `{}` while awaiting `{request_id}`",\n                        display_text(&other)',
        '                        "runtime: ignoring llm-response for request-id `{}` while awaiting `{request_id}`",\n                        other',
        '--test exec_subprocess an_ignored_responses_request_id_is_escaped_on_stderr',
    ),
    (
        'M16 an ignored gate-response request-id is written raw to stderr',
        'src/interpreter/mod.rs',
        '                        "runtime: ignoring gate-response for request-id `{}` while awaiting `{request_id}`",\n                        display_text(&other)',
        '                        "runtime: ignoring gate-response for request-id `{}` while awaiting `{request_id}`",\n                        other',
        '--test exec_subprocess an_ignored_responses_request_id_is_escaped_on_stderr',
    ),
    (
        'M17 a mismatched gate-response request-id is written raw into the error',
        'src/primitives/gate_confirm.rs',
        '                crate::schema::config_keys::display_text(&other),',
        '                other,',
        'primitives::gate_confirm::tests::a_mismatched_request_id_is_escaped_in_the_error',
    ),
    (
        'M18 a write over a dangling own record reads it as absent',
        'src/session.rs',
        '        if !crate::primitives::is_missing(&own) {\n            match ProcessRecord::load(repo, &own) {',
        '        if own.exists() {\n            match ProcessRecord::load(repo, &own) {',
        'session::tests::a_write_over_a_dangling_own_record_names_it_replaced',
    ),
    (
        'M19 a retarget skips a dangling default as absent',
        'src/session.rs',
        '    if !crate::primitives::is_missing(&default_path) {\n        match read_default_strict(repo) {',
        '    if default_path.is_file() {\n        match read_default_strict(repo) {',
        'session::tests::a_retarget_over_a_dangling_default_lists_it_unreadable',
    ),
    (
        'M20 a resolution reads a dangling own record as absent and adopts the default',
        'src/session.rs',
        '    if !crate::primitives::is_missing(&own) {\n        let mut record = ProcessRecord::load(repo, &own)?;',
        '    if own.exists() {\n        let mut record = ProcessRecord::load(repo, &own)?;',
        'session::tests::a_dangling_own_record_is_reported_not_replaced_by_adoption',
    ),
    (
        'M21 a peek reads a dangling own record as absent',
        'src/session.rs',
        '    if !crate::primitives::is_missing(&own) {\n        let record = ProcessRecord::load(repo, &own)?;',
        '    if own.exists() {\n        let record = ProcessRecord::load(repo, &own)?;',
        'session::tests::a_dangling_own_record_is_reported_not_replaced_by_adoption',
    ),
    (
        'M22 the exec seed reads a dangling own record as absent',
        'src/main.rs',
        '    Ok(!ductus::primitives::is_missing(&own))',
        '    Ok(own.exists())',
        '--bin ductus tests::an_exec_seed_halts_on_a_dangling_own_record',
    ),
]

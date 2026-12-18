//! `discover-rule-files` — deterministic rule-file selection for `/ductus:review`,
//! and with `all` for `/ductus:analyze`, which reads every file and judges
//! every rule but those of a file `[[review.disabled-rule-files]]` disables
//! (spec 025, AC10). Either command's result names the rules
//! `[[review.disabled-rules]]` disables among the files it judges (AC11).
//!
//! With `rules` it also lists each selected file's rules, as the shared
//! `rule_sections` parser reads them, so neither command reads a rule file
//! through the shell; under `all` each file's headings that open no rule come
//! back too, for analyze's integrity checks (spec 080).
//!
//! Owns `/ductus:review`'s rule-file selection end-to-end: list the rule-file
//! directory
//! (`framework/rules/` in ductus's own repo, `{specs-root}/rules/` in
//! adopters), classify each file by basename suffix, apply the
//! `[rules] surfaces` selection, then the `[[review.disabled-rule-files]]`
//! filter — returning the selected set plus the ordered stdout notice lines
//! the command must emit verbatim.
//!
//! The `[rules] surfaces` key, when set, is authoritative (and validated with
//! the fail-fast semantics review documents). When unset, selection falls back
//! to the host-detected stack passed in `detected-surfaces` — stack detection
//! itself is a semantic step that stays with the host/LLM; the primitive only
//! consumes the resolved surfaces. When neither is supplied, every recognized
//! surface is loaded (conservative: review everything).
//!
//! Defined by
//! `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::primitives::rule_sections::{other_headings, parse_rule_sections};
use crate::primitives::rule_verdicts::{self, LoadedRuleFile};
use crate::primitives::{PrimitiveError, Result, flatten_line, read_text};
use crate::schema::config_keys::{self, UnknownKey};
use crate::schema::paths;
use crate::schema::primitives::{
    DiscoverRuleFilesArgs, DiscoverRuleFilesResult, ListsForm, LoadedRule, OtherHeading,
    RejudgedFile, ReusableVerdict, RuleFileRules, RuleVerdictsBlock, UnreadableRuleFile,
};
use crate::schema::severity::RuleSeverity;

/// Recognized, selectable surface members for `[rules] surfaces`.
/// Cross-cutting (`-cross.md`) files are unconditional and are not a
/// selectable surface — listing `"cross"` is rejected.
const VALID_SURFACES: &[&str] = &["backend", "frontend"];

/// Minimum trimmed length (Unicode codepoints) of the `reason` of any
/// audit-trail entry in `.ductus/config.toml`: a disabled file or rule, an
/// exempt path, and `[review] re-reads-off`.
pub(crate) const MIN_REASON_LEN: usize = 16;

/// Suffix classification of a rule file.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    /// `*-backend.md`.
    Backend,
    /// `*-frontend.md`.
    Frontend,
    /// `*-cross.md` — loaded unconditionally.
    Cross,
    /// Any other suffix — loaded for every stack with a warning.
    Unrecognized,
}

/// Classify a rule-file basename by its suffix.
fn classify(basename: &str) -> Surface {
    if basename.ends_with("-backend.md") {
        Surface::Backend
    } else if basename.ends_with("-frontend.md") {
        Surface::Frontend
    } else if basename.ends_with("-cross.md") {
        Surface::Cross
    } else {
        Surface::Unrecognized
    }
}

/// Execute the `discover-rule-files` primitive.
///
/// # Errors
///
/// - [`PrimitiveError::InvalidArgument`] when `verification` or
///   `extra-files` is given without `rules`, which it would add to.
/// - [`PrimitiveError::Toml`] when the resolved config file is malformed,
///   [`PrimitiveError::Io`] when it cannot be read, and
///   [`PrimitiveError::InvalidSpecsRoot`] when its `[paths] specs-root` is
///   invalid.
/// - Without `all`, which selects past them: [`PrimitiveError::InvalidSurfacesMember`]
///   when `[rules] surfaces` or `detected-surfaces` names a value outside
///   `{backend, frontend}`, and [`PrimitiveError::InvalidSurfacesType`] when the
///   key is not a list of strings.
/// - With or without `all`, [`PrimitiveError::InvalidDisabledRuleFile`] when a
///   `[[review.disabled-rule-files]]` entry is malformed (spec 025, AC10), and
///   [`PrimitiveError::InvalidDisabledRule`] when a `[[review.disabled-rules]]`
///   one is (AC13).
/// - [`PrimitiveError::Io`] on filesystem failures listing the rule-file
///   directory.
/// - With `rules`, [`PrimitiveError::InvalidPath`] for an `extra-files` entry
///   leaving the project.
/// - Every error `bounded_lists::place` returns: a malformed read size, or a
///   list file that cannot be written.
/// - With `all`, `rules` and `feature`, [`PrimitiveError::FeatureNotFound`] and the
///   feature-argument refusals of `validate_feature_argument`.
pub fn run(args: &DiscoverRuleFilesArgs, repo: &Path) -> Result<DiscoverRuleFilesResult> {
    let (mut result, notices) = compute(args, repo)?;
    bound(repo, &mut result, notices)?;
    Ok(result)
}

/// The selection whole, with the `notices` [`bound`] then holds to the read
/// size: for a caller that reads `selected` itself and so must not see it
/// moved to a list file.
///
/// # Errors
///
/// Every error [`run`] returns but those of `bounded_lists::place`.
pub(crate) fn compute(
    args: &DiscoverRuleFilesArgs,
    repo: &Path,
) -> Result<(DiscoverRuleFilesResult, Vec<String>)> {
    for (argument, given) in [
        ("verification", args.verification),
        ("extra-files", !args.extra_files.is_empty()),
    ] {
        if given && !args.rules {
            return Err(PrimitiveError::InvalidArgument {
                primitive: "discover-rule-files".into(),
                argument: argument.into(),
                reason: "it adds to the rules `rules` lists, so without `rules` it does nothing"
                    .into(),
            });
        }
    }
    // Resolved once: the same probe backs both the read below and the
    // provenance tag in the disabled-rule-file notice.
    let (config, unknown, config_name, config_path) = load_ductus_toml(repo)?;
    // Every entry is validated before any rule file is selected, so a
    // malformed one halts the run instead of leaving a partial selection, an
    // analysis's as a review's (spec 025, AC10).
    let disabled = validate_disabled_entries(config.review.as_ref(), &config_path)?;
    let disabled_rules = validate_disabled_rule_entries(config.review.as_ref(), &config_path)?;
    let (rules_dir_path, rules_dir_rel) = resolve_rules_dir(repo)?;

    let mut notices: Vec<String> = unknown.iter().map(|key| key.notice(config_name)).collect();
    let mut selected: Vec<String> = Vec::new();
    // Under `all`, the files the entries stand down from an analysis's
    // judging; every file stays selected, since an analysis still reads it.
    let mut judged_out: Vec<String> = Vec::new();
    // The rules the rule entries stand down among the files judged.
    let mut rules_out: Vec<String> = Vec::new();

    if let Some(dir) = rules_dir_path {
        let all = list_rule_files(&dir)?;
        let surfaces = if args.all {
            Vec::new()
        } else {
            resolve_surfaces(config.rules.as_ref(), &args.detected_surfaces)?
        };

        for name in &all {
            if args.all {
                selected.push(name.clone());
                if classify(name) == Surface::Unrecognized {
                    notices.push(unrecognized_suffix_notice(name));
                }
                continue;
            }
            match classify(name) {
                Surface::Backend => {
                    if has(&surfaces, "backend") {
                        selected.push(name.clone());
                    }
                }
                Surface::Frontend => {
                    if has(&surfaces, "frontend") {
                        selected.push(name.clone());
                    }
                }
                Surface::Cross => selected.push(name.clone()),
                Surface::Unrecognized => {
                    selected.push(name.clone());
                    notices.push(unrecognized_suffix_notice(name));
                }
            }
        }

        if args.all {
            let derived = derive(&disabled, &disabled_rules, &dir, &all, config_name);
            notices.extend(derived.notices);
            judged_out = derived.files;
            rules_out = derived.rules;
        } else {
            apply_disabled_filter(&disabled, &all, &mut selected, &mut notices, config_name);
            leave_to_analysis(&dir, &mut selected, &mut notices);
            // After the files left to analysis, so a rule only they define is
            // a no-op at a review (AC15).
            rules_out = disabled_rules_among(
                &disabled_rules,
                &dir,
                &all,
                &selected,
                &mut notices,
                config_name,
            );
        }
        // A `*.md` entry that is no regular file, a symlink among them, is
        // not loaded: named, so a file that was never examined does not read
        // as one that does not exist (`QUAL-CLAIM-001`).
        for name in non_file_rule_entries(&dir) {
            notices.push(format!(
                "rule file {} is not a regular file — not loaded; replace it with the file itself",
                flatten_line(&name)
            ));
        }
    }

    selected.sort();
    // The closing line names the files the command judges, a review's
    // selection or an analysis's files less the disabled ones, so a disabled
    // file is named once, in its own notice.
    let judged: Vec<&str> = selected
        .iter()
        .map(String::as_str)
        .filter(|name| !judged_out.iter().any(|out| out == name))
        .collect();
    notices.push(format!("loading rule files: {}", judged.join(", ")));

    let mut result = DiscoverRuleFilesResult {
        rules_dir: rules_dir_rel,
        selected_count: selected.len(),
        selected: Some(selected),
        disabled_count: args.all.then_some(judged_out.len()),
        disabled: args.all.then_some(judged_out),
        disabled_rules_count: rules_out.len(),
        disabled_rules: rules_out,
        ..DiscoverRuleFilesResult::default()
    };
    if args.rules {
        list_rules(args, repo, &mut result, &mut notices)?;
    }
    Ok((result, notices))
}

/// `result` held to `[artifacts] read-size-bytes` once `notices` is whole:
/// inline while it fits, and past it with `selected` and `notices`, under `all` its
/// `disabled`, a non-empty `disabled-rules` (spec 025, AC11), with `rules` its
/// `rule-files` and a non-empty `unreadable`, and with `verdicts` its
/// `reusable`, `judge`, `rejudge`, `changed-sections` and `rejudged-files`,
/// in the file it names and only their counts inline
/// (`bounded_lists::place`; spec 080, AC7, and 022 task 32 for `notices`, a
/// line per unknown config key, and `unreadable`, from 080's analysis).
fn bound(repo: &Path, result: &mut DiscoverRuleFilesResult, notices: Vec<String>) -> Result<()> {
    result.notices_count = notices.len();
    result.notices = Some(notices);
    result.unreadable_count = result.unreadable.len();
    result.form = ListsForm::Inline;
    let mut lists = serde_json::json!({
        "selected": &result.selected,
        "notices": &result.notices,
    });
    if let Some(disabled) = &result.disabled {
        lists["disabled"] = serde_json::json!(disabled);
    }
    if !result.disabled_rules.is_empty() {
        lists["disabled-rules"] = serde_json::json!(&result.disabled_rules);
    }
    if let Some(rule_files) = &result.rule_files {
        lists["rule-files"] = serde_json::json!(rule_files);
    }
    if !result.unreadable.is_empty() {
        lists["unreadable"] = serde_json::json!(&result.unreadable);
    }
    if let Some(block) = &result.verdicts {
        lists["reusable"] = serde_json::json!(&block.reusable);
        lists["judge"] = serde_json::json!(&block.judge);
        lists["rejudge"] = serde_json::json!(&block.rejudge);
        lists["changed-sections"] = serde_json::json!(&block.changed_sections);
        if let Some(rejudged) = &block.rejudged_files {
            lists["rejudged-files"] = serde_json::json!(rejudged);
        }
    }
    if let Some(file) = super::bounded_lists::place(
        repo,
        "discover-rule-files",
        super::bounded_lists::ALL_SPECS,
        &*result,
        &lists,
    )? {
        result.form = ListsForm::File;
        result.selected = None;
        result.disabled = None;
        result.disabled_rules = Vec::new();
        result.notices = None;
        result.rule_files = None;
        result.unreadable = Vec::new();
        if let Some(block) = &mut result.verdicts {
            block.reusable = None;
            block.judge = None;
            block.rejudge = None;
            block.changed_sections = None;
            block.rejudged_files = None;
        }
        result.lists_file = Some(file);
    }
    Ok(())
}

/// With `rules`, each selected file's rules and then each extra file's,
/// parsed by [`parse_rule_sections`], the reading `check-rule-ids` and the
/// exec walker share; a file that cannot be read is listed under
/// `unreadable`. A record whose verdicts cannot be read adds a line to
/// `notices`. [`bound`] then holds the result to the read size.
fn list_rules(
    args: &DiscoverRuleFilesArgs,
    repo: &Path,
    result: &mut DiscoverRuleFilesResult,
    notices: &mut Vec<String>,
) -> Result<()> {
    let chosen = result.selected.as_deref().unwrap_or_default();
    let mut files: Vec<String> = chosen
        .iter()
        .map(|name| format!("{}/{name}", result.rules_dir))
        .collect();
    for extra in &args.extra_files {
        super::validate_contained(repo, extra)?;
        files.push(extra.clone());
    }
    let mut rule_files = Vec::new();
    // The files a run records its rule verdicts over: the selected ones, which
    // under `all` is every file in the directory but those the disabled entries
    // stand down (spec 025, AC10), never the extra files.
    let mut loaded: Vec<LoadedRuleFile> = Vec::new();
    let selected = chosen.len();
    let disabled = result.disabled.as_deref().unwrap_or_default();
    for (index, file) in files.into_iter().enumerate() {
        let content = match std::fs::read_to_string(repo.join(&file)) {
            Ok(content) => content,
            Err(err) => {
                result.unreadable.push(UnreadableRuleFile {
                    file,
                    reason: err.to_string(),
                });
                continue;
            }
        };
        if index < selected && !disabled.iter().any(|name| *name == chosen[index]) {
            loaded.push(LoadedRuleFile::read(&file, &content).without(&result.disabled_rules));
        }
        let rules = parse_rule_sections(&content)
            .into_iter()
            .map(|section| LoadedRule {
                tier: match section.tier() {
                    Some(RuleSeverity::Must) => Some("must".to_owned()),
                    Some(RuleSeverity::Should) => Some("should".to_owned()),
                    _ => None,
                },
                verification: section.verification.clone().filter(|_| args.verification),
                id: section.id,
                heading: section.heading,
                statement: section.statement,
            })
            .collect();
        // What the shared parser gives up, a malformed rule heading, which
        // opens no rule there, a tab-separated one among them, which the
        // shared heading parser does not take: listed with the lines under
        // each heading, so analyze's integrity checks judge it without
        // reading the file.
        let other_headings = args.all.then(|| {
            other_headings(&content)
                .into_iter()
                .map(|(line, heading, body)| OtherHeading {
                    line,
                    heading,
                    body,
                })
                .collect()
        });
        rule_files.push(RuleFileRules {
            file,
            rules,
            other_headings,
        });
    }
    result.rule_files_count = Some(rule_files.len());
    result.rule_files = Some(rule_files);
    if args.all
        && let Some(feature) = &args.feature
    {
        let block = verdicts_block(repo, feature, &loaded, &result.disabled_rules, notices)?;
        result.verdicts = Some(block);
    }
    Ok(())
}

/// The stored rule verdicts for `feature` over `loaded`: which rules to
/// judge in full, which against the changed sections alone, those sections,
/// and which fired verdicts stand (spec 082, AC7), `disabled` naming the
/// rules stood down now, which `loaded` leaves out (spec 025, AC19). A record
/// that does not parse is named in a notice, so judging every rule is never
/// mistaken for holding no verdicts.
fn verdicts_block(
    repo: &Path,
    feature: &str,
    loaded: &[LoadedRuleFile],
    disabled: &[String],
    notices: &mut Vec<String>,
) -> Result<RuleVerdictsBlock> {
    let root = paths::Paths::load(repo)?.specs_root;
    super::validate_feature_argument(repo, &root, feature)?;
    let feature_dir = repo.join(&root).join(feature);
    if !feature_dir.is_dir() {
        return Err(PrimitiveError::FeatureNotFound {
            root,
            feature: feature.to_string(),
        });
    }
    let standing = rule_verdicts::standing(repo, &feature_dir, loaded, disabled);
    if let Some(rule_verdicts::NoReuse::RecordUnreadable(reason)) = &standing.no_reuse {
        notices.push(format!(
            "{feature}'s analysis.md carries no readable record ({}) — every rule is to be judged",
            flatten_line(reason)
        ));
    }
    let reusable: Vec<ReusableVerdict> = standing
        .reusable()
        .map(|(rule, verdict)| ReusableVerdict {
            id: rule.id.clone(),
            verdict: verdict.clone(),
        })
        .collect();
    let judge: Vec<String> = standing.judge().map(|rule| rule.id.clone()).collect();
    let rejudge: Vec<String> = standing.rejudge().map(|rule| rule.id.clone()).collect();
    let changed_sections: Vec<String> = standing.changed_sections().cloned().collect();
    let rejudged_files: Vec<RejudgedFile> = standing
        .rejudged_files()
        .iter()
        .map(|(file, why)| RejudgedFile {
            file: file.clone(),
            reason: why.code().to_string(),
        })
        .collect();
    Ok(RuleVerdictsBlock {
        rejudged_files_count: (!rejudged_files.is_empty()).then_some(rejudged_files.len()),
        rejudged_files: (!rejudged_files.is_empty()).then_some(rejudged_files),
        reason: standing.no_reuse.as_ref().map(|why| why.code().to_string()),
        reusable_count: reusable.len(),
        judge_count: judge.len(),
        rejudge_count: rejudge.len(),
        changed_sections_count: changed_sections.len(),
        reusable: Some(reusable),
        judge: Some(judge),
        rejudge: Some(rejudge),
        changed_sections: Some(changed_sections),
    })
}

/// `true` when `surfaces` contains `member`.
fn has(surfaces: &[String], member: &str) -> bool {
    surfaces.iter().any(|s| s == member)
}

/// Locate the rule-file directory. Adopters keep rules under
/// `{specs-root}/rules/`; ductus's own repo keeps them under
/// `framework/rules/`. Prefer the adopter path when it exists (that is the
/// discriminator — a ductus checkout has `framework/rules/` but no
/// `specs/rules/`). Returns `(None, "")` when neither exists, and an error
/// when the project config cannot be read or parsed.
pub(crate) fn resolve_rules_dir(repo: &Path) -> Result<(Option<PathBuf>, String)> {
    let layout = paths::Paths::load(repo)?;
    // Each candidate directory is contained before it is probed, so a rules
    // directory, or a spec root, that is a link leaving the project is refused
    // rather than listed and read (`BE-INPUT-004`).
    super::validate_contained(repo, &format!("{}/rules", layout.specs_root))?;
    let adopter = repo.join(&layout.specs_root).join("rules");
    if adopter.is_dir() {
        return Ok((Some(adopter), format!("{}/rules", layout.specs_root)));
    }
    super::validate_contained(repo, "framework/rules")?;
    let own = repo.join("framework").join("rules");
    if own.is_dir() {
        return Ok((Some(own), "framework/rules".to_string()));
    }
    Ok((None, String::new()))
}

/// The notice for a rule file whose suffix names no surface.
fn unrecognized_suffix_notice(name: &str) -> String {
    format!(
        "rule file {name} has unrecognized suffix — loading for all stacks; rename to -backend.md, -frontend.md, or -cross.md"
    )
}

/// The `*.md` entries directly under `dir` that [`list_rule_files`] leaves
/// out because they are not regular files, sorted. Best effort: an entry that
/// cannot be inspected is left out, since the listing already read the
/// directory.
fn non_file_rule_entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| !kind.is_file()))
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        })
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// List `*.md` basenames directly under `dir`, sorted for determinism.
pub(crate) fn list_rule_files(dir: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    let read_dir = std::fs::read_dir(dir).map_err(|source| PrimitiveError::Io {
        path: dir.into(),
        source,
    })?;
    for entry in read_dir {
        let entry = entry.map_err(|source| PrimitiveError::Io {
            path: dir.into(),
            source,
        })?;
        let file_type = entry.file_type().map_err(|source| PrimitiveError::Io {
            path: entry.path(),
            source,
        })?;
        if !file_type.is_file() {
            continue;
        }
        if entry
            .path()
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// Resolve the effective surfaces. Config `[rules] surfaces`, when present, is
/// authoritative (and validated); when unset, fall back to `detected`; when
/// that is also empty, load every recognized surface.
fn resolve_surfaces(rules: Option<&RulesSection>, detected: &[String]) -> Result<Vec<String>> {
    match rules.and_then(|r| r.surfaces.as_ref()) {
        Some(value) => validate_surfaces(value),
        None => {
            if detected.is_empty() {
                Ok(VALID_SURFACES.iter().map(|s| (*s).to_string()).collect())
            } else {
                // The `detected-surfaces` arg crosses the MCP boundary, so
                // validate its members the same way a `[rules] surfaces`
                // config value is validated. An unrecognized member (e.g.
                // "Backend" or "back-end") would otherwise select neither
                // surface and silently drop that surface's rule files from
                // the review set — fail fast instead.
                for member in detected {
                    validate_surface_member(member)?;
                }
                Ok(detected.to_vec())
            }
        }
    }
}

/// Reject a surface name outside `{backend, frontend}`. Shared by the
/// `[rules] surfaces` config check and the MCP `detected-surfaces` check so
/// the two agree on the accepted set.
fn validate_surface_member(member: &str) -> Result<()> {
    if VALID_SURFACES.contains(&member) {
        Ok(())
    } else {
        Err(PrimitiveError::InvalidSurfacesMember {
            value: member.to_string(),
        })
    }
}

/// Validate a `[rules] surfaces` value: it must be a list of strings, each a
/// member of `{backend, frontend}`. The empty list is valid (cross-only).
fn validate_surfaces(value: &toml::Value) -> Result<Vec<String>> {
    let toml::Value::Array(items) = value else {
        return Err(PrimitiveError::InvalidSurfacesType {
            got: toml_type_name(value).to_string(),
        });
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let toml::Value::String(member) = item else {
            return Err(PrimitiveError::InvalidSurfacesType {
                got: format!("a list containing {}", toml_type_name(item)),
            });
        };
        validate_surface_member(member)?;
        out.push(member.clone());
    }
    Ok(out)
}

/// Human-readable TOML type name for the type-mismatch diagnostic.
pub(crate) fn toml_type_name(value: &toml::Value) -> &'static str {
    match value {
        toml::Value::String(_) => "a string",
        toml::Value::Integer(_) => "an integer",
        toml::Value::Float(_) => "a float",
        toml::Value::Boolean(_) => "a boolean",
        toml::Value::Datetime(_) => "a datetime",
        toml::Value::Array(_) => "an array",
        toml::Value::Table(_) => "a table",
    }
}

/// A well-formed `[[review.disabled-rule-files]]` entry.
struct DisabledEntry<'a> {
    /// The rule-file basename the entry disables.
    file: &'a str,
    /// The audit-trail justification, at least [`MIN_REASON_LEN`] codepoints
    /// once trimmed.
    reason: &'a str,
}

/// Validate every `[[review.disabled-rule-files]]` entry, in config order,
/// and return them all or halt on the first malformed one. `config` is the
/// resolved config file the entries were read from, named in the error.
///
/// A malformed entry is a configuration value that does not parse into its
/// declared shape, so it fails fast rather than being skipped (`CFG-ENV-008`):
/// skipping it would leave the rule file enforced while the operator believes
/// it disabled, or the reverse after a later fix, with nothing to say which.
/// A duplicate is well-formed and is not judged here.
fn validate_disabled_entries<'a>(
    review: Option<&'a ReviewSection>,
    config: &Path,
) -> Result<Vec<DisabledEntry<'a>>> {
    let Some(review) = review else {
        return Ok(Vec::new());
    };
    review
        .disabled_rule_files
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            validate_disabled_entry(entry).map_err(|problem| {
                PrimitiveError::InvalidDisabledRuleFile {
                    path: config.to_path_buf(),
                    index,
                    problem,
                }
            })
        })
        .collect()
}

/// The two fields of a `[[review.disabled-rule-files]]` entry this primitive
/// reads; the shared registry declares the same pair (spec 019).
const FILE: &str = "file";
const REASON: &str = "reason";

/// One entry as a [`DisabledEntry`], or the problem naming the field that
/// failed and the offending value, rendered as TOML on one line
/// ([`rendered`]).
fn validate_disabled_entry(entry: &toml::Value) -> std::result::Result<DisabledEntry<'_>, String> {
    let (file, reason) = reasoned_entry(entry, FILE)?;
    Ok(DisabledEntry { file, reason })
}

/// A well-formed `[[review.disabled-rules]]` entry (spec 025, AC11).
struct DisabledRuleEntry<'a> {
    /// The rule ID the entry disables, matched exactly: a category prefix
    /// such as `BE-METRIC` names no rule.
    rule: &'a str,
    /// The audit-trail justification, at least [`MIN_REASON_LEN`] codepoints
    /// once trimmed (AC1's minimum).
    reason: &'a str,
}

/// The field naming the rule a `[[review.disabled-rules]]` entry disables;
/// the shared registry declares it with [`REASON`] (spec 019).
const RULE: &str = "rule";

/// Validate every `[[review.disabled-rules]]` entry, in config order, through
/// [`reasoned_entry`], the check the file entries share, and return them all
/// or halt on the first malformed one with
/// [`PrimitiveError::InvalidDisabledRule`] (spec 025, AC13; `CFG-ENV-008`),
/// for the reason [`validate_disabled_entries`] gives. A duplicate, or a rule
/// no file defines, is well-formed and is not judged here.
fn validate_disabled_rule_entries<'a>(
    review: Option<&'a ReviewSection>,
    config: &Path,
) -> Result<Vec<DisabledRuleEntry<'a>>> {
    let Some(review) = review else {
        return Ok(Vec::new());
    };
    review
        .disabled_rules
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            reasoned_entry(entry, RULE)
                .map(|(rule, reason)| DisabledRuleEntry { rule, reason })
                .map_err(|problem| PrimitiveError::InvalidDisabledRule {
                    path: config.to_path_buf(),
                    index,
                    problem,
                })
        })
        .collect()
}

/// The entry checks a configuration list of reasoned entries shares
/// (`[[review.disabled-rule-files]]`, `[[review.disabled-rules]]`,
/// `[[review.exempt-paths]]`): `entry` is a
/// table whose `key` and `reason` are strings, the reason at least
/// [`MIN_REASON_LEN`] characters once trimmed. Returns the two values, or the
/// problem naming the field that failed and the offending value, rendered as
/// TOML on one line ([`rendered`]).
pub(crate) fn reasoned_entry<'a>(
    entry: &'a toml::Value,
    key: &str,
) -> std::result::Result<(&'a str, &'a str), String> {
    let toml::Value::Table(table) = entry else {
        return Err(format!(
            "the entry is {} ({}), not a table",
            toml_type_name(entry),
            rendered(entry)
        ));
    };
    let string_field = |name: &str| match table.get(name) {
        None => Err(format!("`{name}` is missing")),
        Some(toml::Value::String(value)) => Ok(value.as_str()),
        Some(other) => Err(format!(
            "`{name}` is {} ({}), not a string",
            toml_type_name(other),
            rendered(other)
        )),
    };
    let value = string_field(key)?;
    let reason = string_field(REASON)?;
    let length = reason.trim().chars().count();
    if length < MIN_REASON_LEN {
        return Err(format!(
            "`reason` {} is {length} characters once trimmed, under the minimum of {MIN_REASON_LEN}",
            rendered(&toml::Value::String(reason.to_owned()))
        ));
    }
    Ok((value, reason))
}

/// A config value as TOML renders it, flattened to one line: committed
/// config can carry a newline or an escape sequence, and an operator-facing
/// line must not let it forge a second line or restyle the terminal
/// (`BE-INPUT-011`).
pub(crate) fn rendered(value: &toml::Value) -> String {
    flatten_line(&value.to_string())
}

/// Apply the validated `[[review.disabled-rule-files]]` entries to the
/// post-selection set, appending the ordered notice lines for each entry.
/// Entries are processed in config order; the first entry for a given `file`
/// applies, later duplicates warn. `config_name` is the repo-relative
/// resolved config file the disable came from, rendered in the drop notice's
/// provenance tag — the newest existing of `.ductus/config.toml`,
/// `.govern/config.toml`, or the legacy root `.govern.toml`, per
/// `schema::paths`'s `CONFIG_CHAIN`.
fn apply_disabled_filter(
    disabled: &[DisabledEntry<'_>],
    all: &[String],
    selected: &mut Vec<String>,
    notices: &mut Vec<String>,
    config_name: &str,
) {
    let mut seen: Vec<&str> = Vec::new();
    for (index, entry) in disabled.iter().enumerate() {
        let (file, reason) = (entry.file, entry.reason);
        // Matched as written, rendered on one line (`BE-INPUT-011`): the
        // notices are emitted verbatim, so a raw newline in either value
        // would forge a notice line of its own.
        let shown = flatten_line(file);
        if seen.contains(&file) {
            notices.push(format!(
                "duplicate disabled-rule-file: {shown} — entry [{index}] ignored"
            ));
            continue;
        }
        seen.push(file);

        if let Some(pos) = selected.iter().position(|s| s == file) {
            selected.remove(pos);
            notices.push(format!(
                "disabled-rule-file: {shown} — {} ({config_name})",
                super::collapse_whitespace(&flatten_line(reason))
            ));
        } else if all.iter().any(|s| s == file) {
            notices.push(format!(
                "disabled-rule-file (no-op): {shown} not selected by stack detection"
            ));
        } else {
            notices.push(format!(
                "unknown disabled-rule-file: {shown} (no such file in the rule-file directory)"
            ));
        }
    }
}

/// The files of `all`, a rule-file directory's listing, that the validated
/// entries disable, appending each entry's notice as a review's selection
/// words it: the one derivation of what an analysis does not judge (spec
/// 025, AC10). Every file is an analysis's, so the no-op notice, which names
/// a file a review's selection left out, cannot arise.
fn disabled_among(
    entries: &[DisabledEntry<'_>],
    all: &[String],
    notices: &mut Vec<String>,
    config_name: &str,
) -> Vec<String> {
    let mut kept = all.to_vec();
    apply_disabled_filter(entries, all, &mut kept, notices, config_name);
    all.iter()
        .filter(|name| !kept.contains(name))
        .cloned()
        .collect()
}

/// The rules the validated `[[review.disabled-rules]]` entries disable among
/// `judged`, the files of `all` a run judges, sorted, appending each entry's
/// notice in config order (spec 025, AC11, AC14 and AC15): the rule's reason
/// when a file it judges defines the rule; a duplicate's when an earlier entry
/// named it; the unknown warning when no file of `all` defines it; and the
/// no-op notice, naming the files that do, when none of them is judged.
///
/// The files of `all`, a rule-file directory's listing, are read for their
/// rule IDs only when an entry exists, so a project with none reads nothing
/// more. A file that cannot be read is named in an unknown warning, since a
/// rule it might define was not looked for (`QUAL-CLAIM-001`). An ID is
/// matched exactly, whatever its tier or deprecation label (AC14, AC16).
fn disabled_rules_among(
    entries: &[DisabledRuleEntry<'_>],
    dir: &Path,
    all: &[String],
    judged: &[String],
    notices: &mut Vec<String>,
    config_name: &str,
) -> Vec<String> {
    if entries.is_empty() {
        return Vec::new();
    }
    let mut defined: std::collections::BTreeMap<String, Vec<&str>> =
        std::collections::BTreeMap::new();
    let mut unread: Vec<&str> = Vec::new();
    for name in all {
        match read_text(&dir.join(name)) {
            Ok(text) => {
                for section in parse_rule_sections(&text) {
                    let files = defined.entry(section.id).or_default();
                    if !files.contains(&name.as_str()) {
                        files.push(name);
                    }
                }
            }
            Err(_) => unread.push(name),
        }
    }
    let mut seen: Vec<&str> = Vec::new();
    let mut disabled = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let (rule, reason) = (entry.rule, entry.reason);
        // Matched as written, rendered on one line (`BE-INPUT-011`), as a
        // file entry's notices are.
        let shown = flatten_line(rule);
        if seen.contains(&rule) {
            notices.push(format!(
                "duplicate disabled-rule: {shown} — entry [{index}] ignored"
            ));
            continue;
        }
        seen.push(rule);
        let Some(files) = defined.get(rule) else {
            notices.push(if unread.is_empty() {
                format!(
                    "unknown disabled-rule: {shown} (no rule file in the rule-file directory defines it)"
                )
            } else {
                format!(
                    "unknown disabled-rule: {shown} (no readable rule file in the rule-file directory defines it; {} could not be read)",
                    flatten_line(&unread.join(", "))
                )
            });
            continue;
        };
        if files.iter().any(|file| judged.iter().any(|j| j == file)) {
            notices.push(format!(
                "disabled-rule: {shown} — {} ({config_name})",
                super::collapse_whitespace(&flatten_line(reason))
            ));
            disabled.push(rule.to_owned());
        } else {
            notices.push(format!(
                "disabled-rule (no-op): {shown} — {} is not judged by this run",
                flatten_line(&files.join(", "))
            ));
        }
    }
    disabled.sort();
    disabled
}

/// What `.ductus/config.toml` stands down from an analysis's judging: the
/// rule files `[[review.disabled-rule-files]]` lists (spec 025, AC10) and the
/// rules `[[review.disabled-rules]]` lists among the other files (AC11), with
/// the notices that say so. An analysis still reads each file, for the IDs a
/// citation resolves to and for the rule-file integrity checks, and judges
/// none of the disabled rules.
#[derive(Debug, Default)]
pub(crate) struct Disabled {
    /// The repo-relative rule-file directory the basenames are in.
    rules_dir: String,
    /// Basenames of the directory's files an entry disables, in directory
    /// order.
    pub(crate) files: Vec<String>,
    /// The IDs a rule entry disables among the files not in `files`, sorted.
    pub(crate) rules: Vec<String>,
    /// A line per file entry, then a line per rule entry, each in config
    /// order, as [`apply_disabled_filter`] and [`disabled_rules_among`] word
    /// them.
    pub(crate) notices: Vec<String>,
}

impl Disabled {
    /// Whether `rel`, a repo-relative rule-file path, names a file an entry
    /// disables.
    pub(crate) fn disables(&self, rel: &str) -> bool {
        self.files
            .iter()
            .any(|name| rel == format!("{}/{name}", self.rules_dir))
    }

    /// Whether a rule entry disables `id` among the files the run judges
    /// (spec 025, AC11): the one predicate a reader that judges a rule asks.
    pub(crate) fn disables_rule(&self, id: &str) -> bool {
        self.rules.iter().any(|rule| rule == id)
    }

    /// The rule IDs that only files a `[[review.disabled-rule-files]]` entry
    /// disables define, in the rule-file directory under `repo`: no run
    /// judges one, whether or not a rule entry names it (spec 025, AC11).
    /// Reads nothing when no file is disabled. Empty when a file no entry
    /// disables cannot be read, since it might define any of them, so a rule
    /// is never claimed undefined by a file that was not read
    /// (`QUAL-CLAIM-001`).
    pub(crate) fn defined_only_by_disabled_files(
        &self,
        repo: &Path,
    ) -> std::collections::BTreeSet<String> {
        let mut inside = std::collections::BTreeSet::new();
        if self.files.is_empty() {
            return inside;
        }
        let dir = repo.join(&self.rules_dir);
        let Ok(all) = list_rule_files(&dir) else {
            return inside;
        };
        let mut outside = std::collections::BTreeSet::new();
        for name in &all {
            let disabled = self.files.contains(name);
            let Ok(text) = read_text(&dir.join(name)) else {
                if disabled {
                    continue;
                }
                return std::collections::BTreeSet::new();
            };
            let ids = parse_rule_sections(&text).into_iter().map(|rule| rule.id);
            if disabled {
                inside.extend(ids);
            } else {
                outside.extend(ids);
            }
        }
        inside.retain(|id| !outside.contains(id));
        inside
    }

    /// Of `files` and `rules`, the rule-file basenames and rule IDs a review's
    /// record names disabled, what this derivation judges again (spec 025,
    /// AC23): each file the rule-file directory under `repo` still holds that
    /// no entry disables, and each rule a file no entry disables defines that
    /// no entry disables and no such re-enabled file defines, since a rule a
    /// re-enabled file defines is counted under the file. Both sorted. A file
    /// or rule the directory no longer holds is judged by no one, so neither
    /// is named. The files are read only when `rules` names a rule; the third
    /// list names each that could not be read, since a rule it defines was not
    /// looked for (`QUAL-CLAIM-001`).
    ///
    /// # Errors
    ///
    /// [`PrimitiveError::Io`] when the directory cannot be listed.
    pub(crate) fn judged_again(
        &self,
        repo: &Path,
        files: &[String],
        rules: &[String],
    ) -> Result<(Vec<String>, Vec<String>, Vec<String>)> {
        if self.rules_dir.is_empty() || (files.is_empty() && rules.is_empty()) {
            return Ok((Vec::new(), Vec::new(), Vec::new()));
        }
        let dir = repo.join(&self.rules_dir);
        let all = list_rule_files(&dir)?;
        let mut again: Vec<String> = files
            .iter()
            .filter(|file| all.contains(file) && !self.files.contains(file))
            .cloned()
            .collect();
        again.sort();
        again.dedup();
        if rules.is_empty() {
            return Ok((again, Vec::new(), Vec::new()));
        }
        let mut defined: std::collections::BTreeMap<String, Vec<&str>> =
            std::collections::BTreeMap::new();
        let mut unread = Vec::new();
        for name in &all {
            match read_text(&dir.join(name)) {
                Ok(text) => {
                    for section in parse_rule_sections(&text) {
                        defined.entry(section.id).or_default().push(name);
                    }
                }
                Err(_) => unread.push(name.clone()),
            }
        }
        let mut rules_again: Vec<String> = rules
            .iter()
            .filter(|rule| {
                !self.disables_rule(rule)
                    && defined.get(rule.as_str()).is_some_and(|by| {
                        by.iter().any(|file| !self.files.iter().any(|d| d == file))
                            && !by.iter().any(|file| again.iter().any(|a| a == file))
                    })
            })
            .cloned()
            .collect();
        rules_again.sort();
        rules_again.dedup();
        Ok((again, rules_again, unread))
    }
}

/// The one derivation of what an analysis does not judge, over `all`, the
/// listing of `dir`: the files the file entries disable, then the rules the
/// rule entries disable among the rest. `discover-rule-files` under `all`
/// and [`disabled_set`] both build it here; the latter names the directory.
fn derive(
    file_entries: &[DisabledEntry<'_>],
    rule_entries: &[DisabledRuleEntry<'_>],
    dir: &Path,
    all: &[String],
    config_name: &str,
) -> Disabled {
    let mut notices = Vec::new();
    let files = disabled_among(file_entries, all, &mut notices, config_name);
    let judged: Vec<String> = all
        .iter()
        .filter(|name| !files.contains(name))
        .cloned()
        .collect();
    let rules = disabled_rules_among(rule_entries, dir, all, &judged, &mut notices, config_name);
    Disabled {
        files,
        rules,
        notices,
        ..Disabled::default()
    }
}

/// [`Disabled`] for the project at `repo`, for the readers that build an
/// analysis's judged set without calling this primitive:
/// [`rule_verdicts::load_universe`], behind `write-analysis`, and the exec
/// walker's rule load. They and `discover-rule-files` under `all` share
/// [`derive`], so the set a run judges and the set its record names cannot
/// differ.
///
/// # Errors
///
/// [`PrimitiveError::InvalidDisabledRuleFile`] or
/// [`PrimitiveError::InvalidDisabledRule`] for a malformed entry, which halts
/// an analysis as it halts a review (`CFG-ENV-008`), and the errors of
/// reading the config file and listing the rule-file directory.
pub(crate) fn disabled_set(repo: &Path) -> Result<Disabled> {
    let (config, _, config_name, config_path) = load_ductus_toml(repo)?;
    let file_entries = validate_disabled_entries(config.review.as_ref(), &config_path)?;
    let rule_entries = validate_disabled_rule_entries(config.review.as_ref(), &config_path)?;
    let (dir, rules_dir) = resolve_rules_dir(repo)?;
    // With no directory there is nothing to judge or disable, and the
    // primitive under `all` says nothing of the entries either.
    let Some(dir) = dir else {
        return Ok(Disabled {
            rules_dir,
            ..Disabled::default()
        });
    };
    let all = list_rule_files(&dir)?;
    Ok(Disabled {
        rules_dir,
        ..derive(&file_entries, &rule_entries, &dir, &all, config_name)
    })
}

/// Drop from a review's selection each file whose header leaves its rules to
/// `/{project}:analyze` (spec 020, AC17), naming each in a notice, so a review
/// and an analysis never judge one of its rules differently. A file that
/// cannot be read stays selected: [`list_rules`] names it unreadable, and
/// dropping it here would turn a read failure into a silent omission
/// (`QUAL-CLAIM-001`).
fn leave_to_analysis(dir: &Path, selected: &mut Vec<String>, notices: &mut Vec<String>) {
    selected.retain(|name| {
        let left = read_text(&dir.join(name)).is_ok_and(|text| header_leaves_to_analysis(&text));
        if left {
            notices.push(format!(
                "rule file {} is judged by analysis alone: its header names the analyze command and not review, so review does not load it",
                flatten_line(name)
            ));
        }
        !left
    });
}

/// Whether a rule file's header, its text before the first `##` heading,
/// names `/{project}:analyze` as an enforcer of its rules and
/// `/{project}:review` nowhere (spec 020, AC17). A header naming neither, as
/// a project's own rule file may, is not left to analysis: review keeps
/// loading it for the quality pass (owner, 2026-11-21). Either command
/// matches as shipped, `{project}` literal, or as an adopter's install
/// substituted it, `/<name>:`.
#[allow(clippy::expect_used)]
pub(crate) fn header_leaves_to_analysis(text: &str) -> bool {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let command = R.get_or_init(|| {
        regex::Regex::new(r"/(?:\{project\}|[A-Za-z0-9][A-Za-z0-9._-]*):(review|analyze)\b")
            .expect("hard-coded regex compiles")
    });
    let header: String = text
        .split_inclusive('\n')
        .take_while(|line| !line.starts_with("##"))
        .collect();
    let (mut review, mut analyze) = (false, false);
    for caps in command.captures_iter(&header) {
        match caps.get(1).map(|m| m.as_str()) {
            Some("review") => review = true,
            Some(_) => analyze = true,
            None => {}
        }
    }
    analyze && !review
}

/// Parse the resolved config file, returning defaults when it is absent, plus
/// the unknown keys in the two sections this primitive reads, the
/// repo-relative name that resolution picked, and its path. Returning the name
/// here — rather than re-probing at render time — is what keeps the parsed
/// content, its provenance tag and the path an error names from disagreeing
/// across a concurrent migration.
fn load_ductus_toml(repo: &Path) -> Result<(DuctusToml, Vec<UnknownKey>, &'static str, PathBuf)> {
    let (path, name) = paths::resolve_config(repo);
    super::contained_file(repo, &path)?;
    if super::is_missing(&path) {
        return Ok((DuctusToml::default(), Vec::new(), name, path));
    }
    let content = read_text(&path)?;
    let parsed = toml::from_str(&content).map_err(|source| PrimitiveError::Toml {
        path: path.clone(),
        source,
    })?;
    let unknown = config_keys::unknown_keys_in_text(&content, &["rules", "review"]);
    Ok((parsed, unknown, name, path))
}

/// Minimal `.ductus/config.toml` shape: the `[rules]` and `[review]` sections
/// this primitive consults. A key outside the shared registry is reported as a
/// notice, never an error (spec 019). Resolution is the newest-wins ladder in
/// `schema::paths` (`.ductus/` → `.govern/` → legacy root), so an older tier
/// still parses into this same shape.
#[derive(Deserialize, Default)]
struct DuctusToml {
    #[serde(default)]
    rules: Option<RulesSection>,
    #[serde(default)]
    review: Option<ReviewSection>,
}

/// `[rules]` — `surfaces` is kept as a raw `toml::Value` so the primitive can
/// distinguish unset (None) from an empty list, and produce the contract's
/// type/member diagnostics rather than a generic parse error.
#[derive(Deserialize, Default)]
struct RulesSection {
    #[serde(default)]
    surfaces: Option<toml::Value>,
}

/// `[review]` — the `disabled-rule-files` and `disabled-rules` entries, kept
/// as raw values so a malformed entry (not a table, a missing or mistyped
/// `file` or `rule` or `reason`, a short `reason`) halts naming its index and
/// field rather than surfacing as a generic parse error.
#[derive(Deserialize, Default)]
struct ReviewSection {
    #[serde(default, rename = "disabled-rule-files")]
    disabled_rule_files: Vec<toml::Value>,
    #[serde(default, rename = "disabled-rules")]
    disabled_rules: Vec<toml::Value>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use tempfile::TempDir;

    /// A dangling `.ductus/config.toml` is reported naming the file, never
    /// read as an absent config.
    #[cfg(unix)]
    #[test]
    fn a_dangling_config_is_reported_not_read_as_absent() {
        let repo = crate::primitives::dangling_config_project();
        let Err(err) = load_ductus_toml(repo.path()) else {
            panic!("a dangling config was read as absent");
        };
        assert!(err.to_string().contains("config.toml"), "{err}");
    }

    /// Build a repo with `framework/rules/{files}` and an optional
    /// `.govern.toml`. Returns the tempdir.
    fn setup(files: &[&str], ductus_toml: Option<&str>) -> TempDir {
        let tmp = TempDir::new().unwrap();
        let rules = tmp.path().join("framework/rules");
        std::fs::create_dir_all(&rules).unwrap();
        for f in files {
            std::fs::write(rules.join(f), "# rule\n").unwrap();
        }
        if let Some(body) = ductus_toml {
            std::fs::write(tmp.path().join(".govern.toml"), body).unwrap();
        }
        tmp
    }

    /// The selection, which every inline result holds.
    fn selected_of(result: &DiscoverRuleFilesResult) -> Vec<String> {
        result.selected.clone().unwrap()
    }

    fn args(detected: &[&str]) -> DiscoverRuleFilesArgs {
        DiscoverRuleFilesArgs {
            detected_surfaces: detected.iter().map(|s| (*s).to_string()).collect(),
            ..DiscoverRuleFilesArgs::default()
        }
    }

    const THREE: &[&str] = &[
        "security-backend.md",
        "accessibility-frontend.md",
        "quality-cross.md",
    ];

    /// A repo whose `framework/rules/` holds each `(name, body)` as written.
    fn setup_with(files: &[(&str, &str)]) -> TempDir {
        let tmp = TempDir::new().unwrap();
        let rules = tmp.path().join("framework/rules");
        std::fs::create_dir_all(&rules).unwrap();
        for (name, body) in files {
            std::fs::write(rules.join(name), body).unwrap();
        }
        tmp
    }

    /// One rule file of each header kind AC17 distinguishes (spec 020).
    const HEADERS: &[(&str, &str)] = &[
        (
            "concurrency-backend.md",
            "# Concurrency\n\nDesign-time commitments; `/{project}:analyze` enforces them against feature artifacts.\n\n## Locks\n\n### BE-LOCK-001\n",
        ),
        (
            "security-backend.md",
            "# Security\n\n`/{project}:analyze` enforces them, and `/{project}:review`'s security pass also checks the code in scope.\n\n## Auth\n",
        ),
        (
            "quality-cross.md",
            "# Quality\n\n`/{project}:review`'s quality pass enforces them against source in scope.\n",
        ),
        (
            "team-rules.md",
            "# Team rules\n\nOur own rules, named by no command.\n",
        ),
        (
            "api-backend.md",
            "# API\n\nAs an adopter's install wrote it: `/acme:analyze` enforces them.\n",
        ),
        (
            "observability-backend.md",
            "# Observability\n\n`/{project}:analyze` enforces them.\n\n## Notes\n\nA rule body may mention `/{project}:review`; the header is what counts.\n",
        ),
    ];

    #[test]
    fn a_review_leaves_out_each_rule_file_whose_header_names_analyze_alone() {
        let tmp = setup_with(HEADERS);
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(
            selected_of(&result),
            vec!["quality-cross.md", "security-backend.md", "team-rules.md"],
            "review keeps a file whose header names review, and one naming neither"
        );
        let notices = result.notices.unwrap();
        for left in [
            "api-backend.md",
            "concurrency-backend.md",
            "observability-backend.md",
        ] {
            assert!(
                notices.iter().any(|n| n
                    == &format!("rule file {left} is judged by analysis alone: its header names the analyze command and not review, so review does not load it")),
                "{left} is named as judged by analysis: {notices:?}"
            );
        }
        assert_eq!(
            notices
                .iter()
                .filter(|n| n.contains("judged by analysis"))
                .count(),
            3,
            "no file review keeps is named as left to analysis: {notices:?}"
        );
    }

    #[test]
    fn an_analysis_loads_every_rule_file_whatever_its_header_names() {
        let tmp = setup_with(HEADERS);
        let result = run(
            &DiscoverRuleFilesArgs {
                all: true,
                ..DiscoverRuleFilesArgs::default()
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(selected_of(&result).len(), HEADERS.len());
        assert!(
            !result
                .notices
                .unwrap()
                .iter()
                .any(|n| n.contains("judged by analysis"))
        );
    }

    #[test]
    fn a_header_counts_a_command_only_by_its_whole_name() {
        // `/{project}:reviewer` names no review command, so the analyze claim
        // stands alone; a header naming neither command is not left to analysis.
        assert!(header_leaves_to_analysis(
            "# X\n\n`/{project}:analyze` and `/{project}:reviewer`.\n"
        ));
        assert!(!header_leaves_to_analysis("# X\n\nNo command named.\n"));
        assert!(!header_leaves_to_analysis(
            "# X\n\n`/{project}:review`'s quality pass.\n"
        ));
    }

    /// The disabled-rule-files filter runs before the header test (spec 020,
    /// AC17): a disabled file whose header gives it to analysis is named as
    /// disabled, with its reason, and neither as judged by analysis alone nor
    /// as a disabled entry stack detection never selected.
    #[test]
    fn a_disabled_file_left_to_analysis_is_named_disabled() {
        let tmp = setup_with(HEADERS);
        let config = tmp.path().join(".ductus");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(
            config.join("config.toml"),
            "[[review.disabled-rule-files]]\nfile = \"concurrency-backend.md\"\nreason = \"No shared state in this project.\"\n",
        )
        .unwrap();
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(!selected_of(&result).contains(&"concurrency-backend.md".to_string()));
        let notices = result.notices.unwrap();
        let named: Vec<&String> = notices
            .iter()
            .filter(|n| n.contains("concurrency-backend.md"))
            .collect();
        assert_eq!(
            named,
            vec![
                "disabled-rule-file: concurrency-backend.md — No shared state in this project. (.ductus/config.toml)"
            ],
            "{notices:?}"
        );
    }

    /// A rule file whose text cannot be read stays in a review's selection
    /// (spec 020, AC17): the header test never drops a file it could not read,
    /// so a read failure is named where the file's rules are listed rather
    /// than turned into a silent omission.
    #[test]
    fn an_unreadable_rule_file_stays_selected() {
        let tmp = setup_with(HEADERS);
        let mut bytes = b"# Concurrency\n\n`/{project}:analyze` enforces them.\n".to_vec();
        bytes.extend_from_slice(&[0xff, 0xfe, b'\n']);
        std::fs::write(
            tmp.path().join("framework/rules/concurrency-backend.md"),
            bytes,
        )
        .unwrap();
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(
            selected_of(&result).contains(&"concurrency-backend.md".to_string()),
            "an unreadable file is not left to analysis"
        );
        assert!(
            !result
                .notices
                .unwrap()
                .iter()
                .any(|n| n.contains("concurrency-backend.md") && n.contains("judged by analysis")),
        );
    }

    #[test]
    fn rejects_unrecognized_detected_surface_member() {
        // The MCP-boundary `detected-surfaces` arg is validated like a config
        // value: an unrecognized member fails fast rather than silently
        // selecting neither surface and dropping that surface's rule files.
        let tmp = setup(THREE, None);
        let err = run(&args(&["Backend"]), tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidSurfacesMember { value } if value == "Backend"),
            "expected InvalidSurfacesMember, got {err:?}"
        );
    }

    #[test]
    fn unset_surfaces_no_detection_loads_all_recognized() {
        let tmp = setup(THREE, None);
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(
            selected_of(&result),
            vec![
                "accessibility-frontend.md",
                "quality-cross.md",
                "security-backend.md"
            ]
        );
        assert_eq!(result.rules_dir, "framework/rules");
        assert_eq!(
            result.notices.as_deref().unwrap(),
            vec![
                "loading rule files: accessibility-frontend.md, quality-cross.md, security-backend.md"
            ]
        );
    }

    #[test]
    fn surfaces_backend_keeps_backend_and_cross_drops_frontend() {
        let tmp = setup(THREE, Some("[rules]\nsurfaces = [\"backend\"]\n"));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(
            selected_of(&result),
            vec!["quality-cross.md", "security-backend.md"]
        );
    }

    #[test]
    fn empty_surfaces_is_cross_only() {
        let tmp = setup(THREE, Some("[rules]\nsurfaces = []\n"));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(selected_of(&result), vec!["quality-cross.md"]);
    }

    #[test]
    fn unset_surfaces_falls_back_to_detected_stack() {
        let tmp = setup(THREE, None);
        let result = run(&args(&["frontend"]), tmp.path()).unwrap();
        assert_eq!(
            selected_of(&result),
            vec!["accessibility-frontend.md", "quality-cross.md"]
        );
    }

    #[test]
    fn config_surfaces_override_detected_stack() {
        // Config wins even when a detected stack is supplied.
        let tmp = setup(THREE, Some("[rules]\nsurfaces = [\"backend\"]\n"));
        let result = run(&args(&["frontend"]), tmp.path()).unwrap();
        assert_eq!(
            selected_of(&result),
            vec!["quality-cross.md", "security-backend.md"]
        );
    }

    #[test]
    fn unrecognized_member_fails_fast() {
        let tmp = setup(THREE, Some("[rules]\nsurfaces = [\"fullstack\"]\n"));
        let err = run(&args(&[]), tmp.path()).unwrap_err();
        match err {
            PrimitiveError::InvalidSurfacesMember { value } => assert_eq!(value, "fullstack"),
            other => panic!("expected InvalidSurfacesMember, got {other:?}"),
        }
    }

    #[test]
    fn mixed_valid_and_invalid_members_fail_on_the_invalid_one() {
        let tmp = setup(
            THREE,
            Some("[rules]\nsurfaces = [\"backend\", \"fullstack\"]\n"),
        );
        let err = run(&args(&[]), tmp.path()).unwrap_err();
        assert!(matches!(
            err,
            PrimitiveError::InvalidSurfacesMember { value } if value == "fullstack"
        ));
    }

    #[test]
    fn cross_is_not_a_selectable_surface() {
        let tmp = setup(THREE, Some("[rules]\nsurfaces = [\"cross\"]\n"));
        let err = run(&args(&[]), tmp.path()).unwrap_err();
        assert!(matches!(
            err,
            PrimitiveError::InvalidSurfacesMember { value } if value == "cross"
        ));
    }

    #[test]
    fn non_list_surfaces_is_a_type_error() {
        let tmp = setup(THREE, Some("[rules]\nsurfaces = \"backend\"\n"));
        let err = run(&args(&[]), tmp.path()).unwrap_err();
        match err {
            PrimitiveError::InvalidSurfacesType { got } => assert_eq!(got, "a string"),
            other => panic!("expected InvalidSurfacesType, got {other:?}"),
        }
    }

    #[test]
    fn unrecognized_suffix_loads_for_all_stacks_with_warning() {
        let tmp = setup(&["security-backend.md", "internal-notes.md"], None);
        let result = run(&args(&["backend"]), tmp.path()).unwrap();
        assert!(selected_of(&result).contains(&"internal-notes.md".to_string()));
        assert_eq!(
            result.notices.as_deref().unwrap()[0],
            "rule file internal-notes.md has unrecognized suffix — loading for all stacks; rename to -backend.md, -frontend.md, or -cross.md"
        );
    }

    #[test]
    fn disabled_rule_file_drops_selected_file_with_notice() {
        let toml = "[[review.disabled-rule-files]]\nfile = \"accessibility-frontend.md\"\nreason = \"Internal admin UI; not yet adopting WCAG AA.\"\n";
        let tmp = setup(THREE, Some(toml));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(!selected_of(&result).contains(&"accessibility-frontend.md".to_string()));
        assert!(result.notices.as_deref().unwrap().contains(
            &"disabled-rule-file: accessibility-frontend.md — Internal admin UI; not yet adopting WCAG AA. (.govern.toml)".to_string()
        ));
    }

    #[test]
    fn disabled_notice_names_new_layout_config() {
        // Same drop, config under `.ductus/config.toml` — the provenance
        // tag names the resolved file, not a hardcoded legacy literal.
        let toml = "[[review.disabled-rule-files]]\nfile = \"accessibility-frontend.md\"\nreason = \"Internal admin UI; not yet adopting WCAG AA.\"\n";
        let tmp = setup(THREE, None);
        let cfg_dir = tmp.path().join(".ductus");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::write(cfg_dir.join("config.toml"), toml).unwrap();
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(result.notices.as_deref().unwrap().contains(
            &"disabled-rule-file: accessibility-frontend.md — Internal admin UI; not yet adopting WCAG AA. (.ductus/config.toml)".to_string()
        ));
    }

    #[test]
    fn disabled_rule_file_non_selected_is_a_no_op_notice() {
        // Backend-only selection; disabling a frontend file that isn't selected.
        let toml = "[rules]\nsurfaces = [\"backend\"]\n\n[[review.disabled-rule-files]]\nfile = \"accessibility-frontend.md\"\nreason = \"Not adopting WCAG AA on this surface yet.\"\n";
        let tmp = setup(THREE, Some(toml));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(result.notices.as_deref().unwrap().contains(
            &"disabled-rule-file (no-op): accessibility-frontend.md not selected by stack detection".to_string()
        ));
    }

    #[test]
    fn disabled_rule_file_unknown_warns() {
        let toml = "[[review.disabled-rule-files]]\nfile = \"nonexistent-cross.md\"\nreason = \"This file was renamed or moved elsewhere.\"\n";
        let tmp = setup(THREE, Some(toml));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(result.notices.as_deref().unwrap().contains(
            &"unknown disabled-rule-file: nonexistent-cross.md (no such file in the rule-file directory)".to_string()
        ));
    }

    /// The error a malformed disabled entry halts with: its index, the
    /// problem it names, and the rendered message.
    fn malformed(toml: &str) -> (usize, String, String) {
        let tmp = setup(THREE, Some(toml));
        let err = run(&args(&[]), tmp.path()).unwrap_err();
        let message = err.to_string();
        let PrimitiveError::InvalidDisabledRuleFile {
            path,
            index,
            problem,
        } = err
        else {
            panic!("expected InvalidDisabledRuleFile, got {err:?}");
        };
        assert!(path.ends_with(".govern.toml"), "{}", path.display());
        (index, problem, message)
    }

    #[test]
    fn every_malformed_entry_halts_naming_its_index_and_field() {
        // Each shape fails fast (CFG-ENV-008) rather than being skipped: a
        // skipped entry would leave the file enforced, or unenforced after a
        // later fix, with nothing to say which.
        for (entry, problem) in [
            (
                "\"quality-cross.md\"",
                "the entry is a string (\"quality-cross.md\"), not a table",
            ),
            (
                "{ reason = \"Not adopting this file yet, see PROJ-1.\" }",
                "`file` is missing",
            ),
            (
                "{ file = 5, reason = \"Not adopting this file yet, see PROJ-1.\" }",
                "`file` is an integer (5), not a string",
            ),
            ("{ file = \"quality-cross.md\" }", "`reason` is missing"),
            (
                "{ file = \"quality-cross.md\", reason = true }",
                "`reason` is a boolean (true), not a string",
            ),
            (
                "{ file = \"quality-cross.md\", reason = \"  too short     \" }",
                "`reason` \"  too short     \" is 9 characters once trimmed, under the minimum of 16",
            ),
        ] {
            let toml = format!("[review]\ndisabled-rule-files = [{entry}]\n");
            let (index, found, message) = malformed(&toml);
            assert_eq!(index, 0, "{entry}");
            assert_eq!(found, problem, "{entry}");
            assert!(
                message.starts_with("invalid [[review.disabled-rule-files]] entry [0] in "),
                "{message}"
            );
            assert!(message.contains(problem), "{message}");
            assert!(message.contains("at least 16 characters"), "{message}");
        }
    }

    #[test]
    fn a_malformed_entry_halts_after_well_formed_ones() {
        // The second entry is malformed; the first, valid, entry is not
        // applied, because the run halts before any rule file is selected.
        let toml = "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"First entry, this one is fine.\"\n\n[[review.disabled-rule-files]]\nfile = \"security-backend.md\"\nreason = \"short\"\n";
        let (index, problem, _) = malformed(toml);
        assert_eq!(index, 1);
        assert!(problem.starts_with("`reason` \"short\""), "{problem}");
    }

    #[test]
    fn a_malformed_entry_halts_with_no_rule_directory() {
        // Validation does not wait for a rule file to select.
        let tmp = TempDir::new().unwrap();
        std::fs::write(
            tmp.path().join(".govern.toml"),
            "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\n",
        )
        .unwrap();
        let err = run(&args(&[]), tmp.path()).unwrap_err();
        assert!(
            matches!(
                err,
                PrimitiveError::InvalidDisabledRuleFile { index: 0, .. }
            ),
            "{err:?}"
        );
    }

    /// With no rule-file directory an analysis judges and disables nothing, so
    /// neither the primitive under `all` nor the readers behind `write-analysis`
    /// and the exec walk say anything of a well-formed entry (spec 025, AC10).
    #[test]
    fn with_no_rule_directory_an_analysis_says_nothing_of_the_entries() {
        let tmp = TempDir::new().unwrap();
        std::fs::write(
            tmp.path().join(".govern.toml"),
            "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\n\
             reason = \"Not adopting it yet, by design.\"\n\
             [[review.disabled-rules]]\nrule = \"QUAL-TEST-001\"\n\
             reason = \"Not adopting it yet, by design.\"\n",
        )
        .unwrap();
        let all = run(
            &DiscoverRuleFilesArgs {
                all: true,
                ..args(&[])
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(all.notices.as_deref().unwrap(), ["loading rule files: "]);
        assert_eq!(all.disabled_rules_count, 0);
        let disabled = disabled_set(tmp.path()).unwrap();
        assert!(
            disabled.files.is_empty() && disabled.rules.is_empty() && disabled.notices.is_empty(),
            "{disabled:?}"
        );
    }

    /// Rule files for the per-rule entries (spec 025, AC11): a MUST rule, a
    /// deprecated SHOULD rule and its SHOULD successor in a cross file, a rule
    /// in a frontend file, and two in a backend file, one of them in the
    /// category an entry names by prefix alone.
    const PER_RULE: &[(&str, &str)] = &[
        (
            "quality-cross.md",
            "# Quality\n\n### QUAL-TEST-001\n\n> A test MUST fail without its behavior.\n\n\
             **Verification:** Read each test.\n\n### QUAL-TEST-002\n\n\
             **DEPRECATED in v0.50.0:** superseded by QUAL-TEST-003; removal in v0.60.0.\n\n\
             > A test SHOULD be small.\n\n**Verification:** Every case is handed to QUAL-TEST-003.\n\n\
             ### QUAL-TEST-003\n\n> A test SHOULD name the behavior it holds.\n",
        ),
        (
            "accessibility-frontend.md",
            "# Accessibility\n\n### FE-A11Y-001\n\n> An image MUST carry alt text.\n",
        ),
        (
            "security-backend.md",
            "# Security\n\n### BE-AUTHN-001\n\n> A session MUST expire.\n\n\
             ### BE-METRIC-001\n\n> A service SHOULD expose RED metrics.\n",
        ),
    ];

    /// A project holding [`PER_RULE`] and `config` as `.ductus/config.toml`.
    fn per_rule(config: &str) -> TempDir {
        let tmp = setup_with(PER_RULE);
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(tmp.path().join(".ductus/config.toml"), config).unwrap();
        tmp
    }

    /// `all`, with the rules listed.
    fn analysis() -> DiscoverRuleFilesArgs {
        DiscoverRuleFilesArgs {
            all: true,
            rules: true,
            ..args(&[])
        }
    }

    /// Spec 025, AC11, AC14 and AC16: an entry disables its rule alone,
    /// whatever its tier, a deprecated rule as any other with its successor
    /// still judged, at a review and an analysis alike, with a notice naming
    /// the rule and its reason, its whitespace collapsed; every other rule of
    /// the file, and the file, stay judged, and the rule is still read, so a
    /// citation of it resolves (AC17). With no entry, nothing is disabled.
    #[test]
    fn a_rule_entry_disables_its_rule_alone_with_its_notice() {
        let tmp = per_rule(
            "[[review.disabled-rules]]\nrule = \"QUAL-TEST-001\"\n\
             reason = \"\"\"\nNo mutation tooling\n    in this   repository yet.\n\"\"\"\n\
             [[review.disabled-rules]]\nrule = \"QUAL-TEST-002\"\n\
             reason = \"Deprecated; its successor stands.\"\n",
        );
        let notice = "disabled-rule: QUAL-TEST-001 — No mutation tooling in this repository yet. (.ductus/config.toml)";
        let deprecated = "disabled-rule: QUAL-TEST-002 — Deprecated; its successor stands. (.ductus/config.toml)";
        for call in [args(&[]), analysis()] {
            let result = run(&call, tmp.path()).unwrap();
            assert_eq!(result.disabled_rules, ["QUAL-TEST-001", "QUAL-TEST-002"]);
            assert_eq!(result.disabled_rules_count, 2);
            let notices = result.notices.clone().unwrap();
            let at = |line: &str| notices.iter().position(|n| n == line);
            assert!(
                at(notice).is_some() && at(deprecated).is_some(),
                "{notices:?}"
            );
            assert_eq!(
                at(deprecated).unwrap() + 2,
                notices.len(),
                "the rule notices come just before the closing line: {notices:?}"
            );
            assert!(selected_of(&result).contains(&"quality-cross.md".to_string()));
            assert!(
                result.disabled.iter().flatten().next().is_none(),
                "{result:?}"
            );
        }
        let listed = run(&analysis(), tmp.path()).unwrap();
        let quality = listed
            .rule_files
            .unwrap()
            .into_iter()
            .find(|file| file.file.ends_with("quality-cross.md"))
            .unwrap();
        let ids: Vec<&str> = quality.rules.iter().map(|rule| rule.id.as_str()).collect();
        assert_eq!(ids, ["QUAL-TEST-001", "QUAL-TEST-002", "QUAL-TEST-003"]);
        let disabled = disabled_set(tmp.path()).unwrap();
        assert_eq!(disabled.rules, ["QUAL-TEST-001", "QUAL-TEST-002"]);
        assert!(disabled.files.is_empty(), "{disabled:?}");
        assert_eq!(disabled.notices, [notice, deprecated]);

        let none = per_rule("");
        for call in [args(&[]), analysis()] {
            let result = run(&call, none.path()).unwrap();
            let value = serde_json::to_value(&result).unwrap();
            assert!(
                value.get("disabled-rules").is_none()
                    && value.get("disabled-rules-count").is_none(),
                "{value}"
            );
        }
        assert_eq!(disabled_set(none.path()).unwrap().rules, [] as [String; 0]);
    }

    /// Spec 025, AC14 and AC15: a rule no file defines, a category prefix
    /// among them, warns and changes nothing; a repeated entry warns and only
    /// the first applies; and an entry whose rule only files the run does
    /// not judge define is a no-op, at a review for a file stack detection
    /// left out and in both for a disabled file. The key itself is no unknown
    /// config key.
    #[test]
    fn unknown_duplicate_and_no_op_rule_entries_each_get_their_notice() {
        let reason = "reason = \"Standing this one down for now.\"\n";
        let tmp = per_rule(&format!(
            "[rules]\nsurfaces = [\"backend\"]\n\n\
             [[review.disabled-rule-files]]\nfile = \"security-backend.md\"\n{reason}\
             [[review.disabled-rules]]\nrule = \"BE-METRIC\"\n{reason}\
             [[review.disabled-rules]]\nrule = \"QUAL-TEST-003\"\n{reason}\
             [[review.disabled-rules]]\nrule = \"QUAL-TEST-003\"\n{reason}\
             [[review.disabled-rules]]\nrule = \"FE-A11Y-001\"\n{reason}\
             [[review.disabled-rules]]\nrule = \"BE-AUTHN-001\"\n{reason}"
        ));
        let review = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(
            review.notices.as_deref().unwrap(),
            [
                "disabled-rule-file: security-backend.md — Standing this one down for now. (.ductus/config.toml)",
                "unknown disabled-rule: BE-METRIC (no rule file in the rule-file directory defines it)",
                "disabled-rule: QUAL-TEST-003 — Standing this one down for now. (.ductus/config.toml)",
                "duplicate disabled-rule: QUAL-TEST-003 — entry [2] ignored",
                "disabled-rule (no-op): FE-A11Y-001 — accessibility-frontend.md is not judged by this run",
                "disabled-rule (no-op): BE-AUTHN-001 — security-backend.md is not judged by this run",
                "loading rule files: quality-cross.md",
            ]
        );
        assert_eq!(review.disabled_rules, ["QUAL-TEST-003"]);

        // An analysis judges the frontend file, so its rule is disabled there.
        let all = run(&analysis(), tmp.path()).unwrap();
        assert_eq!(all.disabled_rules, ["FE-A11Y-001", "QUAL-TEST-003"]);
        let notices = all.notices.unwrap();
        assert!(
            notices.contains(
                &"disabled-rule (no-op): BE-AUTHN-001 — security-backend.md is not judged by this run"
                    .to_string()
            ),
            "{notices:?}"
        );
        assert!(
            notices.contains(
                &"disabled-rule: FE-A11Y-001 — Standing this one down for now. (.ductus/config.toml)"
                    .to_string()
            ),
            "{notices:?}"
        );
        assert_eq!(
            disabled_set(tmp.path()).unwrap().rules,
            ["FE-A11Y-001", "QUAL-TEST-003"]
        );
    }

    /// A rule file that cannot be read is named in an unknown rule's
    /// warning, since a rule it might define was not looked for
    /// (`QUAL-CLAIM-001`); with every file read, the warning names none.
    #[test]
    fn an_unreadable_rule_file_is_named_in_the_unknown_warning() {
        let tmp = per_rule(
            "[[review.disabled-rules]]\nrule = \"TEAM-RULE-001\"\n\
             reason = \"Not adopting it yet, by design.\"\n",
        );
        let plain = run(&analysis(), tmp.path()).unwrap();
        assert!(
            plain.notices.unwrap().contains(
                &"unknown disabled-rule: TEAM-RULE-001 (no rule file in the rule-file directory defines it)"
                    .to_string()
            )
        );
        std::fs::write(
            tmp.path().join("framework/rules/team-cross.md"),
            [0xff, 0xfe],
        )
        .unwrap();
        let result = run(&analysis(), tmp.path()).unwrap();
        assert!(
            result.notices.unwrap().contains(
                &"unknown disabled-rule: TEAM-RULE-001 (no readable rule file in the rule-file directory defines it; team-cross.md could not be read)"
                    .to_string()
            )
        );
        assert_eq!(result.disabled_rules, [] as [String; 0]);
    }

    /// Spec 025, AC13: each malformed shape halts a review, an analysis and
    /// the derivation every other reader shares, before any rule file is
    /// selected or a rule directory listed, naming the entry's index and the
    /// field (`CFG-ENV-008`).
    #[test]
    fn every_malformed_rule_entry_halts_naming_its_index_and_field() {
        let well_formed = "{ rule = \"QUAL-TEST-001\", reason = \"Not adopting this rule yet.\" }";
        for (entry, problem) in [
            (
                "\"QUAL-TEST-001\"",
                "the entry is a string (\"QUAL-TEST-001\"), not a table",
            ),
            (
                "{ reason = \"Not adopting this rule yet, see PROJ-1.\" }",
                "`rule` is missing",
            ),
            (
                "{ rule = 5, reason = \"Not adopting this rule yet, see PROJ-1.\" }",
                "`rule` is an integer (5), not a string",
            ),
            ("{ rule = \"QUAL-TEST-001\" }", "`reason` is missing"),
            (
                "{ rule = \"QUAL-TEST-001\", reason = true }",
                "`reason` is a boolean (true), not a string",
            ),
            (
                "{ rule = \"QUAL-TEST-001\", reason = \"  too short     \" }",
                "`reason` \"  too short     \" is 9 characters once trimmed, under the minimum of 16",
            ),
        ] {
            let config = format!("[review]\ndisabled-rules = [{well_formed}, {entry}]\n");
            let with_rules = per_rule(&config);
            let without = TempDir::new().unwrap();
            std::fs::write(without.path().join(".govern.toml"), &config).unwrap();
            for (repo, call) in [
                (with_rules.path(), args(&[])),
                (with_rules.path(), analysis()),
                (without.path(), args(&[])),
            ] {
                let err = run(&call, repo).unwrap_err();
                let message = err.to_string();
                let PrimitiveError::InvalidDisabledRule {
                    index,
                    problem: found,
                    ..
                } = err
                else {
                    panic!("expected InvalidDisabledRule, got {err:?}");
                };
                assert_eq!((index, found.as_str()), (1, problem), "{entry}");
                assert!(
                    message.starts_with("invalid [[review.disabled-rules]] entry [1] in "),
                    "{message}"
                );
                assert!(message.contains("a `rule` naming one rule ID"), "{message}");
            }
            assert!(
                matches!(
                    disabled_set(with_rules.path()),
                    Err(PrimitiveError::InvalidDisabledRule { index: 1, .. })
                ),
                "{entry}"
            );
        }
    }

    /// Past the read size `disabled-rules` moves to the file, its count
    /// inline, since it grows with the config (`BE-PAYLOAD-001`).
    #[test]
    fn past_the_read_size_disabled_rules_moves_to_the_file() {
        use std::fmt::Write as _;
        let ids: Vec<String> = (0..150).map(|n| format!("TEAM-RULE-{n:03}")).collect();
        let body = ids.iter().fold(String::from("# Team\n"), |mut text, id| {
            let _ = write!(text, "\n### {id}\n\n> A spec MUST say so.\n");
            text
        });
        let tmp = setup_with(&[("team-cross.md", &body)]);
        let entries = ids.iter().fold(String::new(), |mut toml, id| {
            let _ = write!(
                toml,
                "\n[[review.disabled-rules]]\nrule = \"{id}\"\nreason = \"Not adopting this one yet.\"\n"
            );
            toml
        });
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            format!("[artifacts]\nread-size-bytes = 2000\n{entries}"),
        )
        .unwrap();
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        assert!(
            result.disabled_rules.is_empty(),
            "disabled-rules stayed inline"
        );
        assert_eq!(result.disabled_rules_count, 150);
        let size = serde_json::to_vec(&result).unwrap().len();
        assert!(size <= 2000, "{size} bytes");
        let file = result.lists_file.clone().unwrap();
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        assert_eq!(lists["disabled-rules"].as_array().unwrap().len(), 150);
        assert_eq!(lists["disabled-rules"][0], "TEAM-RULE-000");
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "discover-rule-files",
            &serde_json::to_value(&result).unwrap(),
            &lists,
        );
    }

    #[test]
    fn a_short_reason_is_named_on_one_line() {
        // TOML renders a string holding a newline as a multi-line string,
        // raw newlines and all; the problem flattens it.
        let (_, problem, message) = malformed(
            "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"a\\nb\"\n",
        );
        assert!(
            problem.contains("a b") && !problem.contains('\n'),
            "{problem:?}"
        );
        assert!(!message.contains('\n'), "{message:?}");
    }

    #[test]
    fn a_non_ascii_reason_is_shown_as_written() {
        let (_, problem, _) = malformed(
            "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"हिन्दी कारण\"\n",
        );
        assert!(
            problem.starts_with("`reason` \"हिन्दी कारण\" is "),
            "{problem}"
        );
    }

    #[test]
    fn notices_render_config_values_on_one_line() {
        // A newline in `file` would forge a notice line, and an escape
        // sequence in `reason` would restyle the terminal (BE-INPUT-011).
        let toml = "[[review.disabled-rule-files]]\nfile = \"nope.md\\nloading rule files: (forged)\"\nreason = \"Renamed upstream, see PROJ-1.\"\n\n[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"\\u001b[31mNot adopting this file yet\"\n";
        let tmp = setup(THREE, Some(toml));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(
            result.notices.as_deref().unwrap().len(),
            3,
            "{:?}",
            result.notices.as_deref().unwrap()
        );
        assert_eq!(
            result.notices.as_deref().unwrap()[0],
            "unknown disabled-rule-file: nope.md loading rule files: (forged) (no such file in the rule-file directory)"
        );
        assert!(
            result.notices.as_deref().unwrap()[1]
                .starts_with("disabled-rule-file: quality-cross.md — "),
            "{:?}",
            result.notices.as_deref().unwrap()[1]
        );
        for notice in result.notices.as_deref().unwrap() {
            assert!(
                !notice.contains('\n') && !notice.contains('\u{1b}'),
                "{notice:?}"
            );
        }
    }

    #[test]
    fn an_adopter_field_on_an_entry_is_accepted() {
        // The open-schema rule: a field an adopter adds, such as an approval,
        // is neither an error nor a reason to skip the entry.
        let toml = "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"Not adopting this file yet, PROJ-1.\"\napproved-by = \"ops@example.com\"\n";
        let tmp = setup(THREE, Some(toml));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(!selected_of(&result).contains(&"quality-cross.md".to_string()));
        // Reported as informational all the same (spec 019).
        assert_eq!(
            result.notices.as_deref().unwrap()[0],
            "unknown config key: [[review.disabled-rule-files]] entry [0] approved-by (.govern.toml) — this version of ductus does not read it"
        );
    }

    #[test]
    fn a_mistyped_key_is_named_ahead_of_the_other_notices() {
        // `surface` for `surfaces` would otherwise be dropped, and the
        // selection fall back to stack detection without a word (spec 019).
        let toml = "[rules]\nsurface = [\"backend\"]\n[review]\ndisabled-rule-file = \"x\"\ntech-stack-verified = true\n[paths]\nroot = \"x\"\n";
        let tmp = setup(THREE, Some(toml));
        let result = run(&args(&["frontend"]), tmp.path()).unwrap();
        assert_eq!(
            result.notices.as_deref().unwrap(),
            [
                "unknown config key: [rules] surface (.govern.toml) — this version of ductus does not read it",
                "unknown config key: [review] disabled-rule-file (.govern.toml) — this version of ductus does not read it",
                "loading rule files: accessibility-frontend.md, quality-cross.md",
            ]
        );
    }

    #[test]
    fn the_registry_recognizes_every_key_this_reader_reads() {
        use crate::schema::config_keys::{fields_of, unrecognized};
        assert_eq!(
            unrecognized(&[], fields_of::<DuctusToml>()),
            [] as [String; 0]
        );
        assert_eq!(
            unrecognized(&["rules"], fields_of::<RulesSection>()),
            [] as [String; 0]
        );
        assert_eq!(
            unrecognized(&["review"], fields_of::<ReviewSection>()),
            [] as [String; 0]
        );
        assert_eq!(
            unrecognized(&["review", "disabled-rule-files"], &[FILE, REASON]),
            [] as [String; 0]
        );
        assert_eq!(
            unrecognized(&["review", "disabled-rules"], &[RULE, REASON]),
            [] as [String; 0]
        );
    }

    #[test]
    fn the_reason_length_counts_codepoints_not_bytes() {
        // Eight codepoints in twenty-four bytes is under the minimum, which a
        // byte count would accept.
        let (_, problem, _) = malformed(
            "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"対応は第三四半期\"\n",
        );
        assert!(problem.contains("is 8 characters"), "{problem}");
        // Sixteen codepoints in forty-eight bytes meets it.
        let toml = "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"アクセシビリティ対応は第三四半期\"\n";
        let tmp = setup(THREE, Some(toml));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(!selected_of(&result).contains(&"quality-cross.md".to_string()));
    }

    #[test]
    fn duplicate_disabled_rule_file_first_applies_rest_warn() {
        let toml = "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"First entry, this one applies.\"\n\n[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"Second entry, should be ignored.\"\n";
        let tmp = setup(THREE, Some(toml));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(!selected_of(&result).contains(&"quality-cross.md".to_string()));
        assert!(result.notices.as_deref().unwrap().contains(
            &"duplicate disabled-rule-file: quality-cross.md — entry [1] ignored".to_string()
        ));
    }

    #[test]
    fn reason_whitespace_is_collapsed_in_the_notice() {
        let toml = "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"\"\"\nInternal admin UI;\nnot adopting WCAG AA yet.\n\"\"\"\n";
        let tmp = setup(THREE, Some(toml));
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert!(result.notices.as_deref().unwrap().contains(
            &"disabled-rule-file: quality-cross.md — Internal admin UI; not adopting WCAG AA yet. (.govern.toml)".to_string()
        ));
    }

    #[test]
    fn notice_ordering_unrecognized_then_disabled_then_loading() {
        let toml = "[[review.disabled-rule-files]]\nfile = \"security-backend.md\"\nreason = \"Backend rules disabled for this probe.\"\n";
        let tmp = setup(&["security-backend.md", "internal-notes.md"], Some(toml));
        let result = run(&args(&["backend"]), tmp.path()).unwrap();
        assert_eq!(result.notices.as_deref().unwrap().len(), 3);
        assert!(
            result.notices.as_deref().unwrap()[0]
                .starts_with("rule file internal-notes.md has unrecognized suffix")
        );
        assert!(
            result.notices.as_deref().unwrap()[1]
                .starts_with("disabled-rule-file: security-backend.md")
        );
        assert!(result.notices.as_deref().unwrap()[2].starts_with("loading rule files:"));
    }

    #[test]
    fn adopter_layout_uses_specs_rules_directory() {
        let tmp = TempDir::new().unwrap();
        let rules = tmp.path().join("specs/rules");
        std::fs::create_dir_all(&rules).unwrap();
        std::fs::write(rules.join("quality-cross.md"), "# rule\n").unwrap();
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(result.rules_dir, "specs/rules");
        assert_eq!(selected_of(&result), vec!["quality-cross.md"]);
    }

    #[test]
    fn no_rule_directory_yields_empty_selection() {
        let tmp = TempDir::new().unwrap();
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(result.rules_dir, "");
        assert_eq!(selected_of(&result), [] as [String; 0]);
        assert_eq!(
            result.notices.as_deref().unwrap(),
            vec!["loading rule files: "]
        );
    }

    #[test]
    fn malformed_ductus_toml_is_operational_error() {
        let tmp = setup(THREE, Some("[[review.broken\n"));
        let err = run(&args(&[]), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::Toml { .. }));
    }

    /// Three rules: a MUST with a Verification, one with no tier, and a SHOULD.
    const RULES: &str = "# Rules\n\n### QUAL-TEST-001\n\n> A test MUST fail without its behavior.\n\n\
                         **Verification:** Read each test.\n\n### QUAL-TEST-002\n\n> Prefer small tests.\n\n\
                         ### QUAL-TEST-003\n\n> A test SHOULD name the behavior it holds.\n";

    fn with_rules(args: DiscoverRuleFilesArgs) -> DiscoverRuleFilesArgs {
        DiscoverRuleFilesArgs {
            rules: true,
            ..args
        }
    }

    /// Scenario `rules-load-without-shell-reads`: with `rules`, each selected
    /// file's rules come back, ID, tier and Statement, and the Verification
    /// only with `verification`. Without `rules` no rule is listed, and the
    /// result is still bounded, since its `notices` grow with the config's
    /// unknown keys (022 task 32).
    #[test]
    fn rules_lists_each_selected_files_rules() {
        let tmp = setup(&["quality-cross.md"], None);
        std::fs::write(tmp.path().join("framework/rules/quality-cross.md"), RULES).unwrap();

        let plain = run(&args(&[]), tmp.path()).unwrap();
        let value = serde_json::to_value(&plain).unwrap();
        assert!(
            value.get("rule-files").is_none() && value.get("rule-files-count").is_none(),
            "{value}"
        );
        assert_eq!(value["form"], "inline", "{value}");
        assert_eq!(value["notices-count"], 1, "{value}");

        let result = run(&with_rules(args(&[])), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::Inline);
        assert_eq!(result.rule_files_count, Some(1));
        let files = result.rule_files.unwrap();
        assert_eq!(files[0].file, "framework/rules/quality-cross.md");
        let rules = &files[0].rules;
        assert_eq!(rules.len(), 3);
        assert_eq!(rules[0].id, "QUAL-TEST-001");
        assert_eq!(rules[0].heading, "### QUAL-TEST-001");
        assert_eq!(rules[0].tier.as_deref(), Some("must"));
        assert_eq!(rules[0].statement, "A test MUST fail without its behavior.");
        assert_eq!(
            rules[0].verification, None,
            "no Verification without the flag"
        );
        assert_eq!(
            rules[1].tier, None,
            "a Statement with no keyword has no tier"
        );
        assert_eq!(
            rules[2].tier.as_deref(),
            Some("should"),
            "a SHOULD Statement is should-tier"
        );
        assert_eq!(
            files[0].other_headings, None,
            "no other headings without `all`"
        );

        let verified = run(
            &DiscoverRuleFilesArgs {
                verification: true,
                ..with_rules(args(&[]))
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(
            verified.rule_files.unwrap()[0].rules[0]
                .verification
                .as_deref(),
            Some("Read each test.")
        );
    }

    /// `all` selects every file in the directory, past `[rules] surfaces` and
    /// the disabled-rule-files filter, as analyze reads them, while naming the
    /// disabled file in `disabled` and its notice and leaving it out of the
    /// closing line, which names what an analysis judges (spec 025, AC10).
    #[test]
    fn all_selects_every_file_past_surfaces_and_the_disabled_filter() {
        let toml = "[rules]\nsurfaces = [\"backend\"]\n\n[[review.disabled-rule-files]]\n\
                    file = \"security-backend.md\"\nreason = \"Not adopting it on this surface yet.\"\n";
        let tmp = setup(THREE, Some(toml));
        let review = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(selected_of(&review), vec!["quality-cross.md"]);
        let all = run(
            &DiscoverRuleFilesArgs {
                all: true,
                ..args(&[])
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(
            selected_of(&all),
            vec![
                "accessibility-frontend.md",
                "quality-cross.md",
                "security-backend.md"
            ]
        );
        assert_eq!(
            all.disabled.as_deref(),
            Some(&["security-backend.md".to_string()][..])
        );
        assert_eq!(all.disabled_count, Some(1));
        assert_eq!(
            all.notices.as_deref().unwrap(),
            [
                "disabled-rule-file: security-backend.md — Not adopting it on this surface yet. (.govern.toml)",
                "loading rule files: accessibility-frontend.md, quality-cross.md"
            ]
        );
        // Without the entry nothing is disabled and every file is judged.
        let tmp = setup(THREE, Some("[rules]\nsurfaces = [\"backend\"]\n"));
        let all = run(
            &DiscoverRuleFilesArgs {
                all: true,
                ..args(&[])
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(all.disabled.as_deref(), Some(&[] as &[String]));
        assert_eq!(
            all.notices.as_deref().unwrap().last().unwrap(),
            "loading rule files: accessibility-frontend.md, quality-cross.md, security-backend.md"
        );
        // A review's call carries no `disabled` list.
        assert_eq!(run(&args(&[]), tmp.path()).unwrap().disabled, None);
    }

    /// A `*.md` entry that is no regular file is named in a notice rather than
    /// dropped, so a rule file never examined does not read as one that does
    /// not exist (`QUAL-CLAIM-001`).
    #[cfg(unix)]
    #[test]
    fn a_rule_entry_that_is_no_regular_file_is_named() {
        let tmp = setup(&["quality-cross.md"], None);
        std::fs::write(tmp.path().join("elsewhere.md"), RULES).unwrap();
        std::os::unix::fs::symlink(
            tmp.path().join("elsewhere.md"),
            tmp.path().join("framework/rules/linked-cross.md"),
        )
        .unwrap();
        let all = run(
            &DiscoverRuleFilesArgs {
                all: true,
                ..args(&[])
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(selected_of(&all), vec!["quality-cross.md"]);
        assert!(
            all.notices.as_deref().unwrap().iter().any(|notice| notice
                == "rule file linked-cross.md is not a regular file — not loaded; replace it with the file itself"),
            "{:?}",
            all.notices.as_deref().unwrap()
        );
    }

    /// Under `all` each file also lists the headings that open no rule, a
    /// malformed rule heading among them, since the parser sees no rule there
    /// and analyze's integrity checks must (spec 080's plan).
    #[test]
    fn all_lists_each_files_headings_that_open_no_rule() {
        let tmp = setup(&["quality-cross.md"], None);
        std::fs::write(
            tmp.path().join("framework/rules/quality-cross.md"),
            format!(
                "{RULES}\n## Testing\n\n### qual-test-004\n  \n> Lowercase.\n\n\
                 **Verification:** Read it.\n\n   \n"
            ),
        )
        .unwrap();
        let result = run(
            &DiscoverRuleFilesArgs {
                all: true,
                ..with_rules(args(&[]))
            },
            tmp.path(),
        )
        .unwrap();
        let files = result.rule_files.unwrap();
        let others: Vec<(usize, &str, &str)> = files[0]
            .other_headings
            .as_ref()
            .unwrap()
            .iter()
            .map(|h| (h.line, h.heading.as_str(), h.body.as_str()))
            .collect();
        // Each heading carries the lines under it up to the next heading,
        // blank lines at either end dropped, so the malformed rule's
        // Statement and Verification can be judged without reading the file.
        assert_eq!(
            others,
            [
                (1, "# Rules", ""),
                (17, "## Testing", ""),
                (
                    19,
                    "### qual-test-004",
                    "> Lowercase.\n\n**Verification:** Read it."
                )
            ]
        );
        assert_eq!(files[0].rules.len(), 3, "the malformed heading is no rule");
    }

    /// Under `all`, `[rules] surfaces` selects nothing, so a malformed value
    /// halts review's call but not analyze's; a malformed disabled entry halts
    /// both, since the entries stand a file down from an analysis's judging
    /// too (spec 025, AC10; `CFG-ENV-008`).
    #[test]
    fn all_validates_the_disabled_entries_and_not_the_surfaces() {
        let all = DiscoverRuleFilesArgs {
            all: true,
            ..args(&[])
        };
        let tmp = setup(THREE, Some("[rules]\nsurfaces = [\"middle\"]\n"));
        assert!(run(&args(&[]), tmp.path()).is_err());
        assert_eq!(selected_of(&run(&all, tmp.path()).unwrap()).len(), 3);

        let tmp = setup(
            THREE,
            Some("[[review.disabled-rule-files]]\nfile = \"x.md\"\n"),
        );
        for call in [args(&[]), all] {
            let err = run(&call, tmp.path()).unwrap_err();
            assert!(
                matches!(
                    err,
                    PrimitiveError::InvalidDisabledRuleFile { index: 0, .. }
                ),
                "{err}"
            );
        }
    }

    /// `verification` and `extra-files` add to what `rules` lists, so either
    /// without it is refused rather than ignored.
    #[test]
    fn verification_or_extra_files_without_rules_is_refused() {
        let tmp = setup(&["quality-cross.md"], None);
        for (call, argument) in [
            (
                DiscoverRuleFilesArgs {
                    verification: true,
                    ..args(&[])
                },
                "verification",
            ),
            (
                DiscoverRuleFilesArgs {
                    extra_files: vec!["docs/rules/x.md".to_string()],
                    ..args(&[])
                },
                "extra-files",
            ),
        ] {
            let err = run(&call, tmp.path()).unwrap_err();
            assert!(
                matches!(&err, PrimitiveError::InvalidArgument { argument: a, .. } if a == argument),
                "{err:?}"
            );
        }
    }

    /// A rule file outside the directory is listed after the selected ones,
    /// one that cannot be read is named under `unreadable`, and a path
    /// leaving the project is refused.
    #[test]
    fn extra_files_are_listed_and_an_unreadable_file_is_named() {
        let tmp = setup(&["quality-cross.md"], None);
        std::fs::create_dir_all(tmp.path().join("docs/rules")).unwrap();
        std::fs::write(tmp.path().join("docs/rules/internal-api.md"), RULES).unwrap();
        std::fs::write(
            tmp.path().join("framework/rules/quality-cross.md"),
            [0xff, 0xfe],
        )
        .unwrap();
        let result = run(
            &DiscoverRuleFilesArgs {
                extra_files: vec!["docs/rules/internal-api.md".into()],
                ..with_rules(args(&[]))
            },
            tmp.path(),
        )
        .unwrap();
        let files = result.rule_files.unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].file, "docs/rules/internal-api.md");
        assert_eq!(files[0].rules.len(), 3);
        assert_eq!(result.unreadable.len(), 1);
        assert_eq!(
            result.unreadable[0].file,
            "framework/rules/quality-cross.md"
        );

        let err = run(
            &DiscoverRuleFilesArgs {
                extra_files: vec!["../outside.md".into()],
                ..with_rules(args(&[]))
            },
            tmp.path(),
        )
        .unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err:?}");
    }

    /// Past the read size the rules move to the file the result names, with
    /// their count inline (AC7).
    #[test]
    fn past_the_read_size_the_rules_move_to_a_file() {
        let tmp = setup(&["quality-cross.md"], None);
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 300\n",
        )
        .unwrap();
        std::fs::write(tmp.path().join("framework/rules/quality-cross.md"), RULES).unwrap();
        let result = run(&with_rules(args(&[])), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        assert!(result.rule_files.is_none());
        assert_eq!(result.rule_files_count, Some(1));
        let file = result.lists_file.clone().unwrap();
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        assert_eq!(lists["rule-files"][0]["rules"][0]["id"], "QUAL-TEST-001");
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "discover-rule-files",
            &serde_json::to_value(&result).unwrap(),
            &lists,
        );
    }

    /// Past the read size `notices` moves to the file with the rules, its
    /// count inline, with or without `rules`: a line per unknown config key
    /// grows with the config (`BE-PAYLOAD-001`; 022 task 32, from 019's
    /// analysis).
    #[test]
    fn past_the_read_size_the_notices_move_to_the_file() {
        use std::fmt::Write as _;
        let tmp = setup(&["quality-cross.md"], None);
        let keys = (0..200).fold(String::new(), |mut keys, n| {
            let _ = writeln!(keys, "stray-{n:03} = 1");
            keys
        });
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            format!("[artifacts]\nread-size-bytes = 2000\n\n[rules]\n{keys}"),
        )
        .unwrap();
        std::fs::write(tmp.path().join("framework/rules/quality-cross.md"), RULES).unwrap();
        for call in [args(&[]), with_rules(args(&[]))] {
            let label = format!("rules {}", call.rules);
            let result = run(&call, tmp.path()).unwrap();
            assert_eq!(result.form, ListsForm::File, "{label}");
            assert!(result.notices.is_none(), "{label}: notices stayed inline");
            assert_eq!(result.notices_count, 201, "{label}");
            let size = serde_json::to_vec(&result).unwrap().len();
            assert!(size <= 2000, "{label}: {size} bytes");
            let file = result.lists_file.clone().unwrap();
            let lists: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                    .unwrap();
            let notices = lists["notices"].as_array().unwrap();
            assert_eq!(notices.len(), 201, "{label}");
            assert!(
                notices[0].as_str().unwrap().contains("[rules] stray-000"),
                "{label}: {notices:?}"
            );
            assert_eq!(
                notices[200], "loading rule files: quality-cross.md",
                "{label}"
            );
            crate::primitives::bounded_lists::assert_counts_name_the_file(
                "discover-rule-files",
                &serde_json::to_value(&result).unwrap(),
                &lists,
            );
        }
    }

    /// Past the read size `selected`, a name per selected file, moves to the
    /// file with the notices, its count inline, whatever the call asks for:
    /// it grows with the rule directory, and the result is held to the read
    /// size (`BE-PAYLOAD-001`; 022 task 42, F10). `compute` keeps it whole
    /// for a caller that reads it itself.
    #[test]
    fn past_the_read_size_selected_moves_to_the_file() {
        let names: Vec<String> = (0..300).map(|n| format!("rule-{n:03}-cross.md")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let tmp = setup(&refs, None);
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 2000\n",
        )
        .unwrap();
        let result = run(&args(&[]), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        assert!(result.selected.is_none(), "selected stayed inline");
        assert_eq!(result.selected_count, 300);
        let size = serde_json::to_vec(&result).unwrap().len();
        assert!(size <= 2000, "{size} bytes");
        let file = result.lists_file.clone().unwrap();
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        assert_eq!(lists["selected"].as_array().unwrap().len(), 300);
        assert_eq!(lists["selected"][0], "rule-000-cross.md");
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "discover-rule-files",
            &serde_json::to_value(&result).unwrap(),
            &lists,
        );

        let (whole, _) = compute(&args(&[]), tmp.path()).unwrap();
        assert_eq!(whole.selected.as_deref().map(<[String]>::len), Some(300));
    }

    /// Past the read size `disabled` moves to the file with `selected`, its
    /// count inline, since it grows with the rule directory (`BE-PAYLOAD-001`;
    /// spec 025, AC10).
    #[test]
    fn past_the_read_size_disabled_moves_to_the_file() {
        use std::fmt::Write as _;
        let names: Vec<String> = (0..300).map(|n| format!("rule-{n:03}-cross.md")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let tmp = setup(&refs, None);
        let entries = names.iter().take(150).fold(String::new(), |mut toml, name| {
            let _ = write!(
                toml,
                "\n[[review.disabled-rule-files]]\nfile = \"{name}\"\nreason = \"Not adopting this one yet.\"\n"
            );
            toml
        });
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            format!("[artifacts]\nread-size-bytes = 2000\n{entries}"),
        )
        .unwrap();
        let all = DiscoverRuleFilesArgs {
            all: true,
            ..args(&[])
        };
        let result = run(&all, tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        assert!(result.disabled.is_none(), "disabled stayed inline");
        assert_eq!(result.disabled_count, Some(150));
        let size = serde_json::to_vec(&result).unwrap().len();
        assert!(size <= 2000, "{size} bytes");
        let file = result.lists_file.clone().unwrap();
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        assert_eq!(lists["disabled"].as_array().unwrap().len(), 150);
        assert_eq!(lists["disabled"][0], "rule-000-cross.md");
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "discover-rule-files",
            &serde_json::to_value(&result).unwrap(),
            &lists,
        );
    }

    /// Past the read size a non-empty `unreadable` moves to the file with the
    /// rules, its count inline, since it grows with the rule directory
    /// (BE-PAYLOAD-001, from 080's analysis). Inline, the list and its count
    /// both stand; a call that read every file carries neither.
    #[test]
    fn past_the_read_size_unreadable_moves_to_the_file() {
        let tmp = setup(&["quality-cross.md", "security-cross.md"], None);
        std::fs::write(tmp.path().join("framework/rules/quality-cross.md"), RULES).unwrap();
        std::fs::write(
            tmp.path().join("framework/rules/security-cross.md"),
            [0xff, 0xfe],
        )
        .unwrap();
        let inline = run(&with_rules(args(&[])), tmp.path()).unwrap();
        assert_eq!(inline.form, ListsForm::Inline);
        assert_eq!(inline.unreadable.len(), 1);
        assert_eq!(inline.unreadable_count, 1);

        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 300\n",
        )
        .unwrap();
        let bounded = run(&with_rules(args(&[])), tmp.path()).unwrap();
        assert_eq!(bounded.form, ListsForm::File);
        assert!(bounded.unreadable.is_empty(), "unreadable stayed inline");
        assert_eq!(bounded.unreadable_count, 1);
        let file = bounded.lists_file.clone().unwrap();
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        assert_eq!(
            lists["unreadable"][0]["file"],
            "framework/rules/security-cross.md"
        );
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "discover-rule-files",
            &serde_json::to_value(&bounded).unwrap(),
            &lists,
        );

        let clean = setup(&["quality-cross.md"], None);
        std::fs::write(clean.path().join("framework/rules/quality-cross.md"), RULES).unwrap();
        let value =
            serde_json::to_value(run(&with_rules(args(&[])), clean.path()).unwrap()).unwrap();
        assert!(
            value.get("unreadable").is_none() && value.get("unreadable-count").is_none(),
            "{value}"
        );
    }

    // -- stored rule verdicts (spec 082) ----------------------------------

    const VERDICT_RULES: &str = "### TS-RULE-001\n\n> A spec MUST name its owner.\n\n**Verification:** Look for an owner.\n\n\
        ### TS-RULE-002\n\n> A spec MUST name its constants.\n\n**Verification:** Look for constants.\n\n\
        ### TS-SHLD-001\n\n> A spec SHOULD name its cursor.\n\n**Verification:** Look for a cursor.\n\n\
        ### TS-NONE-001\n\n> A note about owners.\n\n**Verification:** None.\n";

    /// A project with one feature, `001-x`, and the rules above.
    fn verdict_project() -> TempDir {
        let tmp = setup(&["quality-cross.md"], None);
        std::fs::write(
            tmp.path().join("framework/rules/quality-cross.md"),
            VERDICT_RULES,
        )
        .unwrap();
        let feature = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&feature).unwrap();
        std::fs::write(
            feature.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# X\n\n## Goal\n\nText.\n",
        )
        .unwrap();
        tmp
    }

    fn with_feature(extra: DiscoverRuleFilesArgs) -> DiscoverRuleFilesArgs {
        DiscoverRuleFilesArgs {
            rules: true,
            all: true,
            feature: Some("001-x".into()),
            ..extra
        }
    }

    fn record(tmp: &TempDir, judged: &[&str], finding: Option<&str>) {
        let mut a = crate::schema::primitives::WriteAnalysisArgs {
            feature: "001-x".into(),
            analyzed_at: "2026-11-12T00:00:00Z".into(),
            analyzed_against: "abc".into(),
            judged_rules: judged.iter().map(|id| (*id).to_string()).collect(),
            ..crate::schema::primitives::WriteAnalysisArgs::default()
        };
        if let Some(id) = finding {
            a.blocking_findings = 1;
            a.rule_verdicts = std::collections::BTreeMap::from([(
                id.to_string(),
                crate::schema::primitives::RuleVerdict::Finding {
                    tier: crate::schema::primitives::FindingTier::Must,
                    at: "spec.md#Goal".into(),
                    message: "no owner".into(),
                },
            )]);
        }
        crate::primitives::write_analysis::run(&a, tmp.path()).unwrap();
    }

    const ALL_JUDGED: &[&str] = &["TS-RULE-001", "TS-RULE-002", "TS-SHLD-001"];

    /// Spec 082, AC1 on the interactive path: with no record every assessable
    /// rule is to be judged, and with a record over unchanged subjects none
    /// is, the current finding coming back to report again, in its tier; an
    /// edited `tasks.md` judges none, and a first `plan.md` judges the quiet
    /// rules against its sections alone, the finding standing (AC7).
    #[test]
    fn a_second_call_over_an_unchanged_spec_lists_no_rule_to_judge() {
        let tmp = verdict_project();
        let first = run(&with_feature(args(&[])), tmp.path()).unwrap();
        let block = first.verdicts.unwrap();
        assert_eq!(block.reason.as_deref(), Some("no-prior-verdicts"));
        assert_eq!(block.judge.unwrap(), ALL_JUDGED);
        assert_eq!(block.reusable.unwrap(), []);

        record(&tmp, ALL_JUDGED, Some("TS-RULE-001"));
        let second = run(&with_feature(args(&[])), tmp.path()).unwrap();
        let block = second.verdicts.unwrap();
        assert_eq!(block.reason, None);
        assert_eq!(block.judge_count, 0);
        assert_eq!(block.judge.unwrap(), [] as [String; 0]);
        let reusable = block.reusable.unwrap();
        assert_eq!(reusable.len(), 1);
        assert_eq!(reusable[0].id, "TS-RULE-001");
        assert_eq!(
            reusable[0].verdict,
            crate::schema::primitives::RuleVerdict::Finding {
                tier: crate::schema::primitives::FindingTier::Must,
                at: "spec.md#Goal".into(),
                message: "no owner".into()
            }
        );
        assert_eq!(block.reusable_count, 1);

        std::fs::write(tmp.path().join("specs/001-x/tasks.md"), "# T\n\n- [x] a\n").unwrap();
        let ticked = run(&with_feature(args(&[])), tmp.path()).unwrap();
        assert_eq!(ticked.verdicts.unwrap().judge_count, 0);

        // A first `plan.md` adds its sections: the finding at `spec.md#Goal`
        // stands, and every other rule is judged against the new sections
        // alone (AC7).
        std::fs::write(tmp.path().join("specs/001-x/plan.md"), "# Plan\n").unwrap();
        let edited = run(&with_feature(args(&[])), tmp.path()).unwrap();
        let block = edited.verdicts.unwrap();
        assert_eq!(block.reason, None);
        assert_eq!(block.judge.unwrap(), [] as [String; 0]);
        assert_eq!(block.rejudge.unwrap(), ["TS-RULE-002", "TS-SHLD-001"]);
        assert_eq!(block.rejudge_count, 2);
        assert_eq!(block.changed_sections.unwrap(), ["plan.md", "plan.md#Plan"]);
        assert_eq!(block.changed_sections_count, 2);
        assert_eq!(block.reusable_count, 1);
    }

    /// A rule the prior run left unjudged is the only one listed to judge.
    #[test]
    fn a_rule_the_prior_run_left_unjudged_is_listed_to_judge() {
        let tmp = verdict_project();
        record(&tmp, &["TS-RULE-001", "TS-SHLD-001"], None);
        let result = run(&with_feature(args(&[])), tmp.path()).unwrap();
        assert_eq!(result.verdicts.unwrap().judge.unwrap(), ["TS-RULE-002"]);
    }

    /// A rule edit judges the file's rules again over an unchanged spec when
    /// history cannot supply the copy the run judged, here a project in no
    /// repository, and `rejudged-files` names the file and why (spec 088); a
    /// call with no file judged whole carries neither key.
    #[test]
    fn an_edited_rule_file_is_listed_to_judge_again() {
        let tmp = verdict_project();
        record(&tmp, ALL_JUDGED, None);
        let unchanged = run(&with_feature(args(&[])), tmp.path()).unwrap();
        let value = serde_json::to_value(unchanged.verdicts.unwrap()).unwrap();
        assert!(
            value.get("rejudged-files").is_none() && value.get("rejudged-files-count").is_none(),
            "{value}"
        );
        std::fs::write(
            tmp.path().join("framework/rules/quality-cross.md"),
            VERDICT_RULES.replace("Look for constants.", "Look for named constants."),
        )
        .unwrap();
        let result = run(&with_feature(args(&[])), tmp.path()).unwrap();
        let block = result.verdicts.unwrap();
        assert_eq!(block.judge.unwrap(), ALL_JUDGED);
        assert_eq!(block.rejudged_files_count, Some(1));
        assert_eq!(
            block.rejudged_files.unwrap(),
            [RejudgedFile {
                file: "quality-cross.md".into(),
                reason: "history-unreadable".into()
            }]
        );
    }

    /// Past the read size `rejudged-files` moves to the file with the other
    /// verdict lists, its count inline (spec 088).
    #[test]
    fn past_the_read_size_rejudged_files_moves_to_the_file() {
        let tmp = verdict_project();
        record(&tmp, ALL_JUDGED, None);
        std::fs::write(
            tmp.path().join("framework/rules/quality-cross.md"),
            VERDICT_RULES.replace("Look for constants.", "Look for named constants."),
        )
        .unwrap();
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 300\n",
        )
        .unwrap();
        let result = run(&with_feature(args(&[])), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        let block = result.verdicts.clone().unwrap();
        assert_eq!(block.rejudged_files_count, Some(1));
        assert!(block.rejudged_files.is_none());
        let file = result.lists_file.clone().unwrap();
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        assert_eq!(
            lists["rejudged-files"],
            serde_json::json!([{"file": "quality-cross.md", "reason": "history-unreadable"}])
        );
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "discover-rule-files",
            &serde_json::to_value(&result).unwrap(),
            &lists,
        );
    }

    /// Spec 025, AC10 on the interactive path, over a project-authored file:
    /// a file `[[review.disabled-rule-files]]` lists stays selected and its
    /// rules listed, so `check-rule-ids` given `selected` resolves a citation
    /// of one, but none of its rules is in `verdicts`, and the record
    /// `write-analysis` writes neither digests the file nor holds its rule
    /// unjudged. Adding the entry, and removing it, each change the judged set,
    /// so the next call judges every rule once and the one after reuses.
    #[test]
    fn a_disabled_file_is_read_and_never_judged_and_its_entry_toggles_the_judged_set() {
        let tmp = verdict_project();
        std::fs::write(
            tmp.path().join("framework/rules/team-cross.md"),
            "### TS-TEAM-001\n\n> A spec MUST name its team.\n\n**Verification:** Look for a team.\n",
        )
        .unwrap();
        let config = tmp.path().join(".ductus/config.toml");
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        let entry = "[[review.disabled-rule-files]]\nfile = \"team-cross.md\"\n\
                     reason = \"Teams are named in the org chart.\"\n";
        let with_team: Vec<&str> = ALL_JUDGED.iter().copied().chain(["TS-TEAM-001"]).collect();
        let block = |result: &DiscoverRuleFilesResult| result.verdicts.clone().unwrap();

        // No entry: the file is judged like any other.
        let first = run(&with_feature(args(&[])), tmp.path()).unwrap();
        assert_eq!(block(&first).judge.unwrap(), with_team);
        assert_eq!(first.disabled.as_deref(), Some(&[] as &[String]));
        record(&tmp, &with_team, None);
        assert_eq!(
            block(&run(&with_feature(args(&[])), tmp.path()).unwrap()).judge_count,
            0
        );

        // The entry stands the file down: read, cited, never judged.
        std::fs::write(&config, entry).unwrap();
        let disabled = run(&with_feature(args(&[])), tmp.path()).unwrap();
        assert_eq!(
            selected_of(&disabled),
            ["quality-cross.md", "team-cross.md"]
        );
        assert_eq!(
            disabled.disabled.as_deref(),
            Some(&["team-cross.md".to_string()][..])
        );
        assert!(disabled.notices.as_deref().unwrap().contains(
            &"disabled-rule-file: team-cross.md — Teams are named in the org chart. (.ductus/config.toml)"
                .to_string()
        ));
        let listed: Vec<&str> = disabled
            .rule_files
            .as_deref()
            .unwrap()
            .iter()
            .flat_map(|file| file.rules.iter().map(|rule| rule.id.as_str()))
            .collect();
        assert!(listed.contains(&"TS-TEAM-001"), "{listed:?}");
        let verdicts = block(&disabled);
        assert_eq!(verdicts.reason.as_deref(), Some("rule-files-changed"));
        assert_eq!(verdicts.judge.unwrap(), ALL_JUDGED);

        std::fs::write(
            tmp.path().join("specs/001-x/spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# X\n\n## Goal\n\nCites `TS-TEAM-001`.\n",
        )
        .unwrap();
        let cited = crate::primitives::check_rule_ids::run(
            &crate::schema::primitives::CheckRuleIdsArgs {
                path: "specs/001-x/spec.md".into(),
                rule_files: selected_of(&disabled)
                    .iter()
                    .map(|name| format!("{}/{name}", disabled.rules_dir))
                    .collect(),
            },
            tmp.path(),
        )
        .unwrap();
        assert_eq!(cited.missing_count, 0, "{cited:?}");
        assert_eq!(cited.citations_count, 1);

        record(&tmp, ALL_JUDGED, None);
        let analysis = std::fs::read_to_string(tmp.path().join("specs/001-x/analysis.md")).unwrap();
        assert!(!analysis.contains("team-cross.md"), "{analysis}");
        assert!(!analysis.contains("unjudged-rules"), "{analysis}");
        let settled = block(&run(&with_feature(args(&[])), tmp.path()).unwrap());
        assert_eq!(settled.reason, None);
        assert_eq!(settled.judge_count, 0);

        // The entry removed: the file is judged again, once.
        std::fs::remove_file(&config).unwrap();
        let restored = block(&run(&with_feature(args(&[])), tmp.path()).unwrap());
        assert_eq!(restored.reason.as_deref(), Some("rule-files-changed"));
        assert_eq!(restored.judge.unwrap(), with_team);
    }

    /// The IDs of the verdicts a run may reuse.
    fn reusable_ids(block: &RuleVerdictsBlock) -> Vec<String> {
        block
            .reusable
            .clone()
            .unwrap()
            .into_iter()
            .map(|verdict| verdict.id)
            .collect()
    }

    /// The analysis record of `001-x`, which must parse.
    fn stored_record(tmp: &TempDir) -> crate::schema::primitives::AnalyzeBlock {
        let crate::primitives::RecordLoad::Present(record) =
            crate::primitives::load_analyze_record(&tmp.path().join("specs/001-x"))
        else {
            panic!("no record");
        };
        record
    }

    /// `write-analysis` given a MUST finding for `id`, as a host would send it.
    fn write_finding(
        tmp: &TempDir,
        id: &str,
    ) -> Result<crate::schema::primitives::WriteAnalysisResult> {
        crate::primitives::write_analysis::run(
            &crate::schema::primitives::WriteAnalysisArgs {
                feature: "001-x".into(),
                analyzed_at: "2026-11-12T00:00:00Z".into(),
                analyzed_against: "abc".into(),
                judged_rules: vec![id.to_string()],
                rule_verdicts: std::collections::BTreeMap::from([(
                    id.to_string(),
                    crate::schema::primitives::RuleVerdict::Finding {
                        tier: crate::schema::primitives::FindingTier::Must,
                        at: "spec.md#Goal".into(),
                        message: "no owner".into(),
                    },
                )]),
                blocking_findings: 1,
                ..crate::schema::primitives::WriteAnalysisArgs::default()
            },
            tmp.path(),
        )
    }

    /// `check-rule-ids` over `research.md`, which cites `id` and is no
    /// design subject, given the files `result` selected, as a host does.
    fn citation_of(
        tmp: &TempDir,
        result: &DiscoverRuleFilesResult,
        id: &str,
    ) -> crate::schema::primitives::CheckRuleIdsResult {
        std::fs::write(
            tmp.path().join("specs/001-x/research.md"),
            format!("# Research\n\nCites `{id}`.\n"),
        )
        .unwrap();
        crate::primitives::check_rule_ids::run(
            &crate::schema::primitives::CheckRuleIdsArgs {
                path: "specs/001-x/research.md".into(),
                rule_files: selected_of(result)
                    .iter()
                    .map(|name| format!("{}/{name}", result.rules_dir))
                    .collect(),
            },
            tmp.path(),
        )
        .unwrap()
    }

    /// Spec 025, AC11, AC17 and AC19 on the interactive path: a rule
    /// `[[review.disabled-rules]]` lists is read and cited but in no verdict
    /// list, its stored finding gone, and `write-analysis` refuses a verdict
    /// for it and records it under `disabled-rules`. The disable is no
    /// `rule-files-changed`: only the rule naming it is judged again, every
    /// other verdict reused, and once recorded nothing is. Re-enabled, the
    /// rule is judged, never read as not fired, and so is the rule naming it.
    #[test]
    fn a_disabled_rule_is_never_judged_and_its_toggle_rejudges_it_and_each_rule_naming_it() {
        let tmp = verdict_project();
        std::fs::write(
            tmp.path().join("framework/rules/team-cross.md"),
            "### TS-TEAM-001\n\n> A spec MUST name its team, as TS-RULE-001 asks for an owner.\n\n\
             **Verification:** Look for a team.\n",
        )
        .unwrap();
        let config = tmp.path().join(".ductus/config.toml");
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        let entry = "[[review.disabled-rules]]\nrule = \"TS-RULE-001\"\n\
                     reason = \"Owners are named in the org chart.\"\n";
        let with_team: Vec<&str> = ALL_JUDGED.iter().copied().chain(["TS-TEAM-001"]).collect();
        let block = |result: &DiscoverRuleFilesResult| result.verdicts.clone().unwrap();

        // No entry: every rule judged once, and TS-RULE-001 fires.
        record(&tmp, &with_team, Some("TS-RULE-001"));
        let settled = block(&run(&with_feature(args(&[])), tmp.path()).unwrap());
        assert_eq!(settled.judge_count, 0);
        assert_eq!(reusable_ids(&settled), ["TS-RULE-001"]);

        // The entry: the rule is listed for citations, judged by no one, its
        // finding gone; the rule naming it alone is judged again.
        std::fs::write(&config, entry).unwrap();
        let disabled = run(&with_feature(args(&[])), tmp.path()).unwrap();
        assert_eq!(disabled.disabled_rules, ["TS-RULE-001"]);
        let listed: Vec<&str> = disabled
            .rule_files
            .as_deref()
            .unwrap()
            .iter()
            .flat_map(|file| file.rules.iter().map(|rule| rule.id.as_str()))
            .collect();
        assert!(listed.contains(&"TS-RULE-001"), "{listed:?}");
        let verdicts = block(&disabled);
        assert_eq!(verdicts.reason, None);
        assert_eq!(verdicts.judge.clone().unwrap(), ["TS-TEAM-001"]);
        assert_eq!(verdicts.rejudge.clone().unwrap(), [] as [String; 0]);
        assert_eq!(reusable_ids(&verdicts), [] as [String; 0]);
        let cited = citation_of(&tmp, &disabled, "TS-RULE-001");
        assert_eq!((cited.missing_count, cited.citations_count), (0, 1));

        let refusal = write_finding(&tmp, "TS-RULE-001");
        assert!(
            matches!(
                &refusal,
                Err(PrimitiveError::InvalidArgument { argument, .. })
                    if argument == "rule-verdicts.TS-RULE-001"
            ),
            "{refusal:?}"
        );
        record(&tmp, &["TS-TEAM-001"], None);
        let written = stored_record(&tmp);
        assert_eq!(written.disabled_rules, ["TS-RULE-001"]);
        assert!(
            !written.rule_verdicts.contains_key("TS-RULE-001"),
            "{written:?}"
        );
        assert_eq!(written.unjudged_rules, [] as [String; 0]);
        assert_eq!(
            block(&run(&with_feature(args(&[])), tmp.path()).unwrap()).judge_count,
            0
        );
        // Still disabled, a run judging nothing leaves nothing unjudged: the
        // rule naming it is current, since nothing toggled since the record.
        record(&tmp, &[], None);
        assert_eq!(stored_record(&tmp).unjudged_rules, [] as [String; 0]);
        assert_eq!(stored_record(&tmp).disabled_rules, ["TS-RULE-001"]);

        // Re-enabled: the rule is judged, not read as not fired, and so is
        // the rule naming it; every other verdict stays reused.
        std::fs::remove_file(&config).unwrap();
        let restored = block(&run(&with_feature(args(&[])), tmp.path()).unwrap());
        assert_eq!(restored.reason, None);
        assert_eq!(restored.judge.unwrap(), ["TS-RULE-001", "TS-TEAM-001"]);
    }

    /// A malformed entry halts `write-analysis` too, through the rule universe
    /// it judges over, before any record is written (spec 025, AC10;
    /// `CFG-ENV-008`).
    #[test]
    fn a_malformed_entry_halts_the_analysis_record() {
        let tmp = verdict_project();
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[[review.disabled-rule-files]]\nfile = \"quality-cross.md\"\nreason = \"too short\"\n",
        )
        .unwrap();
        let err = crate::primitives::write_analysis::run(
            &crate::schema::primitives::WriteAnalysisArgs {
                feature: "001-x".into(),
                analyzed_at: "2026-11-12T00:00:00Z".into(),
                analyzed_against: "abc".into(),
                ..crate::schema::primitives::WriteAnalysisArgs::default()
            },
            tmp.path(),
        )
        .unwrap_err();
        assert!(
            matches!(
                err,
                PrimitiveError::InvalidDisabledRuleFile { index: 0, .. }
            ),
            "{err}"
        );
        assert!(!tmp.path().join("specs/001-x/analysis.md").exists());
    }

    /// `feature` reads nothing without `all` and `rules`, which select the
    /// files an analysis records over: the block is absent, not empty, and a
    /// feature that does not exist is refused.
    #[test]
    fn a_feature_without_all_and_rules_adds_no_verdicts_and_a_missing_one_is_refused() {
        let tmp = verdict_project();
        for given in [
            DiscoverRuleFilesArgs {
                all: false,
                ..with_feature(args(&[]))
            },
            DiscoverRuleFilesArgs {
                rules: false,
                ..with_feature(args(&[]))
            },
        ] {
            assert_eq!(run(&given, tmp.path()).unwrap().verdicts, None);
        }
        let missing = DiscoverRuleFilesArgs {
            feature: Some("009-none".into()),
            ..with_feature(args(&[]))
        };
        assert!(matches!(
            run(&missing, tmp.path()).unwrap_err(),
            PrimitiveError::FeatureNotFound { .. }
        ));
    }

    /// A record that does not parse is named, and every rule is listed to
    /// judge: it is never read as holding no verdicts.
    #[test]
    fn an_unreadable_record_is_named_and_judges_every_rule() {
        let tmp = verdict_project();
        std::fs::write(
            tmp.path().join("specs/001-x/analysis.md"),
            "---\nlast-run: 2026-11-12T00:00:00Z\nrule-verdicts: [TS-RULE-001]\n---\n",
        )
        .unwrap();
        let result = run(&with_feature(args(&[])), tmp.path()).unwrap();
        assert!(
            result
                .notices
                .as_deref()
                .unwrap()
                .iter()
                .any(|notice| notice.contains("carries no readable record")),
            "{:?}",
            result.notices.as_deref().unwrap()
        );
        let block = result.verdicts.unwrap();
        assert_eq!(block.reason.as_deref(), Some("record-unreadable"));
        assert_eq!(block.judge.unwrap(), ALL_JUDGED);
    }

    /// Past the read size the lists move to the file the result names, with
    /// their counts inline, `reusable` and `judge` beside `rule-files`.
    #[test]
    fn past_the_read_size_the_verdict_lists_move_to_the_file() {
        let tmp = verdict_project();
        record(&tmp, &["TS-RULE-002", "TS-SHLD-001"], None);
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 300\n",
        )
        .unwrap();
        let result = run(&with_feature(args(&[])), tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        let block = result.verdicts.clone().unwrap();
        assert_eq!((block.reusable_count, block.judge_count), (0, 1));
        assert!(block.reusable.is_none() && block.judge.is_none());
        let file = result.lists_file.clone().unwrap();
        let lists: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(&file)).unwrap())
                .unwrap();
        assert_eq!(lists["judge"], serde_json::json!(["TS-RULE-001"]));
        assert_eq!(lists["reusable"], serde_json::json!([]));
        assert!(lists["rule-files"].is_array());
        crate::primitives::bounded_lists::assert_counts_name_the_file(
            "discover-rule-files",
            &serde_json::to_value(&result).unwrap(),
            &lists,
        );
    }

    /// `discover-rule-files`'s config read refuses a `.ductus/config.toml` that is a link
    /// leaving the project, naming it, and reads nothing through it
    /// (`BE-INPUT-004`; 022 task 42).
    #[cfg(unix)]
    #[test]
    fn a_config_file_linked_outside_the_project_is_refused_unread() {
        let repo = tempfile::tempdir().unwrap();
        let _outside = crate::primitives::outward::file(
            repo.path(),
            ".ductus/config.toml",
            "[rules]\nsurfaces = [\"backend\"]\n",
        );
        assert!(crate::primitives::outward::refused(&load_ductus_toml(
            repo.path()
        )));
    }

    /// A rules directory that is a link leaving the project, `specs/rules` or
    /// `framework/rules`, is refused rather than listed and read, and the
    /// rule IDs, tiers and Statements outside the project are not returned
    /// (`BE-INPUT-004`; 022 task 42, F8).
    #[cfg(unix)]
    #[test]
    fn a_rules_directory_linked_outside_the_project_is_refused_not_listed() {
        for rel in ["specs/rules", "framework/rules"] {
            let repo = tempfile::tempdir().unwrap();
            let _outside = crate::primitives::outward::dir(repo.path(), rel, |dir| {
                std::fs::write(
                    dir.join("x-cross.md"),
                    "### X-001\n\n> It MUST hold.\n\n**Verification:** read it.\n",
                )
                .unwrap();
            });
            assert!(
                crate::primitives::outward::refused(&resolve_rules_dir(repo.path())),
                "{rel}"
            );
            let args = DiscoverRuleFilesArgs {
                rules: true,
                ..DiscoverRuleFilesArgs::default()
            };
            assert!(
                crate::primitives::outward::refused(&run(&args, repo.path())),
                "{rel}"
            );
        }
    }
}

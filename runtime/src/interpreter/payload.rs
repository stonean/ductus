//! Extension-point request builders.
//!
//! Bundles the static context (`constitution-excerpts`, `plan-relevant-files`,
//! `write-boundary`) that LLM extension points need into the typed
//! [`WriteCodeRequest`] / [`WriteSpecBodyRequest`] /
//! [`AssessSpecQualityRequest`] / [`AskClarifyQuestionRequest`] /
//! [`RouteInboxItemRequest`] / [`RouteFoldRequest`] / [`RegisterServiceRequest`] /
//! [`VerifyCriteriaRequest`] / [`PerformReviewRequest`] shapes defined in
//! [`crate::schema::extensions`]. The interpreter calls
//! [`build_extension_request`] just before emitting an `llm-request` envelope;
//! the result replaces the previous "dump the walker context as the request"
//! behavior with a payload whose field order is cache-anchored per the
//! spec 022 LLM extension points contract (stable prefix front, per-task
//! variable suffix last).
//!
//! Per the extension-request-hygiene scenario, walker-internal accumulator
//! keys (prior `llm:*` response echoes and the cross-pass `findings`
//! array) are filtered from every legacy-compat context merge, and an
//! unknown extension identifier is a structured error rather than a raw
//! context dump.
//!
//! [`WriteCodeRequest`]: crate::schema::extensions::WriteCodeRequest
//! [`WriteSpecBodyRequest`]: crate::schema::extensions::WriteSpecBodyRequest
//! [`AssessSpecQualityRequest`]: crate::schema::extensions::AssessSpecQualityRequest
//! [`AskClarifyQuestionRequest`]: crate::schema::extensions::AskClarifyQuestionRequest
//! [`RouteInboxItemRequest`]: crate::schema::extensions::RouteInboxItemRequest
//! [`VerifyCriteriaRequest`]: crate::schema::extensions::VerifyCriteriaRequest

#![allow(clippy::expect_used)]

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::host::Host;
use crate::primitives::bounded_lists::{counted_lists, fits};
use crate::primitives::read_tasks;
use crate::primitives::rule_sections::{Fences, parse_rule_sections};
use crate::primitives::rule_verdicts;
use crate::schema::extensions::{
    AskClarifyQuestionRequest, AssessSpecQualityRequest, AssessSpecQualityRule, ClarifyQuestion,
    ContentForm, FoldSourceScenario, LoadedReviewRuleFile, PerformReviewRequest, PlanRelevantFile,
    RegisterServiceRequest, RegisteredService, ReviewRuleFile, ReviewScopeFile, RouteFoldRequest,
    RouteInboxItemRequest, RouteInboxSpec, VerifyCriteriaRequest, VerifyCriterion,
    WriteCodeRequest, WriteCodeTask, WriteSpecBodyRequest,
};
use crate::schema::paths;
use crate::schema::primitives::ReadTasksArgs;
use crate::schema::severity::RuleSeverity;

/// Errors that abort payload construction. The interpreter surfaces these
/// as structured `error` envelopes (e.g.,
/// [`SecretExfiltration`](PayloadError::SecretExfiltration) → code
/// `secret-exfiltration-blocked`).
#[derive(Debug, thiserror::Error)]
pub enum PayloadError {
    /// A path listed in the plan's Affected Files matched a secret-bearing
    /// pattern (`.env`, `credentials*`, etc.), was marked ignored by
    /// `.gitignore`, or canonicalized to a location outside the repo root
    /// (path traversal — pattern label `out-of-repo`). The root here is the
    /// project root, which is a subdirectory of the git repository when the
    /// project sits in one (spec 059); the label keeps its name because it is
    /// part of the envelope a host already parses.
    #[error("secret-exfiltration-blocked: '{path}' matches pattern '{pattern}'")]
    SecretExfiltration {
        /// Offending repo-relative path.
        path: String,
        /// Pattern that matched: a glob name (`.env`, `.env.*`,
        /// `*-secrets.*`, `credentials*`), `.gitignore`, or `out-of-repo`
        /// for paths whose canonical form escapes the repo root.
        pattern: String,
    },
    /// The extension identifier has no typed request builder in this
    /// runtime version. Emitting the raw walker context (the pre-hygiene
    /// fallback) would leak accumulator state to the host, so the walk
    /// halts with a structured error instead
    /// (extension-request-hygiene scenario).
    #[error("unknown extension point `{identifier}`: no typed request builder in this runtime")]
    UnknownExtension {
        /// The unrecognized extension identifier from the step marker.
        identifier: String,
    },
    /// A primitive returned its lists in a file — its result was past
    /// `[artifacts] read-size-bytes` — and [`restore_lists`] cannot give the
    /// walk the lists the result moved there: the result names no file, the
    /// file is missing or resolves outside the project, it cannot be read,
    /// it is not JSON or holds no JSON object, or it lacks a list the result
    /// counts. The walk halts: a later step reading a list
    /// the context lacks would read it as empty, as a review whose scope is
    /// missing would read as a pass over nothing (066 scenario
    /// `scope-results-have-a-bounded-size`; spec 080).
    #[error("lists-file-unreadable: '{path}': {reason}")]
    ListsFileUnreadable {
        /// The list file, from the project root.
        path: String,
        /// Why it could not be read.
        reason: String,
    },
    /// The project config or a session file a builder reads (the spec root,
    /// the host's command layout) exists but cannot be read or parsed, holds a
    /// malformed `[[review.disabled-rules]]` or `[[review.disabled-rule-files]]`
    /// entry, or its `[paths] specs-root` is invalid, or the spec root it
    /// names exists and
    /// cannot be listed. The walk halts, naming the file or the root, rather
    /// than building a request from a default (`CFG-ENV-008`) or from no
    /// feature (`QUAL-CLAIM-001`).
    #[error("config-unreadable: {0}")]
    ConfigUnreadable(#[from] crate::primitives::PrimitiveError),
    /// A request past the read size could not write the file its moved lists
    /// go to ([`bound_lists`]). The walk halts rather than send a request
    /// naming a file that is not on disk.
    #[error("request-lists-unwritable: {reason}")]
    RequestListsUnwritable {
        /// Why the file could not be written.
        reason: String,
    },
    /// The command name is outside the slug grammar, so no candidate path is
    /// built from it (`BE-INPUT-004`).
    #[error("invalid-command-name: {0}")]
    InvalidCommandName(String),
    /// A project file a builder reads, by a path the project's own files or
    /// the walker context name, leaves the project: it climbs out of it, or it
    /// is, or runs through, a link that does. Nothing is read; the walk halts
    /// rather than build a request from a part of the project it could not
    /// examine (`BE-INPUT-004`; 022 task 41).
    #[error("path-outside-project: '{path}' leaves the project")]
    PathOutsideProject {
        /// The project-relative path that was refused.
        path: String,
    },
    /// The scenario a scenario-targeted `/{project}:clarify` walk targets
    /// cannot be read: the session names no `scenario-path`, names a file that
    /// is not in the targeted feature's `scenarios/`, or names one that is
    /// missing or unreadable. The walk halts before step 6 asks anything,
    /// since asking nothing would read as a scenario with no open question
    /// (`QUAL-CLAIM-001`; 022 task 69).
    #[error("scenario-unreadable: '{path}': {reason}")]
    ScenarioUnreadable {
        /// The `scenario-path` the session names, empty when it names none.
        path: String,
        /// Why it could not be read.
        reason: String,
    },
    /// A fold's source `scenarios/` cannot be listed whole: the directory
    /// refuses a listing, or the directory read could not return an entry.
    /// The walk halts before routing, since a fold that went on would retire
    /// the directory with scenarios it never read (`QUAL-CLAIM-001`; 022 task
    /// 81, the operator's decision, 2026-12-05).
    #[error("scenarios-unlistable: '{path}': {reason}")]
    ScenariosUnlistable {
        /// The `scenarios/` directory, from the project root.
        path: String,
        /// Why it could not be listed whole.
        reason: String,
    },
}

/// Machine-readable code emitted in the `error` envelope when payload
/// construction fails. Kept stable for host integrations.
impl PayloadError {
    /// Return the envelope code that corresponds to this variant.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::SecretExfiltration { .. } => "secret-exfiltration-blocked",
            // Matches the code the walker emits when a response arrives
            // for an identifier `validate_response` does not know.
            Self::UnknownExtension { .. } => "unknown-extension",
            Self::ListsFileUnreadable { .. } => "lists-file-unreadable",
            Self::RequestListsUnwritable { .. } => "request-lists-unwritable",
            Self::ConfigUnreadable(_) => "config-unreadable",
            Self::InvalidCommandName(_) => "invalid-command-name",
            Self::PathOutsideProject { .. } => "path-outside-project",
            Self::ScenarioUnreadable { .. } => "scenario-unreadable",
            Self::ScenariosUnlistable { .. } => "scenarios-unlistable",
        }
    }
}

/// Build the request payload for an extension point, returning a JSON value
/// the walker can drop straight into the `llm-request.request` field.
///
/// Behavior by `identifier`:
///
/// - `writeCode` — builds [`WriteCodeRequest`] from the targeted feature's
///   `plan.md` (for `plan-relevant-files`), the command file's `Reference:`
///   line (for `constitution-excerpts`), the walker context's
///   `write-boundary`, and the current task pulled from `tasks.md` (using
///   `feature` + `task-number` from the walker context). Legacy context
///   fields are appended after the typed prefix for backward compatibility
///   with hosts that already parse them (walker-internal accumulator keys
///   filtered — see [`is_walker_internal_key`]).
/// - `writeSpecBody` — builds [`WriteSpecBodyRequest`]: the template the
///   running command fills (`/ductus:plan` → the plan template, `/ductus:specify`
///   → the spec template), the section named by the step prose, the
///   `feature-description` context key, and `existing-content` when the
///   named section already has body content in the file the running
///   command owns. `/ductus:fold` fills no template: it carries the upstream
///   spec its `folds-into` names and the section its `routeFold` answer
///   chose. Filtered legacy context fields follow the typed prefix.
/// - `performReview` — builds [`PerformReviewRequest`] (see
///   [`build_perform_review_request`]); filtered legacy context fields
///   follow the typed prefix, preserving the primitive results the pass
///   needs (`scope`/`diff-base`, `selected`/`rules-dir`/`notices`).
/// - `assessSpecQuality` — builds [`AssessSpecQualityRequest`] from the
///   walker context's `path` (the spec under review, read off disk for
///   `spec-content`) and the one rule the walker seeded under
///   [`ASSESSED_RULE_KEY`], carrying the tier its own Statement states,
///   beside the loaded rule files it seeded under [`LOADED_RULE_FILES_KEY`].
///   The walker sends one such request per loaded rule of a step's tier.
///   Emits the documented typed shape only — the data model sanctions no
///   legacy context dump here.
/// - `askClarifyQuestion` — builds [`AskClarifyQuestionRequest`] from the
///   spec resolved via `path`/`feature` and the question from the
///   `question` context value (falling back to the first merged
///   `open-questions` entry). Typed shape only.
/// - `routeInboxItem` — builds [`RouteInboxItemRequest`] from the
///   `item-text` context key, the fixed route vocabulary, and a scan of
///   the spec root for available features. Typed shape only.
/// - `routeFold` — builds [`RouteFoldRequest`] from the branch-scoped spec
///   resolved via `path`/`feature`, its own scenarios, and the upstream
///   spec its `folds-into` names (see [`build_route_fold_request`]). Typed
///   shape only.
/// - `registerService` — builds [`RegisterServiceRequest`] from the
///   `alias`, `repo`, `path` and `description` arguments and the entries
///   `[services]` registers (see [`build_register_service_request`]). Typed
///   shape only.
/// - `verifyCriteria` — builds [`VerifyCriteriaRequest`] from the spec
///   resolved via `path`/`feature` and the review's merged
///   `acceptance-criteria` result (see
///   [`build_verify_criteria_request`]). Typed shape only.
/// - any other identifier — [`PayloadError::UnknownExtension`]; the raw
///   context dump fallback was removed by the extension-request-hygiene
///   scenario.
///
/// Every request that carries a file body is bounded (`BE-PAYLOAD-001`):
/// inline while the request, serialized, fits `[artifacts] read-size-bytes`
/// ([`fits`], the reader a bounded result shares), and past it carrying no
/// body but the path of each file the host reads itself, with
/// `content-form: path` ([`ContentForm`]). A body the runtime could not read
/// is never bounded: it stays as inline sends it. A request still past the
/// size then moves the lists that grow with entries, and its legacy tail, to a
/// file ([`bound_lists`]). `routeInboxItem` and `registerService` carry no
/// body, only lists.
///
/// # Errors
///
/// Returns [`PayloadError::UnknownExtension`] for an identifier with no typed
/// builder, and otherwise any [`PayloadError`] its builder returns:
/// [`PayloadError::SecretExfiltration`] when a path in `plan-relevant-files`
/// matches a secret-bearing pattern or `.gitignore`,
/// [`PayloadError::ConfigUnreadable`] for a config or session file it cannot
/// read, [`PayloadError::PathOutsideProject`] and
/// [`PayloadError::InvalidCommandName`] for a path or command name it
/// refuses, and [`PayloadError::RequestListsUnwritable`] for the lists file of
/// a request past the read size.
pub fn build_extension_request(
    identifier: &str,
    context: &Map<String, Value>,
    repo: &Path,
    command_name: &str,
    step_prose: &str,
) -> Result<Value, PayloadError> {
    match identifier {
        "writeCode" => build_write_code_request(context, repo, command_name),
        "writeSpecBody" => build_write_spec_body_request(context, repo, command_name, step_prose),
        "performReview" => build_perform_review_request(context, repo, step_prose),
        "assessSpecQuality" => build_assess_spec_quality_request(context, repo),
        "askClarifyQuestion" => build_ask_clarify_question_request(context, repo),
        "routeInboxItem" => build_route_inbox_item_request(context, repo),
        "routeFold" => build_route_fold_request(context, repo),
        "registerService" => build_register_service_request(context, repo),
        "verifyCriteria" => build_verify_criteria_request(context, repo),
        other => Err(PayloadError::UnknownExtension {
            identifier: other.to_string(),
        }),
    }
}

/// Context keys the walker accumulates across `performReview` passes and hands
/// to `write-review` as a single union each. Both are pass *outputs*, so a
/// later pass must never see an earlier one's — they are filtered out of every
/// outbound request by [`is_walker_internal_key`], which reads this same list.
pub(crate) const PERFORM_REVIEW_ACCUMULATORS: &[&str] = &["findings", "observations"];

/// `true` for walker-internal keys that never belong in an outbound request:
/// prior `llm:<identifier>` response echoes, the cross-pass
/// [`PERFORM_REVIEW_ACCUMULATORS`] arrays the walker accumulates for
/// `write-review`, and the walker's own `walker:` bookkeeping, such as
/// [`RESTORED_LISTS`]. Primitive results threaded through the context
/// (`scope`, `diff-base`, `selected`, `rules-dir`, `notices`, …) are NOT
/// accumulator state and pass through the merge untouched.
fn is_walker_internal_key(key: &str) -> bool {
    PERFORM_REVIEW_ACCUMULATORS.contains(&key)
        || key.starts_with("llm:")
        || key.starts_with("walker:")
}

/// The context key naming each list [`restore_lists`] read back from a list
/// file and the merge kept, so the legacy tail leaves it out: a host reading
/// that tail sees each bounded result's counts, but `form` and `lists-file`
/// as the walk's last result left them, so a restored list reaches a request
/// only through the typed prefix. The
/// walker keeps it current, dropping a key a later inline result replaced.
pub(super) const RESTORED_LISTS: &str = "walker:restored-lists";

/// Append the legacy-compat context fields after a typed prefix, skipping
/// walker-internal accumulator keys ([`is_walker_internal_key`]), each list
/// [`RESTORED_LISTS`] names, and any key the typed prefix already emitted
/// (typed values win).
fn merge_legacy_context(object: &mut Map<String, Value>, context: &Map<String, Value>) {
    let restored: Vec<&str> = context
        .get(RESTORED_LISTS)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    for (key, value) in context {
        if is_walker_internal_key(key) || restored.contains(&key.as_str()) {
            continue;
        }
        object.entry(key.clone()).or_insert_with(|| value.clone());
    }
}

/// Serialize a typed request and append the filtered legacy-compat context
/// fields after it ([`merge_legacy_context`]). The typed fields lead in
/// declaration order (the cache anchor); walker-internal accumulator keys
/// are dropped and keys the typed prefix already emitted win. Shared epilogue
/// for the builders that carry a legacy tail (`writeCode`, `writeSpecBody`,
/// `performReview`).
fn typed_with_legacy_context<T: Serialize>(typed: &T, context: &Map<String, Value>) -> Value {
    let typed_value = serde_json::to_value(typed).unwrap_or(Value::Null);
    let mut object = match typed_value {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    merge_legacy_context(&mut object, context);
    Value::Object(object)
}

/// The keys a typed request serializes with: what separates its legacy
/// context tail from it once the two are merged ([`bound_lists`]).
fn typed_keys<T: Serialize>(typed: &T) -> Vec<String> {
    match serde_json::to_value(typed) {
        Ok(Value::Object(map)) => map.keys().cloned().collect(),
        _ => Vec::new(),
    }
}

/// The key a request past the read size, bodies already named by path,
/// carries the file under that holds its moved lists. Not `lists-file`: the
/// legacy tail of a request holds a primitive result's `lists-file` and
/// `form` as the walk's last result left them, so either name could be a
/// result's, not this request's.
const REQUEST_LISTS_FILE: &str = "request-lists-file";

/// The key the legacy context tail is moved under, in the lists file.
const LEGACY_CONTEXT: &str = "legacy-context";

/// Hold a request, bodies already bounded, to the read size whole
/// (`BE-PAYLOAD-001`). Inline while it fits. Past it the lists that grow with
/// entries rather than with a file (`lists`, those that are non-empty arrays
/// in the request) and the whole legacy context tail (`typed_keys`: every key the
/// typed request does not carry) move to one file under
/// `.ductus/results/exec-request/{identifier}/`, written as a list file is
/// (`bounded_lists::write`). Each moved list leaves `{list}-count` inline, the
/// tail `legacy-context-count`, its key count, and `request-lists-file`
/// names the file, whose object holds each moved value under its own key and
/// the tail under `legacy-context`. A request with nothing to move stays as it
/// is: what is left past the bound is a scalar or an object no list owns.
///
/// The tail moves whole, not entry by entry, because its keys are the walk's
/// primitive results, whatever a host seeded, and none is a list this runtime
/// can name.
///
/// # Errors
///
/// A malformed read size, as [`fits`] reads it, and
/// [`PayloadError::RequestListsUnwritable`] when the file cannot be written.
fn bound_lists(
    repo: &Path,
    identifier: &str,
    mut value: Value,
    lists: &[&str],
    typed_keys: Option<Vec<String>>,
) -> Result<Value, PayloadError> {
    if fits(repo, &value)? {
        return Ok(value);
    }
    let Value::Object(map) = &mut value else {
        return Ok(value);
    };
    let mut moved = Map::new();
    let mut counts = Vec::new();
    if let Some(typed) = typed_keys {
        let tail: Vec<String> = map
            .keys()
            .filter(|key| !typed.contains(key))
            .cloned()
            .collect();
        if !tail.is_empty() {
            let entries: Map<String, Value> = tail
                .iter()
                .filter_map(|key| map.remove(key).map(|entry| (key.clone(), entry)))
                .collect();
            counts.push((LEGACY_CONTEXT.to_string(), entries.len()));
            moved.insert(LEGACY_CONTEXT.into(), Value::Object(entries));
        }
    }
    for key in lists {
        if map
            .get(*key)
            .is_some_and(|list| list.as_array().is_some_and(|items| !items.is_empty()))
            && let Some(Value::Array(items)) = map.remove(*key)
        {
            counts.push(((*key).to_string(), items.len()));
            moved.insert((*key).into(), Value::Array(items));
        }
    }
    if moved.is_empty() {
        return Ok(value);
    }
    let file = crate::primitives::bounded_lists::write(repo, "exec-request", identifier, &moved)
        .map_err(|source| PayloadError::RequestListsUnwritable {
            reason: source.to_string(),
        })?;
    for (key, count) in counts {
        map.insert(format!("{key}-count"), Value::from(count));
    }
    map.insert(REQUEST_LISTS_FILE.into(), Value::String(file));
    Ok(value)
}

/// Serialize a typed request as the entire payload, with no legacy context
/// tail. Shared epilogue for the builders the data model documents as
/// bare-typed (`assessSpecQuality`, `askClarifyQuestion`, `routeInboxItem`,
/// `routeFold`, `registerService`, `verifyCriteria`) — the previous raw walker-context dump is exactly the
/// behavior those builders replace.
fn typed_only<T: Serialize>(typed: &T) -> Value {
    serde_json::to_value(typed).unwrap_or(Value::Null)
}

/// The five review passes, in the order `/review`'s steps run them.
pub(crate) const REVIEW_PASSES: [&str; 5] =
    ["security", "reuse", "quality", "efficiency", "simplicity"];

/// The context key under which the walker records the passes its procedure
/// runs (see [`passes_run`]); filtered from the legacy tail by the `walker:`
/// prefix, so it reaches a request only as the typed `passes-run`.
pub(crate) const PASSES_RUN_KEY: &str = "walker:passes-run";

/// The pass that applies a loaded rule file: `security-*.md` the security
/// pass, `performance-*.md` the efficiency pass, and every other file, the
/// quality pass — `quality-cross.md`, the design-time files, and a
/// project-authored file with an unrecognized suffix alike (spec 020,
/// scenario `every-loaded-rule-file-has-a-pass`). The one table the
/// `framework/reference/review.md` §Load rules mapping is held to by
/// `review_reference_names_the_rule_file_mapping`.
pub(crate) fn review_pass_for_rule_file(name: &str) -> &'static str {
    if name.starts_with("security-") {
        "security"
    } else if name.starts_with("performance-") {
        "efficiency"
    } else {
        "quality"
    }
}

/// The pass a `/review` step runs, named in its prose as `**pass**` ("Run the
/// **security** pass ..."). `None` when the prose names none.
pub(crate) fn pass_from_step_prose(prose: &str) -> Option<&'static str> {
    let lower = prose.to_lowercase();
    REVIEW_PASSES
        .into_iter()
        .find(|pass| lower.contains(&format!("**{pass}**")))
}

/// The passes a procedure runs: those its `performReview` steps name, in
/// step order. `ductus exec` takes no dimension-restricting flag and walks
/// every step, so under exec this is every pass the command file holds.
pub(crate) fn passes_run(procedure: &crate::schema::procedure::Procedure) -> Vec<&'static str> {
    procedure
        .steps
        .iter()
        .filter_map(|step| match step {
            crate::schema::procedure::Step::Extension {
                identifier, prose, ..
            } if identifier == "performReview" => pass_from_step_prose(prose),
            _ => None,
        })
        .collect()
}

/// Build the `performReview` request for one pass. Loads the in-scope files
/// (`scope`, from `compute-review-scope`, whole even past the read size, since
/// [`restore_lists`] put a moved list back when the result arrived) and the
/// loaded rule files (`selected` basenames under `rules-dir`, from
/// `discover-rule-files`) off disk. Past `[artifacts] read-size-bytes` the
/// request, legacy tail included, drops each file's content, names each
/// rule file's `path`, and says `content-form: path`; a request with no file
/// to read stays as it is. The pass is the one the step's prose
/// names. `rule-files` carries only the files
/// [`review_pass_for_rule_file`] maps to that pass; `loaded-rule-files` names
/// every loaded file with its pass, `disabled-rules` the rules
/// `discover-rule-files` named disabled, absent when none (spec 025, AC12),
/// `re-enabled` the block `compute-review-scope` returned, absent when none
/// (AC23), and `passes-run` the passes this walk
/// runs, which is what the security pass needs to apply a rule's
/// **Not flagged:** routing: a load condition is judged against the loaded
/// names, and a finding stays with the yielding rule when the owner's file is
/// not loaded or its pass is not in `passes-run` (spec 020, scenario
/// `review-reports-a-defect-under-its-owner`).
/// Missing/unreadable files are skipped rather than erroring — the pass
/// reviews what it can read. A scope or rule path that leaves the project is
/// never read and is named in `unexaminable` (`scope-outside-project: …`,
/// `rule-file-outside-project: …`), so the pass cannot take what it was given
/// for the whole scope. The typed prefix leads (cache-anchor order:
/// `scope-files` is stable across passes); legacy context fields follow for
/// hosts that already parse them.
fn build_perform_review_request(
    context: &Map<String, Value>,
    repo: &Path,
    step_prose: &str,
) -> Result<Value, PayloadError> {
    let pass = pass_from_step_prose(step_prose)
        .map(str::to_string)
        .unwrap_or_default();
    let (scope_files, scope_refused) = load_scope_files(context, repo);
    let (all_rule_files, rules_refused) = load_rule_files(context, repo);
    let unexaminable = scope_refused
        .into_iter()
        .map(|path| format!("scope-outside-project: {path}"))
        .chain(
            rules_refused
                .into_iter()
                .map(|path| format!("rule-file-outside-project: {path}")),
        )
        .collect();
    let loaded_rule_files = all_rule_files
        .iter()
        .map(|file| LoadedReviewRuleFile {
            name: file.name.clone(),
            pass: review_pass_for_rule_file(&file.name).to_string(),
        })
        .collect();
    let rule_files = all_rule_files
        .into_iter()
        .filter(|file| review_pass_for_rule_file(&file.name) == pass)
        .collect();
    let passes_run = string_array(context, PASSES_RUN_KEY);

    let mut typed = PerformReviewRequest {
        scope_files,
        rule_files,
        pass,
        loaded_rule_files,
        disabled_rules: string_array(context, DISABLED_RULES_KEY),
        // The scope's own block, the same in every pass. One that does not
        // deserialize leaves each pass reading `paths` in full, which reads
        // more than the re-enable needs and misses nothing.
        re_enabled: context
            .get(RE_ENABLED_KEY)
            .and_then(|block| serde_json::from_value(block.clone()).ok()),
        passes_run,
        unexaminable,
        content_form: None,
    };
    // The inline form names no rule file's path: the host has the content.
    let rule_paths: Vec<Option<String>> = typed
        .rule_files
        .iter_mut()
        .map(|file| file.path.take())
        .collect();
    // Filtered merge: pass N must not see passes 1..N-1's accumulated
    // `findings` or raw `llm:performReview` echoes, but keeps the
    // primitive results it legitimately needs (`scope`/`diff-base` from
    // compute-review-scope, `selected`/`rules-dir`/`notices` from
    // discover-rule-files).
    let mut value = typed_with_legacy_context(&typed, context);
    let has_bodies = !typed.scope_files.is_empty() || !typed.rule_files.is_empty();
    if !fits(repo, &value)? && has_bodies {
        // Past the read size: no body, and each file the host reads by its path.
        for file in &mut typed.scope_files {
            file.content = None;
        }
        for (file, rule_path) in typed.rule_files.iter_mut().zip(rule_paths) {
            file.content = None;
            file.path = rule_path;
        }
        typed.content_form = Some(ContentForm::Path);
        value = typed_with_legacy_context(&typed, context);
    }
    bound_lists(
        repo,
        "performReview",
        value,
        &[
            "scope-files",
            "rule-files",
            "loaded-rule-files",
            "disabled-rules",
            "passes-run",
            "unexaminable",
        ],
        Some(typed_keys(&typed)),
    )
}

/// Classification of a repo-relative path against the canonicalized repo root
/// — the BE-INPUT-004 containment primitive shared by the scope, rule, and
/// plan file readers.
enum Contained {
    /// Canonical absolute path that stays inside the repo root.
    Inside(PathBuf),
    /// Path does not resolve to an existing file (`canonicalize` failed).
    Missing,
    /// Canonical path escapes the repo root — an absolute joinee, a `..`
    /// traversal, or a symlink whose target lands outside the repo.
    Outside,
}

/// Resolve `rel` against the already-canonicalized `canon_repo` and classify
/// whether its canonical form stays within the repo. Callers decide how to
/// treat an `Outside` path: the best-effort review readers skip it, while the
/// writeCode plan reader treats it as an exfiltration attempt and errors.
fn classify_contained(canon_repo: &Path, rel: &Path) -> Contained {
    match canon_repo.join(rel).canonicalize() {
        Ok(abs) if abs.starts_with(canon_repo) => Contained::Inside(abs),
        Ok(_) => Contained::Outside,
        Err(_) => Contained::Missing,
    }
}

/// Judge a containment check's verdict: `Ok` when the path stays in the
/// project, [`PayloadError::PathOutsideProject`] naming `rel` when it leaves it
/// ([`PrimitiveError::InvalidPath`]), and any other error as the config error
/// it is, as the command-file candidates are judged in [`locate_command_file`].
fn refuse_outside<T>(
    verdict: Result<T, crate::primitives::PrimitiveError>,
    rel: &str,
) -> Result<T, PayloadError> {
    match verdict {
        Ok(value) => Ok(value),
        Err(crate::primitives::PrimitiveError::InvalidPath { .. }) => {
            Err(PayloadError::PathOutsideProject {
                path: rel.to_string(),
            })
        }
        Err(err) => Err(err.into()),
    }
}

/// Load `scope` paths (from `compute-review-scope`) into `ReviewScopeFile`
/// records, reading each file's content.
///
/// BE-INPUT-004: `scope` originates from plan-authored `## Affected Files`
/// entries (via `compute-review-scope`'s `read_plan_affected`), so each path
/// is canonicalized and confined to the repo root before it is opened — an
/// absolute or traversing entry is skipped, never read into the review
/// payload. Missing and unreadable paths are likewise skipped (best-effort).
fn load_scope_files(
    context: &Map<String, Value>,
    repo: &Path,
) -> (Vec<ReviewScopeFile>, Vec<String>) {
    let Ok(canon_repo) = repo.canonicalize() else {
        return (Vec::new(), Vec::new());
    };
    let mut files = Vec::new();
    let mut refused = Vec::new();
    for path in string_array(context, "scope") {
        match classify_contained(&canon_repo, Path::new(&path)) {
            Contained::Inside(abs) => {
                if let Ok(content) = std::fs::read_to_string(&abs) {
                    files.push(ReviewScopeFile {
                        path,
                        content: Some(content),
                    });
                }
            }
            Contained::Missing => {}
            Contained::Outside => refused.push(path),
        }
    }
    (files, refused)
}

/// Give a result past the read size back the lists it moved to a file, so
/// every later step in the walk reads them whole, as it reads an inline
/// result's (spec 080).
///
/// A primitive bounded through `bounded_lists` returns `form: file` past
/// `[artifacts] read-size-bytes`, with its lists in the file `lists-file`
/// names, under the same keys the inline form carries them. The bound exists
/// for a host's tool-result cap; the walker emits no result to a host, so it
/// holds the lists whole. Reading them when the result arrives, before the
/// tally and the merge, is what keeps one result's file from being replaced
/// by a later result's `lists-file` before anything reads it. `form` and
/// `lists-file` stay as the primitive returned them. An inline result, or one
/// that is not an object, is left as it is. Returns the keys it put back, which
/// the walker names under [`RESTORED_LISTS`].
///
/// The file must hold every list `primitive`'s result counts
/// (`bounded_lists::counted_lists`), since a list it lacks would read as empty
/// at every later step: a counts-only result never reads as an empty scope
/// (066 scenario `scope-results-have-a-bounded-size`).
///
/// # Errors
///
/// [`PayloadError::ListsFileUnreadable`] when `lists-file` is absent or not a
/// string, or the file it names resolves outside the project, cannot be read,
/// does not hold a JSON object, or lacks a list the result counts.
pub(super) fn restore_lists(
    primitive: &str,
    result: &mut Value,
    repo: &Path,
) -> Result<Vec<String>, PayloadError> {
    let Value::Object(map) = result else {
        return Ok(Vec::new());
    };
    if map.get("form").and_then(Value::as_str) != Some("file") {
        return Ok(Vec::new());
    }
    let file = map
        .get("lists-file")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let unreadable = |reason: String| PayloadError::ListsFileUnreadable {
        path: file.clone(),
        reason,
    };
    if file.is_empty() {
        return Err(unreadable("the result names no list file".into()));
    }
    let canon_repo = repo
        .canonicalize()
        .map_err(|err| unreadable(err.to_string()))?;
    let abs = match classify_contained(&canon_repo, Path::new(&file)) {
        Contained::Inside(abs) => abs,
        Contained::Missing => return Err(unreadable("it does not exist".into())),
        Contained::Outside => return Err(unreadable("it resolves outside the project".into())),
    };
    let text = std::fs::read_to_string(&abs).map_err(|err| unreadable(err.to_string()))?;
    let lists: Value = serde_json::from_str(&text).map_err(|err| unreadable(err.to_string()))?;
    let Value::Object(lists) = lists else {
        return Err(unreadable("it holds no JSON object".into()));
    };
    for list in counted_lists(primitive, map) {
        if !lists.get(&list).is_some_and(Value::is_array) {
            return Err(unreadable(format!("it holds no `{list}` list")));
        }
    }
    // Only what the result does not carry inline is restored: a key it
    // does carry, such as `compute-review-scope`'s `diff-base`, keeps its
    // inline value and stays in the legacy tail (022's data model).
    let mut keys = Vec::new();
    for (key, value) in lists {
        if !map.contains_key(&key) {
            map.insert(key.clone(), value);
            keys.push(key);
        }
    }
    Ok(keys)
}

/// Load the pass's `selected` rule basenames (from `discover-rule-files`)
/// under `rules-dir` into `ReviewRuleFile` records. Unreadable files are
/// skipped.
fn load_rule_files(
    context: &Map<String, Value>,
    repo: &Path,
) -> (Vec<ReviewRuleFile>, Vec<String>) {
    let rules_dir = context
        .get("rules-dir")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Ok(canon_repo) = repo.canonicalize() else {
        return (Vec::new(), Vec::new());
    };
    // `rules-dir` and `selected` come from `discover-rule-files` (a directory
    // walk of trusted basenames), but the same BE-INPUT-004 containment check
    // is applied defensively so the reader cannot escape the repo regardless.
    let mut files = Vec::new();
    let mut refused = Vec::new();
    for name in string_array(context, "selected") {
        // The path the request names is repo-relative and joined with `/`
        // on every platform, as `scope-files` paths are; `Path::join`
        // would give a `\` on Windows.
        let rel = if rules_dir.is_empty() {
            name.clone()
        } else {
            format!("{}/{name}", rules_dir.trim_end_matches('/'))
        };
        match classify_contained(&canon_repo, Path::new(&rel)) {
            Contained::Inside(abs) => {
                if let Ok(content) = std::fs::read_to_string(&abs) {
                    files.push(ReviewRuleFile {
                        name,
                        content: Some(content),
                        path: Some(rel),
                    });
                }
            }
            Contained::Missing => {}
            Contained::Outside => refused.push(rel),
        }
    }
    (files, refused)
}

/// Read a context key as a `Vec<String>`, dropping non-string members.
/// Empty when the key is absent or not an array.
fn string_array(context: &Map<String, Value>, key: &str) -> Vec<String> {
    context
        .get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn build_write_code_request(
    context: &Map<String, Value>,
    repo: &Path,
    command_name: &str,
) -> Result<Value, PayloadError> {
    let feature = context
        .get("feature")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();

    let plan = load_plan_relevant_files(&feature, repo)?;
    let excerpts = load_constitution_excerpts(command_name, repo)?;
    let write_boundary = string_array(context, "write-boundary");
    let (task, task_unexaminable) = load_current_task(&feature, context, repo);

    let mut typed = WriteCodeRequest {
        constitution_excerpts: excerpts.excerpts,
        constitution_excerpts_unexaminable: excerpts.unexaminable,
        plan_relevant_files: plan.files,
        gitignore_unchecked: plan.gitignore_unchecked,
        write_boundary,
        task,
        task_unexaminable,
        content_form: None,
    };

    // Merge: typed prefix first (declaration order = cache-anchor order),
    // then legacy context fields that hosts may already parse (filtered:
    // no `llm:*` echoes or accumulated `findings` — the whole-session dump
    // eroded the cache anchor). Keys present in both prefer the typed value.
    // The secret-exfiltration refusal above has already run: a refused path
    // is never bounded, because it is never loaded.
    let mut value = typed_with_legacy_context(&typed, context);
    if !typed.plan_relevant_files.is_empty() && !fits(repo, &value)? {
        for file in &mut typed.plan_relevant_files {
            file.content = None;
        }
        typed.content_form = Some(ContentForm::Path);
        value = typed_with_legacy_context(&typed, context);
    }
    bound_lists(
        repo,
        "writeCode",
        value,
        &[
            "constitution-excerpts",
            "plan-relevant-files",
            "gitignore-unchecked",
            "write-boundary",
        ],
        Some(typed_keys(&typed)),
    )
}

/// Build the `writeSpecBody` request. All documented typed fields are
/// populated from the walker context and disk (mirroring
/// `build_assess_spec_quality_request`'s "typed even when bare"
/// discipline — a field the run cannot derive is an empty string, never a
/// dropped key):
///
/// - `template-path` / `template-content` — the template the running
///   command fills, resolved by [`load_template`].
/// - `section` — the section heading named by the step prose; empty when
///   the step fills a whole body rather than one section (`/ductus:specify`).
/// - `feature-description` — the `feature-description` context key the
///   host seeds from the slash command's `$ARGUMENTS`; empty when unset.
/// - `existing-content` — the section's current body in the file the
///   running command owns (plan.md for `/ductus:plan`, spec.md for
///   `/ductus:specify`, the upstream spec.md for `/ductus:fold`); omitted
///   when absent or empty.
/// - `fold-target` / `target-content` — `/ductus:fold` alone: the upstream
///   spec the branch-scoped spec's own `folds-into` names, whole
///   ([`fold_upstream`]), and `section` is the one its `routeFold` answer
///   chose ([`routed_fold_section`]), since step 6's prose names none.
///
/// Filtered legacy context fields follow the typed prefix for hosts that
/// already parse them. Past the read size `template-content`,
/// `existing-content` and `target-content` are absent, `existing-path` names
/// the file the section is read from and `target-path` the upstream spec,
/// `content-form` is `path`, and the legacy tail moves to a file
/// ([`bound_lists`]); a body not read stays as it is inline.
fn build_write_spec_body_request(
    context: &Map<String, Value>,
    repo: &Path,
    command_name: &str,
    step_prose: &str,
) -> Result<Value, PayloadError> {
    let fold = if command_name == "fold" {
        let spec_path = resolve_spec_path(context, repo)?;
        let spec_content = read_repo_file(repo, &spec_path).unwrap_or_default();
        let specs_root = crate::schema::paths::Paths::load(repo)?.specs_root;
        Some(fold_upstream(repo, &specs_root, &spec_content))
    } else {
        None
    };
    let section = match fold {
        Some(_) => routed_fold_section(context),
        None => extract_section_name(step_prose).unwrap_or_default(),
    };
    let (template_path, template_content) = load_template(command_name, repo)?;
    let feature_description = context
        .get("feature-description")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let existing = match &fold {
        _ if section.is_empty() => None,
        // The section is the upstream spec's, taken from the one read that
        // `target-content` carries, so the two never disagree, and never from
        // the branch-scoped spec the session's `path` names.
        Some(upstream) => upstream
            .body
            .as_deref()
            .and_then(|body| section_with_content(body, &section))
            .map(|body| (body, Some(upstream.rel.clone()))),
        None => {
            let feature = context.get("feature").and_then(Value::as_str);
            let path_hint = context.get("path").and_then(Value::as_str);
            read_existing_section(&section, feature, path_hint, repo, command_name)?
        }
    };
    let (existing_content, existing_path) = match existing {
        Some((body, file)) => (Some(body), file),
        None => (None, None),
    };
    let mut typed = WriteSpecBodyRequest {
        template_path,
        template_content: Some(template_content),
        section,
        feature_description,
        existing_content,
        // The inline form names no file for the section: the host has it.
        existing_path: None,
        fold_target: fold.as_ref().map(|upstream| upstream.target.clone()),
        target_content: fold
            .as_ref()
            .map(|upstream| upstream.body.clone().unwrap_or_default()),
        target_path: None,
        content_form: None,
    };
    let mut value = typed_with_legacy_context(&typed, context);
    // A template that was not found is `""` with no path, a section that
    // was not read is no `existing-content`, and an upstream spec that was not
    // read is `""` with no path: none is a body to bound.
    let template_read = !typed.template_path.is_empty();
    let target_read = fold
        .as_ref()
        .is_some_and(|upstream| upstream.body.is_some());
    if !fits(repo, &value)? && (template_read || existing_path.is_some() || target_read) {
        if template_read {
            typed.template_content = None;
        }
        if existing_path.is_some() {
            typed.existing_content = None;
            typed.existing_path = existing_path;
        }
        if let Some(upstream) = fold.filter(|_| target_read) {
            typed.target_content = None;
            typed.target_path = Some(upstream.rel);
        }
        typed.content_form = Some(ContentForm::Path);
        value = typed_with_legacy_context(&typed, context);
    }
    bound_lists(repo, "writeSpecBody", value, &[], Some(typed_keys(&typed)))
}

/// Resolve the template file the running command fills. `/ductus:plan` fills
/// plan sections from the plan template; `/ductus:specify` fills the spec
/// body from the spec template. Candidates, in order: the installed
/// adopter layout `{specs-root}/templates/<file>` (what `/ductus`
/// scaffolds and the command prose names), then the framework source
/// layout `framework/templates/spec/<file>` (the ductus repo itself).
/// Returns `(repo-relative path, content)` for the first candidate on
/// disk, or empty strings when the command fills no template or none
/// exists. A config file that cannot be read or parsed is an error, not an
/// absent spec root.
fn load_template(command_name: &str, repo: &Path) -> Result<(String, String), PayloadError> {
    let file = match command_name {
        "plan" => "plan.md",
        "specify" => "spec.md",
        _ => return Ok((String::new(), String::new())),
    };
    let specs_root = crate::schema::paths::Paths::load(repo)?.specs_root;
    for rel in crate::primitives::template_candidates(&specs_root, file) {
        if let Some(content) = read_repo_file(repo, &rel) {
            return Ok((rel, content));
        }
    }
    Ok((String::new(), String::new()))
}

/// Build the `askClarifyQuestion` request (reserved by the
/// clarify-command-acceleration scenario). Typed shape only, mirroring
/// `assessSpecQuality` — no legacy context dump:
///
/// - `spec-path` / `spec-content` — the spec under clarification,
///   resolved by [`resolve_spec_path`] and read repo-confined
///   (BE-INPUT-004); content empty when missing. Past the read size the
///   content is absent and `content-form` is `path`.
/// - `question` — an explicit `question` context value when the walker
///   seeds one (string, or object with `text`, an optional `section`, and,
///   for a scenario's question, the `scenario` and `file` `read-spec` gives
///   it), falling back to the first entry of `read-spec`'s merged
///   `open-questions` result.
fn build_ask_clarify_question_request(
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<Value, PayloadError> {
    let spec_path = resolve_spec_path(context, repo)?;
    let body = read_repo_file(repo, &spec_path);
    let read = body.is_some();
    let question = resolve_clarify_question(context, &spec_path);
    let mut typed = AskClarifyQuestionRequest {
        spec_path,
        spec_content: Some(body.unwrap_or_default()),
        question,
        content_form: None,
    };
    if !fits(repo, &typed)? && read {
        typed.spec_content = None;
        typed.content_form = Some(ContentForm::Path);
    }
    bound_lists(repo, "askClarifyQuestion", typed_only(&typed), &[], None)
}

/// Resolve the repo-relative path of the spec file the walker targets.
/// Preference order: an explicit `.md`-shaped `path` context value (the
/// analyze fixtures seed the spec file directly); `feature` joined under
/// the configured specs root; a directory-shaped `path` (the session
/// target's feature directory) joined with `spec.md`. Empty when the
/// context carries neither.
fn resolve_spec_path(context: &Map<String, Value>, repo: &Path) -> Result<String, PayloadError> {
    let path = context
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let is_markdown_file = Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
    if is_markdown_file {
        return Ok(path.to_string());
    }
    let feature = context
        .get("feature")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !feature.is_empty() {
        let specs_root = crate::schema::paths::Paths::load(repo)?.specs_root;
        return Ok(format!("{specs_root}/{feature}/spec.md"));
    }
    if !path.is_empty() {
        return Ok(format!("{path}/spec.md"));
    }
    Ok(String::new())
}

/// The walker-context key a clarify walk seeds with the question each
/// `askClarifyQuestion` round trip asks, removed after its round trip: one
/// per entry of `read-spec`'s `open-questions` and then of its
/// `scenario-open-questions` (spec 046, AC33), of the second alone on a
/// branch that stops, or of the targeted scenario's own questions on a
/// scenario-targeted walk ([`targeted_scenario_questions`]; spec 022, scenario
/// `exec-clarify-asks-each-open-question`, task 69).
pub(crate) const CLARIFY_QUESTION_KEY: &str = "question";

/// The open questions of the scenario a scenario-targeted `/{project}:clarify`
/// walk targets, which its step 6 asks alone (022 task 69): the session's
/// `scenario-path`, read with the parse the feature's scenario scan uses, each
/// entry shaped as a `scenario-open-questions` entry so its request names that
/// file as `scenario-path`. The path must name a file directly in the targeted
/// feature's `scenarios/`, the file a request built from the entry names, one
/// plain file name, never `.` or `..`, and stay in the project: the feature
/// argument's check refuses a link beneath the feature directory that leaves
/// it, and the path's own check one inside a directory that walk could not
/// list (`BE-INPUT-004`).
///
/// # Errors
///
/// [`PayloadError::ScenarioUnreadable`] when the session names no
/// `scenario-path`, names one that is not a file name directly in the feature's
/// `scenarios/`, or one that cannot be read, or names a feature that is no
/// feature argument; [`PayloadError::PathOutsideProject`] when the path, or a
/// link under the feature's directory, leaves the project;
/// [`PayloadError::ConfigUnreadable`] when the project config cannot be read.
pub(crate) fn targeted_scenario_questions(
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<Vec<Value>, PayloadError> {
    let path = context
        .get("scenario-path")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let unreadable = |reason: String| PayloadError::ScenarioUnreadable {
        path: path.to_string(),
        reason,
    };
    if path.is_empty() {
        return Err(unreadable(
            "the session targets a scenario but names no scenario-path".into(),
        ));
    }
    let feature = context
        .get("feature")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let root = crate::schema::paths::Paths::load(repo)?.specs_root;
    crate::primitives::validate_feature_argument(repo, &root, feature).map_err(
        |err| match err {
            crate::primitives::PrimitiveError::InvalidPath { path, .. } => {
                PayloadError::PathOutsideProject { path }
            }
            other => unreadable(other.to_string()),
        },
    )?;
    let dir = format!("{root}/{feature}/scenarios/");
    let Some(name) = path
        .strip_prefix(&dir)
        .filter(|name| !matches!(*name, "" | "." | "..") && !name.contains(['/', '\\']))
    else {
        return Err(unreadable(format!(
            "not a scenario of `{feature}`, whose scenarios are in `{dir}`"
        )));
    };
    let file = crate::primitives::contained_path(repo, path).map_err(|_| {
        PayloadError::PathOutsideProject {
            path: path.to_string(),
        }
    })?;
    let questions = crate::primitives::read_spec::scenario_file_questions(&file, name)
        .map_err(|err| unreadable(err.to_string()))?;
    Ok(questions
        .into_iter()
        .map(|question| serde_json::to_value(question).unwrap_or(Value::Null))
        .collect())
}

/// Resolve the question an `askClarifyQuestion` round trip carries. The
/// question the walker seeded under [`CLARIFY_QUESTION_KEY`] wins — the
/// clarify walk seeds one per open question; otherwise the first entry of
/// the merged `open-questions` result, which is what a walk with no
/// question list to fan out over sends. The typed shape is always present —
/// an unseeded context yields an empty question text. A seeded question
/// naming the `scenario` that carries it, as `read-spec`'s
/// `scenario-open-questions` entries do, names the `file` `read-spec` listed
/// that scenario under, beside `spec_path`, as its `scenario-path` (spec 046,
/// AC33).
fn resolve_clarify_question(context: &Map<String, Value>, spec_path: &str) -> ClarifyQuestion {
    if let Some(question) = context.get(CLARIFY_QUESTION_KEY) {
        if let Some(text) = question.as_str() {
            return ClarifyQuestion {
                text: text.to_string(),
                section: None,
                scenario_path: None,
            };
        }
        if let Some(object) = question.as_object() {
            return ClarifyQuestion {
                text: object
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                section: object
                    .get("section")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                scenario_path: object
                    .get("scenario")
                    .and(object.get("file"))
                    .and_then(Value::as_str)
                    .and_then(|file| scenario_file(spec_path, file)),
            };
        }
    }
    let text = context
        .get("open-questions")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|q| q.get("text"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    ClarifyQuestion {
        text,
        section: None,
        scenario_path: None,
    }
}

/// The repo-relative file a scenario question's answer is written to: the
/// `file` `read-spec` listed the scenario under, in `scenarios/` beside
/// `spec_path`. It is the listed name itself, never one rebuilt from the
/// slug, since the shared listing also takes an `.MD` extension or a
/// leading dot (spec 046, AC33). `None` for a name that is not one plain
/// file name, or a spec path with no directory.
fn scenario_file(spec_path: &str, file: &str) -> Option<String> {
    if file.is_empty() || file == "." || file == ".." || file.contains(['/', '\\']) {
        return None;
    }
    let (dir, _) = spec_path.rsplit_once('/')?;
    Some(format!("{dir}/scenarios/{file}"))
}

/// The groom decision tree's route vocabulary, in walk order (see the
/// groom-command-acceleration scenario: rule promotion → missing spec →
/// spec edit [`spec`] → scenario vs. chore → discard).
const INBOX_ROUTES: [&str; 5] = ["rule", "spec", "scenario", "chore", "discard"];

/// Build the `routeInboxItem` request (reserved by the
/// groom-command-acceleration scenario). Typed shape only — no legacy
/// context dump:
///
/// - `item-text` — the `item-text` context key (seeded per inbox item by
///   the groom walk); empty when unseeded.
/// - `routes` — the fixed [`INBOX_ROUTES`] vocabulary, so hosts need not
///   parse the command prose to learn the closed decision set.
/// - `available-specs` — every feature directory under the spec root,
///   sequential or branch-scoped, in corpus order, with each spec's
///   frontmatter `status` (status drives the
///   done → in-progress reopen consent on a scenario route).
/// - `candidates` — `derive-routing-candidates`' result threaded through the
///   walker context, present on the `/ductus:specify` path and absent on the
///   groom path. Omitted from the payload when empty, so groom's request is
///   byte-unchanged and the two entry points share one routing point rather
///   than growing a second tree.
/// - `unclaimed-paths` — the paths that result names and no spec's plan
///   claims, threaded the same way and omitted when empty.
///
/// Past the read size `available-specs`, which grows with the corpus,
/// `candidates` and `unclaimed-paths` move to a file ([`bound_lists`]); the
/// request carries no body.
///
/// `item-text` falls back to `description` — the key `/ductus:specify` seeds —
/// so the specify path needs no second context key for the same value.
fn build_route_inbox_item_request(
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<Value, PayloadError> {
    let item_text = context
        .get("item-text")
        .or_else(|| context.get("description"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let candidates = context
        .get("candidates")
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();
    let unclaimed_paths = context
        .get("unclaimed-paths")
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();
    let (available_specs, unread_specs) = load_available_specs(repo)?;
    let typed = RouteInboxItemRequest {
        item_text,
        routes: INBOX_ROUTES.iter().map(ToString::to_string).collect(),
        available_specs,
        candidates,
        unclaimed_paths,
        unread_specs,
    };
    bound_lists(
        repo,
        "routeInboxItem",
        typed_only(&typed),
        &[
            "available-specs",
            "candidates",
            "unclaimed-paths",
            "unread-specs",
        ],
        None,
    )
}

/// Scan the configured spec root for every feature directory, sequential or
/// branch-scoped, and read each spec's frontmatter `status`. A missing spec
/// root yields an empty list and an unreadable, malformed or
/// linked-out-of-the-project `spec.md` an empty status (the feature's existence
/// still matters to the router); a project config that cannot be read or
/// parsed is an error, and so is a spec root that leaves the project
/// ([`PayloadError::PathOutsideProject`]) or exists and cannot be listed
/// ([`PayloadError::ConfigUnreadable`], its message naming the root). In corpus order
/// ([`crate::primitives::feature_dir_cmp`]) for deterministic payloads. Beside
/// them, each feature directory whose name is not UTF-8, named lossily
/// ([`crate::primitives::ListedPaths`]): unread, and no target, since its lossy
/// name opens nothing.
fn load_available_specs(repo: &Path) -> Result<(Vec<RouteInboxSpec>, Vec<String>), PayloadError> {
    let specs_root = crate::schema::paths::Paths::load(repo)?.specs_root;
    // The listing opens the spec root: a root that is, or runs through, a link
    // out of the project is refused, never listed.
    let listed = refuse_outside(
        crate::primitives::list_feature_dirs(repo, &specs_root),
        &specs_root,
    )?;
    let specs = listed
        .decoded
        .into_iter()
        .map(|slug| {
            let status = read_spec_status(repo, &format!("{specs_root}/{slug}/spec.md"));
            RouteInboxSpec {
                feature: slug,
                status,
            }
        })
        .collect();
    Ok((specs, listed.undecodable))
}

/// The fold decision's route vocabulary. Two leaves, and deliberately not
/// [`INBOX_ROUTES`]: that set answers "where in the corpus does this work
/// belong", while this one answers "what shape does content whose home is
/// already known take once it arrives". Widening the inbox set to carry a
/// second question would break the closedness its other callers rely on.
const FOLD_ROUTES: [&str; 2] = ["body-edit", "scenario"];

/// Build the `routeFold` request for one branch-scoped spec. Typed shape
/// only — no legacy context dump:
///
/// - `feature` / `spec-content` — the branch-scoped spec resolved through
///   the same `path`/`feature` preference every other builder uses, read
///   off disk. Past the read size the content is absent, `spec-path` names
///   the file and `content-form` is `path`.
/// - `scenarios` — the scenarios it carries, sorted by slug, then any the
///   listing could not offer, detail-less. Context rather
///   than subjects: a scenario is already an organizational split and
///   crosses over unchanged, so what the route decides is the body's shape.
/// - `fold-target` — read from the spec's own `folds-into` frontmatter, not
///   from a context key. The field *is* the record of where this spec
///   belongs, so taking the target from anywhere else would let a walker
///   fold a spec somewhere it never claimed to go.
/// - `target-content` / `target-status` / `target-sections` — the upstream
///   spec, without which "which section" has no answer the router could
///   give. The section list is what keeps it naming a heading the file
///   actually has. Past the read size `target-content` is absent and
///   `target-path` names the file; the status and sections stay inline.
///
/// An unreadable spec file yields an empty string rather than an error,
/// matching every sibling builder; a project config that cannot be read or
/// parsed is an error. A missing target is not
/// special-cased here — `retire-feature` refuses on it at the end of the
/// fold, which is the moment that check can be made honestly.
fn build_route_fold_request(
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<Value, PayloadError> {
    let spec_path = resolve_spec_path(context, repo)?;
    let spec_body = read_repo_file(repo, &spec_path);
    let spec_content = spec_body.clone().unwrap_or_default();
    let specs_root = crate::schema::paths::Paths::load(repo)?.specs_root;
    let feature = spec_path
        .strip_prefix(&format!("{specs_root}/"))
        .and_then(|rest| rest.split('/').next())
        .unwrap_or_default()
        .to_string();

    let scenarios = load_fold_source_scenarios(repo, &specs_root, &feature)?;

    let FoldUpstream {
        target: fold_target,
        rel: target_rel,
        body: target_body,
    } = fold_upstream(repo, &specs_root, &spec_content);
    let target_content = target_body.clone().unwrap_or_default();
    let target_status =
        crate::primitives::frontmatter_status(&target_content, Path::new(&target_rel))
            .unwrap_or_default();
    let target_sections = section_headings(&target_content);

    let mut typed = RouteFoldRequest {
        feature,
        spec_path: None,
        spec_content: Some(spec_content),
        scenarios,
        fold_target,
        target_content: Some(target_content),
        target_path: None,
        target_status,
        target_sections,
        routes: FOLD_ROUTES.iter().map(ToString::to_string).collect(),
        content_form: None,
    };
    // Past the read size each body that was read becomes a path the host
    // reads; one that was not read stays the empty string it is inline. The
    // target is named by the spec's own `folds-into`, so a target that was
    // read implies a spec that was.
    if !fits(repo, &typed)? && spec_body.is_some() {
        typed.spec_content = None;
        typed.spec_path = Some(spec_path);
        if target_body.is_some() {
            typed.target_content = None;
            typed.target_path = Some(target_rel);
        }
        typed.content_form = Some(ContentForm::Path);
    }
    bound_lists(
        repo,
        "routeFold",
        typed_only(&typed),
        &["scenarios", "target-sections"],
        None,
    )
}

/// The fields `/{project}:link`'s registration step prompts for, in its order.
pub(crate) const REGISTER_SERVICE_FIELDS: [&str; 4] = ["alias", "repo", "path", "description"];

/// The request for `/{project}:link`'s registration step (spec 022, scenario
/// `link-registration-is-an-extension-point`): each field an `alias=`,
/// `repo=`, `path=` or `description=` argument supplied, the names of the
/// rest in `missing`, and every entry `[services]` registers, read through
/// the registry's one reader, so a config it refuses halts the walk here
/// rather than reading as no registry. A walk of `link` is seeded with no
/// session target (`ductus exec` drops it), so a `path` here is the
/// operator's argument, never the targeted spec directory. Past the read size
/// `registered` moves to the lists file.
fn build_register_service_request(
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<Value, PayloadError> {
    let [alias, repo_url, path, description] = REGISTER_SERVICE_FIELDS
        .map(|key| context.get(key).and_then(Value::as_str).map(str::to_string));
    let missing = REGISTER_SERVICE_FIELDS
        .iter()
        .zip([&alias, &repo_url, &path, &description])
        .filter(|(_, value)| value.is_none())
        .map(|(key, _)| (*key).to_string())
        .collect();
    let registered = crate::primitives::resolve_references::load_services(repo)?
        .0
        .into_iter()
        .map(|(alias, entry)| RegisteredService {
            alias,
            repo: entry.repo,
        })
        .collect();
    let typed = RegisterServiceRequest {
        alias,
        repo: repo_url,
        path,
        description,
        missing,
        registered,
    };
    bound_lists(
        repo,
        "registerService",
        typed_only(&typed),
        &["registered"],
        None,
    )
}

/// The scenarios a branch-scoped spec carries, sorted by slug through the
/// shared [`crate::primitives::list_scenario_files`] listing — the same set
/// `check-artifacts` derives scenario slugs from — each slug the file's stem
/// by `read-spec`'s own derivation, so the fold sees exactly what the artifact
/// checks see, whatever case the extension is in. An entry the listing could
/// not offer follows the listed ones, detail-less.
///
/// # Errors
///
/// [`PayloadError::ScenariosUnlistable`] when the listing names the directory
/// itself, which it refused a listing or could not return an entry of, so the
/// fold cannot account for every scenario it would retire (task 81).
fn load_fold_source_scenarios(
    repo: &Path,
    specs_root: &str,
    feature: &str,
) -> Result<Vec<FoldSourceScenario>, PayloadError> {
    let scenarios_rel = format!("{specs_root}/{feature}/scenarios");
    // `feature` is the segment of the walker context's `path`: the directory
    // is refused when it, or anything above it, leaves the project, and a
    // scenario file that is a link out is kept as the detail-less entry an
    // unreadable one is, its `section` never read.
    refuse_outside(
        crate::primitives::validate_contained(repo, &scenarios_rel),
        &scenarios_rel,
    )?;
    let scenarios_dir = repo.join(&scenarios_rel);
    let listed = crate::primitives::list_scenario_files(&scenarios_dir);
    // A directory that refuses a listing, or an entry the directory read could
    // not return, has no name to keep, and a fold that went on would retire
    // scenarios it never saw: halt.
    if listed.unreadable.contains(&scenarios_dir) {
        return Err(PayloadError::ScenariosUnlistable {
            path: scenarios_rel,
            reason: listed
                .refusal
                .unwrap_or_else(|| "the directory read could not return an entry".to_string()),
        });
    }
    // An entry the listing could not offer as a scenario (a dangling link, a
    // name that is not UTF-8) is kept as the detail-less entry an unreadable one
    // is, slug lossy, so the fold names every scenario it found.
    let unreadable = listed.unreadable.iter().map(|path| FoldSourceScenario {
        slug: crate::primitives::read_spec::scenario_slug(
            &path.file_name().unwrap_or_default().to_string_lossy(),
        ),
        section: String::new(),
    });
    Ok(listed
        .files
        .into_iter()
        .map(|name| {
            let contained =
                !crate::primitives::leaves_project(repo, &format!("{scenarios_rel}/{name}"));
            FoldSourceScenario {
                slug: crate::primitives::read_spec::scenario_slug(&name),
                section: contained
                    .then(|| crate::primitives::read_scenario_section(&scenarios_dir.join(&name)))
                    .flatten()
                    .unwrap_or_default(),
            }
        })
        .chain(unreadable)
        .collect())
}

/// The upstream spec a branch-scoped spec folds into, as `/{project}:fold`'s
/// `routeFold` and `writeSpecBody` requests both carry it.
struct FoldUpstream {
    /// The feature the spec's own `folds-into` names; empty when it names
    /// none.
    target: String,
    /// Its `spec.md`, from the project root.
    rel: String,
    /// That file's text, `None` when it was not read: no target, a target
    /// leaving the project, or a file that is missing or unreadable.
    body: Option<String>,
}

/// Read the upstream spec `spec_content`'s `folds-into` names. The target is
/// taken from the spec itself, never from a context key, so a walk can fold a
/// spec only where it claimed to go.
fn fold_upstream(repo: &Path, specs_root: &str, spec_content: &str) -> FoldUpstream {
    let target = folds_into(spec_content).unwrap_or_default();
    let rel = format!("{specs_root}/{target}/spec.md");
    // Read through the contained helper, not `fs::read_to_string`.
    // `folds-into` is hand-authored frontmatter, so it is an artifact-supplied
    // value flowing into a filesystem path — the case BE-INPUT-004 governs and
    // the case `read_repo_file`'s canonicalize-and-contain check exists for.
    // Nothing guarantees `validate-frontmatter` ran first, and the content
    // read here is shipped to the host, so a `folds-into` carrying `../`
    // would exfiltrate a `spec.md` from outside the repo. The source spec
    // each caller read goes through this helper too; this is the same read.
    let body = if target.is_empty() {
        None
    } else {
        read_repo_file(repo, &rel)
    };
    FoldUpstream { target, rel, body }
}

/// Whether `/{project}:fold`'s step 4 `routeFold` answer, `llm:routeFold`,
/// took the body-edit route: `false` on the scenario route or with no answer.
/// Step 6, the body edit, is that route's alone, so the walker skips it
/// otherwise and its request names no section (022 tasks 73 and 75).
pub(super) fn routed_to_a_body_edit(context: &Map<String, Value>) -> bool {
    context
        .get("llm:routeFold")
        .and_then(|answer| answer.get("route"))
        .and_then(Value::as_str)
        == Some("body-edit")
}

/// The section `/{project}:fold`'s `routeFold` answer named for a body edit:
/// `llm:routeFold`'s `section` on the body-edit route
/// ([`routed_to_a_body_edit`]), and empty on the scenario route or with no
/// answer, since only that route names one.
fn routed_fold_section(context: &Map<String, Value>) -> String {
    if !routed_to_a_body_edit(context) {
        return String::new();
    }
    context["llm:routeFold"]
        .get("section")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// A spec's declared `folds-into` target, read from its frontmatter block.
///
/// Scanned rather than deserialized so a frontmatter carrying an unrelated
/// malformed key still yields the target: this builder feeds a decision the
/// operator confirms, and refusing to route because some other field is
/// wrong would be a worse failure than routing on the field that parsed.
fn folds_into(spec_content: &str) -> Option<String> {
    use crate::primitives::spec_links::is_frontmatter_fence;

    let mut lines = spec_content.lines();
    if lines
        .next()
        .is_none_or(|first| !is_frontmatter_fence(first))
    {
        return None;
    }
    for line in lines {
        if is_frontmatter_fence(line) {
            return None;
        }
        if let Some(value) = line.strip_prefix("folds-into:") {
            let bare = value.trim().trim_matches(['"', '\'']);
            if !bare.is_empty() {
                return Some(bare.to_string());
            }
        }
    }
    None
}

/// The `##` headings of a spec body, in body order, with fenced regions
/// skipped — a `## ` inside a code block is an example, not a section, and
/// offering one as a fold destination would name a place that does not
/// exist.
fn section_headings(content: &str) -> Vec<String> {
    let mut headings = Vec::new();
    let mut fences = Fences::default();
    for line in content.lines() {
        if fences.holds(line.trim_start()) {
            continue;
        }
        if let Some(text) = line.strip_prefix("## ") {
            headings.push(text.trim().to_string());
        }
    }
    headings
}

/// Read a spec file's frontmatter `status`, best-effort: empty string when the
/// file is missing, is outside the project ([`read_repo_file`]'s containment),
/// or its frontmatter does not parse. `rel` is project-relative.
fn read_spec_status(repo: &Path, rel: &str) -> String {
    let Some(content) = read_repo_file(repo, rel) else {
        return String::new();
    };
    crate::primitives::frontmatter_status(&content, &repo.join(rel)).unwrap_or_default()
}

/// Build the `verifyCriteria` request for `/{project}:review`'s criteria
/// step (066 task 27). Typed shape only, mirroring `askClarifyQuestion` — no legacy
/// context dump:
///
/// - `spec-path` / `spec-content` — the spec under verification,
///   resolved by [`resolve_spec_path`] and read repo-confined
///   (BE-INPUT-004); content empty when missing. Past the read size the
///   content is absent and `content-form` is `path`.
/// - `criteria` — the merged `acceptance-criteria` result of the
///   review's `read-spec` step (its step 7.1), indexed in body order (the same
///   0-based addressing `mark-criterion` consumes). Empty when the
///   context carries no criteria — the typed shape is always present.
fn build_verify_criteria_request(
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<Value, PayloadError> {
    let spec_path = resolve_spec_path(context, repo)?;
    let body = read_repo_file(repo, &spec_path);
    let read = body.is_some();
    let criteria = context
        .get("acceptance-criteria")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(index, criterion)| VerifyCriterion {
                    index: u32::try_from(index).unwrap_or(u32::MAX),
                    text: criterion
                        .get("text")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    checked: criterion
                        .get("checked")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default();
    let mut typed = VerifyCriteriaRequest {
        spec_path,
        spec_content: Some(body.unwrap_or_default()),
        criteria,
        content_form: None,
    };
    if !fits(repo, &typed)? && read {
        typed.spec_content = None;
        typed.content_form = Some(ContentForm::Path);
    }
    bound_lists(
        repo,
        "verifyCriteria",
        typed_only(&typed),
        &["criteria"],
        None,
    )
}

/// The walker-context key an `/analyze` walk seeds with the rule each
/// `assessSpecQuality` round trip assesses (spec 060). The walker loops a
/// step over the loaded rules of its tier and seeds one rule per request, as
/// a clarify loop seeds one `question` per round trip, then removes the key.
pub(crate) const ASSESSED_RULE_KEY: &str = "assessed-rule";

/// Walker context key the walker seeds beside [`ASSESSED_RULE_KEY`] for each
/// `assessSpecQuality` round trip: the basenames of the rule files the walk
/// loaded ([`LoadedRules::files`]), removed with the rule (spec 060).
pub(crate) const LOADED_RULE_FILES_KEY: &str = "loaded-rule-files";

/// Walker context key the walker seeds beside [`LOADED_RULE_FILES_KEY`]: the
/// rules `[[review.disabled-rules]]` stands down ([`LoadedRules::disabled_rules`]),
/// removed with the rule (spec 025, AC12).
pub(crate) const DISABLED_RULES_KEY: &str = "disabled-rules";

/// The context key holding `compute-review-scope`'s `re-enabled` block, which
/// every `performReview` request names (spec 025, AC23).
pub(crate) const RE_ENABLED_KEY: &str = "re-enabled";

/// Build the `assessSpecQuality` request for one rule's Verification read
/// (`/ductus:analyze` steps 11–12). Typed fields sourced from the walker
/// context and disk:
///
/// - `spec-path` — the spec file the context's `path` names (seeded by
///   `/ductus:target` as the spec directory, echoed by `read-spec` as the
///   file).
/// - `spec-content` — the spec read off disk, repo-confined
///   (BE-INPUT-004); empty when missing or out of repo. The walker sends
///   one request per rule, so past the read size the content is absent and
///   `content-form` is `path`, and the host reads `spec-path`.
/// - `rule` — the rule the walker seeded under [`ASSESSED_RULE_KEY`]: its
///   ID, its Verification phrase, and the tier its Statement carries (see
///   [`load_rules`]). The walker seeds one for every request it sends, so an
///   unseeded context yields the empty rule only when this builder is
///   called outside a walk.
/// - `loaded-rule-files` — the basenames the walker seeded under
///   [`LOADED_RULE_FILES_KEY`], against which the host evaluates a
///   Verification's "where `{file}` is also loaded" yield.
/// - `disabled-rules` — the rule IDs the walker seeded under
///   [`DISABLED_RULES_KEY`], absent when none: a case the Verification
///   hands to one of them is judged under the rule asked about wherever its
///   Statement covers it (spec 025, AC12).
///
/// Unlike `writeCode`, no legacy context fields are appended: the data
/// model documents the bare typed shape for this point, and the previous
/// raw walker-context dump is exactly the behavior this builder replaces.
fn build_assess_spec_quality_request(
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<Value, PayloadError> {
    let spec_path = context
        .get("path")
        .and_then(Value::as_str)
        .map(|path| super::spec_file(repo, path))
        .unwrap_or_default();
    let body = read_repo_file(repo, &spec_path);
    let read = body.is_some();
    let rule = context
        .get(ASSESSED_RULE_KEY)
        .and_then(|rule| serde_json::from_value::<AssessSpecQualityRule>(rule.clone()).ok())
        .unwrap_or_else(|| AssessSpecQualityRule {
            id: String::new(),
            statement: String::new(),
            verification: String::new(),
            severity: RuleSeverity::Unspecified,
        });
    let mut typed = AssessSpecQualityRequest {
        spec_path,
        spec_content: Some(body.unwrap_or_default()),
        rule,
        loaded_rule_files: string_array(context, LOADED_RULE_FILES_KEY),
        disabled_rules: string_array(context, DISABLED_RULES_KEY),
        content_form: None,
    };
    if !fits(repo, &typed)? && read {
        typed.spec_content = None;
        typed.content_form = Some(ContentForm::Path);
    }
    bound_lists(
        repo,
        "assessSpecQuality",
        typed_only(&typed),
        &["loaded-rule-files", "disabled-rules"],
        None,
    )
}

/// Read a repo-relative file with the BE-INPUT-004 containment check.
/// `None` when `rel` is empty, the repo cannot be canonicalized, the path
/// escapes the repo, or the file is missing/unreadable.
fn read_repo_file(repo: &Path, rel: &str) -> Option<String> {
    if rel.is_empty() {
        return None;
    }
    let canon_repo = repo.canonicalize().ok()?;
    match classify_contained(&canon_repo, Path::new(rel)) {
        Contained::Inside(abs) => std::fs::read_to_string(abs).ok(),
        Contained::Missing | Contained::Outside => None,
    }
}

/// Map an `assessSpecQuality` step's rule-tier phrase to the tier of rules
/// the step asks about: `MUST-tier` → `Must`, `SHOULD-tier` → `Should`,
/// `INFO-tier` → `Info` (case-insensitive). [`RuleSeverity::Unspecified`]
/// when the prose names no tier. The tier selects which loaded rules a step
/// covers; it never assigns a tier to a rule, which carries its own
/// (spec 060, AC1).
pub(crate) fn severity_from_step_prose(prose: &str) -> RuleSeverity {
    let lower = prose.to_lowercase();
    for tier in [RuleSeverity::Must, RuleSeverity::Should, RuleSeverity::Info] {
        if lower.contains(&format!("{}-tier", tier.as_str())) {
            return tier;
        }
    }
    RuleSeverity::Unspecified
}

/// The rules an `/analyze` walk assesses, read once from its `rule-files`
/// at the walk's first `assessSpecQuality` step (spec 060).
#[derive(Default)]
pub(crate) struct LoadedRules {
    /// Rules carrying a tier and a Verification, in `rule-files` order and
    /// heading order within a file — the order requests go out in.
    pub(crate) assessable: Vec<AssessSpecQualityRule>,
    /// Rule sections with no Verification, or whose Statement carries no
    /// RFC 2119 keyword: loaded, and never asked about.
    pub(crate) unassessable: u32,
    /// Listed rule files that could not be read, whose rules cannot even be
    /// counted.
    pub(crate) unreadable_files: u32,
    /// Basenames of the listed rule files that were read, in `rule-files`
    /// order: the files whose rules the walk assessed, and so the only ones
    /// a load-conditioned yield may name as loaded.
    pub(crate) files: Vec<String>,
    /// Where each assessable rule stands against the feature's stored
    /// verdicts (spec 082), so the walk asks only about those with no current
    /// one; `None` when the walk names no feature that exists, which judges
    /// every rule.
    pub(crate) standing: Option<rule_verdicts::Standing>,
    /// The rules the feature's spec holds a well-formed departure entry for
    /// (spec 073): a fired answer for one is `waived`, never a finding.
    /// Empty when the walk names no feature that exists.
    pub(crate) departed: std::collections::BTreeSet<String>,
    /// A line per `[[review.disabled-rule-files]]` entry, as a review's
    /// selection words it, for the walk to emit: a listed file an entry
    /// disables is read by no assessment, its rules asked about by no request
    /// (spec 025, AC10), then a line per `[[review.disabled-rules]]` entry.
    pub(crate) disabled_notices: Vec<String>,
    /// The rules `[[review.disabled-rules]]` stands down, sorted: no request
    /// asks about one, and each request names them beside
    /// `loaded-rule-files`, so a hand-off to one returns to its handing rule
    /// (spec 025, AC11 and AC12).
    pub(crate) disabled_rules: Vec<String>,
}

impl LoadedRules {
    /// Whether the walk loaded no rule section at all — a rule set with only
    /// unassessable rules is not empty, since each is recorded on its own.
    pub(crate) fn is_empty(&self) -> bool {
        self.assessable.is_empty() && self.unassessable == 0
    }
}

/// Read every file the context's `rule-files` lists, repo-confined
/// (BE-INPUT-004), but those `[[review.disabled-rule-files]]` stands down
/// (spec 025, AC10), and sort its rule sections, but those
/// `[[review.disabled-rules]]` stands down (AC11), into those a request can
/// assess and those it cannot. A rule's tier is its Statement's RFC 2119
/// keyword, never the asking step's ([`RuleSection::tier`]).
///
/// # Errors
///
/// [`PayloadError::ConfigUnreadable`] for a malformed disabled entry, which
/// halts the walk as it halts a review (`CFG-ENV-008`). As [`feature_dir`]:
/// the feature the walk names is read for the stored verdicts and the
/// departure entries, and one that cannot be resolved halts the walk instead
/// of reading as a feature with none.
pub(crate) fn load_rules(
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<LoadedRules, PayloadError> {
    let mut disabled = crate::primitives::discover_rule_files::disabled_set(repo)?;
    let mut loaded = LoadedRules {
        disabled_notices: std::mem::take(&mut disabled.notices),
        disabled_rules: disabled.rules.clone(),
        ..LoadedRules::default()
    };
    let mut digested: Vec<rule_verdicts::LoadedRuleFile> = Vec::new();
    for rel in string_array(context, "rule-files") {
        if disabled.disables(&rel) {
            continue;
        }
        let Some(rule_file) = read_repo_file(repo, &rel) else {
            loaded.unreadable_files += 1;
            continue;
        };
        if let Some(name) = Path::new(&rel).file_name().and_then(|name| name.to_str()) {
            loaded.files.push(name.to_string());
            // `standing` walks the judged rules alone, its precondition; the
            // walk reads it only for the rules it asks about, filtered below.
            digested.push(
                rule_verdicts::LoadedRuleFile::read(&rel, &rule_file).without(&disabled.rules),
            );
        }
        for section in parse_rule_sections(&rule_file) {
            // A disabled rule is asked about by no request and counted
            // nowhere, since no run judges it (spec 025, AC11).
            if disabled.disables_rule(&section.id) {
                continue;
            }
            let tier = section.tier();
            match (tier, section.verification) {
                (Some(severity), Some(verification)) => {
                    loaded.assessable.push(AssessSpecQualityRule {
                        id: section.id,
                        statement: section.statement,
                        verification,
                        severity,
                    });
                }
                _ => loaded.unassessable += 1,
            }
        }
    }
    let feature_dir = feature_dir(context, repo)?;
    loaded.standing = feature_dir.as_ref().map(|feature_dir| {
        rule_verdicts::standing(repo, feature_dir, &digested, &loaded.disabled_rules)
    });
    // A spec the walk cannot read departs from nothing: the tally then counts
    // as it did before departures, and `write-analysis`, which reads the same
    // spec, refuses nothing it did not already.
    loaded.departed = feature_dir
        .and_then(|dir| std::fs::read_to_string(dir.join("spec.md")).ok())
        .map(|content| {
            rule_verdicts::departure_entries(&content)
                .into_keys()
                .collect()
        })
        .unwrap_or_default();
    Ok(loaded)
}

/// The directory of the feature the walk targets, when it names one that
/// exists under the project's spec root.
///
/// # Errors
///
/// A project config that cannot be read or parsed, or whose `specs-root` is
/// invalid, as every reader of it halts (`CFG-ENV-008`); and
/// [`PayloadError::PathOutsideProject`] for a feature that leaves the project,
/// by its own name or by a link beneath its directory. Neither reads as a walk
/// that names no feature.
fn feature_dir(
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<Option<std::path::PathBuf>, PayloadError> {
    let Some(feature) = context.get("feature").and_then(Value::as_str) else {
        return Ok(None);
    };
    let root = crate::schema::paths::Paths::load(repo)?.specs_root;
    refuse_outside(
        crate::primitives::validate_feature_argument(repo, &root, feature),
        &format!("{root}/{feature}"),
    )?;
    let dir = repo.join(&root).join(feature);
    Ok(dir.is_dir().then_some(dir))
}

/// The task `writeCode` implements, from `tasks.md` by the walker context's
/// `task-number` (the first incomplete task when it seeds none, and none when
/// every task is complete), with the reason it could not be that task: `None`
/// when it was found.
///
/// A task that was not examined reads differently from a task that has no
/// subtasks (`QUAL-CLAIM-001`): the walk names no feature, `tasks.md` could
/// not be read, it holds no task by that number, or it holds no incomplete
/// task when the walk seeds none. The reason carries no
/// error text, which can name an absolute path, and the request rides to a
/// host.
fn load_current_task(
    feature: &str,
    context: &Map<String, Value>,
    repo: &Path,
) -> (WriteCodeTask, Option<String>) {
    let task_number = context
        .get("task-number")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let unexamined = |reason: String| {
        (
            WriteCodeTask {
                number: task_number.clone(),
                heading: String::new(),
                subtasks: Vec::new(),
            },
            Some(reason),
        )
    };
    if feature.is_empty() {
        return unexamined("no-feature: the walk names no feature".into());
    }
    let args = ReadTasksArgs {
        feature: feature.to_string(),
    };
    let Ok(result) = read_tasks::compute(&args, repo) else {
        return unexamined(format!("tasks-unreadable: {feature}"));
    };
    // Locate by explicit task-number; fall back to the first incomplete
    // task when the context did not seed one.
    let task = if task_number.is_empty() {
        result
            .tasks
            .iter()
            .find(|t| t.subtasks.iter().any(|s| !s.checked))
    } else {
        result.tasks.iter().find(|t| t.number == task_number)
    };
    match task {
        Some(t) => (
            WriteCodeTask {
                number: t.number.clone(),
                heading: t.heading.clone(),
                subtasks: t.subtasks.iter().map(|s| s.text.clone()).collect(),
            },
            None,
        ),
        None if task_number.is_empty() && result.tasks.is_empty() => {
            unexamined(format!("task-not-found: {feature} holds no task"))
        }
        None if task_number.is_empty() => unexamined(format!(
            "task-not-found: {feature} holds no incomplete task"
        )),
        None => unexamined(format!("task-not-found: {task_number} in {feature}")),
    }
}

/// The files [`load_plan_relevant_files`] sends, and what the `.gitignore`
/// layer of its secret guard could not check for them (`gitignore-unchecked`).
#[derive(Debug, Default)]
struct PlanRelevantScan {
    files: Vec<PlanRelevantFile>,
    gitignore_unchecked: Vec<String>,
}

fn load_plan_relevant_files(feature: &str, repo: &Path) -> Result<PlanRelevantScan, PayloadError> {
    if feature.is_empty() {
        return Ok(PlanRelevantScan::default());
    }
    // Canonicalize repo once so the containment check below operates on the
    // resolved form (e.g., macOS `/var/folders/...` → `/private/var/...`).
    // A non-canonicalizable repo path mirrors the "no plan, no files" posture.
    let Ok(canon_repo) = repo.canonicalize() else {
        return Ok(PlanRelevantScan::default());
    };
    // `feature` arrives in the walker context: the plan is read only from a
    // feature directory that stays in the project, link-free beneath it, as
    // `feature_dir` and the feature-argument primitives hold it.
    let specs_root = crate::schema::paths::Paths::load(&canon_repo)?.specs_root;
    refuse_outside(
        crate::primitives::validate_feature_argument(repo, &specs_root, feature),
        &format!("{specs_root}/{feature}/plan.md"),
    )?;
    let plan_path = canon_repo.join(&specs_root).join(feature).join("plan.md");
    let Ok(plan_content) = std::fs::read_to_string(&plan_path) else {
        return Ok(PlanRelevantScan::default());
    };
    let paths = crate::primitives::parse_affected_files(&plan_content);
    // Discover the git repo once, above the loop (BE-QUERY-001): the prior
    // per-path `Repository::discover` re-walked the filesystem for every
    // Affected Files entry. A project no work tree the runtime can open
    // contains (no repository, a bare one, a work tree `core.worktree` moved,
    // a configuration that does not parse) yields none, so no file is asked
    // about, and the request says so with `no-work-tree` (022 task 82). Git
    // reads ignore rules by the path from the work tree, which is not the
    // project root when the project sits in a subdirectory of its repository:
    // asked by the project-relative path, the project's own `.gitignore`
    // never applied, and a root pattern could refuse a path it does not name
    // (spec 059).
    let git_repo = crate::primitives::ProjectRepository::discover(&canon_repo).ok();
    let mut ignore_files = git_repo
        .as_ref()
        .map(|project| IgnoreFiles::new(project.work_tree_root(&canon_repo)));
    let mut out = Vec::new();
    let mut gitignore_unchecked = Vec::new();
    for rel in paths {
        if let Some(pattern) = secret_pattern(&rel) {
            return Err(PayloadError::SecretExfiltration {
                path: rel,
                pattern: pattern.into(),
            });
        }
        // Containment runs before the gitignore query. libgit2 answers
        // "ignored" for any path containing `..`, so asked first it refused
        // an escape under the `.gitignore` label in every git repository, and
        // the `out-of-repo` label this check exists to give never appeared
        // there. The refusal held either way; the label named the wrong cause.
        let canon_abs = match classify_contained(&canon_repo, Path::new(&rel)) {
            // Planned-new file or rename target — omit, don't error.
            // (`canonicalize` errors on missing files; existing behavior
            // preserved.) Nothing is read, so there is nothing to ask git
            // about.
            Contained::Missing => continue,
            // Path traversal: `../foo`, absolute path, or symlink whose
            // canonical target escapes the repo root. BE-INPUT-004
            // defense-in-depth — the basename-only secret-pattern check
            // above doesn't catch this class.
            Contained::Outside => {
                return Err(PayloadError::SecretExfiltration {
                    path: rel,
                    pattern: "out-of-repo".into(),
                });
            }
            Contained::Inside(abs) => abs,
        };
        // The checks below ask about the file that is read, by its name from
        // the project root, never by the plan's spelling of it. The plan may
        // write an absolute path, a `.`, `..` or `//` segment, or a symlink
        // with a harmless name: asked by the raw text, libgit2 matched no
        // anchored pattern against `proj//<absolute>` and refused `src/../x`
        // as ignored, and a link named `notes.txt` sent the `.env` it points
        // at. The entry's own name was checked for a secret pattern above.
        let Some(target) = project_relative(&canon_repo, &canon_abs) else {
            // A name that is not UTF-8 cannot be asked about, so nothing is
            // read rather than something sent unexamined.
            continue;
        };
        if let Some(pattern) = secret_pattern(&target) {
            return Err(PayloadError::SecretExfiltration {
                path: rel,
                pattern: pattern.into(),
            });
        }
        // What the layer could not check for this file, kept only once the
        // file is read and sent.
        let mut notes = Vec::new();
        if let (Some(project), Some(ignore_files)) = (git_repo.as_ref(), ignore_files.as_mut()) {
            let git_path = project.to_git(&target);
            ignore_files.note_unreadable(&git_path, &mut notes);
            let answer = project
                .repository
                .status_should_ignore(Path::new(&git_path));
            if gitignore_verdict(answer, &rel, &mut notes) {
                return Err(PayloadError::SecretExfiltration {
                    path: rel,
                    pattern: ".gitignore".into(),
                });
            }
        }
        let Ok(content) = std::fs::read_to_string(&canon_abs) else {
            continue;
        };
        for note in notes {
            if !gitignore_unchecked.contains(&note) {
                gitignore_unchecked.push(note);
            }
        }
        out.push(PlanRelevantFile {
            path: rel,
            content: Some(content),
        });
    }
    if git_repo.is_none() && !out.is_empty() {
        gitignore_unchecked.push("no-work-tree".into());
    }
    Ok(PlanRelevantScan {
        files: out,
        gitignore_unchecked,
    })
}

/// The `.gitignore` layer's verdict on one file from libgit2's answer:
/// whether the file is ignored. An error is no rule's answer, so the file is
/// not ignored and is named in `notes` as `query-failed: {rel}`, never
/// passed in silence: the secret patterns, which ran on it, stay the floor
/// (022 task 82). The error's text is not carried, since it can name an
/// absolute path.
fn gitignore_verdict(
    answer: Result<bool, git2::Error>,
    rel: &str,
    notes: &mut Vec<String>,
) -> bool {
    answer.unwrap_or_else(|_| {
        notes.push(format!("query-failed: {rel}"));
        false
    })
}

/// The `.gitignore` files git reads for a path, each checked once for
/// whether it can be read. libgit2 reads a `.gitignore` that exists and
/// cannot be read (a mode that bars reading it, a dangling or looping link,
/// a directory by that name) as holding no rule, and answers "not ignored"
/// without a word, so the layer names each such file rather than pass a file
/// a rule it could not read might ignore (022 task 82). A link is followed,
/// as libgit2 follows it.
struct IgnoreFiles {
    work_tree: PathBuf,
    readable: std::collections::HashMap<String, bool>,
}

impl IgnoreFiles {
    fn new(work_tree: PathBuf) -> Self {
        Self {
            work_tree,
            readable: std::collections::HashMap::new(),
        }
    }

    /// Name in `notes`, as `gitignore-unreadable: {name}`, each `.gitignore`
    /// in the directories from the work tree's root to `git_path`'s own that
    /// exists and cannot be read, `name` being its path from the work tree's
    /// root, as git names it.
    fn note_unreadable(&mut self, git_path: &str, notes: &mut Vec<String>) {
        let parent = git_path.rsplit_once('/').map_or("", |(parent, _)| parent);
        let mut names = vec![".gitignore".to_string()];
        let mut dir = String::new();
        for part in parent.split('/').filter(|part| !part.is_empty()) {
            dir.push_str(part);
            dir.push('/');
            names.push(format!("{dir}.gitignore"));
        }
        for name in names {
            let work_tree = &self.work_tree;
            let readable = *self
                .readable
                .entry(name.clone())
                .or_insert_with(|| ignore_file_readable(&work_tree.join(&name)));
            if !readable {
                notes.push(format!("gitignore-unreadable: {name}"));
            }
        }
    }
}

/// Whether the `.gitignore` at `path` can be read: absent, or a file that
/// opens. A directory opens and is no file; anything else that exists and
/// does not open, an unreadable mode or a link to nothing included, cannot
/// be read.
fn ignore_file_readable(path: &Path) -> bool {
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
        _ => std::fs::File::open(path)
            .and_then(|file| file.metadata())
            .is_ok_and(|metadata| metadata.is_file()),
    }
}

/// `abs`, a path inside `canon_repo`, named from the project root with `/`
/// between components. `None` when a component is not UTF-8, which no
/// gitignore pattern could be asked about.
fn project_relative(canon_repo: &Path, abs: &Path) -> Option<String> {
    let inside = abs.strip_prefix(canon_repo).ok()?;
    let parts: Option<Vec<&str>> = inside
        .components()
        .map(|part| part.as_os_str().to_str())
        .collect();
    Some(parts?.join("/"))
}

fn load_constitution_excerpts(
    command_name: &str,
    repo: &Path,
) -> Result<ConstitutionExcerptScan, PayloadError> {
    let command_path = match locate_command_file(command_name, repo)? {
        CommandFile::Found(path) => path,
        CommandFile::Missing => {
            return Ok(ConstitutionExcerptScan::unexaminable(format!(
                "command-file-missing: {command_name}"
            )));
        }
        CommandFile::OutsideProject(rel) => {
            return Ok(ConstitutionExcerptScan::unexaminable(format!(
                "command-file-outside-project: {rel}"
            )));
        }
    };
    let Ok(command_content) = std::fs::read_to_string(&command_path) else {
        // Repo-relative: the label rides in an outbound payload, and an
        // absolute path would carry the contributor's home directory with it.
        let shown = command_path.strip_prefix(repo).unwrap_or(&command_path);
        return Ok(ConstitutionExcerptScan::unexaminable(format!(
            "command-file-unreadable: {}",
            shown.display()
        )));
    };
    let anchors = parse_command_references(&command_content);
    if anchors.is_empty() {
        // The one honest empty case: the command declares no `Reference:`
        // line, so there is nothing to load and nothing went unexamined.
        return Ok(ConstitutionExcerptScan::default());
    }
    let Some(constitution_rel) = paths::constitution_path(repo) else {
        return Ok(ConstitutionExcerptScan::unexaminable(format!(
            "constitution-unreadable: {}",
            paths::CONSTITUTION_CHAIN.join(" or ")
        )));
    };
    // The constitution is a fixed name, but a project file all the same: a
    // link at it that leaves the project is left unread and named, as a
    // command-file candidate is, never followed (BE-INPUT-004; 022 task 41).
    match refuse_outside(
        crate::primitives::validate_contained(repo, constitution_rel),
        constitution_rel,
    ) {
        Ok(()) => {}
        Err(PayloadError::PathOutsideProject { path }) => {
            return Ok(ConstitutionExcerptScan::unexaminable(format!(
                "constitution-outside-project: {path}"
            )));
        }
        Err(err) => return Err(err),
    }
    let Ok(constitution) = std::fs::read_to_string(repo.join(constitution_rel)) else {
        return Ok(ConstitutionExcerptScan::unexaminable(format!(
            "constitution-unreadable: {constitution_rel}"
        )));
    };
    let mut scan = ConstitutionExcerptScan::default();
    for anchor in anchors {
        match extract_anchor_body(&constitution, &anchor) {
            Some(body) => scan.excerpts.push(body),
            // Dropping the anchor silently would leave a populated array
            // that reads as complete while a section the command declared
            // relevant is missing from it.
            None => scan
                .unexaminable
                .push(format!("anchor-unresolved: §{anchor}")),
        }
    }
    Ok(scan)
}

/// What [`locate_command_file`] found for a command.
#[derive(Debug)]
enum CommandFile {
    /// The first candidate that is a file.
    Found(PathBuf),
    /// No candidate is a file.
    Missing,
    /// The candidate, repo-relative, that leaves the project: reached before
    /// any later one was probed, and left unread (BE-INPUT-004; 022 task 40).
    OutsideProject(String),
}

fn locate_command_file(command_name: &str, repo: &Path) -> Result<CommandFile, PayloadError> {
    crate::primitives::screen_command_name(command_name)
        .map_err(PayloadError::InvalidCommandName)?;
    let host = Host::load(repo)?;
    let mut rels = vec![format!("framework/commands/{command_name}.md")];
    // Installed command file — `commands/` (claude-style) or flat
    // `prompts/{project}-{name}.md` (pi);
    // see `Host::command_file_candidates`.
    rels.extend(host.command_file_candidates(command_name));
    rels.push(format!("framework/bootstrap/{command_name}.md"));
    for rel in rels {
        match Host::contain_candidate(repo, &rel) {
            Ok(()) => {}
            Err(crate::primitives::PrimitiveError::InvalidPath { .. }) => {
                return Ok(CommandFile::OutsideProject(rel));
            }
            Err(err) => return Err(err.into()),
        }
        let candidate = repo.join(rel);
        if candidate.is_file() {
            return Ok(CommandFile::Found(candidate));
        }
    }
    Ok(CommandFile::Missing)
}

/// The outcome of a constitution-excerpt load: what was read, and what could
/// not be. Two fields rather than one `Vec<String>` because five distinct
/// states used to collapse into the same empty vec — an absent command file,
/// an unreadable one, a command with no `Reference:` line, an unreadable
/// constitution, and an anchor that resolves to nothing — and a host reading
/// the resulting `writeCode` payload could not tell "no constitutional
/// context applies" from "the context could not be loaded" (`QUAL-CLAIM-001`).
#[derive(Debug, Default, PartialEq)]
struct ConstitutionExcerptScan {
    /// Resolved section bodies, in the order the command's `Reference:` line
    /// named their anchors.
    excerpts: Vec<String>,
    /// One entry per cause the load could not examine; empty when every
    /// declared anchor resolved.
    unexaminable: Vec<String>,
}

impl ConstitutionExcerptScan {
    /// A scan that read nothing, for the reason given.
    fn unexaminable(reason: String) -> Self {
        Self {
            excerpts: Vec::new(),
            unexaminable: vec![reason],
        }
    }
}

/// Extract anchor names from the first `Reference:` line in the file, as in
/// `Reference: §a, §b, §c`. The line may carry trailing parenthetical prose;
/// only `§<name>` tokens are returned.
///
/// # Panics
///
/// Panics only if the hard-coded anchor regex fails to compile — which
/// would indicate a corrupt `regex` crate, not user input.
#[must_use]
pub fn parse_command_references(command_content: &str) -> Vec<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    let anchor_re = R.get_or_init(|| {
        Regex::new(r"§([A-Za-z][A-Za-z0-9_-]*)").expect("hard-coded regex compiles")
    });
    for line in command_content.lines() {
        let trimmed = line.trim_start_matches(|c: char| c == '-' || c.is_whitespace());
        if !trimmed.starts_with("Reference:") {
            continue;
        }
        let mut seen = HashSet::new();
        // Order-preserving dedup: `Vec::dedup` drops only *consecutive*
        // repeats, so a `Reference:` line naming one anchor twice with
        // another between them emitted its excerpt twice. First-occurrence
        // order is kept so the cache-anchored prefix stays byte-stable for
        // inputs that were already duplicate-free.
        let anchors: Vec<String> = anchor_re
            .captures_iter(trimmed)
            .map(|c| c[1].to_string())
            .filter(|anchor| seen.insert(anchor.clone()))
            .collect();
        return anchors;
    }
    Vec::new()
}

/// Return the body of an anchored section. The body is the content between
/// `<!-- §<anchor> -->` and the next `<!-- §<other> -->` marker (or EOF),
/// with the marker line itself excluded. Returns `None` when the anchor is
/// not present in `content`.
///
/// # Panics
///
/// Panics only if the hard-coded next-marker regex fails to compile —
/// which would indicate a corrupt `regex` crate, not user input.
#[must_use]
pub fn extract_anchor_body(content: &str, anchor: &str) -> Option<String> {
    static NEXT: OnceLock<Regex> = OnceLock::new();
    let marker = format!("<!-- §{anchor} -->");
    let start = content.find(&marker)?;
    // Skip past the marker line itself (find end of that line).
    let after_marker_line = {
        let rel = content[start..].find('\n')?;
        start + rel + 1
    };
    let rest = &content[after_marker_line..];
    // Find the next anchor marker (any name) and cut there.
    let next_re = NEXT.get_or_init(|| {
        Regex::new(r"<!--\s*§[A-Za-z][A-Za-z0-9_-]*\s*-->").expect("hard-coded regex compiles")
    });
    let end = match next_re.find(rest) {
        Some(m) => m.start(),
        None => rest.len(),
    };
    Some(rest[..end].trim_end_matches('\n').to_string())
}

/// Read a section body from a spec or plan file. The running command
/// selects the file explicitly (extension-request-hygiene — a
/// `/ductus:specify` re-run on a feature that has since gained a plan must
/// not read plan.md's section):
///
/// - `plan` (`/ductus:plan`) → `specs/{feature}/plan.md`
/// - `specify` (`/ductus:specify`) → `specs/{feature}/spec.md`
///
/// Any other command yields `None`. `/ductus:fold`, the third whose step
/// carries the `writeSpecBody` marker, is not served here: its section is the
/// upstream spec's, taken from the read of that spec its request already
/// carries ([`fold_upstream`]). Returns `None` too when the file does not
/// exist or the section is absent or empty ([`section_with_content`]). The
/// body comes with the project-relative path of the file it was read from, or
/// `None` for that path when the name is not UTF-8.
fn read_existing_section(
    section: &str,
    feature: Option<&str>,
    path_hint: Option<&str>,
    repo: &Path,
    command_name: &str,
) -> Result<Option<(String, Option<String>)>, PayloadError> {
    let feature_dir = match feature {
        Some(f) if !f.is_empty() => crate::schema::paths::specs_dir(repo)?.join(f),
        _ => repo.join(path_hint.unwrap_or_default()),
    };
    let filenames: &[&str] = match command_name {
        "plan" => &["plan.md"],
        "specify" => &["spec.md"],
        _ => return Ok(None),
    };
    // BE-INPUT-004: `feature` and `path` arrive in the walker context, so the
    // file is confined to the project before it is read, as every other reader
    // here is — a `../` feature or an absolute path never reaches the payload.
    let Ok(canon_repo) = repo.canonicalize() else {
        return Ok(None);
    };
    for filename in filenames {
        let candidate = feature_dir.join(filename);
        let Contained::Inside(abs) = classify_contained(&canon_repo, &candidate) else {
            continue;
        };
        let Ok(content) = std::fs::read_to_string(&abs) else {
            continue;
        };
        if let Some(body) = section_with_content(&content, section) {
            // Named by the file that was read, from the project root, as the
            // plan files are: the path form sends it for the host to read. A
            // name that is not UTF-8 cannot be sent, so that body stays inline.
            return Ok(Some((body, project_relative(&canon_repo, &abs))));
        }
    }
    Ok(None)
}

/// `section`'s body in `content`, trimmed, or `None` when the section is
/// absent or holds only whitespace.
fn section_with_content(content: &str, section: &str) -> Option<String> {
    let body = extract_section_body(content, section)?;
    let trimmed = body.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Pull a level-2 (`## …`) section body from a markdown file. The body runs
/// from after the heading line to the next level-1 or level-2 heading (or
/// EOF). Fenced code blocks inside the body do not terminate it.
fn extract_section_body(content: &str, section: &str) -> Option<String> {
    let mut fences = Fences::default();
    let mut collected: Option<Vec<&str>> = None;
    for line in content.lines() {
        let trimmed = line.trim_start();
        if fences.holds(trimmed) {
            if let Some(acc) = collected.as_mut() {
                acc.push(line);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            if collected.is_some() {
                break;
            }
            if rest.trim().eq_ignore_ascii_case(section) {
                collected = Some(Vec::new());
                continue;
            }
        } else if trimmed.starts_with("# ") && collected.is_some() {
            break;
        }
        if let Some(acc) = collected.as_mut() {
            acc.push(line);
        }
    }
    collected.map(|lines| lines.join("\n"))
}

/// Extract the section name from a step prose like
/// `Fill the Technical Decisions section of the plan.` Returns `None` when
/// no such phrase is present. The name charset is restricted to plain
/// heading words (`[A-Za-z0-9 _/-]`) so a whole-body fill step whose prose
/// happens to mention "… section" much later — `/ductus:specify`'s "Fill the
/// new spec body following §spec-requirements: a Motivation section …" —
/// does not smuggle intervening punctuation into the typed `section` field.
fn extract_section_name(prose: &str) -> Option<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    let re = R.get_or_init(|| {
        Regex::new(r"(?i)Fill\s+the\s+([A-Za-z][A-Za-z0-9 _/-]*?)\s+section")
            .expect("hard-coded regex compiles")
    });
    re.captures(prose).map(|c| c[1].trim().to_string())
}

/// Match a path against the v1 secret-exfiltration patterns. Returns the
/// matched pattern label when blocked; `None` otherwise. Matching is
/// ASCII-case-insensitive on the basename so a plan entry of `.ENV` or
/// `Credentials.json` cannot bypass the guard on a case-insensitive
/// filesystem (macOS APFS by default). Patterns:
///
/// - `.env` and `.env.*` (e.g., `.env.production`)
/// - `*-secrets.*` (e.g., `db-secrets.yaml`)
/// - `credentials*` (any extension)
fn secret_pattern(path: &str) -> Option<&'static str> {
    let basename = Path::new(path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if basename == ".env" {
        return Some(".env");
    }
    if basename.starts_with(".env.") {
        return Some(".env.*");
    }
    if basename.starts_with("credentials") {
        return Some("credentials*");
    }
    // *-secrets.* — split into stem and extension; the stem must end with
    // `-secrets` and there must be at least one extension.
    if let Some((stem, _ext)) = basename.rsplit_once('.')
        && stem.ends_with("-secrets")
    {
        return Some("*-secrets.*");
    }
    None
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::schema::procedure::{Procedure, SourceRange, Step, StepNumber};
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn parse_command_references_extracts_anchor_names() {
        let cmd = "## Scope Boundaries\n\n\
                   - The runtime write boundary is derived in step 2.\n\
                   - Do NOT read source code speculatively.\n\
                   - Reference: §implement-phase, §pipeline-boundaries, §text-first-artifacts, plus extras.\n";
        let anchors = parse_command_references(cmd);
        assert_eq!(
            anchors,
            vec![
                "implement-phase".to_string(),
                "pipeline-boundaries".to_string(),
                "text-first-artifacts".to_string()
            ]
        );
    }

    #[test]
    fn parse_command_references_dedups_non_adjacent_repeats() {
        let cmd = "## Scope Boundaries\n\n\
                   - Reference: \u{a7}spec-phase, \u{a7}text-first-artifacts, \u{a7}spec-phase.\n";
        let anchors = parse_command_references(cmd);
        assert_eq!(
            anchors,
            vec!["spec-phase".to_string(), "text-first-artifacts".to_string()],
            "a repeated anchor must be emitted once, in first-occurrence order"
        );
    }

    #[test]
    fn parse_command_references_empty_when_absent() {
        let cmd = "## Scope Boundaries\n\nNo reference line here.\n";
        assert_eq!(parse_command_references(cmd), [] as [String; 0]);
    }

    #[test]
    fn extract_anchor_body_returns_section_between_markers() {
        let constitution = "<!-- §alpha -->\n\
                            ### Alpha\n\nBody of alpha.\n\n\
                            <!-- §beta -->\n\
                            ### Beta\n\nBody of beta.\n";
        let alpha = extract_anchor_body(constitution, "alpha").unwrap();
        assert!(alpha.contains("Body of alpha."));
        assert!(!alpha.contains("Body of beta."));
        assert!(!alpha.contains("<!-- §beta -->"));
    }

    #[test]
    fn extract_anchor_body_reads_until_eof_for_last_marker() {
        let content = "<!-- §only -->\n\nfinal body content\n";
        let body = extract_anchor_body(content, "only").unwrap();
        assert_eq!(body.trim(), "final body content");
    }

    #[test]
    fn extract_anchor_body_returns_none_when_anchor_missing() {
        let content = "<!-- §other -->\nbody\n";
        assert!(extract_anchor_body(content, "missing").is_none());
    }

    #[test]
    fn secret_pattern_matches_dotenv_family() {
        assert_eq!(secret_pattern(".env"), Some(".env"));
        assert_eq!(secret_pattern(".env.production"), Some(".env.*"));
        assert_eq!(secret_pattern("path/to/.env.local"), Some(".env.*"));
    }

    #[test]
    fn secret_pattern_matches_secrets_files() {
        assert_eq!(secret_pattern("db-secrets.yaml"), Some("*-secrets.*"));
        assert_eq!(
            secret_pattern("path/to/api-secrets.json"),
            Some("*-secrets.*")
        );
    }

    #[test]
    fn secret_pattern_matches_credentials_files() {
        assert_eq!(secret_pattern("credentials"), Some("credentials*"));
        assert_eq!(secret_pattern("credentials.json"), Some("credentials*"));
        assert_eq!(
            secret_pattern("path/to/credentials.gpg"),
            Some("credentials*")
        );
    }

    #[test]
    fn secret_pattern_passes_through_normal_files() {
        assert_eq!(secret_pattern("runtime/src/main.rs"), None);
        assert_eq!(secret_pattern("README.md"), None);
        assert_eq!(secret_pattern("framework/constitution.md"), None);
    }

    /// Write a command file declaring `anchors` on its `Reference:` line.
    fn write_command_file(repo: &std::path::Path, name: &str, anchors: &str) {
        let dir = repo.join("framework/commands");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(format!("{name}.md")),
            format!("## Scope Boundaries\n\n- Reference: {anchors}.\n"),
        )
        .unwrap();
    }

    fn write_constitution(repo: &std::path::Path, body: &str) {
        let dir = repo.join("framework");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("constitution.md"), body).unwrap();
    }

    #[test]
    fn excerpt_scan_reports_an_anchor_that_resolves_to_nothing() {
        let tmp = tempdir().unwrap();
        write_command_file(tmp.path(), "implement", "§alpha, §ghost");
        write_constitution(tmp.path(), "<!-- §alpha -->\n\nBody of alpha.\n");

        let scan = load_constitution_excerpts("implement", tmp.path()).unwrap();
        assert_eq!(
            scan.excerpts.len(),
            1,
            "the resolved anchor is still loaded"
        );
        assert!(scan.excerpts[0].contains("Body of alpha."));
        assert_eq!(
            scan.unexaminable,
            vec!["anchor-unresolved: §ghost".to_string()],
            "a dropped anchor must be named, not silently absent"
        );
    }

    #[test]
    fn excerpt_scan_reports_an_unreadable_constitution() {
        let tmp = tempdir().unwrap();
        write_command_file(tmp.path(), "implement", "§alpha");
        // No constitution written at all.

        let scan = load_constitution_excerpts("implement", tmp.path()).unwrap();
        assert_eq!(scan.excerpts, [] as [String; 0]);
        assert_eq!(scan.unexaminable.len(), 1);
        assert_eq!(
            scan.unexaminable,
            vec![
                "constitution-unreadable: .ductus/constitution.md or framework/constitution.md"
                    .to_string()
            ],
            "the label names every path tried, repo-relative — it rides in an outbound payload"
        );
    }

    /// An adopter's constitution is the one its bootstrap installs under
    /// `.ductus/`; a project holding only that copy loads its excerpts rather
    /// than reporting the constitution unreadable.
    #[test]
    fn excerpt_scan_reads_an_adopter_constitution() {
        let tmp = tempdir().unwrap();
        write_command_file(tmp.path(), "implement", "§alpha");
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/constitution.md"),
            "<!-- §alpha -->\n\nBody of alpha.\n",
        )
        .unwrap();

        let scan = load_constitution_excerpts("implement", tmp.path()).unwrap();
        assert!(scan.unexaminable.is_empty(), "{:?}", scan.unexaminable);
        assert_eq!(scan.excerpts.len(), 1);
        assert!(scan.excerpts[0].contains("Body of alpha."));
    }

    #[test]
    fn excerpt_scan_reports_a_missing_command_file() {
        let tmp = tempdir().unwrap();
        let scan = load_constitution_excerpts("nonesuch", tmp.path()).unwrap();
        assert_eq!(scan.excerpts, [] as [String; 0]);
        assert_eq!(
            scan.unexaminable,
            vec!["command-file-missing: nonesuch".to_string()]
        );
    }

    #[test]
    fn excerpt_scan_is_empty_both_ways_when_no_reference_line_is_declared() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("framework/commands");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("implement.md"),
            "## Scope Boundaries\n\nNothing.\n",
        )
        .unwrap();

        let scan = load_constitution_excerpts("implement", tmp.path()).unwrap();
        assert_eq!(
            scan,
            ConstitutionExcerptScan::default(),
            "a command with no Reference: line is the one honest empty case"
        );
    }

    #[test]
    fn clean_write_code_request_omits_the_unexaminable_field() {
        let request = WriteCodeRequest {
            constitution_excerpts: vec!["body".to_string()],
            constitution_excerpts_unexaminable: vec![],
            plan_relevant_files: vec![],
            gitignore_unchecked: vec![],
            write_boundary: vec!["runtime/**".to_string()],
            task: WriteCodeTask {
                number: "1".to_string(),
                heading: "A task".to_string(),
                subtasks: vec![],
            },
            task_unexaminable: None,
            content_form: None,
        };
        let json = serde_json::to_string(&request).unwrap();
        assert!(
            !json.contains("constitution-excerpts-unexaminable"),
            "an empty field must stay off the wire so clean payloads are \
             byte-identical to pre-field ones: {json}"
        );

        let flagged = WriteCodeRequest {
            constitution_excerpts_unexaminable: vec!["anchor-unresolved: §ghost".to_string()],
            ..request
        };
        assert!(
            serde_json::to_string(&flagged)
                .unwrap()
                .contains("constitution-excerpts-unexaminable")
        );
    }

    #[test]
    fn load_plan_relevant_files_omits_absent_paths_without_error() {
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(
            feature_dir.join("plan.md"),
            "## Affected Files\n\n\
             | File | Action |\n| --- | --- |\n\
             | `existing.txt` | Edit |\n\
             | `planned-but-absent.txt` | Create |\n",
        )
        .unwrap();
        fs::write(tmp.path().join("existing.txt"), "hello").unwrap();

        let files = load_plan_relevant_files("123-foo", tmp.path())
            .unwrap()
            .files;
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "existing.txt");
        assert_eq!(files[0].content.as_deref(), Some("hello"));
    }

    #[test]
    fn load_plan_relevant_files_rejects_secret_pattern() {
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(
            feature_dir.join("plan.md"),
            "## Affected Files\n\n\
             | File | Action |\n| --- | --- |\n\
             | `.env.production` | Edit |\n",
        )
        .unwrap();

        let err = load_plan_relevant_files("123-foo", tmp.path()).unwrap_err();
        match err {
            PayloadError::SecretExfiltration { path, pattern } => {
                assert_eq!(path, ".env.production");
                assert_eq!(pattern, ".env.*");
            }
            other @ (PayloadError::UnknownExtension { .. }
            | PayloadError::ListsFileUnreadable { .. }
            | PayloadError::RequestListsUnwritable { .. }
            | PayloadError::ConfigUnreadable(_)
            | PayloadError::InvalidCommandName(_)
            | PayloadError::PathOutsideProject { .. }
            | PayloadError::ScenarioUnreadable { .. }
            | PayloadError::ScenariosUnlistable { .. }) => {
                panic!("expected SecretExfiltration, got {other:?}")
            }
        }
    }

    #[test]
    fn load_plan_relevant_files_rejects_gitignored_path() {
        let tmp = tempdir().unwrap();
        // Init a git repo so libgit2 can answer the gitignore query.
        let repo = git2::Repository::init(tmp.path()).unwrap();
        let _ = repo; // dropped — `discover` reopens later
        let feature_dir = tmp.path().join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(tmp.path().join(".gitignore"), "secret-config.toml\n").unwrap();
        fs::write(
            feature_dir.join("plan.md"),
            "## Affected Files\n\n\
             | File | Action |\n| --- | --- |\n\
             | `secret-config.toml` | Edit |\n",
        )
        .unwrap();
        fs::write(tmp.path().join("secret-config.toml"), "key=value").unwrap();

        let err = load_plan_relevant_files("123-foo", tmp.path()).unwrap_err();
        match err {
            PayloadError::SecretExfiltration { path, pattern } => {
                assert_eq!(path, "secret-config.toml");
                assert_eq!(pattern, ".gitignore");
            }
            other @ (PayloadError::UnknownExtension { .. }
            | PayloadError::ListsFileUnreadable { .. }
            | PayloadError::RequestListsUnwritable { .. }
            | PayloadError::ConfigUnreadable(_)
            | PayloadError::InvalidCommandName(_)
            | PayloadError::PathOutsideProject { .. }
            | PayloadError::ScenarioUnreadable { .. }
            | PayloadError::ScenariosUnlistable { .. }) => {
                panic!("expected SecretExfiltration, got {other:?}")
            }
        }
    }

    /// A project at `root/proj`, in a subdirectory of its repository, whose
    /// feature `123-foo` plans `entry` as its one affected file. Returns the
    /// project root.
    fn subdirectory_plan(root: &Path, entry: &str) -> PathBuf {
        let (_, project) = crate::primitives::git_fixture::subdirectory_project(root);
        let feature_dir = project.join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(
            feature_dir.join("plan.md"),
            format!(
                "## Affected Files\n\n\
                 | File | Action |\n| --- | --- |\n\
                 | `{entry}` | Edit |\n"
            ),
        )
        .unwrap();
        project
    }

    /// A project in a subdirectory of its repository plans a file its own
    /// `.gitignore` ignores through an anchored pattern, under a name no
    /// secret pattern matches. Git reads ignore rules by the path from the
    /// work tree, so asked by the project-relative path the project's
    /// `.gitignore` never applied and the file went into the payload
    /// (spec 059).
    #[test]
    fn a_subdirectory_projects_own_gitignore_refuses_its_file() {
        let tmp = tempdir().unwrap();
        let project = subdirectory_plan(tmp.path(), "config/local.toml");
        fs::write(project.join(".gitignore"), "/config/local.toml\n").unwrap();
        fs::create_dir_all(project.join("config")).unwrap();
        fs::write(project.join("config/local.toml"), "token=value").unwrap();
        assert_eq!(secret_pattern("config/local.toml"), None);

        let err = load_plan_relevant_files("123-foo", &project).unwrap_err();
        match err {
            PayloadError::SecretExfiltration { path, pattern } => {
                assert_eq!(path, "config/local.toml");
                assert_eq!(pattern, ".gitignore");
            }
            other @ (PayloadError::UnknownExtension { .. }
            | PayloadError::ListsFileUnreadable { .. }
            | PayloadError::RequestListsUnwritable { .. }
            | PayloadError::ConfigUnreadable(_)
            | PayloadError::InvalidCommandName(_)
            | PayloadError::PathOutsideProject { .. }
            | PayloadError::ScenarioUnreadable { .. }
            | PayloadError::ScenariosUnlistable { .. }) => {
                panic!("expected SecretExfiltration, got {other:?}")
            }
        }
    }

    #[test]
    fn a_root_pattern_does_not_refuse_a_subdirectory_file_it_does_not_name() {
        // `/config/` ignores the work tree's own `config/`, not the project's.
        // Read from the work tree's root, the project-relative path matched
        // it and a file git tracks was refused.
        let tmp = tempdir().unwrap();
        let project = subdirectory_plan(tmp.path(), "config/app.toml");
        fs::write(tmp.path().join(".gitignore"), "/config/\n").unwrap();
        fs::create_dir_all(project.join("config")).unwrap();
        fs::write(project.join("config/app.toml"), "name=app").unwrap();

        let files = load_plan_relevant_files("123-foo", &project).unwrap().files;
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "config/app.toml");
    }

    /// Converting the path for git must not open a way out of the project.
    /// `../outside.txt` from a project at `proj/` names a file the repository
    /// holds but the project does not, and the containment check refuses it
    /// as `out-of-repo`, the label its cause warrants. The check runs before
    /// the gitignore query, which libgit2 answers "ignored" for any path
    /// containing `..` and would otherwise label the escape `.gitignore`.
    #[test]
    fn a_subdirectory_plan_path_escaping_the_project_is_still_refused() {
        let tmp = tempdir().unwrap();
        let project = subdirectory_plan(tmp.path(), "../outside.txt");
        fs::write(tmp.path().join("outside.txt"), "leaked").unwrap();

        let err = load_plan_relevant_files("123-foo", &project).unwrap_err();
        match err {
            PayloadError::SecretExfiltration { path, pattern } => {
                assert_eq!(path, "../outside.txt");
                assert_eq!(pattern, "out-of-repo");
            }
            other @ (PayloadError::UnknownExtension { .. }
            | PayloadError::ListsFileUnreadable { .. }
            | PayloadError::RequestListsUnwritable { .. }
            | PayloadError::ConfigUnreadable(_)
            | PayloadError::InvalidCommandName(_)
            | PayloadError::PathOutsideProject { .. }
            | PayloadError::ScenarioUnreadable { .. }
            | PayloadError::ScenariosUnlistable { .. }) => {
                panic!("expected SecretExfiltration, got {other:?}")
            }
        }
    }

    /// BE-INPUT-004: a context `feature` that climbs out of the spec root, or
    /// an absolute `path` hint, is not read into the `writeSpecBody` payload.
    #[test]
    fn read_existing_section_reads_nothing_outside_the_project() {
        let outer = tempdir().unwrap();
        let repo = outer.path().join("repo");
        fs::create_dir_all(repo.join("specs")).unwrap();
        fs::write(
            outer.path().join("spec.md"),
            "# Outside\n\n## Motivation\n\nOutside text.\n",
        )
        .unwrap();
        let climbing =
            read_existing_section("Motivation", Some("../.."), None, &repo, "specify").unwrap();
        assert_eq!(climbing, None);
        let absolute = outer.path().canonicalize().unwrap();
        let hinted = read_existing_section(
            "Motivation",
            None,
            Some(absolute.to_str().unwrap()),
            &repo,
            "specify",
        )
        .unwrap();
        assert_eq!(hinted, None);
    }

    /// The refusal a subdirectory project's plan entry produced, by pattern.
    fn refusal_pattern(project: &Path) -> Option<String> {
        match load_plan_relevant_files("123-foo", project) {
            Err(PayloadError::SecretExfiltration { pattern, .. }) => Some(pattern),
            Err(
                other @ (PayloadError::UnknownExtension { .. }
                | PayloadError::ListsFileUnreadable { .. }
                | PayloadError::RequestListsUnwritable { .. }
                | PayloadError::ConfigUnreadable(_)
                | PayloadError::InvalidCommandName(_)
                | PayloadError::PathOutsideProject { .. }
                | PayloadError::ScenarioUnreadable { .. }
                | PayloadError::ScenariosUnlistable { .. }),
            ) => {
                panic!("expected SecretExfiltration, got {other:?}")
            }
            Ok(_) => None,
        }
    }

    /// An absolute spelling of an ignored file inside a subdirectory project.
    /// Converted for git by prefixing it, it became `proj//<absolute>`, which
    /// no anchored pattern matches, so the file went into the payload.
    #[test]
    fn an_absolute_spelling_of_an_ignored_file_is_refused() {
        let tmp = tempdir().unwrap();
        // The fixture places the project at `proj/`.
        let absolute = tmp
            .path()
            .canonicalize()
            .unwrap()
            .join("proj/config/local.toml")
            .to_string_lossy()
            .into_owned();
        let project = subdirectory_plan(tmp.path(), &absolute);
        fs::write(project.join(".gitignore"), "/config/local.toml\n").unwrap();
        fs::create_dir_all(project.join("config")).unwrap();
        fs::write(project.join("config/local.toml"), "token=value").unwrap();

        assert_eq!(refusal_pattern(&project).as_deref(), Some(".gitignore"));
    }

    /// A `..` spelling of a file git tracks is asked about by the file's own
    /// name. Asked by the raw text, libgit2 answered "ignored" for the `..`
    /// and refused a file nothing ignores.
    #[test]
    fn a_dot_dot_spelling_of_a_tracked_file_is_not_refused() {
        let tmp = tempdir().unwrap();
        let project = subdirectory_plan(tmp.path(), "src/../app.toml");
        fs::create_dir_all(project.join("src")).unwrap();
        fs::write(project.join("app.toml"), "name=app").unwrap();

        assert_eq!(refusal_pattern(&project), None);
        let files = load_plan_relevant_files("123-foo", &project).unwrap().files;
        assert_eq!(files.len(), 1);
    }

    /// A symlink with a harmless name pointing at an ignored file: the file
    /// read is the target, so the target's name is what git is asked about.
    #[cfg(unix)]
    #[test]
    fn a_harmless_named_link_to_an_ignored_file_is_refused() {
        let tmp = tempdir().unwrap();
        let project = subdirectory_plan(tmp.path(), "notes.txt");
        fs::write(project.join(".gitignore"), "/config/local.toml\n").unwrap();
        fs::create_dir_all(project.join("config")).unwrap();
        fs::write(project.join("config/local.toml"), "token=value").unwrap();
        std::os::unix::fs::symlink("config/local.toml", project.join("notes.txt")).unwrap();

        assert_eq!(refusal_pattern(&project).as_deref(), Some(".gitignore"));
    }

    /// A symlink with a harmless name pointing at a secret-named file: the
    /// basename check reads the target's name as well as the entry's.
    #[cfg(unix)]
    #[test]
    fn a_harmless_named_link_to_a_secret_file_is_refused() {
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(
            feature_dir.join("plan.md"),
            "## Affected Files\n\n\
             | File | Action |\n| --- | --- |\n\
             | `readme.txt` | Edit |\n",
        )
        .unwrap();
        fs::write(tmp.path().join(".env"), "TOKEN=value").unwrap();
        std::os::unix::fs::symlink(".env", tmp.path().join("readme.txt")).unwrap();

        assert_eq!(refusal_pattern(tmp.path()).as_deref(), Some(".env"));
    }

    /// The same escape from a project at the root of its git repository,
    /// where libgit2's "ignored" answer for a `..` path labelled it
    /// `.gitignore` before spec 059's task 16 put containment first. The
    /// existing escape tests run outside any repository, where there is no
    /// gitignore query to answer first, so they could not see it.
    #[test]
    fn a_root_project_in_a_git_repository_refuses_an_escape_as_out_of_repo() {
        let outer = tempdir().unwrap();
        let repo = outer.path().join("repo");
        fs::create_dir_all(&repo).unwrap();
        git2::Repository::init(&repo).unwrap();
        fs::write(outer.path().join("outside.txt"), "leaked").unwrap();
        let feature_dir = repo.join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(
            feature_dir.join("plan.md"),
            "## Affected Files\n\n\
             | File | Action |\n| --- | --- |\n\
             | `../outside.txt` | Edit |\n",
        )
        .unwrap();

        let err = load_plan_relevant_files("123-foo", &repo).unwrap_err();
        match err {
            PayloadError::SecretExfiltration { path, pattern } => {
                assert_eq!(path, "../outside.txt");
                assert_eq!(pattern, "out-of-repo");
            }
            other @ (PayloadError::UnknownExtension { .. }
            | PayloadError::ListsFileUnreadable { .. }
            | PayloadError::RequestListsUnwritable { .. }
            | PayloadError::ConfigUnreadable(_)
            | PayloadError::InvalidCommandName(_)
            | PayloadError::PathOutsideProject { .. }
            | PayloadError::ScenarioUnreadable { .. }
            | PayloadError::ScenariosUnlistable { .. }) => {
                panic!("expected SecretExfiltration, got {other:?}")
            }
        }
    }

    /// A plan in `root`'s feature `123-foo` naming each of `entries`.
    fn plan_naming(root: &Path, entries: &[&str]) {
        let feature_dir = root.join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        let mut rows = String::new();
        for entry in entries {
            rows.push_str("| `");
            rows.push_str(entry);
            rows.push_str("` | Edit |\n");
        }
        fs::write(
            feature_dir.join("plan.md"),
            format!("## Affected Files\n\n| File | Action |\n| --- | --- |\n{rows}"),
        )
        .unwrap();
    }

    /// A project no work tree contains is asked about no file, so the
    /// `.gitignore` layer did not run on the file it sends, and the request
    /// says so rather than read as a layer that passed it (022 task 82).
    #[test]
    fn a_project_in_no_work_tree_names_the_gitignore_layer_it_skipped() {
        let tmp = tempdir().unwrap();
        plan_naming(tmp.path(), &["notes.txt"]);
        fs::write(tmp.path().join("notes.txt"), "text").unwrap();

        let scan = load_plan_relevant_files("123-foo", tmp.path()).unwrap();
        assert_eq!(scan.files.len(), 1);
        assert_eq!(scan.gitignore_unchecked, vec!["no-work-tree".to_string()]);

        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        let request = build_write_code_request(&ctx, tmp.path(), "implement").unwrap();
        assert_eq!(
            request["gitignore-unchecked"],
            serde_json::json!(["no-work-tree"])
        );
    }

    /// Only a file the request sends is named: a plan whose one file cannot
    /// be read sends nothing, so nothing went past an unchecked layer.
    #[test]
    fn a_skipped_layer_is_named_only_for_a_file_the_request_sends() {
        let tmp = tempdir().unwrap();
        plan_naming(tmp.path(), &["data.bin"]);
        fs::write(tmp.path().join("data.bin"), [0xff, 0xfe, 0x00]).unwrap();

        let scan = load_plan_relevant_files("123-foo", tmp.path()).unwrap();
        assert_eq!(scan.files, Vec::<PlanRelevantFile>::new());
        assert_eq!(scan.gitignore_unchecked, Vec::<String>::new());

        // In a work tree, an unreadable `.gitignore` the unsent file sits
        // under is not named either.
        git2::Repository::init(tmp.path()).unwrap();
        fs::create_dir_all(tmp.path().join(".gitignore")).unwrap();
        let scan = load_plan_relevant_files("123-foo", tmp.path()).unwrap();
        assert_eq!(scan.files, Vec::<PlanRelevantFile>::new());
        assert_eq!(scan.gitignore_unchecked, Vec::<String>::new());
    }

    /// libgit2 reads a `.gitignore` it cannot open as holding no rule, so a
    /// directory by that name, or a link to nothing, is named, once, from
    /// the work tree's root, and the file still goes out; a readable one is
    /// not named.
    #[cfg(unix)]
    #[test]
    fn an_unreadable_gitignore_is_named_once_and_its_files_still_sent() {
        let tmp = tempdir().unwrap();
        git2::Repository::init(tmp.path()).unwrap();
        plan_naming(tmp.path(), &["src/a.txt", "src/b.txt", "docs/c.txt"]);
        fs::create_dir_all(tmp.path().join(".gitignore")).unwrap();
        fs::create_dir_all(tmp.path().join("src")).unwrap();
        std::os::unix::fs::symlink("nowhere", tmp.path().join("src/.gitignore")).unwrap();
        fs::create_dir_all(tmp.path().join("docs")).unwrap();
        fs::write(tmp.path().join("docs/.gitignore"), "other.txt\n").unwrap();
        for file in ["src/a.txt", "src/b.txt", "docs/c.txt"] {
            fs::write(tmp.path().join(file), "text").unwrap();
        }

        let scan = load_plan_relevant_files("123-foo", tmp.path()).unwrap();
        assert_eq!(scan.files.len(), 3);
        assert_eq!(
            scan.gitignore_unchecked,
            vec![
                "gitignore-unreadable: .gitignore".to_string(),
                "gitignore-unreadable: src/.gitignore".to_string(),
            ]
        );
    }

    /// In a project in a subdirectory of its repository, the `.gitignore`
    /// files git reads are named from the work tree's root, as git names
    /// them.
    #[test]
    fn an_unreadable_gitignore_in_a_subdirectory_project_is_named_as_git_names_it() {
        let tmp = tempdir().unwrap();
        let project = subdirectory_plan(tmp.path(), "notes.txt");
        fs::create_dir_all(project.join(".gitignore")).unwrap();
        fs::write(project.join("notes.txt"), "text").unwrap();

        let scan = load_plan_relevant_files("123-foo", &project).unwrap();
        assert_eq!(scan.files.len(), 1);
        assert_eq!(
            scan.gitignore_unchecked,
            vec!["gitignore-unreadable: proj/.gitignore".to_string()]
        );
    }

    /// No input found reaches a libgit2 error from the ignore query (022
    /// task 82 probed git2 0.21.0 with 17), so the verdict is tested on the
    /// answer itself: an error leaves the file not ignored and names it.
    #[test]
    fn an_ignore_query_error_names_the_file_and_ignores_nothing() {
        let mut notes = Vec::new();
        assert!(!gitignore_verdict(
            Err(git2::Error::from_str("unreadable")),
            "src/a.txt",
            &mut notes
        ));
        assert_eq!(notes, vec!["query-failed: src/a.txt".to_string()]);

        let mut quiet = Vec::new();
        assert!(gitignore_verdict(Ok(true), "src/a.txt", &mut quiet));
        assert!(!gitignore_verdict(Ok(false), "src/a.txt", &mut quiet));
        assert_eq!(quiet, Vec::<String>::new());
    }

    #[test]
    fn secret_pattern_is_case_insensitive() {
        // BE-INPUT-004 — case-fold bypass on case-insensitive filesystems.
        // `.ENV` on macOS APFS resolves to `.env` on disk; the basename
        // check must match regardless of case.
        assert_eq!(secret_pattern(".ENV"), Some(".env"));
        assert_eq!(secret_pattern(".Env.Production"), Some(".env.*"));
        assert_eq!(secret_pattern("Credentials.JSON"), Some("credentials*"));
        assert_eq!(secret_pattern("DB-Secrets.YAML"), Some("*-secrets.*"));
        assert_eq!(secret_pattern("README.md"), None);
    }

    #[test]
    fn load_plan_relevant_files_rejects_relative_escape() {
        // BE-INPUT-004 — a plan entry of `../outside.txt` resolves outside
        // the repo. Basename `outside.txt` does not match any secret pattern,
        // but the canonical-containment check catches it.
        let outer = tempdir().unwrap();
        let repo = outer.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::write(outer.path().join("outside.txt"), "leaked").unwrap();
        let feature_dir = repo.join("specs/123-foo");
        std::fs::create_dir_all(&feature_dir).unwrap();
        std::fs::write(
            feature_dir.join("plan.md"),
            "## Affected Files\n\n\
             | File | Action |\n| --- | --- |\n\
             | `../outside.txt` | Edit |\n",
        )
        .unwrap();

        let err = load_plan_relevant_files("123-foo", &repo).unwrap_err();
        match err {
            PayloadError::SecretExfiltration { path, pattern } => {
                assert_eq!(path, "../outside.txt");
                assert_eq!(pattern, "out-of-repo");
            }
            other @ (PayloadError::UnknownExtension { .. }
            | PayloadError::ListsFileUnreadable { .. }
            | PayloadError::RequestListsUnwritable { .. }
            | PayloadError::ConfigUnreadable(_)
            | PayloadError::InvalidCommandName(_)
            | PayloadError::PathOutsideProject { .. }
            | PayloadError::ScenarioUnreadable { .. }
            | PayloadError::ScenariosUnlistable { .. }) => {
                panic!("expected SecretExfiltration, got {other:?}")
            }
        }
    }

    #[test]
    fn load_plan_relevant_files_rejects_absolute_escape() {
        // BE-INPUT-004 — `Path::join` lets an absolute joinee replace the
        // base, so `/etc/hosts` (or a sibling tempdir absolute path) would
        // be read without the containment check. Use a sibling tempdir
        // instead of /etc/hosts so the test is hermetic.
        let outer = tempdir().unwrap();
        let repo = outer.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        let sibling = outer.path().join("sibling.txt");
        std::fs::write(&sibling, "leaked").unwrap();
        // Resolve to the canonical absolute form so the test is robust
        // against tempdir symlinks (macOS `/var` → `/private/var`).
        let abs_str = sibling
            .canonicalize()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let feature_dir = repo.join("specs/123-foo");
        std::fs::create_dir_all(&feature_dir).unwrap();
        std::fs::write(
            feature_dir.join("plan.md"),
            format!(
                "## Affected Files\n\n\
                 | File | Action |\n| --- | --- |\n\
                 | `{abs_str}` | Edit |\n"
            ),
        )
        .unwrap();

        let err = load_plan_relevant_files("123-foo", &repo).unwrap_err();
        match err {
            PayloadError::SecretExfiltration { path, pattern } => {
                assert_eq!(path, abs_str);
                assert_eq!(pattern, "out-of-repo");
            }
            other @ (PayloadError::UnknownExtension { .. }
            | PayloadError::ListsFileUnreadable { .. }
            | PayloadError::RequestListsUnwritable { .. }
            | PayloadError::ConfigUnreadable(_)
            | PayloadError::InvalidCommandName(_)
            | PayloadError::PathOutsideProject { .. }
            | PayloadError::ScenarioUnreadable { .. }
            | PayloadError::ScenariosUnlistable { .. }) => {
                panic!("expected SecretExfiltration, got {other:?}")
            }
        }
    }

    #[test]
    fn load_plan_relevant_files_admits_in_repo_relative_path() {
        // Happy path — a normal in-repo relative entry resolves under
        // canon_repo and is bundled into the payload as today.
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/123-foo");
        std::fs::create_dir_all(&feature_dir).unwrap();
        std::fs::create_dir_all(tmp.path().join("src")).unwrap();
        std::fs::write(tmp.path().join("src/lib.rs"), "fn main() {}").unwrap();
        std::fs::write(
            feature_dir.join("plan.md"),
            "## Affected Files\n\n\
             | File | Action |\n| --- | --- |\n\
             | `src/lib.rs` | Edit |\n",
        )
        .unwrap();

        let files = load_plan_relevant_files("123-foo", tmp.path())
            .unwrap()
            .files;
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "src/lib.rs");
        assert_eq!(files[0].content.as_deref(), Some("fn main() {}"));
    }

    #[test]
    fn load_plan_relevant_files_skips_case_fold_bypass() {
        // BE-INPUT-004 — `.ENV` lowercased to `.env` matches the pattern
        // and is rejected before the containment check runs. Important on
        // case-insensitive filesystems where the on-disk file is `.env`
        // but the plan author can spell it `.ENV` (or `.Env`) to bypass.
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/123-foo");
        std::fs::create_dir_all(&feature_dir).unwrap();
        std::fs::write(
            feature_dir.join("plan.md"),
            "## Affected Files\n\n\
             | File | Action |\n| --- | --- |\n\
             | `.ENV` | Edit |\n",
        )
        .unwrap();

        let err = load_plan_relevant_files("123-foo", tmp.path()).unwrap_err();
        match err {
            PayloadError::SecretExfiltration { path, pattern } => {
                assert_eq!(path, ".ENV");
                // Pattern label is the canonical lowercase form regardless
                // of which case the author spelled.
                assert_eq!(pattern, ".env");
            }
            other @ (PayloadError::UnknownExtension { .. }
            | PayloadError::ListsFileUnreadable { .. }
            | PayloadError::RequestListsUnwritable { .. }
            | PayloadError::ConfigUnreadable(_)
            | PayloadError::InvalidCommandName(_)
            | PayloadError::PathOutsideProject { .. }
            | PayloadError::ScenarioUnreadable { .. }
            | PayloadError::ScenariosUnlistable { .. }) => {
                panic!("expected SecretExfiltration, got {other:?}")
            }
        }
    }

    #[test]
    fn extract_section_name_pulls_section_from_step_prose() {
        let prose = "Fill the Technical Decisions section of the plan. The host returns the markdown body for the section; the walker forwards the response through the context.";
        assert_eq!(
            extract_section_name(prose).as_deref(),
            Some("Technical Decisions")
        );
    }

    #[test]
    fn extract_section_name_returns_none_when_phrase_absent() {
        let prose = "Do the thing. No section here.";
        assert!(extract_section_name(prose).is_none());
    }

    #[test]
    fn extract_section_body_pulls_body_until_next_h2() {
        let plan = "# Title\n\n\
                    ## Motivation\n\nWhy.\n\n\
                    ## Technical Decisions\n\nFirst decision.\n\nSecond decision.\n\n\
                    ## Affected Files\n\n| File | Action |\n";
        let body = extract_section_body(plan, "Technical Decisions").unwrap();
        assert!(body.contains("First decision."));
        assert!(body.contains("Second decision."));
        assert!(!body.contains("## Affected Files"));
    }

    #[test]
    fn extract_section_body_keeps_a_heading_inside_a_longer_fence_holding_a_shorter_one() {
        let plan = "## Technical Decisions\n\n````md\n```\n## Not a heading\n```\n## Still not\n````\n\nAfter.\n\n## Affected Files\n\nx\n";
        let body = extract_section_body(plan, "Technical Decisions").unwrap();
        assert!(body.contains("## Still not"));
        assert!(body.contains("After."));
        assert!(!body.contains("Affected Files"));
    }

    #[test]
    fn section_headings_skips_a_longer_or_tilde_fence_holding_a_heading_like_line() {
        let body = "## One\n\n````md\n```\n## Not one\n```\n## Not two\n````\n\n~~~\n## Not three\n~~~\n\n## Two\n";
        assert_eq!(
            section_headings(body),
            vec!["One".to_string(), "Two".to_string()]
        );
    }

    #[test]
    fn build_write_spec_body_request_inlines_existing_section_content() {
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(
            feature_dir.join("plan.md"),
            "# Plan\n\n\
             ## Technical Decisions\n\n\
             Use the standard library.\n\n\
             ## Affected Files\n\n| File | Action |\n",
        )
        .unwrap();

        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        let prose = "Fill the Technical Decisions section of the plan.";
        let value = build_write_spec_body_request(&ctx, tmp.path(), "plan", prose).unwrap();
        let obj = value.as_object().unwrap();
        assert_eq!(obj["section"], "Technical Decisions");
        assert_eq!(
            obj["existing-content"].as_str().unwrap(),
            "Use the standard library."
        );
        // The typed prefix leads in declaration order even when the
        // template fields could not be derived (no template on disk).
        let prefix: Vec<&str> = obj.keys().map(String::as_str).take(4).collect();
        assert_eq!(
            prefix,
            vec![
                "template-path",
                "template-content",
                "section",
                "feature-description"
            ]
        );
        assert_eq!(obj["template-path"], "");
    }

    #[test]
    fn build_write_spec_body_request_stays_typed_when_no_existing_content() {
        let tmp = tempdir().unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("999-empty".into()));
        let prose = "Fill the Motivation section of the spec.";
        let value = build_write_spec_body_request(&ctx, tmp.path(), "specify", prose).unwrap();
        let obj = value.as_object().unwrap();
        // No existing content found → no `existing-content` key added.
        assert!(!obj.contains_key("existing-content"));
        // Typed fields are still emitted (empty, not dropped).
        assert_eq!(obj["section"], "Motivation");
        assert_eq!(obj["feature-description"], "");
        // Context fields are preserved after the typed prefix.
        assert_eq!(obj["feature"], "999-empty");
    }

    #[test]
    fn build_write_spec_body_request_selects_file_by_running_command() {
        // A /ductus:specify re-run on a feature that has since gained a plan
        // must read spec.md's section, not plan.md's (and vice versa).
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(
            feature_dir.join("plan.md"),
            "# Plan\n\n## Motivation\n\nPlan motivation.\n",
        )
        .unwrap();
        fs::write(
            feature_dir.join("spec.md"),
            "# Spec\n\n## Motivation\n\nSpec motivation.\n",
        )
        .unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        let prose = "Fill the Motivation section of the file.";
        let plan = build_write_spec_body_request(&ctx, tmp.path(), "plan", prose).unwrap();
        assert_eq!(plan["existing-content"], "Plan motivation.");
        let spec = build_write_spec_body_request(&ctx, tmp.path(), "specify", prose).unwrap();
        assert_eq!(spec["existing-content"], "Spec motivation.");
    }

    #[test]
    fn build_write_spec_body_request_populates_template_and_description() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs/templates")).unwrap();
        fs::write(
            tmp.path().join("specs/templates/plan.md"),
            "# Plan template\n",
        )
        .unwrap();
        let mut ctx = Map::new();
        ctx.insert(
            "feature-description".into(),
            Value::String("webhook delivery".into()),
        );
        let prose = "Fill the Technical Decisions section of the plan.";
        let value = build_write_spec_body_request(&ctx, tmp.path(), "plan", prose).unwrap();
        assert_eq!(value["template-path"], "specs/templates/plan.md");
        assert_eq!(value["template-content"], "# Plan template\n");
        assert_eq!(value["feature-description"], "webhook delivery");
        assert_eq!(value["section"], "Technical Decisions");
    }

    #[test]
    fn load_template_falls_back_to_framework_source_layout() {
        // No installed {specs-root}/templates/ → the framework source
        // layout (the ductus repo itself) is the second candidate.
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("framework/templates/spec")).unwrap();
        fs::write(
            tmp.path().join("framework/templates/spec/spec.md"),
            "# Spec template\n",
        )
        .unwrap();
        let (path, content) = load_template("specify", tmp.path()).unwrap();
        assert_eq!(path, "framework/templates/spec/spec.md");
        assert_eq!(content, "# Spec template\n");
        // A command that fills no template resolves nothing.
        assert_eq!(
            load_template("review", tmp.path()).unwrap(),
            (String::new(), String::new())
        );
    }

    #[test]
    fn extract_section_name_ignores_whole_body_fill_prose() {
        // /ductus:specify's step 2 fills the whole spec body; its prose
        // mentions "a Motivation section" behind punctuation the heading
        // charset excludes, so no section is extracted.
        let prose = "Fill the new spec body following §spec-requirements: a \
                     Motivation section, Acceptance Criteria with concrete and \
                     testable checkboxes, and Open Questions.";
        assert!(extract_section_name(prose).is_none());
    }

    #[test]
    fn build_write_code_request_emits_typed_prefix_in_declaration_order() {
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(
            feature_dir.join("tasks.md"),
            "# Tasks\n\n## 1. Stub a module\n\n- [ ] Create stub\n- **Done when**: file exists.\n",
        )
        .unwrap();

        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        ctx.insert("task-number".into(), Value::String("1".into()));
        ctx.insert(
            "write-boundary".into(),
            Value::Array(vec![Value::String("runtime/**".into())]),
        );
        // A legacy field that should appear in the merged output AFTER the
        // typed prefix.
        ctx.insert("legacy-extra".into(), Value::String("kept".into()));

        let value = build_write_code_request(&ctx, tmp.path(), "implement").unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        // Cache-anchor order: constitution-excerpts, plan-relevant-files,
        // write-boundary, task — then legacy keys.
        // The fixture repo carries no command file, so the excerpt load
        // reports `command-file-missing` and the unexaminable key rides in
        // the stable prefix beside the excerpts it explains.
        let prefix: Vec<&str> = keys.iter().take(5).copied().collect();
        assert_eq!(
            prefix,
            vec![
                "constitution-excerpts",
                "constitution-excerpts-unexaminable",
                "plan-relevant-files",
                "write-boundary",
                "task"
            ]
        );
        assert!(keys.contains(&"legacy-extra"));
        assert_eq!(value["task"]["number"], "1");
        assert_eq!(value["task"]["heading"], "Stub a module");
    }

    /// Stage a repo with a spec file, for the assessSpecQuality builder tests.
    fn stage_assess_fixture(repo: &Path) {
        fs::create_dir_all(repo.join("specs/003-analyze")).unwrap();
        fs::write(repo.join("specs/003-analyze/spec.md"), "# Spec body\n").unwrap();
    }

    /// A walker context seeded with the rule one round trip assesses, as the
    /// walker seeds it (spec 060).
    fn assess_context() -> Map<String, Value> {
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("003-analyze".into()));
        ctx.insert(
            "path".into(),
            Value::String("specs/003-analyze/spec.md".into()),
        );
        ctx.insert(
            ASSESSED_RULE_KEY.into(),
            serde_json::json!({
                "id": "CFG-CONST-001",
                "statement": "Constants MUST live in a single central module.",
                "verification": "Every constant is sourced from the central module.",
                "severity": "must"
            }),
        );
        ctx.insert(
            LOADED_RULE_FILES_KEY.into(),
            serde_json::json!(["configuration-cross.md", "security-backend.md"]),
        );
        // A legacy dump key that must NOT leak into the typed payload.
        ctx.insert("stdout".into(), Value::String("noise".into()));
        ctx
    }

    #[test]
    fn build_assess_spec_quality_request_emits_documented_typed_shape() {
        let tmp = tempdir().unwrap();
        stage_assess_fixture(tmp.path());
        let value = build_assess_spec_quality_request(&assess_context(), tmp.path()).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        // The typed fields lead — and, per the data model, are the entire
        // payload: no raw walker-context dump trails them.
        assert_eq!(
            keys,
            vec!["spec-path", "spec-content", "rule", "loaded-rule-files"]
        );
        assert_eq!(value["spec-path"], "specs/003-analyze/spec.md");
        assert_eq!(value["spec-content"], "# Spec body\n");
        assert_eq!(value["rule"]["id"], "CFG-CONST-001");
        assert_eq!(value["rule"]["severity"], "must");
        assert_eq!(
            value["rule"]["statement"],
            "Constants MUST live in a single central module."
        );
        assert_eq!(
            value["rule"]["verification"],
            "Every constant is sourced from the central module."
        );
        assert_eq!(
            value["loaded-rule-files"],
            serde_json::json!(["configuration-cross.md", "security-backend.md"])
        );
    }

    /// A session target's `path` is the spec directory, as `write-session`
    /// records it; the request carries the spec file inside it, never the
    /// directory with nothing read from it.
    #[test]
    fn build_assess_spec_quality_request_reads_the_spec_a_directory_path_names() {
        let tmp = tempdir().unwrap();
        stage_assess_fixture(tmp.path());
        let mut context = assess_context();
        context.insert("path".into(), Value::String("specs/003-analyze".into()));
        let value = build_assess_spec_quality_request(&context, tmp.path()).unwrap();
        assert_eq!(value["spec-path"], "specs/003-analyze/spec.md");
        assert_eq!(value["spec-content"], "# Spec body\n");
    }

    #[test]
    fn build_assess_spec_quality_request_is_typed_even_when_context_is_bare() {
        // Missing spec file, no seeded rule: the typed shape still leads
        // with empty fields rather than reverting to a dump.
        let tmp = tempdir().unwrap();
        let mut ctx = Map::new();
        ctx.insert("path".into(), Value::String("specs/absent/spec.md".into()));
        let value = build_assess_spec_quality_request(&ctx, tmp.path()).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            vec!["spec-path", "spec-content", "rule", "loaded-rule-files"]
        );
        assert_eq!(value["spec-content"], "");
        assert_eq!(value["rule"]["id"], "");
        assert_eq!(value["rule"]["severity"], "");
        assert_eq!(value["loaded-rule-files"], serde_json::json!([]));
    }

    #[test]
    fn build_extension_request_routes_assess_spec_quality_to_typed_builder() {
        let tmp = tempdir().unwrap();
        stage_assess_fixture(tmp.path());
        let prose = "For every loaded MUST-tier rule, request an assessment.";
        let value = build_extension_request(
            "assessSpecQuality",
            &assess_context(),
            tmp.path(),
            "analyze",
            prose,
        )
        .unwrap();
        let obj = value.as_object().unwrap();
        assert!(obj.contains_key("spec-path"));
        assert_eq!(value["rule"]["id"], "CFG-CONST-001");
        // The raw context dump no longer reaches the host.
        assert!(!obj.contains_key("stdout"));
    }

    /// The step's phrase selects the tier of rules it asks about.
    #[test]
    fn a_step_s_phrase_selects_the_tier_it_asks_about() {
        assert_eq!(
            severity_from_step_prose("For every loaded MUST-tier rule"),
            RuleSeverity::Must
        );
        assert_eq!(
            severity_from_step_prose("For every loaded SHOULD-tier rule"),
            RuleSeverity::Should
        );
        assert_eq!(
            severity_from_step_prose("For every loaded rule"),
            RuleSeverity::Unspecified
        );
    }

    /// `load_rules` reads the listed files in order and sorts each rule by
    /// whether a request can assess it: a tier and a Verification make it
    /// assessable, in the tier its own Statement carries; lacking either, it
    /// is counted, never dropped. A file it cannot read — missing, or outside
    /// the repo — is counted too.
    #[test]
    fn load_rules_sorts_each_rule_by_whether_it_can_be_assessed() {
        let outer = tempdir().unwrap();
        let repo = outer.path().join("repo");
        fs::create_dir_all(repo.join("framework/rules")).unwrap();
        fs::write(
            outer.path().join("outside.md"),
            "### TO-OUT-001\n\n> MUST.\n\n**Verification:** v\n",
        )
        .unwrap();
        fs::write(
            repo.join("framework/rules/a.md"),
            "### TA-MUST-001\n\n> A MUST.\n\n**Verification:** a must.\n\n\
             ### TA-SHOULD-001\n\n> A SHOULD.\n\n**Verification:** a should.\n\n\
             ### TA-NONE-001\n\n> No keyword.\n\n**Verification:** a none.\n\n\
             ### TA-NOVER-001\n\n> A MUST with nothing to verify by.\n",
        )
        .unwrap();
        fs::write(
            repo.join("framework/rules/b.md"),
            "### TB-BOTH-001\n\n> Lists MUST paginate and SHOULD use cursors.\n\n**Verification:** b both.\n",
        )
        .unwrap();
        let mut ctx = Map::new();
        ctx.insert(
            "rule-files".into(),
            serde_json::json!([
                "framework/rules/a.md",
                "framework/rules/missing.md",
                "framework/rules/b.md",
                "../outside.md"
            ]),
        );
        let loaded = load_rules(&ctx, &repo).unwrap();
        let assessable: Vec<(&str, RuleSeverity)> = loaded
            .assessable
            .iter()
            .map(|rule| (rule.id.as_str(), rule.severity))
            .collect();
        assert_eq!(
            assessable,
            [
                ("TA-MUST-001", RuleSeverity::Must),
                ("TA-SHOULD-001", RuleSeverity::Should),
                ("TB-BOTH-001", RuleSeverity::Must),
            ]
        );
        assert_eq!(loaded.assessable[0].verification, "a must.");
        assert_eq!(loaded.assessable[0].statement, "A MUST.");
        assert_eq!(loaded.unassessable, 2);
        assert_eq!(loaded.unreadable_files, 2);
        // Only the files read are loaded, by basename and in listed order:
        // a load-conditioned yield never names a file nobody assessed.
        assert_eq!(loaded.files, ["a.md", "b.md"]);
        assert!(!loaded.is_empty());
    }

    /// An assessment sees the rule it asks about (spec 060, scenario
    /// `an-assessment-sees-the-rule-it-asks-about`): the request for a shipped
    /// rule carries its Statement, and `BE-API-001`'s Verification with the
    /// header table its own text points at ("the headers below"), which sits
    /// after the Verification's first blank line. Read through the shipped
    /// rule file so a change to how either is read fails here.
    #[test]
    fn a_request_carries_the_rules_statement_and_the_whole_verification() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut ctx = Map::new();
        ctx.insert(
            "rule-files".into(),
            serde_json::json!(["framework/rules/security-backend.md"]),
        );
        let loaded = load_rules(&ctx, &repo).unwrap();
        let rule = loaded
            .assessable
            .into_iter()
            .find(|rule| rule.id == "BE-API-001")
            .expect("BE-API-001 is assessable");
        assert!(
            rule.statement.contains("MUST"),
            "the Statement is carried: {:?}",
            rule.statement
        );
        let mut request_ctx = Map::new();
        request_ctx.insert(
            ASSESSED_RULE_KEY.into(),
            serde_json::to_value(&rule).unwrap(),
        );
        let request = build_assess_spec_quality_request(&request_ctx, &repo).unwrap();
        assert_eq!(request["rule"]["statement"], rule.statement.as_str());
        let verification = request["rule"]["verification"].as_str().unwrap();
        assert!(
            verification.contains("| Header | Value | Applies to |")
                && verification.contains("\n| `Content-Type` |"),
            "the header table reaches the request, a row to a line: {verification}"
        );
    }

    /// No rule file is an empty rule set; a set of only unassessable rules is
    /// not, since each of those is recorded on its own.
    #[test]
    fn a_rule_set_is_empty_only_when_it_holds_no_rule_at_all() {
        let tmp = tempdir().unwrap();
        assert!(load_rules(&Map::new(), tmp.path()).unwrap().is_empty());
        fs::write(
            tmp.path().join("r.md"),
            "### TR-NONE-001\n\n> No keyword.\n\n**Verification:** v\n",
        )
        .unwrap();
        let mut ctx = Map::new();
        ctx.insert("rule-files".into(), serde_json::json!(["r.md"]));
        let loaded = load_rules(&ctx, tmp.path()).unwrap();
        assert_eq!(loaded.assessable, [] as [AssessSpecQualityRule; 0]);
        assert!(!loaded.is_empty());
    }

    #[test]
    fn build_perform_review_request_bundles_scope_and_rules() {
        let tmp = tempdir().unwrap();
        // In-scope file and a rule file the pass should read off disk.
        fs::create_dir_all(tmp.path().join("runtime/src")).unwrap();
        fs::write(tmp.path().join("runtime/src/main.rs"), "fn main() {}").unwrap();
        fs::create_dir_all(tmp.path().join("framework/rules")).unwrap();
        fs::write(
            tmp.path().join("framework/rules/security-backend.md"),
            "# Security\n",
        )
        .unwrap();

        let mut ctx = Map::new();
        ctx.insert(
            "scope".into(),
            Value::Array(vec![
                Value::String("runtime/src/main.rs".into()),
                // An absent path is skipped, not an error.
                Value::String("runtime/src/absent.rs".into()),
            ]),
        );
        ctx.insert("rules-dir".into(), Value::String("framework/rules".into()));
        ctx.insert(
            "selected".into(),
            Value::Array(vec![Value::String("security-backend.md".into())]),
        );

        let value =
            build_perform_review_request(&ctx, tmp.path(), "Run the **security** pass.").unwrap();
        let obj = value.as_object().unwrap();
        // Typed prefix leads in cache-anchor order.
        let prefix: Vec<&str> = obj.keys().map(String::as_str).take(3).collect();
        assert_eq!(prefix, vec!["scope-files", "rule-files", "pass"]);
        assert_eq!(value["pass"], "security");
        // Only the readable scope file is bundled.
        assert_eq!(value["scope-files"].as_array().unwrap().len(), 1);
        assert_eq!(value["scope-files"][0]["path"], "runtime/src/main.rs");
        assert_eq!(value["scope-files"][0]["content"], "fn main() {}");
        assert_eq!(value["rule-files"][0]["name"], "security-backend.md");
        assert_eq!(value["rule-files"][0]["content"], "# Security\n");
    }

    /// A review fixture loading one file of each mapping class.
    fn review_rules_fixture() -> (tempfile::TempDir, Map<String, Value>) {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("framework/rules")).unwrap();
        let names = [
            "security-backend.md",
            "security-frontend.md",
            "performance-backend.md",
            "quality-cross.md",
            "api-backend.md",
            "project-notes.md",
        ];
        for name in names {
            fs::write(tmp.path().join("framework/rules").join(name), "# Rules\n").unwrap();
        }
        let mut ctx = Map::new();
        ctx.insert("rules-dir".into(), Value::String("framework/rules".into()));
        ctx.insert(
            "selected".into(),
            Value::Array(names.iter().map(|n| Value::String((*n).into())).collect()),
        );
        (tmp, ctx)
    }

    fn rule_file_names(value: &Value) -> Vec<String> {
        value["rule-files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["name"].as_str().unwrap().to_string())
            .collect()
    }

    /// Spec 025, AC12: every pass's request names the rules
    /// `discover-rule-files` named disabled, in its typed prefix, so a case a
    /// rule hands to one stays with the handing rule; with none disabled the
    /// request carries no such key.
    #[test]
    fn perform_review_names_the_disabled_rules_in_every_pass() {
        let (tmp, mut ctx) = review_rules_fixture();
        let quality =
            build_perform_review_request(&ctx, tmp.path(), "Run the **quality** pass").unwrap();
        assert!(quality.get("disabled-rules").is_none(), "{quality}");
        ctx.insert(
            "disabled-rules".into(),
            serde_json::json!(["BE-METRIC-001", "QUAL-TEST-001"]),
        );
        for pass in ["security", "quality", "efficiency"] {
            let value =
                build_perform_review_request(&ctx, tmp.path(), &format!("Run the **{pass}** pass"))
                    .unwrap();
            assert_eq!(
                value["disabled-rules"],
                serde_json::json!(["BE-METRIC-001", "QUAL-TEST-001"]),
                "{pass}"
            );
            // In the typed prefix, after `loaded-rule-files`, not only in the
            // legacy tail the walker's context also feeds.
            let keys: Vec<&str> = value
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            let at = |key: &str| keys.iter().position(|k| *k == key).unwrap();
            assert_eq!(
                at("disabled-rules"),
                at("loaded-rule-files") + 1,
                "{keys:?}"
            );
        }
    }

    #[test]
    fn perform_review_names_the_pass_and_carries_only_its_rule_files() {
        // Spec 020, scenario `every-loaded-rule-file-has-a-pass`: the walker
        // names the pass from the step's prose, and each pass's `rule-files`
        // holds the loaded files the mapping gives it — security-*.md to
        // security, performance-*.md to efficiency, every other file
        // (quality-cross.md, design-time files, an unrecognized suffix) to
        // quality; reuse and simplicity apply none.
        let (tmp, ctx) = review_rules_fixture();
        let request = |prose: &str| build_perform_review_request(&ctx, tmp.path(), prose).unwrap();

        let security = request("Run the **security** pass over the in-scope files");
        assert_eq!(security["pass"], "security");
        assert_eq!(
            rule_file_names(&security),
            ["security-backend.md", "security-frontend.md"]
        );
        let quality = request("Run the **quality** pass: detect bugs");
        assert_eq!(quality["pass"], "quality");
        assert_eq!(
            rule_file_names(&quality),
            ["quality-cross.md", "api-backend.md", "project-notes.md"]
        );
        let efficiency = request("Run the **efficiency** pass: flag N+1 queries");
        assert_eq!(efficiency["pass"], "efficiency");
        assert_eq!(rule_file_names(&efficiency), ["performance-backend.md"]);
        for pass in ["reuse", "simplicity"] {
            let value = request(&format!("Run the **{pass}** pass"));
            assert_eq!(value["pass"], pass);
            assert!(rule_file_names(&value).is_empty(), "{pass} applies no file");
        }
    }

    #[test]
    fn perform_review_carries_what_the_security_pass_needs_to_route() {
        // Spec 020, scenario `review-reports-a-defect-under-its-owner`: a
        // load condition is judged against every loaded file, and the pass
        // that applies an owner's file is known, so a finding stays with the
        // yielding rule when the owner's file is not loaded or its pass did
        // not run.
        let (tmp, mut ctx) = review_rules_fixture();
        ctx.insert(
            PASSES_RUN_KEY.into(),
            serde_json::json!(["security", "quality"]),
        );
        let value =
            build_perform_review_request(&ctx, tmp.path(), "Run the **security** pass").unwrap();
        let loaded: Vec<(&str, &str)> = value["loaded-rule-files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| (f["name"].as_str().unwrap(), f["pass"].as_str().unwrap()))
            .collect();
        assert_eq!(
            loaded,
            [
                ("security-backend.md", "security"),
                ("security-frontend.md", "security"),
                ("performance-backend.md", "efficiency"),
                ("quality-cross.md", "quality"),
                ("api-backend.md", "quality"),
                ("project-notes.md", "quality"),
            ]
        );
        assert_eq!(
            value["passes-run"],
            serde_json::json!(["security", "quality"])
        );
    }

    #[test]
    fn passes_run_names_the_passes_a_procedure_performs() {
        let step = |n: u32, prose: &str| Step::Extension {
            number: StepNumber(vec![n]),
            identifier: "performReview".into(),
            prose: prose.into(),
            location: SourceRange {
                start_line: n,
                start_col: 1,
                end_line: n,
                end_col: 1,
            },
        };
        let procedure = Procedure {
            command: "review".into(),
            steps: vec![
                step(1, "Run the **security** pass"),
                step(2, "Run the **efficiency** pass"),
            ],
        };
        assert_eq!(passes_run(&procedure), ["security", "efficiency"]);
    }

    #[test]
    fn review_reference_names_the_rule_file_mapping() {
        // The compiled table `review_pass_for_rule_file` is canonical, and
        // `framework/reference/review.md` §Load rules states it in prose.
        // This holds the two together: the section names every pattern the
        // table keys on, each beside the pass it maps to.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let text = fs::read_to_string(root.join("framework/reference/review.md")).unwrap();
        let start = text.find("## Load rules").expect("§Load rules heading");
        let section = &text[start..];
        let section = &section[..section[3..].find("\n## ").map_or(section.len(), |i| i + 3)];
        for (pattern, probe) in [
            ("`security-*.md`", "security-x.md"),
            ("`performance-*.md`", "performance-x.md"),
            ("`quality-cross.md`", "quality-cross.md"),
            ("every other loaded file", "other-x.md"),
        ] {
            let pass = review_pass_for_rule_file(probe);
            let line = section
                .lines()
                .find(|l| l.contains(pattern))
                .unwrap_or_else(|| panic!("§Load rules names no `{pattern}` mapping"));
            assert!(
                line.contains(&format!("{pass} pass")),
                "`{pattern}` line must name the {pass} pass: {line}"
            );
        }
    }

    #[test]
    fn build_perform_review_request_is_empty_without_scope_or_rules() {
        let tmp = tempdir().unwrap();
        let ctx = Map::new();
        let value =
            build_perform_review_request(&ctx, tmp.path(), "Run the **reuse** pass.").unwrap();
        assert_eq!(value["pass"], "reuse");
        assert_eq!(
            value["scope-files"].as_array().unwrap().as_slice(),
            [] as [Value; 0]
        );
        assert_eq!(
            value["rule-files"].as_array().unwrap().as_slice(),
            [] as [Value; 0]
        );
    }

    #[test]
    fn load_scope_files_confines_reads_to_the_repo_root() {
        // BE-INPUT-004: a `scope` entry that escapes the repo (absolute or
        // `..` traversal) or does not exist is skipped, never read into the
        // performReview payload; only the in-repo file is bundled.
        let outer = tempdir().unwrap();
        let repo = outer.path().join("repo");
        fs::create_dir_all(repo.join("src")).unwrap();
        fs::write(repo.join("src/in.rs"), "fn a() {}").unwrap();
        // A secret file OUTSIDE the repo the traversal/absolute entries target.
        fs::write(outer.path().join("secret.txt"), "leaked").unwrap();
        let abs_secret = outer
            .path()
            .join("secret.txt")
            .canonicalize()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let abs_secret_name = abs_secret.clone();

        let mut ctx = Map::new();
        ctx.insert(
            "scope".into(),
            Value::Array(vec![
                Value::String("src/in.rs".into()),     // in-repo → read
                Value::String("../secret.txt".into()), // traversal → skipped
                Value::String(abs_secret),             // absolute → skipped
                Value::String("src/absent.rs".into()), // missing → skipped
            ]),
        );

        let (files, refused) = load_scope_files(&ctx, &repo);
        assert_eq!(refused, ["../secret.txt".to_string(), abs_secret_name]);
        assert_eq!(files.len(), 1, "only the in-repo scope file is read");
        assert_eq!(files[0].path, "src/in.rs");
        assert_eq!(files[0].content.as_deref(), Some("fn a() {}"));
    }

    /// A result that took the file form: no inline list, and `lists-file`
    /// naming `file`.
    fn file_form_result(file: &str) -> Value {
        serde_json::json!({"form": "file", "scope-count": 2, "lists-file": file})
    }

    /// A result past the read size gets its lists back whole from its list
    /// file, beside the counts and the file's name, so the scope a review
    /// loads from it is the whole scope (066 scenario
    /// `scope-results-have-a-bounded-size`; spec 080).
    #[test]
    fn a_file_form_result_gets_its_lists_back_from_its_list_file() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("src")).unwrap();
        fs::write(tmp.path().join("src/a.rs"), "fn a() {}").unwrap();
        fs::write(tmp.path().join("src/b.rs"), "fn b() {}").unwrap();
        fs::write(
            tmp.path().join("lists.json"),
            r#"{"scope": ["src/a.rs", "src/b.rs"], "modified-since": []}"#,
        )
        .unwrap();
        let mut result = file_form_result("lists.json");
        let restored = restore_lists("compute-review-scope", &mut result, tmp.path()).unwrap();
        assert_eq!(restored, ["scope", "modified-since"]);
        assert_eq!(
            result,
            serde_json::json!({
                "form": "file",
                "scope-count": 2,
                "lists-file": "lists.json",
                "scope": ["src/a.rs", "src/b.rs"],
                "modified-since": [],
            })
        );
        let (files, _) = load_scope_files(result.as_object().unwrap(), tmp.path());
        let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["src/a.rs", "src/b.rs"]);
    }

    /// `resolve-anchor` and `read-deprecation-labels` past the read size get
    /// their lists back from their list files through the counts they carry
    /// (067 task 35): the real primitives' file forms, so a step reads
    /// `references`, `unresolved`, `labels` and `unreadable` whole.
    #[test]
    fn resolve_anchor_and_read_deprecation_labels_get_their_lists_back() {
        let tmp = tempdir().unwrap();
        fs::write(tmp.path().join("markers.md"), "<!-- §known -->\n").unwrap();
        fs::write(tmp.path().join("citing.md"), "See §known and §unknown.\n").unwrap();
        fs::write(
            tmp.path().join("r.md"),
            "### BE-OLD-001\n\n**DEPRECATED in 0.60.0:** moved; removed in 0.62.0.\n",
        )
        .unwrap();
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 1\n",
        )
        .unwrap();

        let anchors = crate::primitives::resolve_anchor::run(
            &crate::schema::primitives::ResolveAnchorArgs {
                path: "citing.md".into(),
                markers_path: Some("markers.md".into()),
            },
            tmp.path(),
        )
        .unwrap();
        let mut value = serde_json::to_value(&anchors).unwrap();
        assert_eq!(value["form"], "file");
        assert!(value.get("references").is_none());
        let restored = restore_lists("resolve-anchor", &mut value, tmp.path()).unwrap();
        assert_eq!(restored, ["references", "unresolved"]);
        assert_eq!(value["references"].as_array().unwrap().len(), 2);
        assert_eq!(value["unresolved"], serde_json::json!(["unknown"]));

        // A list file lacking a list its result counts halts the walk.
        let mut value = serde_json::to_value(&anchors).unwrap();
        let file = value["lists-file"].as_str().unwrap().to_string();
        fs::write(tmp.path().join(file), r#"{"references": []}"#).unwrap();
        assert!(matches!(
            restore_lists("resolve-anchor", &mut value, tmp.path()),
            Err(PayloadError::ListsFileUnreadable { .. })
        ));

        let labels = crate::primitives::read_deprecation_labels::run(
            &crate::schema::primitives::ReadDeprecationLabelsArgs {
                rule_files: vec!["r.md".into(), "gone.md".into()],
            },
            tmp.path(),
        )
        .unwrap();
        let mut value = serde_json::to_value(&labels).unwrap();
        assert_eq!(value["form"], "file");
        assert!(value.get("labels").is_none());
        let restored = restore_lists("read-deprecation-labels", &mut value, tmp.path()).unwrap();
        assert_eq!(restored, ["labels", "unreadable"]);
        assert_eq!(value["labels"].as_array().unwrap().len(), 1);
        assert_eq!(value["unreadable"], serde_json::json!(["gone.md"]));
    }

    /// `discover-rule-files` past the read size gets its `notices` back from
    /// its list file, with or without `rules`, so the notice lines a walk
    /// emits are the whole list (022 task 32): the real primitive's file form,
    /// read back through the count it carries.
    #[test]
    fn discover_rule_files_past_the_read_size_gets_its_notices_back() {
        use std::fmt::Write as _;
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("framework/rules")).unwrap();
        fs::write(
            tmp.path().join("framework/rules/quality-cross.md"),
            "# rule\n",
        )
        .unwrap();
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        let keys = (0..200).fold(String::new(), |mut keys, n| {
            let _ = writeln!(keys, "stray-{n:03} = 1");
            keys
        });
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            format!("[artifacts]\nread-size-bytes = 2000\n\n[rules]\n{keys}"),
        )
        .unwrap();
        for rules in [false, true] {
            let args = crate::schema::primitives::DiscoverRuleFilesArgs {
                rules,
                ..Default::default()
            };
            let result = crate::primitives::discover_rule_files::run(&args, tmp.path()).unwrap();
            let mut value = serde_json::to_value(&result).unwrap();
            assert_eq!(value["form"], "file", "rules {rules}");
            assert!(value.get("notices").is_none(), "rules {rules}");
            let restored = restore_lists("discover-rule-files", &mut value, tmp.path()).unwrap();
            assert!(
                restored.contains(&"notices".to_string()),
                "rules {rules}: {restored:?}"
            );
            let notices = value["notices"].as_array().unwrap();
            assert_eq!(notices.len(), 201, "rules {rules}");
            assert_eq!(
                notices[200], "loading rule files: quality-cross.md",
                "rules {rules}"
            );
        }
    }

    /// A key the list file holds and the result carries inline, as
    /// `compute-review-scope`'s `diff-base` is, keeps its inline value and is
    /// not named restored, so it stays in the legacy tail (022's data model).
    #[test]
    fn a_key_the_result_carries_inline_is_not_restored() {
        let tmp = tempdir().unwrap();
        fs::write(
            tmp.path().join("lists.json"),
            r#"{"diff-base": "from-the-file", "scope": ["src/a.rs"]}"#,
        )
        .unwrap();
        let mut result = file_form_result("lists.json");
        result["diff-base"] = serde_json::json!("inline");
        let restored = restore_lists("compute-review-scope", &mut result, tmp.path()).unwrap();
        assert_eq!(restored, ["scope"]);
        assert_eq!(result["diff-base"], "inline");
        assert_eq!(result["scope"], serde_json::json!(["src/a.rs"]));
    }

    /// An inline result, and a value that is no object, are left as they are,
    /// and no file is read for them.
    #[test]
    fn an_inline_result_is_left_as_it_is() {
        let tmp = tempdir().unwrap();
        for original in [
            serde_json::json!({"form": "inline", "scope": [], "lists-file": "absent.json"}),
            serde_json::json!({"scope": ["src/a.rs"]}),
            serde_json::json!(["not", "an", "object"]),
        ] {
            let mut result = original.clone();
            assert_eq!(
                restore_lists("compute-review-scope", &mut result, tmp.path()).unwrap(),
                [] as [String; 0]
            );
            assert_eq!(result, original);
        }
    }

    /// A list file that is missing, unnamed, outside the project, not JSON, or
    /// holds no object halts the walk rather than leaving the lists absent,
    /// which a later step would read as empty.
    #[test]
    fn an_unreadable_list_file_is_an_error_not_an_empty_list() {
        let outer = tempdir().unwrap();
        let repo = outer.path().join("repo");
        fs::create_dir_all(&repo).unwrap();
        fs::write(outer.path().join("outside.json"), r#"{"scope": []}"#).unwrap();
        fs::write(repo.join("not-json.json"), "{").unwrap();
        fs::write(repo.join("not-object.json"), r#"["src/a.rs"]"#).unwrap();
        for file in [
            "",
            "absent.json",
            "../outside.json",
            "not-json.json",
            "not-object.json",
        ] {
            match restore_lists("compute-review-scope", &mut file_form_result(file), &repo) {
                Err(PayloadError::ListsFileUnreadable { path, .. }) => assert_eq!(path, file),
                other => panic!("{file:?}: expected ListsFileUnreadable, got {other:?}"),
            }
        }
        let mut unnamed = serde_json::json!({"form": "file"});
        assert!(matches!(
            restore_lists("compute-review-scope", &mut unnamed, &repo),
            Err(PayloadError::ListsFileUnreadable { .. })
        ));
    }

    /// A list file lacking a list its result counts halts the walk, naming
    /// the list, rather than leaving the list absent, which a later step would
    /// read as empty: a counts-only result never reads as an empty scope (066
    /// scenario `scope-results-have-a-bounded-size`). `diff-cross-spec`'s
    /// count names `cross-spec-paths`, and `prune-tasks`' `removed-count` and
    /// `kept-count` count no list, so a file without them is whole.
    #[test]
    fn a_list_file_lacking_a_counted_list_is_an_error_naming_it() {
        let tmp = tempdir().unwrap();
        fs::write(
            tmp.path().join("no-scope.json"),
            r#"{"modified-since": []}"#,
        )
        .unwrap();
        fs::write(
            tmp.path().join("scope-not-list.json"),
            r#"{"scope": "src/a.rs"}"#,
        )
        .unwrap();
        fs::write(tmp.path().join("cross-spec.json"), r#"{"cross-spec": []}"#).unwrap();
        fs::write(tmp.path().join("sections.json"), r#"{"sections": []}"#).unwrap();
        let unreadable = |primitive: &str, mut result: Value| match restore_lists(
            primitive,
            &mut result,
            tmp.path(),
        ) {
            Err(PayloadError::ListsFileUnreadable { reason, .. }) => reason,
            other => panic!("{primitive}: expected ListsFileUnreadable, got {other:?}"),
        };
        for file in ["no-scope.json", "scope-not-list.json"] {
            assert_eq!(
                unreadable("compute-review-scope", file_form_result(file)),
                "it holds no `scope` list",
                "{file}"
            );
        }
        let cross_spec = serde_json::json!({"form": "file", "cross-spec-count": 0, "lists-file": "cross-spec.json"});
        assert_eq!(
            unreadable("diff-cross-spec", cross_spec),
            "it holds no `cross-spec-paths` list"
        );
        let mut prune = serde_json::json!({
            "form": "file",
            "removed-count": 1,
            "kept-count": 2,
            "sections-count": 0,
            "lists-file": "sections.json",
        });
        assert_eq!(
            restore_lists("prune-tasks", &mut prune, tmp.path()).unwrap(),
            ["sections"]
        );
    }

    /// A list read back from a list file stays out of the legacy tail, as the
    /// primitive's file form left it out, while a key the marker does not
    /// name, and the typed prefix, pass as before (spec 080).
    #[test]
    fn a_restored_list_stays_out_of_the_legacy_tail() {
        let mut ctx = Map::new();
        ctx.insert("scope".into(), serde_json::json!(["src/a.rs"]));
        ctx.insert("scope-count".into(), serde_json::json!(1));
        ctx.insert("selected".into(), serde_json::json!(["a.md"]));
        ctx.insert(RESTORED_LISTS.into(), serde_json::json!(["scope"]));
        let mut object = Map::new();
        object.insert("pass".into(), serde_json::json!("security"));
        merge_legacy_context(&mut object, &ctx);
        assert_eq!(
            Value::Object(object),
            serde_json::json!({"pass": "security", "scope-count": 1, "selected": ["a.md"]})
        );
    }

    #[test]
    fn write_code_merge_filters_walker_accumulator_keys() {
        let tmp = tempdir().unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        ctx.insert("legacy-extra".into(), Value::String("kept".into()));
        // Walker-internal accumulator state that must not ride along.
        ctx.insert(
            "llm:writeSpecBody".into(),
            serde_json::json!({ "content": "prior response" }),
        );
        ctx.insert("findings".into(), serde_json::json!([{ "rule": "X" }]));

        let value = build_write_code_request(&ctx, tmp.path(), "implement").unwrap();
        let obj = value.as_object().unwrap();
        assert!(!obj.contains_key("llm:writeSpecBody"));
        assert!(!obj.contains_key("findings"));
        assert_eq!(obj["legacy-extra"], "kept");
        // The cache-anchor prefix is untouched by the filtering.
        let prefix: Vec<&str> = obj.keys().map(String::as_str).take(5).collect();
        assert_eq!(
            prefix,
            vec![
                "constitution-excerpts",
                "constitution-excerpts-unexaminable",
                "plan-relevant-files",
                "write-boundary",
                "task"
            ]
        );
    }

    #[test]
    fn perform_review_merge_keeps_primitive_results_drops_accumulators() {
        // Pass N must not see passes 1..N-1's findings, observations, or
        // llm:* echoes, but keeps the task-46 result threading: scope/diff-base
        // from compute-review-scope, selected/rules-dir/notices from
        // discover-rule-files.
        let tmp = tempdir().unwrap();
        let mut ctx = Map::new();
        ctx.insert("scope".into(), serde_json::json!(["runtime/src/a.rs"]));
        ctx.insert("diff-base".into(), Value::String("abc1234".into()));
        ctx.insert("rules-dir".into(), Value::String("framework/rules".into()));
        ctx.insert("selected".into(), serde_json::json!(["reuse.md"]));
        ctx.insert("notices".into(), serde_json::json!(["fallback notice"]));
        ctx.insert(
            "findings".into(),
            serde_json::json!([{ "rule": "SEC-BE-001" }]),
        );
        ctx.insert(
            "observations".into(),
            serde_json::json!([{ "text": "perf: repeated scan" }]),
        );
        ctx.insert(
            "llm:performReview".into(),
            serde_json::json!({ "findings": [] }),
        );

        let value = build_perform_review_request(&ctx, tmp.path(), "").unwrap();
        let obj = value.as_object().unwrap();
        assert!(!obj.contains_key("findings"));
        assert!(!obj.contains_key("observations"));
        assert!(!obj.contains_key("llm:performReview"));
        for kept in ["scope", "diff-base", "rules-dir", "selected", "notices"] {
            assert!(obj.contains_key(kept), "primitive result `{kept}` dropped");
        }
    }

    /// The payload's shape, over a branch-scoped spec that carries its own
    /// scenarios — the case the source scenarios exist to cover.
    #[test]
    fn build_route_fold_request_emits_typed_shape_with_source_scenarios() {
        let tmp = tempdir().unwrap();
        let staged = tmp.path().join("specs/1234.1-widget-cache");
        fs::create_dir_all(staged.join("scenarios")).unwrap();
        fs::write(
            staged.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\nfolds-into: 050-alpha\n---\n\n# staged\n",
        )
        .unwrap();
        fs::write(
            staged.join("scenarios/eviction.md"),
            "---\nsection: Behavior\n---\n\n# Eviction\n",
        )
        .unwrap();
        fs::write(
            staged.join("scenarios/warmup.md"),
            "---\nsection: Motivation\n---\n\n# Warmup\n",
        )
        .unwrap();
        let target = tmp.path().join("specs/050-alpha");
        fs::create_dir_all(&target).unwrap();
        fs::write(
            target.join("spec.md"),
            "---\nstatus: done\ndependencies: []\n---\n\n# alpha\n\n## Motivation\n\nx\n\n             ```text\n## Not A Section\n```\n\n## Behavior\n\ny\n",
        )
        .unwrap();

        let mut ctx = Map::new();
        ctx.insert(
            "feature".into(),
            Value::String("1234.1-widget-cache".into()),
        );
        // A dump key that must NOT leak into the typed payload.
        ctx.insert("stdout".into(), Value::String("noise".into()));

        let value = build_route_fold_request(&ctx, tmp.path()).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            vec![
                "feature",
                "spec-content",
                "scenarios",
                "fold-target",
                "target-content",
                "target-status",
                "target-sections",
                "routes",
            ]
        );
        assert_eq!(value["feature"], "1234.1-widget-cache");
        assert!(
            value["spec-content"]
                .as_str()
                .unwrap()
                .contains("folds-into: 050-alpha")
        );
        // Source scenarios are context, sorted by slug.
        assert_eq!(value["scenarios"][0]["slug"], "eviction");
        assert_eq!(value["scenarios"][0]["section"], "Behavior");
        assert_eq!(value["scenarios"][1]["slug"], "warmup");
        // The target is taken from the spec's own `folds-into`, not a
        // context key.
        assert_eq!(value["fold-target"], "050-alpha");
        assert_eq!(value["target-status"], "done");
        // A `## ` inside a fence is an example, not a fold destination.
        assert_eq!(
            value["target-sections"],
            serde_json::json!(["Motivation", "Behavior"])
        );
        assert_eq!(
            value["routes"],
            serde_json::json!(["body-edit", "scenario"])
        );
    }

    /// A spec with no scenarios and an unresolvable target still produces a
    /// payload: the target's absence is `retire-feature`'s refusal to make
    /// at the end of the fold, not this builder's.
    #[test]
    fn build_route_fold_request_degrades_rather_than_failing() {
        let tmp = tempdir().unwrap();
        let staged = tmp.path().join("specs/1234.1-staged");
        fs::create_dir_all(&staged).unwrap();
        fs::write(
            staged.join("spec.md"),
            "---\nstatus: draft\ndependencies: []\nfolds-into: 099-elsewhere\n---\n\n# staged\n",
        )
        .unwrap();

        let mut ctx = Map::new();
        ctx.insert("path".into(), Value::String("specs/1234.1-staged".into()));

        let value = build_route_fold_request(&ctx, tmp.path()).unwrap();
        assert_eq!(value["feature"], "1234.1-staged");
        assert_eq!(value["fold-target"], "099-elsewhere");
        assert_eq!(value["target-content"], "");
        assert_eq!(value["target-status"], "");
        assert!(value.get("scenarios").is_none());
        assert!(value.get("target-sections").is_none());
    }

    /// BE-INPUT-004: `folds-into` is hand-authored, so it must not reach the
    /// filesystem uncontained. A traversing target reads nothing rather than
    /// lifting a `spec.md` from outside the repo into a payload bound for the
    /// host.
    #[test]
    fn build_route_fold_request_refuses_a_traversing_fold_target() {
        let tmp = tempdir().unwrap();
        // A `spec.md` outside the repo root, reachable only by traversal.
        let outside = tmp.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("spec.md"), "SECRET-OUTSIDE-THE-REPO\n").unwrap();

        let repo = tmp.path().join("repo");
        let staged = repo.join("specs/1234.1-staged");
        fs::create_dir_all(&staged).unwrap();
        fs::write(
            staged.join("spec.md"),
            "---\nstatus: draft\ndependencies: []\nfolds-into: ../../outside\n---\n\n# staged\n",
        )
        .unwrap();

        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("1234.1-staged".into()));

        let value = build_route_fold_request(&ctx, &repo).unwrap();
        assert_eq!(value["fold-target"], "../../outside");
        assert_eq!(
            value["target-content"], "",
            "a traversing fold target must read nothing"
        );
        assert_eq!(value["target-status"], "");
    }

    /// A spec declaring no fold target yields an empty one rather than
    /// inventing a destination.
    #[test]
    fn build_route_fold_request_leaves_an_undeclared_target_empty() {
        let tmp = tempdir().unwrap();
        let staged = tmp.path().join("specs/1234.1-standalone");
        fs::create_dir_all(&staged).unwrap();
        fs::write(
            staged.join("spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# standalone\n",
        )
        .unwrap();

        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("1234.1-standalone".into()));

        let value = build_route_fold_request(&ctx, tmp.path()).unwrap();
        assert_eq!(value["fold-target"], "");
        assert_eq!(value["target-content"], "");
    }

    // -- 022 task 73: exec fold's writeSpecBody carries the upstream spec ------

    /// The upstream spec `stage_fold` writes at `FOLD_TARGET`.
    const UPSTREAM_SPEC: &str = "---\nstatus: done\ndependencies: []\n---\n\n# alpha\n\n\
        ## Motivation\n\nwhy\n\n## Behavior\n\nupstream behavior\n";

    /// A branch-scoped spec at `FOLD_SPEC` whose frontmatter carries
    /// `folds_into` (a whole line, or nothing), beside the upstream
    /// `UPSTREAM_SPEC`. The branch-scoped spec has a `Behavior` section of its
    /// own, so a read of the wrong file shows. The context is the session's.
    fn stage_fold(repo: &Path, folds_into: &str) -> Map<String, Value> {
        for (rel, text) in [
            (
                FOLD_SPEC,
                format!(
                    "---\nstatus: done\ndependencies: []\n{folds_into}---\n\n# staged\n\n\
                     ## Behavior\n\nstaged behavior\n"
                ),
            ),
            (FOLD_TARGET, UPSTREAM_SPEC.to_string()),
        ] {
            let file = repo.join(rel);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("1234.1-staged".into()));
        ctx.insert("path".into(), Value::String("specs/1234.1-staged".into()));
        ctx
    }

    /// `ctx` as it stands once step 4's `routeFold` answered `answer`.
    fn routed(mut ctx: Map<String, Value>, answer: Value) -> Map<String, Value> {
        ctx.insert("llm:routeFold".into(), answer);
        ctx
    }

    /// `/fold` step 6's request, built from the step's own prose.
    fn fold_write_spec_body(repo: &Path, ctx: &Map<String, Value>) -> Value {
        build_extension_request(
            "writeSpecBody",
            ctx,
            repo,
            "fold",
            "**Body-edit route only** — fold the content into the named section of the upstream spec.",
        )
        .unwrap()
    }

    #[test]
    fn a_fold_write_spec_body_carries_the_upstream_spec_and_its_routed_section() {
        let tmp = tempdir().unwrap();
        let ctx = routed(
            stage_fold(tmp.path(), "folds-into: 050-alpha\n"),
            serde_json::json!({ "route": "body-edit", "section": "Behavior" }),
        );
        let value = fold_write_spec_body(tmp.path(), &ctx);
        assert_eq!(value["section"], "Behavior", "{value}");
        assert_eq!(value["fold-target"], "050-alpha");
        assert_eq!(value["target-content"], UPSTREAM_SPEC);
        // The section's current body is the upstream spec's, not the staged one's.
        assert_eq!(value["existing-content"], "upstream behavior");
        assert!(value.get("content-form").is_none(), "{value}");
        assert!(value.get("target-path").is_none(), "{value}");
        assert!(value.get("existing-path").is_none(), "{value}");
        // A fold fills no template, and the answer is not echoed back.
        assert_eq!(value["template-path"], "");
        assert!(value.get("llm:routeFold").is_none(), "{value}");

        // `/plan` and `/specify` carry no upstream spec.
        for command in ["plan", "specify"] {
            let other = build_extension_request(
                "writeSpecBody",
                &ctx,
                tmp.path(),
                command,
                "Fill the Behavior section of the file.",
            )
            .unwrap();
            for key in ["fold-target", "target-content", "target-path"] {
                assert!(other.get(key).is_none(), "{command}: {other}");
            }
        }
    }

    #[test]
    fn a_fold_write_spec_body_past_the_read_size_names_the_upstream_spec() {
        let tmp = tempdir().unwrap();
        let ctx = routed(
            stage_fold(tmp.path(), "folds-into: 050-alpha\n"),
            serde_json::json!({ "route": "body-edit", "section": "Behavior" }),
        );
        fs::write(
            tmp.path().join(FOLD_TARGET),
            format!("{UPSTREAM_SPEC}{}", "a line of spec text\n".repeat(200)),
        )
        .unwrap();
        set_read_size(tmp.path(), "1000");
        let value = fold_write_spec_body(tmp.path(), &ctx);
        assert_eq!(value["content-form"], "path", "{value}");
        assert!(value.get("target-content").is_none(), "{value}");
        assert!(value.get("existing-content").is_none(), "{value}");
        assert_eq!(value["target-path"], FOLD_TARGET);
        assert_eq!(value["existing-path"], FOLD_TARGET);
        // What the host decides with stays inline.
        assert_eq!(value["section"], "Behavior");
        assert_eq!(value["fold-target"], "050-alpha");
        assert!(serde_json::to_vec(&value).unwrap().len() <= 1000, "{value}");

        // The upstream spec is a body of its own: bounded though the section
        // it was routed to is not there to read.
        let ctx = routed(
            ctx,
            serde_json::json!({ "route": "body-edit", "section": "Missing" }),
        );
        let value = fold_write_spec_body(tmp.path(), &ctx);
        assert_eq!(value["content-form"], "path", "{value}");
        assert!(value.get("target-content").is_none(), "{value}");
        assert_eq!(value["target-path"], FOLD_TARGET);
        assert!(value.get("existing-path").is_none(), "{value}");
    }

    /// Step 6 is for the body-edit route alone, so a scenario answer, or no
    /// answer, names no section and reads none.
    #[test]
    fn a_fold_write_spec_body_names_no_section_off_the_body_edit_route() {
        let tmp = tempdir().unwrap();
        let staged = stage_fold(tmp.path(), "folds-into: 050-alpha\n");
        for ctx in [
            routed(
                staged.clone(),
                serde_json::json!({ "route": "scenario", "scenario": "eviction", "section": "Behavior" }),
            ),
            staged,
        ] {
            let value = fold_write_spec_body(tmp.path(), &ctx);
            assert_eq!(value["section"], "", "{value}");
            assert!(value.get("existing-content").is_none(), "{value}");
            assert_eq!(value["fold-target"], "050-alpha");
        }
    }

    /// A branch-scoped spec that names no upstream, or one leaving the
    /// project, sends no section at all: never its own, which the session's
    /// `path` names, nor one from a `spec.md` directly under the spec root,
    /// which an empty target would name, and never a file outside the project
    /// (BE-INPUT-004).
    #[test]
    fn a_fold_write_spec_body_reads_no_section_but_the_upstream_specs() {
        let tmp = tempdir().unwrap();
        let outside = tmp.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(
            outside.join("spec.md"),
            "## Behavior\n\nSECRET-OUTSIDE-THE-REPO\n",
        )
        .unwrap();
        let repo = tmp.path().join("repo");
        fs::create_dir_all(repo.join("specs")).unwrap();
        fs::write(
            repo.join("specs/spec.md"),
            "## Behavior\n\nspec-root behavior\n",
        )
        .unwrap();
        for (declared, target) in [("", ""), ("folds-into: ../../outside\n", "../../outside")] {
            let ctx = routed(
                stage_fold(&repo, declared),
                serde_json::json!({ "route": "body-edit", "section": "Behavior" }),
            );
            let value = fold_write_spec_body(&repo, &ctx);
            assert_eq!(value["fold-target"], target, "{value}");
            assert_eq!(value["target-content"], "", "{value}");
            assert!(value.get("existing-content").is_none(), "{value}");
            assert_eq!(value["section"], "Behavior");
        }
    }

    /// The fields the walk's arguments supplied ride inline, the rest are
    /// named in `missing` in the flow's order, and the registry's entries are
    /// listed for the host's duplicate checks.
    #[test]
    fn build_register_service_request_names_the_supplied_the_missing_and_the_registered() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[services.web]\nrepo = \"https://h/o/web\"\npath = \"../web\"\n",
        )
        .unwrap();
        let mut ctx = Map::new();
        ctx.insert("alias".into(), serde_json::json!("api"));
        ctx.insert("path".into(), serde_json::json!("../api"));
        let value =
            build_extension_request("registerService", &ctx, tmp.path(), "link", "").unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "alias": "api",
                "path": "../api",
                "missing": ["repo", "description"],
                "registered": [{ "alias": "web", "repo": "https://h/o/web" }]
            })
        );
    }

    /// A config the registry's reader refuses halts the request rather than
    /// reading as an empty registry, as it halts every reader.
    #[test]
    fn build_register_service_request_halts_on_a_registry_it_cannot_read() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[services.web]\nrepo = \"https://h/o/web\"\n",
        )
        .unwrap();
        let err = build_extension_request("registerService", &Map::new(), tmp.path(), "link", "")
            .unwrap_err();
        assert!(matches!(err, PayloadError::ConfigUnreadable(_)), "{err:?}");
    }

    /// Past the read size the registry's entries move to the request's lists
    /// file, counted inline, and `missing` stays inline (`BE-PAYLOAD-001`).
    #[test]
    fn build_register_service_request_moves_the_registry_past_the_read_size() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 40\n\n[services.web]\nrepo = \"https://h/o/web\"\npath = \"../web\"\n",
        )
        .unwrap();
        let value = build_extension_request("registerService", &Map::new(), tmp.path(), "link", "")
            .unwrap();
        assert!(value.get("registered").is_none(), "{value}");
        assert_eq!(value["registered-count"], 1, "{value}");
        assert_eq!(value["missing"].as_array().unwrap().len(), 4, "{value}");
        let lists = request_lists(tmp.path(), &value);
        assert_eq!(
            lists["registered"],
            serde_json::json!([{ "alias": "web", "repo": "https://h/o/web" }])
        );
    }

    #[test]
    fn build_ask_clarify_question_request_emits_typed_shape() {
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/007-clarify");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(feature_dir.join("spec.md"), "# Spec body\n").unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("007-clarify".into()));
        // Session-style directory path (not the spec file).
        ctx.insert("path".into(), Value::String("specs/007-clarify".into()));
        // Merged read-spec result.
        ctx.insert(
            "open-questions".into(),
            serde_json::json!([{ "text": "Which auth mode?" }, { "text": "Second?" }]),
        );
        // A dump key that must NOT leak into the typed payload.
        ctx.insert("stdout".into(), Value::String("noise".into()));

        let value = build_ask_clarify_question_request(&ctx, tmp.path()).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, vec!["spec-path", "spec-content", "question"]);
        assert_eq!(value["spec-path"], "specs/007-clarify/spec.md");
        assert_eq!(value["spec-content"], "# Spec body\n");
        assert_eq!(value["question"]["text"], "Which auth mode?");
        assert!(
            value["question"].get("section").is_none(),
            "unattributed question omits `section`"
        );
    }

    #[test]
    fn ask_clarify_question_prefers_explicit_question_value() {
        let tmp = tempdir().unwrap();
        let mut ctx = Map::new();
        ctx.insert(
            "question".into(),
            serde_json::json!({ "text": "Cap at 60s?", "section": "Behavior" }),
        );
        ctx.insert(
            "open-questions".into(),
            serde_json::json!([{ "text": "ignored fallback" }]),
        );
        let value = build_ask_clarify_question_request(&ctx, tmp.path()).unwrap();
        assert_eq!(value["question"]["text"], "Cap at 60s?");
        assert_eq!(value["question"]["section"], "Behavior");
    }

    /// A seeded question naming its scenario names the file `read-spec`
    /// listed it under, beside the spec; a name that is no plain file name,
    /// or a scenario with no file, names none (spec 046, AC33).
    #[test]
    fn ask_clarify_question_names_the_scenario_file_a_scenario_question_lives_in() {
        let tmp = tempdir().unwrap();
        let ask = |question: Value| {
            let mut ctx = Map::new();
            ctx.insert("feature".into(), Value::String("001-x".into()));
            ctx.insert("question".into(), question);
            build_ask_clarify_question_request(&ctx, tmp.path()).unwrap()
        };
        let named = |file: &str| serde_json::json!({ "text": "What limit?", "scenario": "retry", "file": file });
        assert_eq!(
            ask(named("retry.md"))["question"]["scenario-path"],
            "specs/001-x/scenarios/retry.md"
        );
        assert_eq!(
            ask(named(".hid.md"))["question"]["scenario-path"],
            "specs/001-x/scenarios/.hid.md"
        );
        for file in ["", ".", "..", "a/b", "a\\b"] {
            assert!(
                ask(named(file))["question"].get("scenario-path").is_none(),
                "{file:?}"
            );
        }
        let unnamed = serde_json::json!({ "text": "What limit?", "scenario": "retry" });
        assert!(ask(unnamed)["question"].get("scenario-path").is_none());
        assert_eq!(scenario_file("spec.md", "retry.md"), None);
    }

    /// The scenario path is bound to the shape `read-spec` really emits: its
    /// own `scenario-open-questions` entry for a scenario written `Retry.MD`,
    /// which the shared listing accepts, names that file as written, never
    /// `Retry.md` rebuilt from the slug (spec 046, AC33; `QUAL-GROUND-001`).
    #[test]
    fn ask_clarify_question_names_the_file_read_spec_listed() {
        let tmp = tempdir().unwrap();
        let scenarios = tmp.path().join("specs/001-x/scenarios");
        fs::create_dir_all(&scenarios).unwrap();
        fs::write(
            tmp.path().join("specs/001-x/spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# X\n\n## Open Questions\n\n*None — all resolved.*\n",
        )
        .unwrap();
        fs::write(
            scenarios.join("Retry.MD"),
            "---\nsection: Behavior\n---\n\n# Retry\n\n## Open Questions\n\n- What limit?\n",
        )
        .unwrap();
        let read = crate::primitives::read_spec::run(
            &crate::schema::primitives::ReadSpecArgs {
                feature: "001-x".into(),
                include_body: false,
            },
            tmp.path(),
        )
        .unwrap();
        let entry = serde_json::to_value(&read.scenario_open_questions.unwrap()[0]).unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("001-x".into()));
        ctx.insert("question".into(), entry);
        let request = build_ask_clarify_question_request(&ctx, tmp.path()).unwrap();
        assert_eq!(
            request["question"]["scenario-path"],
            "specs/001-x/scenarios/Retry.MD"
        );
        assert_eq!(request["question"]["text"], "What limit?");
    }

    #[test]
    fn build_route_inbox_item_request_lists_available_specs() {
        let tmp = tempdir().unwrap();
        for (slug, status) in [("001-alpha", "done"), ("002-beta", "draft")] {
            let dir = tmp.path().join("specs").join(slug);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("spec.md"),
                format!("---\nstatus: {status}\ndependencies: []\n---\n\n# {slug}\n"),
            )
            .unwrap();
        }
        // Non-feature siblings are skipped.
        fs::create_dir_all(tmp.path().join("specs/templates")).unwrap();

        let mut ctx = Map::new();
        ctx.insert(
            "item-text".into(),
            Value::String("Bug: retry loop never backs off".into()),
        );
        ctx.insert("stdout".into(), Value::String("noise".into()));

        let value = build_route_inbox_item_request(&ctx, tmp.path()).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, vec!["item-text", "routes", "available-specs"]);
        assert_eq!(value["item-text"], "Bug: retry loop never backs off");
        assert_eq!(
            value["routes"],
            serde_json::json!(["rule", "spec", "scenario", "chore", "discard"])
        );
        assert_eq!(
            value["available-specs"],
            serde_json::json!([
                { "feature": "001-alpha", "status": "done" },
                { "feature": "002-beta", "status": "draft" }
            ])
        );
    }

    #[test]
    fn route_inbox_item_carries_specify_description_and_derived_candidates() {
        // The `/ductus:specify` entry point reaches the SAME routing point as
        // groom: `description` stands in for `item-text`, and
        // `derive-routing-candidates`' output rides along as evidence. A
        // second routing tree is what this avoids.
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("specs/022-deterministic-runtime");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# 022\n",
        )
        .unwrap();

        let mut ctx = Map::new();
        ctx.insert(
            "description".into(),
            Value::String("a new check-artifacts family".into()),
        );
        ctx.insert(
            "candidates".into(),
            serde_json::json!([{
                "route": "scenario",
                "source": "runtime-work",
                "target": "022-deterministic-runtime",
                "path": "specs/022-deterministic-runtime",
                "status": "in-progress",
                "reopens": false,
                "reason": "names the primitive `check-artifacts`"
            }]),
        );

        let value = build_route_inbox_item_request(&ctx, tmp.path()).unwrap();
        assert_eq!(value["item-text"], "a new check-artifacts family");
        assert_eq!(
            value["candidates"][0]["target"],
            "022-deterministic-runtime"
        );
        assert_eq!(value["candidates"][0]["reopens"], false);
        // The vocabulary is the same closed set groom routes against.
        assert_eq!(
            value["routes"],
            serde_json::json!(["rule", "spec", "scenario", "chore", "discard"])
        );
    }

    #[test]
    fn route_inbox_item_prefers_item_text_over_description() {
        // Groom seeds `item-text`; a stale `description` in context must not
        // displace the item actually under decision.
        let tmp = tempdir().unwrap();
        let mut ctx = Map::new();
        ctx.insert("item-text".into(), Value::String("the inbox item".into()));
        ctx.insert("description".into(), Value::String("something else".into()));
        let value = build_route_inbox_item_request(&ctx, tmp.path()).unwrap();
        assert_eq!(value["item-text"], "the inbox item");
        assert!(value.as_object().unwrap().get("candidates").is_none());
        assert!(value.as_object().unwrap().get("unclaimed-paths").is_none());
    }

    #[test]
    fn route_inbox_item_carries_the_paths_no_plan_claims() {
        // A path no spec's plan claims reaches the router as its own fact,
        // so the decision can route the code to a new spec or an external
        // item rather than to the nearest-named spec (022's scenario
        // `routing-ranks-by-claimed-path`).
        let tmp = tempdir().unwrap();
        let mut ctx = Map::new();
        ctx.insert(
            "description".into(),
            Value::String("a new route in `lib/routes/hooks.rs`".into()),
        );
        ctx.insert(
            "unclaimed-paths".into(),
            serde_json::json!(["lib/routes/hooks.rs"]),
        );
        let value = build_route_inbox_item_request(&ctx, tmp.path()).unwrap();
        assert_eq!(
            value["unclaimed-paths"],
            serde_json::json!(["lib/routes/hooks.rs"])
        );
    }

    #[test]
    fn build_verify_criteria_request_emits_typed_shape() {
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/004-implement");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(feature_dir.join("spec.md"), "# Spec body\n").unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("004-implement".into()));
        // Session-style directory path (not the spec file).
        ctx.insert("path".into(), Value::String("specs/004-implement".into()));
        // Merged read-spec result from the review's criteria step (step 7.1).
        ctx.insert(
            "acceptance-criteria".into(),
            serde_json::json!([
                { "checked": false, "text": "The walker completes." },
                { "checked": true, "text": "Boundary edits are rejected." }
            ]),
        );
        // A dump key that must NOT leak into the typed payload.
        ctx.insert("stdout".into(), Value::String("noise".into()));

        let value = build_verify_criteria_request(&ctx, tmp.path()).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, vec!["spec-path", "spec-content", "criteria"]);
        assert_eq!(value["spec-path"], "specs/004-implement/spec.md");
        assert_eq!(value["spec-content"], "# Spec body\n");
        // Indexes follow body order — the same 0-based addressing
        // mark-criterion consumes.
        assert_eq!(
            value["criteria"],
            serde_json::json!([
                { "index": 0, "text": "The walker completes.", "checked": false },
                { "index": 1, "text": "Boundary edits are rejected.", "checked": true }
            ])
        );
    }

    #[test]
    fn build_verify_criteria_request_is_typed_even_when_context_is_bare() {
        // Missing spec file and no criteria: the typed shape still leads
        // with empty fields rather than reverting to a dump.
        let tmp = tempdir().unwrap();
        let value = build_verify_criteria_request(&Map::new(), tmp.path()).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, vec!["spec-path", "spec-content", "criteria"]);
        assert_eq!(value["spec-path"], "");
        assert_eq!(value["spec-content"], "");
        assert_eq!(
            value["criteria"].as_array().unwrap().as_slice(),
            [] as [Value; 0]
        );
    }

    #[test]
    fn build_extension_request_routes_verify_criteria_to_typed_builder() {
        let tmp = tempdir().unwrap();
        let mut ctx = Map::new();
        ctx.insert(
            "acceptance-criteria".into(),
            serde_json::json!([{ "checked": false, "text": "c" }]),
        );
        ctx.insert("stdout".into(), Value::String("noise".into()));
        let value =
            build_extension_request("verifyCriteria", &ctx, tmp.path(), "implement", "").unwrap();
        let obj = value.as_object().unwrap();
        assert!(obj.contains_key("criteria"));
        // The raw context dump does not reach the host.
        assert!(!obj.contains_key("stdout"));
    }

    #[test]
    fn build_extension_request_errors_on_unknown_identifier() {
        // The raw-context-dump fallback is gone: an identifier without a
        // typed builder is a structured error (extension-request-hygiene).
        let tmp = tempdir().unwrap();
        let err = build_extension_request("mysteryPoint", &Map::new(), tmp.path(), "test", "")
            .unwrap_err();
        assert_eq!(err.code(), "unknown-extension");
        assert!(err.to_string().contains("mysteryPoint"));
    }

    #[test]
    fn an_unknown_extension_identifier_still_errors() {
        // The registry stays closed. A typo'd marker must not silently
        // produce an empty request the host then answers about nothing.
        let tmp = tempdir().unwrap();
        let ctx = Map::new();
        assert!(
            build_extension_request("classifyClaimz", &ctx, tmp.path(), "consolidate", "").is_err()
        );
    }

    #[test]
    fn a_command_name_outside_the_slug_grammar_reads_no_file() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("framework/commands")).unwrap();
        fs::write(tmp.path().join("framework/commands/smoke.md"), "# smoke\n").unwrap();
        // Resolves to an existing file if joined into a path unscreened.
        for name in ["../commands/smoke", "a/b", "..", "Smoke"] {
            let err = locate_command_file(name, tmp.path()).unwrap_err();
            assert_eq!(err.code(), "invalid-command-name", "{name}");
            assert!(err.to_string().contains(name), "{err}");
        }
        assert!(
            matches!(
                locate_command_file("smoke", tmp.path()).unwrap(),
                CommandFile::Found(_)
            ),
            "a slug still resolves"
        );
    }

    /// An installed copy that is a link leaving the project is left unread and
    /// named as an unexaminable cause, never followed (spec 022 task 40).
    #[cfg(unix)]
    #[test]
    fn a_command_file_linked_outside_the_project_is_not_read() {
        let tmp = tempdir().unwrap();
        let outside = tempdir().unwrap();
        fs::write(
            outside.path().join("smoke.md"),
            "# smoke\n\n## Scope Boundaries\n\n- Reference: §grounding\n",
        )
        .unwrap();
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(
            tmp.path().join(".ductus/session.toml"),
            "cli-config-dir = \".pi\"\n",
        )
        .unwrap();
        fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[host]\nproject = \"acme\"\n",
        )
        .unwrap();
        fs::create_dir_all(tmp.path().join(".pi/prompts")).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("smoke.md"),
            tmp.path().join(".pi/prompts/acme-smoke.md"),
        )
        .unwrap();
        match locate_command_file("smoke", tmp.path()).unwrap() {
            CommandFile::OutsideProject(rel) => assert_eq!(rel, ".pi/prompts/acme-smoke.md"),
            other => panic!("expected the link refused, got {other:?}"),
        }
        let scan = load_constitution_excerpts("smoke", tmp.path()).unwrap();
        assert!(scan.excerpts.is_empty(), "{scan:?}");
        assert_eq!(
            scan.unexaminable,
            vec!["command-file-outside-project: .pi/prompts/acme-smoke.md".to_owned()]
        );
    }

    // -- BE-PAYLOAD-001: a request past the read size names its files ----------

    /// A project config with `[artifacts] read-size-bytes = {value}`.
    fn set_read_size(repo: &Path, value: &str) {
        fs::create_dir_all(repo.join(".ductus")).unwrap();
        fs::write(
            repo.join(".ductus/config.toml"),
            format!("[artifacts]\nread-size-bytes = {value}\n"),
        )
        .unwrap();
    }

    /// About 4 KB: past a 1000-byte read size, far under the default.
    fn big_body(title: &str) -> String {
        format!("# {title}\n{}", "a line of spec text\n".repeat(200))
    }

    /// The branch-scoped spec `routeFold` reads, and the upstream it names.
    const FOLD_SPEC: &str = "specs/1234.1-staged/spec.md";
    const FOLD_TARGET: &str = "specs/050-alpha/spec.md";

    /// The four requests that carry a spec body, built for the same repo, as
    /// `(extension point, request)`. The spec the first three read is
    /// `specs/003-analyze/spec.md`; `routeFold` reads `FOLD_SPEC`.
    fn spec_body_requests(repo: &Path) -> Vec<(&'static str, Result<Value, PayloadError>)> {
        let mut spec = Map::new();
        spec.insert(
            "path".into(),
            Value::String("specs/003-analyze/spec.md".into()),
        );
        spec.insert(
            "acceptance-criteria".into(),
            serde_json::json!([{ "checked": false, "text": "It walks." }]),
        );
        spec.insert("question".into(), Value::String("Which?".into()));
        let mut fold = Map::new();
        fold.insert("feature".into(), Value::String("1234.1-staged".into()));
        let mut assess = assess_context();
        assess.insert(
            "path".into(),
            Value::String("specs/003-analyze/spec.md".into()),
        );
        vec![
            (
                "assessSpecQuality",
                build_extension_request("assessSpecQuality", &assess, repo, "analyze", ""),
            ),
            (
                "askClarifyQuestion",
                build_extension_request("askClarifyQuestion", &spec, repo, "clarify", ""),
            ),
            (
                "verifyCriteria",
                build_extension_request("verifyCriteria", &spec, repo, "implement", ""),
            ),
            (
                "routeFold",
                build_extension_request("routeFold", &fold, repo, "fold", ""),
            ),
        ]
    }

    /// Stage every spec `spec_body_requests` reads, each a `big_body` long.
    fn stage_spec_bodies(repo: &Path) {
        let specs = [
            ("specs/003-analyze/spec.md", big_body("analyze")),
            (
                FOLD_SPEC,
                format!(
                    "---\nstatus: draft\nfolds-into: 050-alpha\n---\n\n{}",
                    big_body("staged")
                ),
            ),
            (
                FOLD_TARGET,
                format!(
                    "---\nstatus: done\n---\n\n{}\n## Motivation\n",
                    big_body("alpha")
                ),
            ),
        ];
        for (rel, text) in specs {
            let file = repo.join(rel);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
    }

    #[test]
    fn a_spec_body_request_under_the_read_size_carries_its_bodies_inline() {
        let tmp = tempdir().unwrap();
        stage_spec_bodies(tmp.path());
        for (point, request) in spec_body_requests(tmp.path()) {
            let value = request.unwrap();
            assert!(value.get("content-form").is_none(), "{point}");
            let spec = fs::read_to_string(tmp.path().join(if point == "routeFold" {
                FOLD_SPEC
            } else {
                "specs/003-analyze/spec.md"
            }))
            .unwrap();
            assert_eq!(value["spec-content"], spec.as_str(), "{point}");
            assert!(value.get("spec-path").is_some() || point == "routeFold");
            if point == "routeFold" {
                assert!(value["target-content"].as_str().unwrap().contains("alpha"));
                assert!(value.get("target-path").is_none());
            }
        }
    }

    #[test]
    fn a_spec_body_request_past_the_read_size_names_the_files_instead() {
        let tmp = tempdir().unwrap();
        stage_spec_bodies(tmp.path());
        set_read_size(tmp.path(), "1000");
        for (point, request) in spec_body_requests(tmp.path()) {
            let value = request.unwrap();
            assert_eq!(value["content-form"], "path", "{point}");
            assert!(value.get("spec-content").is_none(), "{point}");
            let target = if point == "routeFold" {
                assert!(value.get("target-content").is_none());
                assert_eq!(value["target-path"], FOLD_TARGET);
                // What it still decides on stays inline.
                assert_eq!(value["target-status"], "done");
                assert_eq!(value["target-sections"][0], "Motivation");
                FOLD_SPEC
            } else {
                "specs/003-analyze/spec.md"
            };
            assert_eq!(value["spec-path"], target, "{point}");
            // The path is one the host can read, and holds the whole body.
            let read = fs::read_to_string(tmp.path().join(target)).unwrap();
            assert!(read.len() > 1000, "{point}");
            assert!(
                serde_json::to_vec(&value).unwrap().len() <= 1000,
                "{point}: the bounded request fits the read size"
            );
        }
    }

    #[test]
    fn a_request_exactly_at_the_read_size_stays_inline() {
        let tmp = tempdir().unwrap();
        stage_spec_bodies(tmp.path());
        let build = || {
            build_extension_request(
                "assessSpecQuality",
                &assess_context(),
                tmp.path(),
                "analyze",
                "",
            )
            .unwrap()
        };
        let size = serde_json::to_vec(&build()).unwrap().len();
        set_read_size(tmp.path(), &size.to_string());
        assert!(build().get("content-form").is_none(), "at the size fits");
        set_read_size(tmp.path(), &(size - 1).to_string());
        assert_eq!(build()["content-form"], "path", "one byte past does not");
    }

    #[test]
    fn a_spec_body_that_was_not_read_stays_inline_past_the_read_size() {
        // Nothing is staged: every body is unread. The request is past a
        // 1-byte read size all the same, and stays inline with the empty
        // string the builders have always sent, never a path to nothing.
        let tmp = tempdir().unwrap();
        set_read_size(tmp.path(), "1");
        for (point, request) in spec_body_requests(tmp.path()) {
            let value = request.unwrap();
            assert!(value.get("content-form").is_none(), "{point}");
            assert_eq!(value["spec-content"], "", "{point}");
            assert!(value.get("target-path").is_none(), "{point}");
        }
    }

    #[test]
    fn route_fold_bounds_only_the_body_it_read() {
        // The staged spec is read and big; its upstream is not on disk.
        let tmp = tempdir().unwrap();
        stage_spec_bodies(tmp.path());
        fs::remove_file(tmp.path().join(FOLD_TARGET)).unwrap();
        set_read_size(tmp.path(), "1000");
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("1234.1-staged".into()));
        let value = build_route_fold_request(&ctx, tmp.path()).unwrap();
        assert_eq!(value["content-form"], "path");
        assert_eq!(value["spec-path"], FOLD_SPEC);
        assert!(value.get("spec-content").is_none());
        assert_eq!(value["target-content"], "");
        assert!(value.get("target-path").is_none());
    }

    #[test]
    fn a_malformed_read_size_halts_every_spec_body_request() {
        // Staged or not: the setting is read whether or not a body was.
        for staged in [true, false] {
            let tmp = tempdir().unwrap();
            if staged {
                stage_spec_bodies(tmp.path());
            }
            set_read_size(tmp.path(), "\"big\"");
            for (point, request) in spec_body_requests(tmp.path()) {
                assert!(
                    matches!(request, Err(PayloadError::ConfigUnreadable(_))),
                    "{point} (staged: {staged}): {request:?}"
                );
            }
        }
    }

    /// A review fixture: the rule files of `review_rules_fixture`, and a
    /// `scope` of one big in-repo file, one traversing path and one missing.
    fn review_scope_fixture() -> (tempfile::TempDir, Map<String, Value>) {
        let (tmp, mut ctx) = review_rules_fixture();
        fs::create_dir_all(tmp.path().join("src")).unwrap();
        fs::write(tmp.path().join("src/big.rs"), big_body("big")).unwrap();
        ctx.insert(
            "scope".into(),
            serde_json::json!(["src/big.rs", "../outside.rs", "src/absent.rs"]),
        );
        (tmp, ctx)
    }

    #[test]
    fn perform_review_under_the_read_size_carries_scope_and_rule_contents_inline() {
        let (tmp, ctx) = review_scope_fixture();
        let value =
            build_perform_review_request(&ctx, tmp.path(), "Run the **quality** pass").unwrap();
        assert!(value.get("content-form").is_none());
        let scope = value["scope-files"].as_array().unwrap();
        assert_eq!(scope.len(), 1);
        assert_eq!(scope[0]["content"], big_body("big").as_str());
        let rules = value["rule-files"].as_array().unwrap();
        assert_eq!(rules.len(), 3, "quality-cross, api-backend, project-notes");
        for rule in rules {
            assert_eq!(rule["content"], "# Rules\n");
            assert!(rule.get("path").is_none(), "{rule}");
        }
    }

    #[test]
    fn perform_review_past_the_read_size_names_the_files_instead() {
        let (tmp, ctx) = review_scope_fixture();
        set_read_size(tmp.path(), "1000");
        let value =
            build_perform_review_request(&ctx, tmp.path(), "Run the **quality** pass").unwrap();
        assert_eq!(value["content-form"], "path");
        // The same in-scope files, each without its content: a skipped path
        // stays skipped in this form too.
        let scope = value["scope-files"].as_array().unwrap();
        assert_eq!(scope.len(), 1);
        assert_eq!(scope[0]["path"], "src/big.rs");
        assert!(scope[0].get("content").is_none());
        let rules = value["rule-files"].as_array().unwrap();
        assert_eq!(rules.len(), 3, "quality-cross, api-backend, project-notes");
        for rule in rules {
            let name = rule["name"].as_str().unwrap();
            assert_eq!(rule["path"], format!("framework/rules/{name}").as_str());
            assert!(rule.get("content").is_none(), "{rule}");
        }
        // What names the loaded files and passes stays inline.
        assert_eq!(value["loaded-rule-files"].as_array().unwrap().len(), 6);
        assert_eq!(value["pass"], "quality");
        let read = fs::read_to_string(tmp.path().join("src/big.rs")).unwrap();
        assert_eq!(read, big_body("big"));
    }

    #[test]
    fn perform_review_with_no_file_to_read_stays_inline_past_the_read_size() {
        let tmp = tempdir().unwrap();
        set_read_size(tmp.path(), "1");
        let value =
            build_perform_review_request(&Map::new(), tmp.path(), "Run the **quality** pass")
                .unwrap();
        assert!(value.get("content-form").is_none());
        assert_eq!(value["scope-files"], serde_json::json!([]));
    }

    #[test]
    fn a_malformed_read_size_halts_a_perform_review_request() {
        let (tmp, ctx) = review_scope_fixture();
        set_read_size(tmp.path(), "\"big\"");
        let err =
            build_perform_review_request(&ctx, tmp.path(), "Run the **quality** pass").unwrap_err();
        assert!(matches!(err, PayloadError::ConfigUnreadable(_)), "{err}");
        // With no file to read, too.
        let err = build_perform_review_request(&Map::new(), tmp.path(), "").unwrap_err();
        assert!(matches!(err, PayloadError::ConfigUnreadable(_)), "{err}");
    }

    // -- BE-PAYLOAD-001: what is still past the bound moves to a file ----------

    /// The object a request's `request-lists-file` names, read from the repo.
    fn request_lists(repo: &Path, request: &Value) -> Map<String, Value> {
        let file = request["request-lists-file"].as_str().unwrap();
        assert!(file.starts_with(".ductus/results/exec-request/"), "{file}");
        let text = fs::read_to_string(repo.join(file)).unwrap();
        serde_json::from_str::<Value>(&text)
            .unwrap()
            .as_object()
            .unwrap()
            .clone()
    }

    /// A plan naming `files`, each a `big_body` long, for feature `123-foo`.
    fn plan_with_files(repo: &Path, files: &[&str]) -> Map<String, Value> {
        let feature_dir = repo.join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        let mut plan = String::from("## Affected Files\n\n| File | Action |\n| --- | --- |\n");
        for file in files {
            plan.push_str("| `");
            plan.push_str(file);
            plan.push_str("` | Edit |\n");
            fs::create_dir_all(repo.join(file).parent().unwrap()).unwrap();
            fs::write(repo.join(file), big_body(file)).unwrap();
        }
        fs::write(feature_dir.join("plan.md"), plan).unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        ctx.insert("write-boundary".into(), serde_json::json!(["src/**"]));
        ctx
    }

    #[test]
    fn write_code_under_the_read_size_carries_its_files_inline() {
        let tmp = tempdir().unwrap();
        let ctx = plan_with_files(tmp.path(), &["src/a.rs", "src/b.rs"]);
        let value = build_write_code_request(&ctx, tmp.path(), "implement").unwrap();
        assert!(value.get("content-form").is_none());
        assert!(value.get("request-lists-file").is_none());
        let files = value["plan-relevant-files"].as_array().unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0]["content"], big_body("src/a.rs").as_str());
    }

    #[test]
    fn write_code_past_the_read_size_names_its_files_instead() {
        let tmp = tempdir().unwrap();
        let ctx = plan_with_files(tmp.path(), &["src/a.rs", "src/b.rs"]);
        set_read_size(tmp.path(), "3000");
        let value = build_write_code_request(&ctx, tmp.path(), "implement").unwrap();
        assert_eq!(value["content-form"], "path");
        assert!(value.get("request-lists-file").is_none(), "{value}");
        let files = value["plan-relevant-files"].as_array().unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[1]["path"], "src/b.rs");
        assert!(files[1].get("content").is_none());
    }

    #[test]
    fn write_code_with_no_file_to_read_stays_inline_past_the_read_size() {
        let tmp = tempdir().unwrap();
        set_read_size(tmp.path(), "1");
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        let value = build_write_code_request(&ctx, tmp.path(), "implement").unwrap();
        assert!(value.get("content-form").is_none());
    }

    #[test]
    fn write_code_refuses_a_secret_before_it_bounds_anything() {
        let tmp = tempdir().unwrap();
        let ctx = plan_with_files(tmp.path(), &["src/a.rs", ".env.production"]);
        set_read_size(tmp.path(), "1");
        let err = build_write_code_request(&ctx, tmp.path(), "implement").unwrap_err();
        assert!(
            matches!(err, PayloadError::SecretExfiltration { .. }),
            "{err}"
        );
    }

    #[test]
    fn write_code_past_the_bound_with_paths_moves_its_lists_and_its_tail() {
        let tmp = tempdir().unwrap();
        let mut ctx = plan_with_files(tmp.path(), &["src/a.rs", "src/b.rs"]);
        ctx.insert(
            "notices".into(),
            Value::Array(vec![Value::String("a notice".into()); 3]),
        );
        write_command_file(tmp.path(), "implement", "§alpha");
        write_constitution(tmp.path(), "<!-- §alpha -->\n\nBody of alpha.\n");
        set_read_size(tmp.path(), "200");
        let value = build_write_code_request(&ctx, tmp.path(), "implement").unwrap();
        assert_eq!(value["content-form"], "path");
        assert!(value.get("plan-relevant-files").is_none(), "{value}");
        assert_eq!(value["plan-relevant-files-count"], 2);
        assert_eq!(value["constitution-excerpts-count"], 1);
        assert_eq!(value["write-boundary-count"], 1);
        // The fixture is in no work tree, so the request names the skipped
        // `.gitignore` layer, and that list moves too (022 task 82).
        assert!(value.get("gitignore-unchecked").is_none(), "{value}");
        assert_eq!(value["gitignore-unchecked-count"], 1);
        assert!(value.get("notices").is_none(), "the tail moved whole");
        assert_eq!(value["legacy-context-count"], 2, "feature and notices");
        let moved = request_lists(tmp.path(), &value);
        assert_eq!(moved["plan-relevant-files"][0]["path"], "src/a.rs");
        assert!(
            moved["constitution-excerpts"][0]
                .as_str()
                .unwrap()
                .contains("Body of alpha.")
        );
        assert_eq!(moved["write-boundary"][0], "src/**");
        assert_eq!(moved["gitignore-unchecked"][0], "no-work-tree");
        assert_eq!(
            moved["legacy-context"]["notices"].as_array().unwrap().len(),
            3
        );
        // What does not grow with entries stays where a host expects it.
        assert!(value.get("task").is_some());
    }

    /// A `spec-body` fixture with `count` criteria on a small spec.
    fn many_criteria(count: usize) -> Map<String, Value> {
        let mut ctx = Map::new();
        ctx.insert(
            "path".into(),
            Value::String("specs/003-analyze/spec.md".into()),
        );
        let criteria: Vec<Value> = (0..count)
            .map(|i| serde_json::json!({ "checked": false, "text": format!("Criterion {i} holds.") }))
            .collect();
        ctx.insert("acceptance-criteria".into(), Value::Array(criteria));
        ctx
    }

    #[test]
    fn verify_criteria_past_the_bound_moves_its_criteria_to_a_file() {
        let tmp = tempdir().unwrap();
        stage_spec_bodies(tmp.path());
        let ctx = many_criteria(80);
        let inline =
            build_extension_request("verifyCriteria", &ctx, tmp.path(), "implement", "").unwrap();
        assert_eq!(inline["criteria"].as_array().unwrap().len(), 80);
        assert!(inline.get("request-lists-file").is_none());
        set_read_size(tmp.path(), "1000");
        let value =
            build_extension_request("verifyCriteria", &ctx, tmp.path(), "implement", "").unwrap();
        assert!(value.get("criteria").is_none());
        assert_eq!(value["criteria-count"], 80);
        assert_eq!(value["content-form"], "path");
        let moved = request_lists(tmp.path(), &value);
        assert_eq!(moved["criteria"].as_array().unwrap().len(), 80);
        assert_eq!(moved["criteria"][79]["index"], 79);
    }

    #[test]
    fn route_fold_past_the_bound_moves_its_scenarios_and_target_sections() {
        let tmp = tempdir().unwrap();
        stage_spec_bodies(tmp.path());
        let scenarios = tmp.path().join("specs/1234.1-staged/scenarios");
        fs::create_dir_all(&scenarios).unwrap();
        for i in 0..40 {
            fs::write(
                scenarios.join(format!("scenario-number-{i}.md")),
                "---\nsection: Behavior\n---\n\n# s\n",
            )
            .unwrap();
        }
        let mut target = fs::read_to_string(tmp.path().join(FOLD_TARGET)).unwrap();
        for i in 0..40 {
            target.push_str("\n## Heading number ");
            target.push_str(&i.to_string());
            target.push('\n');
        }
        fs::write(tmp.path().join(FOLD_TARGET), target).unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("1234.1-staged".into()));
        set_read_size(tmp.path(), "1500");
        let value = build_route_fold_request(&ctx, tmp.path()).unwrap();
        assert!(value.get("scenarios").is_none() && value.get("target-sections").is_none());
        assert_eq!(value["scenarios-count"], 40);
        assert_eq!(value["target-sections-count"], 41);
        // The vocabulary a host decides with stays inline.
        assert_eq!(value["routes"][0], "body-edit");
        let moved = request_lists(tmp.path(), &value);
        assert_eq!(moved["scenarios"].as_array().unwrap().len(), 40);
        assert_eq!(moved["target-sections"].as_array().unwrap().len(), 41);
    }

    #[test]
    fn assess_spec_quality_past_the_bound_moves_its_loaded_rule_files() {
        let tmp = tempdir().unwrap();
        stage_spec_bodies(tmp.path());
        let mut ctx = assess_context();
        let names: Vec<Value> = (0..100)
            .map(|i| Value::String(format!("rules-file-{i}.md")))
            .collect();
        ctx.insert(LOADED_RULE_FILES_KEY.into(), Value::Array(names));
        let disabled: Vec<Value> = (0..30)
            .map(|i| Value::String(format!("TS-RULE-{i:03}")))
            .collect();
        ctx.insert(DISABLED_RULES_KEY.into(), Value::Array(disabled));
        set_read_size(tmp.path(), "1000");
        let value = build_assess_spec_quality_request(&ctx, tmp.path()).unwrap();
        assert!(value.get("loaded-rule-files").is_none());
        assert_eq!(value["loaded-rule-files-count"], 100);
        assert!(value.get("disabled-rules").is_none(), "{value}");
        assert_eq!(value["disabled-rules-count"], 30);
        let moved = request_lists(tmp.path(), &value);
        assert_eq!(moved["loaded-rule-files"][99], "rules-file-99.md");
        assert_eq!(moved["disabled-rules"][29], "TS-RULE-029");
    }

    #[test]
    fn perform_review_past_the_bound_moves_its_lists_and_its_legacy_tail() {
        let (tmp, mut ctx) = review_scope_fixture();
        ctx.insert(
            "notices".into(),
            Value::Array(vec![Value::String("a long notice text".into()); 60]),
        );
        ctx.insert(
            PASSES_RUN_KEY.into(),
            serde_json::json!(["security", "quality"]),
        );
        ctx.insert(
            DISABLED_RULES_KEY.into(),
            serde_json::json!(["TS-RULE-001", "TS-RULE-002"]),
        );
        set_read_size(tmp.path(), "1000");
        let value =
            build_perform_review_request(&ctx, tmp.path(), "Run the **quality** pass").unwrap();
        assert_eq!(value["content-form"], "path");
        assert!(value.get("disabled-rules").is_none(), "{value}");
        assert_eq!(value["disabled-rules-count"], 2);
        assert!(value.get("notices").is_none() && value.get("selected").is_none());
        assert!(value["legacy-context-count"].as_u64().unwrap() >= 2);
        assert_eq!(value["scope-files-count"], 1);
        assert_eq!(value["passes-run-count"], 2);
        assert_eq!(value["rule-files-count"], 3);
        assert_eq!(value["loaded-rule-files-count"], 6);
        // The pass a host runs stays inline.
        assert_eq!(value["pass"], "quality");
        let moved = request_lists(tmp.path(), &value);
        assert_eq!(moved["scope-files"][0]["path"], "src/big.rs");
        assert_eq!(moved["disabled-rules"][1], "TS-RULE-002");
        assert_eq!(
            moved["legacy-context"]["notices"].as_array().unwrap().len(),
            60
        );
        assert_eq!(moved["legacy-context"]["rules-dir"], "framework/rules");
    }

    #[test]
    fn a_request_with_no_list_to_move_stays_as_it_is_past_the_bound() {
        // Nothing staged and no lists: past a 1-byte size there is nothing
        // to move, so no file is named and none is written.
        let tmp = tempdir().unwrap();
        set_read_size(tmp.path(), "1");
        for (point, request) in spec_body_requests(tmp.path()) {
            let value = request.unwrap();
            let moved = value.get("request-lists-file").is_some();
            // assess carries two loaded rule files and verify one criterion,
            // which do move; the other two carry no list.
            let has_list = point == "assessSpecQuality" || point == "verifyCriteria";
            assert_eq!(moved, has_list, "{point}");
        }
        assert!(
            !tmp.path()
                .join(".ductus/results/exec-request/routeFold")
                .exists()
        );
    }

    #[test]
    fn a_lists_file_that_cannot_be_written_halts_the_request() {
        let tmp = tempdir().unwrap();
        stage_spec_bodies(tmp.path());
        set_read_size(tmp.path(), "1000");
        // `.ductus/results` is a file, so no directory can be made under it.
        fs::write(tmp.path().join(".ductus/results"), "x").unwrap();
        let ctx = many_criteria(80);
        let err = build_extension_request("verifyCriteria", &ctx, tmp.path(), "implement", "")
            .unwrap_err();
        assert!(
            matches!(err, PayloadError::RequestListsUnwritable { .. }),
            "{err}"
        );
        assert_eq!(err.code(), "request-lists-unwritable");
    }

    // -- 022 task 41: every request is bounded whole; every read is contained --

    const FILL_PROSE: &str = "Fill the Technical Decisions section of the plan.";

    /// The plan template and a plan whose `Technical Decisions` section is
    /// `big_body` long, for `/plan`'s `writeSpecBody` over feature `123-foo`.
    fn stage_plan_fill(repo: &Path) -> Map<String, Value> {
        let template = repo.join("specs/templates/plan.md");
        fs::create_dir_all(template.parent().unwrap()).unwrap();
        fs::write(&template, big_body("template")).unwrap();
        let feature_dir = repo.join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        fs::write(
            feature_dir.join("plan.md"),
            format!(
                "## Technical Decisions\n\n{}\n## Trade-offs\n",
                "a line of spec text\n".repeat(200)
            ),
        )
        .unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        ctx
    }

    fn write_spec_body(repo: &Path, ctx: &Map<String, Value>) -> Result<Value, PayloadError> {
        build_extension_request("writeSpecBody", ctx, repo, "plan", FILL_PROSE)
    }

    #[test]
    fn write_spec_body_under_the_read_size_carries_its_bodies_inline() {
        let tmp = tempdir().unwrap();
        let ctx = stage_plan_fill(tmp.path());
        let value = write_spec_body(tmp.path(), &ctx).unwrap();
        assert!(value.get("content-form").is_none(), "{value}");
        assert!(value.get("existing-path").is_none(), "{value}");
        assert_eq!(value["template-content"], big_body("template").as_str());
        assert!(
            value["existing-content"]
                .as_str()
                .unwrap()
                .contains("a line of spec text")
        );
    }

    #[test]
    fn write_spec_body_past_the_read_size_names_its_files_instead() {
        let tmp = tempdir().unwrap();
        let ctx = stage_plan_fill(tmp.path());
        set_read_size(tmp.path(), "1000");
        let value = write_spec_body(tmp.path(), &ctx).unwrap();
        assert_eq!(value["content-form"], "path");
        assert!(value.get("template-content").is_none(), "{value}");
        assert!(value.get("existing-content").is_none(), "{value}");
        assert_eq!(value["template-path"], "specs/templates/plan.md");
        assert_eq!(value["existing-path"], "specs/123-foo/plan.md");
        assert_eq!(value["section"], "Technical Decisions");
        assert!(
            serde_json::to_vec(&value).unwrap().len() <= 1000,
            "the bounded request fits the read size"
        );
        // The named files hold what the inline form carried.
        let plan = fs::read_to_string(tmp.path().join("specs/123-foo/plan.md")).unwrap();
        assert!(plan.contains("a line of spec text"));
    }

    #[test]
    fn write_spec_body_bounds_only_the_body_it_read() {
        // A template that is not on disk is `""` with no path, and stays so.
        let tmp = tempdir().unwrap();
        let ctx = stage_plan_fill(tmp.path());
        fs::remove_file(tmp.path().join("specs/templates/plan.md")).unwrap();
        set_read_size(tmp.path(), "1000");
        let value = write_spec_body(tmp.path(), &ctx).unwrap();
        assert_eq!(value["content-form"], "path");
        assert_eq!(value["template-path"], "");
        assert_eq!(value["template-content"], "");
        assert_eq!(value["existing-path"], "specs/123-foo/plan.md");
        assert!(value.get("existing-content").is_none(), "{value}");

        // A section that holds nothing sends no `existing-path`.
        let tmp = tempdir().unwrap();
        let ctx = stage_plan_fill(tmp.path());
        fs::write(
            tmp.path().join("specs/123-foo/plan.md"),
            "## Technical Decisions\n\n## Trade-offs\n",
        )
        .unwrap();
        set_read_size(tmp.path(), "1000");
        let value = write_spec_body(tmp.path(), &ctx).unwrap();
        assert_eq!(value["content-form"], "path");
        assert_eq!(value["template-path"], "specs/templates/plan.md");
        assert!(value.get("template-content").is_none(), "{value}");
        assert!(value.get("existing-content").is_none(), "{value}");
        assert!(value.get("existing-path").is_none(), "{value}");
    }

    #[test]
    fn write_spec_body_with_no_body_read_stays_inline_past_the_read_size() {
        let tmp = tempdir().unwrap();
        set_read_size(tmp.path(), "1");
        let ctx = Map::new();
        let value = write_spec_body(tmp.path(), &ctx).unwrap();
        assert!(value.get("content-form").is_none(), "{value}");
        assert_eq!(value["template-content"], "");
    }

    #[test]
    fn write_spec_body_past_the_bound_moves_its_legacy_tail() {
        let tmp = tempdir().unwrap();
        let mut ctx = stage_plan_fill(tmp.path());
        ctx.insert(
            "notices".into(),
            Value::Array(vec![Value::String("a notice of some length".into()); 40]),
        );
        set_read_size(tmp.path(), "600");
        let value = write_spec_body(tmp.path(), &ctx).unwrap();
        assert_eq!(value["content-form"], "path");
        assert!(value.get("notices").is_none(), "the tail moved whole");
        assert_eq!(value["legacy-context-count"], 2, "feature and notices");
        let moved = request_lists(tmp.path(), &value);
        assert_eq!(
            moved["legacy-context"]["notices"].as_array().unwrap().len(),
            40
        );
        // What the host decides with stays inline.
        assert_eq!(value["section"], "Technical Decisions");
        assert_eq!(value["existing-path"], "specs/123-foo/plan.md");
    }

    #[test]
    fn a_malformed_read_size_halts_a_write_spec_body_request() {
        for staged in [true, false] {
            let tmp = tempdir().unwrap();
            let ctx = if staged {
                stage_plan_fill(tmp.path())
            } else {
                Map::new()
            };
            set_read_size(tmp.path(), "\"big\"");
            let err = write_spec_body(tmp.path(), &ctx).unwrap_err();
            assert!(
                matches!(err, PayloadError::ConfigUnreadable(_)),
                "staged: {staged}: {err}"
            );
        }
    }

    /// `count` specs under `specs/`, each a draft with a spec file.
    fn stage_available_specs(repo: &Path, count: usize) {
        for n in 0..count {
            let dir = repo.join(format!("specs/{n:03}-a-feature-directory"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("spec.md"), "---\nstatus: draft\n---\n\n# x\n").unwrap();
        }
    }

    fn route_inbox_context() -> Map<String, Value> {
        let mut ctx = Map::new();
        ctx.insert("item-text".into(), Value::String("an item".into()));
        ctx.insert(
            "candidates".into(),
            serde_json::json!([{
                "route": "scenario",
                "source": "runtime-work",
                "target": "022-deterministic-runtime",
                "path": "specs/022-deterministic-runtime",
                "status": "in-progress",
                "reopens": false,
                "reason": "names the primitive `check-artifacts`"
            }]),
        );
        ctx
    }

    #[test]
    fn route_inbox_item_under_the_read_size_carries_its_lists_inline() {
        let tmp = tempdir().unwrap();
        stage_available_specs(tmp.path(), 40);
        let value = build_route_inbox_item_request(&route_inbox_context(), tmp.path()).unwrap();
        assert!(value.get("request-lists-file").is_none(), "{value}");
        assert_eq!(value["available-specs"].as_array().unwrap().len(), 40);
        assert_eq!(value["candidates"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn route_inbox_item_past_the_bound_moves_its_unclaimed_paths() {
        let tmp = tempdir().unwrap();
        stage_available_specs(tmp.path(), 40);
        set_read_size(tmp.path(), "600");
        let mut ctx = route_inbox_context();
        let unclaimed: Vec<String> = (0..30)
            .map(|n| format!("src/unclaimed/file-{n}.rs"))
            .collect();
        ctx.insert("unclaimed-paths".into(), serde_json::json!(unclaimed));
        let value = build_route_inbox_item_request(&ctx, tmp.path()).unwrap();
        assert!(value.get("unclaimed-paths").is_none(), "{value}");
        assert_eq!(value["unclaimed-paths-count"], 30);
        let moved = request_lists(tmp.path(), &value);
        assert_eq!(moved["unclaimed-paths"].as_array().unwrap().len(), 30);
    }

    /// Past the read size the `unread-specs` move to the lists file with
    /// their count inline, as the request's other lists do (`BE-PAYLOAD-001`;
    /// 022 task 79). Compiled where the filesystem accepts a name that is not
    /// UTF-8, since APFS refuses one.
    #[cfg(target_os = "linux")]
    #[test]
    fn route_inbox_item_past_the_bound_moves_its_unread_specs() {
        let tmp = tempdir().unwrap();
        stage_available_specs(tmp.path(), 40);
        crate::primitives::git_fixture::undecodable_feature(tmp.path());
        set_read_size(tmp.path(), "600");
        let value = build_route_inbox_item_request(&route_inbox_context(), tmp.path()).unwrap();
        assert!(value.get("unread-specs").is_none(), "{value}");
        assert_eq!(value["unread-specs-count"], 1);
        let moved = request_lists(tmp.path(), &value);
        assert_eq!(
            moved["unread-specs"],
            serde_json::json!([crate::primitives::git_fixture::UNDECODABLE_FEATURE])
        );
    }

    #[test]
    fn route_inbox_item_past_the_bound_moves_its_lists() {
        let tmp = tempdir().unwrap();
        stage_available_specs(tmp.path(), 40);
        set_read_size(tmp.path(), "600");
        let value = build_route_inbox_item_request(&route_inbox_context(), tmp.path()).unwrap();
        assert!(value.get("available-specs").is_none(), "{value}");
        assert!(value.get("candidates").is_none(), "{value}");
        assert_eq!(value["available-specs-count"], 40);
        assert_eq!(value["candidates-count"], 1);
        // What the router decides with stays inline.
        assert_eq!(value["item-text"], "an item");
        assert_eq!(value["routes"].as_array().unwrap().len(), 5);
        let moved = request_lists(tmp.path(), &value);
        assert_eq!(moved["available-specs"].as_array().unwrap().len(), 40);
        assert_eq!(
            moved["candidates"][0]["target"],
            "022-deterministic-runtime"
        );
        assert!(
            serde_json::to_vec(&value).unwrap().len() <= 600,
            "the bounded request fits the read size"
        );
    }

    #[test]
    fn a_malformed_read_size_halts_a_route_inbox_item_request() {
        let tmp = tempdir().unwrap();
        set_read_size(tmp.path(), "\"big\"");
        let err = build_route_inbox_item_request(&Map::new(), tmp.path()).unwrap_err();
        assert!(matches!(err, PayloadError::ConfigUnreadable(_)), "{err}");
    }

    #[test]
    fn a_malformed_read_size_halts_a_write_code_request() {
        // No plan file: the first read is skipped by short-circuit, so
        // `bound_lists`' own read of the setting is the only one.
        let tmp = tempdir().unwrap();
        set_read_size(tmp.path(), "\"big\"");
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        let err = build_write_code_request(&ctx, tmp.path(), "implement").unwrap_err();
        assert!(matches!(err, PayloadError::ConfigUnreadable(_)), "{err}");
    }

    /// `writeCode`'s task says when it is not the task `tasks.md` holds, so a
    /// task that was not examined never reads as one with no subtasks.
    #[test]
    fn write_code_names_why_its_task_was_not_read() {
        let tmp = tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/123-foo");
        fs::create_dir_all(&feature_dir).unwrap();
        let build = |ctx: &Map<String, Value>| {
            build_write_code_request(ctx, tmp.path(), "implement").unwrap()
        };
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        ctx.insert("task-number".into(), Value::String("2".into()));

        // No tasks.md.
        let value = build(&ctx);
        assert_eq!(value["task-unexaminable"], "tasks-unreadable: 123-foo");
        assert_eq!(value["task"]["number"], "2");
        assert_eq!(value["task"]["heading"], "");

        // A tasks.md with no task 2.
        fs::write(feature_dir.join("tasks.md"), "## 1. One\n\n- [ ] a\n").unwrap();
        let value = build(&ctx);
        assert_eq!(value["task-unexaminable"], "task-not-found: 2 in 123-foo");

        // One with no task at all, asked for the first incomplete.
        fs::write(feature_dir.join("tasks.md"), "# Tasks\n").unwrap();
        ctx.remove("task-number");
        let value = build(&ctx);
        assert_eq!(
            value["task-unexaminable"],
            "task-not-found: 123-foo holds no task"
        );

        // Every task complete and no number seeded: no task is named, never
        // the first one.
        fs::write(feature_dir.join("tasks.md"), "## 1. One\n\n- [x] a\n").unwrap();
        let value = build(&ctx);
        assert_eq!(
            value["task-unexaminable"],
            "task-not-found: 123-foo holds no incomplete task"
        );
        assert_eq!(value["task"]["heading"], "");
        assert_eq!(value["task"]["subtasks"].as_array().unwrap().len(), 0);

        // The first incomplete task is found when no number is seeded.
        fs::write(
            feature_dir.join("tasks.md"),
            "## 1. One\n\n- [x] a\n\n## 2. Two\n\n- [ ] b\n",
        )
        .unwrap();
        let value = build(&ctx);
        assert!(value.get("task-unexaminable").is_none(), "{value}");
        assert_eq!(value["task"]["number"], "2");

        // The task is found: the field is not on the wire.
        fs::write(feature_dir.join("tasks.md"), "## 1. One\n\n- [ ] a\n").unwrap();
        ctx.insert("task-number".into(), Value::String("1".into()));
        let value = build(&ctx);
        assert!(value.get("task-unexaminable").is_none(), "{value}");
        assert_eq!(value["task"]["heading"], "One");

        // A walk that names no feature has nothing to read.
        let value = build(&Map::new());
        assert!(
            value["task-unexaminable"]
                .as_str()
                .unwrap()
                .starts_with("no-feature:"),
            "{value}"
        );
    }

    /// The constitution at its fixed name is a project file, and a link at it
    /// that leaves the project is left unread and named (spec 022 task 41).
    #[cfg(unix)]
    #[test]
    fn a_constitution_linked_outside_the_project_is_not_read() {
        let tmp = tempdir().unwrap();
        let outside = tempdir().unwrap();
        fs::write(
            outside.path().join("constitution.md"),
            "<!-- §alpha -->\n\nBody of alpha from outside.\n",
        )
        .unwrap();
        write_command_file(tmp.path(), "implement", "§alpha");
        fs::create_dir_all(tmp.path().join("framework")).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("constitution.md"),
            tmp.path().join("framework/constitution.md"),
        )
        .unwrap();
        let scan = load_constitution_excerpts("implement", tmp.path()).unwrap();
        assert!(scan.excerpts.is_empty(), "{scan:?}");
        assert_eq!(
            scan.unexaminable,
            vec!["constitution-outside-project: framework/constitution.md".to_owned()]
        );
    }

    /// A link at the constitution that stays inside the project is followed,
    /// as everywhere else.
    #[cfg(unix)]
    #[test]
    fn a_constitution_linked_inside_the_project_is_read() {
        let tmp = tempdir().unwrap();
        write_command_file(tmp.path(), "implement", "§alpha");
        fs::create_dir_all(tmp.path().join("framework")).unwrap();
        fs::write(
            tmp.path().join("real.md"),
            "<!-- §alpha -->\n\nBody of alpha.\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(
            tmp.path().join("real.md"),
            tmp.path().join("framework/constitution.md"),
        )
        .unwrap();
        let scan = load_constitution_excerpts("implement", tmp.path()).unwrap();
        assert!(scan.unexaminable.is_empty(), "{scan:?}");
        assert_eq!(scan.excerpts.len(), 1);
    }

    /// The plan is read from a feature directory that stays in the project:
    /// a feature that is a link out, a `plan.md` that is one, and a feature
    /// that climbs out are each refused, naming the path, and read nothing.
    #[cfg(unix)]
    #[test]
    fn a_plan_outside_the_project_is_not_read() {
        let plan =
            "## Affected Files\n\n| File | Action |\n| --- | --- |\n| `existing.txt` | Edit |\n";
        let outside = tempdir().unwrap();
        fs::write(outside.path().join("plan.md"), plan).unwrap();

        // The feature directory is a link out.
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs")).unwrap();
        fs::write(tmp.path().join("existing.txt"), "x").unwrap();
        std::os::unix::fs::symlink(outside.path(), tmp.path().join("specs/123-foo")).unwrap();
        let err = load_plan_relevant_files("123-foo", tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PayloadError::PathOutsideProject { path } if path == "specs/123-foo/plan.md"),
            "{err}"
        );
        assert_eq!(err.code(), "path-outside-project");

        // The plan itself is a link out.
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs/123-foo")).unwrap();
        fs::write(tmp.path().join("existing.txt"), "x").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("plan.md"),
            tmp.path().join("specs/123-foo/plan.md"),
        )
        .unwrap();
        let err = load_plan_relevant_files("123-foo", tmp.path()).unwrap_err();
        assert!(
            matches!(err, PayloadError::PathOutsideProject { .. }),
            "{err}"
        );

        // The feature climbs out of the spec root.
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs")).unwrap();
        let err = load_plan_relevant_files("../../x", tmp.path()).unwrap_err();
        assert!(
            matches!(err, PayloadError::PathOutsideProject { .. }),
            "{err}"
        );

        // A link that stays inside is followed.
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs/real")).unwrap();
        fs::write(tmp.path().join("specs/real/plan.md"), plan).unwrap();
        fs::write(tmp.path().join("existing.txt"), "x").unwrap();
        std::os::unix::fs::symlink("real", tmp.path().join("specs/123-foo")).unwrap();
        let files = load_plan_relevant_files("123-foo", tmp.path())
            .unwrap()
            .files;
        assert_eq!(files.len(), 1);
    }

    /// A config that exists and does not parse halts the rule load, as it
    /// halts every reader: the feature is not read as one with no record, and
    /// a walk naming no feature still reads the config for the disabled
    /// entries (`CFG-ENV-008`; spec 025, AC10).
    #[test]
    fn load_rules_halts_on_a_config_that_does_not_parse() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        fs::write(tmp.path().join(".ductus/config.toml"), "[paths\n").unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        let err = load_rules(&ctx, tmp.path()).map(|_| ()).unwrap_err();
        assert!(matches!(err, PayloadError::ConfigUnreadable(_)), "{err}");
        let err = load_rules(&Map::new(), tmp.path()).map(|_| ()).unwrap_err();
        assert!(matches!(err, PayloadError::ConfigUnreadable(_)), "{err}");
    }

    /// A feature that leaves the project is refused, not read as a walk that
    /// names no feature.
    #[cfg(unix)]
    #[test]
    fn load_rules_refuses_a_feature_linked_outside_the_project() {
        let tmp = tempdir().unwrap();
        let outside = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs")).unwrap();
        std::os::unix::fs::symlink(outside.path(), tmp.path().join("specs/123-foo")).unwrap();
        let mut ctx = Map::new();
        ctx.insert("feature".into(), Value::String("123-foo".into()));
        let err = load_rules(&ctx, tmp.path()).map(|_| ()).unwrap_err();
        assert!(
            matches!(err, PayloadError::PathOutsideProject { .. }),
            "{err}"
        );
    }

    /// `available-specs` lists no spec root that leaves the project, and a
    /// `spec.md` that is a link out lists with the empty status an unreadable
    /// one has, its text never read.
    #[cfg(unix)]
    #[test]
    fn available_specs_read_nothing_outside_the_project() {
        let outside = tempdir().unwrap();
        fs::create_dir_all(outside.path().join("001-out")).unwrap();
        fs::write(
            outside.path().join("001-out/spec.md"),
            "---\nstatus: done\n---\n",
        )
        .unwrap();
        fs::write(outside.path().join("spec.md"), "---\nstatus: done\n---\n").unwrap();

        // The spec root is a link out.
        let tmp = tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), tmp.path().join("specs")).unwrap();
        let err = load_available_specs(tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PayloadError::PathOutsideProject { path } if path == "specs"),
            "{err}"
        );

        // One spec's file is a link out.
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs/001-a")).unwrap();
        fs::create_dir_all(tmp.path().join("specs/002-b")).unwrap();
        fs::write(
            tmp.path().join("specs/002-b/spec.md"),
            "---\nstatus: draft\n---\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("spec.md"),
            tmp.path().join("specs/001-a/spec.md"),
        )
        .unwrap();
        let (specs, _) = load_available_specs(tmp.path()).unwrap();
        let shown: Vec<(&str, &str)> = specs
            .iter()
            .map(|spec| (spec.feature.as_str(), spec.status.as_str()))
            .collect();
        assert_eq!(shown, [("001-a", ""), ("002-b", "draft")]);
    }

    /// A spec root that exists and cannot be listed halts the request, its
    /// message naming the root, rather than offering the router no feature
    /// (`QUAL-CLAIM-001`); a missing root offers none.
    #[cfg(unix)]
    #[test]
    fn available_specs_halt_on_a_spec_root_that_cannot_be_listed() {
        use std::os::unix::fs::PermissionsExt as _;

        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs/001-a")).unwrap();
        let root = tmp.path().join("specs");
        fs::set_permissions(&root, fs::Permissions::from_mode(0o000)).unwrap();
        let unlistable = fs::read_dir(&root).is_err();
        let result = load_available_specs(tmp.path());
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(
            unlistable,
            "permissions do not bind (running as root?): no directory can be made unlistable"
        );
        let err = result.unwrap_err();
        assert!(
            matches!(&err, PayloadError::ConfigUnreadable(_)) && err.to_string().contains("specs"),
            "{err}"
        );

        let empty = tempdir().unwrap();
        let (specs, unread) = load_available_specs(empty.path()).unwrap();
        assert!(
            specs.is_empty() && unread.is_empty(),
            "a missing root offers none"
        );
    }

    /// A fold whose source `scenarios/` refuses a listing halts the walk,
    /// naming it, rather than route and retire scenarios it never read (022
    /// task 81, the operator's decision, 2026-12-05).
    #[cfg(unix)]
    #[test]
    fn fold_scenarios_halt_on_a_directory_that_refuses_a_listing() {
        use std::os::unix::fs::PermissionsExt as _;
        let tmp = tempdir().unwrap();
        let scenarios = tmp.path().join("specs/1234.1-staged/scenarios");
        fs::create_dir_all(&scenarios).unwrap();
        fs::write(scenarios.join("kept.md"), "---\nsection: \"Kept\"\n---\n").unwrap();
        fs::set_permissions(&scenarios, fs::Permissions::from_mode(0o000)).unwrap();
        let unlistable = fs::read_dir(&scenarios).is_err();
        let result = load_fold_source_scenarios(tmp.path(), "specs", "1234.1-staged");
        // Restore before asserting, so a failure cannot leave the tempdir
        // undeletable.
        fs::set_permissions(&scenarios, fs::Permissions::from_mode(0o755)).unwrap();
        // A test that cannot make its subject must fail, never pass unrun.
        assert!(
            unlistable,
            "permissions do not bind (running as root?): no directory can be made unlistable"
        );
        match result {
            Err(PayloadError::ScenariosUnlistable { path, .. }) => {
                assert_eq!(path, "specs/1234.1-staged/scenarios");
            }
            other => panic!("expected ScenariosUnlistable, got {other:?}"),
        }
    }

    /// The fold's source scenarios are listed from a directory inside the
    /// project, and a scenario file that is a link out is the detail-less
    /// entry an unreadable one is.
    #[cfg(unix)]
    #[test]
    fn fold_scenarios_read_nothing_outside_the_project() {
        let outside = tempdir().unwrap();
        fs::write(
            outside.path().join("s.md"),
            "---\nsection: \"Outside\"\n---\n",
        )
        .unwrap();

        // The scenarios directory is a link out.
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs/1234.1-staged")).unwrap();
        std::os::unix::fs::symlink(
            outside.path(),
            tmp.path().join("specs/1234.1-staged/scenarios"),
        )
        .unwrap();
        let err = load_fold_source_scenarios(tmp.path(), "specs", "1234.1-staged").unwrap_err();
        assert!(
            matches!(err, PayloadError::PathOutsideProject { .. }),
            "{err}"
        );

        // One scenario file is a link out; its sibling is read.
        let tmp = tempdir().unwrap();
        let scenarios = tmp.path().join("specs/1234.1-staged/scenarios");
        fs::create_dir_all(&scenarios).unwrap();
        fs::write(scenarios.join("in.md"), "---\nsection: \"Inside\"\n---\n").unwrap();
        std::os::unix::fs::symlink(outside.path().join("s.md"), scenarios.join("out.md")).unwrap();
        let found = load_fold_source_scenarios(tmp.path(), "specs", "1234.1-staged").unwrap();
        let shown: Vec<(&str, &str)> = found
            .iter()
            .map(|scenario| (scenario.slug.as_str(), scenario.section.as_str()))
            .collect();
        assert_eq!(shown, [("in", "Inside"), ("out", "")]);
    }

    /// A scenario the listing could not offer, a dangling link here, is kept as
    /// the detail-less entry an unreadable one is, after the listed ones: the
    /// fold names every scenario it found.
    #[cfg(unix)]
    #[test]
    fn fold_scenarios_keep_a_dangling_link_detail_less() {
        let tmp = tempdir().unwrap();
        let scenarios = tmp.path().join("specs/1234.1-staged/scenarios");
        fs::create_dir_all(&scenarios).unwrap();
        fs::write(scenarios.join("in.md"), "---\nsection: \"Inside\"\n---\n").unwrap();
        std::os::unix::fs::symlink(tmp.path().join("gone"), scenarios.join("a-dangling.md"))
            .unwrap();
        let found = load_fold_source_scenarios(tmp.path(), "specs", "1234.1-staged").unwrap();
        let shown: Vec<(&str, &str)> = found
            .iter()
            .map(|scenario| (scenario.slug.as_str(), scenario.section.as_str()))
            .collect();
        assert_eq!(shown, [("in", "Inside"), ("a-dangling", "")]);
    }

    /// A fold's scenario slug is the file's stem, as `read-spec` and
    /// `check-artifacts` derive it, whatever case its `.md` extension is in:
    /// the shared listing takes `Retry.MD`, so its slug is `Retry`, never
    /// `Retry.MD` (022's review of 2026-12-04, `QUAL-GROUND-001`).
    #[test]
    fn fold_scenario_slugs_are_the_file_stem_whatever_the_extension_case() {
        let tmp = tempdir().unwrap();
        let scenarios = tmp.path().join("specs/1234.1-staged/scenarios");
        fs::create_dir_all(&scenarios).unwrap();
        fs::write(scenarios.join("Retry.MD"), "---\nsection: \"Retry\"\n---\n").unwrap();
        fs::write(
            scenarios.join("backoff.md"),
            "---\nsection: \"Backoff\"\n---\n",
        )
        .unwrap();
        let found = load_fold_source_scenarios(tmp.path(), "specs", "1234.1-staged").unwrap();
        let mut slugs: Vec<&str> = found.iter().map(|s| s.slug.as_str()).collect();
        slugs.sort_unstable();
        assert_eq!(slugs, ["Retry", "backoff"]);
    }

    /// A project at `outer/repo` with one scope file and one rule file, and an
    /// existing file of each kind outside it for a path to reach.
    fn refused_paths_fixture() -> (tempfile::TempDir, PathBuf, Map<String, Value>) {
        let outer = tempdir().unwrap();
        let repo = outer.path().join("repo");
        fs::create_dir_all(repo.join("src")).unwrap();
        fs::create_dir_all(repo.join("framework/rules")).unwrap();
        fs::write(repo.join("src/in.rs"), "fn a() {}").unwrap();
        fs::write(repo.join("framework/rules/quality-cross.md"), "# Rules\n").unwrap();
        fs::write(outer.path().join("outside.txt"), "outside").unwrap();
        fs::write(outer.path().join("escape.md"), "# Escape\n").unwrap();
        let mut ctx = Map::new();
        ctx.insert("rules-dir".into(), Value::String("framework/rules".into()));
        ctx.insert(
            "selected".into(),
            serde_json::json!(["quality-cross.md", "../../../escape.md"]),
        );
        ctx.insert(
            "scope".into(),
            serde_json::json!(["src/in.rs", "../outside.txt", "src/absent.rs"]),
        );
        (outer, repo, ctx)
    }

    /// A `scope` or rule-file path that leaves the project is never read and is
    /// named in the request's `unexaminable`, by path, with each reader's own
    /// label; a path that is merely missing is not (spec 022 task 41).
    #[test]
    fn a_refused_scope_or_rule_path_is_named_in_the_request() {
        let (_outer, repo, ctx) = refused_paths_fixture();
        let value = build_perform_review_request(&ctx, &repo, "security pass").unwrap();
        assert_eq!(
            value["unexaminable"],
            serde_json::json!([
                "scope-outside-project: ../outside.txt",
                "rule-file-outside-project: framework/rules/../../../escape.md",
            ])
        );
        assert_eq!(value["scope-files"].as_array().unwrap().len(), 1);
        // A request that refused nothing carries no such field.
        let (clean, mut ctx) = review_rules_fixture();
        ctx.insert("scope".into(), serde_json::json!(["absent.rs"]));
        let value = build_perform_review_request(&ctx, clean.path(), "security pass").unwrap();
        assert!(value.get("unexaminable").is_none(), "{value}");
    }

    /// Past the bound the refusals move to the lists file with their count
    /// inline, like every list the request carries.
    #[test]
    fn refused_paths_move_to_the_lists_file_with_their_count() {
        let (_outer, repo, ctx) = refused_paths_fixture();
        set_read_size(&repo, "100");
        let value = build_perform_review_request(&ctx, &repo, "security pass").unwrap();
        assert!(value.get("unexaminable").is_none(), "{value}");
        assert_eq!(value["unexaminable-count"], 2);
        let moved = request_lists(&repo, &value);
        assert_eq!(
            moved["unexaminable"][0],
            "scope-outside-project: ../outside.txt"
        );
    }

    /// A feature directory whose name is not UTF-8 is in the
    /// `routeInboxItem` request's `unread-specs`, never among the
    /// `available-specs` the router may target (022 task 79).
    #[cfg(target_os = "linux")]
    #[test]
    fn an_undecodable_feature_directory_is_an_unread_spec_and_no_target() {
        let tmp = tempfile::tempdir().unwrap();
        crate::primitives::git_fixture::undecodable_feature(tmp.path());
        let request = build_route_inbox_item_request(&Map::new(), tmp.path()).unwrap();
        assert_eq!(request["available-specs"], serde_json::json!([]));
        assert_eq!(
            request["unread-specs"],
            serde_json::json!([crate::primitives::git_fixture::UNDECODABLE_FEATURE])
        );
    }
}

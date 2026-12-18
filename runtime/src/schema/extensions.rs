//! LLM extension-point payload schemas.
//!
//! Mirrors the request/response shapes in
//! `specs/022-deterministic-runtime/data-model.md`: the three
//! initial-release points (`assessSpecQuality`, `writeCode`,
//! `writeSpecBody`), `performReview`, and the follow-on points —
//! `askClarifyQuestion` and `routeInboxItem`, whose typed shapes ship
//! ahead of their scenarios per the extension-request-hygiene scenario,
//! `verifyCriteria`, `/{project}:review`'s criteria step (066's scenario
//! `criteria-are-verified-in-review`), `routeFold`, `/{project}:fold`'s
//! body-edit-or-scenario decision (spec 051), and `registerService`,
//! `/{project}:link`'s registration step (scenario
//! `link-registration-is-an-extension-point`). The runtime emits these as the `request`
//! field of `llm-request` envelopes and validates incoming `llm-response`
//! payloads against them.

#![allow(clippy::module_name_repetitions)]

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::schema::severity::RuleSeverity;

// -- bounded bodies ------------------------------------------------------------

/// How a request that carries file bodies sends them (`BE-PAYLOAD-001`).
///
/// A request whose serialized form fits `[artifacts] read-size-bytes` carries
/// each body inline and no `content-form` field. Past it the request carries
/// no body: `content-form` is `path`, every body field is absent, and each
/// file the request names by a path (`spec-path`, `target-path`,
/// `template-path`, `existing-path`, and each `scope-files`, `rule-files` or
/// `plan-relevant-files` entry's `path`) is one the host reads itself. A body
/// field absent beside `content-form: path` is a body left to read, never an
/// empty file; an empty file is `""` inline.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ContentForm {
    /// The bodies are not in the request: read the files it names.
    Path,
}

// -- assessSpecQuality -------------------------------------------------------

/// Verification request for one rule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AssessSpecQualityRule {
    /// Rule ID (e.g., "QUAL-CLARITY-001").
    pub id: String,
    /// The rule's Statement: its first block quote, `>` markers stripped and
    /// lines joined, which a Verification may point at ("the Statement's
    /// allowlist", "all four requirements") and a host cannot resolve
    /// without it (spec 060, scenario `an-assessment-sees-the-rule-it-asks-about`).
    /// Empty when a request was built with no rule supplied.
    pub statement: String,
    /// The rule's Verification, from its `**Verification:**` marker to the
    /// next field or heading: a wrapped paragraph joined with single spaces,
    /// and every later block, a table or list among them, with its line
    /// breaks.
    pub verification: String,
    /// Obligation level of the rule being assessed: the tier its Statement's
    /// RFC 2119 keyword states, never the asking step's (spec 060). The exec
    /// walker sends only MUST- and SHOULD-tier rules; `Unspecified` (the
    /// empty string on the wire) is what a request built with no rule
    /// supplied carries.
    pub severity: RuleSeverity,
}

/// Request payload for `assessSpecQuality`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AssessSpecQualityRequest {
    /// Repo-relative path to the spec file under review.
    pub spec_path: String,
    /// Full spec contents; absent when `content-form` is `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec_content: Option<String>,
    /// Rule whose Verification clause is being assessed.
    pub rule: AssessSpecQualityRule,
    /// Basenames of the rule files the walk loaded, in its `rule-files`
    /// order; a listed file it could not read, or one a
    /// `[[review.disabled-rule-files]]` entry disables, is absent. A Verification's
    /// "where `{file}` is also loaded" yield holds only when `{file}` is
    /// listed here, so the host applies it
    /// from the files it loaded (spec 060, scenario
    /// `an-assessment-sees-the-loaded-rule-files`).
    pub loaded_rule_files: Vec<String>,
    /// The rule IDs `[[review.disabled-rules]]` stands down, which no
    /// request asks about; a case the assessed rule hands to one of them is
    /// judged under the assessed rule wherever its Statement covers it (spec
    /// 025, AC12). Absent when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_rules: Vec<String>,
    /// `path` when the request is past the read size and the host reads
    /// `spec-path` itself; absent when the content is inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_form: Option<ContentForm>,
}

/// Location annotation inside a finding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct FindingLocation {
    /// Section heading the finding refers to.
    pub section: String,
    /// 1-based line in the spec.
    pub line: u32,
}

/// One finding emitted by `assessSpecQuality`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AssessSpecQualityFinding {
    /// Severity tier echoed from the rule.
    pub severity: RuleSeverity,
    /// Rule ID the finding belongs to.
    pub rule_id: String,
    /// Where the finding applies in the spec.
    pub location: FindingLocation,
    /// Human-readable description.
    pub message: String,
}

/// Response payload for `assessSpecQuality`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AssessSpecQualityResponse {
    /// Whether the rule passed.
    pub passed: bool,
    /// The finding when `passed` is false; `None` when `passed` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finding: Option<AssessSpecQualityFinding>,
    /// With `passed: true`, where the spec already addresses the rule, as
    /// `<path>#<Heading>`: a design subject of the feature and a heading it
    /// holds (spec 082). The verdict is then `addressed`, which `write-analysis`
    /// stores only if the citation resolves; without it a `passed: true`
    /// is a rule that did not fire. Additive, so a host that sends none
    /// records every pass as not fired.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addressed_by: Option<String>,
}

// -- writeCode ---------------------------------------------------------------

/// Task description payload (mirrors the read-tasks shape).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WriteCodeTask {
    /// Top-level task number.
    pub number: String,
    /// Task heading.
    pub heading: String,
    /// Sub-item texts.
    pub subtasks: Vec<String>,
}

/// One plan-relevant file the LLM may need to read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PlanRelevantFile {
    /// Repo-relative file path.
    pub path: String,
    /// File contents at request time; absent when the request's
    /// `content-form` is `path`, and the host reads `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// Request payload for `writeCode`.
///
/// Field order is the **cache-anchor contract** documented in spec 022's
/// `LLM extension points` section: the stable prefix, `constitution-excerpts`,
/// then `constitution-excerpts-unexaminable` when it is present (it is absent
/// from the wire when empty), then `plan-relevant-files`,
/// `gitignore-unchecked` when it is present (absent when empty), and
/// `write-boundary`, is contiguous and front so a host can place a prompt-cache breakpoint
/// immediately before `task`. The per-task variable suffix starts at `task`,
/// and only the optional `task-unexaminable` and `content-form`, each absent
/// from the wire when unset, follow it. Reordering the fields here changes
/// the on-wire field order; hosts integrating against the protocol rely on
/// this layout.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WriteCodeRequest {
    /// Constitution excerpts the runtime determined are relevant.
    pub constitution_excerpts: Vec<String>,
    /// What the excerpt load could not examine, one entry per cause
    /// (`command-file-missing: …`, `command-file-unreadable: …`,
    /// `command-file-outside-project: …`, `constitution-unreadable: …`,
    /// `constitution-outside-project: …`, `anchor-unresolved: §…`). Empty in the
    /// ordinary case, and omitted from the wire when empty, so a clean
    /// payload is byte-identical to one built before this field existed.
    ///
    /// Present so a host can tell *"the command declares no `Reference:`
    /// anchors"* from *"the constitution could not be read"* — an empty
    /// `constitution-excerpts` alone means both, and the host would write
    /// code with no constitutional context in either case without knowing
    /// which. Never an error: the request is still emitted, per
    /// `QUAL-CLAIM-001`. Part of the stable cache prefix (it does not vary
    /// between tasks in one walk), so it sits ahead of `write-boundary`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constitution_excerpts_unexaminable: Vec<String>,
    /// Files the plan named as relevant for this task.
    pub plan_relevant_files: Vec<PlanRelevantFile>,
    /// What the `.gitignore` layer of the secret guard could not check for
    /// the files `plan-relevant-files` sends, one entry per cause:
    /// `no-work-tree` when the project lies in no work tree the runtime could
    /// open (no repository, a bare one, a work tree `core.worktree` moved, a
    /// configuration that does not parse), so no file was asked about;
    /// `gitignore-unreadable: {name}` for each `.gitignore` git reads for a
    /// sent file that exists and cannot be read, which libgit2 reads as
    /// holding no rule, `name` being its path from the work tree's root; and
    /// `query-failed: {path}` for a sent file whose ignore query errored,
    /// `path` as the plan spells it. The secret patterns ran on every file,
    /// so each is still sent. Empty when the layer checked every sent file,
    /// and omitted from the wire then, so such a request is byte-identical to
    /// one built before this field existed (`QUAL-CLAIM-001`; 022 task 82).
    /// Part of the stable cache prefix, since it does not vary between tasks
    /// in one walk.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gitignore_unchecked: Vec<String>,
    /// Runtime write boundary (glob patterns and concrete paths).
    pub write_boundary: Vec<String>,
    /// Task being implemented.
    pub task: WriteCodeTask,
    /// Why `task` is not the task `tasks.md` holds: the feature names no
    /// tasks file the runtime could read (`tasks-unreadable: …`), or it holds
    /// no task by the walk's task number, or no incomplete task when it seeds
    /// none (`task-not-found: …`). Absent when
    /// the task was found, so a request whose task was read is byte-identical
    /// to one built before this field existed. Sits beside `task`, as
    /// `constitution-excerpts-unexaminable` sits beside its list, so a host
    /// can tell a task with no subtasks from a task that was not examined
    /// (`QUAL-CLAIM-001`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_unexaminable: Option<String>,
    /// `path` when the request is past the read size and the host reads each
    /// `plan-relevant-files` entry's `path` itself; absent when the contents
    /// are inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_form: Option<ContentForm>,
}

/// Edit-action discriminator on a `writeCode` edit.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum WriteCodeAction {
    /// Create a new file (`content` is required).
    Create,
    /// Modify an existing file (`patch` or `content` is required).
    Edit,
    /// Delete an existing file.
    Delete,
}

/// One edit emitted by the LLM.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WriteCodeEdit {
    /// Repo-relative target path; must fall within the request's
    /// `write-boundary`.
    pub path: String,
    /// Edit action.
    pub action: WriteCodeAction,
    /// Full file content for `create` edits, or replacement content for
    /// content-mode `edit` edits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Unified diff for patch-mode `edit` edits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
}

/// Response payload for `writeCode`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WriteCodeResponse {
    /// Edits to apply, in order.
    pub edits: Vec<WriteCodeEdit>,
    /// One-line summary surfaced in `progress` messages.
    pub summary: String,
}

// -- writeSpecBody -----------------------------------------------------------

/// Request payload for `writeSpecBody`, sent by `/{project}:specify` and
/// `/{project}:plan` at their template fills and by `/{project}:fold`'s
/// body-edit step, which alone carries the upstream spec in `fold-target`,
/// `target-content` and `target-path`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WriteSpecBodyRequest {
    /// Repo-relative path to the template the section is being filled into.
    pub template_path: String,
    /// Full template contents; absent when the request's `content-form` is
    /// `path`, and the host reads `template-path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_content: Option<String>,
    /// Section heading being filled.
    pub section: String,
    /// User-provided feature description supplied at the slash command.
    pub feature_description: String,
    /// Existing section content (when re-running on a partially-filled file);
    /// absent when the request's `content-form` is `path`, and the host reads
    /// the section named by `section` from `existing-path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing_content: Option<String>,
    /// Repo-relative path of the file `existing-content` was read from, in the
    /// `path` form only; absent when the content is inline or there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing_path: Option<String>,
    /// `/{project}:fold` only: the upstream feature the branch-scoped spec's
    /// own `folds-into` names, empty when it names none; absent for every
    /// other command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fold_target: Option<String>,
    /// `/{project}:fold` only: the upstream spec's `spec.md`, whole, the
    /// document the section belongs to; `""` when it could not be read, and
    /// absent when `content-form` is `path` or for any other command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_content: Option<String>,
    /// The upstream spec's `spec.md` path, for the host to read; present only
    /// when `content-form` is `path` and the runtime read that file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_path: Option<String>,
    /// `path` when the request is past the read size and the host reads
    /// `template-path`, `existing-path` and `target-path` itself; absent when
    /// the bodies are inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_form: Option<ContentForm>,
}

/// Response payload for `writeSpecBody`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WriteSpecBodyResponse {
    /// Filled-in section content (markdown).
    pub content: String,
    /// Section heading echoed from the request.
    pub section: String,
}

// -- performReview -----------------------------------------------------------

/// One in-scope file a review pass reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReviewScopeFile {
    /// Repo-relative file path.
    pub path: String,
    /// File contents at request time; absent when the request's
    /// `content-form` is `path`, and the host reads `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// One rule file loaded for the pass (basename + full text).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReviewRuleFile {
    /// Rule-file basename (e.g., "security-backend.md").
    pub name: String,
    /// Full rule-file contents; absent when the request's `content-form` is
    /// `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Repo-relative path the host reads in the `path` form; absent when the
    /// content is inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// One loaded rule file named with the pass that applies it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct LoadedReviewRuleFile {
    /// Rule-file basename (e.g., "api-backend.md").
    pub name: String,
    /// The pass that applies the file: `security` for `security-*.md`,
    /// `efficiency` for `performance-*.md`, `quality` for every other file.
    pub pass: String,
}

/// Request payload for `performReview` — one single-shot request per pass
/// (five passes: security, reuse, quality, efficiency, simplicity).
///
/// `scope-files` is identical across every pass of a run, so it leads the
/// payload as the cache-stable prefix; `rule-files` and `pass` vary per pass
/// and trail it, then `loaded-rule-files`, `disabled-rules`, `re-enabled` and
/// `passes-run`, which are the same for every pass.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PerformReviewRequest {
    /// In-scope files under review (same set across all passes).
    pub scope_files: Vec<ReviewScopeFile>,
    /// The loaded rule files mapped to this pass (`reuse` and `simplicity`
    /// carry none).
    pub rule_files: Vec<ReviewRuleFile>,
    /// Pass name: `security` / `reuse` / `quality` / `efficiency` /
    /// `simplicity`.
    pub pass: String,
    /// Every rule file the review loaded, each with the pass that applies it:
    /// the basis for a load condition ("where `security-backend.md` is also
    /// loaded") and for the pass that applies a **Not flagged:** owner.
    #[serde(default)]
    pub loaded_rule_files: Vec<LoadedReviewRuleFile>,
    /// The rule IDs `[[review.disabled-rules]]` stands down, which no pass
    /// judges and `write-review` refuses a finding under; a case a rule hands
    /// to one of them stays with the handing rule wherever its Statement
    /// covers it (spec 025, AC11 and AC12). Absent when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_rules: Vec<String>,
    /// What the spec's last review ran with disabled that is judged again
    /// since, `compute-review-scope`'s `re-enabled`, the same in every pass
    /// (spec 025, AC23): a pass whose `rule-files` hold a re-enabled file or
    /// define a re-enabled rule reads `paths` against those rules alone, and
    /// any other pass leaves `paths` unread. Absent when nothing is re-enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub re_enabled: Option<crate::schema::primitives::ReEnabled>,
    /// The passes this run performs. A finding stays with the yielding rule
    /// when the owner's file is not in `loaded-rule-files` or its pass is not
    /// here. Empty when the walker names none.
    #[serde(default)]
    pub passes_run: Vec<String>,
    /// What the request could not examine, one entry per path: a `scope` or
    /// rule-file path that leaves the project, which is never read
    /// (`scope-outside-project: {path}`, `rule-file-outside-project: {path}`).
    /// Empty in the ordinary case and omitted from the wire when empty, as
    /// `constitution-excerpts-unexaminable` is for `writeCode`, so a pass
    /// cannot read a scope with files missing from it as the whole scope
    /// (`QUAL-CLAIM-001`). A path that is missing or unreadable is not named:
    /// it is a file the scope lists and the disk lacks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unexaminable: Vec<String>,
    /// `path` when the request is past the read size and the host reads each
    /// `scope-files` and `rule-files` entry's `path` itself; absent when the
    /// contents are inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_form: Option<ContentForm>,
}

/// Response payload for `performReview`. The `findings` array flows directly
/// into `write-review`'s `findings` input — the walker accumulates each pass's
/// findings across the run (see [`crate::interpreter`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PerformReviewResponse {
    /// Findings from this pass, in the shape `write-review` consumes.
    pub findings: Vec<crate::schema::primitives::ReviewFinding>,
    /// Observations from this pass — real, but matched by no loaded rule, so
    /// they cannot be findings. Accumulated across passes exactly as
    /// `findings` is, and consumed by `write-review`'s `observations` input.
    /// Defaults to empty so a host that returns only `findings` still
    /// validates; without this channel the report's `## Observations` section
    /// would render `*None.*` on every run whether or not the reviewer had
    /// any, which is the silent-degradation shape the scenario removes.
    #[serde(default)]
    pub observations: Vec<PassObservation>,
}

/// One observation as a `performReview` pass reports it: what was observed,
/// where, and whether it breaks the spec's contract or shows a real bug. A pass does not disposition what it observes — the fix-and-route
/// step decides that with the operator, and the exec walker no-ops it — so the
/// response has no field for a disposition or a matched decision key, and the
/// walker accumulates observations in this shape alone. An exec run therefore
/// records every observation undispositioned (spec 058, AC26), and a
/// disposition a host volunteers is neither type-checked nor carried.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PassObservation {
    /// What was observed, as one line of prose.
    pub text: String,
    /// Repo-relative path (optionally `file:line`) the observation anchors to;
    /// empty when it is not anchored to one file.
    #[serde(default)]
    pub path: String,
    /// The observation shows the spec's own code breaks its contract, so the
    /// record counts it and lists its `path`, then required, in `open-findings`,
    /// which holds `done` until a review clears it (spec 079).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub contract_break: bool,
    /// The observation shows a real bug, as the constitution's §brownfield-inbox
    /// defines it (spec 079, AC34), so the record lists its `path`, then required,
    /// in `open-findings` until a person decides it, as a broken contract's, and
    /// counts it in no tier.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub real_bug: bool,
}

// -- askClarifyQuestion --------------------------------------------------------

/// One open question presented to the user (host-mediated, one
/// request/response round trip per question).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ClarifyQuestion {
    /// Question text, verbatim from the Open Questions list of the spec, or
    /// of the scenario `scenario-path` names.
    pub text: String,
    /// Spec section the question is attributed to; omitted when the
    /// walker cannot attribute it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// The scenario file holding the question, repo-relative, when one of the
    /// feature's scenarios carries it rather than the spec body: the file
    /// whose `## Resolved Questions` takes its answer (spec 046, AC33).
    /// Omitted for a spec-body question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario_path: Option<String>,
}

/// Request payload for `askClarifyQuestion` (reserved by the
/// clarify-command-acceleration scenario; the typed builder ships ahead
/// of it per extension-request-hygiene so the point never falls back to
/// a raw walker-context dump).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AskClarifyQuestionRequest {
    /// Repo-relative path to the spec under clarification.
    pub spec_path: String,
    /// Full spec contents; absent when `content-form` is `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec_content: Option<String>,
    /// The open question this round trip resolves.
    pub question: ClarifyQuestion,
    /// `path` when the request is past the read size and the host reads
    /// `spec-path` itself; absent when the content is inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_form: Option<ContentForm>,
}

/// Response payload for `askClarifyQuestion` — the user's answer,
/// mediated by the host. Applying the resolution to the spec body
/// remains LLM work per the clarify scenario.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AskClarifyQuestionResponse {
    /// The user's resolution, verbatim.
    pub answer: String,
}

// -- routeInboxItem ------------------------------------------------------------

/// One feature spec the inbox router may match an item against.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RouteInboxSpec {
    /// Feature directory basename (`NNN-slug`).
    pub feature: String,
    /// Frontmatter `status` (drives the done → in-progress reopen
    /// consent on a scenario route); empty when unreadable.
    pub status: String,
}

/// Request payload for `routeInboxItem` (reserved by the
/// groom-command-acceleration scenario; typed builder ships ahead of it).
/// Kept minimal: the item under decision, the closed route vocabulary
/// (the groom decision tree's leaves, in walk order), and the specs the
/// router may match — enough for the routing decision without a
/// walker-context dump.
///
/// This is the **one** routing point. `/ductus:specify` sends the proposed
/// feature description as `item_text` with `derive-routing-candidates`' output
/// in `candidates`, so work arriving through conversation is routed by the same
/// tree as work arriving through the inbox — two routing rules that could
/// disagree is the drift this repo has been bitten by before (spec 022 scenario
/// `specify-routes-before-scaffolding`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RouteInboxItemRequest {
    /// Raw inbox item text under decision — or, from `/ductus:specify`, the
    /// proposed feature description.
    pub item_text: String,
    /// Closed route vocabulary, in decision-tree walk order:
    /// `rule`, `spec`, `scenario`, `chore`, `discard`.
    pub routes: Vec<String>,
    /// Feature specs the router may target, sorted by slug.
    pub available_specs: Vec<RouteInboxSpec>,
    /// Pre-derived candidate homes from `derive-routing-candidates`, each
    /// carrying the route it implies and why it matched. Empty on the groom
    /// path, which walks the tree over the corpus directly; the router treats
    /// them as evidence to weigh, never as a decision already made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<crate::schema::primitives::RoutingCandidate>,
    /// Paths the item names that no spec's plan claims, from the same
    /// derivation: code no spec's plan changed, which routes to a new spec or
    /// an external work item rather than to the nearest-named spec. Absent
    /// when none, so groom's request is byte-unchanged.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unclaimed_paths: Vec<String>,
    /// Each feature directory whose name is not UTF-8, named lossily in corpus
    /// order: its spec was not read, and it is no target the router may name,
    /// since its lossy name opens nothing (022 task 79). Absent when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unread_specs: Vec<String>,
}

/// Route decision discriminator — the groom decision tree's leaves.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum InboxRoute {
    /// Cross-cutting concern: promote to (or amend) a rule file.
    Rule,
    /// No covering spec exists: direct the user to `/ductus:specify`.
    Spec,
    /// Durable behavioral requirement under an existing spec: create a
    /// scenario (plus task append and possible done → in-progress reopen).
    Scenario,
    /// Project maintenance with no feature home: fixed in the pass that
    /// routes it, then removed — never parked (§bug-handling).
    Chore,
    /// Not actionable, or out of scope: removed with no other write. A finding
    /// a review or analyze run waives has its reason stored in that run's
    /// record (specs 058, 076); this inbox route keeps its name, since an
    /// inbox item is not a finding.
    Discard,
}

/// Response payload for `routeInboxItem` — the routing decision.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RouteInboxItemResponse {
    /// Chosen route from the request's `routes` vocabulary.
    pub route: InboxRoute,
    /// Matched feature slug when the route targets an existing spec.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature: Option<String>,
    /// Optional prose justification the host may surface in the
    /// per-item confirmation prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

// -- routeFold -----------------------------------------------------------------

/// One scenario the branch-scoped spec carries into the fold.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct FoldSourceScenario {
    /// Scenario file basename without `.md`.
    pub slug: String,
    /// Its frontmatter `section` (or the legacy `spec-ref`); empty when
    /// unreadable.
    pub section: String,
}

/// Request payload for `routeFold` — one branch-scoped spec's content and
/// the upstream spec it folds into, presented for the body-edit-or-scenario
/// decision (spec 051).
///
/// **Deliberately not `routeInboxItem`.** That point's vocabulary is a
/// closed five-route set — `rule`, `spec`, `scenario`, `chore`, `discard` —
/// answering "where does this piece of work belong in the corpus". This one
/// answers a different question with a different answer set: the home is
/// already known (`folds-into` named it), and what is undecided is the
/// *shape* the content takes once it arrives. Folding the two would widen a
/// closed vocabulary that other callers rely on being closed.
///
/// The source spec's own **scenarios are context, not subjects**. A scenario
/// is already an organizational split of a spec, so it crosses over as a
/// scenario unchanged; what has no obvious home is the spec *body*, and that
/// is what the route decides. They are listed here so the router can see
/// what is arriving alongside the body — a body whose substance is already
/// covered by a scenario it ships with routes differently from one that
/// stands alone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RouteFoldRequest {
    /// The branch-scoped feature directory under decision.
    pub feature: String,
    /// Its `spec.md`'s repo-relative path; present only when `content-form`
    /// is `path`, for the host to read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec_path: Option<String>,
    /// Its `spec.md`, whole — the content being folded; absent when
    /// `content-form` is `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec_content: Option<String>,
    /// Scenarios it carries, sorted by slug. Empty when it has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scenarios: Vec<FoldSourceScenario>,
    /// The upstream feature its `folds-into` names.
    pub fold_target: String,
    /// The upstream spec's `spec.md`, whole — the document the content is
    /// being folded into, without which "which section" is unanswerable;
    /// absent when `content-form` is `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_content: Option<String>,
    /// The upstream spec's `spec.md` path, for the host to read; present
    /// only when `content-form` is `path` and the runtime read that file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_path: Option<String>,
    /// The upstream spec's frontmatter `status`; empty when unreadable.
    /// Drives the guarded `done` → `in-progress` reopen the fold performs.
    pub target_status: String,
    /// The upstream spec's `##` section headings, in body order — the
    /// vocabulary a `body-edit` route names, so the router picks an
    /// existing section rather than inventing one the file does not have.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_sections: Vec<String>,
    /// Closed route vocabulary: `body-edit`, `scenario`.
    pub routes: Vec<String>,
    /// `path` when the request is past the read size and the host reads
    /// `spec-path` and `target-path` itself; absent when the content is
    /// inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_form: Option<ContentForm>,
}

/// Fold-route discriminator — what shape the folded content takes in its
/// upstream home.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum FoldRoute {
    /// The content belongs in the upstream spec's own body, under a named
    /// section.
    BodyEdit,
    /// The content is a durable behavioral split that belongs as its own
    /// scenario under the upstream spec.
    Scenario,
}

/// Response payload for `routeFold` — the routing decision for one
/// branch-scoped spec.
///
/// Exactly one of [`Self::section`] and [`Self::scenario`] is meaningful,
/// selected by [`Self::route`]. Both are optional in the schema rather than
/// modelled as a sum type because the host answers in JSON and a missing
/// field on the chosen arm is a decision the *command* must surface to the
/// operator at the confirmation prompt — not a deserialization failure that
/// would lose the rest of an otherwise usable answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RouteFoldResponse {
    /// Chosen route from the request's `routes` vocabulary.
    pub route: FoldRoute,
    /// On `body-edit`: the target spec section the content is folded into,
    /// named from the request's `target-sections`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// On `scenario`: the slug of the scenario to create under the target
    /// spec.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario: Option<String>,
    /// Optional prose justification the host surfaces in the per-spec
    /// confirmation prompt, which is where the operator approves the
    /// routing before any write.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

// -- registerService -----------------------------------------------------------

/// One entry the `[services]` registry already holds, which the registration
/// flow checks a new alias and repo against.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RegisteredService {
    /// The entry's alias, its `[services.<alias>]` key.
    pub alias: String,
    /// The entry's `repo`, verbatim.
    pub repo: String,
}

/// Request payload for `registerService`, `/{project}:link`'s registration
/// step (spec 022, scenario `link-registration-is-an-extension-point`). The
/// fields the walk's arguments supplied ride inline; the host prompts for
/// those `missing` names, validates every field as `link.md`'s **Validation**
/// states, and answers with all four.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RegisterServiceRequest {
    /// The `alias=` argument, absent when the walk was given none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// The `repo=` argument, absent when the walk was given none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// The `path=` argument, absent when the walk was given none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The `description=` argument, absent when the walk was given none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The fields to prompt for, in the flow's order (`alias`, `repo`,
    /// `path`, `description`): each one the walk was given no argument for.
    pub missing: Vec<String>,
    /// Every entry `[services]` registers, in alias order.
    pub registered: Vec<RegisteredService>,
}

/// Response payload for `registerService`: the fields the operator gave,
/// which the walk passes to `register-service` verbatim.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RegisterServiceResponse {
    /// The service's alias.
    pub alias: String,
    /// The canonical repository URL.
    pub repo: String,
    /// The local checkout, as the operator wrote it.
    pub path: String,
    /// The optional note on the service's purpose; absent or empty writes
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

// -- verifyCriteria ------------------------------------------------------------

/// One acceptance criterion presented for verification. Mirrors the
/// `read-spec` criteria listing; `index` is the 0-based body-order
/// position `mark-criterion` addresses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct VerifyCriterion {
    /// 0-based criterion index, ordered as in the spec body.
    pub index: u32,
    /// Criterion text, verbatim from the Acceptance Criteria checkbox.
    pub text: String,
    /// Checkbox state at request time.
    pub checked: bool,
}

/// Request payload for `verifyCriteria` (066 scenario
/// `criteria-are-verified-in-review`): `/{project}:review`'s criteria step
/// sends one request carrying every acceptance criterion, whatever the
/// review's window holds; the LLM judges each criterion against the code
/// that implements it — the verification stays semantic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct VerifyCriteriaRequest {
    /// Repo-relative path to the spec under verification.
    pub spec_path: String,
    /// Full spec contents; absent when `content-form` is `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec_content: Option<String>,
    /// Acceptance criteria to verify, in body order.
    pub criteria: Vec<VerifyCriterion>,
    /// `path` when the request is past the read size and the host reads
    /// `spec-path` itself; absent when the content is inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_form: Option<ContentForm>,
}

/// One per-criterion verdict in a `verifyCriteria` response.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct VerifyCriterionResult {
    /// Criterion index echoed from the request.
    pub index: u32,
    /// Whether the criterion is met by the implementation.
    pub met: bool,
    /// Optional prose surfaced in the completion report (a failing
    /// criterion's note explains the failure).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Response payload for `verifyCriteria` — one verdict per criterion.
/// Each verdict drives one `mark-criterion` call setting its checkbox to
/// the verdict, ticked when met and unticked when not, and the verdicts are
/// `write-review`'s `criteria` argument (066 task 27).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct VerifyCriteriaResponse {
    /// Per-criterion verdicts.
    pub results: Vec<VerifyCriterionResult>,
}

// -- validation --------------------------------------------------------------

/// Validation errors raised by [`validate_response`],
/// [`validate_write_code_boundary`] and [`validate_write_code_resolution`].
#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    /// The extension identifier is not known to this runtime version.
    #[error("unknown extension point `{0}`")]
    UnknownExtension(String),
    /// The response payload did not match the expected schema.
    #[error("schema-mismatch in `{identifier}`: {source}")]
    Schema {
        /// Extension identifier the response was checked against.
        identifier: String,
        /// Underlying serde error (field path + reason).
        #[source]
        source: serde_json::Error,
    },
    /// A `writeCode` edit targeted a path outside the request's
    /// `write-boundary`, used a form that is rejected before pattern
    /// matching (absolute, or containing `.` / `..` / empty segments) per
    /// the write-boundary-path-normalization scenario, or lands through a
    /// symlink outside the boundary or the project per
    /// `a-path-argument-resolves-inside-its-base`.
    #[error("out-of-boundary-edit: path `{path}` {reason}")]
    OutOfBoundary {
        /// Offending edit path.
        path: String,
        /// Why the path was rejected: `is not within {boundary:?}` for a
        /// clean path matching no pattern, a description naming the
        /// traversal segment / absolute prefix that disqualified the path
        /// before matching, or, from [`validate_write_code_resolution`],
        /// where a symlink took it (`resolves through a symlink to …` or
        /// `reaches outside the project through a symlink, or through one
        /// that cannot be resolved`).
        reason: String,
    },
    /// A `writeCode` edit violated the content contract documented on
    /// [`WriteCodeEdit`]: a `create` edit carrying no `content`, or an
    /// `edit` edit carrying neither `patch` nor `content`. Caught here so
    /// the host never applies an undefined edit the schema alone admits.
    #[error("invalid-edit: `{action}` edit for `{path}` {reason}")]
    EditContent {
        /// Offending edit path.
        path: String,
        /// The edit action (`create` / `edit`).
        action: String,
        /// What was missing.
        reason: String,
    },
}

/// Deserialize `response` into the response type for `identifier`, to check
/// it: `Ok(())` when it parses, and the parsed value is not returned, so a
/// caller that wants one deserializes the response itself. A
/// [`ValidationError::Schema`] when the payload is malformed.
///
/// # Errors
///
/// Returns [`ValidationError::UnknownExtension`] when `identifier` is not
/// `assessSpecQuality`, `writeCode`, `writeSpecBody`, `performReview`,
/// `askClarifyQuestion`, `routeInboxItem`, `routeFold`, `registerService`,
/// or `verifyCriteria`; otherwise [`ValidationError::Schema`] when
/// deserialization fails.
pub fn validate_response(identifier: &str, response: &Value) -> Result<(), ValidationError> {
    macro_rules! check {
        ($ty:ty) => {{
            serde_json::from_value::<$ty>(response.clone())
                .map(|_| ())
                .map_err(|source| ValidationError::Schema {
                    identifier: identifier.into(),
                    source,
                })
        }};
    }
    match identifier {
        "assessSpecQuality" => check!(AssessSpecQualityResponse),
        "writeCode" => {
            let parsed: WriteCodeResponse =
                serde_json::from_value(response.clone()).map_err(|source| {
                    ValidationError::Schema {
                        identifier: identifier.into(),
                        source,
                    }
                })?;
            validate_write_code_edits(&parsed)
        }
        "writeSpecBody" => check!(WriteSpecBodyResponse),
        "performReview" => check!(PerformReviewResponse),
        "askClarifyQuestion" => check!(AskClarifyQuestionResponse),
        "routeInboxItem" => check!(RouteInboxItemResponse),
        "routeFold" => check!(RouteFoldResponse),
        "registerService" => check!(RegisterServiceResponse),
        "verifyCriteria" => check!(VerifyCriteriaResponse),
        other => Err(ValidationError::UnknownExtension(other.into())),
    }
}

/// Enforce the per-edit content contract documented on [`WriteCodeEdit`]:
/// a `create` edit must carry `content`, and an `edit` edit must carry
/// `patch` or `content`. `delete` needs neither. serde admits both fields
/// as independently optional, so this cross-field check is what makes the
/// walk halt with `invalid-edit` (the data model's `writeCode` section).
fn validate_write_code_edits(response: &WriteCodeResponse) -> Result<(), ValidationError> {
    for edit in &response.edits {
        let missing = match edit.action {
            WriteCodeAction::Create if edit.content.is_none() => {
                Some(("create", "requires `content`"))
            }
            WriteCodeAction::Edit if edit.content.is_none() && edit.patch.is_none() => {
                Some(("edit", "requires `patch` or `content`"))
            }
            _ => None,
        };
        if let Some((action, reason)) = missing {
            return Err(ValidationError::EditContent {
                path: edit.path.clone(),
                action: action.into(),
                reason: reason.into(),
            });
        }
    }
    Ok(())
}

/// Check every edit path in a parsed `writeCode` response against the
/// `boundary` patterns. Returns the first offending path as
/// [`ValidationError::OutOfBoundary`]. A boundary entry ending in `/**`
/// matches any descendant; an entry ending in `/*` matches direct
/// children; any other entry is an exact-path match.
///
/// Before any pattern is consulted, each edit path is screened lexically
/// per the write-boundary-path-normalization scenario: absolute paths and
/// paths containing `.` / `..` / empty segments are rejected outright,
/// because raw prefix matching would let `runtime/../framework/x` satisfy
/// `runtime/**`. Boundary patterns themselves are trusted (they come from
/// `derive-boundary`); only response paths are suspect.
///
/// # Errors
///
/// See above.
pub fn validate_write_code_boundary(
    response: &WriteCodeResponse,
    boundary: &[String],
) -> Result<(), ValidationError> {
    for edit in &response.edits {
        if let Some(reason) = boundary_rejection_reason(&edit.path) {
            return Err(ValidationError::OutOfBoundary {
                path: edit.path.clone(),
                reason,
            });
        }
        if !path_in_boundary(&edit.path, boundary) {
            return Err(ValidationError::OutOfBoundary {
                path: edit.path.clone(),
                reason: format!("is not within {boundary:?}"),
            });
        }
    }
    Ok(())
}

/// Lexical pre-check applied to each edit path before pattern matching.
/// Returns a human-readable reason — naming the offending segment or
/// prefix — when the path is absolute (POSIX `/`, backslash-leading, or a
/// Windows drive prefix) or contains a `.` / `..` / empty segment; `None`
/// when the path is a clean repo-relative path safe to match. Paths are
/// rejected rather than normalized silently — the LLM is asked for clean
/// repo-relative paths.
///
/// The segment screen splits on **both** `/` and `\`: a Windows build of
/// the runtime, which a Windows host builds from source for `[runtime]
/// path`, treats `\` as a path separator, so `runtime/a\..\..\x` would
/// otherwise slip a `..` traversal past a `/`-only
/// split (its lone backslash-laden segment is not literally `..`) and
/// escape a `runtime/**` boundary. Treating `\` as a separator here keeps
/// the screen in step with the leading-`\` and `C:` Windows forms already
/// rejected above.
fn boundary_rejection_reason(path: &str) -> Option<String> {
    if path.starts_with('/') || path.starts_with('\\') {
        return Some("is absolute — provide clean repo-relative paths".into());
    }
    let mut chars = path.chars();
    if let (Some(drive), Some(':')) = (chars.next(), chars.next())
        && drive.is_ascii_alphabetic()
    {
        return Some(format!(
            "starts with drive prefix `{drive}:` — provide clean repo-relative paths"
        ));
    }
    for segment in path.split(['/', '\\']) {
        if segment == "." || segment == ".." {
            return Some(format!(
                "contains traversal segment `{segment}` — provide clean repo-relative paths"
            ));
        }
        if segment.is_empty() {
            return Some("contains an empty segment — provide clean repo-relative paths".into());
        }
    }
    None
}

/// The symlink half of the boundary check (spec 022, scenario
/// `a-path-argument-resolves-inside-its-base`). Each edit path, already
/// screened by [`validate_write_code_boundary`], is mapped by `resolve` to
/// the project-relative path it reaches once its symlinks are resolved, or
/// `None` when it reaches outside the project or a link on the way cannot
/// be resolved (a loop, or more links than the resolver follows); the
/// resolved path must be within the boundary too, so `runtime/**` does not
/// admit `runtime/link/x` when `runtime/link` points into `framework/`. The runtime never opens
/// these paths — the host applies the edits — so this is the containment
/// decision the host relies on, not a check before an open.
///
/// # Errors
///
/// [`ValidationError::OutOfBoundary`] for the first edit path that resolves
/// outside the project or outside the boundary, or cannot be resolved.
pub fn validate_write_code_resolution(
    response: &WriteCodeResponse,
    boundary: &[String],
    resolve: impl Fn(&str) -> Option<String>,
) -> Result<(), ValidationError> {
    for edit in &response.edits {
        let reason = match resolve(&edit.path) {
            None => "reaches outside the project through a symlink, or through one that \
                     cannot be resolved"
                .to_string(),
            Some(resolved) if !path_in_boundary(&resolved, boundary) => {
                format!(
                    "resolves through a symlink to `{resolved}`, which is not within {boundary:?}"
                )
            }
            Some(_) => continue,
        };
        return Err(ValidationError::OutOfBoundary {
            path: edit.path.clone(),
            reason,
        });
    }
    Ok(())
}

fn path_in_boundary(path: &str, boundary: &[String]) -> bool {
    boundary
        .iter()
        .any(|pattern| matches_pattern(path, pattern))
}

fn matches_pattern(path: &str, pattern: &str) -> bool {
    if let Some(prefix) = pattern.strip_suffix("/**") {
        return path == prefix || path.starts_with(&format!("{prefix}/"));
    }
    if let Some(prefix) = pattern.strip_suffix("/*") {
        if let Some(rest) = path.strip_prefix(&format!("{prefix}/")) {
            return !rest.contains('/');
        }
        return false;
    }
    if pattern == "**" {
        return true;
    }
    path == pattern
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{
        AskClarifyQuestionRequest, AskClarifyQuestionResponse, AssessSpecQualityFinding,
        AssessSpecQualityRequest, AssessSpecQualityResponse, AssessSpecQualityRule,
        ClarifyQuestion, FindingLocation, FoldRoute, FoldSourceScenario, InboxRoute,
        LoadedReviewRuleFile, PassObservation, PerformReviewRequest, PerformReviewResponse,
        PlanRelevantFile, ReviewRuleFile, ReviewScopeFile, RouteFoldRequest, RouteFoldResponse,
        RouteInboxItemRequest, RouteInboxItemResponse, RouteInboxSpec, VerifyCriteriaRequest,
        VerifyCriteriaResponse, VerifyCriterion, VerifyCriterionResult, WriteCodeAction,
        WriteCodeEdit, WriteCodeRequest, WriteCodeResponse, WriteCodeTask, WriteSpecBodyRequest,
        WriteSpecBodyResponse,
    };
    use crate::schema::primitives::ReviewFinding;

    fn round_trip<T>(value: &T) -> T
    where
        T: serde::Serialize + serde::de::DeserializeOwned,
    {
        let text = serde_json::to_string(value).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn assess_spec_quality_round_trip() {
        let request = AssessSpecQualityRequest {
            spec_path: "specs/022-deterministic-runtime/spec.md".into(),
            spec_content: Some("# spec".into()),
            rule: AssessSpecQualityRule {
                id: "QUAL-CLARITY-001".into(),
                statement: "Criteria MUST be testable.".into(),
                verification: "Acceptance criteria are concrete and testable".into(),
                severity: crate::schema::severity::RuleSeverity::Must,
            },
            loaded_rule_files: vec!["quality-cross.md".into()],
            disabled_rules: vec!["QUAL-TEST-001".into()],
            content_form: None,
        };
        let value: serde_json::Value = serde_json::to_value(&request).unwrap();
        assert_eq!(
            value["spec-path"],
            "specs/022-deterministic-runtime/spec.md"
        );
        assert_eq!(value["spec-content"], "# spec");
        assert_eq!(value["rule"]["statement"], "Criteria MUST be testable.");
        assert_eq!(value["loaded-rule-files"][0], "quality-cross.md");
        assert_eq!(value["disabled-rules"][0], "QUAL-TEST-001");
        assert_eq!(round_trip(&request), request);
        // With no rule disabled the request is the one sent before the field.
        let none = AssessSpecQualityRequest {
            disabled_rules: Vec::new(),
            ..request.clone()
        };
        assert!(
            serde_json::to_value(&none)
                .unwrap()
                .get("disabled-rules")
                .is_none(),
            "an empty list is sent"
        );

        let response = AssessSpecQualityResponse {
            passed: false,
            finding: Some(AssessSpecQualityFinding {
                severity: crate::schema::severity::RuleSeverity::Must,
                rule_id: "QUAL-CLARITY-001".into(),
                location: FindingLocation {
                    section: "Acceptance Criteria".into(),
                    line: 213,
                },
                message: "criterion 8 is not testable".into(),
            }),
            addressed_by: None,
        };
        let r_value: serde_json::Value = serde_json::to_value(&response).unwrap();
        assert_eq!(r_value["finding"]["rule-id"], "QUAL-CLARITY-001");
        assert_eq!(round_trip(&response), response);

        let passed = AssessSpecQualityResponse {
            passed: true,
            finding: None,
            addressed_by: None,
        };
        let p_value: serde_json::Value = serde_json::to_value(&passed).unwrap();
        assert!(!p_value.as_object().unwrap().contains_key("finding"));
        assert!(!p_value.as_object().unwrap().contains_key("addressed-by"));
        assert_eq!(round_trip(&passed), passed);

        // `addressed-by` is additive: a response without it parses, and one
        // with it carries the citation (spec 082).
        let cited: AssessSpecQualityResponse =
            serde_json::from_str(r#"{"passed":true,"addressed-by":"plan.md#Observability"}"#)
                .unwrap();
        assert_eq!(cited.addressed_by.as_deref(), Some("plan.md#Observability"));
        assert_eq!(round_trip(&cited), cited);
    }

    #[test]
    fn write_code_round_trip() {
        let request = WriteCodeRequest {
            constitution_excerpts_unexaminable: vec![],
            task: WriteCodeTask {
                number: "3".into(),
                heading: "Implement read-spec primitive".into(),
                subtasks: vec!["Parse frontmatter".into()],
            },
            plan_relevant_files: vec![PlanRelevantFile {
                path: "runtime/src/primitives/read_spec.rs".into(),
                content: Some(String::new()),
            }],
            gitignore_unchecked: vec![],
            write_boundary: vec![
                "runtime/**".into(),
                "specs/022-deterministic-runtime/**".into(),
            ],
            constitution_excerpts: vec!["§runtime-boundary…".into()],
            task_unexaminable: None,
            content_form: None,
        };
        let value: serde_json::Value = serde_json::to_value(&request).unwrap();
        assert_eq!(value["write-boundary"][0], "runtime/**");
        assert_eq!(
            value["plan-relevant-files"][0]["path"],
            "runtime/src/primitives/read_spec.rs"
        );
        assert_eq!(round_trip(&request), request);

        let response = WriteCodeResponse {
            edits: vec![
                WriteCodeEdit {
                    path: "runtime/src/primitives/read_spec.rs".into(),
                    action: WriteCodeAction::Create,
                    content: Some("// stub".into()),
                    patch: None,
                },
                WriteCodeEdit {
                    path: "runtime/src/primitives/mod.rs".into(),
                    action: WriteCodeAction::Edit,
                    content: None,
                    patch: Some("--- a/...\n+++ b/...".into()),
                },
            ],
            summary: "Implemented read-spec primitive".into(),
        };
        let r_value: serde_json::Value = serde_json::to_value(&response).unwrap();
        assert_eq!(r_value["edits"][0]["action"], "create");
        assert_eq!(r_value["edits"][1]["action"], "edit");
        assert_eq!(round_trip(&response), response);
    }

    #[test]
    fn validate_response_rejects_missing_required_field() {
        use super::{ValidationError, validate_response};
        let response = serde_json::json!({
            // `passed` is required by AssessSpecQualityResponse — leave it out
            "finding": {
                "severity": "must",
                "rule-id": "QUAL-CLARITY-001",
                "location": { "section": "Foo", "line": 1 },
                "message": "..."
            }
        });
        let err = validate_response("assessSpecQuality", &response).unwrap_err();
        match err {
            ValidationError::Schema { identifier, source } => {
                assert_eq!(identifier, "assessSpecQuality");
                assert!(source.to_string().contains("passed"));
            }
            other => panic!("expected Schema, got {other:?}"),
        }
    }

    #[test]
    fn validate_response_rejects_unexpected_enum_value() {
        use super::{ValidationError, validate_response};
        let response = serde_json::json!({
            "edits": [
                {
                    "path": "runtime/src/foo.rs",
                    "action": "rename",
                    "content": null,
                    "patch": null
                }
            ],
            "summary": "rename a file"
        });
        let err = validate_response("writeCode", &response).unwrap_err();
        match err {
            ValidationError::Schema { identifier, source } => {
                assert_eq!(identifier, "writeCode");
                assert!(
                    source.to_string().contains("rename") || source.to_string().contains("variant")
                );
            }
            other => panic!("expected Schema, got {other:?}"),
        }
    }

    #[test]
    fn validate_response_rejects_create_edit_without_content() {
        use super::{ValidationError, validate_response};
        let response = serde_json::json!({
            "edits": [ { "path": "runtime/src/foo.rs", "action": "create" } ],
            "summary": "create a file"
        });
        let err = validate_response("writeCode", &response).unwrap_err();
        assert!(
            matches!(&err, ValidationError::EditContent { action, .. } if action == "create"),
            "expected EditContent(create), got {err:?}"
        );
    }

    #[test]
    fn validate_response_rejects_edit_without_patch_or_content() {
        use super::{ValidationError, validate_response};
        let response = serde_json::json!({
            "edits": [ { "path": "runtime/src/foo.rs", "action": "edit" } ],
            "summary": "edit a file"
        });
        let err = validate_response("writeCode", &response).unwrap_err();
        assert!(
            matches!(&err, ValidationError::EditContent { action, .. } if action == "edit"),
            "expected EditContent(edit), got {err:?}"
        );
    }

    #[test]
    fn validate_response_accepts_well_formed_payload() {
        use super::validate_response;
        let response = serde_json::json!({
            "passed": true
        });
        validate_response("assessSpecQuality", &response).unwrap();
    }

    #[test]
    fn validate_response_rejects_unknown_extension() {
        use super::{ValidationError, validate_response};
        let response = serde_json::json!({});
        let err = validate_response("notAnExtension", &response).unwrap_err();
        assert!(matches!(err, ValidationError::UnknownExtension(_)));
    }

    #[test]
    fn write_code_boundary_rejects_out_of_boundary_path() {
        use super::{ValidationError, validate_write_code_boundary};
        let response = WriteCodeResponse {
            edits: vec![WriteCodeEdit {
                path: "framework/constitution.md".into(),
                action: WriteCodeAction::Edit,
                content: Some("malicious".into()),
                patch: None,
            }],
            summary: "edit constitution".into(),
        };
        let boundary = vec![
            "runtime/**".into(),
            "specs/022-deterministic-runtime/**".into(),
        ];
        let err = validate_write_code_boundary(&response, &boundary).unwrap_err();
        // The pre-normalization message shape is preserved for clean paths
        // that simply match no pattern.
        assert!(err.to_string().contains("is not within"));
        match err {
            ValidationError::OutOfBoundary { path, .. } => {
                assert_eq!(path, "framework/constitution.md");
            }
            other => panic!("expected OutOfBoundary, got {other:?}"),
        }
    }

    /// One-edit `writeCode` response targeting `path`, for the boundary
    /// path-screening tests below.
    fn single_edit_response(path: &str) -> WriteCodeResponse {
        WriteCodeResponse {
            edits: vec![WriteCodeEdit {
                path: path.into(),
                action: WriteCodeAction::Edit,
                content: Some("x".into()),
                patch: None,
            }],
            summary: "edit".into(),
        }
    }

    #[test]
    fn write_code_boundary_rejects_dot_dot_traversal_inside_prefix() {
        // `runtime/../framework/x` starts with `runtime/`, so raw prefix
        // matching would accept it against `runtime/**` — the exact bypass
        // the write-boundary-path-normalization scenario closes.
        use super::{ValidationError, validate_write_code_boundary};
        let boundary = vec!["runtime/**".to_string()];
        let err = validate_write_code_boundary(
            &single_edit_response("runtime/../framework/x"),
            &boundary,
        )
        .unwrap_err();
        assert!(err.to_string().contains("traversal segment `..`"));
        match err {
            ValidationError::OutOfBoundary { path, .. } => {
                assert_eq!(path, "runtime/../framework/x");
            }
            other => panic!("expected OutOfBoundary, got {other:?}"),
        }
    }

    #[test]
    fn write_code_boundary_rejects_redundant_dot_segment() {
        // Lexically in-boundary but not clean — rejected rather than
        // normalized silently.
        use super::{ValidationError, validate_write_code_boundary};
        let boundary = vec!["runtime/**".to_string()];
        let err = validate_write_code_boundary(&single_edit_response("./runtime/x"), &boundary)
            .unwrap_err();
        assert!(err.to_string().contains("traversal segment `.`"));
        assert!(matches!(err, ValidationError::OutOfBoundary { .. }));
    }

    #[test]
    fn write_code_boundary_rejects_absolute_path() {
        use super::{ValidationError, validate_write_code_boundary};
        let boundary = vec!["runtime/**".to_string(), "**".to_string()];
        let err = validate_write_code_boundary(&single_edit_response("/etc/passwd"), &boundary)
            .unwrap_err();
        assert!(err.to_string().contains("is absolute"));
        assert!(matches!(err, ValidationError::OutOfBoundary { .. }));
    }

    #[test]
    fn write_code_boundary_rejects_windows_drive_and_empty_segments() {
        use super::validate_write_code_boundary;
        let boundary = vec!["runtime/**".to_string()];
        let drive = validate_write_code_boundary(&single_edit_response("C:/runtime/x"), &boundary)
            .unwrap_err();
        assert!(drive.to_string().contains("drive prefix `C:`"));
        let empty = validate_write_code_boundary(&single_edit_response("runtime//x"), &boundary)
            .unwrap_err();
        assert!(empty.to_string().contains("empty segment"));
    }

    #[test]
    fn write_code_boundary_rejects_backslash_traversal_segments() {
        // `runtime/a\..\..\x` starts with `runtime/` and its only
        // `/`-delimited tail segment (`a\..\..\x`) is not literally `..`,
        // so a `/`-only split would wave it through against `runtime/**` —
        // then `\` resolves as a separator on a Windows build
        // and the `..` components escape the boundary. Splitting on both
        // separators catches the traversal.
        use super::{ValidationError, validate_write_code_boundary};
        let boundary = vec!["runtime/**".to_string()];
        let err =
            validate_write_code_boundary(&single_edit_response("runtime/a\\..\\..\\x"), &boundary)
                .unwrap_err();
        assert!(err.to_string().contains("traversal segment `..`"));
        match err {
            ValidationError::OutOfBoundary { path, .. } => {
                assert_eq!(path, "runtime/a\\..\\..\\x");
            }
            other => panic!("expected OutOfBoundary, got {other:?}"),
        }
    }

    #[test]
    fn write_code_boundary_still_accepts_clean_in_boundary_path() {
        use super::validate_write_code_boundary;
        let boundary = vec!["runtime/**".to_string()];
        validate_write_code_boundary(&single_edit_response("runtime/src/foo.rs"), &boundary)
            .unwrap();
    }

    #[test]
    fn write_code_boundary_accepts_in_boundary_paths() {
        use super::validate_write_code_boundary;
        let response = WriteCodeResponse {
            edits: vec![
                WriteCodeEdit {
                    path: "runtime/src/foo.rs".into(),
                    action: WriteCodeAction::Create,
                    content: Some("// hi".into()),
                    patch: None,
                },
                WriteCodeEdit {
                    path: "specs/022-deterministic-runtime/tasks.md".into(),
                    action: WriteCodeAction::Edit,
                    content: Some("...".into()),
                    patch: None,
                },
            ],
            summary: "ok".into(),
        };
        let boundary = vec![
            "runtime/**".into(),
            "specs/022-deterministic-runtime/**".into(),
        ];
        validate_write_code_boundary(&response, &boundary).unwrap();
    }

    #[test]
    fn boundary_pattern_double_star_matches_descendants() {
        use super::matches_pattern;
        assert!(matches_pattern("runtime/src/foo.rs", "runtime/**"));
        assert!(matches_pattern("runtime", "runtime/**"));
        assert!(!matches_pattern("framework/foo.md", "runtime/**"));
    }

    #[test]
    fn boundary_pattern_single_star_matches_direct_children_only() {
        use super::matches_pattern;
        assert!(matches_pattern("runtime/foo.rs", "runtime/*"));
        assert!(!matches_pattern("runtime/src/foo.rs", "runtime/*"));
    }

    #[test]
    fn boundary_pattern_exact_match() {
        use super::matches_pattern;
        assert!(matches_pattern("runtime/Cargo.toml", "runtime/Cargo.toml"));
        assert!(!matches_pattern("runtime/Cargo.lock", "runtime/Cargo.toml"));
    }

    #[test]
    fn write_code_request_serializes_with_cache_anchor_field_order() {
        // Locks the §LLM extension points cache-anchor contract: the stable
        // prefix (constitution-excerpts, constitution-excerpts-unexaminable
        // when present, plan-relevant-files, write-boundary, and here the
        // unexaminable list is empty and so absent) must serialize
        // contiguously and front; the per-task variable
        // suffix must start at `task`, followed only by the optional
        // `task-unexaminable` and `content-form`, both unset here and so
        // absent. Hosts that drop a prompt-cache
        // breakpoint between `write-boundary` and `task` rely on this layout.
        let request = WriteCodeRequest {
            constitution_excerpts: vec!["a".into()],
            constitution_excerpts_unexaminable: vec![],
            plan_relevant_files: vec![PlanRelevantFile {
                path: "p".into(),
                content: Some("c".into()),
            }],
            gitignore_unchecked: vec![],
            write_boundary: vec!["runtime/**".into()],
            task: WriteCodeTask {
                number: "1".into(),
                heading: "h".into(),
                subtasks: vec![],
            },
            task_unexaminable: None,
            content_form: None,
        };
        let text = serde_json::to_string(&request).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            vec![
                "constitution-excerpts",
                "plan-relevant-files",
                "write-boundary",
                "task",
            ]
        );

        // `gitignore-unchecked`, when present, sits in the stable prefix
        // between `plan-relevant-files` and `write-boundary` (022 task 82).
        let flagged = WriteCodeRequest {
            gitignore_unchecked: vec!["no-work-tree".into()],
            ..request
        };
        let value = serde_json::to_value(&flagged).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            vec![
                "constitution-excerpts",
                "plan-relevant-files",
                "gitignore-unchecked",
                "write-boundary",
                "task",
            ]
        );
    }

    #[test]
    fn write_spec_body_round_trip() {
        let request = WriteSpecBodyRequest {
            template_path: "framework/templates/spec/spec.md".into(),
            template_content: Some("# {{ heading }}".into()),
            section: "Motivation".into(),
            feature_description: "Deterministic runtime".into(),
            existing_content: None,
            existing_path: None,
            fold_target: None,
            target_content: None,
            target_path: None,
            content_form: None,
        };
        let value: serde_json::Value = serde_json::to_value(&request).unwrap();
        assert_eq!(value["template-path"], "framework/templates/spec/spec.md");
        assert_eq!(value["feature-description"], "Deterministic runtime");
        assert!(!value.as_object().unwrap().contains_key("existing-content"));
        assert_eq!(round_trip(&request), request);

        let response = WriteSpecBodyResponse {
            content: "## Motivation\n\nA runtime…".into(),
            section: "Motivation".into(),
        };
        assert_eq!(round_trip(&response), response);
    }

    #[test]
    fn perform_review_round_trip() {
        let request = PerformReviewRequest {
            scope_files: vec![ReviewScopeFile {
                path: "runtime/src/main.rs".into(),
                content: Some("fn main() {}".into()),
            }],
            rule_files: vec![ReviewRuleFile {
                name: "security-backend.md".into(),
                content: Some("# Security".into()),
                path: None,
            }],
            pass: "security".into(),
            loaded_rule_files: vec![LoadedReviewRuleFile {
                name: "security-backend.md".into(),
                pass: "security".into(),
            }],
            disabled_rules: vec![],
            re_enabled: None,
            passes_run: vec!["security".into()],
            unexaminable: vec![],
            content_form: None,
        };
        let value: serde_json::Value = serde_json::to_value(&request).unwrap();
        // Cache-stable prefix leads: scope-files, then rule-files, then pass.
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            vec![
                "scope-files",
                "rule-files",
                "pass",
                "loaded-rule-files",
                "passes-run"
            ]
        );
        assert_eq!(value["scope-files"][0]["path"], "runtime/src/main.rs");
        assert_eq!(round_trip(&request), request);
        // A disabled rule is named beside the loaded files (spec 025, AC12).
        let disabled = PerformReviewRequest {
            disabled_rules: vec!["SEC-BE-014".into()],
            ..request.clone()
        };
        let value = serde_json::to_value(&disabled).unwrap();
        assert_eq!(value["disabled-rules"], serde_json::json!(["SEC-BE-014"]));
        assert_eq!(round_trip(&disabled), disabled);
        // A re-enabled rule file is named in every pass, after the disabled
        // rules (spec 025, AC23).
        let re_enabled = PerformReviewRequest {
            re_enabled: Some(crate::schema::primitives::ReEnabled {
                rule_files: vec!["security-backend.md".into()],
                paths: vec!["runtime/src/main.rs".into()],
                ..crate::schema::primitives::ReEnabled::default()
            }),
            ..disabled.clone()
        };
        let value = serde_json::to_value(&re_enabled).unwrap();
        assert_eq!(
            value["re-enabled"],
            serde_json::json!({
                "rules": [],
                "rule-files": ["security-backend.md"],
                "paths": ["runtime/src/main.rs"],
            })
        );
        assert_eq!(round_trip(&re_enabled), re_enabled);

        let response = PerformReviewResponse {
            findings: vec![ReviewFinding {
                site: None,
                rule: "SEC-BE-014".into(),
                severity: crate::schema::severity::ReviewSeverity::Must,
                file: "runtime/src/main.rs".into(),
                line_range: "1-1".into(),
                confidence: "high".into(),
                summary: String::new(),
                finding: String::new(),
                rule_text: String::new(),
                auto_fixable: false,
                suggested_fix: String::new(),
                disposition: crate::schema::primitives::Disposition::default(),
                decision_key: None,
            }],
            observations: vec![PassObservation {
                text: "perf: config re-read per call".into(),
                path: "runtime/src/schema/paths.rs".into(),
                contract_break: false,
                real_bug: false,
            }],
        };
        let r_value: serde_json::Value = serde_json::to_value(&response).unwrap();
        assert_eq!(r_value["findings"][0]["rule"], "SEC-BE-014");
        assert_eq!(r_value["findings"][0]["line-range"], "1-1");
        assert_eq!(
            r_value["observations"][0]["path"],
            "runtime/src/schema/paths.rs"
        );
        assert_eq!(round_trip(&response), response);
    }

    #[test]
    fn validate_response_accepts_perform_review_observations_and_defaults_them() {
        use super::validate_response;
        // A host that returns only `findings` still validates — the channel is
        // additive — but an `observations` array is accepted and typed.
        validate_response("performReview", &serde_json::json!({ "findings": [] })).unwrap();
        validate_response(
            "performReview",
            &serde_json::json!({
                "findings": [],
                "observations": [{ "text": "bug: retry loop has no ceiling" }]
            }),
        )
        .unwrap();
    }

    #[test]
    fn validate_response_accepts_perform_review_and_defaults_finding_extras() {
        use super::validate_response;
        // The 6 core fields the performReview contract names; the render extras
        // (summary / finding / rule-text / auto-fixable / suggested-fix) default.
        let response = serde_json::json!({
            "findings": [
                {
                    "rule": "SIM-001",
                    "severity": "should",
                    "file": "runtime/src/lib.rs",
                    "line-range": "10-20",
                    "confidence": "low"
                }
            ]
        });
        validate_response("performReview", &response).unwrap();
    }

    #[test]
    fn validate_response_rejects_malformed_perform_review() {
        use super::{ValidationError, validate_response};
        // `findings` must be an array of finding objects, not a bare string.
        let response = serde_json::json!({ "findings": "oops" });
        let err = validate_response("performReview", &response).unwrap_err();
        match err {
            ValidationError::Schema { identifier, .. } => assert_eq!(identifier, "performReview"),
            other => panic!("expected Schema, got {other:?}"),
        }
    }

    #[test]
    fn ask_clarify_question_round_trip() {
        let request = AskClarifyQuestionRequest {
            spec_path: "specs/022-deterministic-runtime/spec.md".into(),
            spec_content: Some("# spec".into()),
            question: ClarifyQuestion {
                text: "Should retries back off exponentially or linearly?".into(),
                section: Some("Open Questions".into()),
                scenario_path: None,
            },
            content_form: None,
        };
        let value: serde_json::Value = serde_json::to_value(&request).unwrap();
        // Typed field order: spec-path, spec-content, question.
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, vec!["spec-path", "spec-content", "question"]);
        assert_eq!(value["question"]["section"], "Open Questions");
        assert_eq!(round_trip(&request), request);

        // `section` is omitted, not null, when unattributed.
        let bare = AskClarifyQuestionRequest {
            question: ClarifyQuestion {
                text: "q".into(),
                section: None,
                scenario_path: None,
            },
            ..request
        };
        let b_value: serde_json::Value = serde_json::to_value(&bare).unwrap();
        assert!(
            !b_value["question"]
                .as_object()
                .unwrap()
                .contains_key("section")
        );

        let response = AskClarifyQuestionResponse {
            answer: "Exponential, capped at 60s.".into(),
        };
        assert_eq!(round_trip(&response), response);
    }

    #[test]
    fn route_inbox_item_round_trip() {
        let request = RouteInboxItemRequest {
            item_text: "Bug: retry loop never backs off".into(),
            routes: ["rule", "spec", "scenario", "chore", "discard"]
                .iter()
                .map(ToString::to_string)
                .collect(),
            available_specs: vec![RouteInboxSpec {
                feature: "021-webhook-delivery".into(),
                status: "done".into(),
            }],
            candidates: Vec::new(),
            unclaimed_paths: Vec::new(),
            unread_specs: Vec::new(),
        };
        let value: serde_json::Value = serde_json::to_value(&request).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            vec!["item-text", "routes", "available-specs"],
            "the groom path's payload stays byte-unchanged: empty candidates are omitted"
        );
        assert_eq!(
            value["available-specs"][0]["feature"],
            "021-webhook-delivery"
        );
        assert_eq!(round_trip(&request), request);

        // The specify path adds the derived candidates to the same point.
        let with_candidates = RouteInboxItemRequest {
            candidates: vec![crate::schema::primitives::RoutingCandidate {
                route: "scenario".into(),
                source: "runtime-work".into(),
                target: "022-deterministic-runtime".into(),
                path: "specs/022-deterministic-runtime".into(),
                status: "in-progress".into(),
                reopens: false,
                reason: "names the primitive `read-spec`".into(),
            }],
            ..request.clone()
        };
        let value: serde_json::Value = serde_json::to_value(&with_candidates).unwrap();
        assert_eq!(value["candidates"][0]["route"], "scenario");
        assert_eq!(round_trip(&with_candidates), with_candidates);

        let response = RouteInboxItemResponse {
            route: InboxRoute::Scenario,
            feature: Some("021-webhook-delivery".into()),
            reason: Some("Durable edge case.".into()),
        };
        let r_value: serde_json::Value = serde_json::to_value(&response).unwrap();
        assert_eq!(r_value["route"], "scenario");
        assert_eq!(round_trip(&response), response);
    }

    #[test]
    fn verify_criteria_round_trip() {
        let request = VerifyCriteriaRequest {
            spec_path: "specs/022-deterministic-runtime/spec.md".into(),
            spec_content: Some("# spec".into()),
            criteria: vec![
                VerifyCriterion {
                    index: 0,
                    text: "The walker completes.".into(),
                    checked: false,
                },
                VerifyCriterion {
                    index: 1,
                    text: "Out-of-boundary edits are rejected.".into(),
                    checked: true,
                },
            ],
            content_form: None,
        };
        let value: serde_json::Value = serde_json::to_value(&request).unwrap();
        // Typed field order: spec-path, spec-content, criteria.
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, vec!["spec-path", "spec-content", "criteria"]);
        assert_eq!(value["criteria"][0]["index"], 0);
        assert_eq!(value["criteria"][1]["checked"], true);
        assert_eq!(round_trip(&request), request);

        let response = VerifyCriteriaResponse {
            results: vec![
                VerifyCriterionResult {
                    index: 0,
                    met: true,
                    note: None,
                },
                VerifyCriterionResult {
                    index: 1,
                    met: false,
                    note: Some("boundary rejection has no covering test yet".into()),
                },
            ],
        };
        let r_value: serde_json::Value = serde_json::to_value(&response).unwrap();
        // `note` is omitted, not null, when absent.
        assert!(
            !r_value["results"][0]
                .as_object()
                .unwrap()
                .contains_key("note")
        );
        assert_eq!(r_value["results"][1]["met"], false);
        assert_eq!(round_trip(&response), response);
    }

    #[test]
    fn validate_response_accepts_minimal_verify_criteria_payload() {
        use super::validate_response;
        validate_response(
            "verifyCriteria",
            &serde_json::json!({ "results": [ { "index": 0, "met": true } ] }),
        )
        .unwrap();
        // An empty verdict list is well-formed (a template-state spec has
        // zero criteria).
        validate_response("verifyCriteria", &serde_json::json!({ "results": [] })).unwrap();
    }

    #[test]
    fn validate_response_rejects_malformed_verify_criteria() {
        use super::{ValidationError, validate_response};
        // A verdict missing the required `met` field is a schema mismatch.
        let err = validate_response(
            "verifyCriteria",
            &serde_json::json!({ "results": [ { "index": 0 } ] }),
        )
        .unwrap_err();
        match err {
            ValidationError::Schema { identifier, source } => {
                assert_eq!(identifier, "verifyCriteria");
                assert!(source.to_string().contains("met"));
            }
            other => panic!("expected Schema, got {other:?}"),
        }
    }

    #[test]
    fn route_fold_request_round_trips_with_its_source_scenarios() {
        let request = RouteFoldRequest {
            feature: "1234.1-widget-cache".into(),
            spec_path: None,
            spec_content: Some(
                "---\nstatus: in-progress\nfolds-into: 050-alpha\n---\n\n# staged\n".into(),
            ),
            scenarios: vec![FoldSourceScenario {
                slug: "eviction".into(),
                section: "Behavior".into(),
            }],
            fold_target: "050-alpha".into(),
            target_content: Some("---\nstatus: done\n---\n\n## Motivation\n".into()),
            target_path: None,
            target_status: "done".into(),
            target_sections: vec!["Motivation".into()],
            routes: vec!["body-edit".into(), "scenario".into()],
            content_form: None,
        };
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(value["feature"], "1234.1-widget-cache");
        assert_eq!(value["fold-target"], "050-alpha");
        assert_eq!(value["target-status"], "done");
        assert_eq!(value["scenarios"][0]["slug"], "eviction");
        assert_eq!(value["target-sections"][0], "Motivation");
        assert_eq!(round_trip(&request), request);
    }

    /// A spec carrying no scenarios omits the key entirely, so the common
    /// case is not padded with an empty array.
    #[test]
    fn route_fold_request_omits_empty_scenarios() {
        let request = RouteFoldRequest {
            feature: "1234.1-staged".into(),
            spec_path: None,
            spec_content: Some(String::new()),
            scenarios: vec![],
            fold_target: "050-alpha".into(),
            target_content: Some(String::new()),
            target_path: None,
            target_status: String::new(),
            target_sections: vec![],
            routes: vec!["body-edit".into(), "scenario".into()],
            content_form: None,
        };
        let value = serde_json::to_value(&request).unwrap();
        assert!(value.get("scenarios").is_none());
        assert!(value.get("target-sections").is_none());
    }

    #[test]
    fn route_fold_response_names_the_section_or_the_scenario() {
        let body_edit = RouteFoldResponse {
            route: FoldRoute::BodyEdit,
            section: Some("Behavior".into()),
            scenario: None,
            reason: Some("Extends the existing eviction rule.".into()),
        };
        let value = serde_json::to_value(&body_edit).unwrap();
        assert_eq!(value["route"], "body-edit");
        assert_eq!(value["section"], "Behavior");
        assert!(value.get("scenario").is_none());
        assert_eq!(round_trip(&body_edit), body_edit);

        let scenario = RouteFoldResponse {
            route: FoldRoute::Scenario,
            section: None,
            scenario: Some("widget-cache".into()),
            reason: None,
        };
        let value = serde_json::to_value(&scenario).unwrap();
        assert_eq!(value["route"], "scenario");
        assert_eq!(value["scenario"], "widget-cache");
        assert!(value.get("section").is_none());
    }

    /// The two vocabularies stay disjoint: a fold route is not an inbox
    /// route and vice versa, which is what keeps the inbox set closed.
    #[test]
    fn the_fold_and_inbox_route_vocabularies_do_not_overlap() {
        use super::validate_response;

        validate_response("routeFold", &serde_json::json!({ "route": "body-edit" })).unwrap();
        assert!(validate_response("routeFold", &serde_json::json!({ "route": "chore" })).is_err());
        assert!(
            validate_response(
                "routeInboxItem",
                &serde_json::json!({ "route": "body-edit" })
            )
            .is_err()
        );
    }

    #[test]
    fn route_fold_rejects_a_route_outside_its_vocabulary() {
        use super::{ValidationError, validate_response};

        let err =
            validate_response("routeFold", &serde_json::json!({ "route": "rewrite" })).unwrap_err();
        match err {
            ValidationError::Schema { identifier, .. } => assert_eq!(identifier, "routeFold"),
            other => panic!("expected schema mismatch, got {other:?}"),
        }
    }

    /// A `registerService` response carries the alias, repo and path the
    /// walk passes on, the description optional; one lacking a required field
    /// is a schema mismatch, so no partial entry reaches the write.
    #[test]
    fn register_service_response_requires_alias_repo_and_path() {
        use super::{RegisterServiceResponse, ValidationError, validate_response};

        let full = serde_json::json!({
            "alias": "api", "repo": "https://h/o/api", "path": "../api", "description": "x"
        });
        validate_response("registerService", &full).unwrap();
        let parsed: RegisterServiceResponse = serde_json::from_value(full).unwrap();
        assert_eq!(parsed.description.as_deref(), Some("x"));
        validate_response(
            "registerService",
            &serde_json::json!({ "alias": "api", "repo": "https://h/o/api", "path": "../api" }),
        )
        .unwrap();
        for missing in ["alias", "repo", "path"] {
            let mut body = serde_json::json!({
                "alias": "api", "repo": "https://h/o/api", "path": "../api"
            });
            body.as_object_mut().unwrap().remove(missing);
            match validate_response("registerService", &body).unwrap_err() {
                ValidationError::Schema { identifier, .. } => {
                    assert_eq!(identifier, "registerService");
                }
                other => panic!("{missing}: expected schema mismatch, got {other:?}"),
            }
        }
    }

    /// A field the walk was not given is absent from the request rather than
    /// sent empty, so a host never reads an unset field as an empty answer.
    #[test]
    fn register_service_request_omits_unsupplied_fields() {
        use super::{RegisterServiceRequest, RegisteredService};

        let request = RegisterServiceRequest {
            alias: Some("api".into()),
            repo: None,
            path: None,
            description: None,
            missing: vec!["repo".into(), "path".into(), "description".into()],
            registered: vec![RegisteredService {
                alias: "web".into(),
                repo: "https://h/o/web".into(),
            }],
        };
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "alias": "api",
                "missing": ["repo", "path", "description"],
                "registered": [{ "alias": "web", "repo": "https://h/o/web" }]
            })
        );

        // The same for an `alias` the walk was not given.
        let request = RegisterServiceRequest {
            alias: None,
            repo: Some("https://h/o/api".into()),
            path: None,
            description: None,
            missing: vec!["alias".into(), "path".into(), "description".into()],
            registered: vec![],
        };
        assert_eq!(
            serde_json::to_value(&request).unwrap(),
            serde_json::json!({
                "repo": "https://h/o/api",
                "missing": ["alias", "path", "description"],
                "registered": []
            })
        );
    }

    #[test]
    fn validate_response_accepts_minimal_clarify_and_route_payloads() {
        use super::validate_response;
        validate_response(
            "askClarifyQuestion",
            &serde_json::json!({ "answer": "Use exponential backoff." }),
        )
        .unwrap();
        // `feature` and `reason` are optional on a route decision.
        validate_response("routeInboxItem", &serde_json::json!({ "route": "chore" })).unwrap();
    }

    #[test]
    fn validate_response_rejects_unknown_inbox_route() {
        use super::{ValidationError, validate_response};
        // The route vocabulary is closed — a value outside the decision
        // tree's leaves is a schema mismatch, not a silent passthrough.
        let err = validate_response("routeInboxItem", &serde_json::json!({ "route": "shrug" }))
            .unwrap_err();
        match err {
            ValidationError::Schema { identifier, .. } => assert_eq!(identifier, "routeInboxItem"),
            other => panic!("expected Schema, got {other:?}"),
        }
    }
}

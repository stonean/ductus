//! Procedure walker and JSON-over-stdio protocol I/O.
//!
//! [`Walker`] is the synchronous engine that consumes a parsed
//! [`Procedure`] step by step. For each step it either:
//!
//! - Dispatches to a primitive's pure-Rust function, merges its structured
//!   result into the walker context (so a later step's payload builder or a
//!   later primitive can read prior results), and emits a `progress`
//!   envelope (`Step::Primitive`). See [`Walker::merge_primitive_result`]
//!   for the merge policy.
//! - Emits an `llm-request` envelope and reads a matching
//!   `llm-response` from stdin (`Step::Extension`). An `assessSpecQuality`
//!   step emits one per loaded, judged rule of its tier whose stored verdict
//!   is not current, each carrying one rule (spec 060; `payload::load_rules`
//!   drops a disabled rule, `split_reused` a current one), and an `askClarifyQuestion` step one per open question;
//!   every other extension step emits exactly one.
//! - Blocks on a confirmation gate: emits a `gate-confirm` envelope and
//!   reads a `gate-response` back. A denied gate is a clean `complete`
//!   (per §partial-failure-semantics), never an error.
//! - Otherwise no-op (`Step::Prose`).
//!
//! # Gate convention
//!
//! Two step shapes gate, and step type decides which rule applies:
//!
//! - A `Step::Primitive` whose name is `gate-confirm` IS a blocking gate
//!   by virtue of the primitive — phrase or no phrase (prune.md step 7's
//!   shape). The walker emits the `gate-confirm` envelope itself and
//!   awaits the `gate-response`; it does not dispatch through
//!   [`dispatch_primitive`].
//! - A `Step::Prose` whose text contains the phrase "ask the user to
//!   approve" (case-insensitive, [`GATE_TRIGGER`]) is a fallback gate for
//!   procedures that gate without the primitive.
//!
//! Dispatch wins over the phrase: a non-gate `Step::Primitive` or a
//! `Step::Extension` whose prose happens to contain the phrase dispatches
//! normally — a step is never silently converted into a gate that drops
//! its primitive or extension dispatch.
//!
//! A confirmed gate binds `apply: true` into the arguments of every primitive
//! dispatched after it, because a gate is what authorizes the writes that
//! follow. A primitive with an `apply` argument previews before the gate and
//! writes after it, so the step after prune.md's gate performs the reduction
//! the operator confirmed. The binding is an argument, never a context key,
//! so no extension payload carries it. `/clarify`'s step-3 confirmation, which
//! a `set-status` step asks rather than a gate step, binds none: it authorizes
//! the revert alone. A denied gate ends the walk.
//!
//! # Stops
//!
//! A primitive's domain outcome is merged and the walk goes on, but these
//! stops end it with a clean `complete` whose result carries `halted`
//! (`{step, primitive}`) beside fields of their own: a blocked
//! `check-review-gate`, an unchecked box at `/implement`'s step 9, read
//! before `/implement`'s step 1 a spec that is `draft`, `clarified` or
//! `done`, which step 4 stops on, a `/clarify` branch that stops after its
//! step 6, and a lint at `/clarify`'s step 11 that is not clean. Under
//! `/implement`, `/clarify` and `/plan` each `set-status` step binds its own
//! transition, under `/clarify`, `/plan`, `/specify` and `/log` each
//! `lint-markdown` step the file it lints, none of which a session seeds, and
//! a `/clarify` walk dispatches only the steps its branch and target walk.
//! The module [`stops`] states the rules (022 tasks 66, 67, 69, 70 and 71).
//!
//! At the end of the procedure the walker emits `complete`. Operational
//! errors halt the walk and emit an `error` envelope before returning.
//! Step ordering and message emission are deterministic given the same
//! procedure + inputs. While suspended awaiting an `llm-response` or
//! `gate-response`, any other inbound line — a wrong-type envelope, a
//! response with a mismatched request-id, malformed JSON, or a blank
//! keepalive — is logged to stderr and skipped, and the walker keeps
//! waiting (data-model §JSON-over-stdio ignore-and-continue rule). Only
//! stdin EOF while awaiting a response is an operational error.

#![allow(clippy::module_name_repetitions)]

mod analyze_tally;
pub mod payload;
mod stops;

use std::collections::HashSet;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::io::{read_envelope, warn, write_envelope};
use crate::primitives;
use crate::primitives::rule_verdicts::Currency;
use crate::schema::config_keys::display_text;
use crate::schema::extensions::{
    self, AssessSpecQualityRule, PerformReviewResponse, ValidationError, VerifyCriteriaResponse,
    WriteCodeResponse,
};
use crate::schema::primitives::{
    AppendInboxArgs, AppendQuestionArgs, AppendTaskArgs, ApplyManifestArgs,
    BackfillSectionDigestArgs, BriefReReadArgs, CheckArtifactSizeArgs, CheckArtifactsArgs,
    CheckAuditRecordsArgs, CheckCommandFlagsArgs, CheckCorpusLinksArgs, CheckDeparturesArgs,
    CheckOrphanedReferencesArgs, CheckOwedWorkArgs, CheckPrescriptionsArgs,
    CheckPromotionCoverageArgs, CheckReviewGateArgs, CheckRuleIdsArgs, CheckStepReferencesArgs,
    CheckStuckArgs, CheckUnfoldedSpecsArgs, CheckUnreviewedCodeArgs, ComputeReviewScopeArgs,
    CreateFeatureArgs, CreatePlanArtifactsArgs, CreateScenarioArgs, DashboardArgs,
    DeriveBoundaryArgs, DeriveDependenciesArgs, DeriveReferencesArgs, DeriveRoutingCandidatesArgs,
    DiffCrossSpecArgs, DiscoverRuleFilesArgs, EnforceManifestArgs, ExtractArchiveArgs,
    FetchArchiveArgs, FindingTier, InvalidateReviewArgs, LabelCriteriaArgs, LintMarkdownArgs,
    MarkCriterionArgs, MarkTaskArgs, MeasureReopeningsArgs, MergeManagedBlockArgs,
    MergePermissionsArgs, MergeStatusHookArgs, MigrateSessionFileArgs, ProcessDecisionsArgs,
    ProcessWaiversArgs, PrunePlanArgs, PruneProjectArgs, PruneReviewArgs, PruneTasksArgs,
    ReadDeprecationLabelsArgs, ReadReReadArgs, ReadSectionArgs, ReadSpecArgs, ReadTasksArgs,
    RegisterServiceArgs, RelocateAuditRecordsArgs, RemoveInboxItemArgs, RenderHelpArgs,
    RenderStatusArgs, ResolveAnchorArgs, ResolveConstitutionsArgs, ResolveFeatureArgs,
    ResolveReferencesArgs, ResolveSessionArgs, RetargetSessionsArgs, RetireFeatureArgs,
    RewriteDecisionArgs, RewriteSpecLinksArgs, RuleVerdict, RunGeneratorArgs, SetStatusArgs,
    StartFixRoundsArgs, TraverseDepsArgs, ValidateFrontmatterArgs, WriteAnalysisArgs,
    WriteReviewArgs, WriteSessionArgs,
};
use crate::schema::procedure::{Procedure, Step, StepNumber};
use crate::schema::protocol::{ErrorLocation, ProtocolMessage};
use crate::schema::severity::RuleSeverity;

const GATE_TRIGGER: &str = "ask the user to approve";

/// The extension point `/analyze` steps 11 and 12 ask per rule through.
const ASSESS_SPEC_QUALITY: &str = "assessSpecQuality";

/// The extension point `/clarify` step 6 asks per open question through.
const ASK_CLARIFY_QUESTION: &str = "askClarifyQuestion";
/// `/link`'s registration step, whose response the walk writes through
/// [`REGISTER_SERVICE_PRIMITIVE`].
const REGISTER_SERVICE: &str = "registerService";
/// The primitive that makes `/link`'s registration write.
const REGISTER_SERVICE_PRIMITIVE: &str = "register-service";

/// One run of the walker. The caller owns the procedure, repo path, and
/// reader/writer streams; the walker borrows them for its lifetime.
pub struct Walker<'a, R: BufRead, W: Write> {
    procedure: &'a Procedure,
    repo: PathBuf,
    context: Map<String, Value>,
    /// Keys present in `context` at construction — the session-seeded
    /// bindings (e.g. `feature`, `write-boundary`). A primitive result may
    /// never overwrite one of these; see [`Walker::merge_primitive_result`].
    seeded_keys: HashSet<String>,
    reader: &'a mut R,
    writer: &'a mut W,
    request_counter: u64,
    /// The tier counts an `/analyze` walk's detection steps produce, bound to
    /// its `write-analysis` step; `None` for every other command.
    analyze_tally: Option<analyze_tally::AnalyzeTally>,
    /// The rules `assessSpecQuality` steps ask about, loaded from
    /// `rule-files` at the walk's first such step; `None` until then.
    rules: Option<payload::LoadedRules>,
    /// Whether a gate has been confirmed. Every primitive dispatched after it
    /// is bound `apply: true` — in its arguments, never the context, so an
    /// extension payload built from the context does not carry it.
    gate_confirmed: bool,
    /// The command file's repo-relative path, `/`-separated: the `file` of an
    /// error's location ([`ErrorLocation`] says a payload path is repo-relative).
    command_file: String,
    /// A `/clarify` walk's target and branch ([`stops`]); `None` for every
    /// other command.
    clarify: Option<ClarifyWalk>,
    /// The inbox file the walk's last `append-inbox` result says it wrote,
    /// which `/log`'s lint step lints (022 task 71); `None` until one has.
    inbox_written: Option<String>,
}

/// What a `/clarify` walk knows of its branches (022 task 69; [`stops`]).
struct ClarifyWalk {
    /// Whether the session targets a scenario, which walks steps 1, 6 and 14.
    scenario_targeted: bool,
    /// The branch step 2 took, with that step's label; `None` until its
    /// `read-spec` result names one. A branch that stops holds its message
    /// under the project's namespace.
    branch: Option<(stops::ClarifyBranch, String)>,
}

/// Whether a walk's session targets a scenario: it names a non-empty
/// `scenario`.
fn scenario_targeted(context: &Map<String, Value>) -> bool {
    context
        .get("scenario")
        .and_then(Value::as_str)
        .is_some_and(|slug| !slug.is_empty())
}

/// Top-level outcome of [`Walker::run`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalkOutcome {
    /// Walker emitted `complete` and exited cleanly.
    Complete,
    /// Walker emitted `error` and halted.
    Errored {
        /// Machine-readable error code.
        code: String,
        /// Human-readable description.
        message: String,
    },
}

impl<'a, R: BufRead, W: Write> Walker<'a, R, W> {
    /// Build a walker against `procedure`, rooted at `repo`. `context`
    /// carries CLI-supplied bindings (e.g., `feature`) that primitives
    /// deserialize their args from. An `/analyze` walk also binds the list
    /// seeds a session cannot carry (see [`derive_analyze_seeds`]).
    ///
    /// # Errors
    ///
    /// A project config that cannot be read or parsed, or whose
    /// `[paths] specs-root` is invalid, when an `/analyze` walk derives its
    /// seeds, as the error names the file.
    pub fn new(
        procedure: &'a Procedure,
        repo: PathBuf,
        mut context: Map<String, Value>,
        reader: &'a mut R,
        writer: &'a mut W,
    ) -> primitives::Result<Self> {
        let analyze = procedure.command == "analyze";
        if analyze {
            derive_analyze_seeds(&mut context, &repo)?;
        }
        let seeded_keys = context.keys().cloned().collect();
        let clarify = (procedure.command == "clarify").then(|| ClarifyWalk {
            scenario_targeted: scenario_targeted(&context),
            branch: None,
        });
        Ok(Self {
            procedure,
            repo,
            context,
            seeded_keys,
            reader,
            writer,
            request_counter: 0,
            analyze_tally: analyze.then(analyze_tally::AnalyzeTally::new),
            rules: None,
            gate_confirmed: false,
            command_file: format!("framework/commands/{}.md", procedure.command),
            clarify,
            inbox_written: None,
        })
    }

    /// Name the command file the procedure was parsed from, repo-relative with
    /// `/` separators, which an error's location carries. Without it the file is
    /// `framework/commands/{command}.md`, the first place `ductus exec` looks.
    #[must_use]
    pub fn with_command_file(mut self, file: impl Into<String>) -> Self {
        self.command_file = file.into();
        self
    }

    /// Walk the procedure to completion. Emits envelopes as a side effect.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if writing to `writer` fails or reading from
    /// `reader` fails. Operational errors from primitives are surfaced as
    /// `error` envelopes (not propagated as I/O errors); the walker
    /// returns `Ok(WalkOutcome::Errored)` in that case.
    pub fn run(&mut self) -> std::io::Result<WalkOutcome> {
        if let Some(outcome) = self.stop_before_any_step()? {
            return Ok(outcome);
        }
        let procedure = self.procedure;
        for step in &procedure.steps {
            if let Some(outcome) = self.handle_step(step)? {
                return Ok(outcome);
            }
        }
        self.emit_complete()?;
        Ok(WalkOutcome::Complete)
    }

    fn handle_step(&mut self, step: &Step) -> std::io::Result<Option<WalkOutcome>> {
        // A `/clarify` walk dispatches only the steps its target and branch
        // walk, and binds each `set-status` step's own transition (022 task
        // 69; [`stops`]).
        let mut bound = None;
        let mut lint_paths = None;
        // A `/fold` walk's body edit is the body-edit route's alone (022 task
        // 75; [`stops`]).
        if let Some(reason) = stops::fold_skip(&self.procedure.command, step, &self.context) {
            return self.skip_step(step, reason);
        }
        if let Some(walk) = &self.clarify {
            let branch = walk.branch.as_ref().map(|(branch, ..)| branch);
            match stops::clarify_step(walk.scenario_targeted, branch, step) {
                stops::ClarifyStep::Walk => {}
                stops::ClarifyStep::Skip(reason) => return self.skip_step(step, reason),
                stops::ClarifyStep::Revert { from, questions } => {
                    if let Some(outcome) = self.ask_to_revert(step, from, questions)? {
                        return Ok(Some(outcome));
                    }
                    bound = Some(stops::StatusStep::Bind { from, to: "draft" });
                }
                stops::ClarifyStep::Advance => {
                    bound = Some(stops::StatusStep::Bind {
                        from: "draft",
                        to: "clarified",
                    });
                }
                stops::ClarifyStep::Lint(subject) => lint_paths = self.lint_subject(subject),
            }
        } else if let Step::Primitive { name, .. } = step {
            // Another command's `lint-markdown` and `set-status` steps bind
            // what their prose names, which a session never seeds (022 task
            // 71; [`stops`]).
            if name == "lint-markdown"
                && let Some(subject) = stops::lint_subject(&self.procedure.command)
            {
                lint_paths = self.lint_subject(subject);
            }
            if name == "set-status" {
                bound = stops::command_transition(&self.procedure.command);
            }
        }
        // Gate convention (see the module docs): a `gate-confirm` primitive
        // step blocks by virtue of the primitive; the prose phrase trigger
        // is a fallback for steps with no dispatch. Primitive/extension
        // dispatch wins over the phrase, so a dispatching step is never
        // silently converted into a gate.
        match step {
            Step::Primitive {
                number,
                name,
                prose,
                location,
            } => {
                if name == "gate-confirm" {
                    return self.handle_gate(number, prose);
                }
                self.handle_primitive(number, name, prose, *location, bound, lint_paths)
            }
            Step::Extension {
                number,
                identifier,
                prose,
                location,
            } => self.handle_extension(number, identifier, prose, *location),
            Step::Prose { number, text, .. } => {
                if text.to_lowercase().contains(GATE_TRIGGER) {
                    return self.handle_gate(number, text);
                }
                Ok(None)
            }
        }
    }

    /// Take a primitive's result into the walk: read a file-form result's
    /// lists back from its list file, before the tally and the merge, so no
    /// step sees a list as empty and no later result's `lists-file` replaces
    /// this one's unread (spec 080). A list file that cannot be read halts
    /// the walk with its error, merging nothing. Given the prose of the step
    /// that dispatched it, a result that is a domain stop ([`stops`]) ends
    /// the walk once merged, with a clean `complete` naming the step.
    fn take_result(
        &mut self,
        name: &str,
        mut result: Value,
        location: crate::schema::procedure::SourceRange,
        step_label: &str,
        stop_prose: Option<&str>,
    ) -> std::io::Result<Option<WalkOutcome>> {
        let restored = match payload::restore_lists(name, &mut result, &self.repo) {
            Ok(restored) => restored,
            Err(err) => {
                let code = err.code().to_string();
                let message = err.to_string();
                self.emit_error(
                    code.clone(),
                    message.clone(),
                    Some(self.error_location(location)),
                )?;
                return Ok(Some(WalkOutcome::Errored { code, message }));
            }
        };
        let keys: Vec<String> = result
            .as_object()
            .map(|map| map.keys().cloned().collect())
            .unwrap_or_default();
        if let Some(tally) = &mut self.analyze_tally {
            tally.record_primitive(name, &result, &self.context);
        }
        for line in session_report_lines(name, &result) {
            self.emit_progress(line, Some(step_label.to_owned()), Some(name.into()))?;
        }
        for line in refused_tick_lines(name, &result) {
            self.emit_progress(line, Some(step_label.to_owned()), Some(name.into()))?;
        }
        // The inbox an `append-inbox` result names, which a seeded `path`
        // would keep out of the merged context, is the file `/log`'s lint
        // step lints (022 task 71).
        if name == "append-inbox"
            && let Some(path) = result.get("path").and_then(Value::as_str)
        {
            self.inbox_written = Some(path.to_string());
        }
        // A feature-targeted `/clarify` walk takes its branch from step 2's
        // `read-spec` result itself, never the merged context, whose seeded
        // keys a result never replaces (022 task 69).
        if name == "read-spec"
            && self
                .clarify
                .as_ref()
                .is_some_and(|walk| !walk.scenario_targeted)
        {
            let feature = self
                .context
                .get("feature")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let branch = match stops::clarify_branch_of(&result, feature) {
                // A branch that stops names commands under the project's
                // namespace, read here, so a config that cannot be read halts
                // the walk before step 6 asks anything (`CFG-ENV-008`).
                Some(stops::ClarifyBranch::Stop { status, message }) => {
                    match self.project_namespace(location)? {
                        Ok(project) => Some(stops::ClarifyBranch::Stop {
                            status,
                            message: message.replace("{project}", &project),
                        }),
                        Err(outcome) => return Ok(Some(outcome)),
                    }
                }
                other => other,
            };
            if let Some(walk) = &mut self.clarify {
                walk.branch = branch.map(|branch| (branch, step_label.to_owned()));
            }
        }
        let stop = stop_prose.and_then(|prose| stops::domain_stop(name, prose, &result));
        self.merge_primitive_result(name, result);
        self.note_restored_lists(&keys, &restored);
        let Some(fields) = stop else {
            return Ok(None);
        };
        self.emit_progress(
            format!("`{name}` stops the walk"),
            Some(step_label.to_owned()),
            Some(name.into()),
        )?;
        self.emit_halted(step_label, name, fields)
    }

    /// The location of an error raised at the step `location` spans, in the
    /// command file the walk read.
    fn error_location(&self, location: crate::schema::procedure::SourceRange) -> ErrorLocation {
        ErrorLocation {
            file: self.command_file.clone(),
            line: location.start_line,
            col: location.start_col,
        }
    }

    /// End the walk with a clean `complete` whose result carries `halted`,
    /// naming the step and its primitive, beside `fields` ([`stops`]).
    fn emit_halted(
        &mut self,
        step_label: &str,
        name: &str,
        fields: Map<String, Value>,
    ) -> std::io::Result<Option<WalkOutcome>> {
        let mut halted = Map::new();
        halted.insert(
            "halted".into(),
            serde_json::json!({ "step": step_label, "primitive": name }),
        );
        halted.extend(fields);
        self.emit_complete_with(Value::Object(halted))?;
        Ok(Some(WalkOutcome::Complete))
    }

    /// `/implement`'s step 4 stop, read before step 1: a spec that is
    /// `draft`, `clarified` or `done` ends the walk at the step whose prose
    /// carries [`stops::STOP_BEFORE_TASKS`], with its `status` and the step's
    /// `message`, and nothing is dispatched. Read here rather than at step 4,
    /// so a spec with no `tasks.md` stops too instead of failing step 1's
    /// `read-tasks` (022 task 67). A status that cannot be read, or one step 4
    /// walks past, leaves the walk to run its steps.
    fn stop_before_any_step(&mut self) -> std::io::Result<Option<WalkOutcome>> {
        if self.procedure.command != "implement" {
            return Ok(None);
        }
        let Some((label, name, location)) =
            self.procedure.steps.iter().find_map(|step| match step {
                Step::Primitive {
                    number,
                    name,
                    prose,
                    location,
                } if prose.to_lowercase().contains(stops::STOP_BEFORE_TASKS) => {
                    Some((format_step_number(number), name.clone(), *location))
                }
                _ => None,
            })
        else {
            return Ok(None);
        };
        let Some(status) = stops::spec_status(&self.repo, &self.context) else {
            return Ok(None);
        };
        let feature = self
            .context
            .get("feature")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let Some(message) = stops::step_four_message(&status, feature) else {
            return Ok(None);
        };
        let project = match self.project_namespace(location)? {
            Ok(project) => project,
            Err(outcome) => return Ok(Some(outcome)),
        };
        self.emit_progress(
            format!("the spec is `{status}`: step {label} stops the walk before any step runs"),
            Some(label.clone()),
            Some(name.clone()),
        )?;
        let mut fields = Map::new();
        fields.insert("status".into(), Value::String(status));
        fields.insert(
            "message".into(),
            Value::String(message.replace("{project}", &project)),
        );
        self.emit_halted(&label, &name, fields)
    }

    /// The namespace a stop's message names commands under, as
    /// `check-review-gate`'s do: the config's `[host] project`. A config that
    /// cannot be read halts the walk with an error located at the step
    /// `location` spans, naming the file (`CFG-ENV-008`).
    fn project_namespace(
        &mut self,
        location: crate::schema::procedure::SourceRange,
    ) -> std::io::Result<Result<String, WalkOutcome>> {
        match crate::host::Host::load(&self.repo) {
            Ok(host) => Ok(Ok(host.project)),
            Err(err) => {
                let code = "config-unreadable".to_string();
                let message = err.to_string();
                self.emit_error(
                    code.clone(),
                    message.clone(),
                    Some(self.error_location(location)),
                )?;
                Ok(Err(WalkOutcome::Errored { code, message }))
            }
        }
    }

    /// Pass over a step a `/clarify` walk does not walk, saying why: a
    /// dispatching step and a gate name what is not done, and a plain prose
    /// step, which does nothing under the walker, passes silently (022 task
    /// 69).
    fn skip_step(&mut self, step: &Step, reason: &str) -> std::io::Result<Option<WalkOutcome>> {
        let (number, message, primitive) = match step {
            Step::Primitive { number, name, .. } => (
                number,
                format!("skipping `{name}`: {reason}"),
                Some(name.clone()),
            ),
            Step::Extension {
                number, identifier, ..
            } => (number, format!("skipping `{identifier}`: {reason}"), None),
            Step::Prose { number, text, .. } => {
                if !text.to_lowercase().contains(GATE_TRIGGER) {
                    return Ok(None);
                }
                (number, format!("skipping the gate: {reason}"), None)
            }
        };
        self.emit_progress(message, Some(format_step_number(number)), primitive)?;
        Ok(None)
    }

    /// `/clarify`'s step 3 on the recovery branch: say why, then ask, as the
    /// step says, before its `set-status` reverts the spec from `from` to
    /// `draft`. A denial ends the walk as a denied gate does, having written
    /// nothing. A confirmation binds no `apply`, so the walk after the revert
    /// is the one a `draft` spec takes (022 task 69).
    fn ask_to_revert(
        &mut self,
        step: &Step,
        from: &str,
        questions: u64,
    ) -> std::io::Result<Option<WalkOutcome>> {
        let (number, prose) = match step {
            Step::Primitive { number, prose, .. } | Step::Extension { number, prose, .. } => {
                (number, prose.as_str())
            }
            Step::Prose { number, text, .. } => (number, text.as_str()),
        };
        self.emit_progress(
            format!(
                "the spec is `{from}` with {questions} open question(s) in its body: step {} \
                 asks to revert it to `draft`",
                format_step_number(number)
            ),
            Some(format_step_number(number)),
            Some("set-status".into()),
        )?;
        let (gate, confirmed) = self.ask_gate(number, prose)?;
        if confirmed {
            return Ok(None);
        }
        self.deny_gate(&gate)
    }

    /// The `paths` a `lint-markdown` step binds: the file, or the glob, its
    /// `subject` names (022 tasks 70 and 71). `None` when it cannot be
    /// resolved, which leaves the step to dispatch unbound.
    fn lint_subject(&self, subject: stops::LintSubject) -> Option<Vec<String>> {
        let file = match subject {
            stops::LintSubject::Spec => stops::targeted_spec_file(&self.repo, &self.context)?,
            stops::LintSubject::Scenario => self
                .context
                .get("scenario-path")
                .and_then(Value::as_str)?
                .to_string(),
            stops::LintSubject::FeatureMarkdown => {
                stops::targeted_feature_markdown(&self.repo, &self.context)?
            }
            stops::LintSubject::Inbox => self.inbox_written.clone()?,
        };
        Some(vec![file])
    }

    /// Dispatch a primitive step, with `bound` the transition a `set-status`
    /// step binds in place of the session's `from` and `to`, and `lint_paths`
    /// the file a `lint-markdown` step lints in place of the session's
    /// `paths`, as [`Self::handle_step`] derives them for `/clarify`, `/plan`,
    /// `/specify` and `/log` (022 tasks 69 to 71).
    fn handle_primitive(
        &mut self,
        number: &StepNumber,
        name: &str,
        prose: &str,
        location: crate::schema::procedure::SourceRange,
        bound: Option<stops::StatusStep>,
        lint_paths: Option<Vec<String>>,
    ) -> std::io::Result<Option<WalkOutcome>> {
        let step_label = format_step_number(number);
        // `/implement`'s two `set-status` steps each bind their own transition
        // (022 task 66; [`stops`]), as `/clarify`'s do through `bound`.
        let transition = bound.or_else(|| {
            (name == "set-status" && self.procedure.command == "implement").then(|| {
                // Only step 4 reads the status: a confirmed gate's step binds
                // `in-progress` → `done` whatever it is.
                let status = (!self.gate_confirmed)
                    .then(|| stops::spec_status(&self.repo, &self.context))
                    .flatten();
                stops::implement_status_step(self.gate_confirmed, status.as_deref())
            })
        });
        if transition == Some(stops::StatusStep::Skip) {
            self.emit_progress(
                format!("skipping `{name}`: the spec is already in-progress"),
                Some(step_label),
                Some(name.into()),
            )?;
            return Ok(None);
        }
        self.emit_progress(
            format!("dispatching primitive `{name}`"),
            Some(step_label.clone()),
            Some(name.into()),
        )?;
        // An `/analyze` walk's record carries the tier counts its own
        // detection steps produced (spec 058, AC26); the walk has no host to
        // supply them.
        let tally = match (&self.analyze_tally, name) {
            (Some(tally), "write-analysis") => Some(tally),
            _ => None,
        };
        let dispatched = if tally.is_some()
            || self.gate_confirmed
            || transition.is_some()
            || lint_paths.is_some()
        {
            let mut bindings = self.context.clone();
            if let Some(tally) = tally {
                tally.bind(&mut bindings);
            }
            if self.gate_confirmed {
                bindings.insert("apply".into(), Value::Bool(true));
            }
            if let Some(stops::StatusStep::Bind { from, to }) = transition {
                bindings.insert("from".into(), Value::String(from.into()));
                bindings.insert("to".into(), Value::String(to.into()));
            }
            if let Some(paths) = lint_paths {
                bindings.insert(
                    "paths".into(),
                    Value::Array(paths.into_iter().map(Value::String).collect()),
                );
            }
            dispatch_primitive(name, &bindings, &self.repo)
        } else {
            dispatch_primitive(name, &self.context, &self.repo)
        };
        self.take_dispatched(name, dispatched, location, &step_label, Some(prose))
    }

    /// Take a dispatched primitive's outcome into the walk: a result through
    /// [`Self::take_result`], an error as the `error` envelope that halts the
    /// walk, located at the step that dispatched it.
    fn take_dispatched(
        &mut self,
        name: &str,
        dispatched: Result<Value, DispatchError>,
        location: crate::schema::procedure::SourceRange,
        step_label: &str,
        stop_prose: Option<&str>,
    ) -> std::io::Result<Option<WalkOutcome>> {
        match dispatched {
            Ok(result) => self.take_result(name, result, location, step_label, stop_prose),
            Err(err) => {
                let code = match &err {
                    DispatchError::UnknownPrimitive(_) => "unknown-primitive".to_string(),
                    DispatchError::BadArgs(_) => "primitive-args-mismatch".to_string(),
                    DispatchError::Primitive(_) => "primitive-failure".to_string(),
                };
                let message = err.to_string();
                self.emit_error(
                    code.clone(),
                    message.clone(),
                    Some(self.error_location(location)),
                )?;
                Ok(Some(WalkOutcome::Errored { code, message }))
            }
        }
    }

    /// Merge a primitive's structured result into the walker context so a
    /// later step can read prior results — e.g. `compute-review-scope`'s
    /// `scope`/`diff-base` and `discover-rule-files`'s `selected`/`rules-dir`
    /// feed `build_perform_review_request`, and `write-review` reads
    /// `diff-base` plus the accumulated `findings`.
    ///
    /// Merge policy (kept deliberately explicit):
    /// - Only an object result merges; a non-object result (array, scalar,
    ///   null) is ignored — there are no top-level keys to thread.
    /// - Each top-level key of the result is inserted into the context,
    ///   **except** a session-seeded key (one present at construction, such
    ///   as `write-boundary` or `feature`), which is load-bearing and is
    ///   never overwritten by a primitive result. Targeted exceptions (see
    ///   the body): `create-feature`/`resolve-feature` retarget the seeded
    ///   `feature`/`path`, and `derive-boundary` unions its `boundary` into
    ///   `write-boundary`.
    /// - Among keys first introduced by primitives, last-write-wins.
    ///
    /// Results merge at the top level rather than under a per-primitive
    /// namespace because the payload builders and primitive arg binders read
    /// prior results by their bare key (`scope`, `selected`, `rules-dir`,
    /// `diff-base`); namespacing would hide them.
    fn merge_primitive_result(&mut self, name: &str, result: Value) {
        let Value::Object(map) = result else {
            return;
        };
        // Targeted merge exception (mirrors the `process-waivers`→`fired`
        // special case in `dispatch_primitive`): a successful `create-feature`
        // result carries the freshly created feature's slug and directory. On
        // `/ductus:specify` against a repo whose session already targets a
        // feature, `feature` and `path` are session-seeded keys the general
        // policy protects — but retargeting the session to the just-created
        // feature is the entire point of the command, so the later
        // `write-session` step must bind the NEW target rather than the stale
        // seed. A `created: true` create-feature result therefore overrides
        // exactly `feature` and `path`; no other primitive and no other key
        // escapes the seeded-key guard.
        // A second retarget exception, symmetric with create-feature: on
        // `/ductus:target` against a repo whose session already targets a
        // feature, switching the target is the entire point of the command.
        // Step 3's `resolve-feature` returns the resolved `feature`/`path`,
        // which the seeded-key guard would otherwise block from reaching the
        // later `write-session` step — leaving it to rewrite the stale seed.
        // Scoped to the `target` command and a `resolved` outcome so no other
        // command's `resolve-feature` call (e.g. `/ductus:analyze`'s identifier
        // resolution) escapes the guard.
        let retargets_session = (name == "create-feature"
            && map.get("created") == Some(&Value::Bool(true)))
            || (name == "resolve-feature"
                && self.procedure.command == "target"
                && map.get("outcome") == Some(&Value::String("resolved".into())));
        // A third targeted exception (scenario writecode-boundary-derivation):
        // a `derive-boundary` result must feed the writeCode validator's
        // `write-boundary` key, which the general policy would leave to the
        // session seed alone (the result emits under `boundary`, and seeded
        // keys are never overwritten). The merge is a UNION, never an
        // overwrite: a seeded boundary is a deliberate host/user grant the
        // derivation must not revoke — and on a fresh feature, whose
        // derivation holds only the spec-dir glob, the seed is what admits
        // the first out-of-spec edit. Sorted for deterministic payloads.
        if name == "derive-boundary"
            && let Some(Value::Array(derived)) = map.get("boundary")
        {
            let mut merged: std::collections::BTreeSet<String> = self
                .context
                .get("write-boundary")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            merged.extend(
                derived
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_string)),
            );
            self.context.insert(
                "write-boundary".into(),
                Value::Array(merged.into_iter().map(Value::String).collect()),
            );
        }
        for (key, value) in map {
            let seeded = self.seeded_keys.contains(&key);
            let overridable_target = retargets_session && (key == "feature" || key == "path");
            if seeded && !overridable_target {
                continue;
            }
            self.context.insert(key, value);
        }
        // Once a retargeting primitive has established the session target,
        // PIN `feature` and `path` for the rest of the walk.
        //
        // Those two keys are what the later `write-session` step binds, and
        // `path` there means the spec *directory*. Nearly every spec-reading
        // primitive that can run in between — `read-spec`, `label-criteria`,
        // `mark-criterion` — reports its own `path`, the spec *file*. When
        // the session file already carries a target those keys are seeded and
        // the guard above protects them; on a repo with **no** session file
        // they are unseeded, so the general merge policy let the file path
        // win and the walk wrote a session target pointing at `spec.md`.
        // That is not hypothetical: `/ductus:specify` gained a `label-criteria`
        // step between `create-feature` and `write-session` (spec 013), and
        // `/ductus:target` has read-spec sitting in the same gap.
        //
        // Pinning is the same narrow-exception idiom as the override above,
        // one step later: the retargeting primitives themselves stay exempt
        // (`overridable_target`), so a second retarget within one walk still
        // takes effect.
        if retargets_session {
            self.seeded_keys.insert("feature".into());
            self.seeded_keys.insert("path".into());
        }
    }

    /// Keep [`payload::RESTORED_LISTS`] naming exactly the context keys that
    /// hold a list read back from a list file: of a result's `keys`, those in
    /// `restored` and kept by the merge are named, and the rest, replaced by
    /// this result's own values, are not.
    fn note_restored_lists(&mut self, keys: &[String], restored: &[String]) {
        let mut named: std::collections::BTreeSet<String> = self
            .context
            .get(payload::RESTORED_LISTS)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        for key in keys {
            named.remove(key);
        }
        named.extend(
            restored
                .iter()
                .filter(|key| !self.seeded_keys.contains(*key))
                .cloned(),
        );
        if named.is_empty() {
            self.context.remove(payload::RESTORED_LISTS);
        } else {
            self.context.insert(
                payload::RESTORED_LISTS.into(),
                Value::Array(named.into_iter().map(Value::String).collect()),
            );
        }
    }

    fn handle_extension(
        &mut self,
        number: &StepNumber,
        identifier: &str,
        prose: &str,
        location: crate::schema::procedure::SourceRange,
    ) -> std::io::Result<Option<WalkOutcome>> {
        if identifier == ASSESS_SPEC_QUALITY {
            return self.handle_assessments(number, prose);
        }
        if identifier == ASK_CLARIFY_QUESTION {
            let questions = match self.clarify_questions() {
                Ok(questions) => questions,
                Err(err) => {
                    let code = err.code().to_string();
                    let message = err.to_string();
                    self.emit_error(code.clone(), message.clone(), None)?;
                    return Ok(Some(WalkOutcome::Errored { code, message }));
                }
            };
            if let Some(questions) = questions {
                if let Some(outcome) = self.handle_clarify_questions(number, prose, questions)? {
                    return Ok(Some(outcome));
                }
                return self.end_a_stop_branch();
            }
        }
        let response = match self.exchange(identifier, prose)? {
            Ok(response) => response,
            Err(outcome) => return Ok(Some(outcome)),
        };
        let registration = (identifier == REGISTER_SERVICE).then(|| response.clone());
        self.accept_response(number, identifier, response)?;
        match registration {
            Some(fields) => self.register_service(number, &fields, location),
            None => Ok(None),
        }
    }

    /// `/link`'s registration step: the validated `registerService` response
    /// is the operator's answer, which `register-service` writes, so a walk
    /// that reaches its end has registered the service (spec 022, scenario
    /// `link-registration-is-an-extension-point`). The primitive is bound to
    /// the response's four fields alone, never the walk's context, whose
    /// other keys a primitive result may have set; its result joins the
    /// context, and a refusal halts the walk at this step with
    /// `primitive-failure`, nothing written.
    fn register_service(
        &mut self,
        number: &StepNumber,
        response: &Value,
        location: crate::schema::procedure::SourceRange,
    ) -> std::io::Result<Option<WalkOutcome>> {
        let step_label = format_step_number(number);
        self.emit_progress(
            format!("dispatching primitive `{REGISTER_SERVICE_PRIMITIVE}`"),
            Some(step_label.clone()),
            Some(REGISTER_SERVICE_PRIMITIVE.into()),
        )?;
        let bindings: Map<String, Value> = payload::REGISTER_SERVICE_FIELDS
            .into_iter()
            .filter_map(|key| {
                response
                    .get(key)
                    .map(|value| (key.to_string(), value.clone()))
            })
            .collect();
        let dispatched = dispatch_primitive(REGISTER_SERVICE_PRIMITIVE, &bindings, &self.repo);
        // The registration's warnings never refuse it, and nothing else in
        // the stream carries them: one `progress` envelope each, before the
        // walk continues (scenario `link-registration-is-an-extension-point`).
        if let Ok(result) = &dispatched {
            let warnings = result
                .get("warnings")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str);
            for warning in warnings {
                self.emit_progress(
                    warning.to_string(),
                    Some(step_label.clone()),
                    Some(REGISTER_SERVICE_PRIMITIVE.into()),
                )?;
            }
        }
        self.take_dispatched(
            REGISTER_SERVICE_PRIMITIVE,
            dispatched,
            location,
            &step_label,
            None,
        )
    }

    /// `/analyze` steps 11 and 12: ask the host about each loaded, judged rule
    /// of the step's tier whose stored verdict is not current, one
    /// `assessSpecQuality` request per rule, so each is asked about once and in
    /// the tier its own Statement carries (spec 060; `payload::load_rules`
    /// drops a disabled rule, `split_reused` a current one). The step's prose selects the tier; each request carries
    /// the rule's, and the basenames of the rule files the walk loaded, so
    /// the host can evaluate a load-conditioned yield.
    ///
    /// A step that asks about nothing says so in the stream. With no rule
    /// loaded at all, or with prose naming no MUST or SHOULD tier, it also
    /// records itself unexamined: it examined nothing, and the record must
    /// not read as clean. A tier that is merely empty while the other has
    /// rules records nothing, because every loaded rule was asked about.
    fn handle_assessments(
        &mut self,
        number: &StepNumber,
        prose: &str,
    ) -> std::io::Result<Option<WalkOutcome>> {
        let step = Some(format_step_number(number));
        if let Some(outcome) = self.load_rules_once(step.as_ref())? {
            return Ok(Some(outcome));
        }
        let tier = payload::severity_from_step_prose(prose);
        let (loaded_none, in_tier, loaded_files, disabled_rules): (
            bool,
            Vec<AssessSpecQualityRule>,
            Vec<Value>,
            Vec<Value>,
        ) = match &self.rules {
            Some(rules) => (
                rules.is_empty(),
                rules
                    .assessable
                    .iter()
                    .filter(|rule| rule.severity == tier)
                    .cloned()
                    .collect(),
                rules.files.iter().cloned().map(Value::String).collect(),
                rules
                    .disabled_rules
                    .iter()
                    .cloned()
                    .map(Value::String)
                    .collect(),
            ),
            None => (true, Vec::new(), Vec::new(), Vec::new()),
        };
        // A rule whose stored verdict is current is not asked about again
        // (spec 082): a spec that has not changed is judged once. One owed a
        // judgment against the changed sections is asked about whole, since
        // the request carries `spec.md` and no section list; the tally keeps
        // only a finding at a changed section (AC7).
        let (asked, reused) = self.split_reused(in_tier, tier);
        if loaded_none || !matches!(tier, RuleSeverity::Must | RuleSeverity::Should) {
            if let Some(tally) = &mut self.analyze_tally {
                tally.record_step_asking_nothing();
            }
            let message = if loaded_none {
                "no rule loaded to assess; recorded under `rule-assessments-not-checked`"
            } else {
                "step names no MUST or SHOULD tier to select rules by; recorded under `rule-assessments-not-checked`"
            };
            self.emit_progress(message.into(), step, None)?;
            return Ok(None);
        }
        let label = tier.as_str().to_uppercase();
        if reused > 0 {
            let message = if asked.is_empty() {
                format!(
                    "every {label}-tier rule has a current verdict in analysis.md; reused {reused}, asked none"
                )
            } else {
                format!(
                    "reused {reused} current {label}-tier verdict(s) from analysis.md; asking about {}",
                    asked.len()
                )
            };
            self.emit_progress(message, step.clone(), None)?;
        } else if asked.is_empty() {
            self.emit_progress(format!("no {label}-tier rule loaded to assess"), step, None)?;
            return Ok(None);
        }
        for rule in asked {
            let departed = self
                .rules
                .as_ref()
                .is_some_and(|rules| rules.departed.contains(&rule.id));
            let asked_tier = rule.severity;
            let mixed =
                crate::primitives::rule_sections::statement_carries_both_tiers(&rule.statement);
            let seeded = serde_json::to_value(&rule).map_err(std::io::Error::other)?;
            self.context
                .insert(payload::ASSESSED_RULE_KEY.into(), seeded);
            self.context.insert(
                payload::LOADED_RULE_FILES_KEY.into(),
                Value::Array(loaded_files.clone()),
            );
            self.context.insert(
                payload::DISABLED_RULES_KEY.into(),
                Value::Array(disabled_rules.clone()),
            );
            let exchanged = self.exchange(ASSESS_SPEC_QUALITY, prose);
            self.context.remove(payload::ASSESSED_RULE_KEY);
            self.context.remove(payload::LOADED_RULE_FILES_KEY);
            self.context.remove(payload::DISABLED_RULES_KEY);
            let response = match exchanged? {
                Ok(response) => response,
                Err(outcome) => return Ok(Some(outcome)),
            };
            let standing = self
                .rules
                .as_ref()
                .and_then(|rules| rules.standing.as_ref());
            if let Some(tally) = &mut self.analyze_tally {
                tally.record_assessment(&rule.id, asked_tier, mixed, departed, &response, standing);
            }
            self.accept_response(number, ASSESS_SPEC_QUALITY, response)?;
        }
        Ok(None)
    }

    /// Split `in_tier`, the loaded rules of `tier`, into those to ask about
    /// and the number whose stored verdict is current. Each current finding
    /// is counted in the tally as the finding it is; a rule the walk has no
    /// standing for is asked about.
    fn split_reused(
        &mut self,
        in_tier: Vec<AssessSpecQualityRule>,
        tier: RuleSeverity,
    ) -> (Vec<AssessSpecQualityRule>, usize) {
        let Some(standing) = self
            .rules
            .as_ref()
            .and_then(|rules| rules.standing.as_ref())
        else {
            return (in_tier, 0);
        };
        let total = in_tier.len();
        let asked: Vec<AssessSpecQualityRule> = in_tier
            .into_iter()
            .filter(|rule| {
                standing
                    .currency(&rule.id)
                    .is_none_or(Currency::owes_judgment)
            })
            .collect();
        // Each reused finding is counted at the step of its rule's tier, in
        // the tier its verdict stored.
        let reused_findings: Vec<FindingTier> = standing
            .reusable()
            .filter(|(rule, _)| rule.tier == tier)
            .filter_map(|(_, verdict)| match verdict {
                RuleVerdict::Finding { tier, .. } => Some(*tier),
                RuleVerdict::Addressed { .. } | RuleVerdict::Waived { .. } => None,
            })
            .collect();
        if let Some(tally) = &mut self.analyze_tally {
            for stored in reused_findings {
                tally.record_reused(stored);
            }
        }
        let reused = total - asked.len();
        (asked, reused)
    }

    /// The questions `/clarify` step 6 asks, in order. A scenario-targeted
    /// walk, whose session names a `scenario`, asks that scenario's own,
    /// read from its `scenario-path` ([`payload::targeted_scenario_questions`];
    /// 022 task 69). A feature-targeted walk asks `read-spec`'s
    /// `open-questions`, then its `scenario-open-questions`, each naming the
    /// scenario that carries it, so the run resolves the scenarios' questions
    /// after the spec body's (spec 046, AC33), except on a branch that stops,
    /// which asks the scenarios' alone (022 task 69). `None` when no step
    /// produced `open-questions`, which leaves the single request.
    ///
    /// # Errors
    ///
    /// A targeted scenario that cannot be read, as
    /// [`payload::targeted_scenario_questions`] says.
    fn clarify_questions(&self) -> Result<Option<Vec<Value>>, payload::PayloadError> {
        let walk = self.clarify.as_ref();
        if walk.is_some_and(|walk| walk.scenario_targeted) {
            return payload::targeted_scenario_questions(&self.context, &self.repo).map(Some);
        }
        if let Some((stops::ClarifyBranch::Stop { .. }, ..)) = walk.and_then(|w| w.branch.as_ref())
        {
            let scenarios = match self.context.get("scenario-open-questions") {
                Some(Value::Array(scenarios)) => scenarios.clone(),
                _ => Vec::new(),
            };
            return Ok(Some(scenarios));
        }
        let Some(Value::Array(body)) = self.context.get("open-questions") else {
            return Ok(None);
        };
        let mut questions = body.clone();
        if let Some(Value::Array(scenarios)) = self.context.get("scenario-open-questions") {
            questions.extend(scenarios.iter().cloned());
        }
        Ok(Some(questions))
    }

    /// End a `/clarify` walk whose step 2 took a branch that stops, once its
    /// step 6 has asked the scenarios' questions: a clean `complete` whose
    /// `halted` names step 2's `read-spec`, beside the spec's `status` and the
    /// Gate table's `message`, its commands named under the config's
    /// `[host] project` (022 task 69; [`stops`]). Any other walk goes on.
    fn end_a_stop_branch(&mut self) -> std::io::Result<Option<WalkOutcome>> {
        let Some((stops::ClarifyBranch::Stop { status, message }, label)) =
            self.clarify.as_ref().and_then(|walk| walk.branch.clone())
        else {
            return Ok(None);
        };
        self.emit_progress(
            format!(
                "the spec is `{status}`: step {label}'s branch stops the walk after the \
                 scenarios' questions"
            ),
            Some(label.clone()),
            Some("read-spec".into()),
        )?;
        let mut fields = Map::new();
        fields.insert("status".into(), Value::String(status.into()));
        fields.insert("message".into(), Value::String(message));
        self.emit_halted(&label, "read-spec", fields)
    }

    /// `/clarify` step 6: one `askClarifyQuestion` round trip per open
    /// question [`Self::clarify_questions`] lists, in its order (spec 022,
    /// scenario `exec-clarify-asks-each-open-question`; spec 046, AC33). Each
    /// question is seeded as the request's `question` and removed after its
    /// round trip; a `question` seeded before the step is restored afterwards.
    /// With no question left there is nothing to ask, and the step says so.
    fn handle_clarify_questions(
        &mut self,
        number: &StepNumber,
        prose: &str,
        questions: Vec<Value>,
    ) -> std::io::Result<Option<WalkOutcome>> {
        if questions.is_empty() {
            self.emit_progress(
                "no open question to ask".into(),
                Some(format_step_number(number)),
                None,
            )?;
            return Ok(None);
        }
        let seeded = self.context.remove(payload::CLARIFY_QUESTION_KEY);
        for question in questions {
            self.context
                .insert(payload::CLARIFY_QUESTION_KEY.into(), question);
            let exchanged = self.exchange(ASK_CLARIFY_QUESTION, prose);
            self.context.remove(payload::CLARIFY_QUESTION_KEY);
            let response = match exchanged? {
                Ok(response) => response,
                Err(outcome) => return Ok(Some(outcome)),
            };
            self.accept_response(number, ASK_CLARIFY_QUESTION, response)?;
        }
        if let Some(seeded) = seeded {
            self.context
                .insert(payload::CLARIFY_QUESTION_KEY.into(), seeded);
        }
        Ok(None)
    }

    /// Load the walk's rule set from its `rule-files` the first time an
    /// assessment step needs it, recording what it could not bring to an
    /// assessment then — once per walk, not once per step. A walk whose
    /// project config or feature cannot be resolved halts here, naming why,
    /// rather than judge every rule against a feature with no record
    /// (`CFG-ENV-008`), as does one with a malformed
    /// `[[review.disabled-rule-files]]` entry; each file an entry disables is
    /// named in the stream, at `step`, as a review names it (spec 025, AC10).
    fn load_rules_once(&mut self, step: Option<&String>) -> std::io::Result<Option<WalkOutcome>> {
        if self.rules.is_some() {
            return Ok(None);
        }
        let mut loaded = match payload::load_rules(&self.context, &self.repo) {
            Ok(loaded) => loaded,
            Err(err) => {
                let code = err.code().to_string();
                let message = err.to_string();
                self.emit_error(code.clone(), message.clone(), None)?;
                return Ok(Some(WalkOutcome::Errored { code, message }));
            }
        };
        for notice in std::mem::take(&mut loaded.disabled_notices) {
            self.emit_progress(notice, step.cloned(), None)?;
        }
        if let Some(tally) = &mut self.analyze_tally {
            tally.record_rule_set(loaded.unreadable_files, loaded.unassessable);
        }
        self.rules = Some(loaded);
        Ok(None)
    }

    /// Build one extension request from the walker context, send it, and
    /// await and validate its response. `Ok(Err(outcome))` when the walk
    /// halts: the request could not be built, or the response failed
    /// validation.
    fn exchange(
        &mut self,
        identifier: &str,
        prose: &str,
    ) -> std::io::Result<Result<Value, WalkOutcome>> {
        let request_id = self.fresh_request_id();
        if identifier == "performReview" {
            let passes = payload::passes_run(self.procedure)
                .into_iter()
                .map(|pass| Value::String(pass.into()))
                .collect();
            self.context
                .insert(payload::PASSES_RUN_KEY.into(), Value::Array(passes));
        }
        let request = match payload::build_extension_request(
            identifier,
            &self.context,
            &self.repo,
            &self.procedure.command,
            prose,
        ) {
            Ok(value) => value,
            Err(err) => {
                let code = err.code().to_string();
                let message = err.to_string();
                self.emit_error(code.clone(), message.clone(), None)?;
                return Ok(Err(WalkOutcome::Errored { code, message }));
            }
        };
        self.emit_llm_request(identifier, &request_id, request)?;
        let response = self.await_llm_response(&request_id)?;
        if let Some(outcome) = self.validate_llm_response(identifier, &response)? {
            return Ok(Err(outcome));
        }
        Ok(Ok(response))
    }

    /// Thread a validated response into the walk: accumulate a
    /// `performReview` pass's outputs, keep the response under
    /// `llm:{identifier}`, and report it received.
    fn accept_response(
        &mut self,
        number: &StepNumber,
        identifier: &str,
        response: Value,
    ) -> std::io::Result<()> {
        // `performReview` runs once per pass; accumulate each pass's
        // findings and observations into the shared context keys so a later
        // `write-review` step consumes the union across all passes. An
        // observation is a pass output the reviewer judged real but that
        // matched no loaded rule, and it reaches `write-review` by this same
        // route — in `PassObservation`'s shape, text, path and whether it
        // breaks the contract or shows a real bug, since a pass has no disposition to give. Both are taken from the typed
        // response, so nothing a pass volunteers beyond that shape is
        // carried. The walker has no operator to disposition an observation,
        // so it is recorded undispositioned (spec 058, AC26).
        if identifier == "performReview" {
            let pass = serde_json::to_value(reparse::<PerformReviewResponse>(&response)?)
                .map_err(std::io::Error::other)?;
            for key in payload::PERFORM_REVIEW_ACCUMULATORS {
                let Some(Value::Array(items)) = pass.get(*key) else {
                    continue;
                };
                match self.context.get_mut(*key) {
                    Some(Value::Array(existing)) => existing.extend(items.iter().cloned()),
                    _ => {
                        self.context
                            .insert((*key).to_string(), Value::Array(items.clone()));
                    }
                }
            }
        }
        self.context.insert(format!("llm:{identifier}"), response);
        self.emit_progress(
            format!("received llm-response for `{identifier}`"),
            Some(format_step_number(number)),
            None,
        )?;
        Ok(())
    }

    /// Block until the host delivers an `llm-response` matching
    /// `request_id`. Any other inbound envelope — a wrong type, or an
    /// `llm-response` for a superseded request-id — is logged to stderr
    /// and skipped per the protocol's ignore-and-continue rule; the
    /// framing layer ([`read_envelope`]) already skips malformed,
    /// non-UTF-8 and blank lines the same way.
    fn await_llm_response(&mut self, request_id: &str) -> std::io::Result<Value> {
        loop {
            match self.read_envelope()? {
                ProtocolMessage::LlmResponse {
                    request_id: response_id,
                    response,
                } if response_id == request_id => return Ok(response),
                ProtocolMessage::LlmResponse {
                    request_id: other, ..
                } => {
                    // A host-supplied id is shown escaped (`BE-INPUT-011`): a
                    // newline or an escape in it must not forge a stderr line.
                    warn(format_args!(
                        "runtime: ignoring llm-response for request-id `{}` while awaiting `{request_id}`",
                        display_text(&other)
                    ));
                }
                other => {
                    warn(format_args!(
                        "runtime: ignoring {} envelope while awaiting llm-response `{request_id}`",
                        envelope_kind(&other)
                    ));
                }
            }
        }
    }

    /// Block until the host delivers a `gate-response` matching
    /// `request_id`; returns the user's decision. Same ignore-and-continue
    /// rule as [`Walker::await_llm_response`].
    fn await_gate_response(&mut self, request_id: &str) -> std::io::Result<bool> {
        loop {
            match self.read_envelope()? {
                ProtocolMessage::GateResponse {
                    request_id: response_id,
                    confirmed,
                } if response_id == request_id => return Ok(confirmed),
                ProtocolMessage::GateResponse {
                    request_id: other, ..
                } => {
                    warn(format_args!(
                        "runtime: ignoring gate-response for request-id `{}` while awaiting `{request_id}`",
                        display_text(&other)
                    ));
                }
                other => {
                    warn(format_args!(
                        "runtime: ignoring {} envelope while awaiting gate-response `{request_id}`",
                        envelope_kind(&other)
                    ));
                }
            }
        }
    }

    fn handle_gate(
        &mut self,
        number: &StepNumber,
        prose: &str,
    ) -> std::io::Result<Option<WalkOutcome>> {
        let (gate, confirmed) = self.ask_gate(number, prose)?;
        if confirmed {
            // A gate exists to authorize the writes after it, so a confirmed
            // one binds `apply` for every later primitive. Without it, a
            // primitive that previews unless told to apply — `prune-tasks` at
            // prune.md step 8 — would preview a second time, and the walk
            // would complete having written nothing.
            self.gate_confirmed = true;
            Ok(None)
        } else {
            self.deny_gate(&gate)
        }
    }

    /// Ask the gate at the step numbered `number`, its prompt `prose`, and
    /// await the host's answer: the gate's id and whether it was confirmed.
    fn ask_gate(&mut self, number: &StepNumber, prose: &str) -> std::io::Result<(String, bool)> {
        let request_id = self.fresh_request_id();
        let gate = format!("step-{}", format_step_number(number));
        self.emit_gate_confirm(&gate, &request_id, prose)?;
        let confirmed = self.await_gate_response(&request_id)?;
        self.emit_progress(
            format!(
                "gate `{gate}` {}",
                if confirmed { "confirmed" } else { "denied" }
            ),
            Some(format_step_number(number)),
            None,
        )?;
        Ok((gate, confirmed))
    }

    /// End the walk on the denied `gate`: a clean exit per
    /// §partial-failure-semantics.
    fn deny_gate(&mut self, gate: &str) -> std::io::Result<Option<WalkOutcome>> {
        self.emit_complete_with(serde_json::json!({ "confirmed": false, "gate": gate }))?;
        Ok(Some(WalkOutcome::Complete))
    }

    fn fresh_request_id(&mut self) -> String {
        self.request_counter += 1;
        format!("req-{}", self.request_counter)
    }

    fn emit(&mut self, message: &ProtocolMessage) -> std::io::Result<()> {
        write_envelope(self.writer, message)
    }

    fn emit_progress(
        &mut self,
        message: String,
        step: Option<String>,
        primitive: Option<String>,
    ) -> std::io::Result<()> {
        self.emit(&ProtocolMessage::Progress {
            message,
            step,
            primitive,
        })
    }

    fn emit_llm_request(
        &mut self,
        extension_point: &str,
        request_id: &str,
        request: Value,
    ) -> std::io::Result<()> {
        self.emit(&ProtocolMessage::LlmRequest {
            extension_point: extension_point.into(),
            request_id: request_id.into(),
            request,
        })
    }

    fn emit_gate_confirm(
        &mut self,
        gate: &str,
        request_id: &str,
        prompt: &str,
    ) -> std::io::Result<()> {
        self.emit(&ProtocolMessage::GateConfirm {
            gate: gate.into(),
            request_id: request_id.into(),
            prompt: prompt.trim().into(),
        })
    }

    fn emit_complete(&mut self) -> std::io::Result<()> {
        self.emit_complete_with(Value::Object(Map::new()))
    }

    fn emit_complete_with(&mut self, result: Value) -> std::io::Result<()> {
        self.emit(&ProtocolMessage::Complete {
            result,
            runtime_version: env!("CARGO_PKG_VERSION").into(),
        })
    }

    fn emit_error(
        &mut self,
        code: String,
        message: String,
        location: Option<ErrorLocation>,
    ) -> std::io::Result<()> {
        self.emit(&ProtocolMessage::Error {
            code,
            message,
            runtime_version: env!("CARGO_PKG_VERSION").into(),
            location,
        })
    }

    fn read_envelope(&mut self) -> std::io::Result<ProtocolMessage> {
        read_envelope(self.reader)
    }

    /// Validate an incoming `llm-response` payload against the schema for
    /// the extension point that emitted the request, and (for `writeCode`)
    /// reject edits whose path escapes the write boundary. Returns
    /// `Ok(Some(Errored))` when validation fails (the caller emits the
    /// error envelope and halts); `Ok(None)` when the response is well-formed.
    fn validate_llm_response(
        &mut self,
        identifier: &str,
        response: &Value,
    ) -> std::io::Result<Option<WalkOutcome>> {
        if let Err(err) = extensions::validate_response(identifier, response) {
            let (code, message) = match &err {
                ValidationError::UnknownExtension(_) => {
                    ("unknown-extension".to_string(), err.to_string())
                }
                ValidationError::Schema { .. } => ("schema-mismatch".to_string(), err.to_string()),
                ValidationError::OutOfBoundary { .. } => {
                    // Unreachable here: validate_response never produces it (only
                    // validate_write_code_boundary and validate_write_code_resolution
                    // do, checked below); the arm keeps the match exhaustive.
                    ("out-of-boundary-edit".to_string(), err.to_string())
                }
                ValidationError::EditContent { .. } => {
                    ("invalid-edit".to_string(), err.to_string())
                }
            };
            self.emit_error(code.clone(), message.clone(), None)?;
            return Ok(Some(WalkOutcome::Errored { code, message }));
        }
        if identifier == "writeCode" {
            let parsed = reparse::<WriteCodeResponse>(response)?;
            let boundary = self.write_boundary();
            let checked =
                extensions::validate_write_code_boundary(&parsed, &boundary).and_then(|()| {
                    extensions::validate_write_code_resolution(&parsed, &boundary, |path| {
                        primitives::resolved_relative(&self.repo, path)
                    })
                });
            if let Err(err) = checked {
                let message = err.to_string();
                self.emit_error("out-of-boundary-edit".into(), message.clone(), None)?;
                return Ok(Some(WalkOutcome::Errored {
                    code: "out-of-boundary-edit".into(),
                    message,
                }));
            }
        }
        Ok(None)
    }

    /// Read the write boundary from the walker's context. The
    /// `write-boundary` context key is expected to be a `Vec<String>` of
    /// glob patterns; absent or malformed values yield an empty boundary,
    /// which rejects every path.
    fn write_boundary(&self) -> Vec<String> {
        self.context
            .get("write-boundary")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// The typed form of an `llm-response` that [`extensions::validate_response`]
/// already accepted. Validation parsed the same shape, so this cannot fail on a
/// validated payload; a failure would mean the two disagree, and it surfaces as
/// an I/O error rather than being dropped.
fn reparse<T: serde::de::DeserializeOwned>(response: &Value) -> std::io::Result<T> {
    serde_json::from_value(response.clone()).map_err(|err| {
        std::io::Error::other(format!("re-parse of validated payload failed: {err}"))
    })
}

/// The envelope's `type` discriminator, for stderr ignore-and-continue logs.
fn envelope_kind(message: &ProtocolMessage) -> &'static str {
    match message {
        ProtocolMessage::LlmRequest { .. } => "llm-request",
        ProtocolMessage::LlmResponse { .. } => "llm-response",
        ProtocolMessage::GateConfirm { .. } => "gate-confirm",
        ProtocolMessage::GateResponse { .. } => "gate-response",
        ProtocolMessage::Progress { .. } => "progress",
        ProtocolMessage::Complete { .. } => "complete",
        ProtocolMessage::Error { .. } => "error",
    }
}

/// Each tick the criteria step's `mark-criterion` fan-out ([`mark_each_verdict`])
/// could not write, one line naming the criterion by the index its verdict
/// addressed, the verdict and the refusal. The fan-out goes on past a refusal and
/// the walk ends `complete`, so without these lines an exec host reads a run that
/// left a criterion as it was exactly as one that marked them all (066 scenario
/// `criteria-are-verified-in-review`; `QUAL-CLAIM-001`).
fn refused_tick_lines(name: &str, result: &Value) -> Vec<String> {
    if name != "mark-criterion" {
        return Vec::new();
    }
    result
        .get("criteria-marked")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let refused = entry.get("refused").and_then(Value::as_str)?;
            let index = entry.get("index").and_then(Value::as_u64)?;
            let verdict = if entry.get("met").and_then(Value::as_bool) == Some(true) {
                "met"
            } else {
                "not met"
            };
            Some(format!(
                "criterion at index {index}, judged {verdict}, is left as it was: its mark was refused: {refused}"
            ))
        })
        .collect()
}

/// What a session primitive's result has to tell the operator, one line
/// each: its notices, the other sessions sharing the feature it wrote, the
/// sessions its sweep removed, and the session files it could not check
/// (spec 062). A host displays these; an exec
/// walk has no host, so the walker emits them as progress lines, or the
/// notices its `resolve-session` step consumes would never be seen (AC19,
/// AC21).
fn session_report_lines(name: &str, result: &Value) -> Vec<String> {
    if !matches!(name, "resolve-session" | "write-session") {
        return Vec::new();
    }
    let list = |key: &str| {
        result
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
    };
    let notices = list("notices")
        .filter_map(|notice| notice.get("message")?.as_str())
        .map(|message| format!("session notice: {message}"));
    let peers = list("peers").filter_map(|peer| {
        let session = peer.get("session")?.as_str()?;
        let mut target = peer.get("feature")?.as_str()?.to_owned();
        if let Some(scenario) = peer.get("scenario").and_then(Value::as_str) {
            target = format!("{target}/{scenario}");
        }
        Some(match peer.get("last-used").and_then(Value::as_str) {
            Some(when) => {
                format!("session peer: {session} also targets {target} (last used {when})")
            }
            None => format!("session peer: {session} also targets {target}"),
        })
    });
    let expired = list("expired").filter_map(Value::as_str).map(|label| {
        let days = crate::session::IDLE_EXPIRY.as_secs() / 86_400;
        format!("expired session: {label} was idle past {days} days and removed")
    });
    let unreadable = list("unreadable")
        .filter_map(Value::as_str)
        .map(|path| format!("unreadable session file: {path}"));
    notices
        .chain(peers)
        .chain(expired)
        .chain(unreadable)
        .collect()
}

fn format_step_number(number: &StepNumber) -> String {
    number
        .0
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

#[derive(Debug, thiserror::Error)]
enum DispatchError {
    #[error("unknown primitive `{0}`")]
    UnknownPrimitive(String),
    #[error("failed to bind args for primitive: {0}")]
    BadArgs(serde_json::Error),
    #[error("{0}")]
    Primitive(#[from] primitives::PrimitiveError),
}

/// The context key `ductus exec review project=true` sets for a review of the
/// code no spec claims (spec 084).
pub const PROJECT_REVIEW: &str = "project";

/// Whether the walk was asked for a project review: [`PROJECT_REVIEW`] is `true`.
#[must_use]
pub fn reviews_the_project(context: &Map<String, Value>) -> bool {
    context.get(PROJECT_REVIEW).and_then(Value::as_str) == Some("true")
}

/// Dispatch a primitive by name. Args are deserialized from `context`
/// — any keys it doesn't need are ignored, so callers can pass a single
/// merged binding map. Returns the primitive's result as a JSON value.
// A flat dispatch match with one arm per primitive — the exec-path
// counterpart of `main`'s CLI match, which carries the same allow for the
// same reason. It grows by one arm with each primitive and is mechanical,
// so the line-count lint is not meaningful here; splitting it would put
// half the registry somewhere a reader would not think to look.
#[allow(clippy::too_many_lines)]
fn dispatch_primitive(
    name: &str,
    context: &Map<String, Value>,
    repo: &Path,
) -> Result<Value, DispatchError> {
    let mut bindings = context.clone();
    // Exec-path binding for `process-waivers`: the `performReview` passes
    // accumulate their findings under the walker's `findings` context key,
    // and the primitive classifies waivers against exactly that set via
    // its `fired` argument. Bind `findings` → `fired` unless the caller
    // seeded `fired` explicitly — `FiredFinding` deserialization keeps the
    // `(rule, file, site)` anchor and each finding's `line-range`, which the
    // count of findings at an anchor collapses over, and ignores the other keys.
    if name == "process-waivers"
        && !bindings.contains_key("fired")
        && let Some(findings @ Value::Array(_)) = bindings.get("findings").cloned()
    {
        bindings.insert("fired".into(), findings);
    }
    // Exec-path binding for `write-analysis`: its `findings` argument is the
    // host's itemized dispositions, which the walker never produces — the
    // fix-and-route step is host responsibility and no-ops here, so an exec
    // run itemizes nothing, and against the tier counts the walker tallied
    // (see `analyze_tally`) the writer counts every live finding as
    // undispositioned (spec 058, AC26). The context's `findings` key belongs
    // to other primitives (`validate-frontmatter`, `check-artifacts`,
    // `check-orphaned-references`), whose entries are not analyze findings and
    // would fail to bind, so it never reaches this primitive.
    //
    // The same holds for `unexamined`: `write-analysis` takes the count of
    // unexamined targets, which the walker records through its
    // `unexamined-by-reason` tally, and `check-departures` (spec 073) reports
    // its own list under that key, which would fail to bind as the count.
    if name == "write-analysis" {
        bindings.remove("findings");
        bindings.remove("unexamined");
    }
    // A project review's scope is `check-unreviewed-code`'s `unclaimed`, which
    // this linear walk cannot put in the scope step's place, and its criteria
    // steps have no spec to read. So a walk told `project=true`, whose target
    // `ductus exec` dropped, stops here, before any step reviews anything, and
    // never reviews the session's feature in the project's name (spec 084; the
    // agent's recommendation, adopted by the operator, 2026-11-24).
    if name == "compute-review-scope" && reviews_the_project(&bindings) {
        return Err(DispatchError::Primitive(
            primitives::PrimitiveError::InvalidArgument {
                primitive: name.into(),
                argument: PROJECT_REVIEW.into(),
                reason: "`ductus exec` walks no project review: its scope is \
                         check-unreviewed-code's `unclaimed`, not this step's, so run the \
                         review command with --project through the host"
                    .into(),
            },
        ));
    }
    // Exec-path binding for the spec-reading primitives `/analyze` dispatches
    // against "the spec path": a session target's `path` is the spec
    // *directory*, as `write-session` records it, so it is bound to the
    // directory's `spec.md`. Before this, an exec `/analyze` over a real
    // session failed at its first such step reading a directory.
    if matches!(
        name,
        "validate-frontmatter" | "resolve-anchor" | "check-rule-ids"
    ) && let Some(Value::String(path)) = bindings.get("path")
    {
        let spec = spec_file(repo, path);
        bindings.insert("path".into(), Value::String(spec));
    }
    // Exec-path binding for `resolve-anchor`: `/analyze` step 4 resolves the
    // spec's `§` references against the constitution's markers, not the
    // spec's own, which would report every reference unresolved. Bound to the
    // project's constitution when the context names no markers file.
    if name == "resolve-anchor"
        && !bindings.contains_key("markers-path")
        && let Some(constitution) = crate::schema::paths::constitution_path(repo)
    {
        bindings.insert("markers-path".into(), Value::String(constitution.into()));
    }
    // Exec-path fan-out for `mark-criterion`: `/{project}:review`'s criteria
    // step returns one verdict per criterion, and each sets its criterion's
    // checkbox, ticked when met and unticked when not, addressed by the
    // 0-based index its request listed, so only a verdict marks a criterion
    // and one with none is left as it is (066 task 27; data-model
    // §verifyCriteria). On a `done` spec a not-met verdict marks nothing, since
    // the walk has nobody to ask which side is correct (spec 084, AC3 and
    // AC5). With no `verifyCriteria` response the seeded arguments stand, so
    // direct MCP/CLI calls and other commands are unaffected.
    if name == "mark-criterion"
        && let Some(verify) = bindings.get("llm:verifyCriteria")
    {
        return mark_each_verdict(verify, &bindings, repo);
    }
    // Exec-path binding for `write-review`: the criteria step's verdicts are
    // its `criteria` argument, each addressed by the index its request listed
    // (066 task 27).
    if name == "write-review"
        && !bindings.contains_key("criteria")
        && let Some(results) = bindings
            .get("llm:verifyCriteria")
            .and_then(|verify| verify.get("results"))
            .cloned()
    {
        bindings.insert("criteria".into(), results);
    }
    let value = Value::Object(bindings);
    macro_rules! call {
        ($args:ty, $module:ident) => {{
            let args: $args = serde_json::from_value(value).map_err(DispatchError::BadArgs)?;
            let result = primitives::$module::run(&args, repo)?;
            Ok(serde_json::to_value(result).unwrap_or(Value::Null))
        }};
    }
    match name {
        "read-spec" => call!(ReadSpecArgs, read_spec),
        "read-tasks" => call!(ReadTasksArgs, read_tasks),
        "mark-task" => call!(MarkTaskArgs, mark_task),
        "mark-criterion" => call!(MarkCriterionArgs, mark_criterion),
        "set-status" => call!(SetStatusArgs, set_status),
        "derive-boundary" => call!(DeriveBoundaryArgs, derive_boundary),
        "diff-cross-spec" => call!(DiffCrossSpecArgs, diff_cross_spec),
        "discover-rule-files" => call!(DiscoverRuleFilesArgs, discover_rule_files),
        "process-waivers" => call!(ProcessWaiversArgs, process_waivers),
        "process-decisions" => call!(ProcessDecisionsArgs, process_decisions),
        "compute-review-scope" => call!(ComputeReviewScopeArgs, compute_review_scope),
        "write-review" => call!(WriteReviewArgs, write_review),
        "write-analysis" => call!(WriteAnalysisArgs, write_analysis),
        "check-stuck" => call!(CheckStuckArgs, check_stuck),
        "validate-frontmatter" => call!(ValidateFrontmatterArgs, validate_frontmatter),
        // `/analyze` step 4 judges each scenario under the spec as it judges
        // `spec.md`, in this one dispatch, the scans merged before the result
        // is bounded (067 AC8).
        "resolve-anchor" => {
            let args: ResolveAnchorArgs =
                serde_json::from_value(value).map_err(DispatchError::BadArgs)?;
            let result = primitives::resolve_anchor::run_with_scenarios(&args, repo)?;
            Ok(serde_json::to_value(result).unwrap_or(Value::Null))
        }
        "resolve-feature" => call!(ResolveFeatureArgs, resolve_feature),
        "resolve-references" => call!(ResolveReferencesArgs, resolve_references),
        // The measured entry, not `run`: `write-review` and `write-analysis`
        // keep the unmeasured resolution (spec 055).
        "resolve-constitutions" => {
            let args: ResolveConstitutionsArgs =
                serde_json::from_value(value).map_err(DispatchError::BadArgs)?;
            let result = primitives::resolve_constitutions::run_measured(&args, repo)?;
            Ok(serde_json::to_value(result).unwrap_or(Value::Null))
        }
        "traverse-deps" => call!(TraverseDepsArgs, traverse_deps),
        "check-rule-ids" => call!(CheckRuleIdsArgs, check_rule_ids),
        "check-departures" => call!(CheckDeparturesArgs, check_departures),
        "read-deprecation-labels" => call!(ReadDeprecationLabelsArgs, read_deprecation_labels),
        "check-promotion-coverage" => {
            call!(CheckPromotionCoverageArgs, check_promotion_coverage)
        }
        "run-generator" => call!(RunGeneratorArgs, run_generator),
        "lint-markdown" => call!(LintMarkdownArgs, lint_markdown),
        "fetch-archive" => call!(FetchArchiveArgs, fetch_archive),
        "extract-archive" => call!(ExtractArchiveArgs, extract_archive),
        "apply-manifest" => call!(ApplyManifestArgs, apply_manifest),
        "enforce-manifest" => call!(EnforceManifestArgs, enforce_manifest),
        "merge-managed-block" => call!(MergeManagedBlockArgs, merge_managed_block),
        "merge-permissions" => call!(MergePermissionsArgs, merge_permissions),
        "merge-status-hook" => call!(MergeStatusHookArgs, merge_status_hook),
        "migrate-session-file" => call!(MigrateSessionFileArgs, migrate_session_file),
        "relocate-audit-records" => call!(RelocateAuditRecordsArgs, relocate_audit_records),
        "create-scenario" => call!(CreateScenarioArgs, create_scenario),
        "label-criteria" => call!(LabelCriteriaArgs, label_criteria),
        "create-feature" => call!(CreateFeatureArgs, create_feature),
        "create-plan-artifacts" => call!(CreatePlanArtifactsArgs, create_plan_artifacts),
        "check-review-gate" => call!(CheckReviewGateArgs, check_review_gate),
        "measure-reopenings" => call!(MeasureReopeningsArgs, measure_reopenings),
        "append-question" => call!(AppendQuestionArgs, append_question),
        "append-task" => call!(AppendTaskArgs, append_task),
        "append-inbox" => call!(AppendInboxArgs, append_inbox),
        "remove-inbox-item" => call!(RemoveInboxItemArgs, remove_inbox_item),
        "register-service" => call!(RegisterServiceArgs, register_service),
        "derive-routing-candidates" => {
            call!(DeriveRoutingCandidatesArgs, derive_routing_candidates)
        }
        "check-corpus-links" => {
            call!(CheckCorpusLinksArgs, check_corpus_links)
        }
        "check-orphaned-references" => {
            call!(CheckOrphanedReferencesArgs, check_orphaned_references)
        }
        "check-step-references" => {
            call!(CheckStepReferencesArgs, check_step_references)
        }
        "check-command-flags" => {
            call!(CheckCommandFlagsArgs, check_command_flags)
        }
        "check-unfolded-specs" => call!(CheckUnfoldedSpecsArgs, check_unfolded_specs),
        "rewrite-spec-links" => call!(RewriteSpecLinksArgs, rewrite_spec_links),
        "retire-feature" => call!(RetireFeatureArgs, retire_feature),
        "invalidate-review" => call!(InvalidateReviewArgs, invalidate_review),
        "start-fix-rounds" => call!(StartFixRoundsArgs, start_fix_rounds),
        "brief-re-read" => call!(BriefReReadArgs, brief_re_read),
        "read-re-read" => call!(ReadReReadArgs, read_re_read),
        "check-prescriptions" => call!(CheckPrescriptionsArgs, check_prescriptions),
        "derive-dependencies" => {
            call!(DeriveDependenciesArgs, derive_dependencies)
        }
        "derive-references" => {
            call!(DeriveReferencesArgs, derive_references)
        }
        "check-artifacts" => call!(CheckArtifactsArgs, check_artifacts),
        "check-artifact-size" => call!(CheckArtifactSizeArgs, check_artifact_size),
        "check-owed-work" => call!(CheckOwedWorkArgs, check_owed_work),
        "check-audit-records" => call!(CheckAuditRecordsArgs, check_audit_records),
        "backfill-section-digest" => call!(BackfillSectionDigestArgs, backfill_section_digest),
        "check-unreviewed-code" => call!(CheckUnreviewedCodeArgs, check_unreviewed_code),
        "prune-tasks" => call!(PruneTasksArgs, prune_tasks),
        "prune-plan" => call!(PrunePlanArgs, prune_plan),
        "prune-review" => call!(PruneReviewArgs, prune_review),
        "rewrite-decision" => call!(RewriteDecisionArgs, rewrite_decision),
        "prune-project" => call!(PruneProjectArgs, prune_project),
        "dashboard" => call!(DashboardArgs, dashboard),
        "render-status" => call!(RenderStatusArgs, render_status),
        "read-section" => call!(ReadSectionArgs, read_section),
        "render-help" => call!(RenderHelpArgs, render_help),
        "write-session" => call!(WriteSessionArgs, write_session),
        "resolve-session" => call!(ResolveSessionArgs, resolve_session),
        "retarget-sessions" => call!(RetargetSessionsArgs, retarget_sessions),
        other => Err(DispatchError::UnknownPrimitive(other.into())),
    }
}

/// The spec file a context `path` names. A session target's `path` is the spec
/// *directory*, as `write-session` records it, and what `/analyze` reads as
/// "the spec path" is that directory's `spec.md`; a `path` naming anything
/// else is the spec file already and is returned as given.
///
/// `path` comes from the walker context, so it is contained before it is
/// probed: one that leaves the project, lexically or through a link, is
/// returned as given, for the primitive that takes it to refuse
/// (`BE-INPUT-004`; 022 task 46).
fn spec_file(repo: &Path, path: &str) -> String {
    if !primitives::leaves_project(repo, path) && repo.join(path).is_dir() {
        format!("{}/spec.md", path.trim_end_matches('/'))
    } else {
        path.to_string()
    }
}

/// Bind the list seeds an exec `/analyze` walk needs and no session carries
/// (spec 022 scenario `exec-analyze-derives-its-list-seeds`). A session
/// `write-session` writes names the target alone, and a `key=value` argument
/// binds only a string, so without these no command line could complete the
/// walk. A seeded value is used as given.
///
/// - `rule-files` — every rule file in the project's rule-file directory,
///   resolved as `discover-rule-files` resolves it. `/analyze` loads all of
///   them whatever the project's surfaces, because a citation may name a rule
///   on any surface. A directory that is absent, empty, or unreadable binds
///   none, and step 5's `examined: 0` then records each citation unexamined
///   rather than missing.
/// - `paths` — the feature directory's markdown files, step 7's lint subject,
///   as the glob `check-review-gate` lints. A scenario pair in the session
///   does not narrow it. Unbound without a `feature` to name the directory.
///
/// - `project-files` — `true`, step 17's second subject set: the four project
///   files and their parts, which `check-artifact-size` measures beside the
///   feature's artifacts (spec 063, scenario `project-files-are-measured`;
///   spec 087). The walker reads no argument from a step's text, so the
///   walk seeds the key rather than naming it.
///
/// `analyzed-at` and `analyzed-against` are not derived: the caller supplies
/// them, as `/analyze`'s host does, and a missing one fails by name at
/// `write-analysis`.
fn derive_analyze_seeds(context: &mut Map<String, Value>, repo: &Path) -> primitives::Result<()> {
    if !context.contains_key("rule-files") {
        let rule_files = match primitives::discover_rule_files::resolve_rules_dir(repo)? {
            (Some(dir), rel) => primitives::discover_rule_files::list_rule_files(&dir)
                .unwrap_or_default()
                .into_iter()
                .map(|name| Value::String(format!("{rel}/{name}")))
                .collect(),
            (None, _) => Vec::new(),
        };
        context.insert("rule-files".into(), Value::Array(rule_files));
    }
    context.entry("project-files").or_insert(Value::Bool(true));
    if !context.contains_key("paths")
        && let Some(Value::String(feature)) = context.get("feature")
    {
        let root = crate::schema::paths::Paths::load(repo)?.specs_root;
        if primitives::validate_feature_argument(repo, &root, feature).is_ok() {
            let glob =
                primitives::lint_markdown::feature_markdown_glob(&format!("{root}/{feature}"));
            context.insert("paths".into(), Value::Array(vec![Value::String(glob)]));
        }
    }
    Ok(())
}

/// Set each criterion's checkbox to its `verifyCriteria` verdict, one
/// `mark-criterion` call per verdict, and report every call's result under
/// `criteria-marked` (066 task 27): a refused call, its error with the
/// verdict's `index` and `met`, so a tick that could not be written is named
/// beside its verdict and the rest are still marked (066 task 35).
///
/// On a spec step 7.1's `read-spec` reported `done`, a not-met verdict marks
/// nothing: whether the code or the criterion is correct is the owner's to say
/// before either changes, and the walk has nobody to ask, so the criterion
/// stays as it is and `write-review` still records it not met, which leaves
/// the record blocking, the review-state drift `/{project}:analyze --fix`
/// reverts (spec 084, AC3 and AC5).
fn mark_each_verdict(
    verify: &Value,
    bindings: &Map<String, Value>,
    repo: &Path,
) -> Result<Value, DispatchError> {
    let verdicts: VerifyCriteriaResponse =
        serde_json::from_value(verify.clone()).map_err(DispatchError::BadArgs)?;
    let feature = bindings
        .get("feature")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let done = bindings
        .get("frontmatter")
        .and_then(|frontmatter| frontmatter.get("status"))
        .and_then(Value::as_str)
        == Some("done");
    let mut marked = Vec::new();
    for verdict in verdicts.results {
        if done && !verdict.met {
            continue;
        }
        let args = MarkCriterionArgs {
            feature: feature.clone(),
            criterion_index: usize::try_from(verdict.index).ok(),
            label: None,
            checked: verdict.met,
        };
        match primitives::mark_criterion::run(&args, repo) {
            Ok(result) => marked.push(serde_json::to_value(result).unwrap_or(Value::Null)),
            // A refused tick, a `spec.md` changed under it among them, leaves
            // its criterion as it was: it is reported beside its verdict and
            // the next verdict is marked (066 task 35).
            Err(error) => marked.push(serde_json::json!({
                "index": verdict.index,
                "met": verdict.met,
                "refused": error.to_string(),
            })),
        }
    }
    Ok(serde_json::json!({ "criteria-marked": marked }))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::schema::procedure::SourceRange;
    use std::io::Cursor;

    /// Spec 062, AC19/AC21: an exec walk has no host to display a session
    /// primitive's notices, so the walker turns each into a progress line.
    #[test]
    fn a_session_result_reports_everything_a_host_would_display() {
        let result = serde_json::json!({
            "notices": [{"kind": "folded", "message": "Target 1.1-a was folded into 055-a."}],
            "peers": [
                {
                    "session": "review",
                    "feature": "055-a",
                    "scenario": null,
                    "last-used": "2026-09-29T12:00:00Z"
                },
                { "session": "x", "feature": "055-a", "scenario": "edge" }
            ],
            "expired": ["old"],
            "unreadable": [".ductus/sessions/broken.toml"],
        });
        let days = crate::session::IDLE_EXPIRY.as_secs() / 86_400;
        assert_eq!(
            session_report_lines("write-session", &result),
            [
                "session notice: Target 1.1-a was folded into 055-a.".to_owned(),
                "session peer: review also targets 055-a (last used 2026-09-29T12:00:00Z)"
                    .to_owned(),
                "session peer: x also targets 055-a/edge".to_owned(),
                format!("expired session: old was idle past {days} days and removed"),
                "unreadable session file: .ductus/sessions/broken.toml".to_owned(),
            ]
        );
        let waivers = serde_json::json!({ "notices": ["waiver expired: x"] });
        assert_eq!(
            session_report_lines("process-waivers", &waivers),
            [] as [String; 0]
        );
    }

    fn loc() -> SourceRange {
        SourceRange {
            start_line: 1,
            start_col: 1,
            end_line: 1,
            end_col: 1,
        }
    }

    fn ctx_with_feature(feature: &str) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("feature".into(), Value::String(feature.into()));
        m
    }

    fn fixture_repo() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/primitives/sample-repo")
    }

    /// Registry pin: `dispatch_primitive` must handle every name in the
    /// canonical [`crate::schema::registry::PRIMITIVE_REGISTRY`]. The
    /// dispatch match is hand-written, so a primitive added to the registry
    /// (and thereby to `PRIMITIVE_NAMES` and the MCP tool names) without a dispatch
    /// arm would parse in command files but fail at execution with
    /// `unknown-primitive`. Empty args against a scratch tempdir: any
    /// outcome is acceptable except the unknown-primitive variant.
    #[test]
    fn dispatch_handles_every_registry_primitive() {
        let tmp = tempfile::tempdir().unwrap();
        // `gate-confirm` never reaches dispatch: `handle_step` intercepts its
        // step and blocks in `handle_gate`, because the step is the gate.
        for name in crate::schema::registry::PRIMITIVE_REGISTRY
            .iter()
            .filter(|name| **name != "gate-confirm")
        {
            let result = dispatch_primitive(name, &Map::new(), tmp.path());
            assert!(
                !matches!(result, Err(DispatchError::UnknownPrimitive(_))),
                "interpreter dispatch has no arm for registry primitive `{name}`"
            );
        }
    }

    /// Task 65 (scenarios/mcp-arg-unknown-field-strictness.md), exec surface:
    /// the interpreter binds each primitive's args from a clone of the whole
    /// walker context (a deliberate superset), so an unknown key — here the
    /// `snake_case` misspelling `include_body` alongside the real `feature` —
    /// is ignored, not rejected. Counterpart to the MCP-surface rejection in
    /// `tests/mcp.rs`: strictness lives only at the MCP boundary, so the exec
    /// path's superset-context binding keeps working.
    #[test]
    fn exec_path_ignores_unknown_argument_key() {
        let mut context = ctx_with_feature("001-basic");
        context.insert("include_body".into(), Value::Bool(false));
        let repo = fixture_repo();
        let result = dispatch_primitive("read-spec", &context, &repo);
        assert!(
            result.is_ok(),
            "exec path must ignore an unknown context key, got: {result:?}"
        );
    }

    /// A result past the read size whose list file cannot be read halts the
    /// walk with `lists-file-unreadable`, naming the file, and merges
    /// nothing, since a list the context lacked would read as empty (spec
    /// 080).
    #[test]
    fn a_result_whose_list_file_cannot_be_read_halts_the_walk() {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![],
        };
        let tmp = tempfile::tempdir().unwrap();
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap()
        .with_command_file("framework/bootstrap/test.md");
        let result = serde_json::json!({
            "form": "file",
            "scope-count": 2,
            "lists-file": ".ductus/results/compute-review-scope/x/gone.json",
        });
        let outcome = walker
            .take_result("compute-review-scope", result, loc(), "1", None)
            .unwrap();
        let Some(WalkOutcome::Errored { code, message }) = outcome else {
            panic!("expected the walk to halt, got {outcome:?}");
        };
        assert_eq!(code, "lists-file-unreadable");
        assert!(message.contains("gone.json"), "{message}");
        assert!(
            !walker.context.contains_key("scope-count"),
            "a halted step merges nothing"
        );
        drop(walker);
        let last: Value = serde_json::from_str(
            std::str::from_utf8(&writer)
                .unwrap()
                .lines()
                .last()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(last["type"], "error", "{last}");
        assert_eq!(last["code"], "lists-file-unreadable", "{last}");
        assert_eq!(
            last["location"]["file"], "framework/bootstrap/test.md",
            "{last}"
        );
    }

    #[test]
    fn empty_procedure_emits_complete_only() {
        let procedure = Procedure {
            command: "noop".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        assert_eq!(outcome, WalkOutcome::Complete);
        let lines: Vec<&str> = std::str::from_utf8(&writer).unwrap().lines().collect();
        assert_eq!(lines.len(), 1);
        let value: Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(value["type"], "complete");
    }

    #[test]
    fn primitive_step_dispatches_and_emits_progress() {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![Step::Primitive {
                number: StepNumber(vec![1]),
                name: "read-spec".into(),
                prose: String::new(),
                location: loc(),
            }],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            ctx_with_feature("001-basic"),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        assert_eq!(outcome, WalkOutcome::Complete);
        let lines: Vec<Value> = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["type"], "progress");
        assert_eq!(lines[0]["primitive"], "read-spec");
        assert_eq!(lines[1]["type"], "complete");
    }

    /// An error's location names the command file, repo-relative, never the
    /// command's name (`ErrorLocation.file` is a path).
    #[test]
    fn an_error_location_names_the_command_file_not_the_command() {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![Step::Primitive {
                number: StepNumber(vec![1]),
                name: "read-spec".into(),
                prose: String::new(),
                location: loc(),
            }],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            ctx_with_feature("999-nonexistent"),
            &mut reader,
            &mut writer,
        )
        .unwrap()
        .with_command_file("framework/bootstrap/test.md");
        walker.run().unwrap();
        let error: Value = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .find(|line| line["type"] == "error")
            .unwrap();
        assert_eq!(
            error["location"]["file"], "framework/bootstrap/test.md",
            "{error}"
        );
    }

    #[test]
    fn primitive_failure_emits_error_and_halts() {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![
                Step::Primitive {
                    number: StepNumber(vec![1]),
                    name: "read-spec".into(),
                    prose: String::new(),
                    location: loc(),
                },
                Step::Primitive {
                    number: StepNumber(vec![2]),
                    name: "read-tasks".into(),
                    prose: String::new(),
                    location: loc(),
                },
            ],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            ctx_with_feature("999-nonexistent"),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        match outcome {
            WalkOutcome::Errored { code, .. } => assert_eq!(code, "primitive-failure"),
            WalkOutcome::Complete => panic!("expected Errored, got Complete"),
        }
        let lines: Vec<Value> = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        // progress(read-spec), error — second primitive never runs.
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["type"], "progress");
        assert_eq!(lines[1]["type"], "error");
    }

    /// A single-request extension step: one request out, its response in.
    /// (`assessSpecQuality` fans out per rule and has its own tests.)
    #[test]
    fn extension_step_emits_llm_request_and_consumes_response() {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![Step::Extension {
                number: StepNumber(vec![1]),
                identifier: "askClarifyQuestion".into(),
                prose: String::new(),
                location: loc(),
            }],
        };
        let response = "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"answer\":\"yes\"}}\n";
        let mut reader = Cursor::new(response.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        assert_eq!(outcome, WalkOutcome::Complete);
        let lines: Vec<Value> = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        // llm-request, progress(received), complete
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0]["type"], "llm-request");
        assert_eq!(lines[0]["extension-point"], "askClarifyQuestion");
        assert_eq!(lines[0]["request-id"], "req-1");
        assert_eq!(lines[1]["type"], "progress");
        assert_eq!(lines[2]["type"], "complete");
    }

    /// `/link`'s registration step: the validated `registerService` response
    /// is written through `register-service`, bound to the response's fields
    /// alone, so a `path` the walk's context holds never reaches the write;
    /// the primitive's result joins the context.
    #[test]
    fn a_register_service_response_is_written_through_the_primitive() {
        let tmp = tempfile::tempdir().unwrap();
        let procedure = Procedure {
            command: "link".into(),
            steps: vec![Step::Extension {
                number: StepNumber(vec![2]),
                identifier: REGISTER_SERVICE.into(),
                prose: String::new(),
                location: loc(),
            }],
        };
        let response = "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"alias\":\"api\",\"repo\":\"https://h/o/api\",\"path\":\"../api\"}}\n";
        let mut reader = Cursor::new(response.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut context = Map::new();
        context.insert(
            "description".into(),
            Value::String("from the context".into()),
        );
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
        assert_eq!(
            walker.context.get("block").and_then(Value::as_str),
            Some("[services.api]\nrepo = \"https://h/o/api\"\npath = \"../api\"\n")
        );
        drop(walker);
        assert_eq!(
            std::fs::read_to_string(tmp.path().join(".ductus/config.toml")).unwrap(),
            "[services.api]\nrepo = \"https://h/o/api\"\npath = \"../api\"\n",
            "the context's description is not the response's"
        );
        let lines: Vec<Value> = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(
            lines[2]["primitive"], REGISTER_SERVICE_PRIMITIVE,
            "{lines:?}"
        );
        assert_eq!(lines.last().unwrap()["type"], "complete");
    }

    /// A registration the primitive refuses halts the walk at the step with
    /// `primitive-failure`, and nothing is written.
    #[test]
    fn a_refused_registration_halts_the_walk() {
        let tmp = tempfile::tempdir().unwrap();
        let procedure = Procedure {
            command: "link".into(),
            steps: vec![Step::Extension {
                number: StepNumber(vec![2]),
                identifier: REGISTER_SERVICE.into(),
                prose: String::new(),
                location: loc(),
            }],
        };
        let response = "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"alias\":\"api\",\"repo\":\"not a url\",\"path\":\"../api\"}}\n";
        let mut reader = Cursor::new(response.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        match walker.run().unwrap() {
            WalkOutcome::Errored { code, .. } => assert_eq!(code, "primitive-failure"),
            WalkOutcome::Complete => panic!("expected Errored, got Complete"),
        }
        assert!(!tmp.path().join(".ductus/config.toml").exists());
    }

    #[test]
    fn perform_review_emits_one_llm_request_per_pass_step() {
        // One `performReview` step per pass → one llm-request each. A skipped
        // pass is simply an absent step (this procedure carries three of the
        // five), so no request is emitted for it.
        let step = |n: u32| Step::Extension {
            number: StepNumber(vec![n]),
            identifier: "performReview".into(),
            prose: String::new(),
            location: loc(),
        };
        let procedure = Procedure {
            command: "review".into(),
            steps: vec![step(1), step(2), step(3)],
        };
        let responses = concat!(
            "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"findings\":[]}}\n",
            "{\"type\":\"llm-response\",\"request-id\":\"req-2\",\"response\":{\"findings\":[]}}\n",
            "{\"type\":\"llm-response\",\"request-id\":\"req-3\",\"response\":{\"findings\":[]}}\n",
        );
        let mut reader = Cursor::new(responses.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
        let lines: Vec<Value> = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let requests: Vec<&Value> = lines
            .iter()
            .filter(|l| l["type"] == "llm-request")
            .collect();
        assert_eq!(requests.len(), 3);
        for request in requests {
            assert_eq!(request["extension-point"], "performReview");
        }
    }

    /// Every pass's request names the scope's `re-enabled` block, the same in each, under
    /// the key `compute-review-scope`'s result leaves it in the walker's context; a walk
    /// whose scope has none names none (spec 025, AC23).
    #[test]
    fn every_review_request_names_the_re_enabled_block() {
        let block = crate::schema::primitives::ReEnabled {
            rule_files: vec!["security-backend.md".into()],
            paths: vec!["runtime/src/main.rs".into()],
            ..Default::default()
        };
        let result = serde_json::to_value(crate::schema::primitives::ComputeReviewScopeResult {
            re_enabled: Some(block.clone()),
            ..Default::default()
        })
        .unwrap();
        let step = |n: u32| Step::Extension {
            number: StepNumber(vec![n]),
            identifier: "performReview".into(),
            prose: String::new(),
            location: loc(),
        };
        let procedure = Procedure {
            command: "review".into(),
            steps: vec![step(1), step(2), step(3)],
        };
        let walk = |context: Map<String, Value>| {
            let responses = concat!(
                "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"findings\":[]}}\n",
                "{\"type\":\"llm-response\",\"request-id\":\"req-2\",\"response\":{\"findings\":[]}}\n",
                "{\"type\":\"llm-response\",\"request-id\":\"req-3\",\"response\":{\"findings\":[]}}\n",
            );
            let mut reader = Cursor::new(responses.to_string());
            let mut writer: Vec<u8> = Vec::new();
            let mut walker = Walker::new(
                &procedure,
                fixture_repo(),
                context,
                &mut reader,
                &mut writer,
            )
            .unwrap();
            assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
            std::str::from_utf8(&writer)
                .unwrap()
                .lines()
                .map(|line| serde_json::from_str::<Value>(line).unwrap())
                .filter(|line| line["type"] == "llm-request")
                .collect::<Vec<Value>>()
        };
        let mut context = Map::new();
        context.insert(
            payload::RE_ENABLED_KEY.into(),
            result[payload::RE_ENABLED_KEY].clone(),
        );
        let named = walk(context.clone());
        assert_eq!(named.len(), 3);
        for request in &named {
            assert_eq!(request["request"]["re-enabled"], serde_json::json!(block));
        }
        // A block named in RESTORED_LISTS (read back from the list file) still
        // reaches each pass through the typed `re-enabled` field.
        context.insert(
            payload::RESTORED_LISTS.into(),
            serde_json::json!([payload::RE_ENABLED_KEY]),
        );
        for request in walk(context) {
            assert_eq!(request["request"]["re-enabled"], serde_json::json!(block));
        }
        for request in walk(Map::new()) {
            assert!(request["request"].get("re-enabled").is_none(), "{request}");
        }
    }

    #[test]
    fn perform_review_findings_flow_into_write_review() {
        // Two pass steps then a write-review step: each pass's findings
        // accumulate into `context["findings"]`, which write-review consumes.
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
        )
        .unwrap();

        let procedure = Procedure {
            command: "review".into(),
            steps: vec![
                Step::Extension {
                    number: StepNumber(vec![1]),
                    identifier: "performReview".into(),
                    prose: String::new(),
                    location: loc(),
                },
                Step::Extension {
                    number: StepNumber(vec![2]),
                    identifier: "performReview".into(),
                    prose: String::new(),
                    location: loc(),
                },
                Step::Primitive {
                    number: StepNumber(vec![3]),
                    name: "write-review".into(),
                    prose: String::new(),
                    location: loc(),
                },
            ],
        };
        let responses = concat!(
            "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"findings\":[{\"rule\":\"SEC-BE-001\",\"severity\":\"must\",\"file\":\"runtime/src/a.rs\",\"line-range\":\"1-5\",\"confidence\":\"high\"}]}}\n",
            "{\"type\":\"llm-response\",\"request-id\":\"req-2\",\"response\":{\"findings\":[{\"rule\":\"QUAL-002\",\"severity\":\"should\",\"file\":\"runtime/src/b.rs\",\"line-range\":\"1-5\",\"confidence\":\"high\"}]}}\n",
        );
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert(
            "reviewed-at".into(),
            Value::String("2026-07-04T00:00:00Z".into()),
        );
        let base = review_window(tmp.path(), &["runtime/src/a.rs", "runtime/src/b.rs"]);
        context.insert("reviewed-against".into(), Value::String(base.clone()));
        context.insert("diff-base".into(), Value::String(base));

        let mut reader = Cursor::new(responses.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);

        // write-review rendered the union of both passes' findings.
        let review = std::fs::read_to_string(dir.join("review.md")).unwrap();
        assert!(review.contains("must-violations: 1"));
        assert!(review.contains("should-violations: 1"));
        assert!(review.contains("### MUST: SEC-BE-001"));
        assert!(review.contains("### SHOULD: QUAL-002"));
        // Blocking flowed into the record, which lives in review.md (spec 057).
        assert!(review.contains("blocking: true"), "{review}");
        assert!(
            !std::fs::read_to_string(dir.join("spec.md"))
                .unwrap()
                .contains("blocking:"),
            "the spec carries no review record"
        );
    }

    /// The review walk's criteria step (066 task 27, scenario
    /// `criteria-are-verified-in-review`): with nothing in the review's scope,
    /// the `verifyCriteria` request still carries every criterion, so one whose
    /// code the window does not hold is judged; a not-met verdict on a ticked
    /// criterion unticks it and makes the record blocking, and the same
    /// criterion judged met once the code is corrected is ticked again and
    /// the record clears.
    #[test]
    fn the_review_walk_judges_every_criterion_and_writes_its_tick() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n\n## Acceptance Criteria\n\n\
             - [x] AC1: The limit is never below the safety bound.\n",
        )
        .unwrap();
        let step = |number: u32, name: &str| Step::Primitive {
            number: StepNumber(vec![7, number]),
            name: name.into(),
            prose: String::new(),
            location: loc(),
        };
        let procedure = Procedure {
            command: "review".into(),
            steps: vec![
                step(0, "read-spec"),
                Step::Extension {
                    number: StepNumber(vec![7, 1]),
                    identifier: "verifyCriteria".into(),
                    prose: String::new(),
                    location: loc(),
                },
                step(2, "mark-criterion"),
                Step::Primitive {
                    number: StepNumber(vec![11]),
                    name: "write-review".into(),
                    prose: String::new(),
                    location: loc(),
                },
            ],
        };
        let walk = |met: bool| {
            let responses = format!(
                "{{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{{\"results\":[{{\"index\":0,\"met\":{met},\"note\":\"src/limits.rs `floor`\"}}]}}}}\n"
            );
            let mut context = Map::new();
            context.insert("feature".into(), Value::String("001-x".into()));
            context.insert(
                "reviewed-at".into(),
                Value::String("2026-11-18T00:00:00Z".into()),
            );
            context.insert("reviewed-against".into(), Value::String("abc1234".into()));
            context.insert("diff-base".into(), Value::String(String::new()));
            context.insert("empty-scope".into(), Value::Bool(true));
            let mut reader = Cursor::new(responses);
            let mut writer: Vec<u8> = Vec::new();
            let mut walker = Walker::new(
                &procedure,
                tmp.path().to_path_buf(),
                context,
                &mut reader,
                &mut writer,
            )
            .unwrap();
            assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
            String::from_utf8(writer).unwrap()
        };

        let stream = walk(false);
        let request = stream
            .lines()
            .find(|line| line.contains("\"verifyCriteria\""))
            .expect("a verifyCriteria request");
        assert!(
            request.contains("The limit is never below the safety bound."),
            "every criterion is judged whatever the scope holds: {request}"
        );
        let spec = std::fs::read_to_string(dir.join("spec.md")).unwrap();
        assert!(
            spec.contains("- [ ] AC1: The limit"),
            "a not-met criterion is unticked: {spec}"
        );
        let review = std::fs::read_to_string(dir.join("review.md")).unwrap();
        assert!(review.contains("blocking: true"), "{review}");
        assert!(review.contains("criteria-not-met:\n  - AC1"), "{review}");

        walk(true);
        let spec = std::fs::read_to_string(dir.join("spec.md")).unwrap();
        assert!(
            spec.contains("- [x] AC1: The limit"),
            "a met criterion is ticked: {spec}"
        );
        let review = std::fs::read_to_string(dir.join("review.md")).unwrap();
        assert!(review.contains("blocking: false"), "{review}");
        assert!(review.contains("criteria-met: 1"), "{review}");
    }

    /// The review walk's criteria steps over the spec `specs/001-x` under
    /// `root`, `read-spec` through `write-review`, with one verdict on its
    /// first criterion.
    fn criteria_walk(root: &Path, met: bool) {
        let step = |number: u32, name: &str| Step::Primitive {
            number: StepNumber(vec![7, number]),
            name: name.into(),
            prose: String::new(),
            location: loc(),
        };
        let procedure = Procedure {
            command: "review".into(),
            steps: vec![
                step(0, "read-spec"),
                Step::Extension {
                    number: StepNumber(vec![7, 1]),
                    identifier: "verifyCriteria".into(),
                    prose: String::new(),
                    location: loc(),
                },
                step(2, "mark-criterion"),
                Step::Primitive {
                    number: StepNumber(vec![11]),
                    name: "write-review".into(),
                    prose: String::new(),
                    location: loc(),
                },
            ],
        };
        let responses = format!(
            "{{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{{\"results\":[{{\"index\":0,\"met\":{met},\"note\":\"src/limits.rs `floor`\"}}]}}}}\n"
        );
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert(
            "reviewed-at".into(),
            Value::String("2026-11-18T00:00:00Z".into()),
        );
        context.insert("reviewed-against".into(), Value::String("abc1234".into()));
        context.insert("diff-base".into(), Value::String(String::new()));
        context.insert("empty-scope".into(), Value::Bool(true));
        let mut reader = Cursor::new(responses);
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            root.to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
    }

    /// Spec 084, AC3 and AC5: the review walk has nobody to ask whether a
    /// `done` spec's code or its criterion is correct, so a ticked criterion it
    /// judges not met stays ticked, no status is written, and the record still
    /// names it not met and blocks; an `in-progress` spec's is unticked.
    #[test]
    fn the_review_walk_leaves_a_done_specs_ticked_criterion_judged_not_met() {
        for (status, kept) in [("done", true), ("in-progress", false)] {
            let tmp = tempfile::tempdir().unwrap();
            let dir = tmp.path().join("specs/001-x");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("spec.md"),
                format!(
                    "---\nstatus: {status}\ndependencies: []\n---\n\n# x\n\n## Acceptance Criteria\n\n\
                     - [x] AC1: The limit is never below the safety bound.\n"
                ),
            )
            .unwrap();
            criteria_walk(tmp.path(), false);
            let spec = std::fs::read_to_string(dir.join("spec.md")).unwrap();
            let mark = if kept { "- [x] AC1" } else { "- [ ] AC1" };
            assert!(spec.contains(mark), "{status}: {spec}");
            assert!(spec.contains(&format!("status: {status}\n")), "{spec}");
            let review = std::fs::read_to_string(dir.join("review.md")).unwrap();
            assert!(review.contains("blocking: true"), "{status}: {review}");
            assert!(
                review.contains("criteria-not-met:\n  - AC1"),
                "{status}: {review}"
            );
        }
    }

    /// An exec run has no operator to disposition an observation, and a pass
    /// has no disposition to give, so the walker carries no disposition: one the reviewer's response marks `fixed` is recorded
    /// undispositioned (spec 058, AC26) — never as `fixed` without a gate —
    /// and a malformed disposition no longer fails the run over a field the
    /// walker would not use.
    #[test]
    fn perform_review_dispositions_are_not_carried_on_the_exec_path() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
        )
        .unwrap();
        let procedure = Procedure {
            command: "review".into(),
            steps: vec![
                Step::Extension {
                    number: StepNumber(vec![1]),
                    identifier: "performReview".into(),
                    prose: String::new(),
                    location: loc(),
                },
                Step::Primitive {
                    number: StepNumber(vec![2]),
                    name: "write-review".into(),
                    prose: String::new(),
                    location: loc(),
                },
            ],
        };
        let responses = "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"findings\":[],\"observations\":[{\"text\":\"perf: slow\",\"path\":\"a.rs\",\"disposition\":{\"outcome\":\"fixed\"},\"decision-key\":\"perf: slow — `a.rs`\"},{\"text\":\"bug: odd\",\"disposition\":{\"outcome\":\"wontfix\"}}]}}\n";
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert(
            "reviewed-at".into(),
            Value::String("2026-07-04T00:00:00Z".into()),
        );
        let base = review_window(tmp.path(), &["a.rs"]);
        context.insert("reviewed-against".into(), Value::String(base.clone()));
        context.insert("diff-base".into(), Value::String(base));
        let mut reader = Cursor::new(responses.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
        let review = std::fs::read_to_string(dir.join("review.md")).unwrap();
        assert!(
            review.contains(
                "dispositions:\n  fixed: 0\n  deferred: 0\n  waived: 0\n  undispositioned: 2\n"
            ),
            "{review}"
        );
    }

    /// A repository at `root` whose one commit holds what `root` holds, with each of `files`
    /// written after it, so a review window based there holds them, since a run records
    /// outcomes only on files its scope holds (spec 086, AC1). Returns that commit: the
    /// window's base and the `HEAD` its scope is resolved at.
    fn review_window(root: &std::path::Path, files: &[&str]) -> String {
        use crate::primitives::git_fixture::{commit_all, write};
        let repository = git2::Repository::init(root).unwrap();
        let base = commit_all(&repository, "chore: seed").to_string();
        for file in files {
            write(&root.join(file), "fn f() {}\n");
        }
        base
    }

    /// The walker to a `write-review` step on one `performReview` response.
    fn walk_one_review_pass(
        tmp: &std::path::Path,
        responses: &str,
        files: &[&str],
    ) -> std::io::Result<WalkOutcome> {
        let dir = tmp.join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
        )
        .unwrap();
        let procedure = Procedure {
            command: "review".into(),
            steps: vec![
                Step::Extension {
                    number: StepNumber(vec![1]),
                    identifier: "performReview".into(),
                    prose: String::new(),
                    location: loc(),
                },
                Step::Primitive {
                    number: StepNumber(vec![2]),
                    name: "write-review".into(),
                    prose: String::new(),
                    location: loc(),
                },
            ],
        };
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert(
            "reviewed-at".into(),
            Value::String("2026-07-04T00:00:00Z".into()),
        );
        let base = review_window(tmp, files);
        context.insert("reviewed-against".into(), Value::String(base.clone()));
        context.insert("diff-base".into(), Value::String(base));
        let mut reader = Cursor::new(responses.to_string());
        let mut writer: Vec<u8> = Vec::new();
        Walker::new(
            &procedure,
            tmp.to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap()
        .run()
    }

    /// A pass judging an observation a broken contract reaches the record, so what
    /// the gate reads from it holds `done` on the exec path too (spec 079). It stays
    /// undispositioned, since a pass has no disposition to give.
    #[test]
    fn perform_review_carries_a_broken_contract_to_the_record() {
        let tmp = tempfile::tempdir().unwrap();
        let responses = "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"findings\":[],\"observations\":[{\"text\":\"bug: breaks AC1\",\"path\":\"src/a.rs:4\",\"contract-break\":true},{\"text\":\"perf: slow\",\"path\":\"src/b.rs\"}]}}\n";
        assert_eq!(
            walk_one_review_pass(tmp.path(), responses, &["src/a.rs", "src/b.rs"]).unwrap(),
            WalkOutcome::Complete
        );
        let review = std::fs::read_to_string(tmp.path().join("specs/001-x/review.md")).unwrap();
        assert!(review.contains("\ncontract-breaks: 1\n"), "{review}");
        assert!(
            review.contains("open-findings:\n  - src/a.rs\n"),
            "{review}"
        );
        assert!(review.contains("undispositioned: 2\n"), "{review}");
    }

    /// Spec 079, AC34 under `ductus exec`: a pass's real bug reaches the record
    /// undispositioned and holds `done` through `open-findings` until a person decides it
    /// in an interactive run, and counts in no tier.
    #[test]
    fn perform_review_carries_a_real_bug_to_the_record() {
        let tmp = tempfile::tempdir().unwrap();
        let responses = "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"findings\":[],\"observations\":[{\"text\":\"bug: drops a row\",\"path\":\"src/a.rs:4\",\"real-bug\":true},{\"text\":\"perf: slow\",\"path\":\"src/b.rs\"}]}}\n";
        assert_eq!(
            walk_one_review_pass(tmp.path(), responses, &["src/a.rs", "src/b.rs"]).unwrap(),
            WalkOutcome::Complete
        );
        let review = std::fs::read_to_string(tmp.path().join("specs/001-x/review.md")).unwrap();
        assert!(review.contains("\ncontract-breaks: 0\n"), "{review}");
        assert!(
            review.contains("open-findings:\n  - src/a.rs\n"),
            "{review}"
        );
        assert!(review.contains("(a real bug)"), "{review}");
    }

    /// An exec `/analyze` records the tier counts its own detection produced
    /// and every live finding undispositioned (spec 058, AC26). It once bound
    /// no counts, so a spec with two blocking findings was recorded 0/0/0,
    /// clean, and fully examined. The session's `path` is the spec directory,
    /// as `write-session` records it, and the spec-reading steps bind its
    /// `spec.md`.
    #[test]
    fn an_exec_analyze_records_the_tiers_its_detection_found() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: planned\ndependencies: []\n---\n\n# x\n\n## Acceptance Criteria\n\n- [ ] it works\n",
        )
        .unwrap();
        let step = |n: u32, name: &str| Step::Primitive {
            number: StepNumber(vec![n]),
            name: name.into(),
            prose: String::new(),
            location: loc(),
        };
        let procedure = Procedure {
            command: "analyze".into(),
            steps: vec![
                step(2, "validate-frontmatter"),
                step(8, "check-artifacts"),
                step(21, "write-analysis"),
            ],
        };
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert("path".into(), Value::String("specs/001-x".into()));
        context.insert(
            "analyzed-at".into(),
            Value::String("2026-09-25T00:00:00Z".into()),
        );
        context.insert("analyzed-against".into(), Value::String("abc1234".into()));
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
        let analysis = std::fs::read_to_string(dir.join("analysis.md")).unwrap();
        // `plan.md` and `tasks.md` are both required at `planned`.
        assert!(analysis.contains("\nblocking-findings: 2\n"), "{analysis}");
        assert!(analysis.contains("\nblocking: true\n"), "{analysis}");
        assert!(analysis.contains("  undispositioned: 2\n"), "{analysis}");
    }

    /// An exec `/analyze` records an oversized artifact step 17 found as an
    /// advisory finding, undispositioned (spec 063, AC1): the walker binds
    /// the feature from the session and counts the result.
    #[test]
    fn an_exec_analyze_records_an_oversized_artifact_as_advisory() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: clarified\ndependencies: []\n---\n\n# x\n",
        )
        .unwrap();
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 100\n",
        )
        .unwrap();
        std::fs::write(dir.join("plan.md"), "x".repeat(250)).unwrap();
        let step = |n: u32, name: &str| Step::Primitive {
            number: StepNumber(vec![n]),
            name: name.into(),
            prose: String::new(),
            location: loc(),
        };
        let procedure = Procedure {
            command: "analyze".into(),
            steps: vec![step(17, "check-artifact-size"), step(21, "write-analysis")],
        };
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert("path".into(), Value::String("specs/001-x".into()));
        context.insert(
            "analyzed-at".into(),
            Value::String("2026-10-04T00:00:00Z".into()),
        );
        context.insert("analyzed-against".into(), Value::String("abc1234".into()));
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
        let analysis = std::fs::read_to_string(dir.join("analysis.md")).unwrap();
        assert!(analysis.contains("\nadvisory: 1\n"), "{analysis}");
        assert!(analysis.contains("\nblocking: false\n"), "{analysis}");
        assert!(analysis.contains("  undispositioned: 1\n"), "{analysis}");
    }

    /// An exec `/analyze` counts an integrity finding over a project file's
    /// parts as advisory (spec 087, AC6): a part under `.ductus/docs/system/`
    /// that `system.md` does not link is one advisory finding in the record,
    /// and the same part linked is none. The part is under the read size, so
    /// nothing is oversized and the finding is the whole count.
    #[test]
    fn an_exec_analyze_counts_an_unlinked_part_as_advisory() {
        let record = |index: &str| -> String {
            let repo = analyze_repo(None);
            std::fs::write(repo.path().join("specs/system.md"), index).unwrap();
            let parts = repo.path().join(".ductus/docs/system");
            std::fs::create_dir_all(&parts).unwrap();
            std::fs::write(parts.join("a.md"), "# a\n").unwrap();
            let procedure = analyze_procedure(vec![Step::Primitive {
                number: StepNumber(vec![17]),
                name: "check-artifact-size".into(),
                prose: String::new(),
                location: loc(),
            }]);
            let (outcome, envelopes) = walk_analyze(&procedure, repo.path(), None, "");
            assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
            analysis_text(repo.path())
        };
        let unlinked = record("# System\n");
        assert!(unlinked.contains("\nadvisory: 1\n"), "{unlinked}");
        assert!(unlinked.contains("\nblocking: false\n"), "{unlinked}");
        let linked = record("# System\n\n- [A](../.ductus/docs/system/a.md)\n");
        assert!(linked.contains("\nadvisory: 0\n"), "{linked}");
    }

    /// An exec `/analyze` records no finding for a shared constitution's part
    /// (spec 087, AC17): a registered checkout whose part is past the read
    /// size, and the project's own `.ductus/docs/constitution/`, the parts
    /// directory a constitution keeps in its repository, each leave the
    /// record's counts at zero, since nothing in this project can fix them.
    /// The project's own directory is exempt only because the project root
    /// holds a `constitution.md`, which marks it a shared constitution's own
    /// repository; the fixture writes one.
    #[test]
    fn an_exec_analyze_records_no_finding_for_a_shared_constitutions_part() {
        let repo = analyze_repo(None);
        std::fs::create_dir_all(repo.path().join(".ductus")).unwrap();
        std::fs::write(
            repo.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 100\n\n[constitutions.acme]\nrepo = \"https://example.test/acme\"\npath = \"gov\"\n",
        )
        .unwrap();
        let checkout = repo.path().join("gov");
        std::fs::create_dir_all(checkout.join(".ductus/docs/constitution")).unwrap();
        std::fs::write(checkout.join("constitution.md"), "# Acme\n").unwrap();
        std::fs::write(
            checkout.join(".ductus/docs/constitution/big.md"),
            "x".repeat(250),
        )
        .unwrap();
        std::fs::write(repo.path().join("constitution.md"), "# Own\n").unwrap();
        let own = repo.path().join(".ductus/docs/constitution");
        std::fs::create_dir_all(&own).unwrap();
        std::fs::write(own.join("security.md"), "# Security\n").unwrap();
        let procedure = analyze_procedure(vec![Step::Primitive {
            number: StepNumber(vec![17]),
            name: "check-artifact-size".into(),
            prose: String::new(),
            location: loc(),
        }]);
        let (outcome, envelopes) = walk_analyze(&procedure, repo.path(), None, "");
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let record = analysis_text(repo.path());
        assert!(record.contains("\nadvisory: 0\n"), "{record}");
        assert!(record.contains("\nblocking-findings: 0\n"), "{record}");
    }

    /// BE-PAYLOAD-001 under `ductus exec`: with `[artifacts] read-size-bytes`
    /// small, `check-artifact-size` returns `oversized` and `skipped` in a
    /// file, the walker restores them before the tally reads the result, and
    /// the oversized plan is still advisory and the unreadable scenario still
    /// unexamined. An unrestored file form reads as nothing oversized and
    /// nothing skipped, which looks clean.
    #[cfg(unix)]
    #[test]
    fn an_exec_analyze_counts_an_oversized_artifact_held_in_the_file_form() {
        let repo = analyze_repo(None);
        let dir = repo.path().join("specs/001-x");
        std::fs::write(dir.join("plan.md"), "x".repeat(250)).unwrap();
        std::fs::create_dir_all(dir.join("scenarios")).unwrap();
        std::os::unix::fs::symlink(dir.join("gone.md"), dir.join("scenarios/b.md")).unwrap();
        std::fs::create_dir_all(repo.path().join(".ductus")).unwrap();
        std::fs::write(
            repo.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 100\n",
        )
        .unwrap();
        let procedure = analyze_procedure(vec![Step::Primitive {
            number: StepNumber(vec![17]),
            name: "check-artifact-size".into(),
            prose: String::new(),
            location: loc(),
        }]);
        let (outcome, envelopes) = walk_analyze(&procedure, repo.path(), None, "");
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let held = std::fs::read_dir(
            repo.path()
                .join(".ductus/results/check-artifact-size/001-x"),
        )
        .expect("the file form wrote its list file")
        .count();
        assert_eq!(held, 1);
        let record = analysis_text(repo.path());
        assert!(record.contains("\nadvisory: 1\n"), "{record}");
        assert!(record.contains("  artifact-unreadable: 1\n"), "{record}");
    }

    /// An exec `/analyze` walk through `resolve-anchor` past the read size
    /// still counts the unresolved anchor: the walker reads the lists back
    /// from the list file in `take_result` before the tally, so a tally that
    /// read the result first would see `unresolved` absent and count the
    /// spec clean.
    #[test]
    fn an_exec_analyze_counts_an_unresolved_anchor_held_in_the_file_form() {
        let repo = analyze_repo(None);
        std::fs::write(
            repo.path().join("specs/001-x/spec.md"),
            "---\nstatus: clarified\ndependencies: []\n---\n\n# x\n\nSee §nowhere.\n",
        )
        .unwrap();
        std::fs::create_dir_all(repo.path().join(".ductus")).unwrap();
        std::fs::write(
            repo.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 1\n",
        )
        .unwrap();
        let procedure = analyze_procedure(vec![Step::Primitive {
            number: StepNumber(vec![4]),
            name: "resolve-anchor".into(),
            prose: String::new(),
            location: loc(),
        }]);
        let (outcome, envelopes) = walk_analyze(&procedure, repo.path(), None, "");
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let held = std::fs::read_dir(repo.path().join(".ductus/results/resolve-anchor/spec"))
            .expect("the file form wrote its list file")
            .count();
        assert_eq!(held, 1);
        let record = analysis_text(repo.path());
        assert!(record.contains("\nadvisory: 1\n"), "{record}");
    }

    /// The context an exec `/analyze` step 4 dispatches `resolve-anchor`
    /// against: `path` alone, the spec directory as a session records it.
    fn step_4_context(path: &str) -> Map<String, Value> {
        let mut context = Map::new();
        context.insert("path".into(), Value::String(path.into()));
        context
    }

    /// An exec `/analyze` step 4 judges each scenario under the spec as it
    /// judges `spec.md` (spec 067, AC8): `scenarios-examined` counts the
    /// scenario files scanned, 0 for a spec with none, which reads apart from
    /// scenarios left unread; each scenario reference carries its `path` and
    /// a scenario's unresolved anchor is listed with it; a file that is not
    /// markdown is not scanned. A scenario dispatched alone is scanned alone,
    /// with neither field.
    #[test]
    fn an_exec_step_4_scans_each_scenario_under_the_spec() {
        let repo = analyze_repo(None);
        let none = dispatch_primitive(
            "resolve-anchor",
            &step_4_context("specs/001-x"),
            repo.path(),
        )
        .unwrap();
        assert_eq!(none["scenarios-examined"], 0, "{none}");
        assert_eq!(none["anchor-target-unreadable"], 0, "{none}");
        let scenarios = repo.path().join("specs/001-x/scenarios");
        std::fs::create_dir_all(&scenarios).unwrap();
        std::fs::write(scenarios.join("a.md"), "# a\n\nSee §nowhere.\n").unwrap();
        std::fs::write(
            scenarios.join("b.md"),
            "# b\n\n## Context\n\nPer §Context.\n",
        )
        .unwrap();
        std::fs::write(scenarios.join("notes.txt"), "See §ignored.\n").unwrap();
        let result = dispatch_primitive(
            "resolve-anchor",
            &step_4_context("specs/001-x"),
            repo.path(),
        )
        .unwrap();
        assert_eq!(result["scenarios-examined"], 2, "{result}");
        assert_eq!(
            result["unresolved"],
            serde_json::json!(["specs/001-x/scenarios/a.md: nowhere"]),
            "{result}"
        );
        let paths: Vec<&str> = result["references"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|reference| reference["path"].as_str())
            .collect();
        assert_eq!(
            paths,
            ["specs/001-x/scenarios/a.md", "specs/001-x/scenarios/b.md"],
            "{result}"
        );
        assert_eq!(result["intra-document"], 1, "{result}");
        let alone = dispatch_primitive(
            "resolve-anchor",
            &step_4_context("specs/001-x/scenarios/a.md"),
            repo.path(),
        )
        .unwrap();
        assert!(alone.get("scenarios-examined").is_none(), "{alone}");
        assert!(alone["references"][0].get("path").is_none(), "{alone}");
        assert_eq!(
            alone["unresolved"],
            serde_json::json!(["nowhere"]),
            "{alone}"
        );
    }

    /// A scenario an exec step 4 cannot read, and a `scenarios/` that leaves
    /// the project, are each counted in `anchor-target-unreadable` and examine
    /// nothing, so neither reads as a spec with no scenarios (spec 067, AC8).
    #[cfg(unix)]
    #[test]
    fn an_exec_step_4_records_an_unreadable_scenario_and_directory() {
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("x.md"), "# x\n\nSee §nowhere.\n").unwrap();
        let repo = analyze_repo(None);
        let scenarios = repo.path().join("specs/001-x/scenarios");
        std::fs::create_dir_all(&scenarios).unwrap();
        std::os::unix::fs::symlink(outside.path().join("x.md"), scenarios.join("x.md")).unwrap();
        let file = dispatch_primitive(
            "resolve-anchor",
            &step_4_context("specs/001-x"),
            repo.path(),
        )
        .unwrap();
        assert_eq!(file["scenarios-examined"], 0, "{file}");
        assert_eq!(file["anchor-target-unreadable"], 1, "{file}");
        assert_eq!(file["unresolved-count"], 0, "{file}");
        let repo = analyze_repo(None);
        std::os::unix::fs::symlink(outside.path(), repo.path().join("specs/001-x/scenarios"))
            .unwrap();
        let dir = dispatch_primitive(
            "resolve-anchor",
            &step_4_context("specs/001-x"),
            repo.path(),
        )
        .unwrap();
        assert_eq!(dir["scenarios-examined"], 0, "{dir}");
        assert_eq!(dir["anchor-target-unreadable"], 1, "{dir}");
        assert_eq!(dir["unresolved-count"], 0, "{dir}");
    }

    /// The walk's tally counts a scenario's unresolved anchor as advisory, so
    /// the record of a spec whose scenario cites a missing section is not
    /// clean (spec 067, AC8). An unreadable scenario is proven at the dispatch
    /// above: a walk over one stops at `write-analysis`, which refuses a
    /// feature directory holding a link out of the project.
    #[test]
    fn an_exec_step_4_walk_counts_each_scenario_in_the_record() {
        let repo = analyze_repo(None);
        let scenarios = repo.path().join("specs/001-x/scenarios");
        std::fs::create_dir_all(&scenarios).unwrap();
        std::fs::write(scenarios.join("a.md"), "# a\n\nSee §nowhere.\n").unwrap();
        let procedure = analyze_procedure(vec![Step::Primitive {
            number: StepNumber(vec![4]),
            name: "resolve-anchor".into(),
            prose: String::new(),
            location: loc(),
        }]);
        let (outcome, envelopes) = walk_analyze(&procedure, repo.path(), None, "");
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let record = analysis_text(repo.path());
        assert!(record.contains("\nadvisory: 1\n"), "{record}");
    }

    /// An exec `/analyze` measures the project files too: the walker seeds
    /// `project-files`, so an over-limit `AGENTS.md` is one more advisory
    /// finding beside the oversized plan (spec 063, scenario
    /// `project-files-are-measured`), and an exec `/clarify` seeds nothing.
    #[test]
    fn an_exec_analyze_counts_an_oversized_project_file_and_clarify_does_not() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: clarified\ndependencies: []\n---\n\n# x\n",
        )
        .unwrap();
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 100\n",
        )
        .unwrap();
        std::fs::write(tmp.path().join("AGENTS.md"), "x".repeat(250)).unwrap();
        let step = |n: u32, name: &str| Step::Primitive {
            number: StepNumber(vec![n]),
            name: name.into(),
            prose: String::new(),
            location: loc(),
        };
        let measured = |command: &str| -> Value {
            let procedure = Procedure {
                command: command.into(),
                steps: vec![step(17, "check-artifact-size")],
            };
            let mut context = Map::new();
            context.insert("feature".into(), Value::String("001-x".into()));
            let mut reader = Cursor::new(String::new());
            let mut writer: Vec<u8> = Vec::new();
            let mut walker = Walker::new(
                &procedure,
                tmp.path().to_path_buf(),
                context,
                &mut reader,
                &mut writer,
            )
            .unwrap();
            assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
            Value::Object(walker.context.clone())
        };
        let analyze = measured("analyze");
        assert_eq!(analyze["oversized"][0]["path"], "AGENTS.md", "{analyze}");
        let clarify = measured("clarify");
        assert_eq!(
            clarify["oversized"].as_array().unwrap().len(),
            0,
            "{clarify}"
        );
    }

    /// A tempdir holding a `clarified` spec at `specs/001-x/spec.md` and, when
    /// `rules` is given, `framework/rules/quality-cross.md` carrying it.
    fn analyze_repo(rules: Option<&str>) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: clarified\ndependencies: []\n---\n\n# x\n",
        )
        .unwrap();
        if let Some(rules) = rules {
            let rules_dir = tmp.path().join("framework/rules");
            std::fs::create_dir_all(&rules_dir).unwrap();
            std::fs::write(rules_dir.join("quality-cross.md"), rules).unwrap();
        }
        tmp
    }

    /// An `assessSpecQuality` step, as `/analyze` steps 11 and 12 parse.
    fn assess_step(n: u32, prose: &str) -> Step {
        Step::Extension {
            number: StepNumber(vec![n]),
            identifier: "assessSpecQuality".into(),
            prose: prose.into(),
            location: loc(),
        }
    }

    fn assess_tier(n: u32, tier: &str) -> Step {
        assess_step(
            n,
            &format!("For every loaded {tier}-tier rule, request a semantic assessment."),
        )
    }

    /// An `/analyze` procedure of `steps` closed by `write-analysis`.
    fn analyze_procedure(mut steps: Vec<Step>) -> Procedure {
        steps.push(Step::Primitive {
            number: StepNumber(vec![20]),
            name: "write-analysis".into(),
            prose: String::new(),
            location: loc(),
        });
        Procedure {
            command: "analyze".into(),
            steps,
        }
    }

    /// Walk `procedure` over `repo` targeting `001-x`, answering from
    /// `responses`; returns the outcome and every envelope emitted.
    fn walk_analyze(
        procedure: &Procedure,
        repo: &Path,
        rule_files: Option<&[&str]>,
        responses: &str,
    ) -> (WalkOutcome, Vec<Value>) {
        walk_analyze_at(procedure, repo, rule_files, responses, "abc1234")
    }

    /// [`walk_analyze`] with the run's `analyzed-against` given.
    fn walk_analyze_at(
        procedure: &Procedure,
        repo: &Path,
        rule_files: Option<&[&str]>,
        responses: &str,
        analyzed_against: &str,
    ) -> (WalkOutcome, Vec<Value>) {
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert("path".into(), Value::String("specs/001-x".into()));
        context.insert(
            "analyzed-at".into(),
            Value::String("2026-09-27T00:00:00Z".into()),
        );
        context.insert(
            "analyzed-against".into(),
            Value::String(analyzed_against.into()),
        );
        if let Some(files) = rule_files {
            context.insert(
                "rule-files".into(),
                Value::Array(files.iter().map(|f| Value::String((*f).into())).collect()),
            );
        }
        let mut reader = Cursor::new(responses.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let outcome = Walker::new(
            procedure,
            repo.to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap()
        .run()
        .unwrap();
        let envelopes = String::from_utf8(writer)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        (outcome, envelopes)
    }

    /// One scripted `llm-response` line.
    fn llm_response(n: u32, response: &str) -> String {
        format!(
            "{{\"type\":\"llm-response\",\"request-id\":\"req-{n}\",\"response\":{response}}}\n"
        )
    }

    /// A failed assessment carrying a finding of `severity`.
    fn failed_with(severity: &str, rule: &str) -> String {
        format!(
            "{{\"passed\":false,\"finding\":{{\"severity\":\"{severity}\",\"rule-id\":\"{rule}\",\"location\":{{\"section\":\"x\",\"line\":1}},\"message\":\"m\"}}}}"
        )
    }

    fn requests(envelopes: &[Value]) -> Vec<&Value> {
        envelopes
            .iter()
            .filter(|envelope| envelope["type"] == "llm-request")
            .collect()
    }

    fn progress_at<'a>(envelopes: &'a [Value], step: &str) -> Vec<&'a str> {
        envelopes
            .iter()
            .filter(|envelope| envelope["type"] == "progress" && envelope["step"] == step)
            .filter_map(|envelope| envelope["message"].as_str())
            .collect()
    }

    /// A rule file exercising every way a rule is read: one of each tier, one
    /// carrying both keywords, one carrying neither, and one with no
    /// Verification.
    const EVERY_KIND_OF_RULE: &str = "# Quality rules\n\n## TS-A — Test rules\n\n\
        ### TS-MUST-001\n\n> Specs MUST name their constants.\n\n**Verification:** the spec names its constants.\n\n\
        ### TS-SHOULD-001\n\n> Specs SHOULD name an owner.\n\n**Verification:** the spec names an owner.\n\n\
        ### TS-BOTH-001\n\n> Lists MUST paginate and SHOULD use cursors.\n\n**Verification:** the spec paginates its lists.\n\n\
        ### TS-NONE-001\n\n> Constants live in one module.\n\n**Verification:** the spec centralizes constants.\n\n\
        ### TS-NOVER-001\n\n> Rules MUST carry a Verification.\n\n**Rationale:** none given.\n";

    /// Steps 11 and 12 ask about each loaded rule once, in the tier its
    /// Statement carries (spec 060, AC1, AC2, AC4, AC5, AC7). The MUST rule
    /// and the rule carrying both keywords are asked at step 11, the SHOULD
    /// rule at step 12, and nothing twice. A finding counts in its own tier,
    /// so the mixed rule's SHOULD-clause failure is advisory, and a failure
    /// with no finding counts in the asked rule's tier. The rule with no
    /// keyword, the rule with no Verification, and the rule file that does
    /// not exist are recorded unexamined, never asked about as nothing.
    #[test]
    fn an_exec_analyze_asks_about_each_loaded_rule_once_in_its_own_tier() {
        let repo = analyze_repo(Some(EVERY_KIND_OF_RULE));
        let procedure = analyze_procedure(vec![assess_tier(11, "MUST"), assess_tier(12, "SHOULD")]);
        let responses = [
            llm_response(1, &failed_with("must", "TS-MUST-001")),
            llm_response(2, &failed_with("should", "TS-BOTH-001")),
            llm_response(3, "{\"passed\":false}"),
        ]
        .concat();
        let (outcome, envelopes) = walk_analyze(
            &procedure,
            repo.path(),
            Some(&[
                "framework/rules/quality-cross.md",
                "framework/rules/missing.md",
            ]),
            &responses,
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        let asked: Vec<(&str, &str)> = requests(&envelopes)
            .iter()
            .map(|envelope| {
                (
                    envelope["request"]["rule"]["id"].as_str().unwrap(),
                    envelope["request"]["rule"]["severity"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            asked,
            [
                ("TS-MUST-001", "must"),
                ("TS-BOTH-001", "must"),
                ("TS-SHOULD-001", "should"),
            ]
        );
        for request in requests(&envelopes) {
            assert_eq!(request["request"]["spec-path"], "specs/001-x/spec.md");
            assert_ne!(
                request["request"]["rule"]["verification"].as_str().unwrap(),
                ""
            );
            // Every request names the files the walk loaded, so the host can
            // evaluate a "where `{file}` is also loaded" yield; the file it
            // could not read is not among them (scenario
            // `an-assessment-sees-the-loaded-rule-files`).
            assert_eq!(
                request["request"]["loaded-rule-files"],
                serde_json::json!(["quality-cross.md"])
            );
        }
        let analysis =
            std::fs::read_to_string(repo.path().join("specs/001-x/analysis.md")).unwrap();
        assert!(analysis.contains("\nblocking-findings: 1\n"), "{analysis}");
        assert!(analysis.contains("\nadvisory: 2\n"), "{analysis}");
        assert!(
            analysis.contains("  rule-assessments-not-checked: 2\n"),
            "{analysis}"
        );
        assert!(
            analysis.contains("  rule-file-unreadable: 1\n"),
            "{analysis}"
        );
    }

    /// A single-tier rule's failure counts in the rule's own tier, whatever the
    /// host labels it: a MUST-only rule labelled `should` is blocking, a
    /// SHOULD-only rule labelled `must` is advisory, and the walk still writes
    /// its record instead of aborting on `write-analysis`' refusal of a tier
    /// the rule cannot fail in (`TS-BOTH-001`, carrying both, keeps its label).
    #[test]
    fn an_exec_walk_counts_a_single_tier_rules_finding_in_the_rules_own_tier() {
        let repo = analyze_repo(Some(EVERY_KIND_OF_RULE));
        let procedure = analyze_procedure(vec![assess_tier(11, "MUST"), assess_tier(12, "SHOULD")]);
        let responses = [
            llm_response(1, &failed_with("should", "TS-MUST-001")),
            llm_response(2, &failed_with("should", "TS-BOTH-001")),
            llm_response(3, &failed_with("must", "TS-SHOULD-001")),
        ]
        .concat();
        let (outcome, _) = walk_analyze(
            &procedure,
            repo.path(),
            Some(&["framework/rules/quality-cross.md"]),
            &responses,
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        let analysis =
            std::fs::read_to_string(repo.path().join("specs/001-x/analysis.md")).unwrap();
        assert!(analysis.contains("\nblocking-findings: 1\n"), "{analysis}");
        assert!(analysis.contains("\nadvisory: 2\n"), "{analysis}");
        assert!(
            analysis.contains("TS-MUST-001: {verdict: finding, tier: must"),
            "{analysis}"
        );
        assert!(
            analysis.contains("TS-SHOULD-001: {verdict: finding, tier: should"),
            "{analysis}"
        );
        assert!(
            analysis.contains("TS-BOTH-001: {verdict: finding, tier: should"),
            "{analysis}"
        );
    }

    /// Two MUST-tier rules and one SHOULD-tier rule, none carrying both
    /// keywords, so a finding's tier is its rule's.
    const THREE_RULES: &str = "### TS-MUST-001\n\n> Specs MUST name their constants.\n\n**Verification:** Look for constants.\n\n\
        ### TS-MUST-002\n\n> Specs MUST name an owner.\n\n**Verification:** Look for an owner.\n\n\
        ### TS-SHOULD-001\n\n> Specs SHOULD name a cursor.\n\n**Verification:** Look for a cursor.\n";

    const QUALITY: &str = "framework/rules/quality-cross.md";

    fn both_steps() -> Procedure {
        analyze_procedure(vec![assess_tier(11, "MUST"), assess_tier(12, "SHOULD")])
    }

    fn analysis_text(repo: &Path) -> String {
        std::fs::read_to_string(repo.join("specs/001-x/analysis.md")).unwrap()
    }

    /// Spec 073 under `ductus exec`: step 5.1 dispatches `check-departures`,
    /// and a departure entry with no `reason:` is a Blocking finding the
    /// record counts, so the gate sees it. A well-formed entry in the same
    /// spec is no finding and adds nothing to the count.
    #[test]
    fn an_exec_walk_counts_a_malformed_departure_entry_as_blocking() {
        let repo = analyze_repo(None);
        std::fs::write(
            repo.path().join("specs/001-x/spec.md"),
            "---\nstatus: clarified\ndependencies: []\n---\n\n# x\n\n## Applicable Rules\n\n- departs: `BE-AUTHN-001`\n  - cited: §rules\n",
        )
        .unwrap();
        let procedure = analyze_procedure(vec![Step::Primitive {
            number: StepNumber(vec![5, 1]),
            name: "check-departures".into(),
            prose: String::new(),
            location: loc(),
        }]);
        let (outcome, envelopes) = walk_analyze(&procedure, repo.path(), None, "");
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert_eq!(
            progress_at(&envelopes, "5.1"),
            vec!["dispatching primitive `check-departures`"],
            "{envelopes:?}"
        );
        let record = analysis_text(repo.path());
        assert!(record.contains("\nblocking: true\n"), "{record}");
        assert!(record.contains("\nblocking-findings: 1\n"), "{record}");
    }

    /// BE-PAYLOAD-001 under `ductus exec`: with `[artifacts] read-size-bytes`
    /// small, `check-departures` returns its lists in a file, the walker
    /// restores them before the tally reads the result, and the malformed
    /// entry is still a Blocking finding. An unrestored file form reads as
    /// no findings, which looks clean.
    #[test]
    fn an_exec_walk_counts_a_departure_finding_held_in_the_file_form() {
        let repo = analyze_repo(None);
        std::fs::write(
            repo.path().join("specs/001-x/spec.md"),
            "---\nstatus: clarified\ndependencies: []\n---\n\n# x\n\n## Applicable Rules\n\n- departs: `BE-AUTHN-001`\n  - cited: §rules\n",
        )
        .unwrap();
        std::fs::create_dir_all(repo.path().join(".ductus")).unwrap();
        std::fs::write(
            repo.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 100\n",
        )
        .unwrap();
        let procedure = analyze_procedure(vec![Step::Primitive {
            number: StepNumber(vec![5, 1]),
            name: "check-departures".into(),
            prose: String::new(),
            location: loc(),
        }]);
        let (outcome, envelopes) = walk_analyze(&procedure, repo.path(), None, "");
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let held = std::fs::read_dir(repo.path().join(".ductus/results/check-departures/001-x"))
            .expect("the file form wrote its list file")
            .count();
        assert_eq!(held, 1);
        let record = analysis_text(repo.path());
        assert!(record.contains("\nblocking-findings: 1\n"), "{record}");
    }

    /// The record's rule fields, as text: what two runs must agree on.
    fn rule_lines(analysis: &str) -> Vec<&str> {
        let front = analysis.split("\n---\n").next().unwrap_or_default();
        let mut keep = false;
        front
            .lines()
            .filter(|line| {
                if !line.starts_with(' ') && !line.starts_with('-') {
                    keep = line.starts_with("rule-") || line.starts_with("unjudged-");
                }
                keep
            })
            .collect()
    }

    /// Spec 082, AC1 under `ductus exec`: a second walk over an unchanged spec
    /// sends no request for a rule whose stored verdict is current, says it
    /// reused them, and records the verdicts and counts the first did.
    #[test]
    fn a_second_exec_walk_over_an_unchanged_spec_asks_about_no_rule() {
        let repo = analyze_repo(Some(THREE_RULES));
        let responses = [
            llm_response(1, &failed_with("must", "TS-MUST-001")),
            llm_response(2, "{\"passed\":true}"),
            llm_response(3, "{\"passed\":true,\"addressed-by\":\"spec.md#x\"}"),
        ]
        .concat();
        let (first, envelopes) =
            walk_analyze(&both_steps(), repo.path(), Some(&[QUALITY]), &responses);
        assert_eq!(first, WalkOutcome::Complete);
        assert_eq!(requests(&envelopes).len(), 3);
        let before = analysis_text(repo.path());
        assert!(before.contains("\nblocking-findings: 1\n"), "{before}");
        assert!(
            before.contains("TS-MUST-001: {verdict: finding"),
            "{before}"
        );
        assert!(
            before.contains("TS-SHOULD-001: {verdict: addressed, cite: \"spec.md#x\"}"),
            "{before}"
        );

        let (second, envelopes) = walk_analyze(&both_steps(), repo.path(), Some(&[QUALITY]), "");
        assert_eq!(second, WalkOutcome::Complete);
        assert_eq!(requests(&envelopes).len(), 0, "{envelopes:?}");
        assert!(
            progress_at(&envelopes, "11")
                .iter()
                .any(|m| m.starts_with("every MUST-tier rule has a current verdict")),
            "{envelopes:?}"
        );
        assert!(
            progress_at(&envelopes, "12")
                .iter()
                .any(|m| m.starts_with("every SHOULD-tier rule has a current verdict")),
            "{envelopes:?}"
        );
        let after = analysis_text(repo.path());
        assert!(
            rule_lines(&before).len() >= 5,
            "the comparison holds the digest and both verdicts: {before}"
        );
        assert_eq!(rule_lines(&before), rule_lines(&after));
        assert!(after.contains("\nblocking-findings: 1\n"), "{after}");
        assert!(!after.contains("rule-assessments-not-checked"), "{after}");
    }

    /// Spec 082, AC7 under `ductus exec`: after an edit to one section of
    /// `spec.md`, a walk asks again about every quiet rule, the request
    /// unchanged, and counts a finding at the changed section while one at an
    /// unchanged section counts in no tier and leaves no verdict.
    #[test]
    fn an_exec_walk_after_a_section_edit_counts_only_a_finding_at_a_changed_section() {
        let repo = analyze_repo(Some(THREE_RULES));
        let spec = repo.path().join("specs/001-x/spec.md");
        let body = |scope: &str| {
            format!(
                "---\nstatus: clarified\ndependencies: []\n---\n\n# x\n\n## Goal\n\nOne.\n\n## Scope\n\n{scope}\n"
            )
        };
        std::fs::write(&spec, body("Two.")).unwrap();
        let pass = |n| llm_response(n, "{\"passed\":true}");
        let failed_at = |n, section: &str| {
            llm_response(
                n,
                &failed_with("must", "TS-MUST-001")
                    .replace("\"section\":\"x\"", &format!("\"section\":\"{section}\"")),
            )
        };
        let (_, _) = walk_analyze(
            &both_steps(),
            repo.path(),
            Some(&[QUALITY]),
            &[pass(1), pass(2), pass(3)].concat(),
        );

        std::fs::write(&spec, body("Three.")).unwrap();
        let (outcome, envelopes) = walk_analyze(
            &both_steps(),
            repo.path(),
            Some(&[QUALITY]),
            &[failed_at(1, "Goal"), pass(2), pass(3)].concat(),
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(requests(&envelopes).len(), 3, "{envelopes:?}");
        let analysis = analysis_text(repo.path());
        assert!(analysis.contains("\nblocking-findings: 0\n"), "{analysis}");
        assert!(!analysis.contains("TS-MUST-001: {verdict"), "{analysis}");
        assert!(
            analysis.contains("- TS-MUST-001 — judged a finding at `spec.md#Goal`, a section unchanged since its earlier verdict of not-fired"),
            "{analysis}"
        );

        std::fs::write(&spec, body("Four.")).unwrap();
        let (outcome, _) = walk_analyze(
            &both_steps(),
            repo.path(),
            Some(&[QUALITY]),
            &[failed_at(1, "Scope"), pass(2), pass(3)].concat(),
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        let analysis = analysis_text(repo.path());
        assert!(analysis.contains("\nblocking-findings: 1\n"), "{analysis}");
        assert!(
            analysis.contains("TS-MUST-001: {verdict: finding, tier: must, at: \"spec.md#Scope\""),
            "{analysis}"
        );
    }

    /// Spec 082, AC2 under `ductus exec`: a walk whose steps ask about fewer
    /// rules than were loaded records each rule left unjudged and a non-zero
    /// `rule-assessments-not-checked`, and one that asks about every loaded
    /// rule records neither.
    #[test]
    fn an_exec_walk_that_asks_about_fewer_rules_than_were_loaded_names_each_unjudged() {
        let repo = analyze_repo(Some(THREE_RULES));
        let only_must = analyze_procedure(vec![assess_tier(11, "MUST")]);
        let responses = [
            llm_response(1, "{\"passed\":true}"),
            llm_response(2, "{\"passed\":true}"),
        ]
        .concat();
        let (outcome, _) = walk_analyze(&only_must, repo.path(), Some(&[QUALITY]), &responses);
        assert_eq!(outcome, WalkOutcome::Complete);
        let analysis = analysis_text(repo.path());
        assert!(
            analysis.contains("unjudged-rules:\n  - TS-SHOULD-001\n"),
            "{analysis}"
        );
        assert!(
            analysis.contains("  rule-assessments-not-checked: 1\n"),
            "{analysis}"
        );

        let responses = [responses, llm_response(3, "{\"passed\":true}")].concat();
        let (outcome, _) = walk_analyze(&both_steps(), repo.path(), Some(&[QUALITY]), &responses);
        assert_eq!(outcome, WalkOutcome::Complete);
        let analysis = analysis_text(repo.path());
        assert!(!analysis.contains("unjudged-rules"), "{analysis}");
        assert!(
            !analysis.contains("rule-assessments-not-checked"),
            "{analysis}"
        );
    }

    /// Spec 082, AC5 through the walker: a rule edited between two walks over
    /// an unchanged spec is asked about again, and its file's other rules are
    /// not asked about a second time because of a rationale edit.
    #[test]
    fn an_exec_walk_asks_again_about_a_rule_that_was_edited() {
        let repo = analyze_repo(Some(THREE_RULES));
        let pass = |n| llm_response(n, "{\"passed\":true}");
        let (_, _) = walk_analyze(
            &both_steps(),
            repo.path(),
            Some(&[QUALITY]),
            &[pass(1), pass(2), pass(3)].concat(),
        );
        let file = repo.path().join(QUALITY);
        std::fs::write(&file, format!("{THREE_RULES}\n**Rationale:** Prose.\n")).unwrap();
        let (_, envelopes) = walk_analyze(&both_steps(), repo.path(), Some(&[QUALITY]), "");
        assert_eq!(
            requests(&envelopes).len(),
            0,
            "a rationale edit is no rule edit"
        );

        std::fs::write(
            &file,
            THREE_RULES.replace("Look for an owner.", "Look for owners."),
        )
        .unwrap();
        let (outcome, envelopes) = walk_analyze(
            &both_steps(),
            repo.path(),
            Some(&[QUALITY]),
            &[pass(1), pass(2), pass(3)].concat(),
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(
            requests(&envelopes).len(),
            3,
            "the edited file's rules are judged again"
        );
    }

    /// Spec 088, AC2 through the walker: after one rule's edit, made since the
    /// commit its record names, the walk asks about that rule and the rule
    /// naming it alone, the decision `discover-rule-files` and
    /// `write-analysis` share.
    #[test]
    fn an_exec_step_asks_about_an_edited_rule_and_its_namer_alone() {
        let repo = analyze_repo(None);
        let rules = repo.path().join("framework/rules/a-cross.md");
        let text = "### TS-MUST-001\n\n> Specs MUST name their constants.\n\n**Verification:** Look.\n\n\
                    ### TS-MUST-002\n\n> Specs MUST name an owner, as TS-MUST-001 asks.\n\n**Verification:** Look.\n\n\
                    ### TS-MUST-003\n\n> Specs MUST name a cursor.\n\n**Verification:** Look.\n";
        crate::primitives::git_fixture::write(&rules, text);
        let repository = git2::Repository::init(repo.path()).unwrap();
        let commit = crate::primitives::git_fixture::commit_all(&repository, "rules").to_string();
        let files = ["framework/rules/a-cross.md"];
        let must_only = analyze_procedure(vec![assess_tier(11, "MUST")]);
        let pass = |n| llm_response(n, "{\"passed\":true}");
        let (outcome, _) = walk_analyze_at(
            &must_only,
            repo.path(),
            Some(&files),
            &[pass(1), pass(2), pass(3)].concat(),
            &commit,
        );
        assert_eq!(outcome, WalkOutcome::Complete);

        std::fs::write(
            &rules,
            text.replacen(
                "**Verification:** Look.",
                "**Verification:** Look closely.",
                1,
            ),
        )
        .unwrap();
        let (outcome, envelopes) = walk_analyze_at(
            &must_only,
            repo.path(),
            Some(&files),
            &[pass(1), pass(2)].concat(),
            &commit,
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        let asked: Vec<&str> = requests(&envelopes)
            .iter()
            .map(|r| r["request"]["rule"]["id"].as_str().unwrap())
            .collect();
        assert_eq!(asked, ["TS-MUST-001", "TS-MUST-002"]);
    }

    /// A step with some current verdicts and some stale ones reuses the first
    /// and asks about the others, saying how many of each.
    #[test]
    fn an_exec_step_reuses_the_current_verdicts_and_asks_about_the_rest() {
        let repo = analyze_repo(None);
        let rules = repo.path().join("framework/rules");
        std::fs::create_dir_all(&rules).unwrap();
        let (a, b) = (rules.join("a-cross.md"), rules.join("b-cross.md"));
        let one =
            "### TS-MUST-001\n\n> Specs MUST name their constants.\n\n**Verification:** Look.\n";
        let two = "### TS-MUST-002\n\n> Specs MUST name an owner.\n\n**Verification:** Look.\n";
        std::fs::write(&a, one).unwrap();
        std::fs::write(&b, two).unwrap();
        let files = ["framework/rules/a-cross.md", "framework/rules/b-cross.md"];
        let must_only = analyze_procedure(vec![assess_tier(11, "MUST")]);
        let pass = |n| llm_response(n, "{\"passed\":true}");
        let (outcome, _) = walk_analyze(
            &must_only,
            repo.path(),
            Some(&files),
            &[pass(1), pass(2)].concat(),
        );
        assert_eq!(outcome, WalkOutcome::Complete);

        std::fs::write(&b, two.replace("Look.", "Look closely.")).unwrap();
        let (outcome, envelopes) = walk_analyze(&must_only, repo.path(), Some(&files), &pass(1));
        assert_eq!(outcome, WalkOutcome::Complete);
        let asked: Vec<&str> = requests(&envelopes)
            .iter()
            .map(|r| r["request"]["rule"]["id"].as_str().unwrap())
            .collect();
        assert_eq!(asked, ["TS-MUST-002"]);
        assert!(
            progress_at(&envelopes, "11")
                .iter()
                .any(|m| m.starts_with("reused 1 current MUST-tier verdict(s)")
                    && m.ends_with("asking about 1")),
            "{envelopes:?}"
        );
    }

    /// Spec 025, AC10 through the walker: no request asks about a rule of a
    /// file `[[review.disabled-rule-files]]` lists, and the stream names the
    /// file as a review's selection does; once the entry is gone the judged
    /// set changed, so the walk asks about every rule again; and a malformed
    /// entry halts the walk before any request (`CFG-ENV-008`).
    #[test]
    fn an_exec_analysis_asks_about_no_rule_of_a_disabled_file() {
        let repo = analyze_repo(None);
        let rules = repo.path().join("framework/rules");
        std::fs::create_dir_all(&rules).unwrap();
        std::fs::write(
            rules.join("a-cross.md"),
            "### TS-MUST-001\n\n> Specs MUST name their constants.\n\n**Verification:** Look.\n",
        )
        .unwrap();
        std::fs::write(
            rules.join("team-cross.md"),
            "### TS-MUST-002\n\n> Specs MUST name an owner.\n\n**Verification:** Look.\n",
        )
        .unwrap();
        let files = [
            "framework/rules/a-cross.md",
            "framework/rules/team-cross.md",
        ];
        let must_only = analyze_procedure(vec![assess_tier(11, "MUST")]);
        let pass = |n| llm_response(n, "{\"passed\":true}");
        let asked = |envelopes: &[Value]| -> Vec<String> {
            requests(envelopes)
                .iter()
                .map(|r| r["request"]["rule"]["id"].as_str().unwrap().to_string())
                .collect()
        };
        let config = repo.path().join(".ductus/config.toml");
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        let entry = "[[review.disabled-rule-files]]\nfile = \"team-cross.md\"\n";
        std::fs::write(
            &config,
            format!("{entry}reason = \"Owners are named elsewhere.\"\n"),
        )
        .unwrap();

        let (outcome, envelopes) = walk_analyze(&must_only, repo.path(), Some(&files), &pass(1));
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(asked(&envelopes), ["TS-MUST-001"]);
        // A load-conditioned yield reads the disabled file as not loaded.
        assert_eq!(
            requests(&envelopes)[0]["request"]["loaded-rule-files"],
            serde_json::json!(["a-cross.md"])
        );
        assert!(
            progress_at(&envelopes, "11").contains(
                &"disabled-rule-file: team-cross.md — Owners are named elsewhere. (.ductus/config.toml)"
            ),
            "{envelopes:?}"
        );
        let record = std::fs::read_to_string(repo.path().join("specs/001-x/analysis.md")).unwrap();
        assert!(!record.contains("team-cross.md"), "{record}");
        assert!(!record.contains("TS-MUST-002"), "{record}");

        std::fs::remove_file(&config).unwrap();
        let (outcome, envelopes) = walk_analyze(
            &must_only,
            repo.path(),
            Some(&files),
            &[pass(1), pass(2)].concat(),
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(asked(&envelopes), ["TS-MUST-001", "TS-MUST-002"]);
        assert!(
            !progress_at(&envelopes, "11")
                .iter()
                .any(|m| m.starts_with("disabled-rule-file")),
            "{envelopes:?}"
        );

        // A changed spec leaves no verdict current, so only the halt at the
        // rule load keeps the walk from asking, not reuse, and not the
        // record's own halt after it.
        std::fs::write(&config, entry).unwrap();
        std::fs::write(
            repo.path().join("specs/001-x/spec.md"),
            "---\nstatus: clarified\ndependencies: []\n---\n\n# x\n\n## Goal\n\nChanged.\n",
        )
        .unwrap();
        let (outcome, envelopes) = walk_analyze(&must_only, repo.path(), Some(&files), "");
        let WalkOutcome::Errored { message, .. } = &outcome else {
            panic!("{outcome:?}");
        };
        assert!(
            message.contains("[[review.disabled-rule-files]] entry [0]"),
            "{message}"
        );
        assert_eq!(asked(&envelopes), [] as [String; 0]);
    }

    /// Spec 025, AC11, AC12, AC13 and AC19 through the walker: no request
    /// asks about a rule a `[[review.disabled-rules]]` entry disables, each
    /// request names it beside `loaded-rule-files`, the stream names it as it
    /// names a disabled file, and the record lists it; while it stays
    /// disabled nothing is asked again, the rule naming it included; re-enabled
    /// over an unchanged spec, it and the rule naming it alone are asked about
    /// again, never read as not fired; and a malformed entry halts the walk
    /// before any request (`CFG-ENV-008`), mapped as every config error is.
    #[test]
    fn an_exec_analysis_names_a_disabled_rule_and_halts_on_a_malformed_rule_entry() {
        let repo = analyze_repo(None);
        let rules = repo.path().join("framework/rules");
        std::fs::create_dir_all(&rules).unwrap();
        std::fs::write(
            rules.join("a-cross.md"),
            "### TS-MUST-001\n\n> Specs MUST name their constants.\n\n**Verification:** Look.\n\n\
             ### TS-MUST-002\n\n> Specs MUST name an owner.\n\n**Verification:** Look.\n\n\
             ### TS-MUST-003\n\n> Specs MUST name a team, as TS-MUST-002 asks.\n\n**Verification:** Look.\n",
        )
        .unwrap();
        let files = ["framework/rules/a-cross.md"];
        let must_only = analyze_procedure(vec![assess_tier(11, "MUST")]);
        let pass = |n| llm_response(n, "{\"passed\":true}");
        let config = repo.path().join(".ductus/config.toml");
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        let entry = "[[review.disabled-rules]]\nrule = \"TS-MUST-002\"\n";
        std::fs::write(
            &config,
            format!("{entry}reason = \"Owners are named elsewhere.\"\n"),
        )
        .unwrap();
        let asked = |envelopes: &[Value]| -> Vec<String> {
            requests(envelopes)
                .iter()
                .map(|r| r["request"]["rule"]["id"].as_str().unwrap().to_string())
                .collect()
        };
        let (outcome, envelopes) = walk_analyze(
            &must_only,
            repo.path(),
            Some(&files),
            &[pass(1), pass(2)].concat(),
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(asked(&envelopes), ["TS-MUST-001", "TS-MUST-003"]);
        assert_eq!(
            requests(&envelopes)[0]["request"]["disabled-rules"],
            serde_json::json!(["TS-MUST-002"])
        );
        assert!(
            progress_at(&envelopes, "11").contains(
                &"disabled-rule: TS-MUST-002 — Owners are named elsewhere. (.ductus/config.toml)"
            ),
            "{envelopes:?}"
        );
        let record = std::fs::read_to_string(repo.path().join("specs/001-x/analysis.md")).unwrap();
        assert!(
            record.contains("disabled-rules:\n  - TS-MUST-002\n"),
            "{record}"
        );
        assert!(!record.contains("unjudged-rules"), "{record}");

        // Still disabled, over the unchanged spec: every verdict is current.
        let (outcome, envelopes) = walk_analyze(&must_only, repo.path(), Some(&files), "");
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(asked(&envelopes), [] as [String; 0]);

        // Re-enabled over the unchanged spec: the rule and the rule naming it
        // alone are asked about, and the request names no disabled rule.
        std::fs::remove_file(&config).unwrap();
        let (outcome, envelopes) = walk_analyze(
            &must_only,
            repo.path(),
            Some(&files),
            &[pass(1), pass(2)].concat(),
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(asked(&envelopes), ["TS-MUST-002", "TS-MUST-003"]);
        assert!(
            requests(&envelopes)[0]["request"]
                .get("disabled-rules")
                .is_none(),
            "{envelopes:?}"
        );

        // A changed spec leaves no verdict current, so only the halt at the
        // rule load keeps the walk from asking.
        std::fs::write(&config, entry).unwrap();
        std::fs::write(
            repo.path().join("specs/001-x/spec.md"),
            "---\nstatus: clarified\ndependencies: []\n---\n\n# x\n\n## Goal\n\nChanged.\n",
        )
        .unwrap();
        let (outcome, envelopes) = walk_analyze(&must_only, repo.path(), Some(&files), "");
        let WalkOutcome::Errored { message, .. } = &outcome else {
            panic!("{outcome:?}");
        };
        assert!(
            message.contains("[[review.disabled-rules]] entry [0]")
                && message.contains("`reason` is missing"),
            "{message}"
        );
        assert!(requests(&envelopes).is_empty(), "{envelopes:?}");
    }

    /// Spec 073 through the walker: a rule the spec holds a departure entry
    /// for is waived on a failure and on a pass citing a heading, never a
    /// finding, so `blocking-findings` stays 0, and a rule with no entry
    /// still fails as before. The tmp repo has no history, so the entry is
    /// `unattributed`.
    #[test]
    fn an_exec_walk_records_a_departed_rule_that_fires_as_waived() {
        let entry = "\n## Applicable Rules\n\n- departs: `TS-MUST-001`\n  - reason: decided in advance\n  - cited: §shared\n";
        for first in [
            failed_with("must", "TS-MUST-001"),
            "{\"passed\":true,\"addressed-by\":\"spec.md#x\"}".to_string(),
        ] {
            let repo = analyze_repo(Some(THREE_RULES));
            std::fs::write(
                repo.path().join("specs/001-x/spec.md"),
                format!("---\nstatus: clarified\ndependencies: []\n---\n\n# x\n{entry}"),
            )
            .unwrap();
            let responses = [
                llm_response(1, &first),
                llm_response(2, &failed_with("must", "TS-MUST-002")),
                llm_response(3, "{\"passed\":true}"),
            ]
            .concat();
            let (outcome, _) =
                walk_analyze(&both_steps(), repo.path(), Some(&[QUALITY]), &responses);
            assert_eq!(outcome, WalkOutcome::Complete);
            let analysis = analysis_text(repo.path());
            assert!(
                analysis.contains(
                    "TS-MUST-001: {verdict: waived, reason: \"decided in advance\", decided-by: \"unattributed\", cited: \"§shared\"}"
                ),
                "{analysis}"
            );
            assert!(
                analysis.contains("TS-MUST-002: {verdict: finding"),
                "{analysis}"
            );
            assert!(analysis.contains("\nblocking-findings: 1\n"), "{analysis}");

            // A second walk over the unchanged spec reuses the waiver as a
            // fired verdict that is no finding: the finding of the rule with
            // no entry is the one blocking finding it reports again.
            let (outcome, envelopes) =
                walk_analyze(&both_steps(), repo.path(), Some(&[QUALITY]), "");
            assert_eq!(outcome, WalkOutcome::Complete);
            assert_eq!(requests(&envelopes).len(), 0);
            let again = analysis_text(repo.path());
            assert!(again.contains("TS-MUST-001: {verdict: waived"), "{again}");
            assert!(again.contains("\nblocking-findings: 1\n"), "{again}");
        }
    }

    /// A rule carrying MUST and SHOULD, failing on its SHOULD clause and on
    /// its MUST clause: each counts in the finding's own tier, the record
    /// floors it there, and a second walk reports the stored finding in that
    /// tier without asking (spec 082, spec 060).
    #[test]
    fn a_mixed_rule_counts_floors_and_is_reused_in_the_tier_it_failed_in() {
        let mixed = "### TS-BOTH-001\n\n> Lists MUST paginate and SHOULD use cursors.\n\n**Verification:** Look.\n";
        for (severity, blocking, advisory) in [("should", 0, 1), ("must", 1, 0)] {
            let repo = analyze_repo(Some(mixed));
            let (outcome, _) = walk_analyze(
                &both_steps(),
                repo.path(),
                Some(&[QUALITY]),
                &llm_response(1, &failed_with(severity, "TS-BOTH-001")),
            );
            assert_eq!(outcome, WalkOutcome::Complete, "{severity}");
            let first = analysis_text(repo.path());
            assert!(
                first.contains(&format!("\nblocking-findings: {blocking}\n")),
                "{first}"
            );
            assert!(
                first.contains(&format!("\nadvisory: {advisory}\n")),
                "{first}"
            );
            assert!(
                first.contains(&format!("{{verdict: finding, tier: {severity},")),
                "{first}"
            );

            let (outcome, envelopes) =
                walk_analyze(&both_steps(), repo.path(), Some(&[QUALITY]), "");
            assert_eq!(outcome, WalkOutcome::Complete);
            assert_eq!(requests(&envelopes).len(), 0);
            let second = analysis_text(repo.path());
            assert!(
                second.contains(&format!("\nblocking-findings: {blocking}\n")),
                "{second}"
            );
            assert!(
                second.contains(&format!("\nadvisory: {advisory}\n")),
                "{second}"
            );
        }
    }

    /// Spec 082, AC6 through the walker: a pass citing a heading the spec does
    /// not hold is recorded among the rules left unjudged, never as
    /// `addressed`, while one citing a heading it holds is stored.
    #[test]
    fn an_exec_pass_citing_a_missing_heading_is_recorded_unjudged() {
        let repo = analyze_repo(Some(THREE_RULES));
        let responses = [
            llm_response(1, "{\"passed\":true,\"addressed-by\":\"spec.md#x\"}"),
            llm_response(
                2,
                "{\"passed\":true,\"addressed-by\":\"spec.md#No such heading\"}",
            ),
            llm_response(3, "{\"passed\":true,\"addressed-by\":\"tasks.md#x\"}"),
        ]
        .concat();
        let (outcome, _) = walk_analyze(&both_steps(), repo.path(), Some(&[QUALITY]), &responses);
        assert_eq!(outcome, WalkOutcome::Complete);
        let analysis = analysis_text(repo.path());
        assert!(
            analysis.contains("TS-MUST-001: {verdict: addressed"),
            "{analysis}"
        );
        assert!(!analysis.contains("TS-MUST-002: {"), "{analysis}");
        assert!(
            analysis.contains("unjudged-rules:\n  - TS-MUST-002\n  - TS-SHOULD-001\n"),
            "{analysis}"
        );
        assert!(
            analysis.contains("  rule-assessments-not-checked: 2\n"),
            "{analysis}"
        );
    }

    /// A response that fails validation partway through a step's rules halts
    /// the walk before `write-analysis`, so no record is written — never a
    /// partial one counting only the rules answered so far.
    #[test]
    fn a_malformed_response_partway_through_the_rules_writes_no_record() {
        let repo = analyze_repo(Some(
            "### TS-MUST-001\n\n> A MUST.\n\n**Verification:** one.\n\n\
             ### TS-MUST-002\n\n> Another MUST.\n\n**Verification:** two.\n",
        ));
        let procedure = analyze_procedure(vec![assess_tier(11, "MUST")]);
        let responses = [
            llm_response(1, "{\"passed\":true}"),
            llm_response(2, "{\"passed\":\"no\"}"),
        ]
        .concat();
        let (outcome, _) = walk_analyze(&procedure, repo.path(), None, &responses);
        assert!(
            matches!(&outcome, WalkOutcome::Errored { code, .. } if code == "schema-mismatch"),
            "{outcome:?}"
        );
        assert!(!repo.path().join("specs/001-x/analysis.md").exists());
    }

    /// A project config that stops parsing after the walk began halts the
    /// first assessment step, naming why, instead of judging every rule
    /// against a feature that has no record (`CFG-ENV-008`; spec 022 task 41).
    #[test]
    fn an_assessment_step_halts_when_the_project_config_stops_parsing() {
        let repo = analyze_repo(Some(
            "### TS-MUST-001\n\n> A MUST.\n\n**Verification:** one.\n",
        ));
        let procedure = analyze_procedure(vec![assess_tier(11, "MUST")]);
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert("path".into(), Value::String("specs/001-x".into()));
        context.insert(
            "rule-files".into(),
            serde_json::json!(["framework/rules/quality-cross.md"]),
        );
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            repo.path().to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        std::fs::create_dir_all(repo.path().join(".ductus")).unwrap();
        std::fs::write(repo.path().join(".ductus/config.toml"), "[paths\n").unwrap();
        let outcome = walker.run().unwrap();
        assert!(
            matches!(&outcome, WalkOutcome::Errored { code, .. } if code == "config-unreadable"),
            "{outcome:?}"
        );
        let emitted = String::from_utf8(writer).unwrap();
        assert!(emitted.contains("config-unreadable"), "{emitted}");
        assert!(!emitted.contains("llm-request"), "{emitted}");
    }

    /// With no rule loaded, steps 11 and 12 send no request and each records
    /// one target unexamined, and the stream says so at each step rather than
    /// passing over it in silence.
    #[test]
    fn with_no_rule_loaded_each_step_asks_nothing_and_records_itself() {
        let repo = analyze_repo(None);
        let procedure = analyze_procedure(vec![assess_tier(11, "MUST"), assess_tier(12, "SHOULD")]);
        let (outcome, envelopes) = walk_analyze(&procedure, repo.path(), None, "");
        assert_eq!(outcome, WalkOutcome::Complete);
        assert!(requests(&envelopes).is_empty(), "{envelopes:?}");
        for step in ["11", "12"] {
            assert!(
                progress_at(&envelopes, step)
                    .iter()
                    .any(|message| message.starts_with("no rule loaded")),
                "step {step}: {envelopes:?}"
            );
        }
        let analysis =
            std::fs::read_to_string(repo.path().join("specs/001-x/analysis.md")).unwrap();
        assert!(
            analysis.contains("  rule-assessments-not-checked: 2\n"),
            "{analysis}"
        );
    }

    /// A tier with no loaded rule, beside one that has rules, records nothing:
    /// every loaded rule was asked about. A step whose prose names no MUST or
    /// SHOULD tier cannot know which rules it covers, so it asks about none
    /// and records itself unexamined.
    #[test]
    fn an_empty_tier_records_nothing_and_a_step_naming_no_tier_is_unexamined() {
        let repo = analyze_repo(Some(
            "### TS-MUST-001\n\n> A MUST.\n\n**Verification:** one.\n",
        ));
        let procedure = analyze_procedure(vec![
            assess_tier(11, "MUST"),
            assess_tier(12, "SHOULD"),
            assess_step(13, "For every loaded rule, request a semantic assessment."),
        ]);
        let (outcome, envelopes) = walk_analyze(
            &procedure,
            repo.path(),
            None,
            &llm_response(1, "{\"passed\":true}"),
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(requests(&envelopes).len(), 1, "{envelopes:?}");
        assert!(
            progress_at(&envelopes, "12")
                .iter()
                .any(|message| message.starts_with("no SHOULD-tier rule")),
            "{envelopes:?}"
        );
        assert!(!progress_at(&envelopes, "13").is_empty(), "{envelopes:?}");
        let analysis =
            std::fs::read_to_string(repo.path().join("specs/001-x/analysis.md")).unwrap();
        assert!(
            analysis.contains("  rule-assessments-not-checked: 1\n"),
            "{analysis}"
        );
        assert!(analysis.contains("\nblocking-findings: 0\n"), "{analysis}");
    }

    /// Walk one `askClarifyQuestion` step over the `analyze_repo` spec with
    /// `open-questions` seeded as given (absent when `None`), answering from
    /// `responses`.
    fn walk_clarify(questions: Option<Value>, responses: &str) -> (WalkOutcome, Vec<Value>) {
        let seeds: Vec<(&str, Value)> = questions
            .map(|questions| ("open-questions", questions))
            .into_iter()
            .collect();
        let (outcome, envelopes, _) = walk_clarify_seeded(&seeds, responses);
        (outcome, envelopes)
    }

    /// Walk one `askClarifyQuestion` step over the `analyze_repo` spec, its
    /// context seeded with `seeds` beside the target, answering from
    /// `responses`; returns the walker's context as the walk left it too.
    fn walk_clarify_seeded(
        seeds: &[(&str, Value)],
        responses: &str,
    ) -> (WalkOutcome, Vec<Value>, Map<String, Value>) {
        walk_clarify_in(seeds, responses, |_| {})
    }

    /// A scenario carrying two open questions.
    const SCENARIO_WITH_QUESTIONS: &str = "---\nsection: \"x\"\n---\n\n# retry\n\n\
         ## Open Questions\n\n- What limit?\n- How long?\n\n## Resolved Questions\n\n*None yet.*\n";

    /// [`walk_clarify_seeded`] over the `analyze_repo` spec with two
    /// scenarios, `retry` carrying [`SCENARIO_WITH_QUESTIONS`] and `other` one
    /// question of its own, after `setup` has changed the repo.
    fn walk_clarify_in(
        seeds: &[(&str, Value)],
        responses: &str,
        setup: impl FnOnce(&Path),
    ) -> (WalkOutcome, Vec<Value>, Map<String, Value>) {
        let repo = analyze_repo(None);
        let scenarios = repo.path().join("specs/001-x/scenarios");
        std::fs::create_dir_all(&scenarios).unwrap();
        std::fs::write(scenarios.join("retry.md"), SCENARIO_WITH_QUESTIONS).unwrap();
        std::fs::write(
            scenarios.join("other.md"),
            "# other\n\n## Open Questions\n\n- Whose?\n",
        )
        .unwrap();
        setup(repo.path());
        let procedure = Procedure {
            command: "clarify".into(),
            steps: vec![Step::Extension {
                number: StepNumber(vec![6]),
                identifier: "askClarifyQuestion".into(),
                prose: "Resolve open questions one at a time.".into(),
                location: loc(),
            }],
        };
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert("path".into(), Value::String("specs/001-x".into()));
        for (key, value) in seeds {
            context.insert((*key).into(), value.clone());
        }
        let mut reader = Cursor::new(responses.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            repo.path().to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        let context = std::mem::take(&mut walker.context);
        drop(walker);
        let envelopes = String::from_utf8(writer)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        (outcome, envelopes, context)
    }

    /// Clarify step 6 is one round trip per open question (spec 022,
    /// scenario `exec-clarify-asks-each-open-question`): each question
    /// `read-spec` returned is asked, in its order, never only the first.
    #[test]
    fn an_exec_clarify_asks_each_open_question_in_order() {
        let responses = [
            llm_response(1, "{\"answer\":\"first\"}"),
            llm_response(2, "{\"answer\":\"second\"}"),
        ]
        .concat();
        let (outcome, envelopes) = walk_clarify(
            Some(serde_json::json!([{ "text": "Which store?" }, { "text": "What limit?" }])),
            &responses,
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        let asked: Vec<&str> = requests(&envelopes)
            .iter()
            .map(|envelope| envelope["request"]["question"]["text"].as_str().unwrap())
            .collect();
        assert_eq!(asked, ["Which store?", "What limit?"]);
        assert_eq!(progress_at(&envelopes, "6").len(), 2, "{envelopes:?}");
    }

    /// A feature-targeted clarify asks the scenarios' open questions after
    /// the spec body's, each request naming the scenario file its answer is
    /// written to, and a body question naming none, and leaves the body's
    /// list and count as `read-spec` gave them (spec 046, AC33).
    #[test]
    fn an_exec_clarify_asks_each_scenario_question_after_the_bodys_naming_its_file() {
        let responses = [
            llm_response(1, "{\"answer\":\"first\"}"),
            llm_response(2, "{\"answer\":\"second\"}"),
        ]
        .concat();
        let (outcome, envelopes, context) = walk_clarify_seeded(
            &[
                (
                    "open-questions",
                    serde_json::json!([{ "text": "Which store?" }]),
                ),
                ("open-questions-count", serde_json::json!(1)),
                (
                    "scenario-open-questions",
                    serde_json::json!([{ "scenario": "retry", "file": "retry.md", "text": "What limit?" }]),
                ),
            ],
            &responses,
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        let sent = requests(&envelopes);
        assert_eq!(sent.len(), 2, "{envelopes:?}");
        assert_eq!(sent[0]["request"]["question"]["text"], "Which store?");
        assert!(
            sent[0]["request"]["question"]
                .get("scenario-path")
                .is_none(),
            "{envelopes:?}"
        );
        assert_eq!(sent[1]["request"]["question"]["text"], "What limit?");
        assert_eq!(
            sent[1]["request"]["question"]["scenario-path"],
            "specs/001-x/scenarios/retry.md"
        );
        // The scenario's question never joins the body's: the count a gate
        // branch turns on is still the body's alone.
        assert_eq!(
            context["open-questions"],
            serde_json::json!([{ "text": "Which store?" }])
        );
        assert_eq!(context["open-questions-count"], 1);
    }

    /// A spec whose body holds no open question still has its scenario's
    /// asked: the body's empty list no longer means nothing to ask.
    #[test]
    fn an_exec_clarify_with_only_a_scenario_question_asks_it() {
        let (outcome, envelopes, _) = walk_clarify_seeded(
            &[
                ("open-questions", serde_json::json!([])),
                (
                    "scenario-open-questions",
                    serde_json::json!([{ "scenario": "retry", "file": "retry.md", "text": "What limit?" }]),
                ),
            ],
            &llm_response(1, "{\"answer\":\"sixty\"}"),
        );
        assert_eq!(outcome, WalkOutcome::Complete);
        let sent = requests(&envelopes);
        assert_eq!(sent.len(), 1, "{envelopes:?}");
        assert_eq!(sent[0]["request"]["question"]["text"], "What limit?");
        assert_eq!(
            sent[0]["request"]["question"]["scenario-path"],
            "specs/001-x/scenarios/retry.md"
        );
    }

    /// A scenario-targeted clarify asks its own scenario's open questions
    /// alone, read from the scenario's file, each naming that file, as
    /// `clarify.md` steps 1, 6 and 14 say: neither the spec body's nor another
    /// scenario's, whatever the context holds (022 task 69).
    #[test]
    fn a_scenario_targeted_exec_clarify_asks_its_own_scenarios_questions_alone() {
        let responses = [
            llm_response(1, "{\"answer\":\"first\"}"),
            llm_response(2, "{\"answer\":\"second\"}"),
        ]
        .concat();
        let (outcome, envelopes, _) = walk_clarify_seeded(
            &[
                ("scenario", Value::String("retry".into())),
                (
                    "scenario-path",
                    Value::String("specs/001-x/scenarios/retry.md".into()),
                ),
                (
                    "open-questions",
                    serde_json::json!([{ "text": "Which store?" }]),
                ),
                (
                    "scenario-open-questions",
                    serde_json::json!([{ "scenario": "other", "file": "other.md", "text": "Whose?" }]),
                ),
            ],
            &responses,
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let sent = requests(&envelopes);
        let asked: Vec<&str> = sent
            .iter()
            .map(|envelope| envelope["request"]["question"]["text"].as_str().unwrap())
            .collect();
        assert_eq!(asked, ["What limit?", "How long?"], "{envelopes:?}");
        for request in sent {
            assert_eq!(
                request["request"]["question"]["scenario-path"],
                "specs/001-x/scenarios/retry.md"
            );
        }
    }

    /// A feature holding a link that leaves the project, anywhere beneath its
    /// directory, is refused as `read-spec` refuses it, before its targeted
    /// scenario, a plain file, is read (022 task 69).
    #[cfg(unix)]
    #[test]
    fn a_scenario_targeted_exec_clarify_reads_no_scenario_of_a_feature_holding_an_outward_link() {
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("notes.md"), "# notes\n").unwrap();
        let (outcome, envelopes, _) = walk_clarify_in(
            &[
                ("scenario", Value::String("retry".into())),
                (
                    "scenario-path",
                    Value::String("specs/001-x/scenarios/retry.md".into()),
                ),
            ],
            "",
            |repo| {
                std::os::unix::fs::symlink(
                    outside.path().join("notes.md"),
                    repo.join("specs/001-x/notes.md"),
                )
                .unwrap();
            },
        );
        let WalkOutcome::Errored { code, message } = outcome else {
            panic!("expected the walk to halt, got {outcome:?}: {envelopes:?}");
        };
        assert_eq!(code, "path-outside-project", "{message}");
        assert!(requests(&envelopes).is_empty(), "{envelopes:?}");
    }

    /// A targeted scenario that is a link leaving the project, inside a
    /// `scenarios/` the feature check's walk cannot list, is refused by the
    /// path's own check, which that walk leaves to it (022 task 69).
    #[cfg(unix)]
    #[test]
    fn a_scenario_targeted_exec_clarify_reads_no_outward_link_in_an_unlistable_scenarios_directory()
    {
        use std::os::unix::fs::PermissionsExt;
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("away.md"), SCENARIO_WITH_QUESTIONS).unwrap();
        let mut scenarios = None;
        let (outcome, envelopes, _) = walk_clarify_in(
            &[
                ("scenario", Value::String("away".into())),
                (
                    "scenario-path",
                    Value::String("specs/001-x/scenarios/away.md".into()),
                ),
            ],
            "",
            |repo| {
                let dir = repo.join("specs/001-x/scenarios");
                std::os::unix::fs::symlink(outside.path().join("away.md"), dir.join("away.md"))
                    .unwrap();
                std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o100)).unwrap();
                scenarios = Some(dir);
            },
        );
        if let Some(dir) = scenarios {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let WalkOutcome::Errored { code, message } = outcome else {
            panic!("expected the walk to halt, got {outcome:?}: {envelopes:?}");
        };
        assert_eq!(code, "path-outside-project", "{message}");
        assert!(requests(&envelopes).is_empty(), "{envelopes:?}");
    }

    /// A scenario-targeted clarify whose scenario cannot be read halts before
    /// step 6 asks anything, naming the path: a session naming no file, a file
    /// outside the feature's `scenarios/`, a missing file, and one that leaves
    /// the project each halt, never reading as a scenario with no question.
    #[test]
    fn a_scenario_targeted_exec_clarify_halts_on_a_scenario_it_cannot_read() {
        for (path, reason) in [
            (None, "names no scenario-path"),
            (Some("specs/001-x/retry.md"), "not a scenario of `001-x`"),
            (
                Some("specs/002-y/scenarios/retry.md"),
                "not a scenario of `001-x`",
            ),
            (Some("specs/001-x/scenarios/gone.md"), "No such file"),
            (
                Some("specs/001-x/scenarios/.."),
                "not a scenario of `001-x`",
            ),
            (Some("specs/001-x/scenarios/."), "not a scenario of `001-x`"),
        ] {
            let mut seeds = vec![("scenario", Value::String("retry".into()))];
            if let Some(path) = path {
                seeds.push(("scenario-path", Value::String(path.into())));
            }
            let (outcome, envelopes, _) = walk_clarify_seeded(&seeds, "");
            let WalkOutcome::Errored { code, message } = outcome else {
                panic!("{path:?}: expected the walk to halt, got {outcome:?}: {envelopes:?}");
            };
            assert_eq!(code, "scenario-unreadable", "{path:?}: {message}");
            assert!(message.contains(reason), "{path:?}: {message}");
            assert!(requests(&envelopes).is_empty(), "{path:?}: {envelopes:?}");
        }
    }

    /// A targeted scenario that is a link leaving the project is never read:
    /// the walk halts with `path-outside-project` before step 6 asks
    /// anything (`BE-INPUT-004`).
    #[cfg(unix)]
    #[test]
    fn a_scenario_targeted_exec_clarify_reads_no_scenario_that_leaves_the_project() {
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("away.md"), SCENARIO_WITH_QUESTIONS).unwrap();
        let (outcome, envelopes, _) = walk_clarify_in(
            &[
                ("scenario", Value::String("away".into())),
                (
                    "scenario-path",
                    Value::String("specs/001-x/scenarios/away.md".into()),
                ),
            ],
            "",
            |repo| {
                std::os::unix::fs::symlink(
                    outside.path().join("away.md"),
                    repo.join("specs/001-x/scenarios/away.md"),
                )
                .unwrap();
            },
        );
        let WalkOutcome::Errored { code, message } = outcome else {
            panic!("expected the walk to halt, got {outcome:?}: {envelopes:?}");
        };
        assert_eq!(code, "path-outside-project", "{message}");
        assert!(requests(&envelopes).is_empty(), "{envelopes:?}");
    }

    /// With every question resolved there is nothing to ask: the step sends
    /// no request and says so, rather than asking about an empty question.
    #[test]
    fn an_exec_clarify_with_no_open_question_asks_nothing() {
        let (outcome, envelopes) = walk_clarify(Some(serde_json::json!([])), "");
        assert_eq!(outcome, WalkOutcome::Complete);
        assert!(requests(&envelopes).is_empty(), "{envelopes:?}");
        assert!(
            progress_at(&envelopes, "6")
                .iter()
                .any(|message| message.starts_with("no open question")),
            "{envelopes:?}"
        );
    }

    /// With no question list in the context the walker cannot know the
    /// questions, so it sends the single request the builder has always
    /// built rather than asking nothing.
    #[test]
    fn an_exec_clarify_with_no_question_list_sends_the_single_request() {
        let (outcome, envelopes) = walk_clarify(None, &llm_response(1, "{\"answer\":\"a\"}"));
        assert_eq!(outcome, WalkOutcome::Complete);
        let sent = requests(&envelopes);
        assert_eq!(sent.len(), 1, "{envelopes:?}");
        assert_eq!(sent[0]["request"]["question"]["text"], "");
    }

    /// A session `write-session` wrote names the target alone, so an analyze
    /// walk binds the two list seeds its steps need: every rule file in the
    /// rule-file directory, whatever the project's surfaces, and the feature
    /// directory's markdown files.
    #[test]
    fn an_analyze_walk_derives_the_list_seeds_a_session_cannot_carry() {
        let tmp = tempfile::tempdir().unwrap();
        let rules = tmp.path().join("framework/rules");
        std::fs::create_dir_all(&rules).unwrap();
        for name in ["security-frontend.md", "quality-cross.md", "notes.txt"] {
            std::fs::write(rules.join(name), "# rules\n").unwrap();
        }
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[rules]\nsurfaces = [\"backend\"]\n",
        )
        .unwrap();
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert("path".into(), Value::String("specs/001-x".into()));
        derive_analyze_seeds(&mut context, tmp.path()).unwrap();
        assert_eq!(
            context["rule-files"],
            serde_json::json!([
                "framework/rules/quality-cross.md",
                "framework/rules/security-frontend.md"
            ])
        );
        assert_eq!(context["paths"], serde_json::json!(["specs/001-x/**/*.md"]));
        assert_eq!(context["project-files"], serde_json::json!(true));
    }

    /// A seeded list is the caller's, so it is used as given — which is why the
    /// `analyze-basic` fixture, whose session seeds both, walks unchanged.
    #[test]
    fn seeded_analyze_lists_are_used_as_given() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("framework/rules")).unwrap();
        std::fs::write(tmp.path().join("framework/rules/a.md"), "# a\n").unwrap();
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert("rule-files".into(), serde_json::json!(["mine.md"]));
        context.insert("paths".into(), serde_json::json!(["specs/001-x/spec.md"]));
        context.insert("project-files".into(), serde_json::json!(false));
        let seeded = context.clone();
        derive_analyze_seeds(&mut context, tmp.path()).unwrap();
        assert_eq!(context, seeded);
    }

    /// An absent or empty rule-file directory binds an empty list, so step 5
    /// reads no rule file and records the spec's citations unexamined.
    #[test]
    fn an_absent_or_empty_rule_directory_binds_no_rule_files() {
        let tmp = tempfile::tempdir().unwrap();
        let mut absent = Map::new();
        derive_analyze_seeds(&mut absent, tmp.path()).unwrap();
        assert_eq!(absent["rule-files"], serde_json::json!([]));

        std::fs::create_dir_all(tmp.path().join("framework/rules")).unwrap();
        let mut empty = Map::new();
        derive_analyze_seeds(&mut empty, tmp.path()).unwrap();
        assert_eq!(empty["rule-files"], serde_json::json!([]));
    }

    /// The lint subject is a directory inside the spec root; a `feature` that
    /// climbs out of it names none, so none is bound.
    #[test]
    fn a_feature_outside_the_spec_root_binds_no_lint_subject() {
        let tmp = tempfile::tempdir().unwrap();
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("../elsewhere".into()));
        derive_analyze_seeds(&mut context, tmp.path()).unwrap();
        assert!(!context.contains_key("paths"), "{context:?}");
    }

    /// `write-analysis` binds no `findings` from the walker context: that key
    /// belongs to `validate-frontmatter`, `check-artifacts` and
    /// `check-orphaned-references`, whose entries are not analyze findings.
    /// Before this, one orphaned reference made an exec `/analyze` fail at the
    /// record step (spec 058).
    #[test]
    fn write_analysis_binds_no_other_primitives_findings() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
        )
        .unwrap();
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert(
            "analyzed-at".into(),
            Value::String("2026-09-25T00:00:00Z".into()),
        );
        context.insert("analyzed-against".into(), Value::String("abc1234".into()));
        context.insert(
            "findings".into(),
            serde_json::json!([{
                "referrer": "CLAUDE.md",
                "target": ".ductus/missing.md",
                "line": 3,
                "migration": ""
            }]),
        );
        dispatch_primitive("write-analysis", &context, tmp.path()).unwrap();
        assert!(dir.join("analysis.md").is_file());
    }

    #[test]
    fn malformed_llm_response_emits_schema_mismatch_error() {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![Step::Extension {
                number: StepNumber(vec![1]),
                identifier: "askClarifyQuestion".into(),
                prose: String::new(),
                location: loc(),
            }],
        };
        // Missing required `answer` field.
        let response =
            "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"reply\":null}}\n";
        let mut reader = Cursor::new(response.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        match outcome {
            WalkOutcome::Errored { code, .. } => assert_eq!(code, "schema-mismatch"),
            WalkOutcome::Complete => panic!("expected Errored, got Complete"),
        }
        let envelopes: Vec<Value> = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        // llm-request then error — no progress.
        assert_eq!(envelopes.len(), 2);
        assert_eq!(envelopes[0]["type"], "llm-request");
        assert_eq!(envelopes[1]["type"], "error");
        assert_eq!(envelopes[1]["code"], "schema-mismatch");
    }

    #[test]
    fn out_of_boundary_write_code_edit_emits_error() {
        // A schema-valid writeCode response with an edit outside `runtime/**`.
        let (outcome, envelopes) = walk_write_code(fixture_repo(), "framework/constitution.md");
        match outcome {
            WalkOutcome::Errored { code, .. } => assert_eq!(code, "out-of-boundary-edit"),
            WalkOutcome::Complete => panic!("expected Errored, got Complete"),
        }
        assert_eq!(envelopes.last().unwrap()["code"], "out-of-boundary-edit");
        assert!(
            envelopes.last().unwrap()["message"]
                .as_str()
                .unwrap()
                .contains("framework/constitution.md")
        );
    }

    #[test]
    fn derive_boundary_result_unions_into_write_boundary() {
        // Scenario writecode-boundary-derivation: the derived boundary must
        // feed the enforcement key as a UNION with the seeded grant — the
        // seed is never revoked, the derived zones are added, and the
        // result is sorted for deterministic payloads.
        let procedure = Procedure {
            command: "implement".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut context = Map::new();
        context.insert(
            "write-boundary".into(),
            Value::Array(vec![Value::String("scripts/**".into())]),
        );
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        walker.merge_primitive_result(
            "derive-boundary",
            serde_json::json!({
                "boundary": ["specs/004-implement/**", "runtime/src/**"],
                "first-commit": "abc",
                "current-head": "def",
            }),
        );
        assert_eq!(
            walker.context.get("write-boundary"),
            Some(&serde_json::json!([
                "runtime/src/**",
                "scripts/**",
                "specs/004-implement/**"
            ])),
            "seeded grant kept, derived zones added, sorted"
        );
        // The seeded-key guard still blocks a non-derive-boundary result
        // from touching the enforcement key.
        walker.merge_primitive_result(
            "read-spec",
            serde_json::json!({ "write-boundary": ["everything/**"] }),
        );
        assert_eq!(
            walker.context.get("write-boundary"),
            Some(&serde_json::json!([
                "runtime/src/**",
                "scripts/**",
                "specs/004-implement/**"
            ]))
        );
    }

    #[test]
    fn uncommitted_spec_dir_derivation_leaves_the_seeded_grant_intact() {
        // Scenario derive-boundary-uncommitted-spec-dir: on an uncommitted
        // spec dir the derivation carries the spec glob alone plus guidance.
        // The union must leave a seeded grant standing — that seed is the
        // documented escape hatch the guidance string points the operator at,
        // so it is what admits the walk when history cannot supply a zone.
        let procedure = Procedure {
            command: "implement".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut context = Map::new();
        context.insert(
            "write-boundary".into(),
            Value::Array(vec![Value::String("runtime/**".into())]),
        );
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        walker.merge_primitive_result(
            "derive-boundary",
            serde_json::json!({
                "boundary": ["specs/004-implement/**"],
                "first-commit": "",
                "current-head": "def",
                "guidance": "commit the spec directory, or seed a write-boundary in the session",
            }),
        );
        assert_eq!(
            walker.context.get("write-boundary"),
            Some(&serde_json::json!(["runtime/**", "specs/004-implement/**"])),
            "seed survives an empty derivation"
        );

        // With no seed at all the same result is fail-closed: the feature's
        // own zone and nothing else, so the first out-of-spec edit halts.
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        walker.merge_primitive_result(
            "derive-boundary",
            serde_json::json!({
                "boundary": ["specs/004-implement/**"],
                "first-commit": "",
                "current-head": "def",
                "guidance": "commit the spec directory, or seed a write-boundary in the session",
            }),
        );
        assert_eq!(
            walker.context.get("write-boundary"),
            Some(&serde_json::json!(["specs/004-implement/**"])),
            "fail-closed without a seed"
        );
    }

    #[test]
    fn derive_boundary_result_populates_unseeded_write_boundary() {
        let procedure = Procedure {
            command: "implement".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        walker.merge_primitive_result(
            "derive-boundary",
            serde_json::json!({ "boundary": ["specs/004-implement/**"] }),
        );
        assert_eq!(
            walker.context.get("write-boundary"),
            Some(&serde_json::json!(["specs/004-implement/**"])),
            "with no seed, enforcement runs on the derivation alone"
        );
    }

    #[test]
    fn gate_trigger_in_prose_emits_gate_confirm_and_resumes_on_confirmed() {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![Step::Prose {
                number: StepNumber(vec![1]),
                text: "Ask the user to approve the transition.".into(),
                location: loc(),
            }],
        };
        let response = "{\"type\":\"gate-response\",\"request-id\":\"req-1\",\"confirmed\":true}\n";
        let mut reader = Cursor::new(response.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        assert_eq!(outcome, WalkOutcome::Complete);
        let lines: Vec<Value> = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        // gate-confirm, progress(confirmed), complete
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0]["type"], "gate-confirm");
        assert_eq!(lines[2]["type"], "complete");
    }

    #[test]
    fn gate_denial_exits_cleanly_with_confirmed_false() {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![Step::Prose {
                number: StepNumber(vec![1]),
                text: "Ask the user to approve the destructive op.".into(),
                location: loc(),
            }],
        };
        let response =
            "{\"type\":\"gate-response\",\"request-id\":\"req-1\",\"confirmed\":false}\n";
        let mut reader = Cursor::new(response.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        assert_eq!(outcome, WalkOutcome::Complete);
        let lines: Vec<Value> = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        // gate-confirm, progress(denied), complete(confirmed: false)
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[2]["type"], "complete");
        assert_eq!(lines[2]["result"]["confirmed"], false);
    }

    #[test]
    fn prose_step_is_noop() {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![Step::Prose {
                number: StepNumber(vec![1]),
                text: "Do the thing.".into(),
                location: loc(),
            }],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            Map::new(),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        assert_eq!(outcome, WalkOutcome::Complete);
        let lines: Vec<&str> = std::str::from_utf8(&writer).unwrap().lines().collect();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("\"complete\""));
    }

    // --- FIX 1: create-feature retargets the seeded session target ----------

    fn seeded_target_walker<'a, R: BufRead, W: Write>(
        procedure: &'a Procedure,
        reader: &'a mut R,
        writer: &'a mut W,
    ) -> Walker<'a, R, W> {
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("006-specify".into()));
        context.insert("path".into(), Value::String("specs/006-specify".into()));
        Walker::new(procedure, fixture_repo(), context, reader, writer).unwrap()
    }

    #[test]
    fn create_feature_success_overrides_seeded_feature_and_path() {
        let procedure = Procedure {
            command: "specify".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = seeded_target_walker(&procedure, &mut reader, &mut writer);
        walker.merge_primitive_result(
            "create-feature",
            serde_json::json!({
                "created": true,
                "feature": "007-webhook-delivery",
                "path": "specs/007-webhook-delivery",
                "template": "specs/templates/spec.md",
            }),
        );
        // The just-created feature retargets the session so the later
        // write-session binds the NEW target, not the stale seed.
        assert_eq!(walker.context["feature"], "007-webhook-delivery");
        assert_eq!(walker.context["path"], "specs/007-webhook-delivery");
        assert_eq!(walker.context["created"], Value::Bool(true));
    }

    /// A walker with an EMPTY seed — the fresh-repo case, where
    /// `.ductus/session.toml` does not exist yet (or carries no target), so
    /// neither `feature` nor `path` is a seeded key.
    fn unseeded_walker<'a, R: BufRead, W: Write>(
        procedure: &'a Procedure,
        reader: &'a mut R,
        writer: &'a mut W,
    ) -> Walker<'a, R, W> {
        Walker::new(procedure, fixture_repo(), Map::new(), reader, writer).unwrap()
    }

    /// Spec 084: a review-record primitive with no `feature` names the project
    /// subject, where a missing one used to fail as a bad argument. A walk of
    /// `/review` with no session target still halts before any of them:
    /// `compute-review-scope`, which the walk reaches first, requires a feature.
    #[test]
    fn a_walk_with_no_target_halts_at_the_scope_and_never_reaches_the_project_subject() {
        let scope = dispatch_primitive("compute-review-scope", &Map::new(), &fixture_repo());
        assert!(matches!(scope, Err(DispatchError::BadArgs(_))), "{scope:?}");
        // `write-review` parses with no feature, and then refuses the run for
        // what it lacks, writing nothing.
        let written = dispatch_primitive("write-review", &Map::new(), &fixture_repo());
        assert!(
            matches!(
                &written,
                Err(DispatchError::Primitive(primitives::PrimitiveError::InvalidArgument { argument, .. }))
                    if argument == "reviewed-at"
            ),
            "{written:?}"
        );
        let command = std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/review.md"),
        )
        .unwrap();
        let steps = command
            .split_once("\n## Instructions\n")
            .expect("the command has its steps")
            .1;
        let first = |name: &str| steps.find(&format!("`{name}`"));
        let scope_step = first("compute-review-scope").expect("the review walk resolves a scope");
        for later in ["process-waivers", "write-review"] {
            assert!(
                first(later).is_some_and(|at| at > scope_step),
                "`{later}` is invoked after the scope is resolved"
            );
        }
    }

    /// Spec 084: a walk told `project=true` stops at the scope step, whatever
    /// feature its context still holds, and any other value walks as before.
    #[test]
    fn a_project_review_stops_at_the_scope_step() {
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        context.insert(PROJECT_REVIEW.into(), Value::String("true".into()));
        let stopped = dispatch_primitive("compute-review-scope", &context, &fixture_repo());
        assert!(
            matches!(
                &stopped,
                Err(DispatchError::Primitive(primitives::PrimitiveError::InvalidArgument { argument, reason, .. }))
                    if argument == PROJECT_REVIEW && reason.contains("--project through the host")
            ),
            "{stopped:?}"
        );
        context.insert(PROJECT_REVIEW.into(), Value::String("false".into()));
        let walked = dispatch_primitive("compute-review-scope", &context, &fixture_repo());
        assert!(
            !matches!(
                &walked,
                Err(DispatchError::Primitive(primitives::PrimitiveError::InvalidArgument { argument, .. }))
                    if argument == PROJECT_REVIEW
            ),
            "{walked:?}"
        );
    }

    /// A context `path` that leaves the project is not probed for being a
    /// directory, so the spec-file binding never names a file beneath a place
    /// outside it: the path stands as given, for the primitive to refuse.
    #[cfg(unix)]
    #[test]
    fn a_context_path_that_leaves_the_project_is_not_probed_for_a_spec_file() {
        let fixture = escape_fixture();
        let outside = fixture.outside.path().to_string_lossy().into_owned();
        assert_eq!(spec_file(&fixture.repo, "link"), "link");
        assert_eq!(spec_file(&fixture.repo, &outside), outside);
        assert_eq!(
            spec_file(&fixture.repo, "specs/003-clean"),
            "specs/003-clean/spec.md"
        );
    }

    #[test]
    fn a_spec_file_path_never_overwrites_the_retargeted_session_path() {
        // `/ductus:specify` runs create-feature → label-criteria → write-session.
        // create-feature's `path` is the spec DIRECTORY the session target
        // holds; label-criteria's is the spec FILE it labelled. With no
        // session file to seed the key, the general merge policy let the file
        // win and write-session recorded `specs/007-.../spec.md` as the
        // target. `/ductus:target` has read-spec sitting in the same gap.
        let procedure = Procedure {
            command: "specify".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = unseeded_walker(&procedure, &mut reader, &mut writer);
        walker.merge_primitive_result(
            "create-feature",
            serde_json::json!({
                "created": true,
                "feature": "007-webhook-delivery",
                "path": "specs/007-webhook-delivery",
            }),
        );
        walker.merge_primitive_result(
            "label-criteria",
            serde_json::json!({
                "assigned": [],
                "next-criterion": 1,
                "path": "specs/007-webhook-delivery/spec.md",
                "changed": false,
            }),
        );

        assert_eq!(walker.context["path"], "specs/007-webhook-delivery");
        assert_eq!(walker.context["feature"], "007-webhook-delivery");
        // Everything else the primitive reported still lands — pinning is
        // scoped to the two target keys, not to the whole result.
        assert_eq!(walker.context["next-criterion"], 1);
        assert_eq!(walker.context["changed"], Value::Bool(false));
    }

    #[test]
    fn a_second_retarget_still_overrides_the_pinned_target() {
        // Pinning must not lock out the retargeting primitives themselves,
        // or a walk that resolves a feature twice would write the first one.
        let procedure = Procedure {
            command: "target".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = unseeded_walker(&procedure, &mut reader, &mut writer);
        for slug in ["006-specify", "007-webhook-delivery"] {
            walker.merge_primitive_result(
                "resolve-feature",
                serde_json::json!({
                    "outcome": "resolved",
                    "feature": slug,
                    "path": format!("specs/{slug}"),
                }),
            );
        }
        assert_eq!(walker.context["path"], "specs/007-webhook-delivery");
        assert_eq!(walker.context["feature"], "007-webhook-delivery");
    }

    #[test]
    fn create_feature_refusal_leaves_seeded_target_intact() {
        // A `created: false` refusal (directory collision) must NOT override
        // the seeded target — nothing was scaffolded to retarget to.
        let procedure = Procedure {
            command: "specify".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = seeded_target_walker(&procedure, &mut reader, &mut writer);
        walker.merge_primitive_result(
            "create-feature",
            serde_json::json!({
                "created": false,
                "feature": "006-specify",
                "path": "specs/006-specify",
            }),
        );
        assert_eq!(walker.context["feature"], "006-specify");
        assert_eq!(walker.context["path"], "specs/006-specify");
    }

    #[test]
    fn other_primitive_result_never_overrides_seeded_target() {
        // The override is keyed on the create-feature name alone: a
        // resolve-feature result echoing `feature`/`path` must obey the
        // general seeded-key guard.
        let procedure = Procedure {
            command: "analyze".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = seeded_target_walker(&procedure, &mut reader, &mut writer);
        walker.merge_primitive_result(
            "resolve-feature",
            serde_json::json!({
                "outcome": "resolved",
                "feature": "999-other",
                "path": "specs/999-other",
            }),
        );
        assert_eq!(walker.context["feature"], "006-specify");
        assert_eq!(walker.context["path"], "specs/006-specify");
        // A non-seeded key from the same result still merges.
        assert_eq!(walker.context["outcome"], "resolved");
    }

    #[test]
    fn target_resolve_feature_overrides_seeded_target() {
        // `/ductus:target <feature>` against a repo whose session already names
        // a different feature: resolve-feature's resolved `feature`/`path`
        // must override the seed so write-session persists the NEW target,
        // not the stale one.
        let procedure = Procedure {
            command: "target".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = seeded_target_walker(&procedure, &mut reader, &mut writer);
        walker.merge_primitive_result(
            "resolve-feature",
            serde_json::json!({
                "outcome": "resolved",
                "feature": "999-other",
                "path": "specs/999-other",
            }),
        );
        assert_eq!(walker.context["feature"], "999-other");
        assert_eq!(walker.context["path"], "specs/999-other");
    }

    #[test]
    fn target_resolve_feature_ambiguous_keeps_seeded_target() {
        // Only a `resolved` outcome retargets; an `ambiguous`/`not-found`
        // resolve-feature result carries no feature/path and must not disturb
        // the seeded target.
        let procedure = Procedure {
            command: "target".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = seeded_target_walker(&procedure, &mut reader, &mut writer);
        walker.merge_primitive_result(
            "resolve-feature",
            serde_json::json!({ "outcome": "ambiguous", "candidates": ["006-a", "006-b"] }),
        );
        assert_eq!(walker.context["feature"], "006-specify");
        assert_eq!(walker.context["path"], "specs/006-specify");
    }

    // --- FIX 2: verifyCriteria verdict gates the mark-criterion flip --------

    fn spec_repo_with_one_unchecked_criterion() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/feat");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# feat\n\n## Acceptance Criteria\n\n- [ ] Only criterion.\n",
        )
        .unwrap();
        tmp
    }

    fn mark_criterion_context(verify: Option<Value>) -> Map<String, Value> {
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("feat".into()));
        context.insert("criterion-index".into(), Value::from(0u64));
        context.insert("checked".into(), Value::Bool(true));
        if let Some(verify) = verify {
            context.insert("llm:verifyCriteria".into(), verify);
        }
        context
    }

    #[test]
    fn mark_criterion_skips_flip_when_verdict_not_met() {
        let tmp = spec_repo_with_one_unchecked_criterion();
        let context = mark_criterion_context(Some(serde_json::json!({
            "results": [ { "index": 0, "met": false } ]
        })));
        let result = dispatch_primitive("mark-criterion", &context, tmp.path()).unwrap();
        assert_eq!(
            result["criteria-marked"][0]["current"],
            Value::Bool(false),
            "an unconfirmed criterion is left unchecked despite the seeded checked:true"
        );
        let on_disk = std::fs::read_to_string(tmp.path().join("specs/feat/spec.md")).unwrap();
        assert!(
            on_disk.contains("- [ ] Only criterion."),
            "checkbox stays unchecked: {on_disk}"
        );
    }

    #[test]
    fn mark_criterion_flips_when_verdict_met() {
        let tmp = spec_repo_with_one_unchecked_criterion();
        let context = mark_criterion_context(Some(serde_json::json!({
            "results": [ { "index": 0, "met": true } ]
        })));
        let result = dispatch_primitive("mark-criterion", &context, tmp.path()).unwrap();
        assert_eq!(result["criteria-marked"][0]["current"], Value::Bool(true));
        let on_disk = std::fs::read_to_string(tmp.path().join("specs/feat/spec.md")).unwrap();
        assert!(on_disk.contains("- [x] Only criterion."), "{on_disk}");
    }

    /// Each verdict sets its own criterion's checkbox, a not-met one unticking
    /// a ticked criterion and a met one ticking an unticked one, whatever index
    /// the session seeded, and a criterion with no verdict is left as it is
    /// (066 task 27).
    #[test]
    fn mark_criterion_applies_every_verdict_both_ways() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/feat");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# feat\n\n## Acceptance Criteria\n\n\
             - [x] AC1: One.\n- [ ] AC2: Two.\n- [x] AC3: Three.\n",
        )
        .unwrap();
        let context = mark_criterion_context(Some(serde_json::json!({
            "results": [ { "index": 0, "met": false }, { "index": 1, "met": true } ]
        })));
        let result = dispatch_primitive("mark-criterion", &context, tmp.path()).unwrap();
        assert_eq!(result["criteria-marked"].as_array().map(Vec::len), Some(2));
        let on_disk = std::fs::read_to_string(dir.join("spec.md")).unwrap();
        assert!(
            on_disk.contains("- [ ] AC1: One.\n- [x] AC2: Two.\n- [x] AC3: Three."),
            "{on_disk}"
        );
    }

    /// A refused tick is reported beside its verdict, leaves its criterion as
    /// it was, and the verdicts after it are still marked: the walk does not
    /// halt with the earlier ones ticked (066 task 35, scenario
    /// `criteria-are-verified-in-review`).
    #[test]
    fn a_refused_tick_is_reported_and_the_rest_are_marked() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/feat");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# feat\n\n## Acceptance Criteria\n\n\
             - [ ] AC1: One.\n- [ ] AC2: Two.\n",
        )
        .unwrap();
        let context = mark_criterion_context(Some(serde_json::json!({
            "results": [
                { "index": 0, "met": true },
                { "index": 7, "met": true },
                { "index": 1, "met": true }
            ]
        })));
        let result = dispatch_primitive("mark-criterion", &context, tmp.path()).unwrap();
        let marked = result["criteria-marked"].as_array().unwrap();
        assert_eq!(marked.len(), 3, "{result}");
        assert_eq!(marked[0]["current"], Value::Bool(true));
        assert_eq!(marked[1]["index"], 7);
        assert_eq!(marked[1]["met"], Value::Bool(true));
        assert!(
            marked[1]["refused"].as_str().is_some_and(|e| !e.is_empty()),
            "{result}"
        );
        assert_eq!(marked[2]["current"], Value::Bool(true));
        let on_disk = std::fs::read_to_string(dir.join("spec.md")).unwrap();
        assert!(
            on_disk.contains("- [x] AC1: One.\n- [x] AC2: Two."),
            "{on_disk}"
        );
    }

    /// The refusal above reaches the exec stream: a walk whose criteria step returns
    /// a verdict `mark-criterion` refuses emits one progress line naming it, and marks
    /// the rest, so the walk's `complete` never reads as every tick written (066
    /// scenario `criteria-are-verified-in-review`; `QUAL-CLAIM-001`).
    #[test]
    fn a_refused_tick_is_reported_on_the_exec_stream() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n\n## Acceptance Criteria\n\n\
             - [ ] AC1: One.\n",
        )
        .unwrap();
        let procedure = Procedure {
            command: "review".into(),
            steps: vec![
                Step::Primitive {
                    number: StepNumber(vec![7, 1]),
                    name: "read-spec".into(),
                    prose: String::new(),
                    location: loc(),
                },
                Step::Extension {
                    number: StepNumber(vec![7, 2]),
                    identifier: "verifyCriteria".into(),
                    prose: String::new(),
                    location: loc(),
                },
                Step::Primitive {
                    number: StepNumber(vec![7, 3]),
                    name: "mark-criterion".into(),
                    prose: String::new(),
                    location: loc(),
                },
            ],
        };
        let responses = concat!(
            "{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"results\":[",
            "{\"index\":7,\"met\":true,\"note\":\"b.rs `g`\"},",
            "{\"index\":0,\"met\":true,\"note\":\"a.rs `f`\"}]}}\n"
        );
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("001-x".into()));
        let mut reader = Cursor::new(responses.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
        let stream = String::from_utf8(writer).unwrap();
        let refused: Vec<&str> = stream
            .lines()
            .filter(|line| line.contains("\"progress\"") && line.contains("its mark was refused"))
            .collect();
        assert_eq!(refused.len(), 1, "{stream}");
        assert!(
            refused[0].contains("criterion at index 7, judged met"),
            "{stream}"
        );
        let spec = std::fs::read_to_string(dir.join("spec.md")).unwrap();
        assert!(spec.contains("- [x] AC1: One."), "{spec}");
    }

    #[test]
    fn mark_criterion_without_verify_response_honors_seeded_checked() {
        // No verifyCriteria response present → the seeded `checked` stands,
        // so direct MCP/CLI callers and other commands are unaffected.
        let tmp = spec_repo_with_one_unchecked_criterion();
        let context = mark_criterion_context(None);
        let result = dispatch_primitive("mark-criterion", &context, tmp.path()).unwrap();
        assert_eq!(result["current"], Value::Bool(true));
    }

    // --- scenario a-path-argument-resolves-inside-its-base (spec 022) ------

    /// A project whose links lead out of it. `specs/001-out` is a link to a
    /// feature directory outside the project; `specs/002-in` is a real feature
    /// directory whose `tasks.md` links out; `specs/003-clean` has no link;
    /// `specs/004-001-out` is a link to nothing; `link` is a directory link
    /// out of the project.
    #[cfg(unix)]
    struct EscapeFixture {
        _project: tempfile::TempDir,
        outside: tempfile::TempDir,
        repo: PathBuf,
    }

    #[cfg(unix)]
    fn escape_fixture() -> EscapeFixture {
        let project = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let repo = project.path().to_path_buf();
        let out = outside.path();
        let spec =
            "---\nstatus: in-progress\n---\n\n# X\n\n## Acceptance Criteria\n\n- [ ] AC1: one\n";
        let tasks = "# Tasks\n\n## 1. One\n\n- [ ] a\n";
        std::fs::create_dir_all(out.join("001-out/scenarios")).unwrap();
        std::fs::write(out.join("001-out/spec.md"), spec).unwrap();
        std::fs::write(out.join("001-out/tasks.md"), tasks).unwrap();
        std::fs::write(out.join("tasks.md"), tasks).unwrap();
        std::fs::create_dir_all(out.join("dir")).unwrap();
        std::fs::write(out.join("dir/gen.sh"), "exit 0\n").unwrap();
        for feature in ["002-in", "003-clean"] {
            std::fs::create_dir_all(repo.join("specs").join(feature)).unwrap();
            std::fs::write(repo.join("specs").join(feature).join("spec.md"), spec).unwrap();
        }
        std::fs::write(repo.join("specs/003-clean/tasks.md"), tasks).unwrap();
        std::os::unix::fs::symlink(out.join("001-out"), repo.join("specs/001-out")).unwrap();
        std::os::unix::fs::symlink(out.join("tasks.md"), repo.join("specs/002-in/tasks.md"))
            .unwrap();
        std::os::unix::fs::symlink(out.join("dir"), repo.join("link")).unwrap();
        // The directory `create-feature` would make for the title `001-out`
        // (`004-001-out`, after the three above) is a link to nothing: absent
        // to `list_feature_dirs`, so the number stays, and outside the
        // project to the check.
        std::os::unix::fs::symlink(out.join("absent"), repo.join("specs/004-001-out")).unwrap();
        // `migrate-session-file` takes only `<config-dir>/<name>-session.json`
        // (spec 022 task 11), so its outward link is a config directory.
        std::os::unix::fs::symlink(out.join("dir"), repo.join(".claude")).unwrap();
        std::fs::create_dir_all(repo.join("staging")).unwrap();
        std::fs::write(repo.join("staging/x.md"), "x\n").unwrap();
        EscapeFixture {
            _project: project,
            outside,
            repo,
        }
    }

    #[cfg(unix)]
    /// One case per call site that takes a feature from a call's arguments and
    /// hands it to a `validate_feature_*` helper: `feature` in the slot the
    /// site checks and `other` in any second feature slot. `dashboard` takes no
    /// feature, and checks each directory it lists, so its case ignores both;
    /// `create-feature` names a directory it creates, from the title. The
    /// callers that take the name from text a file holds are no rows, each
    /// held by a test of its own: `decisions::work_state`
    /// (`work_behind_a_link_out_of_the_project_is_unreadable`), the analyze
    /// lint subject (`the_analyze_lint_subject_is_bound_only_for_a_contained_feature`)
    /// and `payload.rs`' `feature_dir` and `load_plan_relevant_files`
    /// (`load_rules_refuses_a_feature_linked_outside_the_project`,
    /// `a_plan_outside_the_project_is_not_read`).
    fn feature_argument_cases(feature: &str, other: &str) -> Vec<(&'static str, Value)> {
        let mut cases = feature_argument_cases_through_invalidate(feature);
        cases.extend(feature_argument_cases_from_label(feature, other));
        cases
    }

    /// The first half of [`feature_argument_cases`], up to `invalidate-review`.
    #[cfg(unix)]
    fn feature_argument_cases_through_invalidate(feature: &str) -> Vec<(&'static str, Value)> {
        let path = format!("specs/{feature}");
        let sha = "0".repeat(40);
        vec![
            (
                "append-question",
                serde_json::json!({"feature": feature, "question": "Q?"}),
            ),
            (
                "append-task",
                serde_json::json!({"feature-path": path, "title": "T", "done-when": "D", "slug": "s"}),
            ),
            (
                "check-artifact-size",
                serde_json::json!({"feature": feature}),
            ),
            ("check-artifacts", serde_json::json!({"feature": feature})),
            ("check-owed-work", serde_json::json!({"feature": feature})),
            (
                "brief-re-read",
                serde_json::json!({"feature": feature, "base": sha}),
            ),
            (
                "check-prescriptions",
                serde_json::json!({"feature": feature, "base": sha}),
            ),
            ("create-feature", serde_json::json!({"title": feature})),
            ("dashboard", serde_json::json!({})),
            // The rules' verdicts are read from the feature's analysis record,
            // only under `rules` and `all`.
            (
                "discover-rule-files",
                serde_json::json!({"feature": feature, "rules": true, "all": true}),
            ),
            ("check-departures", serde_json::json!({"feature": feature})),
            ("check-review-gate", serde_json::json!({"feature": feature})),
            (
                "check-stuck",
                serde_json::json!({"feature": feature, "threshold": 3}),
            ),
            (
                "compute-review-scope",
                serde_json::json!({"feature": feature}),
            ),
            (
                "create-plan-artifacts",
                serde_json::json!({"feature": feature}),
            ),
            (
                "create-scenario",
                serde_json::json!({"feature-path": path, "slug": "s", "section": "S", "body": "## Context\n\nc"}),
            ),
            ("derive-boundary", serde_json::json!({"feature": feature})),
            ("diff-cross-spec", serde_json::json!({"feature": feature})),
            ("invalidate-review", serde_json::json!({"feature": feature})),
        ]
    }

    /// The second half of [`feature_argument_cases`], from `label-criteria`.
    #[cfg(unix)]
    fn feature_argument_cases_from_label(feature: &str, other: &str) -> Vec<(&'static str, Value)> {
        let at = "2026-10-20T00:00:00Z";
        let sha = "0".repeat(40);
        vec![
            ("label-criteria", serde_json::json!({"feature": feature})),
            (
                "mark-criterion",
                serde_json::json!({"feature": feature, "criterion-index": 0, "checked": true}),
            ),
            (
                "mark-task",
                serde_json::json!({"feature": feature, "task-number": "1", "subtask-index": 0, "checked": true}),
            ),
            (
                "process-decisions",
                serde_json::json!({"feature": feature, "record": "review"}),
            ),
            ("process-waivers", serde_json::json!({"feature": feature})),
            ("prune-plan", serde_json::json!({"feature": feature})),
            ("prune-review", serde_json::json!({"feature": feature})),
            ("prune-tasks", serde_json::json!({"feature": feature})),
            (
                "read-re-read",
                serde_json::json!({"feature": feature, "base": sha}),
            ),
            ("read-spec", serde_json::json!({"feature": feature})),
            ("read-tasks", serde_json::json!({"feature": feature})),
            (
                "resolve-feature",
                serde_json::json!({"identifier": feature}),
            ),
            (
                "relocate-audit-records",
                serde_json::json!({"feature": feature}),
            ),
            (
                "resolve-references",
                serde_json::json!({"feature": feature}),
            ),
            (
                "retire-feature",
                serde_json::json!({"feature": feature, "fold-target": other, "allow-sequential": true}),
            ),
            (
                "retire-feature",
                serde_json::json!({"feature": other, "fold-target": feature, "allow-sequential": true}),
            ),
            (
                "rewrite-decision",
                serde_json::json!({"feature": feature, "key": "k", "from-decided-at": at, "disposition": {"outcome": "fixed"}}),
            ),
            (
                "rewrite-spec-links",
                serde_json::json!({"from": feature, "to": other}),
            ),
            (
                "rewrite-spec-links",
                serde_json::json!({"from": other, "to": feature}),
            ),
            // A scenario target, whose feature half is walked on its own.
            (
                "rewrite-spec-links",
                serde_json::json!({"from": other, "to": format!("{feature}/s")}),
            ),
            ("start-fix-rounds", serde_json::json!({"feature": feature})),
            (
                "set-status",
                serde_json::json!({"feature": feature, "from": "in-progress", "to": "done"}),
            ),
            ("traverse-deps", serde_json::json!({"feature": feature})),
            (
                "write-analysis",
                serde_json::json!({"feature": feature, "analyzed-at": at, "analyzed-against": sha}),
            ),
            (
                "write-review",
                serde_json::json!({"feature": feature, "reviewed-at": at, "reviewed-against": sha, "diff-base": sha}),
            ),
        ]
    }

    #[cfg(unix)]
    fn refused_through_a_symlink(result: &Result<Value, DispatchError>) -> bool {
        matches!(
            result,
            Err(DispatchError::Primitive(primitives::PrimitiveError::InvalidPath { reason, .. }))
                if reason.contains("symlink")
        )
    }

    #[cfg(unix)]
    fn context_of(args: &Value) -> Map<String, Value> {
        args.as_object().unwrap().clone()
    }

    /// Every feature-argument call site refuses a feature directory that is a
    /// link out of the project, before it reads or writes anything there.
    /// Removing the check from a site fails its case by name, except
    /// `prune-review`'s: its read of the record (`ReadSnapshot::read`) refuses
    /// the same link with the same reason, so this case passes without its
    /// own check and does not prove it.
    #[cfg(unix)]
    #[test]
    fn every_feature_argument_site_refuses_an_outward_feature_link() {
        let fixture = escape_fixture();
        let cases = feature_argument_cases("001-out", "003-clean");
        assert_eq!(cases.len(), 44);
        for (name, args) in &cases {
            let result = dispatch_primitive(name, &context_of(args), &fixture.repo);
            assert!(
                refused_through_a_symlink(&result),
                "`{name}` {args} was not refused through its symlink: {result:?}"
            );
        }
        let outside = fixture.outside.path();
        assert_eq!(
            std::fs::read_to_string(outside.join("001-out/tasks.md")).unwrap(),
            "# Tasks\n\n## 1. One\n\n- [ ] a\n"
        );
        assert!(!outside.join("001-out/scenarios/s.md").exists());
    }

    /// Every feature-argument call site walks the feature directory and
    /// finds an outward link beneath it, which the argument check alone does
    /// not see. All but `check-artifacts` refuse the call; it keeps 067's
    /// skip-and-continue (scenario `sibling-symlink-trust-boundary`) and
    /// records the link as a `target-unparseable` skip. `create-feature` is
    /// the exception that has nothing to walk: the directory it names is one
    /// it creates, so its check is the argument's alone, which the first test
    /// holds. `dashboard`'s fixture has no `specs/001-out` link, which would
    /// refuse it before it reached the link beneath `specs/002-in`.
    #[cfg(unix)]
    #[test]
    fn every_feature_argument_site_walks_the_feature_directory() {
        let fixture = escape_fixture();
        for (name, args) in feature_argument_cases("002-in", "003-clean") {
            if name == "create-feature" {
                continue;
            }
            if name == "dashboard" {
                std::fs::remove_file(fixture.repo.join("specs/001-out")).unwrap();
            }
            let result = dispatch_primitive(name, &context_of(&args), &fixture.repo);
            if name == "check-artifacts" {
                assert!(
                    !refused_through_a_symlink(&result),
                    "`check-artifacts` skips an outward link, never refuses: {result:?}"
                );
                let shown = format!("{result:?}");
                assert!(
                    shown.contains("outward-link") && shown.contains("specs/002-in/tasks.md"),
                    "`check-artifacts` did not walk its feature directory: {shown}"
                );
            } else {
                assert!(
                    refused_through_a_symlink(&result),
                    "`{name}` {args} did not walk its feature directory: {result:?}"
                );
            }
        }
        // The same calls against a feature with no link are not refused, each
        // against a fresh fixture: `retire-feature` removes its feature, which
        // would leave every later case nothing to refuse.
        for (name, args) in feature_argument_cases("003-clean", "003-clean") {
            let fresh = escape_fixture();
            if name == "dashboard" {
                // It checks every directory it lists, so the links of the
                // other features are taken away.
                std::fs::remove_file(fresh.repo.join("specs/001-out")).unwrap();
                std::fs::remove_file(fresh.repo.join("specs/002-in/tasks.md")).unwrap();
            }
            let result = dispatch_primitive(name, &context_of(&args), &fresh.repo);
            assert!(!refused_through_a_symlink(&result), "`{name}`: {result:?}");
        }
    }

    /// The analyze walker binds a lint subject only for a feature the check
    /// accepts, so an outward feature link is never handed to the linter.
    #[cfg(unix)]
    #[test]
    fn the_analyze_lint_subject_is_bound_only_for_a_contained_feature() {
        let fixture = escape_fixture();
        for feature in ["001-out", "002-in"] {
            let mut context = ctx_with_feature(feature);
            derive_analyze_seeds(&mut context, &fixture.repo).unwrap();
            assert!(!context.contains_key("paths"), "{feature}: {context:?}");
        }
        let mut context = ctx_with_feature("003-clean");
        derive_analyze_seeds(&mut context, &fixture.repo).unwrap();
        assert_eq!(
            context["paths"],
            serde_json::json!(["specs/003-clean/**/*.md"])
        );
    }

    /// Every file-path call site refuses a path that leaves the project (or,
    /// for `apply-manifest`, its source or target root) through a link.
    #[cfg(unix)]
    #[test]
    fn every_file_path_site_refuses_an_outward_link() {
        let fixture = escape_fixture();
        let cases = [
            (
                "apply-manifest",
                serde_json::json!({"source-root": "staging", "target-root": ".",
                    "entries": [{"source": "x.md", "dest": "link/x.md", "strategy": "update"}]}),
            ),
            (
                "apply-manifest",
                serde_json::json!({"source-root": ".", "target-root": "staging",
                    "entries": [{"source": "link/gen.sh", "dest": "y.md", "strategy": "update"}]}),
            ),
            (
                "enforce-manifest",
                serde_json::json!({"directory": "link", "expected": []}),
            ),
            (
                "merge-managed-block",
                serde_json::json!({"path": "link/f.md", "block": "b"}),
            ),
            (
                "merge-permissions",
                serde_json::json!({"path": "link/settings.json", "allow": []}),
            ),
            (
                "merge-status-hook",
                serde_json::json!({"path": "link/settings.json"}),
            ),
            (
                "migrate-session-file",
                serde_json::json!({"legacy-path": ".claude/x-session.json"}),
            ),
            (
                "run-generator",
                serde_json::json!({"script": "link/gen.sh"}),
            ),
            // The readers and `lint-markdown`, which resolved their paths
            // without a check until spec 022 task 9.
            (
                "validate-frontmatter",
                serde_json::json!({"path": "link/x.md"}),
            ),
            ("resolve-anchor", serde_json::json!({"path": "link/x.md"})),
            (
                "resolve-anchor",
                serde_json::json!({"path": "staging/x.md", "markers-path": "link/x.md"}),
            ),
            (
                "check-rule-ids",
                serde_json::json!({"path": "link/x.md", "rule-files": []}),
            ),
            (
                "check-rule-ids",
                serde_json::json!({"path": "staging/x.md", "rule-files": ["link/x.md"]}),
            ),
            (
                "check-promotion-coverage",
                serde_json::json!({"rules-file": "link/x.md", "sections": [], "pointer-link": "x"}),
            ),
            (
                "check-promotion-coverage",
                serde_json::json!({"rules-file": "staging/x.md", "sections": [], "pointer-link": "x",
                    "table-file": "link/x.md"}),
            ),
            ("lint-markdown", serde_json::json!({"paths": ["link/x.md"]})),
            // A glob whose literal prefix holds a link out: markdownlint-cli2
            // would follow `specs/001-out` while expanding it.
            (
                "lint-markdown",
                serde_json::json!({"paths": ["specs/**/*.md"], "fix": true}),
            ),
        ];
        for (name, args) in &cases {
            let result = dispatch_primitive(name, &context_of(args), &fixture.repo);
            assert!(
                refused_through_a_symlink(&result),
                "`{name}` {args} was not refused through its symlink: {result:?}"
            );
        }
        assert!(!fixture.outside.path().join("dir/x.md").exists());
        assert!(!fixture.outside.path().join("dir/f.md").exists());
    }

    /// Every staging site takes an absolute path inside the system temp
    /// directory, as `/ductus` passes its `{tempdir}`, and refuses one that
    /// leaves the temp directory through a link (spec 022 task 9). The link
    /// points at the filesystem root, which no temp directory holds. Each is
    /// refused before anything is fetched, read or written.
    #[cfg(unix)]
    #[test]
    fn every_staging_site_refuses_a_path_outside_the_temp_directory() {
        let staging = tempfile::tempdir().unwrap();
        let repo = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink("/", staging.path().join("root")).unwrap();
        let inside = |name: &str| staging.path().join(name).to_string_lossy().into_owned();
        let cases = [
            (
                "fetch-archive",
                serde_json::json!({"url": "https://example.invalid/a.tar.gz",
                    "archive": inside("root/a.tar.gz")}),
            ),
            (
                "extract-archive",
                serde_json::json!({"archive": inside("root/a.tar.gz"), "dest": inside("d")}),
            ),
            (
                "extract-archive",
                serde_json::json!({"archive": inside("a.tar.gz"), "dest": inside("root/d")}),
            ),
        ];
        for (name, args) in &cases {
            let result = dispatch_primitive(name, &context_of(args), repo.path());
            assert!(
                refused_through_a_symlink(&result),
                "`{name}` {args} was not refused through its symlink: {result:?}"
            );
        }
        // A relative staging path is not one `/ductus` passes, and is refused
        // whatever it names.
        for (name, args) in [
            (
                "fetch-archive",
                serde_json::json!({"url": "https://example.invalid/a.tar.gz", "archive": "a.tar.gz"}),
            ),
            (
                "extract-archive",
                serde_json::json!({"archive": "a.tar.gz", "dest": inside("d")}),
            ),
            (
                "extract-archive",
                serde_json::json!({"archive": inside("a.tar.gz"), "dest": "d"}),
            ),
        ] {
            let result = dispatch_primitive(name, &context_of(&args), repo.path());
            assert!(
                matches!(&result, Err(DispatchError::Primitive(
                    primitives::PrimitiveError::InvalidPath { reason, .. }))
                    if reason.contains("must be an absolute path inside the system temp directory")),
                "`{name}` {args}: {result:?}"
            );
        }
        assert!(!repo.path().join("d").exists());
    }

    /// Walk one `writeCode` step whose response edits `edit_path` under a
    /// `runtime/**` boundary, returning the outcome and the emitted envelopes.
    fn walk_write_code(repo: PathBuf, edit_path: &str) -> (WalkOutcome, Vec<Value>) {
        let procedure = Procedure {
            command: "test".into(),
            steps: vec![Step::Extension {
                number: StepNumber(vec![1]),
                identifier: "writeCode".into(),
                prose: String::new(),
                location: loc(),
            }],
        };
        let response = serde_json::json!({
            "type": "llm-response",
            "request-id": "req-1",
            "response": {"edits": [{"path": edit_path, "action": "edit", "content": "x"}], "summary": "x"},
        });
        let mut reader = Cursor::new(format!("{response}\n"));
        let mut writer: Vec<u8> = Vec::new();
        let mut context = Map::new();
        context.insert("write-boundary".into(), serde_json::json!(["runtime/**"]));
        let mut walker = Walker::new(&procedure, repo, context, &mut reader, &mut writer).unwrap();
        let outcome = walker.run().unwrap();
        let envelopes = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        (outcome, envelopes)
    }

    /// The `writeCode` boundary matches where an edit path lands, not only its
    /// text: `runtime/**` does not admit `runtime/link/x` when `runtime/link`
    /// points into `framework/`, nor an edit that leaves the project; an
    /// inside link that lands within the boundary is admitted.
    #[cfg(unix)]
    #[test]
    fn the_write_code_boundary_matches_where_an_edit_lands() {
        let fixture = escape_fixture();
        let repo = fixture.repo.clone();
        std::fs::create_dir_all(repo.join("framework")).unwrap();
        std::fs::create_dir_all(repo.join("runtime/real")).unwrap();
        std::os::unix::fs::symlink("../framework", repo.join("runtime/link")).unwrap();
        std::os::unix::fs::symlink("real", repo.join("runtime/alias")).unwrap();
        std::os::unix::fs::symlink(fixture.outside.path(), repo.join("runtime/out")).unwrap();
        for (edit, landing) in [
            (
                "runtime/link/x.md",
                "resolves through a symlink to `framework/x.md`",
            ),
            (
                "runtime/out/x.md",
                "reaches outside the project through a symlink",
            ),
        ] {
            let (outcome, envelopes) = walk_write_code(repo.clone(), edit);
            assert!(
                matches!(&outcome, WalkOutcome::Errored { code, .. } if code == "out-of-boundary-edit"),
                "{edit}: {outcome:?}"
            );
            let message = envelopes.last().unwrap()["message"]
                .as_str()
                .unwrap()
                .to_string();
            assert!(message.contains(landing), "{edit}: {message}");
        }
        let (outcome, _) = walk_write_code(repo, "runtime/alias/x.md");
        assert!(matches!(outcome, WalkOutcome::Complete), "{outcome:?}");
    }

    /// Two bounded results past the read size in one walk each reach the
    /// context whole, read back when each arrives: `derive-boundary`'s
    /// boundary still feeds the writeCode validator's `write-boundary`, and
    /// `read-tasks`' later `lists-file` does not take the boundary's place
    /// (spec 080).
    #[test]
    fn two_bounded_results_past_the_read_size_each_reach_the_context_whole() {
        use crate::primitives::git_fixture::{commit_all, write};
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n",
        );
        write(
            &tmp.path().join("specs/001-x/tasks.md"),
            "# Tasks\n\n## 1. First\n\n- [ ] a\n\n## 2. Second\n\n- [ ] b\n",
        );
        commit_all(&repository, "begin");
        write(&tmp.path().join("src/lib.rs"), "fn f() {}\n");
        commit_all(&repository, "feat(001): work");
        write(
            &tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 1\n",
        );

        let step = |n: u32, name: &str| Step::Primitive {
            number: StepNumber(vec![n]),
            name: name.into(),
            prose: String::new(),
            location: loc(),
        };
        let procedure = Procedure {
            command: "implement".into(),
            steps: vec![step(1, "derive-boundary"), step(2, "read-tasks")],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            ctx_with_feature("001-x"),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert!(matches!(walker.run().unwrap(), WalkOutcome::Complete));
        let boundary = serde_json::json!(["specs/001-x/**", "src/**"]);
        assert_eq!(walker.context["boundary"], boundary);
        assert_eq!(walker.context["write-boundary"], boundary);
        let tasks = walker.context["tasks"].as_array().unwrap();
        let numbers: Vec<&str> = tasks
            .iter()
            .map(|t| t["number"].as_str().unwrap())
            .collect();
        assert_eq!(numbers, ["1", "2"]);
        assert_eq!(walker.context["form"], "file");
        let file = walker.context["lists-file"].as_str().unwrap();
        assert!(file.starts_with(".ductus/results/read-tasks/"), "{file}");
        assert_eq!(
            walker.context[payload::RESTORED_LISTS],
            serde_json::json!(["boundary", "tasks"])
        );
    }

    /// The marker names only the keys still holding a restored list: a later
    /// result's own value for a key un-names it, a seeded key is never named,
    /// and an empty set leaves no marker (spec 080).
    #[test]
    fn a_later_result_un_names_the_restored_list_it_replaced() {
        let procedure = Procedure {
            command: "implement".into(),
            steps: vec![],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            fixture_repo(),
            ctx_with_feature("001-x"),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        walker.note_restored_lists(
            &["skipped".into(), "findings".into(), "feature".into()],
            &["skipped".into(), "findings".into(), "feature".into()],
        );
        assert_eq!(
            walker.context[payload::RESTORED_LISTS],
            serde_json::json!(["findings", "skipped"])
        );
        walker.note_restored_lists(&["skipped".into(), "clean".into()], &[]);
        assert_eq!(
            walker.context[payload::RESTORED_LISTS],
            serde_json::json!(["findings"])
        );
        walker.note_restored_lists(&["findings".into()], &[]);
        assert!(walker.context.get(payload::RESTORED_LISTS).is_none());
    }

    /// On the exec path a cross-spec surface past the read size reaches the
    /// walker whole: dispatching `diff-cross-spec` leaves its file form, its
    /// count, and every sibling path, read back from the list file that
    /// holds them (066 scenario `scope-results-have-a-bounded-size`; spec 080).
    #[test]
    fn a_cross_spec_surface_past_the_read_size_reaches_the_context_through_its_list_file() {
        use crate::primitives::git_fixture::{commit_all, write};
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        write(
            &tmp.path().join("specs/001-x/spec.md"),
            "---\nstatus: in-progress\ndependencies: []\n---\n",
        );
        commit_all(&repository, "begin");
        let mut siblings: Vec<String> = (0..12)
            .map(|i| format!("specs/002-y/scenarios/s{i}.md"))
            .collect();
        siblings.sort();
        for path in &siblings {
            write(&tmp.path().join(path), "x\n");
        }
        // The commit is 001-x's by its directory, as `/implement` commits a task's work with
        // its tick (spec 083, AC20).
        write(&tmp.path().join("specs/001-x/tasks.md"), "- [x] work\n");
        commit_all(&repository, "feat(001): work");
        write(
            &tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 300\n",
        );

        let procedure = Procedure {
            command: "implement".into(),
            steps: vec![Step::Primitive {
                number: StepNumber(vec![1]),
                name: "diff-cross-spec".into(),
                prose: String::new(),
                location: loc(),
            }],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            ctx_with_feature("001-x"),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert!(matches!(walker.run().unwrap(), WalkOutcome::Complete));
        assert_eq!(walker.context["form"], "file");
        assert_eq!(
            walker.context["cross-spec-paths"],
            serde_json::json!(siblings)
        );
        assert_eq!(walker.context["cross-spec-count"], siblings.len());
        let file = walker.context["lists-file"].as_str().unwrap().to_string();
        let lists: Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.path().join(file)).unwrap()).unwrap();
        assert_eq!(lists["cross-spec-paths"], serde_json::json!(siblings));
    }

    // --- 022 task 66: `/implement`'s stops and its two transitions -----------

    const GATE_PROSE: &str =
        "Present a summary and ask the user to approve the transition to done.";
    const TALLY_PROSE: &str = "Invoke `read-tasks` to tally completion. When any checkbox remains \
         unchecked, halt with the incomplete-tasks report: name the specific unchecked tasks.";

    /// A one-spec repo at `status`, whose markdown passes markdownlint's
    /// defaults, holding `tasks`. With `lint`, the checkout's pinned
    /// markdownlint is linked in, as `tests/lint_markdown_scope.rs` links it,
    /// so `check-review-gate`'s lint runs and finds nothing.
    fn implement_repo(status: &str, tasks: &str, lint: bool) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/007-gate");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            format!(
                "---\nstatus: {status}\ndependencies: []\n---\n\n# 007 — Gate\n\n\
                 ## Acceptance Criteria\n\n- [x] AC1: The gate reads this spec.\n"
            ),
        )
        .unwrap();
        std::fs::write(dir.join("tasks.md"), tasks).unwrap();
        if lint {
            link_markdownlint(tmp.path());
        }
        tmp
    }

    const OPEN_TASK: &str =
        "# 007 — Tasks\n\n## 1. A task left open\n\n- [ ] An unchecked subtask.\n";
    const DONE_TASK: &str = "# 007 — Tasks\n\n## 1. A finished task\n\n- [x] A checked subtask.\n";

    fn primitive_at(n: u32, name: &str, prose: &str) -> Step {
        Step::Primitive {
            number: StepNumber(vec![n]),
            name: name.into(),
            prose: prose.into(),
            location: loc(),
        }
    }

    fn prose_at(n: u32, text: &str) -> Step {
        Step::Prose {
            number: StepNumber(vec![n]),
            text: text.into(),
            location: loc(),
        }
    }

    /// Walk an `/implement` procedure of `steps` over `repo`, seeded with the
    /// session's `from` and `to` as given, answering every gate with `confirm`.
    fn walk_implement(
        steps: Vec<Step>,
        repo: &Path,
        seed: (&str, &str),
        confirm: bool,
    ) -> (WalkOutcome, Vec<Value>) {
        let procedure = Procedure {
            command: "implement".into(),
            steps,
        };
        let mut context = ctx_with_feature("007-gate");
        context.insert("from".into(), Value::String(seed.0.into()));
        context.insert("to".into(), Value::String(seed.1.into()));
        let response = serde_json::json!({
            "type": "gate-response", "request-id": "req-1", "confirmed": confirm,
        });
        let mut reader = Cursor::new(format!("{response}\n"));
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            repo.to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        let envelopes = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        (outcome, envelopes)
    }

    fn status_of(repo: &Path) -> String {
        crate::primitives::prune_tasks::read_status(
            &repo.join("specs/007-gate"),
            "specs",
            "007-gate",
        )
        .unwrap()
    }

    fn dispatched(envelopes: &[Value], name: &str) -> bool {
        envelopes
            .iter()
            .any(|e| e["message"] == format!("dispatching primitive `{name}`"))
    }

    /// A blocked gate at step 11 stops the walk with its own verdict, so a
    /// confirmation step 12 would ask for is never asked and step 13 writes no
    /// status (022 task 66; scenario `implement-completion-gate`).
    #[cfg(unix)]
    #[test]
    fn a_blocked_gate_stops_the_walk_before_its_confirmation_and_writes_no_status() {
        let tmp = implement_repo("in-progress", OPEN_TASK, true);
        let steps = vec![
            primitive_at(11, "check-review-gate", "Invoke `check-review-gate`."),
            prose_at(12, GATE_PROSE),
            primitive_at(13, "set-status", "On confirmation, invoke `set-status`."),
        ];
        let (outcome, envelopes) = walk_implement(steps, tmp.path(), ("in-progress", "done"), true);
        assert_eq!(outcome, WalkOutcome::Complete);
        let last = envelopes.last().unwrap();
        assert_eq!(last["type"], "complete", "{last}");
        assert_eq!(
            last["result"]["halted"],
            serde_json::json!({ "step": "11", "primitive": "check-review-gate" }),
            "{last}"
        );
        assert_eq!(last["result"]["passed"], false, "{last}");
        assert_eq!(last["result"]["blocked-by"], "unchecked-task", "{last}");
        assert!(
            last["result"]["message"]
                .as_str()
                .unwrap()
                .starts_with("blocked:"),
            "{last}"
        );
        assert!(
            !envelopes.iter().any(|e| e["type"] == "gate-confirm"),
            "{envelopes:?}"
        );
        assert!(!dispatched(&envelopes, "set-status"), "{envelopes:?}");
        assert_eq!(status_of(tmp.path()), "in-progress");
    }

    /// Step 9 stops the walk on an unchecked box, naming its task, and step 1,
    /// which reads the same primitive without the phrase, does not.
    #[test]
    fn the_tally_step_stops_on_an_unchecked_box_and_the_first_read_does_not() {
        let tmp = implement_repo("in-progress", OPEN_TASK, false);
        let steps = vec![
            primitive_at(
                1,
                "read-tasks",
                "Invoke `read-tasks` to load the ordered task list.",
            ),
            primitive_at(9, "read-tasks", TALLY_PROSE),
            primitive_at(11, "check-review-gate", "Invoke `check-review-gate`."),
        ];
        let (outcome, envelopes) = walk_implement(steps, tmp.path(), ("in-progress", "done"), true);
        assert_eq!(outcome, WalkOutcome::Complete);
        let last = envelopes.last().unwrap();
        assert_eq!(
            last["result"]["halted"],
            serde_json::json!({ "step": "9", "primitive": "read-tasks" }),
            "{last}"
        );
        assert_eq!(
            last["result"]["unchecked-tasks"],
            serde_json::json!([{
                "number": "1", "heading": "A task left open",
                "unchecked-subtasks": 1, "done-when-unchecked": false,
            }]),
            "{last}"
        );
        assert!(
            !dispatched(&envelopes, "check-review-gate"),
            "{envelopes:?}"
        );

        let tmp = implement_repo("in-progress", DONE_TASK, false);
        let steps = vec![primitive_at(9, "read-tasks", TALLY_PROSE)];
        let (outcome, envelopes) = walk_implement(steps, tmp.path(), ("in-progress", "done"), true);
        assert_eq!(outcome, WalkOutcome::Complete);
        assert!(
            envelopes.last().unwrap()["result"].get("halted").is_none(),
            "{envelopes:?}"
        );
    }

    /// Step 4 writes `planned` → `in-progress` and dispatches nothing on a spec
    /// already `in-progress`; step 13, after a confirmed gate, writes
    /// `in-progress` → `done`; neither reads the session's `from` and `to`,
    /// seeded here for the other transition.
    #[test]
    fn each_set_status_step_writes_its_own_transition_not_the_sessions() {
        let step_four = || vec![primitive_at(4, "set-status", "Invoke `set-status`.")];

        let tmp = implement_repo("planned", OPEN_TASK, false);
        let (outcome, _) = walk_implement(step_four(), tmp.path(), ("in-progress", "done"), true);
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(status_of(tmp.path()), "in-progress");

        let tmp = implement_repo("in-progress", DONE_TASK, false);
        let (outcome, envelopes) =
            walk_implement(step_four(), tmp.path(), ("in-progress", "done"), true);
        assert_eq!(outcome, WalkOutcome::Complete);
        assert!(!dispatched(&envelopes, "set-status"), "{envelopes:?}");
        assert!(
            envelopes
                .iter()
                .any(|e| e["message"] == "skipping `set-status`: the spec is already in-progress"),
            "{envelopes:?}"
        );
        assert_eq!(status_of(tmp.path()), "in-progress");

        let tmp = implement_repo("in-progress", DONE_TASK, false);
        let steps = vec![
            prose_at(12, GATE_PROSE),
            primitive_at(13, "set-status", "On confirmation, invoke `set-status`."),
        ];
        let (outcome, _) = walk_implement(steps, tmp.path(), ("planned", "in-progress"), true);
        assert_eq!(outcome, WalkOutcome::Complete);
        assert_eq!(status_of(tmp.path()), "done");
    }

    /// The rules above read `/implement`'s own steps: the source must keep one
    /// `read-tasks` step carrying the tally phrase, after an earlier
    /// `read-tasks` without it and before `check-review-gate`, and exactly two
    /// `set-status` steps with the one gate between them. A reworded step that
    /// broke either would otherwise silently drop a stop or a transition.
    #[test]
    fn implement_md_keeps_the_steps_the_stops_and_transitions_read() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/implement.md");
        let source = std::fs::read_to_string(&path).unwrap();
        let procedure = crate::parser::parse(&source, "implement").unwrap();
        let at = |pred: &dyn Fn(&Step) -> bool| -> Vec<usize> {
            procedure
                .steps
                .iter()
                .enumerate()
                .filter(|(_, s)| pred(s))
                .map(|(i, _)| i)
                .collect()
        };
        let named =
            |step: &Step, want: &str| matches!(step, Step::Primitive { name, .. } if name == want);
        let tally = at(&|s| {
            matches!(s, Step::Primitive { name, prose, .. }
                if name == "read-tasks" && prose.to_lowercase().contains(stops::HALT_ON_UNCHECKED))
        });
        let reads = at(&|s| named(s, "read-tasks"));
        let gate_checks = at(&|s| named(s, "check-review-gate"));
        let statuses = at(&|s| named(s, "set-status"));
        let gates = at(&|s| match s {
            Step::Primitive { name, .. } => name == "gate-confirm",
            Step::Prose { text, .. } => text.to_lowercase().contains(GATE_TRIGGER),
            Step::Extension { .. } => false,
        });
        assert_eq!(
            tally.len(),
            1,
            "one tally step carries the phrase: {tally:?}"
        );
        assert!(
            reads.first() < tally.first(),
            "a read-tasks step precedes the tally: {reads:?}"
        );
        assert_eq!(gate_checks.len(), 1, "{gate_checks:?}");
        assert!(
            tally[0] < gate_checks[0],
            "the tally precedes the review gate"
        );
        assert_eq!(gates.len(), 1, "one confirmation gate: {gates:?}");
        assert!(
            gate_checks[0] < gates[0],
            "the review gate precedes the confirmation"
        );
        assert_eq!(statuses.len(), 2, "two set-status steps: {statuses:?}");
        assert!(
            statuses[0] < gates[0] && gates[0] < statuses[1],
            "the gate lies between the two set-status steps: {statuses:?} {gates:?}"
        );
        let stop = at(&|s| match s {
            Step::Primitive { prose, .. } | Step::Extension { prose, .. } => {
                prose.to_lowercase().contains(stops::STOP_BEFORE_TASKS)
            }
            Step::Prose { text, .. } => text.to_lowercase().contains(stops::STOP_BEFORE_TASKS),
        });
        assert_eq!(
            stop,
            vec![statuses[0]],
            "step 4's stop phrase is on the first set-status step and on no other: {stop:?}"
        );
    }

    // --- 022 task 67: step 4 stops a `draft`, `clarified` or `done` spec -----

    const STOP_PROSE: &str = "When the spec is `draft`, `clarified` or `done`, stop here — \
         before any task is walked, changing nothing — and report. When the spec is still \
         `planned`, invoke `set-status`.";

    /// An `/implement` procedure shaped as the command is: `read-tasks` at
    /// step 1, step 4's stop on its `set-status`, `writeCode` at step 5, and
    /// step 13's `set-status` after the gate.
    fn stop_steps() -> Vec<Step> {
        vec![
            primitive_at(
                1,
                "read-tasks",
                "Invoke `read-tasks` to load the ordered task list.",
            ),
            primitive_at(4, "set-status", STOP_PROSE),
            Step::Extension {
                number: StepNumber(vec![5]),
                identifier: "writeCode".into(),
                prose: "Implement the first incomplete task.".into(),
                location: loc(),
            },
            prose_at(12, GATE_PROSE),
            primitive_at(13, "set-status", "On confirmation, invoke `set-status`."),
        ]
    }

    /// Every file under `dir` with its bytes, so a walk that wrote nothing
    /// leaves the snapshot equal.
    fn snapshot(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        let mut files = std::collections::BTreeMap::new();
        let mut pending = vec![dir.to_path_buf()];
        while let Some(next) = pending.pop() {
            for entry in std::fs::read_dir(&next).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                } else {
                    files.insert(path.clone(), std::fs::read(&path).unwrap());
                }
            }
        }
        files
    }

    /// Write `.ductus/config.toml` naming the command namespace `acme`.
    fn name_namespace(repo: &Path) {
        std::fs::create_dir_all(repo.join(".ductus")).unwrap();
        std::fs::write(
            repo.join(".ductus/config.toml"),
            "[host]\nproject = \"acme\"\n",
        )
        .unwrap();
    }

    /// A spec that is `draft`, `clarified` or `done` stops at step 4 before
    /// step 1 is dispatched, with or without a `tasks.md`: the walk completes
    /// with `halted`, the status and the step's message under the project's
    /// namespace, asks the host nothing and leaves every file as it was
    /// (022 task 67).
    #[test]
    fn step_four_stops_a_draft_clarified_or_done_spec_before_any_step() {
        let cases = [
            (
                "draft",
                true,
                "Spec has unresolved open questions. Run `/acme:clarify` first.",
            ),
            (
                "draft",
                false,
                "Spec has unresolved open questions. Run `/acme:clarify` first.",
            ),
            (
                "clarified",
                false,
                "No plan exists. Run `/acme:plan` first.",
            ),
            (
                "done",
                true,
                "`007-gate` is `done` for what it specifies; this request is not part of it. \
                 Run `/acme:amend` to capture new work as a scenario.",
            ),
        ];
        for (status, with_tasks, message) in cases {
            let tmp = implement_repo(status, OPEN_TASK, false);
            if !with_tasks {
                std::fs::remove_file(tmp.path().join("specs/007-gate/tasks.md")).unwrap();
            }
            name_namespace(tmp.path());
            let before = snapshot(tmp.path());
            let (outcome, envelopes) =
                walk_implement(stop_steps(), tmp.path(), ("planned", "in-progress"), true);
            assert_eq!(outcome, WalkOutcome::Complete, "{status}: {envelopes:?}");
            let last = envelopes.last().unwrap();
            assert_eq!(last["type"], "complete", "{status}: {last}");
            assert_eq!(
                last["result"]["halted"],
                serde_json::json!({ "step": "4", "primitive": "set-status" }),
                "{status}: {last}"
            );
            assert_eq!(last["result"]["status"], status, "{last}");
            assert_eq!(last["result"]["message"], message, "{last}");
            assert!(
                !envelopes.iter().any(|e| e["message"]
                    .as_str()
                    .is_some_and(|m| m.starts_with("dispatching"))),
                "{status}: {envelopes:?}"
            );
            assert!(
                !envelopes
                    .iter()
                    .any(|e| e["type"] == "llm-request" || e["type"] == "gate-confirm"),
                "{status}: {envelopes:?}"
            );
            assert_eq!(
                snapshot(tmp.path()),
                before,
                "{status}: the walk wrote a file"
            );
        }
    }

    /// Step 4's stop walks past a `planned` spec, which it moves to
    /// `in-progress`, and an `in-progress` one, and it is `/implement`'s
    /// alone: another command's step carrying the phrase stops nothing.
    #[test]
    fn step_four_walks_past_a_planned_or_in_progress_spec_and_other_commands() {
        let steps = || {
            vec![
                primitive_at(
                    1,
                    "read-tasks",
                    "Invoke `read-tasks` to load the ordered task list.",
                ),
                primitive_at(4, "set-status", STOP_PROSE),
            ]
        };
        for (status, after) in [("planned", "in-progress"), ("in-progress", "in-progress")] {
            let tmp = implement_repo(status, OPEN_TASK, false);
            let (outcome, envelopes) =
                walk_implement(steps(), tmp.path(), ("planned", "in-progress"), true);
            assert_eq!(outcome, WalkOutcome::Complete, "{status}: {envelopes:?}");
            assert!(dispatched(&envelopes, "read-tasks"), "{envelopes:?}");
            assert!(
                envelopes.last().unwrap()["result"].get("halted").is_none(),
                "{status}: {envelopes:?}"
            );
            assert_eq!(status_of(tmp.path()), after);
        }

        let tmp = implement_repo("draft", OPEN_TASK, false);
        let procedure = Procedure {
            command: "plan".into(),
            steps: vec![primitive_at(
                4,
                "read-tasks",
                "Stop here — before any task is walked, changing nothing.",
            )],
        };
        let mut reader = Cursor::new(String::new());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            tmp.path().to_path_buf(),
            ctx_with_feature("007-gate"),
            &mut reader,
            &mut writer,
        )
        .unwrap();
        assert_eq!(walker.run().unwrap(), WalkOutcome::Complete);
        let envelopes: Vec<Value> = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert!(dispatched(&envelopes, "read-tasks"), "{envelopes:?}");
        assert!(
            envelopes.last().unwrap()["result"].get("halted").is_none(),
            "{envelopes:?}"
        );
    }

    /// The real `framework/commands/implement.md`, walked on a `clarified`
    /// spec with no `tasks.md`, stops at its step 4 without dispatching its
    /// step 1, which would fail on the missing file.
    #[test]
    fn the_real_implement_md_stops_a_clarified_spec_at_step_four() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/implement.md");
        let source = std::fs::read_to_string(&path).unwrap();
        let procedure = crate::parser::parse(&source, "implement").unwrap();
        let tmp = implement_repo("clarified", OPEN_TASK, false);
        std::fs::remove_file(tmp.path().join("specs/007-gate/tasks.md")).unwrap();
        let (outcome, envelopes) = walk_implement(
            procedure.steps,
            tmp.path(),
            ("planned", "in-progress"),
            true,
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let last = envelopes.last().unwrap();
        assert_eq!(
            last["result"]["halted"],
            serde_json::json!({ "step": "4", "primitive": "set-status" }),
            "{last}"
        );
        assert_eq!(last["result"]["status"], "clarified", "{last}");
        assert!(!dispatched(&envelopes, "read-tasks"), "{envelopes:?}");
    }

    /// A host config that cannot be read halts the stop with an error naming
    /// it, rather than a message under a namespace it guessed (`CFG-ENV-008`).
    #[test]
    fn a_host_config_that_cannot_be_read_halts_step_fours_stop() {
        let tmp = implement_repo("draft", OPEN_TASK, false);
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(tmp.path().join(".ductus/session.toml"), "not = [toml\n").unwrap();
        let (outcome, envelopes) =
            walk_implement(stop_steps(), tmp.path(), ("planned", "in-progress"), true);
        let WalkOutcome::Errored { code, message } = outcome else {
            panic!("expected the walk to halt, got {outcome:?}: {envelopes:?}");
        };
        assert_eq!(code, "config-unreadable");
        assert!(message.contains("session.toml"), "{message}");
        assert_eq!(envelopes.last().unwrap()["type"], "error", "{envelopes:?}");
        assert!(!dispatched(&envelopes, "read-tasks"), "{envelopes:?}");
    }

    /// Step 9 reads a clause's state from the real `read-tasks` result: a task
    /// whose every subtask is checked and whose checkbox-form done-when clause
    /// is not stops the walk, named with `done-when-unchecked`, so a renamed
    /// result key fails here rather than rounding the clause up to complete.
    #[test]
    fn the_tally_step_stops_on_an_unchecked_done_when_clause_read_tasks_reports() {
        let tasks = "# 007 — Tasks\n\n## 1. A task whose clause is open\n\n\
                     - [x] A checked subtask.\n- [ ] **Done when**: the clause is ticked.\n";
        let tmp = implement_repo("in-progress", tasks, false);
        let steps = vec![primitive_at(9, "read-tasks", TALLY_PROSE)];
        let (outcome, envelopes) = walk_implement(steps, tmp.path(), ("in-progress", "done"), true);
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let last = envelopes.last().unwrap();
        assert_eq!(
            last["result"]["halted"],
            serde_json::json!({ "step": "9", "primitive": "read-tasks" }),
            "{last}"
        );
        assert_eq!(
            last["result"]["unchecked-tasks"],
            serde_json::json!([{
                "number": "1", "heading": "A task whose clause is open",
                "unchecked-subtasks": 0, "done-when-unchecked": true,
            }]),
            "{last}"
        );
    }

    /// Step 9's stop judges a `read-tasks` result past the read size by the
    /// list the walk restores from the file it names, never by the counts
    /// left inline.
    #[test]
    fn the_tally_step_stops_on_a_read_tasks_result_in_its_list_file_form() {
        let tmp = implement_repo("in-progress", OPEN_TASK, false);
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[artifacts]\nread-size-bytes = 1\n",
        )
        .unwrap();
        let steps = vec![primitive_at(9, "read-tasks", TALLY_PROSE)];
        let (outcome, envelopes) = walk_implement(steps, tmp.path(), ("in-progress", "done"), true);
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let last = envelopes.last().unwrap();
        assert_eq!(
            last["result"]["halted"],
            serde_json::json!({ "step": "9", "primitive": "read-tasks" }),
            "{last}"
        );
        assert_eq!(
            last["result"]["unchecked-tasks"],
            serde_json::json!([{
                "number": "1", "heading": "A task left open",
                "unchecked-subtasks": 1, "done-when-unchecked": false,
            }]),
            "{last}"
        );
    }

    /// A status step 4's stop cannot read, here a frontmatter naming none,
    /// leaves the walk to run its steps rather than stopping it.
    #[test]
    fn an_unreadable_status_leaves_the_walk_to_run_its_steps() {
        let tmp = implement_repo("draft", OPEN_TASK, false);
        std::fs::write(
            tmp.path().join("specs/007-gate/spec.md"),
            "---\ndependencies: []\n---\n\n# 007 — Gate\n",
        )
        .unwrap();
        let steps = vec![
            primitive_at(
                1,
                "read-tasks",
                "Invoke `read-tasks` to load the ordered task list.",
            ),
            primitive_at(4, "read-tasks", STOP_PROSE),
        ];
        let (outcome, envelopes) =
            walk_implement(steps, tmp.path(), ("planned", "in-progress"), true);
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert!(dispatched(&envelopes, "read-tasks"), "{envelopes:?}");
        assert!(
            envelopes.last().unwrap()["result"].get("halted").is_none(),
            "{envelopes:?}"
        );
    }

    // --- 022 task 69: `/clarify`'s branches and its two transitions ---------

    /// A committed one-spec repo at `status`, under the command namespace
    /// `acme`, its body holding the open question "Which store?" when
    /// `body_question`, and its scenario `retry` holding "What limit?".
    fn clarify_repo(status: &str, body_question: bool) -> tempfile::TempDir {
        use crate::primitives::git_fixture::{commit_all, write};
        let tmp = tempfile::tempdir().unwrap();
        let repository = git2::Repository::init(tmp.path()).unwrap();
        let questions = if body_question {
            "- Which store?\n"
        } else {
            "*None — all resolved.*\n"
        };
        write(
            &tmp.path().join("specs/007-gate/spec.md"),
            &format!(
                "---\nstatus: {status}\ndependencies: []\n---\n\n# 007 — Gate\n\n\
                 ## Acceptance Criteria\n\n- [ ] AC1: The walk reads this spec.\n\n\
                 ## Open Questions\n\n{questions}\n## Resolved Questions\n\n*None yet.*\n"
            ),
        );
        write(
            &tmp.path().join("specs/007-gate/scenarios/retry.md"),
            "---\nsection: \"Acceptance Criteria\"\n---\n\n# retry\n\n\
             ## Open Questions\n\n- What limit?\n",
        );
        name_namespace(tmp.path());
        commit_all(&repository, "begin");
        // Steps 11 and 14 lint without reaching for `npx` (022 task 70).
        link_markdownlint(tmp.path());
        tmp
    }

    /// Link the checkout's pinned markdownlint into `repo`, as
    /// `implement_repo` does, so a lint step runs it rather than `npx`.
    fn link_markdownlint(repo: &Path) {
        let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../node_modules");
        assert!(
            modules.join(".bin/markdownlint-cli2").exists(),
            "run `npm ci` at the checkout root: this test lints with the pinned markdownlint"
        );
        #[cfg(unix)]
        std::os::unix::fs::symlink(&modules, repo.join("node_modules")).unwrap();
    }

    /// Walk a `/clarify` procedure of `steps` over `repo`, the session
    /// targeting `007-gate` with `seeds` beside it, reading `responses`.
    fn walk_clarify_steps(
        steps: Vec<Step>,
        repo: &Path,
        seeds: &[(&str, &str)],
        responses: &str,
    ) -> (WalkOutcome, Vec<Value>) {
        let (outcome, envelopes, _) = walk_clarify_steps_in(steps, repo, seeds, responses);
        (outcome, envelopes)
    }

    /// [`walk_clarify_steps`], returning the walker's context as the walk
    /// left it too.
    fn walk_clarify_steps_in(
        steps: Vec<Step>,
        repo: &Path,
        seeds: &[(&str, &str)],
        responses: &str,
    ) -> (WalkOutcome, Vec<Value>, Map<String, Value>) {
        let procedure = Procedure {
            command: "clarify".into(),
            steps,
        };
        let mut context = ctx_with_feature("007-gate");
        context.insert("path".into(), Value::String("specs/007-gate".into()));
        for (key, value) in seeds {
            context.insert((*key).into(), Value::String((*value).into()));
        }
        let mut reader = Cursor::new(responses.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            repo.to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        let context = std::mem::take(&mut walker.context);
        drop(walker);
        let envelopes = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        (outcome, envelopes, context)
    }

    /// The real `framework/commands/clarify.md`'s steps.
    fn real_clarify_steps() -> Vec<Step> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/clarify.md");
        let source = std::fs::read_to_string(&path).unwrap();
        crate::parser::parse(&source, "clarify").unwrap().steps
    }

    fn gate_response(n: u32, confirmed: bool) -> String {
        format!(
            "{{\"type\":\"gate-response\",\"request-id\":\"req-{n}\",\"confirmed\":{confirmed}}}\n"
        )
    }

    /// The text of each question the walk asked, in order.
    fn asked(envelopes: &[Value]) -> Vec<&str> {
        requests(envelopes)
            .iter()
            .map(|envelope| envelope["request"]["question"]["text"].as_str().unwrap())
            .collect()
    }

    /// Each primitive the walk dispatched, in order.
    fn dispatches(envelopes: &[Value]) -> Vec<&str> {
        envelopes
            .iter()
            .filter(|e| {
                e["message"]
                    .as_str()
                    .is_some_and(|m| m.starts_with("dispatching primitive"))
            })
            .filter_map(|e| e["primitive"].as_str())
            .collect()
    }

    const RECOVERY_PROSE: &str = "Recovery-branch revert (only when step 2 took the recovery \
         branch): on the user's confirmation, invoke `set-status` (from the current status, to \
         `draft`).";
    const ADVANCE_PROSE: &str =
        "Invoke `set-status` to flip the spec frontmatter's status from `draft` to `clarified`.";

    fn ask_step() -> Step {
        Step::Extension {
            number: StepNumber(vec![6]),
            identifier: "askClarifyQuestion".into(),
            prose: "Resolve open questions one at a time.".into(),
            location: loc(),
        }
    }

    /// The real `clarify.md` reaches step 6 on a spec at any status, where
    /// its step 3's `set-status` halted every walk with
    /// `primitive-args-mismatch` before a question was asked (046 task 11's
    /// probe): each walk asks the scenario's question, and none dispatches
    /// `set-status` before it (022 task 69).
    #[test]
    fn every_walk_of_the_real_clarify_md_reaches_step_six() {
        for status in ["draft", "in-progress", "done"] {
            let tmp = clarify_repo(status, false);
            let responses = [
                llm_response(1, "{\"answer\":\"sixty\"}"),
                gate_response(2, false),
            ]
            .concat();
            let (_, envelopes) =
                walk_clarify_steps(real_clarify_steps(), tmp.path(), &[], &responses);
            assert_eq!(
                asked(&envelopes),
                ["What limit?"],
                "{status}: {envelopes:?}"
            );
            let first_request = envelopes
                .iter()
                .position(|e| e["type"] == "llm-request")
                .unwrap();
            assert!(
                !dispatches(&envelopes[..first_request]).contains(&"set-status"),
                "{status}: {envelopes:?}"
            );
        }
    }

    /// A spec `clarified`, `planned` or `in-progress` with no body question,
    /// or a `done` one whatever its body holds, asks the scenarios' questions
    /// alone at step 6 and ends the walk there: a clean `complete` naming
    /// step 2's `read-spec` in `halted`, with the status and the Gate table's
    /// message under the project's namespace, having asked no gate, written
    /// no status and dispatched none of steps 3–5 (022 task 69).
    #[test]
    fn a_stop_branch_of_the_real_clarify_md_asks_the_scenarios_questions_and_ends_there() {
        let cases = [
            (
                "clarified",
                false,
                "Spec is already `clarified`. Run `/acme:plan` to create the technical plan.",
            ),
            (
                "planned",
                false,
                "Spec is already `planned`. Run `/acme:implement` to continue implementation.",
            ),
            (
                "in-progress",
                false,
                "Spec is already `in-progress`. Run `/acme:implement` to continue implementation.",
            ),
            (
                "done",
                true,
                "`007-gate` is `done` for what it specifies; this request is not part of it. \
                 Run `/acme:amend` to capture this as a scenario instead.",
            ),
        ];
        for (status, body_question, message) in cases {
            let tmp = clarify_repo(status, body_question);
            let before = snapshot(&tmp.path().join("specs"));
            let (outcome, envelopes) = walk_clarify_steps(
                real_clarify_steps(),
                tmp.path(),
                &[("from", "draft"), ("to", "clarified")],
                &llm_response(1, "{\"answer\":\"sixty\"}"),
            );
            assert_eq!(outcome, WalkOutcome::Complete, "{status}: {envelopes:?}");
            let last = envelopes.last().unwrap();
            assert_eq!(last["type"], "complete", "{status}: {last}");
            assert_eq!(
                last["result"]["halted"],
                serde_json::json!({ "step": "2", "primitive": "read-spec" }),
                "{status}: {last}"
            );
            assert_eq!(last["result"]["status"], status, "{last}");
            assert_eq!(last["result"]["message"], message, "{last}");
            assert_eq!(
                asked(&envelopes),
                ["What limit?"],
                "{status}: {envelopes:?}"
            );
            assert_eq!(
                dispatches(&envelopes),
                ["resolve-session", "read-spec"],
                "{status}: {envelopes:?}"
            );
            assert!(
                !envelopes.iter().any(|e| e["type"] == "gate-confirm"),
                "{status}: {envelopes:?}"
            );
            assert_eq!(
                snapshot(&tmp.path().join("specs")),
                before,
                "{status}: the walk wrote a file"
            );
        }
    }

    /// The recovery branch asks at step 3 before it reverts: declined, the
    /// walk ends as a denied gate does, asking no question and writing
    /// nothing (022 task 69).
    #[test]
    fn a_declined_recovery_of_the_real_clarify_md_writes_nothing() {
        let tmp = clarify_repo("in-progress", true);
        let before = snapshot(&tmp.path().join("specs"));
        let (outcome, envelopes) = walk_clarify_steps(
            real_clarify_steps(),
            tmp.path(),
            &[],
            &gate_response(1, false),
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let gate = envelopes
            .iter()
            .find(|e| e["type"] == "gate-confirm")
            .unwrap();
        assert_eq!(gate["gate"], "step-3", "{gate}");
        assert!(
            envelopes.iter().any(|e| e["message"]
                == "the spec is `in-progress` with 1 open question(s) in its body: step 3 asks \
                    to revert it to `draft`"),
            "{envelopes:?}"
        );
        assert_eq!(
            envelopes.last().unwrap()["result"],
            serde_json::json!({ "confirmed": false, "gate": "step-3" })
        );
        assert!(requests(&envelopes).is_empty(), "{envelopes:?}");
        assert!(
            !dispatches(&envelopes).contains(&"set-status"),
            "{envelopes:?}"
        );
        assert_eq!(snapshot(&tmp.path().join("specs")), before);
    }

    /// Confirmed, the recovery revert writes `draft` from the spec's own
    /// status, never the session's `from` and `to`, only after its gate, and
    /// the walk goes on as a `draft` spec's does, asking the body's question
    /// and then the scenario's (022 task 69).
    #[test]
    fn a_confirmed_recovery_reverts_to_draft_only_after_its_confirmation() {
        let tmp = clarify_repo("planned", true);
        let steps = vec![
            primitive_at(2, "read-spec", "Invoke `read-spec` and branch."),
            primitive_at(3, "set-status", RECOVERY_PROSE),
            ask_step(),
        ];
        let responses = [
            gate_response(1, true),
            llm_response(2, "{\"answer\":\"postgres\"}"),
            llm_response(3, "{\"answer\":\"sixty\"}"),
        ]
        .concat();
        let (outcome, envelopes) = walk_clarify_steps(
            steps,
            tmp.path(),
            &[("from", "draft"), ("to", "clarified")],
            &responses,
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let gate = envelopes
            .iter()
            .position(|e| e["type"] == "gate-confirm")
            .unwrap();
        let revert = envelopes
            .iter()
            .position(|e| e["message"] == "dispatching primitive `set-status`")
            .unwrap();
        assert!(gate < revert, "{envelopes:?}");
        assert_eq!(status_of(tmp.path()), "draft");
        assert_eq!(asked(&envelopes), ["Which store?", "What limit?"]);
        assert!(
            envelopes.last().unwrap()["result"].get("halted").is_none(),
            "{envelopes:?}"
        );
    }

    /// Step 3 dispatches nothing off the recovery branch, and step 13 writes
    /// `draft` → `clarified` after its gate; neither reads the session's
    /// `from` and `to`, seeded here for another transition (022 task 69).
    #[test]
    fn each_clarify_set_status_step_writes_its_own_transition_not_the_sessions() {
        let tmp = clarify_repo("draft", false);
        let steps = vec![
            primitive_at(2, "read-spec", "Invoke `read-spec` and branch."),
            primitive_at(3, "set-status", RECOVERY_PROSE),
            prose_at(12, GATE_PROSE),
            primitive_at(13, "set-status", ADVANCE_PROSE),
        ];
        let (outcome, envelopes) = walk_clarify_steps(
            steps,
            tmp.path(),
            &[("from", "in-progress"), ("to", "done")],
            &gate_response(1, true),
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert!(
            envelopes.iter().any(|e| e["message"]
                == "skipping `set-status`: step 2 took no recovery branch"
                && e["step"] == "3"),
            "{envelopes:?}"
        );
        assert_eq!(
            dispatches(&envelopes),
            ["read-spec", "set-status"],
            "{envelopes:?}"
        );
        assert_eq!(status_of(tmp.path()), "clarified");
    }

    /// A scenario-targeted walk of the real `clarify.md` walks steps 1, 6 and
    /// 14 alone: it dispatches the session and wrap-up steps, asks its
    /// scenario's question and no other, asks no gate and writes no status
    /// (022 task 69).
    #[test]
    fn a_scenario_targeted_walk_of_the_real_clarify_md_walks_steps_one_six_and_fourteen() {
        let tmp = clarify_repo("draft", true);
        let (_, envelopes) = walk_clarify_steps(
            real_clarify_steps(),
            tmp.path(),
            &[
                ("scenario", "retry"),
                ("scenario-path", "specs/007-gate/scenarios/retry.md"),
            ],
            &llm_response(1, "{\"answer\":\"sixty\"}"),
        );
        assert_eq!(asked(&envelopes), ["What limit?"], "{envelopes:?}");
        assert_eq!(
            requests(&envelopes)[0]["request"]["question"]["scenario-path"],
            "specs/007-gate/scenarios/retry.md"
        );
        assert_eq!(
            dispatches(&envelopes),
            ["resolve-session", "lint-markdown"],
            "{envelopes:?}"
        );
        let lint = envelopes
            .iter()
            .find(|e| e["message"] == "dispatching primitive `lint-markdown`")
            .unwrap();
        assert_eq!(lint["step"], "14", "{lint}");
        assert!(
            !envelopes.iter().any(|e| e["type"] == "gate-confirm"),
            "{envelopes:?}"
        );
        assert_eq!(status_of(tmp.path()), "draft");
    }

    /// A feature-targeted walk passes over the scenario wrap-up, saying so.
    #[test]
    fn a_feature_targeted_clarify_skips_the_scenario_wrap_up() {
        let tmp = clarify_repo("draft", false);
        let steps = vec![primitive_at(
            14,
            "lint-markdown",
            "Scenario-targeted wrap-up (scenario-targeted runs only): lint the scenario.",
        )];
        let (outcome, envelopes) = walk_clarify_steps(steps, tmp.path(), &[], "");
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert!(dispatches(&envelopes).is_empty(), "{envelopes:?}");
        assert!(
            envelopes.iter().any(|e| e["message"]
                == "skipping `lint-markdown`: the scenario wrap-up is a scenario-targeted run's"),
            "{envelopes:?}"
        );
    }

    /// A host config that cannot be read halts a branch that stops at step 2,
    /// before step 6 asks anything, with an error naming it (`CFG-ENV-008`).
    #[test]
    fn a_host_config_that_cannot_be_read_halts_a_clarify_stop_before_any_question() {
        let tmp = clarify_repo("in-progress", false);
        std::fs::write(tmp.path().join(".ductus/session.toml"), "not = [toml\n").unwrap();
        let steps = vec![
            primitive_at(2, "read-spec", "Invoke `read-spec` and branch."),
            ask_step(),
        ];
        let (outcome, envelopes) = walk_clarify_steps(steps, tmp.path(), &[], "");
        let WalkOutcome::Errored { code, message } = outcome else {
            panic!("expected the walk to halt, got {outcome:?}: {envelopes:?}");
        };
        assert_eq!(code, "config-unreadable");
        assert!(message.contains("session.toml"), "{message}");
        assert!(requests(&envelopes).is_empty(), "{envelopes:?}");
    }

    /// The rules above read `/clarify`'s own steps: the source must keep a
    /// first `resolve-session` step, one `read-spec` step, one `set-status`
    /// carrying the recovery phrase between it and the one question step,
    /// one more `set-status` after the gate, and one wrap-up step after that,
    /// numbered 1, 6 and 14 as its scenario-targeted sentence says. A
    /// reworded step that broke any of it would silently drop a branch.
    #[test]
    fn clarify_md_keeps_the_steps_the_branches_read() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/clarify.md");
        let source = std::fs::read_to_string(&path).unwrap();
        assert!(
            source.contains("a scenario-targeted session runs steps 1, 6, and 14"),
            "clarify.md no longer says which steps a scenario-targeted run walks"
        );
        let steps = crate::parser::parse(&source, "clarify").unwrap().steps;
        let at = |pred: &dyn Fn(&Step) -> bool| -> Vec<usize> {
            steps
                .iter()
                .enumerate()
                .filter(|(_, s)| pred(s))
                .map(|(i, _)| i)
                .collect()
        };
        let prose_of = |step: &Step| -> String {
            match step {
                Step::Primitive { prose, .. } | Step::Extension { prose, .. } => {
                    prose.to_lowercase()
                }
                Step::Prose { text, .. } => text.to_lowercase(),
            }
        };
        let named =
            |step: &Step, want: &str| matches!(step, Step::Primitive { name, .. } if name == want);
        let number = |i: usize| match &steps[i] {
            Step::Primitive { number, .. }
            | Step::Extension { number, .. }
            | Step::Prose { number, .. } => format_step_number(number),
        };
        let sessions = at(&|s| named(s, "resolve-session"));
        let reads = at(&|s| named(s, "read-spec"));
        let statuses = at(&|s| named(s, "set-status"));
        let reverts = at(&|s| prose_of(s).contains(stops::RECOVERY_REVERT));
        let questions = at(
            &|s| matches!(s, Step::Extension { identifier, .. } if identifier == ASK_CLARIFY_QUESTION),
        );
        let gates = at(&|s| match s {
            Step::Primitive { name, .. } => name == "gate-confirm",
            Step::Prose { text, .. } => text.to_lowercase().contains(GATE_TRIGGER),
            Step::Extension { .. } => false,
        });
        let wrap_ups = at(&|s| prose_of(s).contains(stops::SCENARIO_WRAP_UP));
        assert_eq!(sessions, vec![0], "resolve-session is the first step");
        assert_eq!(reads.len(), 1, "{reads:?}");
        assert_eq!(questions.len(), 1, "{questions:?}");
        assert_eq!(gates.len(), 1, "{gates:?}");
        assert_eq!(statuses.len(), 2, "{statuses:?}");
        assert_eq!(
            reverts,
            vec![statuses[0]],
            "the recovery phrase is on the first set-status"
        );
        assert!(reads[0] < statuses[0] && statuses[0] < questions[0]);
        assert!(questions[0] < gates[0] && gates[0] < statuses[1]);
        assert_eq!(wrap_ups.len(), 1, "{wrap_ups:?}");
        assert!(statuses[1] < wrap_ups[0]);
        // Step 11's lint is the one that requires a clean result, between the
        // question step and the gate; step 14's is the wrap-up (022 task 70).
        let lints = at(&|s| named(s, "lint-markdown"));
        let clean_lints = at(&|s| prose_of(s).contains(stops::REQUIRES_A_CLEAN_LINT));
        assert_eq!(lints.len(), 2, "{lints:?}");
        assert_eq!(clean_lints, vec![lints[0]], "{clean_lints:?}");
        assert!(questions[0] < lints[0] && lints[0] < gates[0]);
        assert_eq!(lints[1], wrap_ups[0]);
        assert_eq!(
            [
                number(sessions[0]),
                number(questions[0]),
                number(wrap_ups[0])
            ],
            ["1", "6", "14"]
        );
    }

    // --- 022 task 70: `/clarify`'s two lint steps ---------------------------

    /// A paragraph markdownlint's defaults report: it follows two blank lines
    /// (MD012).
    const LINT_VIOLATION: &str = "\n\n\nA paragraph after two blank lines.\n";

    fn append(path: &Path, text: &str) {
        let mut body = std::fs::read_to_string(path).unwrap();
        body.push_str(text);
        std::fs::write(path, body).unwrap();
    }

    /// A `draft` walk of the real `clarify.md` lints the spec file alone at
    /// step 11, never the session's `paths` nor the feature's other files,
    /// and, confirmed at step 12, writes `clarified` at step 13 (022 task 70).
    #[test]
    fn a_draft_walk_of_the_real_clarify_md_lints_the_spec_file_and_writes_clarified() {
        let tmp = clarify_repo("draft", false);
        append(
            &tmp.path().join("specs/007-gate/scenarios/retry.md"),
            LINT_VIOLATION,
        );
        let responses = [
            llm_response(1, "{\"answer\":\"sixty\"}"),
            gate_response(2, true),
        ]
        .concat();
        let (outcome, envelopes, context) = walk_clarify_steps_in(
            real_clarify_steps(),
            tmp.path(),
            &[("paths", "specs/007-gate/scenarios/retry.md")],
            &responses,
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert!(
            envelopes.last().unwrap()["result"].get("halted").is_none(),
            "{envelopes:?}"
        );
        let lint = envelopes
            .iter()
            .find(|e| e["message"] == "dispatching primitive `lint-markdown`")
            .unwrap();
        assert_eq!(lint["step"], "11", "{lint}");
        assert_eq!(context["clean"], true, "the step-11 lint: {context:?}");
        assert_eq!(status_of(tmp.path()), "clarified");
    }

    /// A lint violation in the spec file stops the walk at step 11, its
    /// validation gate, with the lint's own result: no gate is asked and no
    /// status written (022 task 70).
    #[test]
    fn a_lint_violation_at_step_eleven_stops_the_walk_before_its_gate() {
        let tmp = clarify_repo("draft", false);
        append(&tmp.path().join("specs/007-gate/spec.md"), LINT_VIOLATION);
        let responses = [
            llm_response(1, "{\"answer\":\"sixty\"}"),
            gate_response(2, true),
        ]
        .concat();
        let (outcome, envelopes) =
            walk_clarify_steps(real_clarify_steps(), tmp.path(), &[], &responses);
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        let last = envelopes.last().unwrap();
        assert_eq!(
            last["result"]["halted"],
            serde_json::json!({ "step": "11", "primitive": "lint-markdown" }),
            "{last}"
        );
        assert_eq!(last["result"]["clean"], false, "{last}");
        assert_eq!(
            last["result"]["violations"][0]["path"], "specs/007-gate/spec.md",
            "{last}"
        );
        assert!(
            !envelopes.iter().any(|e| e["type"] == "gate-confirm"),
            "{envelopes:?}"
        );
        assert!(
            !dispatches(&envelopes).contains(&"set-status"),
            "{envelopes:?}"
        );
        assert_eq!(status_of(tmp.path()), "draft");
    }

    /// A scenario-targeted walk of the real `clarify.md` lints its scenario's
    /// file at step 14, and a violation there is reported, not a stop: the
    /// walk completes (022 task 70).
    #[test]
    fn a_scenario_targeted_walk_of_the_real_clarify_md_lints_its_scenario_at_step_fourteen() {
        let tmp = clarify_repo("draft", true);
        append(
            &tmp.path().join("specs/007-gate/scenarios/retry.md"),
            LINT_VIOLATION,
        );
        let (outcome, envelopes, context) = walk_clarify_steps_in(
            real_clarify_steps(),
            tmp.path(),
            &[
                ("scenario", "retry"),
                ("scenario-path", "specs/007-gate/scenarios/retry.md"),
            ],
            &llm_response(1, "{\"answer\":\"sixty\"}"),
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert!(
            envelopes.last().unwrap()["result"].get("halted").is_none(),
            "{envelopes:?}"
        );
        assert_eq!(context["clean"], false, "{context:?}");
        let violations = context["violations"].as_array().unwrap();
        assert!(
            !violations.is_empty()
                && violations
                    .iter()
                    .all(|v| v["path"] == "specs/007-gate/scenarios/retry.md"),
            "{violations:?}"
        );
    }

    // --- 022 task 71: `plan`, `specify` and `log` bind what no session seeds -

    /// A repo holding feature `008-bind` at `status`, its spec clean and its
    /// plan carrying a lint violation, linted with the pinned markdownlint.
    fn bind_repo(status: &str) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/008-bind");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            format!("---\nstatus: {status}\ndependencies: []\n---\n\n# 008 — Bind\n"),
        )
        .unwrap();
        std::fs::write(
            dir.join("plan.md"),
            format!("# 008 — Plan\n{LINT_VIOLATION}"),
        )
        .unwrap();
        link_markdownlint(tmp.path());
        tmp
    }

    /// Walk `command`'s `steps` over `repo` with `context`, reading
    /// `responses`; the walker's context as the walk left it too.
    fn walk_command(
        command: &str,
        steps: Vec<Step>,
        repo: &Path,
        context: Map<String, Value>,
        responses: &str,
    ) -> (WalkOutcome, Vec<Value>, Map<String, Value>) {
        let procedure = Procedure {
            command: command.into(),
            steps,
        };
        let mut reader = Cursor::new(responses.to_string());
        let mut writer: Vec<u8> = Vec::new();
        let mut walker = Walker::new(
            &procedure,
            repo.to_path_buf(),
            context,
            &mut reader,
            &mut writer,
        )
        .unwrap();
        let outcome = walker.run().unwrap();
        let context = std::mem::take(&mut walker.context);
        drop(walker);
        let envelopes = std::str::from_utf8(&writer)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        (outcome, envelopes, context)
    }

    /// The session `write-session` writes: the target alone, beside `seeds`.
    fn target_context(seeds: &[(&str, &str)]) -> Map<String, Value> {
        let mut context = ctx_with_feature("008-bind");
        context.insert("path".into(), Value::String("specs/008-bind".into()));
        for (key, value) in seeds {
            context.insert((*key).into(), Value::String((*value).into()));
        }
        context
    }

    fn bind_status(repo: &Path) -> String {
        crate::primitives::prune_tasks::read_status(
            &repo.join("specs/008-bind"),
            "specs",
            "008-bind",
        )
        .unwrap()
    }

    /// Under a session naming its target alone, a `/plan` walk lints the
    /// feature directory's markdown at steps 2 and 11, its violations
    /// advisory, and, confirmed, writes `clarified` → `planned` at step 10,
    /// never the session's `from` and `to` (022 task 71).
    #[test]
    fn a_plan_walk_lints_the_feature_directory_and_writes_its_own_transition() {
        let tmp = bind_repo("clarified");
        let lint = "Invoke `lint-markdown` against the feature directory's markdown files.";
        let steps = vec![
            primitive_at(2, "lint-markdown", lint),
            prose_at(9, GATE_PROSE),
            primitive_at(10, "set-status", "Invoke `set-status` to flip it."),
            primitive_at(11, "lint-markdown", "Invoke `lint-markdown` a second time."),
        ];
        let (outcome, envelopes, context) = walk_command(
            "plan",
            steps,
            tmp.path(),
            target_context(&[("from", "draft"), ("to", "done")]),
            &gate_response(1, true),
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert_eq!(
            dispatches(&envelopes),
            ["lint-markdown", "set-status", "lint-markdown"],
            "{envelopes:?}"
        );
        let violations = context["violations"].as_array().unwrap();
        assert!(
            !violations.is_empty()
                && violations
                    .iter()
                    .all(|v| v["path"] == "specs/008-bind/plan.md"),
            "{violations:?}"
        );
        assert_eq!(bind_status(tmp.path()), "planned");
    }

    /// A `/specify` walk's lint step lints the spec file alone, not the
    /// feature's other files (022 task 71).
    #[test]
    fn a_specify_walk_lints_the_spec_file_alone() {
        let tmp = bind_repo("draft");
        let steps = vec![primitive_at(
            10,
            "lint-markdown",
            "Invoke `lint-markdown` against the new spec file.",
        )];
        let (outcome, envelopes, context) =
            walk_command("specify", steps, tmp.path(), target_context(&[]), "");
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert_eq!(dispatches(&envelopes), ["lint-markdown"], "{envelopes:?}");
        assert_eq!(context["clean"], true, "{context:?}");
    }

    /// A `/specify` walk's step 10 lints the spec its step 7 created, which
    /// `create-feature` retargeted the walk to, never the session's earlier
    /// feature: the created spec carries the template's violation, and the
    /// earlier spec is clean (022 task 71).
    #[test]
    fn a_specify_walk_lints_the_spec_its_create_feature_step_created() {
        let tmp = bind_repo("draft");
        std::fs::create_dir_all(tmp.path().join("specs/templates")).unwrap();
        std::fs::write(
            tmp.path().join("specs/templates/spec.md"),
            format!("---\nstatus: draft\ndependencies: []\n---\n\n# {{NNN}} — {{Feature Name}}\n{LINT_VIOLATION}"),
        )
        .unwrap();
        let steps = vec![
            primitive_at(
                7,
                "create-feature",
                "Invoke `create-feature` with the title.",
            ),
            primitive_at(
                10,
                "lint-markdown",
                "Invoke `lint-markdown` against the new spec file.",
            ),
        ];
        let (outcome, envelopes, context) = walk_command(
            "specify",
            steps,
            tmp.path(),
            target_context(&[("title", "Webhook Delivery")]),
            "",
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert_eq!(context["feature"], "009-webhook-delivery", "{context:?}");
        let violations = context["violations"].as_array().unwrap();
        assert!(
            !violations.is_empty()
                && violations
                    .iter()
                    .all(|v| v["path"] == "specs/009-webhook-delivery/spec.md"),
            "{violations:?}"
        );
    }

    /// A `/log` walk lints the inbox its `append-inbox` step reports writing,
    /// under the configured spec root, though the session's `path` keeps the
    /// result's out of the merged context (022 task 71).
    #[test]
    fn a_log_walk_lints_the_inbox_its_append_wrote() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        std::fs::write(
            tmp.path().join(".ductus/config.toml"),
            "[paths]\nspecs-root = \"work\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(tmp.path().join("work/008-bind")).unwrap();
        std::fs::write(
            tmp.path().join("work/inbox.md"),
            format!("# Inbox\n{LINT_VIOLATION}"),
        )
        .unwrap();
        link_markdownlint(tmp.path());
        let steps = vec![
            primitive_at(
                2,
                "append-inbox",
                "Invoke `append-inbox` with the item text.",
            ),
            primitive_at(
                3,
                "lint-markdown",
                "Invoke `lint-markdown` against the inbox file step 2 actually wrote.",
            ),
        ];
        let (outcome, envelopes, context) = walk_command(
            "log",
            steps,
            tmp.path(),
            target_context(&[("text", "A logged item.")]),
            "",
        );
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert_eq!(context["path"], "specs/008-bind", "{context:?}");
        let violations = context["violations"].as_array().unwrap();
        assert!(
            !violations.is_empty() && violations.iter().all(|v| v["path"] == "work/inbox.md"),
            "{violations:?}"
        );
    }

    // --- 022 task 72: a step dispatches only the primitive it invokes -------

    /// A walk of the real `log.md` appends its item once: its step 4, the
    /// report, names the result of step 2's `append-inbox` without
    /// dispatching it a second time (022 task 72).
    #[test]
    fn a_walk_of_the_real_log_md_appends_its_item_once() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("specs")).unwrap();
        std::fs::write(tmp.path().join("specs/inbox.md"), "# Inbox\n").unwrap();
        link_markdownlint(tmp.path());
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/log.md");
        let source = std::fs::read_to_string(&path).unwrap();
        let steps = crate::parser::parse(&source, "log").unwrap().steps;
        let mut context = Map::new();
        context.insert("text".into(), Value::String("A logged item.".into()));
        let (outcome, envelopes, _) = walk_command("log", steps, tmp.path(), context, "");
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert_eq!(
            dispatches(&envelopes),
            ["append-inbox", "lint-markdown"],
            "{envelopes:?}"
        );
        let inbox = std::fs::read_to_string(tmp.path().join("specs/inbox.md")).unwrap();
        assert_eq!(inbox.matches("A logged item.").count(), 1, "{inbox}");
    }

    // --- 022 task 73: exec fold's writeSpecBody carries the upstream spec ---

    /// The upstream spec the fold walks write at `specs/050-alpha/spec.md`.
    const FOLD_UPSTREAM: &str = "---\nstatus: done\ndependencies: []\n---\n\n# alpha\n\n\
        ## Motivation\n\nwhy\n\n## Behavior\n\nupstream behavior\n";

    /// A branch-scoped spec folding into `FOLD_UPSTREAM`, and the session that
    /// targets it, beside the real `fold.md`'s steps.
    fn stage_real_fold(repo: &Path) -> (Vec<Step>, Map<String, Value>) {
        for (rel, text) in [
            (
                "specs/1234.1-staged/spec.md",
                "---\nstatus: done\ndependencies: []\nfolds-into: 050-alpha\n---\n\n\
                 # staged\n\n## Behavior\n\nstaged behavior\n",
            ),
            ("specs/050-alpha/spec.md", FOLD_UPSTREAM),
        ] {
            let file = repo.join(rel);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/fold.md");
        let source = std::fs::read_to_string(&path).unwrap();
        let steps = crate::parser::parse(&source, "fold").unwrap().steps;
        let mut context = Map::new();
        context.insert("feature".into(), Value::String("1234.1-staged".into()));
        context.insert("path".into(), Value::String("specs/1234.1-staged".into()));
        (steps, context)
    }

    /// Walk the real `fold.md` over a staged fold whose step 4 answers
    /// `route`, its gate confirmed and any body edit answered: the outcome,
    /// the envelopes, and each extension point the walk asked, in order.
    fn walk_real_fold(repo: &Path, route: &str) -> (WalkOutcome, Vec<Value>, Vec<String>) {
        let (steps, context) = stage_real_fold(repo);
        let responses = [
            llm_response(1, route),
            gate_response(2, true),
            llm_response(3, r#"{"content":"folded behavior","section":"Behavior"}"#),
        ]
        .concat();
        let (outcome, envelopes, _) = walk_command("fold", steps, repo, context, &responses);
        let asked = requests(&envelopes)
            .iter()
            .map(|r| r["extension-point"].as_str().unwrap().to_string())
            .collect();
        (outcome, envelopes, asked)
    }

    /// A walk of the real `fold.md` sends step 6's `writeSpecBody` the
    /// upstream spec its `folds-into` names and the section step 4's
    /// `routeFold` answer chose, whose current body is the upstream spec's
    /// (022 task 73).
    #[test]
    fn a_walk_of_the_real_fold_md_sends_its_body_edit_the_upstream_spec_and_section() {
        let tmp = tempfile::tempdir().unwrap();
        let (outcome, envelopes, asked) =
            walk_real_fold(tmp.path(), r#"{"route":"body-edit","section":"Behavior"}"#);
        assert_eq!(outcome, WalkOutcome::Complete, "{envelopes:?}");
        assert_eq!(asked, ["routeFold", "writeSpecBody"], "{envelopes:?}");
        let body_edit = &requests(&envelopes)[1]["request"];
        assert_eq!(body_edit["section"], "Behavior", "{body_edit}");
        assert_eq!(body_edit["fold-target"], "050-alpha");
        assert_eq!(body_edit["target-content"], FOLD_UPSTREAM);
        assert_eq!(body_edit["existing-content"], "upstream behavior");
    }

    /// A walk of the real `fold.md` asks no body edit on the scenario route,
    /// and on either route walks to its end dispatching only steps 1 and 3,
    /// since steps 7 to 13 are the host's, so it writes nothing and leaves
    /// the branch-scoped directory in place (022 task 75).
    #[test]
    fn a_walk_of_the_real_fold_md_asks_only_its_route_and_writes_nothing() {
        for (route, expected) in [
            (
                r#"{"route":"scenario","scenario":"eviction"}"#,
                vec!["routeFold"],
            ),
            (
                r#"{"route":"body-edit","section":"Behavior"}"#,
                vec!["routeFold", "writeSpecBody"],
            ),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let (outcome, envelopes, asked) = walk_real_fold(tmp.path(), route);
            assert_eq!(outcome, WalkOutcome::Complete, "{route}: {envelopes:?}");
            assert_eq!(asked, expected, "{route}: {envelopes:?}");
            assert_eq!(
                dispatches(&envelopes),
                ["check-unfolded-specs", "read-spec"],
                "{route}: {envelopes:?}"
            );
            assert!(tmp.path().join("specs/1234.1-staged/spec.md").exists());
            assert_eq!(
                std::fs::read_to_string(tmp.path().join("specs/050-alpha/spec.md")).unwrap(),
                FOLD_UPSTREAM
            );
        }
    }
}

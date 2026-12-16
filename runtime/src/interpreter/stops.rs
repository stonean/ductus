//! The walk's domain stops, `/{project}:implement`'s status transitions
//! (022 tasks 66 and 67), `/{project}:clarify`'s branches (022 tasks 69 and
//! 70), and what `/{project}:plan`, `specify` and `log` bind that no session
//! seeds (022 task 71).
//!
//! A domain outcome never ends a walk by default: its result is merged and
//! the walk goes on (022's partial-failure semantics). The stops below end
//! it, each with a clean `complete` whose result carries `halted`, as a
//! denied gate is a clean `complete`. Three are results:
//!
//! - a `check-review-gate` result with `passed: false`, wherever it is
//!   dispatched, since its description makes a blocked gate a domain outcome
//!   the host halts on. The result carries the gate's own `passed`,
//!   `blocked-by`, `message` and `guidance`, unreworded.
//! - a `read-tasks` result holding an unchecked box, at a step whose prose
//!   carries [`HALT_ON_UNCHECKED`] (`/{project}:implement`'s step 9, the
//!   completion gate's tally). The result names each task holding one. Its
//!   step 1 reads the same primitive and carries no such phrase, so an
//!   unchecked box there is the work the walk is about to do.
//! - a `lint-markdown` result that is not `clean`, at a step whose prose
//!   carries [`REQUIRES_A_CLEAN_LINT`] (`/{project}:clarify`'s step 11, its
//!   validation gate, which proposes no transition on a failed check; 022
//!   task 70). The result carries the lint's `clean`, `exit-code`,
//!   `violations-count` and `violations`. Every other lint step's violations
//!   are advisory.
//!
//! Another is a status: under `/{project}:implement`, a spec that is
//! `draft`, `clarified` or `done` ends the walk at the step whose prose
//! carries [`STOP_BEFORE_TASKS`] (step 4), with that step's message for the
//! status ([`step_four_message`]). The status is read before step 1, so the
//! walk dispatches nothing, and a spec with no `tasks.md`, as a `clarified`
//! one has, stops there rather than failing step 1's `read-tasks` (the
//! agent's recommendation, adopted by the operator, 2026-11-30).
//!
//! Under `/{project}:implement` a `set-status` step binds its own transition,
//! never the session's one `from` and `to`, which serve one transition and
//! the command has two: before a confirmed gate, step 4's `planned` →
//! `in-progress`, skipped on a spec already `in-progress`; after one,
//! step 13's `in-progress` → `done`.
//!
//! A `/{project}:clarify` walk follows the branch its step 2 takes, read from
//! that step's `read-spec` result (022 task 69; [`clarify_branch`]), and
//! dispatches only the steps the branch and its target walk
//! ([`clarify_step`]). A scenario-targeted walk runs the session, question and
//! wrap-up steps alone, as `clarify.md` says steps 1, 6 and 14 are, and a
//! feature-targeted one every step but the wrap-up. On the feature's branches:
//! `draft` walks steps 4–13; a spec `clarified`, `planned` or `in-progress`
//! with a body question takes the recovery branch, whose step 3 asks before it
//! reverts the spec to `draft` and then walks on as `draft` does; and the
//! branches that stop, such a spec with no body question or a `done` one, ask
//! the scenarios' questions at step 6 and end the walk there, a clean
//! `complete` naming step 2's `read-spec` in `halted` beside `status` and the
//! Gate table's `message` ([`clarify_stop_message`]; the agent's
//! recommendation, adopted by the operator, 2026-12-01). Each `set-status`
//! step binds its own transition: step 3 the recovery branch's `{status}` →
//! `draft`, step 13 `draft` → `clarified`. Each `lint-markdown` step binds
//! the file it lints ([`LintSubject`]; 022 task 70), never the session's
//! `paths`: step 11 the spec file, step 14 the targeted scenario's file.
//!
//! `write-session` writes the target alone, so `/{project}:plan`'s,
//! `specify`'s and `log`'s `lint-markdown` steps bind the subject their
//! prose names ([`lint_subject`]) and `plan`'s `set-status` its one
//! transition ([`command_transition`]), never a seeded `paths`, `from` or
//! `to` (022 task 71).
//!
//! A `/{project}:fold` walk skips its `writeSpecBody` step, the body-edit
//! route's alone, when step 4's `routeFold` answer took another route
//! ([`fold_skip`]; 022 task 75).

use std::path::Path;

use serde_json::{Map, Value};

use crate::schema::procedure::Step;

/// The phrase marking `/{project}:implement`'s step 9, a `read-tasks` step
/// that stops the walk on an unchecked box. Matched case-insensitively in the
/// step's prose, as the gate phrase is (022 task 66).
pub(super) const HALT_ON_UNCHECKED: &str = "halt with the incomplete-tasks report";

/// The phrase marking `/{project}:implement`'s step 4, whose stop ends the
/// walk on a spec that is `draft`, `clarified` or `done`. Matched
/// case-insensitively in the step's prose (022 task 67).
pub(super) const STOP_BEFORE_TASKS: &str = "before any task is walked, changing nothing";

/// The phrase marking `/{project}:clarify`'s step 11, a `lint-markdown` step
/// that stops the walk on a lint that is not clean. Matched
/// case-insensitively in the step's prose (022 task 70).
pub(super) const REQUIRES_A_CLEAN_LINT: &str = "requiring a clean result";

/// Step 4's message for a `draft` spec, as its prose gives it.
const DRAFT_STOP: &str = "Spec has unresolved open questions. Run `/{project}:clarify` first.";

/// Step 4's message for a `clarified` spec, as its prose gives it.
const CLARIFIED_STOP: &str = "No plan exists. Run `/{project}:plan` first.";

/// §spec-lifecycle's qualifier for a command that stops on a `done` spec,
/// `{slug}` the feature. Its "Not built yet" sentence comes first only when
/// new work is asked for, naming the request, and a walk has no request text
/// to name, so it says the qualifier alone.
const DONE_QUALIFIER: &str =
    "`{slug}` is `done` for what it specifies; this request is not part of it.";

/// The sentence step 4's prose gives after the qualifier on a `done` spec.
const DONE_STOP: &str = "Run `/{project}:amend` to capture new work as a scenario.";

/// Step 4's message for a spec of `feature` at `status`, its commands named
/// `/{project}:<name>` for the walker to give the project's namespace; `None`
/// for a status step 4 does not stop on.
pub(super) fn step_four_message(status: &str, feature: &str) -> Option<String> {
    match status {
        "draft" => Some(DRAFT_STOP.into()),
        "clarified" => Some(CLARIFIED_STOP.into()),
        "done" => Some(format!(
            "{} {DONE_STOP}",
            DONE_QUALIFIER.replace("{slug}", feature)
        )),
        _ => None,
    }
}

/// The fields a stop's `complete` result carries beside `halted`, when the
/// result of primitive `name`, dispatched at a step reading `prose`, stops the
/// walk; `None` when it does not.
pub(super) fn domain_stop(name: &str, prose: &str, result: &Value) -> Option<Map<String, Value>> {
    match name {
        "check-review-gate" if result.get("passed") == Some(&Value::Bool(false)) => {
            let mut fields = Map::new();
            for key in ["passed", "blocked-by", "message", "guidance"] {
                if let Some(value) = result.get(key).filter(|value| !value.is_null()) {
                    fields.insert(key.into(), value.clone());
                }
            }
            Some(fields)
        }
        "read-tasks" if prose.to_lowercase().contains(HALT_ON_UNCHECKED) => {
            let unchecked = unchecked_tasks(result);
            (!unchecked.is_empty()).then(|| {
                let mut fields = Map::new();
                fields.insert("unchecked-tasks".into(), Value::Array(unchecked));
                fields
            })
        }
        "lint-markdown"
            if prose.to_lowercase().contains(REQUIRES_A_CLEAN_LINT)
                && result.get("clean") != Some(&Value::Bool(true)) =>
        {
            let mut fields = Map::new();
            for key in ["clean", "exit-code", "violations-count", "violations"] {
                if let Some(value) = result.get(key) {
                    fields.insert(key.into(), value.clone());
                }
            }
            Some(fields)
        }
        _ => None,
    }
}

/// Each task of a `read-tasks` result that holds an unchecked box: a subtask,
/// or a checkbox-form done-when clause, which no subtask index addresses and
/// so is named apart, never rounded up to complete.
fn unchecked_tasks(result: &Value) -> Vec<Value> {
    let tasks = result.get("tasks").and_then(Value::as_array);
    tasks
        .into_iter()
        .flatten()
        .filter_map(|task| {
            let open = task
                .get("subtasks")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|subtask| subtask.get("checked") != Some(&Value::Bool(true)))
                .count();
            let done_when_open = task.get("done-when-checked") == Some(&Value::Bool(false));
            (open > 0 || done_when_open).then(|| {
                serde_json::json!({
                    "number": task.get("number").cloned().unwrap_or(Value::Null),
                    "heading": task.get("heading").cloned().unwrap_or(Value::Null),
                    "unchecked-subtasks": open,
                    "done-when-unchecked": done_when_open,
                })
            })
        })
        .collect()
}

/// What a `/{project}:implement` `set-status` step does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StatusStep {
    /// Dispatch nothing: the spec is already where the step would move it.
    Skip,
    /// Dispatch `set-status` with this transition in place of the session's.
    Bind {
        /// The status the guard expects on disk.
        from: &'static str,
        /// The status to write.
        to: &'static str,
    },
}

/// The transition a `/{project}:implement` `set-status` step binds, from
/// whether a gate has been confirmed and the spec's status on disk (`None`
/// when it cannot be read, which binds step 4's transition and leaves the
/// refusal to `set-status`'s own guard).
pub(super) fn implement_status_step(gate_confirmed: bool, status: Option<&str>) -> StatusStep {
    if gate_confirmed {
        return StatusStep::Bind {
            from: "in-progress",
            to: "done",
        };
    }
    if status == Some("in-progress") {
        return StatusStep::Skip;
    }
    StatusStep::Bind {
        from: "planned",
        to: "in-progress",
    }
}

/// The phrase marking `/{project}:clarify`'s step 3, the recovery branch's
/// revert, which dispatches only on that branch and only once it is
/// confirmed. Matched case-insensitively in the step's prose (022 task 69).
pub(super) const RECOVERY_REVERT: &str = "only when step 2 took the recovery branch";

/// The phrase marking `/{project}:clarify`'s step 14, the scenario wrap-up,
/// which a scenario-targeted walk runs and a feature-targeted one does not.
/// Matched case-insensitively in the step's prose (022 task 69).
pub(super) const SCENARIO_WRAP_UP: &str = "scenario-targeted runs only";

/// The sentence the Gate table's "already `{status}`" stop opens with.
const ALREADY_STOP: &str = "Spec is already `{status}`.";

/// The "already `{status}`" stop's next step for a `clarified` spec.
const CLARIFIED_NEXT: &str = "Run `/{project}:plan` to create the technical plan.";

/// The "already `{status}`" stop's next step for a `planned` or `in-progress`
/// spec.
const IMPLEMENT_NEXT: &str = "Run `/{project}:implement` to continue implementation.";

/// The sentence the Gate table gives after §spec-lifecycle's qualifier on a
/// `done` spec.
const CLARIFY_DONE_STOP: &str = "Run `/{project}:amend` to capture this as a scenario instead.";

/// The branch a `/{project}:clarify` walk's step 2 takes, from the pair the
/// Gate table branches on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ClarifyBranch {
    /// `draft`, or a status the Gate table has no row for: steps 4–13, with
    /// no revert at step 3, so `set-status`'s own guard refuses step 13's
    /// write on a status that is not `draft`.
    Advance,
    /// A `clarified`, `planned` or `in-progress` spec with a body question:
    /// step 3 asks to revert it from `from` to `draft`, then the walk goes on
    /// as `draft` does.
    Recovery {
        /// The status the revert's guard expects on disk.
        from: &'static str,
        /// The body's open-question count, which the confirmation reports.
        questions: u64,
    },
    /// A `clarified`, `planned` or `in-progress` spec with no body question,
    /// or a `done` one: step 6 asks the scenarios' questions alone, and the
    /// walk ends there with this `message`, its commands named
    /// `/{project}:<name>`.
    Stop {
        /// The spec's status.
        status: &'static str,
        /// The Gate table's message for the status.
        message: String,
    },
}

/// The branch step 2 takes on a spec of `feature` at `status` holding
/// `questions` body questions, per `/{project}:clarify`'s Gate table.
pub(super) fn clarify_branch(status: &str, questions: u64, feature: &str) -> ClarifyBranch {
    let from = match status {
        "clarified" => "clarified",
        "planned" => "planned",
        "in-progress" => "in-progress",
        "done" => {
            return ClarifyBranch::Stop {
                status: "done",
                message: clarify_stop_message("done", feature),
            };
        }
        _ => return ClarifyBranch::Advance,
    };
    if questions > 0 {
        ClarifyBranch::Recovery { from, questions }
    } else {
        ClarifyBranch::Stop {
            status: from,
            message: clarify_stop_message(from, feature),
        }
    }
}

/// The branch a `read-spec` result names: its frontmatter `status` and its
/// `open-questions-count`, which stays inline when its lists move to a file.
/// `None` when either is missing, which takes no branch.
pub(super) fn clarify_branch_of(result: &Value, feature: &str) -> Option<ClarifyBranch> {
    let status = result.get("frontmatter")?.get("status")?.as_str()?;
    let questions = result.get("open-questions-count")?.as_u64()?;
    Some(clarify_branch(status, questions, feature))
}

/// The Gate table's message for a branch that stops on a spec of `feature`
/// at `status`. The "already `{status}`" message opens with the sentence the
/// table writes once, with its `{status}` placeholder, for all three statuses,
/// as step 2 calls it that branch's message, and then names the next step for
/// the status.
pub(super) fn clarify_stop_message(status: &str, feature: &str) -> String {
    match status {
        "done" => format!(
            "{} {CLARIFY_DONE_STOP}",
            DONE_QUALIFIER.replace("{slug}", feature)
        ),
        "clarified" => format!(
            "{} {CLARIFIED_NEXT}",
            ALREADY_STOP.replace("{status}", status)
        ),
        _ => format!(
            "{} {IMPLEMENT_NEXT}",
            ALREADY_STOP.replace("{status}", status)
        ),
    }
}

/// What a `/{project}:clarify` walk does at one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ClarifyStep {
    /// Walk it as any step is walked.
    Walk,
    /// Dispatch nothing, for this reason.
    Skip(&'static str),
    /// Step 3 on the recovery branch: ask, then revert from `from` to `draft`.
    Revert {
        /// The status the revert's guard expects on disk.
        from: &'static str,
        /// The body's open-question count.
        questions: u64,
    },
    /// Step 13: bind `draft` → `clarified`.
    Advance,
    /// A `lint-markdown` step: bind the file it lints as its `paths`.
    Lint(LintSubject),
}

/// What a `lint-markdown` step lints, as its prose says: the subject a
/// session never seeds, since `write-session` writes the target alone (022
/// tasks 70 and 71).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LintSubject {
    /// The targeted feature's spec file: `/{project}:clarify`'s step 11 and
    /// `/{project}:specify`'s step 10, the new spec the walk was retargeted to.
    Spec,
    /// `/{project}:clarify`'s step 14, the wrap-up: the targeted scenario's
    /// file.
    Scenario,
    /// The targeted feature directory's markdown files:
    /// `/{project}:plan`'s steps 2 and 11.
    FeatureMarkdown,
    /// The inbox file the walk's `append-inbox` step reported writing:
    /// `/{project}:log`'s step 3.
    Inbox,
}

/// The subject each `lint-markdown` step of `command` lints, for a command
/// whose lint steps all name one, outside `/{project}:clarify`, whose steps
/// name theirs one by one ([`clarify_step`]); `None` for any other command,
/// whose lint steps dispatch as the context binds them (022 task 71).
pub(super) fn lint_subject(command: &str) -> Option<LintSubject> {
    match command {
        "plan" => Some(LintSubject::FeatureMarkdown),
        "specify" => Some(LintSubject::Spec),
        "log" => Some(LintSubject::Inbox),
        _ => None,
    }
}

/// The transition a `set-status` step of `command` binds, for a command
/// with one, outside `/{project}:implement` and `/{project}:clarify`, which
/// have two: `/{project}:plan`'s step 10, `clarified` → `planned`, never the
/// session's `from` and `to` (022 task 71).
pub(super) fn command_transition(command: &str) -> Option<StatusStep> {
    (command == "plan").then_some(StatusStep::Bind {
        from: "clarified",
        to: "planned",
    })
}

/// Why a scenario-targeted walk skips a step.
const SCENARIO_TARGETED_SKIP: &str =
    "a scenario-targeted run walks only its session, question and wrap-up steps";

/// Why a feature-targeted walk skips the wrap-up step.
const FEATURE_TARGETED_SKIP: &str = "the scenario wrap-up is a scenario-targeted run's";

/// Why step 3 is skipped off the recovery branch.
const NO_RECOVERY_SKIP: &str = "step 2 took no recovery branch";

/// Why a branch that stops skips a step.
const STOP_BRANCH_SKIP: &str = "the spec's branch walks only the scenarios' questions";

/// What a `/{project}:clarify` walk does at `step`, given whether it is
/// scenario-targeted and the branch step 2 took (`None` before that step, or
/// when its result named none).
pub(super) fn clarify_step(
    scenario_targeted: bool,
    branch: Option<&ClarifyBranch>,
    step: &Step,
) -> ClarifyStep {
    let (name, prose) = match step {
        Step::Primitive { name, prose, .. } => (name.as_str(), prose.as_str()),
        Step::Extension {
            identifier, prose, ..
        } => (identifier.as_str(), prose.as_str()),
        Step::Prose { text, .. } => ("", text.as_str()),
    };
    let prose = prose.to_lowercase();
    let questions = name == super::ASK_CLARIFY_QUESTION;
    let wrap_up = prose.contains(SCENARIO_WRAP_UP);
    let lint = name == "lint-markdown";
    if scenario_targeted {
        return if lint && wrap_up {
            ClarifyStep::Lint(LintSubject::Scenario)
        } else if name == "resolve-session" || questions || wrap_up {
            ClarifyStep::Walk
        } else {
            ClarifyStep::Skip(SCENARIO_TARGETED_SKIP)
        };
    }
    if wrap_up {
        return ClarifyStep::Skip(FEATURE_TARGETED_SKIP);
    }
    if let Some(ClarifyBranch::Stop { .. }) = branch {
        return if questions {
            ClarifyStep::Walk
        } else {
            ClarifyStep::Skip(STOP_BRANCH_SKIP)
        };
    }
    if lint {
        return ClarifyStep::Lint(LintSubject::Spec);
    }
    if name != "set-status" {
        return ClarifyStep::Walk;
    }
    if !prose.contains(RECOVERY_REVERT) {
        return ClarifyStep::Advance;
    }
    match branch {
        Some(ClarifyBranch::Recovery { from, questions }) => ClarifyStep::Revert {
            from,
            questions: *questions,
        },
        _ => ClarifyStep::Skip(NO_RECOVERY_SKIP),
    }
}

/// Why `/{project}:fold`'s body edit is skipped off its route.
const NOT_A_BODY_EDIT: &str = "step 4's routeFold answer took no body-edit route";

/// Why a `/{project}:fold` walk skips `step`, or `None` to walk it: its
/// `writeSpecBody` step, step 6, is the body-edit route's alone, as its prose
/// says, so it is skipped when step 4's `routeFold` answer took the scenario
/// route or gave none (022 task 75). Every other step walks, those the exec
/// walker cannot bind being prose that dispatches nothing.
pub(super) fn fold_skip(
    command: &str,
    step: &Step,
    context: &Map<String, Value>,
) -> Option<&'static str> {
    let Step::Extension { identifier, .. } = step else {
        return None;
    };
    (command == "fold"
        && identifier == "writeSpecBody"
        && !super::payload::routed_to_a_body_edit(context))
    .then_some(NOT_A_BODY_EDIT)
}

/// The targeted feature's spec file, `{specs-root}/{feature}/spec.md` from the
/// project root, which `/{project}:clarify`'s step 11 lints. `None` when the
/// config or the feature argument cannot be resolved, which leaves the step
/// to dispatch unbound (022 task 70).
pub(super) fn targeted_spec_file(repo: &Path, context: &Map<String, Value>) -> Option<String> {
    let (root, feature) = targeted_feature(repo, context)?;
    Some(format!("{root}/{feature}/spec.md"))
}

/// The feature the context targets and the spec root it lies under, the
/// feature argument checked as `set-status` checks it: `None` when the
/// context names none, the config cannot be read or the argument is
/// refused. The one reading [`targeted_spec_file`],
/// [`targeted_feature_markdown`] and [`spec_status`] share.
fn targeted_feature<'a>(repo: &Path, context: &'a Map<String, Value>) -> Option<(String, &'a str)> {
    let feature = context.get("feature")?.as_str()?;
    let root = crate::schema::paths::Paths::load(repo).ok()?.specs_root;
    crate::primitives::validate_feature_argument(repo, &root, feature).ok()?;
    Some((root, feature))
}

/// The glob of the targeted feature directory's markdown files, which
/// `/{project}:plan`'s steps 2 and 11 lint: the one `check-review-gate` and
/// an `/{project}:analyze` walk's seed lint. `None` when the config or the
/// feature argument cannot be resolved (022 task 71).
pub(super) fn targeted_feature_markdown(
    repo: &Path,
    context: &Map<String, Value>,
) -> Option<String> {
    let (root, feature) = targeted_feature(repo, context)?;
    Some(crate::primitives::lint_markdown::feature_markdown_glob(
        &format!("{root}/{feature}"),
    ))
}

/// The targeted feature's `status`, read as `set-status` would find it:
/// the feature argument validated, then the spec's frontmatter. `None` when
/// any of it cannot be read.
pub(super) fn spec_status(repo: &Path, context: &Map<String, Value>) -> Option<String> {
    let (root, feature) = targeted_feature(repo, context)?;
    crate::primitives::prune_tasks::read_status(&repo.join(&root).join(feature), &root, feature)
        .ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use serde_json::json;

    /// A blocked gate stops the walk with its own fields, and a passing one
    /// does not, whatever step it is at.
    #[test]
    fn a_blocked_gate_stops_and_a_passing_one_does_not() {
        let blocked = json!({
            "passed": false,
            "blocked-by": "unchecked-task",
            "message": "blocked: 1 unchecked task",
            "guidance": "finish it",
            "violations": [],
        });
        let fields = domain_stop("check-review-gate", "", &blocked).unwrap();
        assert_eq!(fields["passed"], false);
        assert_eq!(fields["blocked-by"], "unchecked-task");
        assert_eq!(fields["message"], "blocked: 1 unchecked task");
        assert_eq!(fields["guidance"], "finish it");
        assert!(!fields.contains_key("violations"), "{fields:?}");
        let passed = json!({ "passed": true, "guidance": "a notice" });
        assert_eq!(domain_stop("check-review-gate", "", &passed), None);
    }

    /// Step 11's phrase stops on a lint that is not clean, carrying the lint's
    /// own fields, and does not on a clean one; a lint step without the phrase
    /// never stops, and a result that does not say it is clean stops, since it
    /// cannot be read as a pass (022 task 70).
    #[test]
    fn a_lint_that_is_not_clean_stops_only_the_step_requiring_a_clean_result() {
        let prose = "Run the validation gate: invoke `lint-markdown` against the modified spec \
                     file, requiring a clean result.";
        let dirty = json!({
            "violations": [{ "path": "specs/x/spec.md", "line": 3, "rule": "MD012", "message": "m" }],
            "violations-count": 1, "clean": false, "exit-code": 1, "form": "inline",
        });
        let fields = domain_stop("lint-markdown", prose, &dirty).unwrap();
        assert_eq!(fields["clean"], false);
        assert_eq!(fields["exit-code"], 1);
        assert_eq!(fields["violations-count"], 1);
        assert_eq!(fields["violations"][0]["rule"], "MD012");
        assert!(!fields.contains_key("form"), "{fields:?}");
        let clean =
            json!({ "violations": [], "violations-count": 0, "clean": true, "exit-code": 0 });
        assert_eq!(domain_stop("lint-markdown", prose, &clean), None);
        assert_eq!(
            domain_stop(
                "lint-markdown",
                "Invoke `lint-markdown` a second time.",
                &dirty
            ),
            None
        );
        let unsaid = json!({ "violations-count": 0, "exit-code": 0 });
        assert!(domain_stop("lint-markdown", prose, &unsaid).is_some());
    }

    /// Step 9's phrase stops on an unchecked subtask or done-when clause, and
    /// the same result at a step without it, or with every box checked, does not.
    #[test]
    fn an_unchecked_box_stops_only_the_step_carrying_the_phrase() {
        let prose =
            "When any checkbox remains unchecked, halt with the incomplete-tasks report: name them";
        let open = json!({ "tasks": [
            { "number": "1", "heading": "Done", "subtasks": [{ "text": "a", "checked": true }] },
            { "number": "2", "heading": "Open", "subtasks": [{ "text": "b", "checked": false }] },
            { "number": "3", "heading": "Clause", "subtasks": [{ "text": "c", "checked": true }],
              "done-when-checked": false },
        ]});
        let fields = domain_stop("read-tasks", prose, &open).unwrap();
        assert_eq!(
            fields["unchecked-tasks"],
            json!([
                { "number": "2", "heading": "Open", "unchecked-subtasks": 1, "done-when-unchecked": false },
                { "number": "3", "heading": "Clause", "unchecked-subtasks": 0, "done-when-unchecked": true },
            ])
        );
        assert_eq!(
            domain_stop("read-tasks", "Invoke `read-tasks` to load the list.", &open),
            None
        );
        let closed = json!({ "tasks": [
            { "number": "1", "heading": "Done", "subtasks": [{ "text": "a", "checked": true }],
              "done-when-checked": true },
        ]});
        assert_eq!(domain_stop("read-tasks", prose, &closed), None);
    }

    /// Step 4 gives a message for `draft`, `clarified` and `done`, naming the
    /// feature only for `done`, and none for a status it walks past.
    #[test]
    fn step_four_gives_a_message_only_for_the_statuses_it_stops_on() {
        assert_eq!(
            step_four_message("draft", "007-gate").as_deref(),
            Some("Spec has unresolved open questions. Run `/{project}:clarify` first.")
        );
        assert_eq!(
            step_four_message("clarified", "007-gate").as_deref(),
            Some("No plan exists. Run `/{project}:plan` first.")
        );
        assert_eq!(
            step_four_message("done", "007-gate").as_deref(),
            Some(
                "`007-gate` is `done` for what it specifies; this request is not part of it. \
                 Run `/{project}:amend` to capture new work as a scenario."
            )
        );
        for status in ["planned", "in-progress", "drafted", ""] {
            assert_eq!(step_four_message(status, "007-gate"), None, "{status}");
        }
    }

    /// The messages are copies, so each is held to its source: step 4 of
    /// `framework/commands/implement.md` gives the `draft` and `clarified`
    /// messages and the `done` sentence after §spec-lifecycle's rule, and the
    /// constitution words that rule's qualifier.
    #[test]
    fn step_four_messages_are_the_ones_implement_md_and_the_constitution_give() {
        use crate::schema::procedure::Step;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let source = std::fs::read_to_string(root.join("framework/commands/implement.md")).unwrap();
        let procedure = crate::parser::parse(&source, "implement").unwrap();
        let Some(prose) = procedure.steps.iter().find_map(|step| match step {
            Step::Primitive { prose, .. } if prose.to_lowercase().contains(STOP_BEFORE_TASKS) => {
                Some(prose.clone())
            }
            _ => None,
        }) else {
            panic!("no step of implement.md carries the stop phrase");
        };
        for (status, message) in [("draft", DRAFT_STOP), ("clarified", CLARIFIED_STOP)] {
            let given = format!("`{status}` → \"{message}\"");
            assert!(prose.contains(&given), "{given} not in: {prose}");
        }
        let done = format!(
            "`done` → the message §spec-lifecycle's A `done` stop never says the request is \
             built says, then \"{DONE_STOP}\""
        );
        assert!(prose.contains(&done), "{done} not in: {prose}");
        let constitution = std::fs::read_to_string(root.join("framework/constitution.md")).unwrap();
        assert!(
            constitution.contains(DONE_QUALIFIER),
            "the constitution no longer words {DONE_QUALIFIER}"
        );
    }

    /// Step 2 branches on the pair the Gate table names: `draft` advances
    /// whatever its count, a `clarified`, `planned` or `in-progress` spec
    /// recovers from its own status with a body question and stops without
    /// one, `done` stops whatever its count, and a status with no row
    /// advances, leaving step 13's write to `set-status`'s guard.
    #[test]
    fn clarify_branches_as_the_gate_table_says() {
        for questions in [0, 2] {
            assert_eq!(
                clarify_branch("draft", questions, "007-x"),
                ClarifyBranch::Advance
            );
            assert_eq!(
                clarify_branch("drafted", questions, "007-x"),
                ClarifyBranch::Advance
            );
            assert!(
                matches!(
                    clarify_branch("done", questions, "007-x"),
                    ClarifyBranch::Stop { status: "done", .. }
                ),
                "{questions}"
            );
        }
        for status in ["clarified", "planned", "in-progress"] {
            assert_eq!(
                clarify_branch(status, 2, "007-x"),
                ClarifyBranch::Recovery {
                    from: status_of(status),
                    questions: 2
                }
            );
            let ClarifyBranch::Stop {
                status: stopped, ..
            } = clarify_branch(status, 0, "007-x")
            else {
                panic!("{status} with no body question stops");
            };
            assert_eq!(stopped, status);
        }
    }

    fn status_of(status: &str) -> &'static str {
        match status {
            "clarified" => "clarified",
            "planned" => "planned",
            _ => "in-progress",
        }
    }

    /// The branch is read from a `read-spec` result's frontmatter status and
    /// inline count, and a result missing either names none.
    #[test]
    fn a_read_spec_result_names_the_branch_its_status_and_count_give() {
        let result =
            json!({ "frontmatter": { "status": "in-progress" }, "open-questions-count": 1 });
        assert_eq!(
            clarify_branch_of(&result, "007-x"),
            Some(ClarifyBranch::Recovery {
                from: "in-progress",
                questions: 1
            })
        );
        assert_eq!(
            clarify_branch_of(&json!({ "frontmatter": { "status": "draft" } }), "007-x"),
            None
        );
        assert_eq!(
            clarify_branch_of(&json!({ "open-questions-count": 0 }), "007-x"),
            None
        );
    }

    /// Each stop's message: "already" with the next step for the status, and
    /// for `done` §spec-lifecycle's qualifier naming the feature.
    #[test]
    fn each_clarify_stop_gives_its_status_message() {
        assert_eq!(
            clarify_stop_message("clarified", "007-x"),
            "Spec is already `clarified`. Run `/{project}:plan` to create the technical plan."
        );
        for status in ["planned", "in-progress"] {
            assert_eq!(
                clarify_stop_message(status, "007-x"),
                format!(
                    "Spec is already `{status}`. Run `/{{project}}:implement` to continue \
                     implementation."
                )
            );
        }
        assert_eq!(
            clarify_stop_message("done", "007-x"),
            "`007-x` is `done` for what it specifies; this request is not part of it. \
             Run `/{project}:amend` to capture this as a scenario instead."
        );
    }

    /// The messages are copies, so each is held to its source: the Gate
    /// table of `framework/commands/clarify.md` and the constitution's
    /// qualifier.
    #[test]
    fn clarify_stop_messages_are_the_ones_clarify_md_and_the_constitution_give() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let source = std::fs::read_to_string(root.join("framework/commands/clarify.md")).unwrap();
        for given in [
            format!("Stop with: \"{ALREADY_STOP} {CLARIFIED_NEXT}\" for `clarified`"),
            format!("or \"{IMPLEMENT_NEXT}\" for `planned` / `in-progress`"),
            format!(
                "Stop with the message §spec-lifecycle's *A `done` stop never says the request \
                 is built* says, then \"{CLARIFY_DONE_STOP}\""
            ),
        ] {
            assert!(source.contains(&given), "{given} not in clarify.md");
        }
        let constitution = std::fs::read_to_string(root.join("framework/constitution.md")).unwrap();
        assert!(constitution.contains(DONE_QUALIFIER), "{DONE_QUALIFIER}");
    }

    fn here() -> crate::schema::procedure::SourceRange {
        crate::schema::procedure::SourceRange {
            start_line: 1,
            start_col: 1,
            end_line: 1,
            end_col: 1,
        }
    }

    fn primitive(name: &str, prose: &str) -> Step {
        Step::Primitive {
            number: crate::schema::procedure::StepNumber(vec![1]),
            name: name.into(),
            prose: prose.into(),
            location: here(),
        }
    }

    /// A scenario-targeted walk walks only its session, question and wrap-up
    /// steps, the wrap-up linting its scenario; a feature-targeted one skips
    /// the wrap-up and lints the spec file at any other lint step; step 3
    /// reverts only on the recovery branch; any other `set-status` advances; a
    /// branch that stops walks only its question step.
    #[test]
    fn clarify_steps_walk_what_the_target_and_branch_walk() {
        let session = primitive("resolve-session", "Invoke `resolve-session`.");
        let read = primitive("read-spec", "Invoke `read-spec`.");
        let revert = primitive(
            "set-status",
            "Recovery-branch revert (only when step 2 took the recovery branch): invoke it.",
        );
        let deps = primitive("derive-dependencies", "Invoke it.");
        let questions = Step::Extension {
            number: crate::schema::procedure::StepNumber(vec![6]),
            identifier: "askClarifyQuestion".into(),
            prose: "Resolve open questions.".into(),
            location: here(),
        };
        let gate = primitive("gate-confirm", "Invoke `gate-confirm`.");
        let advance = primitive("set-status", "Invoke `set-status` to flip it.");
        let wrap_up = primitive(
            "lint-markdown",
            "Scenario-targeted wrap-up (scenario-targeted runs only): lint it.",
        );
        let validation = primitive(
            "lint-markdown",
            "Run the validation gate: invoke `lint-markdown`, requiring a clean result.",
        );

        for step in [&session, &questions] {
            assert_eq!(
                clarify_step(true, None, step),
                ClarifyStep::Walk,
                "{step:?}"
            );
        }
        // The wrap-up lints the targeted scenario (022 task 70).
        assert_eq!(
            clarify_step(true, None, &wrap_up),
            ClarifyStep::Lint(LintSubject::Scenario)
        );
        for step in [&read, &revert, &deps, &gate, &advance, &validation] {
            assert_eq!(
                clarify_step(true, Some(&ClarifyBranch::Advance), step),
                ClarifyStep::Skip(SCENARIO_TARGETED_SKIP),
                "{step:?}"
            );
        }

        let recovery = ClarifyBranch::Recovery {
            from: "planned",
            questions: 1,
        };
        assert_eq!(
            clarify_step(false, Some(&recovery), &wrap_up),
            ClarifyStep::Skip(FEATURE_TARGETED_SKIP)
        );
        assert_eq!(
            clarify_step(false, Some(&recovery), &revert),
            ClarifyStep::Revert {
                from: "planned",
                questions: 1
            }
        );
        for branch in [None, Some(&ClarifyBranch::Advance)] {
            assert_eq!(
                clarify_step(false, branch, &revert),
                ClarifyStep::Skip(NO_RECOVERY_SKIP)
            );
        }
        for branch in [None, Some(&ClarifyBranch::Advance), Some(&recovery)] {
            assert_eq!(clarify_step(false, branch, &advance), ClarifyStep::Advance);
            // A feature-targeted lint step lints the spec file (022 task 70).
            assert_eq!(
                clarify_step(false, branch, &validation),
                ClarifyStep::Lint(LintSubject::Spec)
            );
            for step in [&session, &read, &deps, &questions, &gate] {
                assert_eq!(
                    clarify_step(false, branch, step),
                    ClarifyStep::Walk,
                    "{step:?}"
                );
            }
        }

        let stop = clarify_branch("done", 1, "007-x");
        assert_eq!(
            clarify_step(false, Some(&stop), &questions),
            ClarifyStep::Walk
        );
        for step in [&revert, &deps, &gate, &advance, &validation] {
            assert_eq!(
                clarify_step(false, Some(&stop), step),
                ClarifyStep::Skip(STOP_BRANCH_SKIP),
                "{step:?}"
            );
        }
    }

    /// `/plan` lints the feature's markdown, `/specify` the spec file and
    /// `/log` the inbox it wrote, and no other command's lint step binds a
    /// subject this way; `/plan` alone binds one transition (022 task 71).
    #[test]
    fn each_command_binds_the_subject_and_transition_its_steps_name() {
        assert_eq!(lint_subject("plan"), Some(LintSubject::FeatureMarkdown));
        assert_eq!(lint_subject("specify"), Some(LintSubject::Spec));
        assert_eq!(lint_subject("log"), Some(LintSubject::Inbox));
        for command in ["analyze", "clarify", "implement", "amend", ""] {
            assert_eq!(lint_subject(command), None, "{command}");
        }
        assert_eq!(
            command_transition("plan"),
            Some(StatusStep::Bind {
                from: "clarified",
                to: "planned"
            })
        );
        for command in ["specify", "clarify", "implement", "log", ""] {
            assert_eq!(command_transition(command), None, "{command}");
        }
    }

    /// Step 4 binds `planned` → `in-progress` and skips an `in-progress` spec;
    /// after a confirmed gate the step binds `in-progress` → `done`, whatever
    /// the spec's status.
    #[test]
    fn each_status_step_binds_its_own_transition() {
        assert_eq!(
            implement_status_step(false, Some("planned")),
            StatusStep::Bind {
                from: "planned",
                to: "in-progress"
            }
        );
        assert_eq!(
            implement_status_step(false, Some("in-progress")),
            StatusStep::Skip
        );
        assert_eq!(
            implement_status_step(false, None),
            StatusStep::Bind {
                from: "planned",
                to: "in-progress"
            }
        );
        for status in [Some("in-progress"), Some("planned"), None] {
            assert_eq!(
                implement_status_step(true, status),
                StatusStep::Bind {
                    from: "in-progress",
                    to: "done"
                }
            );
        }
    }
}

//! The walk's domain stops, and `/{project}:implement`'s status transitions
//! (022 tasks 66 and 67).
//!
//! A domain outcome never ends a walk by default: its result is merged and
//! the walk goes on (022's partial-failure semantics). Three stops end it,
//! each with a clean `complete` whose result carries `halted`, as a denied
//! gate is a clean `complete`. Two are results:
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
//!
//! The third is a status: under `/{project}:implement`, a spec that is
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

use std::path::Path;

use serde_json::{Map, Value};

/// The phrase marking `/{project}:implement`'s step 9, a `read-tasks` step
/// that stops the walk on an unchecked box. Matched case-insensitively in the
/// step's prose, as the gate phrase is (022 task 66).
pub(super) const HALT_ON_UNCHECKED: &str = "halt with the incomplete-tasks report";

/// The phrase marking `/{project}:implement`'s step 4, whose stop ends the
/// walk on a spec that is `draft`, `clarified` or `done`. Matched
/// case-insensitively in the step's prose (022 task 67).
pub(super) const STOP_BEFORE_TASKS: &str = "before any task is walked, changing nothing";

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

/// The targeted feature's `status`, read as `set-status` would find it:
/// the feature argument validated, then the spec's frontmatter. `None` when
/// any of it cannot be read.
pub(super) fn spec_status(repo: &Path, context: &Map<String, Value>) -> Option<String> {
    let feature = context.get("feature")?.as_str()?;
    let root = crate::schema::paths::Paths::load(repo).ok()?.specs_root;
    crate::primitives::validate_feature_argument(repo, &root, feature).ok()?;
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

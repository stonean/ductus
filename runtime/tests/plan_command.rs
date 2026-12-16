//! Integration coverage for `/ductus:plan`'s task breakdown (spec 041, AC21;
//! scenario `a-pruned-task-number-is-never-reissued`): step 7 writes each
//! task through `append-task`, which numbers it from the `next-task:` counter
//! a prune or reset left, never by hand. The host follows the step's prose,
//! so the prose is the contract, pinned here against the shipped
//! `framework/commands/plan.md` as `specify_command.rs` pins specify's steps.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use ductus::parser::parse;
use ductus::primitives::tool_loading::step_tools;
use ductus::schema::procedure::{Procedure, Step};

fn plan_procedure() -> Procedure {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let source = std::fs::read_to_string(root.join("framework/commands/plan.md")).unwrap();
    parse(&source, "plan").expect("plan.md must parse as a Procedure")
}

/// The number a step carries, joined as `7` or `1.1`.
fn number(step: &Step) -> String {
    let n = match step {
        Step::Primitive { number, .. }
        | Step::Extension { number, .. }
        | Step::Prose { number, .. } => number,
    };
    n.0.iter().map(u32::to_string).collect::<Vec<_>>().join(".")
}

/// Step 7 alone names `append-task`, so a breakdown that went back to writing
/// `tasks.md` by hand fails here even while another step still names the
/// tool, which a whole-procedure assertion would not see.
#[test]
fn the_task_breakdown_writes_each_task_through_append_task() {
    let procedure = plan_procedure();
    let step = procedure
        .steps
        .iter()
        .find(|step| number(step) == "7")
        .expect("plan.md has a step 7");
    let tools = step_tools(&Procedure {
        command: procedure.command.clone(),
        steps: vec![step.clone()],
    });
    assert!(
        tools.contains("append-task"),
        "plan's step 7 no longer writes its tasks through append-task: {tools:?}"
    );
}

//! Coverage for `/ductus:groom`'s spec route (spec 011, tasks 6 and 7).
//!
//! A confirmed spec edit is written by the host, so the text the host walks is
//! what there is to hold, as `review_command.rs` holds review's fix-and-route
//! step. The property: the edit never writes an open question into a spec
//! above `draft`, the one status that tolerates one (§spec-lifecycle), since
//! the edge into `draft` is `/ductus:amend`'s alone and a `done` spec takes a
//! question only as a scenario or a criterion, as amend rejects one there. The guard
//! lives once, in Step 3 of the reference's §Groom decision tree, which
//! `/ductus:implement`, `/ductus:review` and `/ductus:analyze` walk without
//! `groom.md`, and the command's spec route points at it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use ductus::parser::parse;
use ductus::schema::procedure::Step;

fn read(relative: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    std::fs::read_to_string(root.join(relative))
        .unwrap_or_else(|err| panic!("read {relative}: {err}"))
}

/// The sentences of `text`, split on a full stop or a colon followed by a
/// space, each with its line breaks folded.
fn sentences(text: &str) -> Vec<String> {
    text.replace('\n', " ")
        .split(". ")
        .flat_map(|part| part.split(": "))
        .map(str::to_string)
        .collect()
}

/// The reference's Step 3, from its bold label to Step 4's.
fn tree_step_3() -> String {
    let reference = read("framework/reference/groom.md");
    let start = reference
        .find("**Step 3:")
        .expect("the reference has a Step 3");
    let end = reference[start..]
        .find("**Step 4:")
        .expect("the reference has a Step 4 after Step 3");
    reference[start..start + end].to_string()
}

/// Each sentence of the tree's Step 3 that speaks of an open question keeps it
/// out of the spec: it refuses one above `draft`, or sends the item where its
/// question may stand, and one sentence does refuse it.
#[test]
fn the_trees_spec_edit_writes_no_open_question_above_draft() {
    let step = tree_step_3();
    let speaking: Vec<String> = sentences(&step)
        .into_iter()
        .filter(|sentence| sentence.to_lowercase().contains("open question"))
        .collect();
    let refusing: Vec<&String> = speaking
        .iter()
        .filter(|sentence| {
            sentence.contains("no open question") && sentence.contains("above `draft`")
        })
        .collect();
    assert!(
        !refusing.is_empty(),
        "Step 3 lets a spec edit write an open question above `draft`: {step}"
    );
    for sentence in &speaking {
        assert!(
            sentence.contains("no open question") || sentence.contains("as a scenario"),
            "a Step 3 sentence speaks of an open question without keeping it out of the spec: {sentence}"
        );
    }
    // The item goes where amend sends it on a `done` spec: a scenario or a
    // criterion, the two things a `done` spec accepts.
    assert!(step.contains("as a scenario"), "{step}");
    assert!(step.contains("as a criterion"), "{step}");
}

/// Groom refuses on a `done` spec the question amend refuses there, so neither
/// command can drop the rule while the other keeps it. Amend's refusal is its
/// question route's, so the tree scopes it to the question: a `done` spec still
/// takes a spec edit that leaves it owing nothing.
#[test]
fn the_tree_refuses_on_a_done_spec_what_amend_refuses() {
    let amend_refusal = "a `done` spec accepts only scenarios and criteria";
    let amend = read("framework/commands/amend.md").to_lowercase();
    assert!(
        amend.contains(amend_refusal),
        "amend.md no longer states its refusal: {amend_refusal}"
    );
    let tree_refusal = "a `done` spec takes a question only as a scenario or a criterion";
    assert!(
        tree_step_3().to_lowercase().contains(tree_refusal),
        "Step 3 of the groom reference's decision tree does not refuse what amend refuses: {tree_refusal}"
    );
}

/// The command's spec route, step 2 as the walker hands it to the host (its
/// route bullets folded into one line, their bold marks dropped), is bound by
/// the tree's guard and points at it.
#[test]
fn the_commands_spec_route_points_at_the_guard() {
    let source = read("framework/commands/groom.md");
    let procedure = parse(&source, "groom").expect("groom.md parses");
    let prose = procedure
        .steps
        .iter()
        .find_map(|step| match step {
            Step::Extension {
                number,
                identifier,
                prose,
                ..
            } if number.0 == [2] && identifier == "routeInboxItem" => Some(prose.clone()),
            _ => None,
        })
        .expect("groom step 2 is the routeInboxItem extension");
    let start = prose
        .find("`spec` —")
        .unwrap_or_else(|| panic!("step 2 has no `spec` route: {prose}"));
    let end = prose[start..]
        .find("`scenario` —")
        .unwrap_or_else(|| panic!("step 2 has no `scenario` route after `spec`: {prose}"));
    let spec_route = &prose[start..start + end];
    assert!(
        spec_route.contains("writes no open question into a spec above `draft`")
            && spec_route
                .contains("Step 3 of §Groom decision tree in `.ductus/reference/groom.md`"),
        "groom's spec route does not hold the edit to the tree's guard: {spec_route}"
    );
}

//! Integration coverage for the `/ductus:review` command procedure.
//!
//! Parses the shipped `framework/commands/review.md` and asserts it walks the
//! review-runtime-acceleration procedure end-to-end: `compute-review-scope` →
//! `discover-rule-files` → five `performReview` passes → the criteria step
//! (`read-spec`, `verifyCriteria`, `mark-criterion`; 066 task 27) → `process-waivers` →
//! two host-responsibility steps (process decisions, fix and route; spec 058)
//! → `write-review` → a third, the fix-round loop (spec 078). The three are
//! prose the exec walker no-ops by design, which
//! is what records an exec run's observations as undispositioned rather than
//! deciding them with nobody to confirm. `process-waivers` runs after the
//! passes so waivers are classified against real findings (spec 022 scenario
//! waiver-processing-order) — the pre-pass ordering mass-expired every waiver
//! against an empty `fired` set. This is the parity check for the command
//! rewrite (spec 022 scenario review-runtime-acceleration, tasks 45g/45i) —
//! it fails if a future edit drops a primitive, reorders the passes, or lets
//! the file regress to legacy prose.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use ductus::parser::parse;
use ductus::primitives::apply_manifest;
use ductus::schema::primitives::ApplyManifestArgs;
use ductus::schema::procedure::Step;

fn workspace_root() -> PathBuf {
    // CARGO_MANIFEST_DIR is the runtime crate; the workspace root is its parent.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Reduce a step to `(number, kind:name)` for order-preserving comparison.
fn label(step: &Step) -> (String, String) {
    let num = |n: &ductus::schema::procedure::StepNumber| {
        n.0.iter().map(u32::to_string).collect::<Vec<_>>().join(".")
    };
    match step {
        Step::Primitive { number, name, .. } => (num(number), format!("primitive:{name}")),
        Step::Extension {
            number, identifier, ..
        } => (num(number), format!("extension:{identifier}")),
        Step::Prose { number, .. } => (num(number), "prose".to_string()),
    }
}

#[test]
fn review_command_parses_to_the_expected_procedure() {
    let source =
        std::fs::read_to_string(workspace_root().join("framework/commands/review.md")).unwrap();
    let procedure = parse(&source, "review").expect("review.md must parse as a Procedure");

    let steps: Vec<(String, String)> = procedure.steps.iter().map(label).collect();
    let expected: Vec<(String, String)> = [
        ("1", "primitive:compute-review-scope"),
        ("2", "primitive:discover-rule-files"),
        ("3", "extension:performReview"),
        ("4", "extension:performReview"),
        ("5", "extension:performReview"),
        ("6", "extension:performReview"),
        ("7", "extension:performReview"),
        ("7.1", "primitive:read-spec"),
        ("7.2", "extension:verifyCriteria"),
        ("7.3", "primitive:mark-criterion"),
        ("8", "primitive:process-waivers"),
        ("9", "prose"),
        ("10", "prose"),
        ("11", "primitive:write-review"),
        ("12", "prose"),
    ]
    .into_iter()
    .map(|(n, k)| (n.to_string(), k.to_string()))
    .collect();

    assert_eq!(steps, expected);
}

/// The text of `command`'s `step`, from its shipped source, once the parser has
/// held it to be prose, which `ductus exec` no-ops.
fn step_prose(command: &str, step: &str) -> String {
    let source =
        std::fs::read_to_string(workspace_root().join(format!("framework/commands/{command}.md")))
            .unwrap();
    let procedure = parse(&source, command).unwrap();
    assert!(
        procedure.steps.iter().any(|candidate| {
            let (number, kind) = label(candidate);
            number == step && kind == "prose"
        }),
        "{command} step {step} is not prose"
    );
    source
        .lines()
        .find(|line| line.starts_with(&format!("{step}. ")))
        .unwrap_or_else(|| panic!("{command} has no step {step}"))
        .to_string()
}

/// Spec 079, AC32: in each command's fix-and-route step, each sentence that
/// reaches `gate-confirm` is about a gating finding's deferral: review's a
/// broken contract, or on a `done` spec a MUST or SHOULD violation (spec 084),
/// or about a real bug's, which AC34 gives the operator, and one in each does.
/// The step is prose the host walks, so its text is what there is to hold. It
/// stays prose, which `ductus exec` no-ops, so an exec run writes no
/// disposition.
#[test]
fn a_fix_and_route_step_asks_a_person_only_about_a_gating_deferral() {
    for (command, step, gating) in [
        (
            "review",
            "10",
            &["contract", "MUST or SHOULD violation", "real bug"][..],
        ),
        ("analyze", "19", &["`blocking`", "real bug"][..]),
    ] {
        let prose = step_prose(command, step);
        assert!(prose.contains("`by-rule`"), "{command}: {prose}");
        let confirming: Vec<&str> = prose
            .split(". ")
            .filter(|sentence| sentence.contains("gate-confirm"))
            .collect();
        assert!(
            !confirming.is_empty(),
            "{command}: nothing reaches a person"
        );
        for sentence in &confirming {
            assert!(
                sentence.contains("deferr") && gating.iter().any(|g| sentence.contains(g)),
                "{command}: {sentence}"
            );
        }
        // A real bug the run cannot fix mechanically reaches a person (AC34).
        assert!(
            confirming
                .iter()
                .any(|sentence| sentence.contains("real bug")),
            "{command}: no real bug reaches a person"
        );
    }
}

/// Spec 080, AC29 (task 66): a project review's step 1 runs
/// `check-unreviewed-code` from a note outside the numbered steps, so the
/// Claude copy `apply-manifest` builds of review, as
/// `scripts/gen-claude-commands.sh` and `/ductus` build it, must load that
/// tool on its `select:` line. The note says so by invoking it.
#[test]
fn the_claude_copy_loads_check_unreviewed_code_for_a_project_review() {
    let tmp = tempfile::tempdir().unwrap();
    let framework = tmp.path().join("framework");
    for dir in ["commands", "reference"] {
        std::fs::create_dir_all(framework.join(dir)).unwrap();
    }
    for name in ["review", "target"] {
        let rel = format!("framework/commands/{name}.md");
        std::fs::copy(workspace_root().join(&rel), tmp.path().join(&rel)).unwrap();
    }
    for entry in std::fs::read_dir(workspace_root().join("framework/reference")).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(
            &path,
            framework.join("reference").join(path.file_name().unwrap()),
        )
        .unwrap();
    }
    let entry = |name: &str| {
        serde_json::json!({
            "source": format!("commands/{name}.md"),
            "dest": format!(".claude/commands/ductus/{name}.md"),
            "strategy": "update",
            "tool-search-line": true,
        })
    };
    let args: ApplyManifestArgs = serde_json::from_value(serde_json::json!({
        "source-root": "framework",
        "target-root": ".",
        "entries": [entry("review"), entry("target")],
        "substitutions": {"project": "ductus", "cli-config-dir": ".claude"},
    }))
    .unwrap();
    apply_manifest::run(&args, tmp.path()).unwrap();

    let copy =
        std::fs::read_to_string(tmp.path().join(".claude/commands/ductus/review.md")).unwrap();
    let line = copy
        .lines()
        .find(|line| line.contains("`select:"))
        .expect("review's Claude copy carries a select: line");
    assert!(
        line.contains("mcp__ductus__check-unreviewed-code"),
        "review's select: line does not load check-unreviewed-code: {line}"
    );
}

/// The text of `source` from the first `start` to the first `end` after it.
fn between<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
    let from = source.find(start).unwrap_or_else(|| panic!("no {start:?}"));
    let rest = &source[from..];
    let to = rest[start.len()..]
        .find(end)
        .map_or(rest.len(), |at| at + start.len());
    &rest[..to]
}

/// The description schemars gives `T`'s `real-bug` property, the served doc.
fn real_bug_doc<T: schemars::JsonSchema>() -> String {
    let schema = serde_json::to_value(schemars::schema_for!(T)).unwrap();
    schema["properties"]["real-bug"]["description"]
        .as_str()
        .unwrap_or_else(|| panic!("no real-bug description in {schema}"))
        .to_string()
}

/// Spec 079, AC34: the constitution's §brownfield-inbox alone defines a real bug,
/// and each other home points at it. Its distinctive phrases stand in that
/// section, which keeps the check on the homes from going vacuous, and nowhere
/// else in the constitution; each home names §brownfield-inbox beside "real bug"
/// and holds neither those phrases nor the broader definition AC31 held.
#[test]
fn a_real_bug_is_defined_once_in_the_constitution_and_every_home_points_at_it() {
    const DEFINITION: [&str; 4] = [
        "where the project's normal use reaches it",
        "a check that passes when it should fail",
        "is a feature request",
        "only cosmetic",
    ];
    const RETIRED: [&str; 3] = [
        "or one that is missing",
        "or missing one",
        "decision tree routes it",
    ];
    let read = |path: &str| std::fs::read_to_string(workspace_root().join(path)).unwrap();
    let constitution = read("framework/constitution.md");
    let section = between(&constitution, "### Brownfield Inbox", "\n### ");
    let elsewhere = constitution.replacen(section, "", 1);
    for phrase in DEFINITION {
        assert!(
            section.contains(phrase),
            "§brownfield-inbox lacks {phrase:?}"
        );
        assert!(
            !elsewhere.contains(phrase),
            "the constitution restates {phrase:?} outside §brownfield-inbox"
        );
    }

    let review_reference = read("framework/reference/review.md");
    let analyze_reference = read("framework/reference/analyze.md");
    let homes = [
        ("review step 10", step_prose("review", "10")),
        ("analyze step 19", step_prose("analyze", "19")),
        (
            "the review reference's rule",
            between(
                &review_reference,
                "**The rule decides, and nobody is asked",
                "\n\n",
            )
            .to_string(),
        ),
        (
            "the analyze reference's Finding dispositions",
            between(&analyze_reference, "## Finding dispositions\n", "\n## ").to_string(),
        ),
        (
            "write-review's `real-bug` field",
            real_bug_doc::<ductus::schema::primitives::ReviewObservation>(),
        ),
        (
            "performReview's `real-bug` field",
            real_bug_doc::<ductus::schema::extensions::PassObservation>(),
        ),
        (
            "write-review's description",
            ductus::schema::descriptions::WRITE_REVIEW.to_string(),
        ),
    ];
    for (home, text) in homes {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let chars: Vec<char> = text.chars().collect();
        let needle: Vec<char> = "real bug".chars().collect();
        let points = (0..chars.len())
            .filter(|&at| chars[at..].starts_with(&needle))
            .any(|at| {
                let window: String = chars[at.saturating_sub(100)..(at + 100).min(chars.len())]
                    .iter()
                    .collect();
                window.contains("§brownfield-inbox")
            });
        assert!(points, "{home} does not point at §brownfield-inbox: {text}");
        for phrase in DEFINITION.iter().chain(&RETIRED) {
            assert!(!text.contains(phrase), "{home} restates {phrase:?}");
        }
    }
}

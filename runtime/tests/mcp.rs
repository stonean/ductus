//! Integration test for the MCP server surface.
//!
//! Starts a `GovRuntimeServer` in-process on one half of a `tokio::io::duplex`
//! pair and connects an `rmcp` client on the other half. The test:
//!
//! 1. Lists tools and asserts the served set equals `tool_names()` (the
//!    canonical primitive registry less `CLI_ONLY_PRIMITIVES`).
//! 2. Asserts `framework/runtime-tools.txt` (the shipped manifest) is
//!    set-equal to the same set.
//! 3. Invokes read-only primitives against the shared fixture repo and
//!    asserts each response is a structured JSON object — a sample of the
//!    surface, not every tool.
//! 4. Invokes the write primitives against per-test scratch copies of the
//!    fixture so each test is hermetic.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use serde_json::{Value, json};

use ductus::mcp::server::{ALWAYS_LOAD_META, GovRuntimeServer, tool_names};
use ductus::primitives::tool_loading::text_step_tools;
use ductus::schema::descriptions;
use ductus::schema::registry::CLI_ONLY_PRIMITIVES;

mod common;

fn fixture_repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/primitives/sample-repo")
}

fn workspace_root() -> PathBuf {
    // CARGO_MANIFEST_DIR is the runtime crate; the workspace root is its parent.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Vendor a `markdownlint-cli2` that reports nothing and exits 0, which
/// `lint-markdown` prefers over `npx` — so a test whose subject is not the lint
/// never waits on a download.
fn vendor_a_clean_markdownlint(root: &Path) {
    vendor_markdownlint(root, "exit 0", "@exit /b 0");
}

/// Vendor a `markdownlint-cli2` that runs `unix_body` (a `sh` script body) or,
/// on Windows, `windows_body` (a `.cmd` body).
fn vendor_markdownlint(root: &Path, unix_body: &str, windows_body: &str) {
    let bin = root.join("node_modules").join(".bin");
    fs::create_dir_all(&bin).unwrap();
    #[cfg(windows)]
    {
        let _ = unix_body;
        fs::write(
            bin.join("markdownlint-cli2.cmd"),
            format!("{windows_body}\r\n"),
        )
        .unwrap();
    }
    #[cfg(unix)]
    {
        let _ = windows_body;
        write_script(
            &bin.join("markdownlint-cli2"),
            &format!("#!/bin/sh\n{unix_body}\n"),
        );
    }
}

/// Write `contents` to `path` as an executable script from a child process, so
/// this test process never holds a write handle on it. On Linux a child another
/// test thread forks while this process holds one inherits it until that child
/// execs, and an exec of the script inside that window fails
/// `ExecutableFileBusy` (084 tasks 20 and 21).
#[cfg(unix)]
fn write_script(path: &Path, contents: &str) {
    let status = std::process::Command::new("/bin/sh")
        .args(["-c", "printf %s \"$2\" > \"$1\"", "sh"])
        .arg(path)
        .arg(contents)
        .status()
        .unwrap();
    assert!(status.success(), "writing {}: {status}", path.display());
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

async fn start_pair(repo: PathBuf) -> rmcp::service::RunningService<rmcp::service::RoleClient, ()> {
    let (server_side, client_side) = tokio::io::duplex(64 * 1024);
    let server = GovRuntimeServer::new(repo);
    tokio::spawn(async move {
        match server.serve(server_side).await {
            Ok(service) => {
                let _ = service.waiting().await;
            }
            #[allow(clippy::print_stderr)]
            Err(err) => eprintln!("server failed: {err}"),
        }
    });
    ().serve(client_side).await.unwrap()
}

async fn call_tool(
    client: &rmcp::service::RunningService<rmcp::service::RoleClient, ()>,
    name: &str,
    arguments: Value,
) -> rmcp::model::CallToolResult {
    let args_obj = arguments
        .as_object()
        .cloned()
        .expect("arguments must be a JSON object");
    client
        .call_tool(CallToolRequestParams::new(name.to_string()).with_arguments(args_obj))
        .await
        .unwrap_or_else(|err| panic!("call_tool({name}) failed: {err}"))
}

fn structured_object(result: &rmcp::model::CallToolResult) -> &serde_json::Map<String, Value> {
    result
        .structured_content
        .as_ref()
        .unwrap_or_else(|| panic!("tool returned no structured content: {result:?}"))
        .as_object()
        .expect("structured content is a JSON object")
}

#[tokio::test]
async fn lists_every_manifest_tool_and_canonical_set() {
    let client = start_pair(fixture_repo()).await;
    let tools = client.list_tools(Option::default()).await.unwrap();
    let names: std::collections::BTreeSet<&str> =
        tools.tools.iter().map(|t| t.name.as_ref()).collect();
    let expected: std::collections::BTreeSet<&str> = tool_names().collect();

    // The served tools must be set-EQUAL to `tool_names` (the registry less
    // `CLI_ONLY_PRIMITIVES`): a name with no tool is unreachable over MCP,
    // and a served tool outside the set is one the registry, or the
    // CLI-only list, says must not be served.
    assert_eq!(names, expected, "list_tools diverged from tool_names()");

    // The shipped manifest must be set-EQUAL to the same set: a manifest
    // entry with no tool is a phantom, and a tool missing from the manifest
    // escapes the host-integration pointer lint (scripts/lint-tool-coverage.sh).
    let manifest = fs::read_to_string(workspace_root().join("framework/runtime-tools.txt"))
        .expect("framework/runtime-tools.txt must exist (canonical manifest)");
    let manifest_names: std::collections::BTreeSet<&str> = manifest
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(
        manifest_names, expected,
        "framework/runtime-tools.txt diverged from the served tools"
    );
}

/// The names of the tools whose `_meta` holds [`ALWAYS_LOAD_META`] as
/// `true`, and of every tool carrying a `_meta` at all.
fn flagged_and_with_meta(
    tools: &[rmcp::model::Tool],
) -> (
    std::collections::BTreeSet<String>,
    std::collections::BTreeSet<String>,
) {
    let flagged = tools
        .iter()
        .filter(|tool| {
            tool.meta
                .as_ref()
                .is_some_and(|meta| meta.0.get(ALWAYS_LOAD_META) == Some(&Value::Bool(true)))
        })
        .map(|tool| tool.name.to_string())
        .collect();
    let with_meta = tools
        .iter()
        .filter(|tool| tool.meta.is_some())
        .map(|tool| tool.name.to_string())
        .collect();
    (flagged, with_meta)
}

/// AC21: with the generated `target.md` installed, the tools its source's
/// steps name carry `_meta["anthropic/alwaysLoad"]`, and no other tool
/// carries a `_meta`. The expected set is derived from
/// `framework/commands/target.md`, so a tool named there without the flag,
/// or a flag on one not named there, fails. Each flagged description is at
/// most 4,096 characters, Claude Code's cut for an always-loaded tool.
#[tokio::test]
async fn the_tools_targets_steps_name_are_always_loaded_and_no_other_is() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    fs::write(
        tmp.path().join(".ductus/config.toml"),
        "[host]\nproject = \"ductus\"\n",
    )
    .unwrap();
    let installed = tmp.path().join(".claude/commands/ductus");
    fs::create_dir_all(&installed).unwrap();
    fs::copy(
        workspace_root().join(".claude/commands/ductus/target.md"),
        installed.join("target.md"),
    )
    .unwrap();

    let source = fs::read_to_string(workspace_root().join("framework/commands/target.md")).unwrap();
    let expected: std::collections::BTreeSet<String> = text_step_tools(&source)
        .unwrap()
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(
        !expected.is_empty(),
        "target.md's steps name no tool, so the flag has no subject"
    );

    let client = start_pair(tmp.path().to_path_buf()).await;
    let tools = client.list_tools(Option::default()).await.unwrap().tools;
    let (flagged, with_meta) = flagged_and_with_meta(&tools);
    assert_eq!(
        flagged, expected,
        "the flagged set is target.md's step tools"
    );
    assert_eq!(with_meta, expected, "no other tool carries a _meta");
    for tool in tools
        .iter()
        .filter(|tool| flagged.contains(tool.name.as_ref()))
    {
        let chars = tool
            .description
            .as_deref()
            .unwrap_or_default()
            .chars()
            .count();
        assert!(
            chars <= 4_096,
            "{}'s description is {chars} characters, past the 4,096 an always-loaded tool keeps",
            tool.name
        );
    }
}

/// With no installed `target.md`, no tool carries a `_meta`, as before spec 080.
#[tokio::test]
async fn with_no_installed_target_no_tool_carries_meta() {
    let client = start_pair(fixture_repo()).await;
    let tools = client.list_tools(Option::default()).await.unwrap().tools;
    let (_, with_meta) = flagged_and_with_meta(&tools);
    assert!(with_meta.is_empty(), "{with_meta:?}");
}

/// With no installed `target.md`, the server says so on stderr when it starts,
/// naming each path it tried, so flagging no tool is never silent (AC21). The
/// server is the binary, run with its stdin closed, so it ends once it has
/// started; a deadline fails the test rather than hang it.
#[test]
fn with_no_installed_target_the_server_says_so_on_stderr() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    fs::write(
        tmp.path().join(".ductus/config.toml"),
        "[host]\nproject = \"acme\"\n",
    )
    .unwrap();
    let mut child = common::ductus_command(env!("CARGO_BIN_EXE_ductus"))
        .arg("mcp")
        .current_dir(tmp.path())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while child.try_wait().unwrap().is_none() {
        if std::time::Instant::now() > deadline {
            let _ = child.kill();
            panic!("`ductus mcp` did not end within 30 s of its stdin closing");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let output = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("ductus: no installed `target` command at "),
        "{stderr}"
    );
    assert!(
        stderr.contains(".claude/commands/acme/target.md"),
        "{stderr}"
    );
}

/// What `ductus <subcommand> --help` prints above its usage: its `long_about`.
fn long_about(subcommand: &str) -> String {
    let output = common::ductus_command(env!("CARGO_BIN_EXE_ductus"))
        .args([subcommand, "--help"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{subcommand} --help failed");
    let help = String::from_utf8(output.stdout).unwrap();
    let (long_about, _) = help
        .split_once("\n\nUsage:")
        .unwrap_or_else(|| panic!("no usage in {subcommand} --help: {help}"));
    long_about.to_string()
}

/// One description per primitive (spec 079, AC9): each served tool's text and its
/// subcommand's `--help` are the same text, so neither can drift from the other.
#[tokio::test]
async fn each_served_tools_description_is_its_subcommands_long_about() {
    let client = start_pair(fixture_repo()).await;
    let tools = client.list_tools(Option::default()).await.unwrap();
    assert_eq!(tools.tools.len(), tool_names().count());
    for tool in &tools.tools {
        let description = tool.description.as_deref().unwrap_or_default();
        assert!(!description.is_empty(), "{} has no description", tool.name);
        assert_eq!(long_about(&tool.name), description, "{}", tool.name);
    }
    client.cancel().await.unwrap();
}

/// The one primitive the server does not serve still takes its text from the same
/// place.
#[test]
fn the_cli_only_primitive_takes_its_description_from_the_same_place() {
    assert_eq!(CLI_ONLY_PRIMITIVES, ["run-generator"]);
    assert_eq!(long_about("run-generator"), descriptions::RUN_GENERATOR);
}

/// A literal would pass the test above while a second copy of the text sat beside
/// the constant it should have named.
#[test]
fn no_tool_spells_its_description_as_a_literal() {
    let server = include_str!("../src/mcp/server.rs");
    assert_eq!(server.matches("description = \"").count(), 0);
    assert_eq!(
        server.matches("description = descriptions::").count(),
        tool_names().count()
    );
}

/// A spec's data model or scenario points at a primitive's description for what it
/// states (079 task 36), so each detail those passages used to carry, and that a
/// description once lacked, must be there to point at.
#[test]
fn descriptions_hold_the_detail_specs_point_at() {
    let held = [
        (descriptions::RESOLVE_CONSTITUTIONS, "`examined`"),
        (descriptions::RELOCATE_AUDIT_RECORDS, "`disagreements`"),
        (
            descriptions::WRITE_SESSION,
            "`clear` removes the target block",
        ),
        (descriptions::WRITE_SESSION, "`last-used`"),
        (descriptions::RESOLVE_SESSION, "`consolidated`"),
        (descriptions::RETARGET_SESSIONS, "`cause`"),
        (descriptions::DASHBOARD, "`fold-target-missing`"),
        (
            descriptions::CHECK_PRESCRIPTIONS,
            "no round.toml was written",
        ),
        (descriptions::CHECK_ARTIFACT_SIZE, "named on stderr"),
        (descriptions::READ_DEPRECATION_LABELS, "labels both rules"),
        (descriptions::APPEND_TASK, "keyed on that whole pointer"),
        (
            descriptions::APPEND_TASK,
            "a scenario whose only tasks are complete gets a new one",
        ),
        (descriptions::APPEND_TASK, "`dedup-title`, which is opt-in"),
        (descriptions::WRITE_SESSION, "cannot be proven idle"),
        (descriptions::WRITE_REVIEW, "this run's own earlier write"),
        (
            descriptions::REWRITE_SPEC_LINKS,
            "a skipped referrer is not counted",
        ),
        (descriptions::START_FIX_ROUNDS, "a snapshot of nothing"),
        (descriptions::BRIEF_RE_READ, "data model and scenarios"),
        (descriptions::BRIEF_RE_READ, "never read for a newer brief"),
        (descriptions::BRIEF_RE_READ, "excluded-count stay inline"),
        (descriptions::CHECK_ARTIFACT_SIZE, "each unmeasurable one"),
        (descriptions::CREATE_PLAN_ARTIFACTS, "with no `template`"),
        (
            descriptions::CREATE_PLAN_ARTIFACTS,
            "keeps the `next-task:` counter the file it replaces carries",
        ),
        (descriptions::DASHBOARD, "`scenario-open-question-count`"),
        (descriptions::RESOLVE_SESSION, "`identity` is null"),
        (descriptions::RESOLVE_SESSION, "`co-target`"),
        (
            descriptions::PRUNE_TASKS,
            "writes the counter when it removes a task section",
        ),
        (
            descriptions::DERIVE_DEPENDENCIES,
            "lies directly in the repository's own git directory",
        ),
        (
            descriptions::DERIVE_REFERENCES,
            "lies directly in the repository's own git directory",
        ),
        (
            descriptions::CHECK_ARTIFACT_SIZE,
            "lies directly in the repository's own git directory",
        ),
    ];
    for (description, detail) in held {
        assert!(description.contains(detail), "missing {detail}");
    }
    assert!(!descriptions::RELOCATE_AUDIT_RECORDS.contains("never overwrites"));
    assert!(!descriptions::CREATE_PLAN_ARTIFACTS.contains("action, template"));
    assert!(!descriptions::PRUNE_TASKS.contains("so a reset file with no counter yields task 1"));
}

/// The same, for the details 079 task 36's second sweep moved from the 051, 063,
/// 067, 078 and 079 data models and the descriptions' own truth-checks added.
#[test]
fn descriptions_hold_the_detail_the_second_sweep_points_at() {
    let held = [
        (
            descriptions::WRITE_SESSION,
            "passed through unchanged and does not exclude the peer",
        ),
        (descriptions::PROCESS_WAIVERS, "a deleted file's included"),
        (
            descriptions::PROCESS_WAIVERS,
            "a file the plan names counts as read",
        ),
        (
            descriptions::REWRITE_SPEC_LINKS,
            "no scenario tail is listed on that account",
        ),
        (
            descriptions::RESOLVE_ANCHOR,
            "takes precedence over anchor-target-unjudgeable",
        ),
        (descriptions::BRIEF_RE_READ, "`empty` returns none"),
        (
            descriptions::BRIEF_RE_READ,
            ".ductus/results/brief-re-read/{feature}/",
        ),
        (descriptions::READ_RE_READ, "as `unprescribed`"),
        (
            descriptions::READ_RE_READ,
            ".ductus/results/read-re-read/{feature}/",
        ),
        (
            descriptions::CHECK_PRESCRIPTIONS,
            "a checkout that converts line endings on disk compares alike",
        ),
        (
            descriptions::CHECK_PRESCRIPTIONS,
            "`{finding, edit, path, occurrences}`",
        ),
        (
            descriptions::CHECK_PRESCRIPTIONS,
            "a file the snapshot does not hold as text has none",
        ),
        (
            descriptions::CHECK_PRESCRIPTIONS,
            "by the tree-to-tree diff brief-re-read uses",
        ),
        (
            descriptions::CHECK_PRESCRIPTIONS,
            ".ductus/results/check-prescriptions/{feature}/",
        ),
        (
            descriptions::WRITE_REVIEW,
            "`ductus exec`, with no loop, never does",
        ),
        (
            descriptions::WRITE_REVIEW,
            "a waiver is then recorded `decided-by: rule`",
        ),
        (
            descriptions::WRITE_REVIEW,
            "a `ductus exec` review pass that judges an observation a broken contract",
        ),
        (
            descriptions::DERIVE_DEPENDENCIES,
            "that `staged` left unwritten",
        ),
        (
            descriptions::DERIVE_DEPENDENCIES,
            "the cycles sorted by least member",
        ),
        (
            descriptions::DERIVE_DEPENDENCIES,
            "a file with no frontmatter at all is not unparseable",
        ),
        (
            descriptions::DERIVE_REFERENCES,
            "a file with no frontmatter at all is not unparseable",
        ),
        (
            descriptions::DERIVE_REFERENCES,
            "only when `unparseable-count`, `unwritable-count` and `refused-count` are also zero",
        ),
        (
            descriptions::CHECK_ORPHANED_REFERENCES,
            "the latest in registry order winning",
        ),
        (
            descriptions::CHECK_ORPHANED_REFERENCES,
            "which the result does not distinguish",
        ),
        (
            descriptions::CHECK_COMMAND_FLAGS,
            "command files were examined and none holds a Flags table",
        ),
    ];
    for (description, detail) in held {
        assert!(description.contains(detail), "missing {detail}");
    }
}

/// 078's and 079's data models point at these for what a fix round's lists carry.
#[test]
fn descriptions_hold_the_fix_round_details_the_data_models_point_at() {
    let held = [
        (descriptions::READ_RE_READ, "stays in `findings` as one"),
        (
            descriptions::WRITE_REVIEW,
            "is the `excluded` list of that round's brief-re-read result",
        ),
    ];
    for (description, detail) in held {
        assert!(description.contains(detail), "missing {detail}");
    }
}

/// 067's data model points at `CHECK_ARTIFACTS` for its families' behavior rules (079 task 36).
#[test]
fn descriptions_hold_the_check_artifacts_details_067_points_at() {
    let held = [
        (descriptions::CHECK_ARTIFACTS, "data-model.md never)"),
        (
            descriptions::CHECK_ARTIFACTS,
            "when tasks.md exists: no two tasks carrying the same number",
        ),
        (
            descriptions::CHECK_ARTIFACTS,
            "a spec with no tasks.md has no mapping to evaluate",
        ),
        (
            descriptions::CHECK_ARTIFACTS,
            "records each unmapped scenario in `skipped` as `no-readable-state`",
        ),
        (
            descriptions::CHECK_ARTIFACTS,
            "a done spec with no review.md is exempt from the record checks, not from the unticked-criterion and unchecked-box ones",
        ),
        (
            descriptions::CHECK_ARTIFACTS,
            "a path no revision held is skipped `never-existed`",
        ),
        (descriptions::CHECK_ARTIFACTS, "skipped `not-a-live-claim`"),
        (
            descriptions::CHECK_ARTIFACTS,
            "its feature directory name or its number",
        ),
        (
            descriptions::CHECK_ARTIFACTS,
            "a table body row, a code span or a word holding a `/`",
        ),
        (
            descriptions::CHECK_ARTIFACTS,
            "run at every status and add nothing to `skipped` but a plan.md that exists and could not be read",
        ),
        (
            descriptions::CHECK_ARTIFACTS,
            "at every status, an unmapped scenario is a finding only when no revision of tasks.md ever named it",
        ),
        (
            descriptions::CHECK_ARTIFACTS,
            "which holds something outside comments",
        ),
    ];
    let missing: Vec<_> = held
        .iter()
        .filter(|(description, detail)| !description.contains(detail))
        .map(|(_, detail)| detail)
        .collect();
    assert!(missing.is_empty(), "missing {missing:?}");
}

/// 067's data model points at `RESOLVE_ANCHOR` for how a reference is classified and named (079 task 36).
#[test]
fn descriptions_hold_the_resolve_anchor_details_067_points_at() {
    let held = [
        (
            descriptions::RESOLVE_ANCHOR,
            "decided in this order, the first that applies winning",
        ),
        (
            descriptions::RESOLVE_ANCHOR,
            "begins with a heading of that source or of the citing file or names a marker",
        ),
        (
            descriptions::RESOLVE_ANCHOR,
            "maps to a readable source, so where that file is absent no reference is judged this way",
        ),
        (
            descriptions::RESOLVE_ANCHOR,
            "a backticked path, a markdown link target or a bare `name.md`",
        ),
        (
            descriptions::RESOLVE_ANCHOR,
            "names a file with no sections",
        ),
        (
            descriptions::RESOLVE_ANCHOR,
            "in the citing file and in a mapped source alike",
        ),
        (
            descriptions::RESOLVE_ANCHOR,
            "(`§Groundingx` names no `Grounding`)",
        ),
        (
            descriptions::RESOLVE_ANCHOR,
            "can be neither verified nor excluded and stays reported",
        ),
        (
            descriptions::RESOLVE_ANCHOR,
            "means every `§` reference the scan judges resolved",
        ),
    ];
    let missing: Vec<_> = held
        .iter()
        .filter(|(description, detail)| !description.contains(detail))
        .map(|(_, detail)| detail)
        .collect();
    assert!(missing.is_empty(), "missing {missing:?}");
}

/// 067's data model points at `CHECK_ORPHANED_REFERENCES` for what counts as a reference (079 task 36).
#[test]
fn descriptions_hold_the_orphaned_reference_details_067_points_at() {
    let held = [
        (
            descriptions::CHECK_ORPHANED_REFERENCES,
            "A reference is a managed root that starts a token",
        ),
        (
            descriptions::CHECK_ORPHANED_REFERENCES,
            "an `@` before it counts only at line start or after whitespace",
        ),
        (
            descriptions::CHECK_ORPHANED_REFERENCES,
            "`./` in .githooks/pre-commit, or `../` or a leading `/` in the spec root's system.md names the project root",
        ),
        (
            descriptions::CHECK_ORPHANED_REFERENCES,
            "any other prefix keeps it from being a reference, as does a `/` after `~` (not `~~`), `}`, `%`, `)` or a quote or backtick closing a variable",
        ),
        (
            descriptions::CHECK_ORPHANED_REFERENCES,
            "A candidate holding `*` or `NNN` is a pattern, one with a `..` segment leaves the project",
        ),
        (
            descriptions::CHECK_ORPHANED_REFERENCES,
            "names a git object, while a variable, a path or a link label before the colon still marks a working-tree reference",
        ),
        (
            descriptions::CHECK_ORPHANED_REFERENCES,
            "a path the project declares it ships to adopters, which only a framework checkout has",
        ),
    ];
    let missing: Vec<_> = held
        .iter()
        .filter(|(description, detail)| !description.contains(detail))
        .map(|(_, detail)| detail)
        .collect();
    assert!(missing.is_empty(), "missing {missing:?}");
}

/// 041's data model points at `APPEND_TASK`, `PRUNE_TASKS` and `CREATE_PLAN_ARTIFACTS` for the `next-task:` counter's rules (079 task 36; 041 task 32).
#[test]
fn descriptions_hold_the_next_task_details_041_points_at() {
    let held = [
        (
            descriptions::APPEND_TASK,
            "advances the counter to the assigned number plus one",
        ),
        (
            descriptions::APPEND_TASK,
            "the highest present is read over both task levels (`##` and `###`) by its digits (`11a` counts as 11)",
        ),
        (
            descriptions::APPEND_TASK,
            "or a highest number or counter of 4294967295, which no number or counter can follow, is a malformed-tasks error that writes nothing, unless the call matched an existing task first and returned without reading it",
        ),
        (
            descriptions::PRUNE_TASKS,
            "the highest number is read over both task levels by its digits (`11a` counts as 11)",
        ),
        (
            descriptions::PRUNE_TASKS,
            "a reduction that removes nothing writes none",
        ),
        (
            descriptions::PRUNE_TASKS,
            "the block is created above the file's content when it has none, an existing block gains or updates only the `next-task:` line",
        ),
        (
            descriptions::PRUNE_TASKS,
            "a block that never closes, a counter that is not a positive integer, or a highest task number of 4294967295, which no counter can follow, is a malformed-tasks error that writes nothing",
        ),
        (
            descriptions::CREATE_PLAN_ARTIFACTS,
            "raised past that file's highest task number and written in the template's own line ending",
        ),
        (
            descriptions::CREATE_PLAN_ARTIFACTS,
            "a file with no counter gains none, and one that is not UTF-8 or whose counter cannot be read, or a tasks template that is not UTF-8 when a counter is carried into it, refuses the call before anything is written",
        ),
        (
            descriptions::CREATE_PLAN_ARTIFACTS,
            "refuses the call with a changed-since-read error naming tasks.md, nothing written",
        ),
    ];
    let missing: Vec<_> = held
        .iter()
        .filter(|(description, detail)| !description.contains(detail))
        .map(|(_, detail)| detail)
        .collect();
    assert!(missing.is_empty(), "missing {missing:?}");
}

/// 066's data model points at `CHECK_REVIEW_GATE` for each check's rule (079 task 36).
#[test]
fn descriptions_hold_the_review_gate_details_066_points_at() {
    let held = [
        (
            descriptions::CHECK_REVIEW_GATE,
            "blocked as already-done, never passed, and only for the exact status done: an unrecognized status falls through to the checks",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "recursive over every .md file under it; violations are echoed in `violations`, and a lint that linted no file, or exited non-zero with no violation it could attribute, blocks too",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "under any heading and outside a fence or comment, the message naming the count and the first few",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "`not-re-read` above the count of round-waivers that carry a reason, counted as the record states them",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "so a hand-edited record with fewer waivers blocks whatever its other counts say",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "a waiver with a blank reason waives nothing",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "owing no review unless such a criterion stands (specs 066, 079 and 081)",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "an unticked acceptance criterion in spec.md, each named by its label or #index",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "the gate never blocks on reviewed-digest or on an advisory analyze finding",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "blocks as record-unreadable, an analysis.md as analyze-record-unreadable, never as not-reviewed or not-analyzed",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "blocks as not-reviewed when review.md is absent or its last-run is missing or null",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "and as must-violations when it carries blocking: true",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "not-analyzed (analysis.md absent, or last-run missing or null)",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "and as analyze-findings (blocking: true)",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "an analysis record with no unjudged-rules field blocks on nothing there",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "an unresolved open question in spec.md's ## Open Questions, counted by read-spec's parser, which no record, deferral or waiver releases (066 AC7)",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "A spec-body open-question block names spec.md and the count, and its guidance points at clarify's recovery path",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "names the count and the scenarios, and its guidance points at scenario-targeted clarify",
        ),
        (
            descriptions::CHECK_REVIEW_GATE,
            "sends the operator to analyze, which judges only those rules while the other verdicts are current",
        ),
    ];
    let missing: Vec<_> = held
        .iter()
        .filter(|(description, detail)| !description.contains(detail))
        .map(|(_, detail)| detail)
        .collect();
    assert!(missing.is_empty(), "missing {missing:?}");
}

/// Both primitives that attribute a commit state every way one is claimed: a spec
/// directory it touches, the box it checks in a claimant's `tasks.md`, and the
/// plan of the one spec below `done` listing a path, as the commit's own tree
/// holds the plans, the paths a fold below `done` brings by a staging plan or a
/// tag, and the paths a plan gave a spec `done` since, a spec `done` before a
/// commit no box marks and no tag names keeping its own directory, and the two
/// ties a tag breaks, read by the template the commit's own tree holds (spec 083,
/// AC17 to AC21 and AC24 to AC28).
#[test]
fn descriptions_state_every_way_a_commit_is_claimed() {
    let held = [
        (
            descriptions::COMPUTE_REVIEW_SCOPE,
            "each path its plan alone gave it as that commit's tree held the plans (spec 083, AC18), and of every commit whose tag named it, each path the tag gave it (AC28)",
        ),
        (
            descriptions::CHECK_UNREVIEWED_CODE,
            "the paths its plan alone or a commit's tag naming it gave included (spec 083, AC18 and AC28)",
        ),
        (
            descriptions::CHECK_UNREVIEWED_CODE,
            "a path a plan gave it while below done, as that commit's own tree held it, included (spec 083, AC19)",
        ),
        (
            descriptions::COMPUTE_REVIEW_SCOPE,
            "A commit belongs to each spec whose directory it touches (spec 083, AC20), and a commit touching no spec directory gives each path it changed that the plan of exactly one spec below done lists under Affected Files to that spec, the plan of a spec done then giving none (spec 083, AC17), the specs, their statuses and their plans read as the commit's own tree holds them, so a later plan edit moves none of its paths (AC19).",
        ),
        (
            descriptions::COMPUTE_REVIEW_SCOPE,
            "Its message is read only for its tag, and only where its tree leaves it open: the spec named by the first comma-separated piece of the text {spec} matches in its summary, by the [review] commit-tag template the commit's own tree holds, `{kind}({spec}){message}` when absent, none when that tree holds no directory of the spec, so a change to the key moves no earlier commit's paths (spec 083, AC24 and AC25)",
        ),
        (
            descriptions::COMPUTE_REVIEW_SCOPE,
            "of a commit several specs' directories claim that checks no box, when its tag names this spec, every path outside the other claimants' directories, whether or not its own directory claims the commit and whatever its status, and when it names another only those in this spec's directory (spec 083, AC26)",
        ),
        (
            descriptions::COMPUTE_REVIEW_SCOPE,
            "and when its tag names this spec each path no plan alone gives, whatever its status (spec 083, AC27)",
        ),
        (
            descriptions::COMPUTE_REVIEW_SCOPE,
            "of a commit several specs claim that checks no box and carries no tag, a spec done in the commit's parent only those in its own directory while a claimant below done there shares the commit, a spec the commit creates or whose status there cannot be read being below done, and each claimant below done those in its directory or its plan's Affected Files as the commit's own tree holds it and a path in no such plan outside the other specs' directories (spec 083, AC21)",
        ),
        (
            descriptions::COMPUTE_REVIEW_SCOPE,
            "of a commit several specs' directories claim that checks a box, a `- [ ]` line of a claimant's tasks.md becoming `- [x]`, in this spec's tasks.md, every path outside the other claimants' directories, and of one checking a box only in others' only those in this spec's directory (spec 083, AC20)",
        ),
        (
            descriptions::CHECK_UNREVIEWED_CODE,
            "by each spec whose directory it touches, a commit several specs' directories claim giving its code to each spec in whose tasks.md it checks a box (spec 083, AC20), checking none to the spec its tag names, a claimant or not and whatever its status (AC26), and with no tag a spec done in the commit's parent nothing outside its own directory while a claimant below done there shares the commit (AC21), and, for a commit touching no spec directory, path by path by the one spec below done whose plan alone lists the path under Affected Files, so a spec done then is given no such path (spec 083, AC17), and each other path by the spec its tag names, whatever its status, so one done reports it (AC27), as the commit's own tree holds the specs, their plans and its [review] commit-tag template, `{kind}({spec}){message}` when absent, so a later edit to any moves none (AC19 and AC25)",
        ),
    ];
    let missing: Vec<_> = held
        .iter()
        .filter(|(description, detail)| !description.contains(detail))
        .map(|(_, detail)| detail)
        .collect();
    assert!(missing.is_empty(), "missing {missing:?}");
}

/// The manifest names each primitive the server does not serve on a
/// `# cli-only:` line, which `/audit`'s Family 9 reads, and the set must be
/// `CLI_ONLY_PRIMITIVES` exactly.
#[test]
fn the_manifest_names_the_cli_only_primitives() {
    let manifest = fs::read_to_string(workspace_root().join("framework/runtime-tools.txt"))
        .expect("framework/runtime-tools.txt must exist (canonical manifest)");
    let named: std::collections::BTreeSet<&str> = manifest
        .lines()
        .filter_map(|l| l.strip_prefix("# cli-only:"))
        .map(str::trim)
        .collect();
    let expected: std::collections::BTreeSet<&str> = ductus::schema::registry::CLI_ONLY_PRIMITIVES
        .iter()
        .copied()
        .collect();
    assert_eq!(
        named, expected,
        "`# cli-only:` lines diverged from CLI_ONLY_PRIMITIVES"
    );
}

/// The handshake names this runtime, not the SDK it is built on. rmcp fills
/// `serverInfo` from its own build environment unless the server sets it, so
/// a host was told it was talking to `rmcp` at the SDK's version.
#[tokio::test]
async fn handshake_names_the_runtime_and_its_version() {
    let client = start_pair(fixture_repo()).await;
    let info = client
        .peer_info()
        .expect("the handshake recorded the server's info");
    let server = info
        .server_info
        .as_ref()
        .expect("the server reported its implementation");
    assert_eq!(server.name, "ductus");
    assert_eq!(server.version, env!("CARGO_PKG_VERSION"));
}

/// `schemars` stamps OpenAPI-style numeric `format` hints (`uint32`,
/// `uint64`, `uint8`, …) onto Rust integer/float fields. JSON Schema
/// defines no `format` for numeric types, so strict MCP clients (Ajv-based
/// validators) log `unknown format "uint32" ignored` for each one. The server strips
/// them at construction; assert none survive on any served tool schema.
#[tokio::test]
async fn no_tool_schema_carries_a_nonstandard_numeric_format() {
    fn collect_formats(value: &Value, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if let Some(Value::String(fmt)) = map.get("format") {
                    out.push(fmt.clone());
                }
                for child in map.values() {
                    collect_formats(child, out);
                }
            }
            Value::Array(items) => items.iter().for_each(|v| collect_formats(v, out)),
            _ => {}
        }
    }

    let is_numeric_format =
        |f: &str| f.starts_with("int") || f.starts_with("uint") || matches!(f, "float" | "double");

    let client = start_pair(fixture_repo()).await;
    let tools = client.list_tools(Option::default()).await.unwrap();

    for tool in &tools.tools {
        let mut formats = Vec::new();
        collect_formats(&Value::Object((*tool.input_schema).clone()), &mut formats);
        if let Some(output) = &tool.output_schema {
            collect_formats(&Value::Object((**output).clone()), &mut formats);
        }
        let offenders: Vec<&String> = formats.iter().filter(|f| is_numeric_format(f)).collect();
        assert!(
            offenders.is_empty(),
            "tool {} exposes non-standard numeric format(s): {offenders:?}",
            tool.name
        );
    }
}

#[tokio::test]
async fn read_spec_returns_structured_frontmatter() {
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(
        &client,
        "read-spec",
        json!({"feature": "001-basic", "include-body": false}),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["frontmatter"]["status"], "clarified");
    assert_eq!(obj["path"], "specs/001-basic/spec.md");
}

/// Task 65 (scenarios/mcp-arg-unknown-field-strictness.md), MCP surface: an
/// argument key outside the primitive's known field set — here the
/// `snake_case` misspelling `include_body` for the kebab `include-body` — is
/// rejected with an error naming the unknown field, rather than silently
/// dropped and run with that field's default. The exec-surface half of the
/// contract (the subprocess interpreter's superset-context binding stays
/// lenient) is asserted by
/// `interpreter::tests::exec_path_ignores_unknown_argument_key`.
#[tokio::test]
async fn mcp_surface_rejects_unknown_argument_field() {
    let client = start_pair(fixture_repo()).await;
    let args = json!({"feature": "001-basic", "include_body": false})
        .as_object()
        .cloned()
        .unwrap();
    let err = client
        .call_tool(CallToolRequestParams::new("read-spec".to_string()).with_arguments(args))
        .await
        .expect_err("a misspelled kebab field must be rejected, not silently dropped");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("include_body"),
        "rejection should name the unknown field, got: {rendered}"
    );
}

#[tokio::test]
async fn read_tasks_returns_task_list() {
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(&client, "read-tasks", json!({"feature": "001-basic"})).await;
    let obj = structured_object(&result);
    let tasks = obj["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 2);
    assert_eq!(tasks[0]["number"], "1");
}

#[tokio::test]
async fn validate_frontmatter_reports_clean_fixture() {
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(
        &client,
        "validate-frontmatter",
        json!({"path": "specs/001-basic/spec.md"}),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["clean"], true);
    assert_eq!(obj["findings"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn resolve_anchor_returns_references() {
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(
        &client,
        "resolve-anchor",
        json!({"path": "framework/constitution.md"}),
    )
    .await;
    let obj = structured_object(&result);
    let references = obj["references"].as_array().unwrap();
    assert!(
        references
            .iter()
            .any(|r| r["anchor"] == "runtime-boundary" && r["resolved"] == true),
        "{obj:?}"
    );
}

#[tokio::test]
async fn traverse_deps_returns_compatibility() {
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(
        &client,
        "traverse-deps",
        json!({"feature": "002-dependent"}),
    )
    .await;
    let obj = structured_object(&result);
    // A dependency is compatible only at `planned` or later, and the fixture's
    // 001-basic is `clarified`.
    assert_eq!(obj["compatible"], false, "{obj:?}");
    assert_eq!(obj["dependencies"][0]["feature"], "001-basic");
    assert_eq!(obj["dependencies"][0]["status"], "clarified");
    // Acyclic fixture must carry an empty `cycles` array — confirms the
    // schema field is wired through the MCP surface and stays empty when
    // the reachable subgraph has no SCCs.
    assert!(obj["cycles"].is_array());
    assert_eq!(obj["cycles"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn traverse_deps_surfaces_two_cycle_via_mcp() {
    // Parity coverage for spec 067's `traverse-deps-cycle-check` scenario:
    // the MCP surface (called by every slash command host) returns the same `cycles` payload the
    // primitive's unit tests produce. Asserts the end-to-end wiring from
    // the rmcp tool handler through to the response envelope.
    let tmp = tempfile::tempdir().unwrap();
    let specs = tmp.path().join("specs");
    fs::create_dir_all(&specs).unwrap();
    for (slug, dep) in [("200-a", "201-b"), ("201-b", "200-a")] {
        let dir = specs.join(slug);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("spec.md"),
            format!("---\nstatus: planned\ndependencies: [{dep}]\n---\n\n# {slug}\n"),
        )
        .unwrap();
    }

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "traverse-deps", json!({"feature": "200-a"})).await;
    let obj = structured_object(&result);
    assert_eq!(obj["compatible"], false, "cycle flips compatible to false");
    let cycles = obj["cycles"].as_array().expect("cycles array").clone();
    assert_eq!(cycles.len(), 1, "exactly one SCC for the two-node cycle");
    let slugs: Vec<String> = cycles[0]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert!(slugs.contains(&"200-a".to_string()));
    assert!(slugs.contains(&"201-b".to_string()));
}

#[tokio::test]
async fn check_rule_ids_returns_citations() {
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(
        &client,
        "check-rule-ids",
        json!({
            "path": "specs/001-basic/spec.md",
            "rule-files": ["framework/rules/security-backend.md"],
        }),
    )
    .await;
    let obj = structured_object(&result);
    let citations = obj["citations"].as_array().unwrap();
    assert!(
        citations
            .iter()
            .any(|c| c["rule-id"] == "BE-AUTHN-001" && c["found"] == true),
        "{obj:?}"
    );
}

#[tokio::test]
async fn resolve_feature_resolves_number_against_fixture() {
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(&client, "resolve-feature", json!({"identifier": "1"})).await;
    let obj = structured_object(&result);
    assert_eq!(obj["outcome"], "resolved");
    assert_eq!(obj["feature"], "001-basic");
    assert_eq!(obj["path"], "specs/001-basic");
    assert_eq!(obj["status"], "clarified");
}

#[tokio::test]
async fn resolve_feature_reports_not_found_as_domain_outcome() {
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(
        &client,
        "resolve-feature",
        json!({"identifier": "no-such-slug"}),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["outcome"], "not-found");
    assert_eq!(obj["candidates"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn check_artifacts_reports_the_fixture_s_one_open_question() {
    // 001-basic is `clarified` with a well-formed tasks.md and no scenarios,
    // and keeps one open question on purpose, for the parser tests that read
    // it: the one finding is spec-integrity's, a clarified spec holding a
    // question, and every other family passes.
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(&client, "check-artifacts", json!({"feature": "001-basic"})).await;
    let obj = structured_object(&result);
    assert_eq!(obj["clean"], false);
    assert_eq!(obj["status"], "clarified");
    let findings = obj["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0]["family"], "spec-integrity");
    assert_eq!(findings[0]["severity"], "blocking");
    assert_eq!(obj["path"], "specs/001-basic/spec.md");
}

#[tokio::test]
async fn check_artifacts_flags_planned_spec_missing_artifacts() {
    // 002-dependent is `planned` with no plan.md / tasks.md → two
    // blocking artifact-completeness findings.
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(
        &client,
        "check-artifacts",
        json!({"feature": "002-dependent"}),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["clean"], false);
    let findings = obj["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 2, "{findings:?}");
    for finding in findings {
        assert_eq!(finding["family"], "artifact-completeness");
        assert_eq!(finding["severity"], "blocking");
    }
}

#[tokio::test]
async fn gate_confirm_returns_prompt_payload_without_blocking() {
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(
        &client,
        "gate-confirm",
        json!({"gate": "plan-finalize-status", "prompt": "Advance status?"}),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["gate"], "plan-finalize-status");
    assert_eq!(obj["prompt"], "Advance status?");
    assert!(
        obj["request-id"].as_str().unwrap().starts_with("gate-"),
        "request-id present and prefixed"
    );
}

#[tokio::test]
async fn mark_task_against_scratch_copy_flips_checkbox() {
    let tmp = tempfile::tempdir().unwrap();
    common::copy_dir_recursive(&fixture_repo(), tmp.path());
    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "mark-task",
        json!({
            "feature": "001-basic",
            "task-number": "1",
            "subtask-index": 1,
            "checked": true,
        }),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["current"], true);
    let body = fs::read_to_string(tmp.path().join("specs/001-basic/tasks.md")).unwrap();
    assert!(body.contains("- [x] Subtask two — pending."));
}

#[tokio::test]
async fn mark_criterion_against_scratch_copy_flips_checkbox() {
    let tmp = tempfile::tempdir().unwrap();
    common::copy_dir_recursive(&fixture_repo(), tmp.path());
    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "mark-criterion",
        json!({
            "feature": "001-basic",
            "criterion-index": 0,
            "checked": true,
        }),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["current"], true);
    assert_eq!(obj["previous"], false);
}

/// Stage every change in the work tree and commit it on `HEAD`, with no
/// parent while `HEAD` is unborn.
fn commit_all(repo: &git2::Repository, message: &str) -> git2::Oid {
    let mut index = repo.index().unwrap();
    index
        .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
        .unwrap();
    index.write().unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
    let sig = git2::Signature::now("Test", "test@example.com").unwrap();
    let parent = repo.head().ok().map(|head| head.peel_to_commit().unwrap());
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
        .unwrap()
}

/// Build a tempdir copy of the fixture and `git init` + `git commit -m init`
/// against it so primitives that walk git history (`check-stuck`,
/// `derive-boundary`) have a real repo to operate on.
fn init_git_fixture() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    common::copy_dir_recursive(&fixture_repo(), tmp.path());
    let repo = git2::Repository::init(tmp.path()).unwrap();
    commit_all(&repo, "init");
    tmp
}

#[tokio::test]
async fn check_stuck_returns_commit_count() {
    // The spec's move into `in-progress`, then two commits on its `tasks.md`:
    // the count is those two, from the move on.
    let tmp = init_git_fixture();
    let repo = git2::Repository::open(tmp.path()).unwrap();
    let spec = tmp.path().join("specs/001-basic/spec.md");
    let body = fs::read_to_string(&spec).unwrap();
    fs::write(
        &spec,
        body.replace("status: clarified", "status: in-progress"),
    )
    .unwrap();
    let start = commit_all(&repo, "start");
    let tasks = tmp.path().join("specs/001-basic/tasks.md");
    for note in ["A note.", "Another note."] {
        let body = fs::read_to_string(&tasks).unwrap();
        fs::write(&tasks, format!("{body}\n{note}\n")).unwrap();
        commit_all(&repo, note);
    }
    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "check-stuck",
        json!({"feature": "001-basic", "threshold": 3}),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["commit-count"], 2, "{obj:?}");
    assert_eq!(obj["since-sha"], start.to_string());
    assert_eq!(obj["threshold"], 3);
}

#[tokio::test]
async fn derive_boundary_returns_diff_paths() {
    let tmp = init_git_fixture();
    let repo = git2::Repository::open(tmp.path()).unwrap();
    let init = repo.head().unwrap().target().unwrap();
    fs::write(tmp.path().join("NOTES.md"), "A later commit.\n").unwrap();
    let head = commit_all(&repo, "later");
    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "derive-boundary", json!({"feature": "001-basic"})).await;
    let obj = structured_object(&result);
    // The spec's directory and each path a commit changed since its first.
    assert_eq!(obj["boundary"], json!(["NOTES.md", "specs/001-basic/**"]));
    // The spec's first commit, not the head a later commit moved past it.
    assert_eq!(obj["first-commit"], init.to_string());
    assert_eq!(obj["current-head"], head.to_string());
}

/// `run-generator` hands any project file to `bash`, so the server does not
/// serve it (022 task 14): it is absent from `list_tools`, and a call to it
/// is refused rather than run.
#[cfg(unix)]
#[tokio::test]
async fn run_generator_is_not_an_mcp_tool() {
    let tmp = tempfile::tempdir().unwrap();
    let marker = tmp.path().join("ran");
    fs::write(
        tmp.path().join("gen.sh"),
        format!("touch '{}'\n", marker.display()),
    )
    .unwrap();
    let client = start_pair(tmp.path().to_path_buf()).await;
    let tools = client.list_tools(Option::default()).await.unwrap();
    assert!(
        !tools.tools.iter().any(|t| t.name == "run-generator"),
        "run-generator is served"
    );
    let args = json!({"script": "gen.sh"}).as_object().cloned().unwrap();
    let outcome = client
        .call_tool(CallToolRequestParams::new("run-generator".to_string()).with_arguments(args))
        .await;
    assert!(
        outcome.is_err() || outcome.as_ref().is_ok_and(|r| r.is_error == Some(true)),
        "a call to run-generator was not refused: {outcome:?}"
    );
    assert!(!marker.exists(), "the script ran");
}

#[tokio::test]
async fn lint_markdown_returns_violations_array() {
    // A copy with a vendored linter that reports one violation: the shared
    // fixture vendors none, so `lint-markdown` would fall back to `npx` and
    // download the tool (see `vendor_a_clean_markdownlint`).
    let tmp = tempfile::tempdir().unwrap();
    common::copy_dir_recursive(&fixture_repo(), tmp.path());
    vendor_markdownlint(
        tmp.path(),
        "echo 'specs/001-basic/spec.md:3 MD013/line-length Line length'\nexit 1",
        "@echo specs/001-basic/spec.md:3 MD013/line-length Line length\r\n@exit /b 1",
    );
    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "lint-markdown",
        json!({"paths": ["specs/001-basic/spec.md"], "fix": false}),
    )
    .await;
    let obj = structured_object(&result);
    let violations = obj["violations"].as_array().unwrap();
    assert_eq!(violations.len(), 1, "{obj:?}");
    assert_eq!(violations[0]["path"], "specs/001-basic/spec.md");
    assert_eq!(violations[0]["line"], 3);
    assert_eq!(violations[0]["rule"], "MD013");
    assert_eq!(obj["clean"], false);
    assert_eq!(obj["exit-code"], 1);
}

#[tokio::test]
async fn set_status_against_scratch_copy_updates_field() {
    let tmp = tempfile::tempdir().unwrap();
    common::copy_dir_recursive(&fixture_repo(), tmp.path());
    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "set-status",
        json!({
            "feature": "001-basic",
            "from": "clarified",
            "to": "planned",
        }),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["previous"], "clarified");
    assert_eq!(obj["current"], "planned");
}

// -- review-runtime-acceleration primitives (spec 022 scenario) --------------

#[tokio::test]
async fn discover_rule_files_selects_via_mcp() {
    // The shared fixture repo ships framework/rules/security-backend.md.
    let client = start_pair(fixture_repo()).await;
    let result = call_tool(&client, "discover-rule-files", json!({})).await;
    let obj = structured_object(&result);
    let selected: Vec<&str> = obj["selected"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        selected.iter().any(|s| s.contains("security-backend")),
        "expected security-backend.md in {selected:?}"
    );
    assert!(obj["notices"].is_array());
}

#[tokio::test]
async fn process_waivers_applies_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("spec.md"),
        "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
    )
    .unwrap();
    // Waivers live in `review.md`'s frontmatter (spec 057 task 5).
    fs::write(
        dir.join("review.md"),
        "---\nspec: 001-x\nlast-run: 2026-01-01T00:00:00Z\nblocking: false\nwaivers:\n  \
         - rule: SEC-BE-014\n    anchors:\n      - file: src/x.ts\n        site: handler\n        covers: 1\n    \
         reason: internal-only endpoint behind mTLS\n    \
         waived-at: 2026-01-01T00:00:00Z\n    waived-by: dev@example.com\n---\n\n# Review — 001-x\n",
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join("src")).unwrap();
    fs::write(tmp.path().join("src/x.ts"), "code\n").unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "process-waivers",
        json!({
            "feature": "001-x",
            "fired": [{"rule": "SEC-BE-014", "file": "src/x.ts", "site": "handler", "line-range": "3-9"}],
        }),
    )
    .await;
    let obj = structured_object(&result);
    let applied = obj["applied"].as_array().unwrap();
    assert_eq!(applied.len(), 1);
    assert_eq!(applied[0]["rule"], "SEC-BE-014");
    assert_eq!(
        obj["expired"].as_array().unwrap().as_slice(),
        [] as [Value; 0]
    );
}

/// `process-waivers` past the read size over MCP: its five lists reach the host through
/// the file `lists-file` names, with each count inline in both forms (BE-PAYLOAD-001).
#[tokio::test]
async fn process_waivers_past_the_read_size_reaches_the_host_through_its_list_file_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("spec.md"),
        "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
    )
    .unwrap();
    fs::write(
        dir.join("review.md"),
        "---\nspec: 001-x\nlast-run: 2026-01-01T00:00:00Z\nblocking: false\nwaivers:\n  \
         - rule: SEC-BE-014\n    anchors:\n      - file: src/x.ts\n        site: handler\n        covers: 1\n    \
         reason: internal-only endpoint behind mTLS\n    \
         waived-at: 2026-01-01T00:00:00Z\n    waived-by: dev@example.com\n---\n\n# Review — 001-x\n",
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join("src")).unwrap();
    fs::write(tmp.path().join("src/x.ts"), "code\n").unwrap();
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    fs::write(
        tmp.path().join(".ductus/config.toml"),
        "[artifacts]\nread-size-bytes = 10\n",
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "process-waivers",
        json!({
            "feature": "001-x",
            "fired": [{"rule": "SEC-BE-014", "file": "src/x.ts", "site": "handler", "line-range": "3-9"}],
        }),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["form"], "file");
    assert_eq!(obj["applied-count"], 1);
    assert_eq!(obj["expired-count"], 0);
    for list in ["applied", "expired", "retained", "dropped", "notices"] {
        assert!(obj.get(list).is_none(), "{list} is in the file");
    }
    let listed: Value = serde_json::from_str(
        &fs::read_to_string(tmp.path().join(obj["lists-file"].as_str().unwrap())).unwrap(),
    )
    .unwrap();
    assert_eq!(listed["applied"][0]["rule"], "SEC-BE-014");
    assert_eq!(listed["applied"][0]["file"], "src/x.ts");
    assert_eq!(listed["expired"], json!([]));
    assert_eq!(listed["dropped"], json!([]));
}

/// `process-decisions` answers over MCP with the kebab-case wire names the
/// commands read: `record`, `fired`, `restricted` in, and `matched` /
/// `lapsed` / `expired` / `retained` / `notices` out, each decision carrying
/// its `key`, `outcome`, and companion (specs 058 and 076).
#[tokio::test]
async fn process_decisions_classifies_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("spec.md"),
        "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
    )
    .unwrap();
    fs::write(
        dir.join("analysis.md"),
        "---\nspec: 001-x\nlast-run: 2026-09-25T00:00:00Z\ndecisions:\n  \
         - key: \"grounding — cites a missing path\"\n    outcome: deferred\n    \
         target: specs/001-x/tasks.md\n    decided-at: 2026-09-25T00:00:00Z\n    \
         decided-by: dev@example.com\n  \
         - key: \"applicable-rules — BE-AUTHN-001 does not fire\"\n    outcome: waived\n    \
         reason: cited for a future endpoint\n    decided-at: 2026-09-25T00:00:00Z\n    \
         decided-by: dev@example.com\n---\n\n# Analysis — 001-x\n",
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "process-decisions",
        json!({
            "feature": "001-x",
            "record": "analysis",
            "fired": ["grounding — cites a missing path"],
            "restricted": false,
        }),
    )
    .await;
    let obj = structured_object(&result);
    let matched = obj["matched"].as_array().unwrap();
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0]["key"], "grounding — cites a missing path");
    assert_eq!(matched[0]["outcome"], "deferred");
    assert_eq!(matched[0]["target"], "specs/001-x/tasks.md");
    assert_eq!(
        obj["lapsed"].as_array().unwrap().as_slice(),
        [] as [Value; 0],
        "a deferral to work still in progress is matched, not lapsed"
    );
    let expired = obj["expired"].as_array().unwrap();
    assert_eq!(expired.len(), 1);
    assert_eq!(expired[0]["outcome"], "waived");
    assert_eq!(expired[0]["reason"], "cited for a future endpoint");
    assert_eq!(
        obj["retained"].as_array().unwrap().as_slice(),
        [] as [Value; 0]
    );
    assert_ne!(
        obj["notices"].as_array().unwrap().as_slice(),
        [] as [Value; 0]
    );
}

#[tokio::test]
async fn compute_review_scope_returns_structured_scope_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = git2::Repository::init(tmp.path()).unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("spec.md"),
        "---\nstatus: planned\ndependencies: []\n---\n\n# x\n",
    )
    .unwrap();
    commit_all(&repo, "init");

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "compute-review-scope", json!({"feature": "001-x"})).await;
    let obj = structured_object(&result);
    // Never reached in-progress → empty diff-base and scope, but the wire
    // returns the structured shape.
    assert!(obj["diff-base"].is_string());
    assert!(obj["scope"].is_array());
    assert_eq!(obj["form"], "inline");
    assert!(
        obj.get("captured-issues").is_none(),
        "the inbox window left this result (spec 058)"
    );
}

/// The `[artifacts] read-size-bytes` the bounded tests set: small enough that
/// [`PATHS`] paths pass it inline, large enough for the file form. The
/// largest file form here is `compute-review-scope`'s on a first review, 533
/// bytes since it carries its window's commit counts (spec 083), `ownership`
/// (spec 086), `owed-at` (spec 084), and `installed-path-count` and
/// `exempt-paths-count` (spec 081).
const SMALL_READ_SIZE: usize = 550;

/// How many source files and sibling scenarios [`over_the_read_size`] writes
/// for the two scope tests: enough that their lists pass [`SMALL_READ_SIZE`].
const PATHS: usize = 16;

/// A repository whose `001-x` went in progress and then gained `n` source
/// files, and whose sibling `002-y` gained `n` scenarios, with `[artifacts]
/// read-size-bytes` set to [`SMALL_READ_SIZE`] (066 scenario
/// `scope-results-have-a-bounded-size`).
fn over_the_read_size(n: usize) -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let repo = git2::Repository::init(tmp.path()).unwrap();
    let commit = |message: &str| {
        commit_all(&repo, message);
    };
    let write = |rel: &str, body: &str| {
        let path = tmp.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    };
    let spec = |status: &str| format!("---\nstatus: {status}\ndependencies: []\n---\n\n# X\n");
    write("specs/001-x/spec.md", &spec("planned"));
    write("specs/002-y/spec.md", &spec("planned"));
    commit("plan");
    write("specs/001-x/spec.md", &spec("in-progress"));
    write("specs/001-x/tasks.md", "- [ ] work\n");
    commit("begin");
    for i in 0..n {
        write(&format!("src/f{i}.rs"), &format!("fn f{i}() {{}}\n"));
        write(&format!("specs/002-y/scenarios/s{i}.md"), "x\n");
    }
    // The work touches 002-y's directory too, and checks 001-x's box, so 001-x
    // takes every path outside 002-y's directory (spec 083, AC20).
    write("specs/001-x/tasks.md", "- [x] work\n");
    commit("feat(001): work");
    write(
        ".ductus/config.toml",
        &format!("[artifacts]\nread-size-bytes = {SMALL_READ_SIZE}\n"),
    );
    tmp
}

/// The lists in the file a file-form result names, after checking the
/// result itself is within the read size and carries `inline_keys` nowhere.
fn lists_in_file(
    tmp: &tempfile::TempDir,
    obj: &serde_json::Map<String, Value>,
    read_size: usize,
    inline_keys: &[&str],
) -> Value {
    assert_eq!(obj["form"], "file", "the result stayed inline: {obj:?}");
    for key in inline_keys {
        assert!(obj.get(*key).is_none(), "`{key}` was inline: {obj:?}");
    }
    let size = serde_json::to_vec(obj).unwrap().len();
    assert!(size <= read_size, "{size} bytes: {obj:?}");
    let file = obj["lists-file"].as_str().expect("a lists-file path");
    serde_json::from_str(&fs::read_to_string(tmp.path().join(file)).unwrap()).unwrap()
}

/// On the MCP path a scope past the read size reaches the host whole: the
/// result is within the bound, its window's commit counts stay inline (spec
/// 083), and the file it names holds every in-scope path (066 scenario
/// `scope-results-have-a-bounded-size`).
#[tokio::test]
async fn a_scope_past_the_read_size_reaches_the_host_through_its_list_file_via_mcp() {
    let tmp = over_the_read_size(PATHS);
    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "compute-review-scope", json!({"feature": "001-x"})).await;
    let obj = structured_object(&result);
    let lists = lists_in_file(
        &tmp,
        obj,
        SMALL_READ_SIZE,
        &["scope", "modified-since", "plan-affected"],
    );
    // `begin` touches 001-x's directory and `feat(001): work` checks its box.
    assert_eq!(obj["commits-examined"], 2, "{obj:?}");
    assert_eq!(obj["commits-unclaimed"], 0, "{obj:?}");
    let scope = lists["scope"].as_array().unwrap();
    assert_eq!(obj["scope-count"], scope.len());
    assert_eq!(
        obj["modified-since-count"],
        lists["modified-since"].as_array().unwrap().len()
    );
    for i in 0..PATHS {
        let path = json!(format!("src/f{i}.rs"));
        assert!(scope.contains(&path), "{path} missing: {scope:?}");
    }
}

/// On the MCP path a cross-spec surface past the read size reaches the host
/// whole: the result is within the bound, and the file it names holds every
/// sibling path (066 scenario `scope-results-have-a-bounded-size`).
#[tokio::test]
async fn a_cross_spec_surface_past_the_read_size_reaches_the_host_through_its_list_file_via_mcp() {
    let tmp = over_the_read_size(PATHS);
    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "diff-cross-spec", json!({"feature": "001-x"})).await;
    let obj = structured_object(&result);
    let lists = lists_in_file(&tmp, obj, SMALL_READ_SIZE, &["cross-spec-paths"]);
    // `002-y/spec.md` is in 001-x's first commit, so it is not a change.
    let mut expected: Vec<String> = (0..PATHS)
        .map(|i| format!("specs/002-y/scenarios/s{i}.md"))
        .collect();
    expected.sort();
    assert_eq!(lists["cross-spec-paths"], json!(expected));
    assert_eq!(obj["cross-spec-count"], expected.len());
}

/// On the MCP path a classification past the read size reaches the host
/// whole: the result is within the bound, its counts are inline, and the file
/// it names holds every expired decision the host passes to the writer and
/// every notice it emits (066 scenario
/// `process-decisions-results-have-a-bounded-size`).
#[tokio::test]
async fn a_decisions_result_past_the_read_size_reaches_the_host_through_its_list_file_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("spec.md"),
        "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
    )
    .unwrap();
    let decisions = (0..12)
        .map(|i| {
            format!(
                "  - key: \"grounding — finding {i}\"\n    outcome: waived\n    \
                 reason: noise\n    decided-at: 2026-09-25T00:00:00Z\n    \
                 decided-by: dev@example.com\n"
            )
        })
        .collect::<Vec<_>>()
        .concat();
    fs::write(
        dir.join("analysis.md"),
        format!("---\nspec: 001-x\ndecisions:\n{decisions}---\n\n# Analysis — 001-x\n"),
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    fs::write(
        tmp.path().join(".ductus/config.toml"),
        format!("[artifacts]\nread-size-bytes = {SMALL_READ_SIZE}\n"),
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "process-decisions",
        json!({"feature": "001-x", "record": "analysis", "fired": [], "restricted": false}),
    )
    .await;
    let obj = structured_object(&result);
    let lists = lists_in_file(
        &tmp,
        obj,
        SMALL_READ_SIZE,
        &["matched", "expired", "retained", "lapsed", "notices"],
    );
    let expired: Vec<&str> = lists["expired"]
        .as_array()
        .unwrap()
        .iter()
        .map(|decision| decision["key"].as_str().unwrap())
        .collect();
    let expected: Vec<String> = (0..12)
        .map(|i| format!("grounding — finding {i}"))
        .collect();
    assert_eq!(expired, expected);
    assert_eq!(obj["expired-count"], 12);
    assert_eq!(obj["notices-count"], 12);
    assert_eq!(lists["notices"].as_array().unwrap().len(), 12);
    for key in ["matched", "retained", "lapsed"] {
        assert_eq!(lists[key], json!([]), "{key}");
        assert_eq!(obj[format!("{key}-count").as_str()], 0, "{key}");
    }
}

/// `check-departures` past the read size over MCP: the entries, findings and
/// unexamined lists reach the host through the file `lists-file` names, with
/// `form` and each count inline (BE-PAYLOAD-001).
#[tokio::test]
async fn a_departures_result_past_the_read_size_reaches_the_host_through_its_list_file_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    let entries = (0..6)
        .map(|i| format!("- departs: `DM-NONE-00{i}`\n  - reason: because\n"))
        .collect::<Vec<_>>()
        .concat();
    fs::write(
        dir.join("spec.md"),
        format!(
            "---\nstatus: draft\ndependencies: []\n---\n\n# x\n\n## Applicable Rules\n\n{entries}"
        ),
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    fs::write(
        tmp.path().join(".ductus/config.toml"),
        format!("[artifacts]\nread-size-bytes = {SMALL_READ_SIZE}\n"),
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "check-departures", json!({"feature": "001-x"})).await;
    let obj = structured_object(&result);
    assert_eq!(obj["form"], "file");
    for key in ["entries", "findings", "unexamined"] {
        assert!(obj.get(key).is_none(), "{key}");
    }
    let lists = lists_in_file(
        &tmp,
        obj,
        SMALL_READ_SIZE,
        &["entries", "findings", "unexamined"],
    );
    assert_eq!(obj["entries-count"], 6);
    assert_eq!(lists["entries"].as_array().unwrap().len(), 6);
    // No rule file is loaded, so each entry's rule is unexamined, no finding.
    assert_eq!(obj["findings-count"], 0);
    assert_eq!(lists["findings"], json!([]));
    assert_eq!(obj["unexamined-count"], 6);
    assert_eq!(lists["unexamined"].as_array().unwrap().len(), 6);
}

/// `check-artifact-size` past the read size over MCP: `oversized`, `skipped`
/// and `notices` reach the host through the file `lists-file` names, with
/// `form` and each count inline, and the result within the bound
/// (spec 063, BE-PAYLOAD-001).
#[cfg(unix)]
#[tokio::test]
async fn an_artifact_size_result_past_the_read_size_reaches_the_host_through_its_list_file_via_mcp()
{
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(dir.join("scenarios")).unwrap();
    fs::write(
        dir.join("spec.md"),
        "---\nstatus: draft\ndependencies: []\n---\n\n# x\n",
    )
    .unwrap();
    // Six scenarios over the read size, one that cannot be opened, and an
    // unknown `[artifacts]` key: every list is non-empty.
    for i in 0..6 {
        fs::write(
            dir.join(format!("scenarios/s{i}.md")),
            "x".repeat(SMALL_READ_SIZE + 1),
        )
        .unwrap();
    }
    std::os::unix::fs::symlink(dir.join("gone.md"), dir.join("scenarios/z.md")).unwrap();
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    fs::write(
        tmp.path().join(".ductus/config.toml"),
        format!("[artifacts]\nread-size-bytes = {SMALL_READ_SIZE}\nread-size-byte = 1\n"),
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "check-artifact-size", json!({"feature": "001-x"})).await;
    let obj = structured_object(&result);
    let lists = lists_in_file(
        &tmp,
        obj,
        SMALL_READ_SIZE,
        &["oversized", "skipped", "notices"],
    );
    assert_eq!(obj["oversized-count"], 6);
    assert_eq!(lists["oversized"].as_array().unwrap().len(), 6);
    assert_eq!(lists["oversized"][0]["kind"], "scenario");
    assert_eq!(obj["skipped-count"], 1);
    assert_eq!(
        lists["skipped"][0]["path"], "specs/001-x/scenarios/z.md",
        "{lists}"
    );
    assert_eq!(obj["notices-count"], 1);
    assert_eq!(lists["notices"].as_array().unwrap().len(), 1);
}

/// Vendor a `markdownlint-cli2` that reports three violations and exits 1, so
/// a lint, and the review gate's lint check, return a list to move.
fn vendor_a_violating_markdownlint(root: &Path) {
    use common::corpus::slug;
    let bin = root.join("node_modules").join(".bin");
    fs::create_dir_all(&bin).unwrap();
    let lines = [
        format!(
            "specs/{}/spec.md:1 MD041/first-line-heading First line in a file should be a top-level heading",
            slug(1)
        ),
        format!(
            "specs/{}/tasks.md:2 MD012/no-multiple-blanks Multiple consecutive blank lines",
            slug(1)
        ),
        format!(
            "specs/{}/spec.md:3 MD009/no-trailing-spaces Trailing spaces",
            slug(2)
        ),
    ];
    #[cfg(windows)]
    {
        let mut body = String::new();
        for line in &lines {
            body.push_str("@echo ");
            body.push_str(line);
            body.push_str("\r\n");
        }
        fs::write(
            bin.join("markdownlint-cli2.cmd"),
            format!("{body}@exit /b 1\r\n"),
        )
        .unwrap();
    }
    #[cfg(unix)]
    {
        let mut body = String::new();
        for line in &lines {
            body.push_str("echo '");
            body.push_str(line);
            body.push_str("'\n");
        }
        write_script(
            &bin.join("markdownlint-cli2"),
            &format!("#!/bin/sh\n{body}exit 1\n"),
        );
    }
}

/// AC7's population (spec 080): each primitive `research.md` measures as
/// growing with the corpus, with the arguments it is called with on the
/// generated corpus and the lists its file form moves. A primitive with an
/// argument mode that grows is a row per mode. `derive-references`, which
/// 080 measured only on a corpus holding no reference, joins from spec 067's
/// task 32 (scenario `derive-references-results-are-bounded`).
fn bounded_members() -> Vec<(&'static str, Value, &'static [&'static str])> {
    use common::corpus::{SUBJECT, slug};
    let feature = json!({ "feature": SUBJECT });
    vec![
        (
            "read-spec",
            json!({ "feature": SUBJECT, "include-body": true }),
            &[
                "sections",
                "acceptance-criteria",
                "open-questions",
                "scenario-open-questions",
                "scenario-files-unreadable",
            ],
        ),
        ("read-tasks", feature.clone(), &["tasks"]),
        (
            "read-section",
            json!({ "path": format!("specs/{SUBJECT}/spec.md"), "headings": ["Acceptance Criteria"] }),
            &["sections"],
        ),
        ("derive-boundary", feature.clone(), &["boundary"]),
        (
            "lint-markdown",
            json!({ "paths": ["specs"] }),
            &["violations"],
        ),
        ("prune-tasks", feature.clone(), &["sections"]),
        (
            "prune-tasks",
            json!({ "all": true }),
            &["features", "skipped"],
        ),
        (
            "prune-plan",
            json!({ "all": true }),
            &["features", "skipped"],
        ),
        ("dashboard", json!({}), &["specs", "tags-union"]),
        (
            "check-review-gate",
            feature.clone(),
            &["violations", "cross-spec-impact"],
        ),
        ("check-artifacts", feature, &["findings", "skipped"]),
        (
            "check-corpus-links",
            json!({}),
            &["broken", "examined", "skipped"],
        ),
        (
            "check-corpus-links",
            json!({ "scope": "repository" }),
            &["broken", "examined", "skipped"],
        ),
        ("check-unfolded-specs", json!({}), &["unfolded"]),
        (
            "rewrite-spec-links",
            json!({ "from": slug(2), "to": SUBJECT }),
            &["rewritten", "refused", "skipped", "kept-tails", "mentions"],
        ),
        (
            "derive-dependencies",
            json!({}),
            &[
                "updated",
                "unwritten",
                "untracked-skipped",
                "absent",
                "cycles",
                "unparseable",
            ],
        ),
        (
            "derive-references",
            json!({}),
            &[
                "updated",
                "unwritten",
                "untracked-skipped",
                "absent",
                "unparseable",
            ],
        ),
        (
            "derive-routing-candidates",
            json!({ "description": "handle a corpus case" }),
            &["candidates"],
        ),
        (
            "traverse-deps",
            json!({ "feature": slug(4) }),
            &["dependencies", "cycles"],
        ),
    ]
}

/// Drift spec 3's frontmatter from its body, which still links spec 2, so
/// `derive-dependencies` has a drifted spec to list.
fn drift_one_spec(root: &Path) {
    use common::corpus::slug;
    let path = root.join("specs").join(slug(3)).join("spec.md");
    let text = fs::read_to_string(&path).unwrap();
    let drifted = text.replace(&format!("dependencies: [{}]", slug(2)), "dependencies: []");
    assert_ne!(drifted, text, "spec 3 declared its dependency");
    fs::write(path, drifted).unwrap();
}

/// Give spec 4 a cross-service link its frontmatter does not record, so
/// `derive-references` has a drifted spec to list.
fn refer_from_one_spec(root: &Path) {
    use common::corpus::slug;
    let path = root.join("specs").join(slug(4)).join("spec.md");
    let mut text = fs::read_to_string(&path).unwrap();
    assert!(!text.contains("references:"), "spec 4 records no reference");
    text.push_str(
        "\nSee [the API](https://github.com/acme/api/blob/main/specs/003-user/spec.md).\n",
    );
    fs::write(path, text).unwrap();
}

/// `name` called with `args` over MCP on a fresh copy of `template`, with
/// `[artifacts] read-size-bytes` set to `read_size` when given: the result,
/// and the copy it ran on, which holds any list file it wrote.
async fn call_on_a_copy(
    template: &Path,
    name: &str,
    args: &Value,
    read_size: Option<usize>,
) -> (serde_json::Map<String, Value>, tempfile::TempDir) {
    let copy = tempfile::tempdir().unwrap();
    common::copy_dir_recursive(template, copy.path());
    if let Some(bytes) = read_size {
        fs::write(
            copy.path().join(".ductus/config.toml"),
            format!("[project]\nname = \"corpus\"\n\n[artifacts]\nread-size-bytes = {bytes}\n"),
        )
        .unwrap();
    }
    let client = start_pair(copy.path().to_path_buf()).await;
    let result = call_tool(&client, name, args.clone()).await;
    assert_ne!(result.is_error, Some(true), "{name} {args}: {result:?}");
    (structured_object(&result).clone(), copy)
}

/// Spec 080, AC7: every primitive whose result grows with the corpus bounds
/// it. Each member is called on a generated corpus twice, on fresh copies:
/// at the default read size its lists are inline; past its bound, at a read
/// size of one byte, they are absent, each count still matches, and the file
/// `lists-file` names holds every list exactly as the inline call returned
/// it. A list the inline form leaves out when empty
/// is an empty list. At least one list a member moves is non-empty, so a
/// member that moved nothing could not pass.
#[tokio::test]
async fn every_result_that_grows_with_the_corpus_moves_its_lists_past_the_read_size_via_mcp() {
    let template = tempfile::tempdir().unwrap();
    common::corpus::generate(template.path(), &common::corpus::SMALL);
    vendor_a_violating_markdownlint(template.path());
    drift_one_spec(template.path());
    refer_from_one_spec(template.path());
    for (name, args, lists) in bounded_members() {
        let (inline, _) = call_on_a_copy(template.path(), name, &args, None).await;
        assert_eq!(inline["form"], "inline", "{name} {args}: {inline:?}");
        let (bounded, copy) = call_on_a_copy(template.path(), name, &args, Some(1)).await;
        assert_eq!(bounded["form"], "file", "{name} {args}: {bounded:?}");
        let file = bounded["lists-file"].as_str().expect("a lists-file path");
        assert!(
            file.starts_with(&format!(".ductus/results/{name}/")),
            "{name}: {file}"
        );
        let moved: Value =
            serde_json::from_str(&fs::read_to_string(copy.path().join(file)).unwrap()).unwrap();
        let mut entries = 0;
        for key in lists {
            assert!(bounded.get(*key).is_none(), "{name}: `{key}` stayed inline");
            let whole = inline.get(*key).cloned().unwrap_or_else(|| json!([]));
            assert_eq!(moved[*key], whole, "{name} {args}: `{key}`");
            let len = whole.as_array().map_or(0, Vec::len);
            let count = format!("{key}-count");
            assert_eq!(inline[count.as_str()], len, "{name}: inline `{count}`");
            assert_eq!(bounded[count.as_str()], len, "{name}: file `{count}`");
            entries += len;
        }
        assert!(entries > 0, "{name} {args}: every moved list was empty");
    }
}

/// `check-review-gate`'s per-entry `cross-spec-impact`, a field 0.48.0 added
/// to a primitive **result**, crosses the MCP wire.
///
/// It was verified through the CLI and through unit tests, both of which
/// share the serde path this exercises — so this is not a second
/// serialization. What it pins is the MCP surface specifically: a result type
/// that fails to serve (a `JsonSchema` derive that will not generate, a field
/// the wrapper drops) would be invisible to every other test, and the
/// CLI and MCP surfaces are supposed to reach the same result.
///
/// 0.48.0 added two more, the `inbox-standing` fields on `diff-cross-spec`
/// and `write-review`; spec 058 removed both, and the standing inbox count now
/// crosses the wire on `dashboard`, asserted below.
///
/// The gate lints the feature directory before it reaches the cross-spec
/// check, so the fixture vendors a linter that exits clean. Without one the
/// gate falls back to `npx`, which downloads `markdownlint-cli2` into a bare
/// tempdir: on Windows that download failed twice in CI (2026-09-15 and
/// 2026-09-30), and the gate answered `markdown-lint` before the check this
/// test is about.
#[tokio::test]
async fn the_cross_spec_impact_gate_reports_per_entry_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    vendor_a_clean_markdownlint(tmp.path());
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("spec.md"),
        "---\nstatus: in-progress\ndependencies: []\ncross-spec-impact: [002-y]\n---\n\n# x\n",
    )
    .unwrap();
    let sibling = tmp.path().join("specs/002-y");
    fs::create_dir_all(&sibling).unwrap();
    fs::write(
        sibling.join("spec.md"),
        "---\nstatus: done\ndependencies: []\n---\n\n# y\n",
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "check-review-gate", json!({ "feature": "001-x" })).await;
    let obj = structured_object(&result);

    assert_eq!(obj["passed"], false);
    assert_eq!(obj["blocked-by"], "undischarged-cross-spec-impact");
    let entries = obj["cross-spec-impact"].as_array().expect("per-entry list");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["spec"], "002-y");
    assert_eq!(entries[0]["state"], "undischarged");
}

#[tokio::test]
async fn dashboard_reports_the_standing_inbox_via_mcp() {
    // A committed fixture, so the inbox written afterwards has no blame.
    let tmp = init_git_fixture();
    fs::write(
        tmp.path().join("specs/inbox.md"),
        "# Inbox\n\n- one outstanding item\n- and another\n",
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "dashboard", json!({})).await;
    let standing = &structured_object(&result)["inbox-standing"];

    assert_eq!(standing["state"], "outstanding");
    assert_eq!(standing["outstanding"], 2);
    assert_eq!(standing["path"], "specs/inbox.md");
    // The inbox was written after the fixture's only commit, so blame can say
    // nothing about it: the age is absent rather than defaulted to today,
    // which is the distinction the row exists to preserve.
    assert!(standing.get("oldest").is_none(), "{standing:?}");
}

/// A registered source's `description` reaches the record it is reported from,
/// including on a **skipped** entry — the case where the document is missing
/// and the description is the only thing naming what was lost.
#[tokio::test]
async fn resolve_constitutions_carries_the_description_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    fs::write(
        tmp.path().join(".ductus/config.toml"),
        "[constitutions.acme]\nrepo = \"https://example.test/g\"\npath = \"nowhere\"\n\
         description = \"Acme platform engineering rules\"\n",
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(&client, "resolve-constitutions", json!({})).await;
    let obj = structured_object(&result);

    let skipped = obj["skipped"].as_array().expect("skipped list");
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0]["alias"], "acme");
    assert_eq!(skipped[0]["description"], "Acme platform engineering rules");
    assert_eq!(skipped[0]["outcome"], "not-checked-out");
}

/// `examined` and `scope` cross the MCP wire, and an unstated claim stays
/// **absent** rather than arriving as a zero.
///
/// Pinned here for the reason the 0.48.0 fields were: the review parity golden
/// captures only a progress line for `write-review`, never its result, so a
/// field the wrapper dropped would be invisible to every other test. The
/// distinction this asserts is the whole point of the field — a record that
/// never made the claim and one that made it and it was empty are different
/// facts, and collapsing them would make an unread scope indistinguishable
/// from a read one.
#[tokio::test]
async fn write_review_reports_examined_against_a_derived_scope_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("spec.md"),
        "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let base = json!({
        "feature": "001-x",
        "reviewed-at": "2026-09-13T00:00:00Z",
        "reviewed-against": "abc1234",
        "diff-base": "",
    });

    // Unstated: absent on the wire and absent from the record.
    let result = call_tool(&client, "write-review", base.clone()).await;
    let obj = structured_object(&result);
    assert!(obj["examined"].is_null(), "{obj:?}");
    assert!(
        obj["scope"].is_number(),
        "scope is always computed: {obj:?}"
    );
    let report = fs::read_to_string(tmp.path().join("specs/001-x/review.md")).unwrap();
    assert!(!report.contains("examined:"), "{report}");

    // Stated: echoed on the wire and written to the record — which has one
    // home now (spec 057), so the spec must not carry a second copy.
    let mut stated = base;
    stated["examined"] = json!(4);
    let result = call_tool(&client, "write-review", stated).await;
    let obj = structured_object(&result);
    assert_eq!(obj["examined"], 4);
    let report = fs::read_to_string(tmp.path().join("specs/001-x/review.md")).unwrap();
    assert!(report.contains("examined: 4"), "{report}");
    let spec = fs::read_to_string(tmp.path().join("specs/001-x/spec.md")).unwrap();
    assert!(!spec.contains("examined:"), "{spec}");
}

/// The read size the `write-review` bounded test sets: past it twelve
/// malformed entries pass inline, and the file form's fixed fields fit (608
/// bytes as the CLI prints that file form, measured 2026-11-24).
const REVIEW_READ_SIZE: usize = 700;

/// `write-review` past the read size over MCP: `malformed-departures` reaches
/// the host through the file `lists-file` names, beside `superseded-deferrals`
/// and `analyze-stale-paths`, with each count inline (BE-PAYLOAD-001).
#[tokio::test]
async fn a_review_result_past_the_read_size_reaches_the_host_through_its_list_file_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    // An entry with no `reason:` is malformed and derives no waiver.
    let entries = (0..12)
        .map(|i| format!("- departs: `DM-NONE-0{i:02}`\n"))
        .collect::<Vec<_>>()
        .concat();
    fs::write(
        dir.join("spec.md"),
        format!(
            "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n\n## Applicable Rules\n\n{entries}"
        ),
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    fs::write(
        tmp.path().join(".ductus/config.toml"),
        format!("[artifacts]\nread-size-bytes = {REVIEW_READ_SIZE}\n"),
    )
    .unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "write-review",
        json!({
            "feature": "001-x",
            "reviewed-at": "2026-09-13T00:00:00Z",
            "reviewed-against": "abc1234",
            "diff-base": "",
        }),
    )
    .await;
    let obj = structured_object(&result);
    let lists = lists_in_file(
        &tmp,
        obj,
        REVIEW_READ_SIZE,
        &[
            "malformed-departures",
            "superseded-deferrals",
            "departure-notices",
        ],
    );
    assert_eq!(obj["malformed-departures-count"], 12);
    assert_eq!(lists["malformed-departures"].as_array().unwrap().len(), 12);
    assert_eq!(obj["superseded-deferrals-count"], 0);
    assert_eq!(lists["superseded-deferrals"], json!([]));
    assert_eq!(obj["departure-notices-count"], 0);
    assert_eq!(lists["departure-notices"], json!([]));
    assert_eq!(obj["analyze-stale-paths-count"], 0);
    assert_eq!(lists["analyze-stale-paths"], json!([]));
}

#[tokio::test]
async fn write_review_renders_report_via_mcp() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("specs/001-x");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("spec.md"),
        "---\nstatus: in-progress\ndependencies: []\n---\n\n# x\n",
    )
    .unwrap();
    // A window holding `src/a.rs`: the spec committed, the file written after it, since a
    // run records outcomes only on files its scope holds (spec 086, AC1).
    let repo = git2::Repository::init(tmp.path()).unwrap();
    let base = commit_all(&repo, "chore: seed").to_string();
    fs::create_dir_all(tmp.path().join("src")).unwrap();
    fs::write(tmp.path().join("src/a.rs"), "fn a() {}\n").unwrap();

    let client = start_pair(tmp.path().to_path_buf()).await;
    let result = call_tool(
        &client,
        "write-review",
        json!({
            "feature": "001-x",
            "reviewed-at": "2026-07-06T00:00:00Z",
            "reviewed-against": base,
            "diff-base": base,
            "findings": [{
                "rule": "SEC-BE-001", "severity": "must", "file": "src/a.rs",
                "line-range": "1-5", "confidence": "high"
            }],
        }),
    )
    .await;
    let obj = structured_object(&result);
    assert_eq!(obj["must-violations"], 1);
    assert_eq!(obj["blocking"], true);
    assert!(
        tmp.path().join("specs/001-x/review.md").exists(),
        "write-review must render review.md"
    );
}

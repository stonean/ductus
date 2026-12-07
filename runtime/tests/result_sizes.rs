//! The model-free result-size measurement (spec 080, AC14, AC23), run by
//! `scripts/measure-result-sizes.sh`. Ignored, so `cargo test` and CI never
//! run it.
//!
//! Every name in `PRIMITIVE_REGISTRY` is called on two generated corpora,
//! [`corpus::SMALL`] and [`corpus::LARGE`], through the built binary's MCP
//! server over stdio, each call on a fresh copy so a writing primitive
//! cannot change what the next one reads. What is recorded is the
//! characters of the result's text, the form a host reads it in. A name
//! the fixture cannot exercise gets a *not measured* row with its reason,
//! never an omitted one, and a registry name with no case fails the run.
//!
//! A primitive **grows with the corpus** when its result on the large
//! corpus is at least twice its result on the small one and at least 200
//! characters longer: a count's extra digits pass neither test, and a list
//! that scales with the corpus passes both. Both are measured with
//! `[artifacts] read-size-bytes` raised past any result ([`UNBOUNDED`]), so a
//! bounded result is measured by what it carries rather than by the file
//! form its bound gives it; a third column measures the large corpus at the
//! default read size, the size a host reads.
//!
//! A primitive with an argument that widens what it reads — a walk of every
//! spec in place of one, a body in place of a heading, the repository in
//! place of the spec root — gets a row for that mode beside its own
//! ([`modes`]), since a result can grow in a mode the default call never
//! takes.
//!
//! The same run records each served tool's loaded schema — its description
//! plus its input schema serialized as compact JSON, in characters — from
//! `tools/list`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use common::corpus::{self, CorpusSize, SUBJECT};
use serde_json::{Value, json};

/// The work a registry name gets on the fixture.
enum Case {
    /// Call the tool with these arguments.
    Call(Value),
    /// Call it with these arguments after linking this checkout's
    /// `node_modules` into the copy, since it runs markdownlint.
    CallWithNodeModules(Value),
    /// Call it with these arguments after installing Claude's help copy, since
    /// its result is the guide that copy holds.
    CallWithHelpCopy(Value),
    /// Not measured, for this reason.
    NotMeasured(&'static str),
}

/// What a copy of the corpus gets before its call.
#[derive(Clone, Copy)]
enum Prep {
    None,
    NodeModules,
    HelpCopy,
    /// Every spec's frontmatter drifted from its body: each `dependencies:`
    /// emptied while its body still links its predecessor, so
    /// `derive-dependencies` lists every spec but the first.
    Drift,
    /// The chain closed into one cycle: spec 1 links the last spec, so the
    /// cycle runs through every spec.
    Cycle,
    /// The subject spec holding [`DEPARTURE_ENTRIES`] well-formed departure
    /// entries under `## Applicable Rules`, the corpus subject holding none:
    /// `check-departures`' lists grow with a spec's entries, and a corpus that
    /// has none measures an empty result (BE-PAYLOAD-001).
    Departures,
    /// [`PART_FILES`] parts of `system.md` that it does not link, under
    /// `.ductus/docs/system/` (spec 087): `check-artifact-size`'s `parts` and
    /// `part-findings` grow with a project's parts, and the corpus has none.
    Parts,
    /// An `AGENTS.md` linking [`MOVE_CANDIDATES`] markdown files under
    /// `docs/`, the procedure among them, and every tracked markdown file
    /// under the spec root naming the procedure's path (spec 087):
    /// `prune-project`'s `move-candidates` grow with a project file's links,
    /// and a move's `move-referrers` with the tracked files naming its file.
    Move,
    /// [`UNOWNED_ENTRIES`] files a commit no spec claims adds, each with a waiver and a
    /// decision in the subject's `review.md` (spec 086): `process-waivers`' and
    /// `process-decisions`' `dropped` grow with a record's entries on files that belong
    /// to no spec, and the corpus holds none.
    Unowned,
    /// [`EXEMPT_ENTRIES`] `[[review.exempt-paths]]` entries, each naming a directory
    /// that a commit no spec claims and a commit touching the subject's directory each add
    /// a file under, after a seeded project record (spec 081, AC16): `check-unreviewed-code`'s
    /// and `compute-review-scope`'s `exempt-paths` grow with a project's entries that
    /// left a path out, and the corpus holds none.
    Exempt,
}

/// How many entries [`Prep::Unowned`] writes of each kind: enough that each
/// classifier's `dropped` and its notices pass the default read size.
const UNOWNED_ENTRIES: usize = 300;

/// How many entries [`Prep::Exempt`] writes: enough that `exempt-paths` passes the
/// default read size.
const EXEMPT_ENTRIES: usize = 1200;

/// How many departure entries [`Prep::Departures`] writes: enough that the
/// result's three lists pass the default read size of 50,000 bytes.
const DEPARTURE_ENTRIES: usize = 300;

/// How many parts [`Prep::Parts`] writes: enough that `parts` and
/// `part-findings` together pass the default read size of 50,000 bytes.
const PART_FILES: usize = 200;

/// How many markdown files [`Prep::Move`]'s `AGENTS.md` links: enough that
/// `move-candidates` and `move-referrers` together pass the default read
/// size of 50,000 bytes.
const MOVE_CANDIDATES: usize = 400;

/// The file [`Prep::Move`]'s move takes into `.ductus/docs/agents/`.
const MOVE_FROM: &str = "docs/procedure.md";

/// The read size the growth columns are measured at: past any result here, so
/// no bounded result moves its lists, and growth is a fact about what each
/// result carries.
const UNBOUNDED: usize = 1_000_000_000;

/// What a run on one corpus needs to build a case's arguments.
struct Context {
    size: CorpusSize,
    base: String,
    head: String,
}

fn subject_path() -> String {
    format!("specs/{SUBJECT}")
}

/// Why a registry name is not measured on the fixture, when it is not.
fn not_measured(name: &str) -> Option<&'static str> {
    Some(match name {
        "apply-manifest" => {
            "its result follows the manifest the host builds and needs a staged framework tree; a spec corpus holds neither"
        }
        "check-promotion-coverage" => {
            "it audits the framework's own rule file against command sections, which a spec corpus does not hold"
        }
        "enforce-manifest" => {
            "its result follows the expected-file list the host passes, not the spec corpus"
        }
        "extract-archive" => "it needs a release archive, which a spec corpus does not hold",
        "fetch-archive" => "it needs the network",
        "run-generator" => {
            "CLI-only: it runs a project script and is no MCP tool, so no host reads its result as a tool result"
        }
        _ => return None,
    })
}

/// The primitives measured with no argument, their subject the corpus.
const NO_ARGUMENT: &[&str] = &[
    "backfill-section-digest",
    "check-audit-records",
    "check-command-flags",
    "check-corpus-links",
    "check-orphaned-references",
    "check-step-references",
    "check-unfolded-specs",
    "check-unreviewed-code",
    "dashboard",
    "derive-dependencies",
    "derive-references",
    "discover-rule-files",
    "measure-reopenings",
    "prune-project",
    "render-status",
    "resolve-constitutions",
    "resolve-session",
];

fn case(name: &str, ctx: &Context) -> Case {
    if let Some(reason) = not_measured(name) {
        return Case::NotMeasured(reason);
    }
    let f = SUBJECT;
    let p = subject_path();
    let spec = format!("{p}/spec.md");
    let base = ctx.base.as_str();
    let head = ctx.head.as_str();
    let call = Case::Call;
    if NO_ARGUMENT.contains(&name) {
        return call(json!({}));
    }
    match name {
        "check-artifact-size"
        | "check-artifacts"
        | "check-departures"
        | "check-owed-work"
        | "check-review-gate"
        | "compute-review-scope"
        | "create-plan-artifacts"
        | "derive-boundary"
        | "diff-cross-spec"
        | "invalidate-review"
        | "label-criteria"
        | "process-waivers"
        | "prune-plan"
        | "prune-review"
        | "prune-tasks"
        | "read-spec"
        | "read-tasks"
        | "relocate-audit-records"
        | "resolve-references"
        | "start-fix-rounds" => call(json!({"feature": f})),
        "brief-re-read" | "check-prescriptions" | "read-re-read" => {
            call(json!({"feature": f, "base": base}))
        }
        "resolve-anchor" | "validate-frontmatter" => call(json!({"path": spec})),
        "read-section" => call(json!({"path": spec, "headings": ["Acceptance Criteria"]})),
        "append-inbox" => call(json!({"text": "A new corpus todo"})),
        "register-service" => call(json!({
            "alias": "corpus-api",
            "repo": "https://example.com/acme/corpus-api",
            "path": "../corpus-api",
            "description": "A service the corpus links to"
        })),
        "append-question" => call(json!({"feature": f, "question": "Is case zero handled?"})),
        "append-task" => call(
            json!({"feature-path": p, "title": "Handle case group zero", "done-when": "case group zero's tests pass", "body": ["Write case group zero, with its test"]}),
        ),
        "check-rule-ids" => {
            call(json!({"path": spec, "rule-files": ["specs/rules/quality-cross.md"]}))
        }
        "read-deprecation-labels" => call(json!({"rule-files": ["specs/rules/quality-cross.md"]})),
        "check-stuck" => call(json!({"feature": f, "threshold": 3})),
        // The plain corpus holds no review record, so this call errors; its mode measures a
        // record holding the decision it names.
        "rewrite-decision" => call(rewrite_decision_args()),
        "create-feature" => call(json!({"title": "A new corpus feature"})),
        "create-scenario" => call(
            json!({"feature-path": p, "slug": "a-new-case", "section": "Behavior", "body": "## Context\n\nA new case.\n"}),
        ),
        // `corpus` is in every spec's slug, so the description is routed to
        // every spec, and the candidates scale with the count.
        "derive-routing-candidates" => {
            call(json!({"description": "handle a corpus case the general path does not expect"}))
        }
        "gate-confirm" => call(json!({"gate": "corpus", "prompt": "Approve the corpus?"})),
        "lint-markdown" => Case::CallWithNodeModules(json!({"paths": ["specs"]})),
        "render-help" => Case::CallWithHelpCopy(json!({})),
        "mark-criterion" => call(json!({"feature": f, "checked": true, "criterion-index": 0})),
        "mark-task" => call(
            json!({"feature": f, "task-number": ctx.size.tasks.to_string(), "subtask-index": 0, "checked": true}),
        ),
        "merge-managed-block" => call(json!({"path": "AGENTS.md", "block": "corpus block"})),
        "merge-permissions" | "merge-status-hook" => {
            call(json!({"path": ".claude/settings.local.json"}))
        }
        "migrate-session-file" => call(json!({"legacy-path": ".claude/corpus-session.json"})),
        "process-decisions" => call(json!({"feature": f, "record": "review"})),
        "remove-inbox-item" => call(json!({"item": "Corpus inbox item 001, logged by hand"})),
        "resolve-feature" => call(json!({"identifier": f})),
        "retarget-sessions" => call(json!({"from": f, "cause": "consolidate", "clear": true})),
        "retire-feature" => {
            call(json!({"feature": corpus::slug(2), "fold-target": f, "allow-sequential": true}))
        }
        "rewrite-spec-links" => call(json!({"from": corpus::slug(2), "to": f})),
        "set-status" => call(json!({"feature": f, "from": "in-progress", "to": "done"})),
        // The last spec reaches every spec through the chain, so its walk is
        // the one that scales. Its result lists only its own dependency, and
        // grows with the corpus through `cycles`, measured with a cycle in a
        // row of its own ([`modes`]).
        "traverse-deps" => call(json!({"feature": corpus::slug(ctx.size.specs)})),
        "write-analysis" => call(
            json!({"feature": f, "analyzed-at": "2026-11-08T00:00:00Z", "analyzed-against": head}),
        ),
        "write-review" => call(
            json!({"feature": f, "reviewed-at": "2026-11-08T00:00:00Z", "reviewed-against": head, "diff-base": base}),
        ),
        "write-session" => call(json!({"feature": f, "path": p})),
        other => panic!(
            "`{other}` is in PRIMITIVE_REGISTRY with no case here; add one, or a not-measured row with its reason"
        ),
    }
}

/// The modes of `name` that widen what it reads, each with its label, its
/// arguments and the prep its copy takes: measured in rows of their own,
/// since a result can grow in a mode the default call never takes, or only
/// over a corpus that drifts or holds a cycle. Every other optional argument of
/// a registry primitive narrows a read, names a write, or carries the host's
/// input.
fn modes(name: &str, ctx: &Context) -> Vec<(&'static str, Value, Prep)> {
    let f = SUBJECT;
    match name {
        "read-spec" => vec![(
            "`include-body`",
            json!({"feature": f, "include-body": true}),
            Prep::None,
        )],
        "prune-tasks" | "prune-plan" | "check-owed-work" => {
            vec![("`all`", json!({"all": true}), Prep::None)]
        }
        "check-corpus-links" => vec![(
            "`scope: repository`",
            json!({"scope": "repository"}),
            Prep::None,
        )],
        // review's call, then analyze's: each lists the selected files' rules.
        "discover-rule-files" => vec![
            ("`rules`", json!({"rules": true}), Prep::None),
            (
                "`all`, `rules` and `verification`",
                json!({"all": true, "rules": true, "verification": true}),
                Prep::None,
            ),
            // The stored verdicts: with no record, every assessable rule is
            // listed to judge, so `judge` grows with the rule library.
            (
                "`all`, `rules`, `verification` and `feature`",
                json!({"all": true, "rules": true, "verification": true, "feature": f}),
                Prep::None,
            ),
        ],
        // The corpus is in sync and acyclic, so what grows only with drift or
        // a cycle is measured on a copy that has it (spec 080's task 50).
        "derive-dependencies" => vec![
            ("every spec drifted", json!({}), Prep::Drift),
            ("a cycle through every spec", json!({}), Prep::Cycle),
        ],
        "check-departures" => vec![(
            "the subject holding entries past the read size",
            json!({"feature": f}),
            Prep::Departures,
        )],
        "check-artifact-size" => vec![(
            "`project-files`, the project holding unlinked parts past the read size",
            json!({"project-files": true}),
            Prep::Parts,
        )],
        "prune-project" => vec![
            (
                "the project holding unlinked parts past the read size",
                json!({}),
                Prep::Parts,
            ),
            (
                "`move`, its candidates and referrers past the read size",
                json!({"move": {"from": MOVE_FROM, "to": ".ductus/docs/agents/procedure.md"}}),
                Prep::Move,
            ),
        ],
        "check-unreviewed-code" => vec![(
            "every `[[review.exempt-paths]]` entry leaving code no spec claims out, past the read size",
            json!({}),
            Prep::Exempt,
        )],
        "compute-review-scope" => vec![(
            "every `[[review.exempt-paths]]` entry leaving the subject's code out, past the read size",
            json!({"feature": f}),
            Prep::Exempt,
        )],
        "process-decisions" => vec![(
            "the subject's record holding decisions on files no spec owns past the read size",
            json!({"feature": f, "record": "review"}),
            Prep::Unowned,
        )],
        "process-waivers" => vec![(
            "the subject's record holding waivers on files no spec owns past the read size",
            json!({"feature": f}),
            Prep::Unowned,
        )],
        // `drops` grows with a record's entries on files no spec owns, and a walk's
        // `features` with the specs holding such a record (spec 086).
        "prune-review" => vec![
            ("`all`", json!({"all": true}), Prep::None),
            (
                "the subject's record holding entries on files no spec owns past the read size",
                json!({"feature": f}),
                Prep::Unowned,
            ),
            (
                "`all`, the subject's record holding entries on files no spec owns",
                json!({"all": true}),
                Prep::Unowned,
            ),
        ],
        // One entry before and after, whatever the record holds (spec 079, AC33).
        "rewrite-decision" => vec![(
            "the subject's record holding the decision it names",
            rewrite_decision_args(),
            Prep::Unowned,
        )],
        "traverse-deps" => vec![(
            "a cycle through every spec",
            json!({"feature": corpus::slug(ctx.size.specs)}),
            Prep::Cycle,
        )],
        _ => Vec::new(),
    }
}

/// `rewrite-decision`'s call: a person's waiver over the first decision
/// [`write_unowned`] stores in the subject's record.
fn rewrite_decision_args() -> Value {
    json!({
        "feature": SUBJECT,
        "key": "bug: the corpus finding 0 — `vendor/unowned-000.rs`",
        "from-decided-at": "2026-01-01T00:00:00Z",
        "disposition": {"outcome": "waived", "reason": "the corpus re-judges it"},
        "decided-by": "corpus@example.com"
    })
}

/// How long one request may wait for its answer before the measurement
/// fails, rather than wait forever on a server that stopped answering
/// (BE-TIMEOUT-001): far past the slowest primitive on the large corpus.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);

/// The MCP server of the built binary, rooted at `repo`, initialized. Its
/// stdout is read on a thread of its own, so a request can wait with a
/// deadline.
struct Server {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    next_id: u64,
}

impl Server {
    fn start(repo: &Path) -> Self {
        let command = common::ductus_command(env!("CARGO_BIN_EXE_ductus"));
        let mut command = common::without_git_hook_variables(command);
        let mut child = command
            .arg("mcp")
            .current_dir(repo)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let (sender, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in stdout.lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let mut server = Self {
            child,
            stdin,
            lines,
            next_id: 1,
        };
        server.request(
            "initialize",
            &json!({"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "result-sizes", "version": "0"}}),
        );
        server.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        server
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.stdin, "{message}").unwrap();
        self.stdin.flush().unwrap();
    }

    fn request(&mut self, method: &str, params: &Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let deadline = Instant::now() + REQUEST_TIMEOUT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let line = match self.lines.recv_timeout(left) {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => panic!(
                    "`{method}` got no answer within {} s",
                    REQUEST_TIMEOUT.as_secs()
                ),
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("the server closed stdout before answering `{method}`")
                }
            };
            let message: Value = serde_json::from_str(&line).unwrap();
            if message.get("id") == Some(&json!(id)) {
                return message;
            }
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// One call's outcome.
enum Outcome {
    /// The characters of the result's text, and whether the result carries
    /// `bounded_lists`' `form` field, so is bounded already.
    Measured { chars: usize, bounded: bool },
    /// The tool returned an error, whose text is kept.
    Errored(String),
    /// Not measured, for this reason.
    NotMeasured(&'static str),
}

fn run_case(template: &Path, name: &str, ctx: &Context) -> Outcome {
    let (args, prep) = match case(name, ctx) {
        Case::Call(args) => (args, Prep::None),
        Case::CallWithNodeModules(args) => (args, Prep::NodeModules),
        Case::CallWithHelpCopy(args) => (args, Prep::HelpCopy),
        Case::NotMeasured(reason) => return Outcome::NotMeasured(reason),
    };
    call_on_copy(template, name, &args, prep)
}

/// Call `name` with `args` on a fresh copy of `template`.
fn call_on_copy(template: &Path, name: &str, args: &Value, prep: Prep) -> Outcome {
    match text_on_copy(template, name, args, prep) {
        Ok(text) => {
            let bounded =
                serde_json::from_str::<Value>(&text).is_ok_and(|value| value.get("form").is_some());
            Outcome::Measured {
                chars: text.chars().count(),
                bounded,
            }
        }
        Err(text) => Outcome::Errored(text),
    }
}

/// The text of `name`'s result, called with `args` on a fresh copy of `template`
/// that `prep` prepared, or the error's text.
fn text_on_copy(
    template: &Path,
    name: &str,
    args: &Value,
    prep: Prep,
) -> std::result::Result<String, String> {
    let copy = tempfile::tempdir().unwrap();
    common::copy_dir_recursive(template, copy.path());
    match prep {
        Prep::None => {}
        Prep::NodeModules => link_node_modules(copy.path()),
        Prep::HelpCopy => install_help_copy(copy.path()),
        Prep::Drift => drift_every_spec(copy.path()),
        Prep::Cycle => close_the_chain(copy.path()),
        Prep::Departures => write_departure_entries(copy.path()),
        Prep::Parts => write_parts(copy.path()),
        Prep::Move => write_move(copy.path()),
        Prep::Unowned => write_unowned(copy.path()),
        Prep::Exempt => write_exempt(copy.path()),
    }
    let mut server = Server::start(copy.path());
    let response = server.request("tools/call", &json!({"name": name, "arguments": args}));
    if let Some(error) = response.get("error") {
        return Err(error.to_string());
    }
    let result = &response["result"];
    let text: String = result["content"]
        .as_array()
        .map(|parts| {
            parts
                .iter()
                .filter_map(|part| part["text"].as_str())
                .collect()
        })
        .unwrap_or_default();
    if result["isError"] == json!(true) {
        return Err(text);
    }
    Ok(text)
}

/// The sequential specs of a copy, by number, from the corpus's own count.
fn sequential_specs(root: &Path) -> Vec<std::path::PathBuf> {
    let mut specs: Vec<std::path::PathBuf> = std::fs::read_dir(root.join("specs"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("spec.md").is_file())
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().contains("-corpus-feature-"))
        })
        .collect();
    specs.sort();
    specs
}

/// Empty every spec's frontmatter `dependencies:`, its body unchanged.
fn drift_every_spec(root: &Path) {
    let specs = sequential_specs(root);
    for (i, dir) in specs.iter().enumerate().skip(1) {
        let path = dir.join("spec.md");
        let text = std::fs::read_to_string(&path).unwrap();
        let from = format!("dependencies: [{}]", corpus::slug(i));
        assert!(text.contains(&from), "{} declares {from}", path.display());
        std::fs::write(&path, text.replace(&from, "dependencies: []")).unwrap();
    }
}

/// Append [`DEPARTURE_ENTRIES`] well-formed departure entries to the subject
/// spec, each departing from a rule no loaded file defines, so each is also a
/// finding.
fn write_departure_entries(root: &Path) {
    let path = root.join("specs").join(SUBJECT).join("spec.md");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("\n## Applicable Rules\n\n");
    for i in 0..DEPARTURE_ENTRIES {
        let _ = writeln!(
            text,
            "- departs: `CORPUS-DEPART-{i:03}`\n  - reason: the corpus entry {i} departs from its rule"
        );
    }
    std::fs::write(&path, text).unwrap();
}

/// Add [`UNOWNED_ENTRIES`] files under `vendor/` in a commit no spec claims, and write
/// the subject's `review.md` holding a waiver and a decision on each, none of which fires.
fn write_unowned(root: &Path) {
    let vendor = root.join("vendor");
    std::fs::create_dir_all(&vendor).unwrap();
    let mut waivers = String::new();
    let mut decisions = String::new();
    for i in 0..UNOWNED_ENTRIES {
        let rel = format!("vendor/unowned-{i:03}.rs");
        std::fs::write(root.join(&rel), format!("fn unowned_{i}() {{}}\n")).unwrap();
        let _ = write!(
            waivers,
            "  - rule: CORPUS-RULE-{i:03}\n    anchors:\n      - file: {rel}\n        site: walk\n        covers: 1\n    reason: the corpus waiver {i}\n    waived-at: 2026-01-01T00:00:00Z\n    waived-by: corpus@example.com\n"
        );
        let _ = write!(
            decisions,
            "  - key: \"bug: the corpus finding {i} — `{rel}`\"\n    outcome: waived\n    reason: the corpus decision {i}\n    decided-at: 2026-01-01T00:00:00Z\n    decided-by: corpus@example.com\n"
        );
    }
    let repo = git2::Repository::open(root).unwrap();
    let mut index = repo.index().unwrap();
    index
        .add_all(["vendor/*"], git2::IndexAddOption::DEFAULT, None)
        .unwrap();
    index.write().unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
    let sig = git2::Signature::now("Corpus", "corpus@example.com").unwrap();
    let parent = repo.head().unwrap().peel_to_commit().unwrap();
    repo.commit(
        Some("HEAD"),
        &sig,
        &sig,
        "chore: vendor code no spec claims",
        &tree,
        &[&parent],
    )
    .unwrap();
    std::fs::write(
        root.join("specs").join(SUBJECT).join("review.md"),
        format!(
            "---\nspec: {SUBJECT}\nlast-run: 2026-01-01T00:00:00Z\nblocking: false\nwaivers:\n{waivers}decisions:\n{decisions}---\n\n# Review — {SUBJECT}\n"
        ),
    )
    .unwrap();
}

/// Commit every change under `root` under `message`.
fn commit_all(root: &Path, message: &str) {
    let repo = git2::Repository::open(root).unwrap();
    let mut index = repo.index().unwrap();
    index
        .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
        .unwrap();
    index.write().unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
    let sig = git2::Signature::now("Corpus", "corpus@example.com").unwrap();
    let parent = repo.head().unwrap().peel_to_commit().unwrap();
    repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &[&parent])
        .unwrap();
}

fn write_exempt(root: &Path) {
    use ductus::schema::primitives::WriteReviewArgs;
    let seeded = ductus::primitives::write_review::run(
        &WriteReviewArgs {
            seed: true,
            ..WriteReviewArgs::default()
        },
        root,
    );
    assert!(seeded.is_ok(), "{seeded:?}");
    let config = root.join(".ductus/config.toml");
    let mut text = std::fs::read_to_string(&config).unwrap();
    for i in 0..EXEMPT_ENTRIES {
        let _ = write!(
            text,
            "\n[[review.exempt-paths]]\npath = \"generated/{i:04}/\"\nreason = \"generated by the corpus, entry {i}\"\n"
        );
    }
    std::fs::write(&config, text).unwrap();
    commit_all(
        root,
        "chore: seed the project record and exempt generated code",
    );
    let number = SUBJECT.split('-').next().unwrap();
    for (file, message) in [
        (
            "unclaimed.rs",
            "chore: generated code no spec claims".to_owned(),
        ),
        ("subject.rs", format!("feat({number}): generated code")),
    ] {
        for i in 0..EXEMPT_ENTRIES {
            let dir = root.join(format!("generated/{i:04}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(file), format!("// generated {i}\n")).unwrap();
        }
        if file == "subject.rs" {
            // A ticked line in the subject's `tasks.md` makes the commit the
            // subject's by its directory, whatever its message names (spec 083).
            let tasks = root.join(format!("specs/{SUBJECT}/tasks.md"));
            let held = std::fs::read_to_string(&tasks).unwrap();
            std::fs::write(&tasks, format!("{held}- [x] generated code\n")).unwrap();
        }
        commit_all(root, &message);
    }
}

fn write_parts(root: &Path) {
    let dir = root.join(".ductus/docs/system");
    std::fs::create_dir_all(&dir).unwrap();
    for i in 0..PART_FILES {
        std::fs::write(dir.join(format!("part-{i:03}.md")), format!("# Part {i}\n")).unwrap();
    }
}

/// Link [`MOVE_CANDIDATES`] markdown files under `docs/`, [`MOVE_FROM`]
/// first, from `AGENTS.md`, and name [`MOVE_FROM`] in every markdown file
/// under the spec root, each of which the corpus commits, so each is a
/// tracked referrer.
fn write_move(root: &Path) {
    let docs = root.join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    let mut agents = String::from("# Agents\n\n");
    for i in 0..MOVE_CANDIDATES {
        let rel = if i == 0 {
            MOVE_FROM.to_string()
        } else {
            format!("docs/candidate-{i:03}.md")
        };
        std::fs::write(root.join(&rel), format!("# Candidate {i}\n")).unwrap();
        writeln!(agents, "- [{rel}]({rel})").unwrap();
    }
    std::fs::write(root.join("AGENTS.md"), agents).unwrap();
    let mut stack = vec![root.join("specs")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "md") {
                let mut text = std::fs::read_to_string(&path).unwrap();
                writeln!(text, "\nThe steps are in `{MOVE_FROM}`.").unwrap();
                std::fs::write(&path, text).unwrap();
            }
        }
    }
}

/// Link spec 1 to the last spec, in its body and its frontmatter alike, so
/// the chain is one cycle and no spec drifts.
fn close_the_chain(root: &Path) {
    let last = corpus::slug(sequential_specs(root).len());
    let path = root.join("specs").join(SUBJECT).join("spec.md");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("dependencies: []"), "{text}");
    let closed = text.replacen("dependencies: []", &format!("dependencies: [{last}]"), 1)
        + &format!("\nIt closes on [the last feature](../{last}/spec.md).\n");
    std::fs::write(&path, closed).unwrap();
}

/// Install Claude's help copy into a copy, as `/ductus` does, so `render-help`
/// finds its guide: `framework/commands/help.md` with the generator's two
/// substitutions, at `.claude/commands/corpus/help.md`, with `[host] project`
/// naming `corpus` so the lookup searches there rather than under the copy's
/// temporary directory name.
fn install_help_copy(root: &Path) {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let source = std::fs::read_to_string(checkout.join("framework/commands/help.md")).unwrap();
    let copy = source
        .replace("{project}", "corpus")
        .replace("{cli-config-dir}", ".claude");
    let dest = root.join(".claude/commands/corpus/help.md");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    std::fs::write(dest, copy).unwrap();
    let config = root.join(".ductus/config.toml");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str("\n[host]\nproject = \"corpus\"\n");
    std::fs::write(config, text).unwrap();
}

/// Link this checkout's `node_modules` into a copy, so `lint-markdown`
/// runs the real markdownlint against the project's own configuration.
fn link_node_modules(root: &Path) {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    std::fs::copy(
        checkout.join(".markdownlint-cli2.jsonc"),
        root.join(".markdownlint-cli2.jsonc"),
    )
    .unwrap();
    // The configuration lints `**/*.md` and honours `.gitignore`, so the link
    // is ignored as an adopter's `node_modules` is. No trailing slash: that
    // form matches no symbolic link.
    std::fs::write(root.join(".gitignore"), "node_modules\n").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(checkout.join("node_modules"), root.join("node_modules")).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_dir(checkout.join("node_modules"), root.join("node_modules"))
        .unwrap();
}

fn commit_shas(root: &Path) -> (String, String) {
    let repo = git2::Repository::open(root).unwrap();
    let mut walk = repo.revwalk().unwrap();
    walk.push_head().unwrap();
    walk.set_sorting(git2::Sort::TOPOLOGICAL | git2::Sort::REVERSE)
        .unwrap();
    let shas: Vec<String> = walk.map(|oid| oid.unwrap().to_string()).collect();
    (shas[0].clone(), shas[shas.len() - 1].clone())
}

/// Every registry name's outcome on a corpus of `size`, labelled for its
/// row, each followed by the outcome of each of its [`modes`].
fn measure(size: CorpusSize) -> Vec<(String, Outcome)> {
    let template = tempfile::tempdir().unwrap();
    corpus::generate(template.path(), &size);
    let (base, head) = commit_shas(template.path());
    let ctx = Context { size, base, head };
    let mut rows = Vec::new();
    for name in ductus::schema::registry::PRIMITIVE_REGISTRY {
        rows.push((format!("`{name}`"), run_case(template.path(), name, &ctx)));
        for (label, args, prep) in modes(name, &ctx) {
            let outcome = call_on_copy(template.path(), name, &args, prep);
            rows.push((format!("`{name}` with {label}"), outcome));
        }
    }
    rows
}

fn cell(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Measured { chars, .. } => chars.to_string(),
        Outcome::Errored(text) => {
            let first: String = text
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(120)
                .collect();
            format!("error: {}", first.replace('|', "\\|"))
        }
        Outcome::NotMeasured(_) => "—".to_string(),
    }
}

fn grows(small: &Outcome, large: &Outcome) -> &'static str {
    match (small, large) {
        (Outcome::Measured { chars: s, .. }, Outcome::Measured { chars: l, .. }) => {
            if *l >= 2 * *s && *l >= *s + 200 {
                "yes"
            } else {
                "no"
            }
        }
        (Outcome::NotMeasured(_), _) | (_, Outcome::NotMeasured(_)) => "not measured",
        _ => "not determined: a call errored",
    }
}

fn describe(size: &CorpusSize) -> String {
    let defects = if size.defects {
        ", one markdown-lint violation and one broken link"
    } else {
        ""
    };
    format!(
        "{} specs, each with {} criteria, {} tasks of {} subtasks and {} scenarios{defects}; {} inbox items",
        size.specs, size.criteria, size.tasks, size.subtasks, size.scenarios, size.inbox_items
    )
}

fn result_table() -> String {
    let raised = |size: CorpusSize| CorpusSize {
        read_size_bytes: Some(UNBOUNDED),
        ..size
    };
    let small = measure(raised(corpus::SMALL));
    let large = measure(raised(corpus::LARGE));
    let host = measure(corpus::LARGE);
    let mut out = format!(
        "Small corpus: {}. Large corpus: {}. Small and Large are measured at a read size of {UNBOUNDED} bytes, past every result; Large at the default read size is the same corpus at 50,000.\n\n\
         | Primitive | Small (chars) | Large (chars) | Large at the default read size (chars) | Grows | Bounded | Note |\n| --- | --- | --- | --- | --- | --- | --- |\n",
        describe(&corpus::SMALL),
        describe(&corpus::LARGE)
    );
    for (((name, s), (_, l)), (_, h)) in small.iter().zip(&large).zip(&host) {
        // An empty cell is one space, as markdownlint's compact table style
        // (MD060) requires.
        let note = match s {
            Outcome::NotMeasured(reason) => *reason,
            _ => "",
        };
        let note = if note.is_empty() {
            String::new()
        } else {
            format!("{note} ")
        };
        let bounded = match l {
            Outcome::Measured { bounded: true, .. } => "yes",
            Outcome::Measured { bounded: false, .. } => "no",
            _ => "—",
        };
        let _ = writeln!(
            out,
            "| {name} | {} | {} | {} | {} | {bounded} | {note}|",
            cell(s),
            cell(l),
            cell(h),
            grows(s, l)
        );
    }
    out
}

fn schema_table() -> String {
    let template = tempfile::tempdir().unwrap();
    corpus::generate(template.path(), &corpus::SMALL);
    let mut server = Server::start(template.path());
    let response = server.request("tools/list", &json!({}));
    let tools = response["result"]["tools"].as_array().unwrap().clone();
    let mut rows: Vec<(String, usize, usize)> = tools
        .iter()
        .map(|tool| {
            let name = tool["name"].as_str().unwrap().to_string();
            let description = tool["description"].as_str().unwrap_or("").chars().count();
            let input = serde_json::to_string(&tool["inputSchema"])
                .unwrap()
                .chars()
                .count();
            (name, description, input)
        })
        .collect();
    rows.sort_by(|a, b| (b.1 + b.2).cmp(&(a.1 + a.2)).then(a.0.cmp(&b.0)));
    let total: usize = rows.iter().map(|(_, d, i)| d + i).sum();
    let mut out = format!(
        "{} tools, {total} characters in all.\n\n\
         | Tool | Description | Input schema | Loaded |\n| --- | --- | --- | --- |\n",
        rows.len()
    );
    for (name, d, i) in &rows {
        let _ = writeln!(out, "| `{name}` | {d} | {i} | {} |", d + i);
    }
    out
}

/// Every registry name has a case, so a primitive added without one fails
/// here, in `cargo test`, rather than only when the measurement runs.
#[test]
fn every_registry_name_has_a_case() {
    let ctx = Context {
        size: corpus::SMALL,
        base: String::new(),
        head: String::new(),
    };
    for name in ductus::schema::registry::PRIMITIVE_REGISTRY {
        let _ = case(name, &ctx);
    }
}

/// The generator scales every dimension it is given, and builds the
/// three-commit history, with the subject `in-progress` at its end.
#[test]
fn the_corpus_scales_every_dimension() {
    let size = CorpusSize {
        specs: 21,
        criteria: 3,
        tasks: 6,
        subtasks: 2,
        scenarios: 5,
        inbox_items: 7,
        defects: true,
        read_size_bytes: None,
    };
    let tmp = tempfile::tempdir().unwrap();
    corpus::generate(tmp.path(), &size);
    let specs = tmp.path().join("specs");
    let count = |marker: &str| {
        std::fs::read_dir(&specs)
            .unwrap()
            .filter(|entry| {
                let name = entry.as_ref().unwrap().file_name();
                name.to_string_lossy().contains(marker)
            })
            .count()
    };
    assert_eq!(count("-feature-"), size.specs);
    // One branch-scoped spec per ten specs, each folding into the tenth.
    assert_eq!(count("-staged-"), 2);
    for (k, target) in [(1, 10), (2, 20)] {
        let staged =
            std::fs::read_to_string(specs.join(corpus::branch_slug(k)).join("spec.md")).unwrap();
        assert!(
            staged.contains(&format!("folds-into: {}\n", corpus::slug(target))),
            "{staged}"
        );
    }
    let subject = specs.join(SUBJECT);
    let spec = std::fs::read_to_string(subject.join("spec.md")).unwrap();
    assert!(spec.starts_with("---\nstatus: in-progress\n"), "{spec}");
    assert_eq!(spec.matches("] AC").count(), size.criteria);
    assert!(
        spec.contains("## Notes:\n\nSee [the guide](../../docs/missing-guide.md)."),
        "{spec}"
    );
    let tasks = std::fs::read_to_string(subject.join("tasks.md")).unwrap();
    assert_eq!(tasks.matches("\n## ").count(), size.tasks);
    assert_eq!(tasks.matches("- [x] ").count(), size.tasks * size.subtasks);
    let scenarios = std::fs::read_dir(subject.join("scenarios"))
        .unwrap()
        .count();
    assert_eq!(scenarios, size.scenarios);
    let inbox = std::fs::read_to_string(specs.join("inbox.md")).unwrap();
    assert_eq!(inbox.matches("- [ ] ").count(), size.inbox_items);
    let last =
        std::fs::read_to_string(specs.join(corpus::slug(size.specs)).join("spec.md")).unwrap();
    assert!(
        last.contains(&format!("](../{}/spec.md)", corpus::slug(size.specs - 1))),
        "{last}"
    );
    let repo = git2::Repository::open(tmp.path()).unwrap();
    let mut walk = repo.revwalk().unwrap();
    walk.push_head().unwrap();
    assert_eq!(walk.count(), 3);
}

/// The parts, move, unowned and exempt cases each carry what they are named for:
/// on a corpus read at a size past every result, each mode's result is larger
/// than the plain call's by more than a few records, so a prep that builds
/// nothing, or a mode that names no move, measures an empty list and fails here,
/// in `cargo test`, rather than reading as a bounded result in the table.
/// `prune-review`'s `all` row grows with the corpus alone, so only its
/// unowned rows are held to it (spec 086).
#[test]
fn the_parts_and_move_modes_each_grow_their_result_past_the_plain_call() {
    let size = CorpusSize {
        read_size_bytes: Some(UNBOUNDED),
        ..corpus::SMALL
    };
    let template = tempfile::tempdir().unwrap();
    corpus::generate(template.path(), &size);
    let (base, head) = commit_shas(template.path());
    let ctx = Context { size, base, head };
    let chars = |outcome: &Outcome| match outcome {
        Outcome::Measured { chars, .. } => *chars,
        Outcome::Errored(text) => panic!("the call errored: {text}"),
        Outcome::NotMeasured(reason) => panic!("not measured: {reason}"),
    };
    for name in [
        "check-artifact-size",
        "prune-project",
        "process-decisions",
        "process-waivers",
        "prune-review",
        "check-unreviewed-code",
        "compute-review-scope",
    ] {
        let plain = chars(&run_case(template.path(), name, &ctx));
        let moded: Vec<_> = modes(name, &ctx)
            .into_iter()
            .filter(|(_, _, prep)| name != "prune-review" || matches!(prep, Prep::Unowned))
            .collect();
        assert!(!moded.is_empty(), "{name} has no mode");
        for (label, args, prep) in moded {
            let grown = chars(&call_on_copy(template.path(), name, &args, prep));
            assert!(
                grown >= plain + 1_000,
                "`{name}` with {label}: {grown} chars against the plain call's {plain}"
            );
        }
    }
}

/// The exempt case's entries each leave a path out of both primitives' results,
/// so their rows measure `exempt-paths` rather than another list the commits grow
/// (spec 081, AC16).
#[test]
fn the_exempt_mode_leaves_a_path_out_by_every_entry() {
    let size = CorpusSize {
        read_size_bytes: Some(UNBOUNDED),
        ..corpus::SMALL
    };
    let template = tempfile::tempdir().unwrap();
    corpus::generate(template.path(), &size);
    let (base, head) = commit_shas(template.path());
    let ctx = Context { size, base, head };
    for name in ["check-unreviewed-code", "compute-review-scope"] {
        let (_, args, prep) = modes(name, &ctx)
            .into_iter()
            .find(|(_, _, prep)| matches!(prep, Prep::Exempt))
            .unwrap();
        let text = text_on_copy(template.path(), name, &args, prep).unwrap();
        let result: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            result["exempt-paths-count"],
            json!(EXEMPT_ENTRIES),
            "{name}"
        );
        let entries = result["exempt-paths"].as_array().unwrap();
        assert!(
            entries.iter().all(|entry| entry["count"] == json!(1)),
            "{name}"
        );
    }
}

#[test]
#[ignore = "a measurement, run by scripts/measure-result-sizes.sh"]
fn result_sizes() {
    let report = format!(
        "## Result sizes\n\n{}\n## Loaded schema sizes\n\n{}",
        result_table(),
        schema_table()
    );
    println!("{report}");
    if let Some(path) = std::env::var_os("DUCTUS_RESULT_SIZES_OUT") {
        std::fs::write(path, &report).unwrap();
    }
}

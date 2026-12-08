//! End-to-end test for the `ductus exec <command>` subprocess
//! interpreter surface. Spawns the release binary as a real subprocess,
//! pipes stdin/stdout, and exercises a synthetic procedure file from
//! a tempfile repo.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

mod common;
use common::{copy_dir_recursive, ductus_command};

fn runtime_binary() -> PathBuf {
    common::release_binary()
}

fn write_procedure_repo(tmp: &Path, command_name: &str, body: &str) {
    let cmd_dir = tmp.join("framework/commands");
    fs::create_dir_all(&cmd_dir).unwrap();
    fs::write(cmd_dir.join(format!("{command_name}.md")), body).unwrap();
}

fn ensure_binary_built() {
    // Always build (once per test binary): an incremental release build is
    // a fast no-op when the binary is current, and it guarantees the tested
    // binary matches the working tree — a mere `exists()` check let a stale
    // `target/release/ductus` from a prior version/source state pass.
    static BUILD: std::sync::Once = std::sync::Once::new();
    BUILD.call_once(|| {
        let status = Command::new("cargo")
            .args(["build", "--release"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .status()
            .expect("cargo build --release must succeed");
        assert!(status.success(), "cargo build failed");
        let binary = runtime_binary();
        assert!(
            binary.exists(),
            "binary not produced at {}",
            binary.display()
        );
    });
}

#[test]
fn exec_drives_a_deterministic_procedure_to_complete() {
    ensure_binary_built();

    // Set up a fresh repo that contains:
    //   - framework/commands/smoke.md — a parseable procedure
    //   - a fixture feature `001-basic` with spec + tasks so `read-spec`
    //     and `read-tasks` succeed.
    let tmp = tempfile::tempdir().unwrap();
    write_procedure_repo(
        tmp.path(),
        "smoke",
        "# /ductus:smoke\n\n## Instructions\n\n1. Invoke `read-spec` against the target.\n2. Invoke `read-tasks` against the target.\n",
    );
    let feature_dir = tmp.path().join("specs/001-basic");
    fs::create_dir_all(&feature_dir).unwrap();
    fs::write(
        feature_dir.join("spec.md"),
        "---\nstatus: clarified\ndependencies: []\n---\n\n# 001\n\nbody.\n",
    )
    .unwrap();
    fs::write(
        feature_dir.join("tasks.md"),
        "# 001\n\n## 1. First\n\n- [ ] Only subtask.\n- **Done when**: done.\n",
    )
    .unwrap();

    let mut child = ductus_command(runtime_binary())
        .arg("exec")
        .arg("smoke")
        .arg("feature=001-basic")
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn runtime");

    // No input needed — the procedure has no extension points or gates.
    drop(child.stdin.take());

    let stdout = child.stdout.take().unwrap();
    let mut envelopes: Vec<Value> = Vec::new();
    for line in BufReader::new(stdout).lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        envelopes.push(serde_json::from_str(&line).unwrap());
    }
    let status = child.wait().unwrap();
    assert!(status.success(), "exit: {status:?}");

    // Expect: progress(read-spec), progress(read-tasks), complete.
    let types: Vec<&str> = envelopes
        .iter()
        .map(|v| v["type"].as_str().unwrap())
        .collect();
    assert_eq!(types, vec!["progress", "progress", "complete"]);
    assert_eq!(envelopes[0]["primitive"], "read-spec");
    assert_eq!(envelopes[1]["primitive"], "read-tasks");
    assert!(envelopes[2]["runtime-version"].is_string());
}

/// Spec 062, AC23: `ductus exec` run from an agent's shell carries that
/// agent's session identity, so the walk acts on the process's own target —
/// not the shared default's — and shows the notice its `resolve-session`
/// step consumes. Only the own target's spec exists, so `read-spec` succeeds
/// only when the seed came from the identity; and only the own file holds the
/// notice.
#[test]
fn exec_run_as_an_identified_process_acts_on_its_own_target() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    write_procedure_repo(
        tmp.path(),
        "whoami",
        "# /ductus:whoami\n\n## Instructions\n\n1. Invoke `resolve-session` to resolve this process's target.\n2. Invoke `read-spec` against the target.\n",
    );
    fs::create_dir_all(tmp.path().join("specs/056-b")).unwrap();
    fs::write(
        tmp.path().join("specs/056-b/spec.md"),
        "---\nstatus: clarified\ndependencies: []\n---\n\n# 056\n\nbody.\n",
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join(".ductus/sessions")).unwrap();
    fs::write(
        tmp.path().join(".ductus/session.toml"),
        "feature = \"055-a\"\npath = \"specs/055-a\"\n",
    )
    .unwrap();
    let id = "aaaaaaaa-0000-4000-8000-000000000001";
    fs::write(
        tmp.path().join(format!(".ductus/sessions/{id}.toml")),
        "source = \"claude-code\"\nfeature = \"056-b\"\npath = \"specs/056-b\"\n\n\
         [notice]\ncause = \"fold\"\nfrom = \"1234.1-x\"\nto = \"056-b\"\nby = \"review\"\n",
    )
    .unwrap();

    let output = ductus_command(runtime_binary())
        .env("CLAUDE_CODE_SESSION_ID", id)
        .arg("exec")
        .arg("whoami")
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .output()
        .expect("run runtime");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "{stdout}");
    let envelopes: Vec<Value> = stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let messages: Vec<&str> = envelopes
        .iter()
        .filter_map(|envelope| envelope["message"].as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "dispatching primitive `resolve-session`",
            "session notice: Target 1234.1-x was folded into 056-b by session review; \
             this session now targets 056-b.",
            "dispatching primitive `read-spec`",
        ],
        "{stdout}"
    );
    assert_eq!(envelopes.last().unwrap()["type"], "complete", "{stdout}");
}

/// A malformed shared default halts the walk with an error naming the file,
/// even for a walk that does not ask for the session (`CFG-ENV-008`): the
/// command lookup reads the session's `cli-config-dir` first, and the seed
/// would halt on the same file next (spec 062's leniency is undone by the
/// decision recorded in spec 022).
#[test]
fn exec_halts_on_a_malformed_default_naming_the_file() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    write_procedure_repo(
        tmp.path(),
        "smoke",
        "# /ductus:smoke\n\n## Instructions\n\n1. Invoke `read-spec` against the target.\n",
    );
    fs::create_dir_all(tmp.path().join("specs/001-basic")).unwrap();
    fs::write(
        tmp.path().join("specs/001-basic/spec.md"),
        "---\nstatus: clarified\ndependencies: []\n---\n\n# 001\n\nbody.\n",
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    fs::write(tmp.path().join(".ductus/session.toml"), "feature = [\n").unwrap();

    let output = ductus_command(runtime_binary())
        .arg("exec")
        .arg("smoke")
        .arg("feature=001-basic")
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .output()
        .expect("run runtime");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(
        stdout.contains("\"code\":\"config-unreadable\""),
        "{stdout}"
    );
    assert!(stdout.contains("session.toml"), "{stdout}");
    assert!(!stdout.contains("\"type\":\"complete\""), "{stdout}");
}

#[test]
fn exec_reads_extension_response_from_stdin() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    write_procedure_repo(
        tmp.path(),
        "ext",
        "# /ductus:ext\n\n## Instructions\n\n1. <!-- llm:writeCode --> Ask the LLM to write code.\n",
    );

    let mut child = ductus_command(runtime_binary())
        .arg("exec")
        .arg("ext")
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn runtime");

    // Pre-write the host response. The walker generates request-id `req-1`
    // deterministically for the first extension point. The payload must
    // satisfy WriteCodeResponse — edits + summary are both required.
    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(
            b"{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"edits\":[],\"summary\":\"no-op\"}}\n",
        )
        .unwrap();
    drop(stdin);

    let stdout = child.stdout.take().unwrap();
    let mut envelopes: Vec<Value> = Vec::new();
    for line in BufReader::new(stdout).lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        envelopes.push(serde_json::from_str(&line).unwrap());
    }
    let status = child.wait().unwrap();
    assert!(status.success(), "exit: {status:?}");

    let types: Vec<&str> = envelopes
        .iter()
        .map(|v| v["type"].as_str().unwrap())
        .collect();
    assert_eq!(types, vec!["llm-request", "progress", "complete"]);
    assert_eq!(envelopes[0]["extension-point"], "writeCode");
    assert_eq!(envelopes[0]["request-id"], "req-1");
}

/// A warning on a line the walker ignores never fails the walk it warns
/// about: with stderr's reader gone the warning's write fails, and the walk
/// still completes. The host sends a blank line and an unparseable one
/// (`read_envelope`'s two warnings), then, while the walker awaits the
/// `writeCode` response, a response for another request and an envelope of
/// another kind (`await_llm_response`'s two), and, while it awaits the gate,
/// the same pair again (`await_gate_response`'s two): all six warnings, each
/// written through `ductus::io::warn`. Unix only, where the runtime ignores
/// `SIGPIPE`, so the write reports a broken pipe that `eprintln!` would have
/// turned into a panic (exit 101).
#[cfg(unix)]
#[test]
fn an_ignored_stdin_line_warns_without_failing_the_walk_when_stderr_is_gone() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    write_procedure_repo(
        tmp.path(),
        "ext",
        "# /ductus:ext\n\n## Instructions\n\n1. <!-- llm:writeCode --> Ask the LLM to write code.\n2. Invoke `gate-confirm` with a prompt naming the write.\n",
    );
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);

    let mut child = ductus_command(runtime_binary())
        .arg("exec")
        .arg("ext")
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(writer)
        .spawn()
        .expect("spawn runtime");

    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(
            b"\nnot an envelope\n\
              {\"type\":\"llm-response\",\"request-id\":\"req-0\",\"response\":{}}\n\
              {\"type\":\"gate-response\",\"request-id\":\"req-1\",\"confirmed\":true}\n\
              {\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"edits\":[],\"summary\":\"no-op\"}}\n\
              {\"type\":\"llm-response\",\"request-id\":\"req-9\",\"response\":{}}\n\
              {\"type\":\"gate-response\",\"request-id\":\"req-0\",\"confirmed\":true}\n\
              {\"type\":\"gate-response\",\"request-id\":\"req-2\",\"confirmed\":true}\n",
        )
        .unwrap();
    drop(stdin);

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "exit: {:?}", output.status);
    let types: Vec<String> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            serde_json::from_str::<Value>(line).unwrap()["type"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(
        types,
        vec![
            "llm-request",
            "progress",
            "gate-confirm",
            "progress",
            "complete"
        ]
    );
}

/// A host-supplied `request-id` on a response the walker ignores is shown
/// escaped on stderr, never raw: a newline in it must not begin a forged line
/// nor an ESC restyle the terminal (`BE-INPUT-011`), in `await_llm_response`'s
/// warning and in `await_gate_response`'s.
#[test]
fn an_ignored_responses_request_id_is_escaped_on_stderr() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    write_procedure_repo(
        tmp.path(),
        "ext",
        "# /ductus:ext\n\n## Instructions\n\n1. <!-- llm:writeCode --> Ask the LLM to write code.\n2. Invoke `gate-confirm` with a prompt naming the write.\n",
    );
    let mut child = ductus_command(runtime_binary())
        .arg("exec")
        .arg("ext")
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn runtime");
    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(
            b"{\"type\":\"llm-response\",\"request-id\":\"a\\nruntime: forged\\u001b[2J\",\"response\":{}}\n\
              {\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"edits\":[],\"summary\":\"no-op\"}}\n\
              {\"type\":\"gate-response\",\"request-id\":\"b\\nruntime: forged\\u001b[2J\",\"confirmed\":true}\n\
              {\"type\":\"gate-response\",\"request-id\":\"req-2\",\"confirmed\":true}\n",
        )
        .unwrap();
    drop(stdin);

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "exit: {:?}", output.status);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.contains('\u{1b}'), "{stderr:?}");
    assert!(
        !stderr
            .lines()
            .any(|line| line.starts_with("runtime: forged")),
        "{stderr:?}"
    );
    for (kind, id) in [("llm-response", 'a'), ("gate-response", 'b')] {
        let shown =
            format!("ignoring {kind} for request-id `{id}\\u000Aruntime: forged\\u001B[2J`");
        assert!(stderr.contains(&shown), "{shown} not in {stderr:?}");
    }
}

#[test]
fn exec_chains_bootstrap_primitives_extract_apply_merge() {
    ensure_binary_built();
    // Walks the back half of the bootstrap procedure end-to-end:
    // a synthetic ductus-exec target invokes extract-archive on a
    // committed-shape (test-built) tarball, then apply-manifest over
    // the staged tree, then merge-managed-block against CLAUDE.md
    // (the chain substitute-templates → merge-claude-md ran before
    // those two shims were retired by coverage-residue-cleanup).
    // The full procedure also includes fetch-archive (HTTP); that
    // first step needs a mock server and is deferred — its unit tests
    // cover hash-verification independently.
    let tmp = tempfile::tempdir().unwrap();

    // Build a tiny tarball inline so the fixture stays text-only in git.
    let tarball_path = tmp.path().join("framework.tar.gz");
    {
        let file = fs::File::create(&tarball_path).unwrap();
        let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(encoder);
        let template = b"# {project}\n\nProject: {project}\n";
        let mut header = tar::Header::new_gnu();
        header.set_size(template.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, "README.md", &template[..])
            .unwrap();
        builder.into_inner().unwrap().finish().unwrap();
    }

    // Write the synthetic procedure file under framework/bootstrap/.
    let bootstrap_dir = tmp.path().join("framework/bootstrap");
    fs::create_dir_all(&bootstrap_dir).unwrap();
    fs::write(
        bootstrap_dir.join("install.md"),
        "# /install\n\n## Instructions\n\n1. Invoke `extract-archive` against the staged tarball.\n2. Invoke `apply-manifest` to materialize the project files.\n3. Invoke `merge-managed-block` to install the managed block.\n",
    )
    .unwrap();

    // Seed the session with every arg the three primitives need, at the
    // consolidated `.ductus/session.toml` layout (spec 042) so this test
    // exercises new-layout resolution end-to-end through the exec walker's
    // `session_path` seed (legacy root `.govern.session.toml` fallback stays
    // covered by the parity fixtures and `specs_root_override`). The walker
    // reads this single repo-root-relative file regardless of AI CLI /
    // project name. `path` is repo-relative: merge-managed-block rejects
    // absolute paths (BE-INPUT-004) and resolves against the repo root — the
    // exec cwd, i.e. this tempdir.
    // The extraction dest must lie outside the working directory (cwd = this
    // tempdir), so it is a sibling staging tempdir, as `/ductus`'s `{tempdir}`
    // is (spec 022 task 17 q2). The input tarball stays under cwd — reading it
    // is not the write the bound closes.
    let staging = tempfile::tempdir().unwrap();
    let session_toml = format!(
        "archive = {archive:?}\n\
         dest = {dest:?}\n\
         source-root = {source_root:?}\n\
         target-root = {target_root:?}\n\
         path = \"CLAUDE.md\"\n\
         block = \"framework managed block\\nproject = acme\"\n\
         \n\
         [substitutions]\n\
         project = \"acme\"\n\
         \n\
         [[entries]]\n\
         source = \"README.md\"\n\
         dest = \"README.md\"\n\
         strategy = \"update\"\n",
        archive = tarball_path.to_string_lossy().to_string(),
        dest = staging.path().to_string_lossy().to_string(),
        source_root = staging.path().to_string_lossy().to_string(),
        target_root = tmp.path().join("project").to_string_lossy().to_string(),
    );
    let ductus_dir = tmp.path().join(".ductus");
    fs::create_dir_all(&ductus_dir).unwrap();
    let session_path = ductus_dir.join("session.toml");
    let mut sf = fs::File::create(&session_path).unwrap();
    sf.write_all(session_toml.as_bytes()).unwrap();

    let child = ductus_command(runtime_binary())
        .arg("exec")
        .arg("install")
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn runtime");
    let stderr = String::from_utf8_lossy(&child.stderr);
    assert!(
        child.status.success(),
        "exit {:?}\nstderr:\n{stderr}\nstdout:\n{}",
        child.status,
        String::from_utf8_lossy(&child.stdout)
    );

    // Verify the chain's observable effects:
    // - extract-archive wrote README.md into the staging dir
    // - apply-manifest wrote a substituted copy into the project dir
    // - merge-managed-block created CLAUDE.md with the managed block
    //   (html-comment style, `ductus-managed` marker — the defaults)
    assert!(staging.path().join("README.md").exists());
    let written = fs::read_to_string(tmp.path().join("project/README.md")).unwrap();
    assert!(
        written.contains("# acme") && written.contains("Project: acme"),
        "substitution didn't take effect: {written}"
    );
    let claude = fs::read_to_string(tmp.path().join("CLAUDE.md")).unwrap();
    assert!(
        claude.contains("<!-- BEGIN ductus-managed -->")
            && claude.contains("framework managed block")
            && claude.contains("project = acme"),
        "CLAUDE.md missing managed block:\n{claude}"
    );
}

#[test]
fn exec_resolves_bootstrap_procedure_under_framework_bootstrap() {
    ensure_binary_built();
    // Bootstrap procedures live at framework/bootstrap/<name>.md so the
    // /ductus installer can be invoked before any framework/commands/
    // files exist in the adopter's project. The runtime falls back to
    // this third candidate path when the first two don't resolve.
    let tmp = tempfile::tempdir().unwrap();
    let bootstrap_dir = tmp.path().join("framework/bootstrap");
    fs::create_dir_all(&bootstrap_dir).unwrap();
    fs::write(
        bootstrap_dir.join("ductus.md"),
        "# /ductus\n\n## Instructions\n\n1. Invoke `read-spec` against the targeted feature.\n",
    )
    .unwrap();

    let feature_dir = tmp.path().join("specs/001-basic");
    fs::create_dir_all(&feature_dir).unwrap();
    fs::write(
        feature_dir.join("spec.md"),
        "---\nstatus: clarified\ndependencies: []\n---\n\n# 001\n\nbody.\n",
    )
    .unwrap();

    let mut child = ductus_command(runtime_binary())
        .arg("exec")
        .arg("ductus")
        .arg("feature=001-basic")
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn runtime");
    drop(child.stdin.take());

    let stdout = child.stdout.take().unwrap();
    let mut envelopes: Vec<Value> = Vec::new();
    for line in BufReader::new(stdout).lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        envelopes.push(serde_json::from_str(&line).unwrap());
    }
    let status = child.wait().unwrap();
    assert!(status.success(), "exit: {status:?}");
    let types: Vec<&str> = envelopes
        .iter()
        .map(|v| v["type"].as_str().unwrap())
        .collect();
    assert_eq!(types, vec!["progress", "complete"]);
    assert_eq!(envelopes[0]["primitive"], "read-spec");
}

#[test]
fn exec_resolves_command_via_parameterized_host_block() {
    ensure_binary_built();
    // Pi-shaped adopter project — no `framework/commands/` tree,
    // command file at `.pi/prompts/acme-smoke.md`, `.govern.toml`
    // declares `[host] cli-config-dir = ".pi"` and `project = "acme"`.
    // With the parameterized lookup wired up, the runtime reads the
    // [host] block and resolves the installed candidate path accordingly;
    // without it, the candidate would be the hardcoded
    // `.claude/commands/ductus/smoke.md` (which doesn't exist in this
    // fixture) and the run would fail with "command file not found".
    let tmp = tempfile::tempdir().unwrap();
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exec-pi-legacy-host");
    copy_dir_recursive(&fixture, tmp.path());

    let mut child = ductus_command(runtime_binary())
        .arg("exec")
        .arg("smoke")
        .arg("feature=001-basic")
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn runtime");
    drop(child.stdin.take());

    let stdout = child.stdout.take().unwrap();
    let mut envelopes: Vec<Value> = Vec::new();
    for line in BufReader::new(stdout).lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        envelopes.push(serde_json::from_str(&line).unwrap());
    }
    let stderr_buf = child.stderr.take().unwrap();
    let stderr_str: String = BufReader::new(stderr_buf)
        .lines()
        .map_while(Result::ok)
        .collect::<Vec<_>>()
        .join("\n");
    let status = child.wait().unwrap();
    assert!(
        status.success(),
        "exit: {status:?}\nstderr:\n{stderr_str}\nenvelopes: {envelopes:?}"
    );
    let types: Vec<&str> = envelopes
        .iter()
        .map(|v| v["type"].as_str().unwrap())
        .collect();
    assert_eq!(types, vec!["progress", "complete"]);
    assert_eq!(envelopes[0]["primitive"], "read-spec");
}

/// An error the walker raises names the file the command was read from,
/// repo-relative, though that file is not the first candidate: `run_exec` hands
/// the walker the path it located (spec 022, `ErrorLocation.file`).
#[test]
fn exec_error_location_names_the_installed_command_file() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exec-pi-legacy-host");
    copy_dir_recursive(&fixture, tmp.path());

    let output = ductus_command(runtime_binary())
        .arg("exec")
        .arg("smoke")
        .arg("feature=999-nonexistent")
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn runtime");

    assert!(!output.status.success(), "expected nonzero exit");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let envelope: Value = stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|envelope| envelope["type"] == "error")
        .expect("an error envelope on stdout");
    assert_eq!(envelope["code"], "primitive-failure", "{envelope}");
    assert_eq!(
        envelope["location"]["file"], ".pi/prompts/acme-smoke.md",
        "location.file is the located command file, repo-relative: {envelope}"
    );
}

#[test]
fn exec_resolves_command_via_session_file_cli_config_dir() {
    ensure_binary_built();
    // Pi-shaped adopter project — no `framework/commands/` tree, command
    // file at `.pi/prompts/acme-smoke.md` (the `pi` layout is a flat
    // project-hyphenated `prompts/` directory, unlike claude-style's
    // `commands/{project}/`). The legacy `.govern.session.toml` carries
    // `cli-config-dir = ".pi"` and `.govern.toml` declares `project =
    // "acme"`. The runtime tries the claude-style `commands/` candidate
    // first (absent here), then the flat `prompts/` candidate, which
    // resolves. Without the session file's `cli-config-dir` the lookup would
    // fall back to `.claude` and fail with "command file not found".
    let tmp = tempfile::tempdir().unwrap();
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exec-pi-session");
    copy_dir_recursive(&fixture, tmp.path());

    let mut child = ductus_command(runtime_binary())
        .arg("exec")
        .arg("smoke")
        .arg("feature=001-basic")
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn runtime");
    drop(child.stdin.take());

    let stdout = child.stdout.take().unwrap();
    let mut envelopes: Vec<Value> = Vec::new();
    for line in BufReader::new(stdout).lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        envelopes.push(serde_json::from_str(&line).unwrap());
    }
    let stderr_buf = child.stderr.take().unwrap();
    let stderr_str: String = BufReader::new(stderr_buf)
        .lines()
        .map_while(Result::ok)
        .collect::<Vec<_>>()
        .join("\n");
    let status = child.wait().unwrap();
    assert!(
        status.success(),
        "exit: {status:?}\nstderr:\n{stderr_str}\nenvelopes: {envelopes:?}"
    );
    let types: Vec<&str> = envelopes
        .iter()
        .map(|v| v["type"].as_str().unwrap())
        .collect();
    assert_eq!(types, vec!["progress", "complete"]);
    assert_eq!(envelopes[0]["primitive"], "read-spec");
}

/// An installed command file that is a link leaving the project is refused
/// before it is read, and no step runs (spec 022 task 40, from 064's
/// analysis): the pi fixture's `.pi/prompts/acme-smoke.md`, linked to a copy
/// outside the project, which would otherwise walk to `complete`.
#[cfg(unix)]
#[test]
fn exec_refuses_a_command_file_linked_outside_the_project() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exec-pi-session");
    copy_dir_recursive(&fixture, tmp.path());
    let installed = tmp.path().join(".pi/prompts/acme-smoke.md");
    fs::copy(&installed, outside.path().join("acme-smoke.md")).unwrap();
    fs::remove_file(&installed).unwrap();
    std::os::unix::fs::symlink(outside.path().join("acme-smoke.md"), &installed).unwrap();

    let output = ductus_command(runtime_binary())
        .arg("exec")
        .arg("smoke")
        .arg("feature=001-basic")
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn runtime");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stdout.contains("command-file-outside-project"), "{stdout}");
    assert!(stderr.contains(".pi/prompts/acme-smoke.md"), "{stderr}");
    assert!(!stdout.contains("\"progress\""), "a step ran: {stdout}");
}

#[test]
fn exec_emits_terminal_error_envelope_on_unparseable_command_file() {
    ensure_binary_built();
    // A typo'd primitive (`read-spek`) in an otherwise new-format file is a
    // ParseError::Invalid. Per the protocol contract (spec 022 scenario
    // host-protocol-conformance), the exec surface must emit a terminal
    // `error` envelope on stdout — carrying the runtime version and a
    // version-mismatch note — before exiting non-zero in the 1-127 clean
    // operational band, never a message-less stderr-only failure.
    let tmp = tempfile::tempdir().unwrap();
    write_procedure_repo(
        tmp.path(),
        "broken",
        "# /ductus:broken\n\n## Instructions\n\n1. Invoke `read-spek` on the target.\n2. Invoke `read-tasks` to load tasks.\n",
    );

    let output = ductus_command(runtime_binary())
        .arg("exec")
        .arg("broken")
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn runtime");

    assert!(!output.status.success(), "expected nonzero exit");
    let code = output.status.code().expect("exit code");
    assert!(
        (1..=127).contains(&code),
        "exit stays in the clean-operational-error band, got {code}"
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let last_line = stdout
        .lines()
        .rfind(|l| !l.trim().is_empty())
        .expect("a terminal envelope on stdout");
    let envelope: Value =
        serde_json::from_str(last_line).expect("terminal line is a JSON envelope");
    assert_eq!(envelope["type"], "error");
    assert_eq!(envelope["code"], "parse-error");
    assert_eq!(
        envelope["location"]["file"], "framework/commands/broken.md",
        "location.file is repo-relative with `/` separators"
    );
    assert_eq!(
        envelope["runtime-version"],
        env!("CARGO_PKG_VERSION"),
        "error envelope carries the runtime version"
    );
    let message = envelope["message"].as_str().unwrap();
    assert!(
        message.contains("version mismatch"),
        "message notes the framework/runtime version-mismatch possibility: {message}"
    );
    assert!(
        message.contains("read-spek"),
        "message describes the parse failure: {message}"
    );
}

#[test]
fn exec_returns_nonzero_when_command_file_missing() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    let output = ductus_command(runtime_binary())
        .arg("exec")
        .arg("nonexistent")
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn runtime");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    let last_line = stdout
        .lines()
        .rfind(|l| !l.trim().is_empty())
        .expect("a terminal envelope on stdout");
    let envelope: Value =
        serde_json::from_str(last_line).expect("terminal line is a JSON envelope");
    assert_eq!(envelope["type"], "error");
    assert_eq!(envelope["code"], "command-not-found");
    let message = envelope["message"].as_str().unwrap();
    for tried in [
        "framework/commands/nonexistent.md",
        ".claude/commands/",
        "framework/bootstrap/nonexistent.md",
    ] {
        assert!(message.contains(tried), "{tried} is not in: {message}");
    }
}

/// A forwarded argument with no `=`, or an empty key, binds nothing, so
/// `ductus exec` refuses it before the command file is read (spec 022 task
/// 49): dropping it ran the command against the session's target and still
/// reported `complete`. A `key=value` argument beside it still runs.
#[test]
fn exec_refuses_an_argument_it_cannot_bind() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    write_procedure_repo(
        tmp.path(),
        "smoke",
        "# /ductus:smoke\n\n## Instructions\n\n1. Invoke `read-spec` against the target.\n",
    );
    let feature_dir = tmp.path().join("specs/001-basic");
    fs::create_dir_all(&feature_dir).unwrap();
    fs::write(
        feature_dir.join("spec.md"),
        "---\nstatus: clarified\ndependencies: []\n---\n\n# 001\n\nbody.\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        ductus_command(runtime_binary())
            .arg("exec")
            .arg("smoke")
            .args(args)
            .current_dir(tmp.path())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .expect("spawn runtime")
    };

    let bound = run(&["feature=001-basic"]);
    assert!(
        bound.status.success(),
        "a key=value argument runs: {}",
        String::from_utf8_lossy(&bound.stderr)
    );

    // Refused before the command file is read: a command with no file meets
    // the argument's refusal, never command-not-found.
    let absent = ductus_command(runtime_binary())
        .arg("exec")
        .arg("absent")
        .arg("001-basic")
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn runtime");
    let stdout = String::from_utf8_lossy(&absent.stdout);
    assert!(
        stdout.contains("\"invalid-argument\"") && !stdout.contains("command-not-found"),
        "the argument is refused before the command file is looked for: {stdout}"
    );

    for refused in ["001-basic", "=001-basic"] {
        let output = run(&["feature=001-basic", refused]);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{refused}: {stderr}");
        assert!(
            !stdout.contains("\"progress\""),
            "{refused}: a step ran: {stdout}"
        );
        let envelope: Value = serde_json::from_str(
            stdout
                .lines()
                .rfind(|l| !l.trim().is_empty())
                .expect("a terminal envelope on stdout"),
        )
        .expect("terminal line is a JSON envelope");
        assert_eq!(envelope["type"], "error", "{refused}");
        assert_eq!(envelope["code"], "invalid-argument", "{refused}");
        assert_eq!(envelope["runtime-version"], env!("CARGO_PKG_VERSION"));
        let message = envelope["message"].as_str().unwrap();
        assert!(
            message.contains(&format!("{refused:?}")),
            "the message names {refused}: {message}"
        );
    }
}

/// On macOS `mktemp -d -t` makes its directory in the per-user temp
/// directory whatever `TMPDIR` says, so `/ductus`'s `{tempdir}` lies outside
/// `std::env::temp_dir()` when `TMPDIR` points elsewhere. The staging check
/// accepts that directory too (spec 022 task 9): the binary, run with
/// `TMPDIR` pointing elsewhere, extracts into a directory `mktemp -d -t`
/// made.
#[cfg(target_os = "macos")]
#[test]
fn a_staging_directory_from_mktemp_t_is_accepted_whatever_tmpdir_says() {
    ensure_binary_built();
    let elsewhere = tempfile::tempdir().unwrap();
    let tmpdir = elsewhere.path().join("tmpdir");
    fs::create_dir_all(&tmpdir).unwrap();
    let made = Command::new("/usr/bin/mktemp")
        .args(["-d", "-t", "ductus-XXXXXX"])
        .env("TMPDIR", &tmpdir)
        .output()
        .unwrap();
    assert!(made.status.success(), "mktemp failed: {made:?}");
    let staging = PathBuf::from(String::from_utf8(made.stdout).unwrap().trim());
    assert!(
        !staging.starts_with(&tmpdir),
        "mktemp -t honoured TMPDIR, so this case does not arise: {}",
        staging.display()
    );
    let archive = staging.join("framework.tar.gz");
    {
        let file = fs::File::create(&archive).unwrap();
        let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(encoder);
        let body = b"# README\n";
        let mut header = tar::Header::new_gnu();
        header.set_size(body.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, "README.md", &body[..])
            .unwrap();
        builder.into_inner().unwrap().finish().unwrap();
    }
    let out = ductus_command(runtime_binary())
        .args(["extract-archive", "--archive"])
        .arg(&archive)
        .arg("--dest")
        .arg(staging.join("out"))
        .env("TMPDIR", &tmpdir)
        .current_dir(elsewhere.path())
        .output()
        .unwrap();
    let extracted = staging.join("out/README.md").is_file();
    fs::remove_dir_all(&staging).unwrap();
    assert!(
        out.status.success(),
        "a staging path mktemp -t made was refused: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        extracted,
        "the archive was not extracted into the staging path"
    );
}

/// A command name outside the slug grammar is refused before any path is built from it, so
/// `../commands/smoke` does not reach the `smoke.md` it would resolve to.
#[test]
fn exec_refuses_a_command_name_outside_the_slug_grammar() {
    let tmp = tempfile::tempdir().unwrap();
    write_procedure_repo(tmp.path(), "smoke", "# smoke\n");
    for name in ["../commands/smoke", "framework/commands/smoke", ".."] {
        let output = ductus_command(env!("CARGO_BIN_EXE_ductus"))
            .args(["exec", name])
            .current_dir(tmp.path())
            .output()
            .expect("binary runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{name}: {stderr}");
        assert!(stdout.contains("invalid-command-name"), "{name}: {stdout}");
        assert!(stderr.contains(name), "{name}: {stderr}");
        assert!(!stdout.contains("not found"), "{name}: reached a lookup");
    }
}

/// `ductus exec link` walks the shipped `/ductus:link` to its end: the
/// registration step's `registerService` request carries the `alias=` and
/// `repo=` arguments and names the fields left to prompt for, the canned
/// response is written through `register-service`, and the config gains the
/// `[services.<alias>]` table with every other byte kept (spec 022, scenario
/// `link-registration-is-an-extension-point`). A session target is set, and
/// its `path`, the spec directory, reaches neither the request nor the write.
#[test]
fn exec_link_walks_to_its_end_and_writes_the_registered_service() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    let command = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/link.md"),
    )
    .unwrap();
    write_procedure_repo(tmp.path(), "link", &command);
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    // The checkout exists, so the registration warns of nothing.
    fs::create_dir_all(tmp.path().join("api")).unwrap();
    let before = "[paths]\nspecs-root = \"specs\"\n\n[services.web]\nrepo = \"https://github.com/acme/web\"\npath = \"../web\"\n";
    fs::write(tmp.path().join(".ductus/config.toml"), before).unwrap();
    fs::write(
        tmp.path().join(".ductus/session.toml"),
        "feature = \"030-a\"\npath = \"specs/030-a\"\n",
    )
    .unwrap();

    let mut child = ductus_command(runtime_binary())
        .args([
            "exec",
            "link",
            "alias=api",
            "repo=https://github.com/acme/api",
        ])
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn runtime");
    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(
            b"{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"alias\":\"api\",\"repo\":\"https://github.com/acme/api\",\"path\":\"api\",\"description\":\"owns the data models\"}}\n",
        )
        .unwrap();
    drop(stdin);

    let stdout = child.stdout.take().unwrap();
    let envelopes: Vec<Value> = BufReader::new(stdout)
        .lines()
        .map(Result::unwrap)
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(&line).unwrap())
        .collect();
    let status = child.wait().unwrap();
    assert!(status.success(), "exit: {status:?}: {envelopes:?}");

    let request = &envelopes[0];
    assert_eq!(request["type"], "llm-request", "{envelopes:?}");
    assert_eq!(request["extension-point"], "registerService");
    assert_eq!(
        request["request"],
        serde_json::json!({
            "alias": "api",
            "repo": "https://github.com/acme/api",
            "missing": ["path", "description"],
            "registered": [{ "alias": "web", "repo": "https://github.com/acme/web" }]
        })
    );
    let messages: Vec<&str> = envelopes
        .iter()
        .filter_map(|envelope| envelope["message"].as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "received llm-response for `registerService`",
            "dispatching primitive `register-service`",
        ],
        "{envelopes:?}"
    );
    assert_eq!(
        envelopes.last().unwrap()["type"],
        "complete",
        "{envelopes:?}"
    );
    assert_eq!(
        fs::read_to_string(tmp.path().join(".ductus/config.toml")).unwrap(),
        format!(
            "{before}\n[services.api]\nrepo = \"https://github.com/acme/api\"\npath = \"api\"\ndescription = \"owns the data models\"\n"
        )
    );
}

/// A registration's warnings never refuse it, and under `exec` each reaches
/// the stream as one `progress` envelope naming `register-service` and the
/// step, before the walk completes (scenario
/// `link-registration-is-an-extension-point`: a duplicate repo is "warned and
/// allowed"). Here the repo is another alias's and the path has no directory,
/// and the registration is still written.
#[test]
fn exec_link_emits_a_registrations_warnings_as_progress() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    let command = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/link.md"),
    )
    .unwrap();
    write_procedure_repo(tmp.path(), "link", &command);
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    let before = "[services.web]\nrepo = \"https://github.com/acme/web\"\npath = \"../web\"\n";
    fs::write(tmp.path().join(".ductus/config.toml"), before).unwrap();

    let mut child = ductus_command(runtime_binary())
        .args(["exec", "link"])
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn runtime");
    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(
            b"{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"alias\":\"api\",\"repo\":\"https://github.com/acme/web\",\"path\":\"no-such-checkout\"}}\n",
        )
        .unwrap();
    drop(stdin);

    let stdout = child.stdout.take().unwrap();
    let envelopes: Vec<Value> = BufReader::new(stdout)
        .lines()
        .map(Result::unwrap)
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(&line).unwrap())
        .collect();
    let status = child.wait().unwrap();
    assert!(status.success(), "exit: {status:?}: {envelopes:?}");
    let warnings: Vec<&Value> = envelopes
        .iter()
        .filter(|envelope| {
            envelope["type"] == "progress"
                && envelope["primitive"] == "register-service"
                && envelope["message"]
                    .as_str()
                    .is_some_and(|text| !text.starts_with("dispatching"))
        })
        .collect();
    assert_eq!(warnings.len(), 2, "{envelopes:?}");
    assert!(
        warnings[0]["message"]
            .as_str()
            .unwrap()
            .contains("already registered as [services.web]"),
        "{envelopes:?}"
    );
    assert!(
        warnings[1]["message"]
            .as_str()
            .unwrap()
            .contains("resolves to no directory"),
        "{envelopes:?}"
    );
    for warning in &warnings {
        assert!(warning["step"].is_string(), "{warning}");
    }
    assert_eq!(
        envelopes.last().unwrap()["type"],
        "complete",
        "{envelopes:?}"
    );
    assert!(
        fs::read_to_string(tmp.path().join(".ductus/config.toml"))
            .unwrap()
            .contains("[services.api]"),
        "a warned registration is still written"
    );
}

/// A registration `register-service` refuses halts the walk at the
/// registration step with `primitive-failure`, located in the command file,
/// and writes nothing: here an alias the registry already holds.
#[test]
fn exec_link_halts_on_a_refused_registration_writing_nothing() {
    ensure_binary_built();
    let tmp = tempfile::tempdir().unwrap();
    let command = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/commands/link.md"),
    )
    .unwrap();
    write_procedure_repo(tmp.path(), "link", &command);
    fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
    let before = "[services.api]\nrepo = \"https://github.com/acme/old\"\npath = \"../old\"\n";
    fs::write(tmp.path().join(".ductus/config.toml"), before).unwrap();

    let mut child = ductus_command(runtime_binary())
        .args(["exec", "link"])
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn runtime");
    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(
            b"{\"type\":\"llm-response\",\"request-id\":\"req-1\",\"response\":{\"alias\":\"api\",\"repo\":\"https://github.com/acme/api\",\"path\":\"../api\"}}\n",
        )
        .unwrap();
    drop(stdin);

    let stdout = child.stdout.take().unwrap();
    let envelopes: Vec<Value> = BufReader::new(stdout)
        .lines()
        .map(Result::unwrap)
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(&line).unwrap())
        .collect();
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(1), "{envelopes:?}");
    let error = envelopes.last().unwrap();
    assert_eq!(error["type"], "error", "{envelopes:?}");
    assert_eq!(error["code"], "primitive-failure", "{envelopes:?}");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("already registered"),
        "{error}"
    );
    assert_eq!(
        error["location"]["file"], "framework/commands/link.md",
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(tmp.path().join(".ductus/config.toml")).unwrap(),
        before
    );
}

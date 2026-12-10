//! Shared helpers for integration test crates under `runtime/tests/`.
//!
//! Each `tests/*.rs` file compiles as its own integration-test binary,
//! so plain top-level helpers are not directly shareable. The
//! `tests/common/mod.rs` shape is the idiomatic Rust workaround: a
//! sub-module path that cargo does NOT auto-build as a test binary
//! (the `tests/foo.rs` shape would). Each integration test that needs
//! a helper does `mod common;` at the top of its file and imports the
//! symbols it uses.

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

pub mod corpus;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A runtime command with the session-identity variables removed (spec 062),
/// so a spawned process never depends on the shell running the suite — which
/// may itself carry a platform session id and would otherwise make every run
/// an identified process's (AGENTS.md, Gotchas). `CLAUDE_PROJECT_DIR`, the
/// root `ductus hook status` reads (spec 080), is removed for the same reason,
/// since a suite run from a Claude Code hook would inherit it. A test that
/// spawns the binary builds its command here, so the rule holds by
/// construction, and one that wants an identity or a root sets it on the
/// returned command; `concurrent_sessions.rs` alone builds its own, since it
/// sets each child's identity explicitly.
pub fn ductus_command(bin: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(bin);
    command
        .env_remove("DUCTUS_SESSION")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .env_remove("CLAUDE_PROJECT_DIR");
    command
}

/// Where a `cargo build --release` run from the crate puts the runtime. It follows
/// `CARGO_TARGET_DIR` as that build does: with the path fixed, a run under another
/// target directory built one binary and tested the one a previous build left behind,
/// so a change to the runtime's output passed until the next plain build.
pub fn release_binary() -> std::path::PathBuf {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| manifest.join("target"), |dir| manifest.join(dir));
    target
        .join("release")
        .join(format!("ductus{}", std::env::consts::EXE_SUFFIX))
}

/// A `git` command with the variables a git hook exports removed, so a test
/// that runs git in a fixture repository acts on the fixture and never on the
/// repository whose hook is running the suite. A commit from a linked
/// worktree hands its pre-commit hook an absolute `GIT_DIR` and
/// `GIT_INDEX_FILE`: inherited by a test, they make a fixture's `git init`
/// re-initialise the outer repository, its `git config` write the outer
/// config, and its `git add` stage into the outer index. This repository's
/// hook clears them before it runs `cargo test` (spec 017 task 49), and no
/// test relies on that: one that spawns git builds its command here, as one
/// that spawns the runtime builds it with [`ductus_command`], and one that
/// spawns a program that runs git itself passes its command through
/// [`without_git_hook_variables`].
pub fn git_command() -> Command {
    without_git_hook_variables(Command::new("git"))
}

/// `command` with the variables a git hook exports — `GIT_DIR`,
/// `GIT_WORK_TREE` and `GIT_INDEX_FILE` — removed, for a program that runs git
/// itself, such as an audit script or the interpreter running one, in a
/// fixture repository; see [`git_command`] for why.
pub fn without_git_hook_variables(mut command: Command) -> Command {
    command
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE");
    command
}

/// The repository this crate is built in: `runtime/`'s parent.
pub fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// `git` in the fixture repository `dir`, as the tests that commit through
/// the shipped hooks run it: blind to the user's global and system config, so
/// a `commit.gpgsign` or a hook setting there cannot decide a case, and to the
/// repository whose hook may be running this suite ([`git_command`]),
/// committing as a fixture identity, with no session identity for the runtime
/// the hook spawns.
pub fn fixture_git(dir: &Path, args: &[&str]) -> Output {
    git_command()
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("DUCTUS_SESSION")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
        ])
        .args(args)
        .output()
        .unwrap()
}

/// [`fixture_git`], asserting it succeeded; its standard output.
pub fn fixture_git_ok(dir: &Path, args: &[&str]) -> String {
    let output = fixture_git(dir, args);
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Write `content` to `rel` under `dir`, creating its parent directories.
pub fn write_file(dir: &Path, rel: &str, content: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

/// Recursively copy `src` into `dst`. Creates `dst` (and any missing
/// parents for nested files) as needed. Used to stage fixtures from
/// `runtime/tests/fixtures/<name>/` into a tempdir for write-side
/// integration tests.
pub fn copy_dir_recursive(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_recursive(&from, &to);
        } else {
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::copy(&from, &to).unwrap();
        }
    }
}

/// Render a fixture's spec files into the golden-comparison text form.
fn render_specs(specs: &[(String, String)]) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for (slug, body) in specs {
        let _ = write!(out, "=== {slug} ===\n{body}");
    }
    out
}

/// Compare rendered fixture output against `runtime/tests/golden/<dir>/<file>.md`.
///
/// Shared by the two `derive-*` golden suites, which produce the same shape and
/// previously carried byte-identical copies of this helper.
pub fn compare_golden(repo_root: &Path, dir: &str, file: &str, specs: &[(String, String)]) {
    let path = repo_root
        .join("runtime/tests/golden")
        .join(dir)
        .join(format!("{file}.md"));
    let actual = render_specs(specs);
    let expected = fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing golden {}; re-bless with BLESS=1", path.display()));
    assert_eq!(
        expected, actual,
        "golden mismatch for {file}\n--- expected ---\n{expected}\n--- actual ---\n{actual}"
    );
}

/// With `BLESS=1`, rewrite the golden from the current output. Deliberate
/// behavior changes only — see each suite's provenance note.
pub fn maybe_bless(repo_root: &Path, dir: &str, file: &str, specs: &[(String, String)]) {
    if std::env::var("BLESS").as_deref() != Ok("1") {
        return;
    }
    let out_dir = repo_root.join("runtime/tests/golden").join(dir);
    fs::create_dir_all(&out_dir).unwrap();
    fs::write(out_dir.join(format!("{file}.md")), render_specs(specs)).unwrap();
}

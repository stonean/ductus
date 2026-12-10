//! The shipped adopter pre-commit hook derives, labels and size-checks what a
//! `git commit -a` and a path-list commit (`git commit -- <paths>`) carry as
//! it does for a plain commit, and a path-list commit leaves the shared index
//! holding what it committed (spec 018).
//!
//! Git runs the hook against the index the commit records and names it in
//! `GIT_INDEX_FILE`: `.git/index.lock` under `-a`, a temporary
//! `next-index-*.lock` for a path list, while `.git/index` still holds what
//! was staged before. Each case builds an adopter-shaped repository with the
//! shipped outer and inner hooks and this build of the runtime behind
//! `.ductus/bin/ductus`, as `size_hook.rs` does, and commits through real
//! `git` each way, for a project at the repository's root and for one in a
//! subdirectory of it (spec 059), where a plain commit's relative
//! `GIT_INDEX_FILE` names a file from the work tree's root, not the
//! directory the hook runs in.
//!
//! Unix only: the hook is a bash script reached through a symbolic link to the
//! binary.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::{git_command, without_git_hook_variables};

const SPEC: &str = "specs/002-beta/spec.md";
const PART: &str = ".ductus/docs/system/storage.md";

/// How a commit names what it carries.
#[derive(Clone, Copy, Debug)]
enum Kind {
    /// `git add` then `git commit`: the hook's index is `.git/index`.
    Plain,
    /// `git commit -a`: the hook's index is `.git/index.lock`.
    All,
    /// `git commit -- <path>`: the hook's index is a temporary
    /// `next-index-*.lock`, and git holds the shared one as `index.lock`.
    PathList,
}

const KINDS: [Kind; 3] = [Kind::Plain, Kind::All, Kind::PathList];

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// `git` in `dir`, blind to the user's global and system config and to the
/// repository whose hook may be running this suite ([`git_command`]), with
/// no session identity for the runtime the hook spawns.
fn git(dir: &Path, args: &[&str]) -> Output {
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

fn git_ok(dir: &Path, args: &[&str]) -> String {
    let output = git(dir, args);
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Commit `rels`, paths from the work tree's root, the `kind` way, returning
/// whether the hook let it through and what it printed.
fn commit(repo: &Path, kind: Kind, rels: &[&str]) -> (bool, String) {
    let output = match kind {
        Kind::Plain => {
            git_ok(repo, &[&["add", "--"][..], rels].concat());
            git(repo, &["commit", "-q", "-m", "plain"])
        }
        Kind::All => git(repo, &["commit", "-q", "-a", "-m", "all"]),
        Kind::PathList => git(
            repo,
            &[&["commit", "-q", "-m", "path list", "--"][..], rels].concat(),
        ),
    };
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

fn write(dir: &Path, rel: &str, content: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn spec(slug: &str) -> String {
    format!(
        "---\nstatus: draft\ndependencies: []\nnext-criterion: 2\n---\n\n# {slug}\n\n\
         ## Acceptance Criteria\n\n- [ ] AC1: first\n"
    )
}

/// A committed repository at `repo` whose project sits at `repo/{place}` (the
/// root when `place` is empty), with the shipped hooks wired, two specs, and
/// an `AGENTS.md` and a `system.md` part of 150 bytes each, committed under a
/// 1,000-byte read size. With `limit`, the read size is then left at that
/// many bytes on disk, so both are already over it. Returns the project
/// directory.
fn adopter(repo: &Path, place: &str, limit: Option<usize>) -> PathBuf {
    git_ok(repo, &["init", "-q", "-b", "main", "."]);
    let project = if place.is_empty() {
        repo.to_path_buf()
    } else {
        repo.join(place)
    };
    let hooks = workspace_root().join("framework/bootstrap/hooks");
    fs::create_dir_all(project.join(".githooks")).unwrap();
    for hook in ["pre-commit", "ductus-pre-commit"] {
        fs::copy(hooks.join(hook), project.join(".githooks").join(hook)).unwrap();
    }
    fs::create_dir_all(project.join(".ductus/bin")).unwrap();
    std::os::unix::fs::symlink(
        env!("CARGO_BIN_EXE_ductus"),
        project.join(".ductus/bin/ductus"),
    )
    .unwrap();
    write(&project, ".gitignore", ".ductus/bin/\n.ductus/results/\n");
    write(
        &project,
        ".ductus/config.toml",
        "[artifacts]\nread-size-bytes = 1000\n",
    );
    write(&project, "specs/001-alpha/spec.md", &spec("001-alpha"));
    write(&project, SPEC, &spec("002-beta"));
    write(
        &project,
        "AGENTS.md",
        &format!("# Agents\n\n{}\n", "x".repeat(139)),
    );
    write(
        &project,
        "specs/system.md",
        "# System\n\nSee [storage](../.ductus/docs/system/storage.md).\n",
    );
    write(&project, PART, &"x".repeat(150));
    git_ok(repo, &["add", "."]);
    let hooks_path = if place.is_empty() {
        ".githooks".to_string()
    } else {
        format!("{place}/.githooks")
    };
    git_ok(repo, &["config", "core.hooksPath", &hooks_path]);
    let output = git(repo, &["commit", "-q", "-m", "seed"]);
    assert!(
        output.status.success(),
        "the seed must commit cleanly: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    if let Some(bytes) = limit {
        write(
            &project,
            ".ductus/config.toml",
            &format!("[artifacts]\nread-size-bytes = {bytes}\n"),
        );
    }
    project
}

/// `rel`, a path from the project root, named from the work tree's root.
fn from_work_tree(place: &str, rel: &str) -> String {
    if place.is_empty() {
        rel.to_string()
    } else {
        format!("{place}/{rel}")
    }
}

/// Each kind of commit of a spec edit linking a sibling and adding an
/// unlabelled criterion records the derived `dependencies:` and the label,
/// and leaves the index and the working tree matching what it committed.
fn derives_and_labels(place: &str) {
    for kind in KINDS {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let project = adopter(repo, place, None);
        let path = project.join(SPEC);
        let mut body = fs::read_to_string(&path).unwrap();
        body.push_str("\nSee [alpha](../001-alpha/spec.md).\n\n- [ ] a new criterion\n");
        fs::write(&path, body).unwrap();

        let rel = from_work_tree(place, SPEC);
        let (passed, stderr) = commit(repo, kind, &[&rel]);
        assert!(passed, "{kind:?} {place:?}: the commit must pass: {stderr}");
        let committed = git_ok(repo, &["show", &format!("HEAD:{rel}")]);
        assert!(
            committed.contains("dependencies: [001-alpha]"),
            "{kind:?} {place:?}: the derived dependencies were not committed:\n{committed}"
        );
        assert!(
            committed.contains("- [ ] AC2: a new criterion"),
            "{kind:?} {place:?}: the criterion was not labelled:\n{committed}"
        );
        let status = git_ok(repo, &["status", "--porcelain"]);
        assert!(
            status.is_empty(),
            "{kind:?} {place:?}: the index or the tree disagrees with HEAD:\n{status}"
        );
    }
}

/// Each kind of commit growing an `AGENTS.md` and a part already over the read
/// size is refused, naming each.
fn refuses_growth(place: &str) {
    for kind in KINDS {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let project = adopter(repo, place, Some(100));
        write(
            &project,
            "AGENTS.md",
            &format!("# Agents\n\n{}\n", "x".repeat(160)),
        );
        write(&project, PART, &"x".repeat(165));

        let agents = from_work_tree(place, "AGENTS.md");
        let part = from_work_tree(place, PART);
        let (passed, stderr) = commit(repo, kind, &[&agents, &part]);
        assert!(
            !passed,
            "{kind:?} {place:?}: growing an over-limit AGENTS.md and part must be refused"
        );
        for named in [
            "AGENTS.md is 171 bytes staged (HEAD copy 150 bytes)",
            &format!("{PART} is 165 bytes staged (HEAD copy 150 bytes)"),
        ] {
            assert!(
                stderr.contains(named),
                "{kind:?} {place:?}: {named} not in: {stderr}"
            );
        }
    }
}

#[test]
fn every_kind_of_commit_derives_and_labels_what_it_carries() {
    derives_and_labels("");
}

#[test]
fn every_kind_of_commit_derives_and_labels_in_a_subdirectory_project() {
    derives_and_labels("proj");
}

#[test]
fn every_kind_of_commit_refuses_growth_past_the_read_size() {
    refuses_growth("");
}

#[test]
fn every_kind_of_commit_refuses_growth_in_a_subdirectory_project() {
    refuses_growth("proj");
}

/// A hook handed a path-list commit's temporary index with no shared
/// `index.lock` beside it says so and writes none: an `index.lock` it created
/// would stop every later git command in the repository until removed.
#[test]
fn a_path_list_index_with_no_shared_lock_is_reported_and_none_is_written() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let project = adopter(repo, "", None);
    let path = project.join(SPEC);
    let mut body = fs::read_to_string(&path).unwrap();
    body.push_str("\n- [ ] a new criterion\n");
    fs::write(&path, body).unwrap();
    git_ok(repo, &["add", "--", SPEC]);
    let temporary = repo.join(".git/next-index-1.lock");
    fs::copy(repo.join(".git/index"), &temporary).unwrap();

    let output =
        without_git_hook_variables(Command::new(project.join(".githooks/ductus-pre-commit")))
            .current_dir(repo)
            .env("GIT_INDEX_FILE", &temporary)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("DUCTUS_SESSION")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .output()
            .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "the hook must pass: {stderr}");
    assert!(
        stderr.contains("index.lock is missing"),
        "the missing shared index is not reported: {stderr}"
    );
    assert!(
        !repo.join(".git/index.lock").exists(),
        "the hook wrote a shared index.lock git never held"
    );
}

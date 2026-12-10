//! The `--staged` readers read `GIT_INDEX_FILE` once, at startup
//! (`CFG-ENV-001`; spec 018), where `main` captures it with
//! `init_index_file_env`. Without the capture the variable is read again at
//! each read of the pending commit's index, so only a test that changes it
//! between the capture and the read can tell the two apart. This is that test,
//! in a process of its own: the capture is a process-global `OnceLock`, and the
//! environment is changed in place.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use ductus::primitives::check_artifact_size::run;
use ductus::primitives::init_index_file_env;
use ductus::schema::primitives::CheckArtifactSizeArgs;

use common::{fixture_git_ok, git_command, write_file};

#[test]
fn the_index_file_is_the_one_the_process_started_with() {
    let repo = tempfile::tempdir().unwrap();
    let dir = repo.path();
    fixture_git_ok(dir, &["init", "-q", "-b", "main", "."]);
    write_file(dir, "AGENTS.md", "# Agents\n");
    fixture_git_ok(dir, &["add", "AGENTS.md"]);
    fixture_git_ok(dir, &["commit", "-q", "-m", "seed"]);

    // A second index in the git directory, as git names one for a path-list
    // commit, staging `AGENTS.md` grown past the default read size; the
    // repository's own index still holds the committed copy.
    let index = dir.join(".git/next-index-1.lock");
    std::fs::copy(dir.join(".git/index"), &index).unwrap();
    write_file(dir, "AGENTS.md", &"x".repeat(60_001));
    let staged = git_command()
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_INDEX_FILE", &index)
        .args(["add", "AGENTS.md"])
        .status()
        .unwrap();
    assert!(staged.success());

    temp_env::with_var("GIT_INDEX_FILE", Some(index.as_os_str()), || {
        init_index_file_env();
    });
    // The variable is gone by the time the size check reads the index.
    let args = CheckArtifactSizeArgs {
        feature: None,
        project_files: true,
        staged: true,
    };
    let result = temp_env::with_var_unset("GIT_INDEX_FILE", || run(&args, dir)).unwrap();
    let agents = result
        .project
        .expect("the project-file half")
        .project_files
        .into_iter()
        .find(|file| file.path == "AGENTS.md")
        .expect("AGENTS.md is measured");
    assert_eq!(
        agents.bytes,
        Some(60_001),
        "the size check read the index named when the process started"
    );
}

//! End-to-end golden tests for `derive-references`.
//!
//! Companion to `derive_dependencies_golden.rs`; the provenance note there
//! applies here too, to the goldens that predate spec 030's task 17: each was
//! blessed from a run of `.ductus/scripts/gen-cross-service-refs.sh` over the
//! same fixture and written only after a byte-equality assertion against the
//! primitive passed. The six task 17 added or renamed
//! (`refs-wrong-root-harvested.md`, `refs-scenario-link.md`,
//! `refs-mistyped-file.md`, `refs-directory-link.md`, `refs-no-feature-dir.md`
//! and `refs-unreachable-anchored-only.md`) were blessed from the primitive
//! itself, against the scenario `malformed-and-scenario-links-are-reported`,
//! since no script was left to compare with.
//!
//! This generator has more surface than the dependency one — a `[services]`
//! registry, two root-matching tiers, branch refs of any number of segments, repo
//! normalization, an inline-code exclusion the other does not have, and an
//! absent-when-empty write rule. Each is a place behavior could silently
//! shift, so each has a case.

#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

use git2::{IndexAddOption, Repository, Signature};

mod common;
use common::ductus_command;

struct SpecFile {
    slug: &'static str,
    body: &'static str,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn write(path: &Path, body: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, body).unwrap();
}

/// Stand up a git repo with `specs`, an optional config, and optional
/// sibling checkouts (each `(relative path, its own specs-root)`).
fn build_fixture(
    dir: &Path,
    specs_root: &str,
    specs: &[SpecFile],
    config: Option<&str>,
    checkouts: &[(&str, &str)],
) {
    let repository = Repository::init(dir).unwrap();
    if let Some(config_body) = config {
        write(&dir.join(".ductus/config.toml"), config_body);
    }
    for (rel, root) in checkouts {
        write(
            &dir.join(rel).join(".ductus/config.toml"),
            &format!("[paths]\nspecs-root = \"{root}\"\n"),
        );
    }
    for spec in specs {
        write(
            &dir.join(specs_root).join(spec.slug).join("spec.md"),
            spec.body,
        );
    }
    let mut index = repository.index().unwrap();
    index.add_all(["*"], IndexAddOption::DEFAULT, None).unwrap();
    index.write().unwrap();
    let tree_id = index.write_tree().unwrap();
    let tree = repository.find_tree(tree_id).unwrap();
    let sig = Signature::now("Test", "test@example.com").unwrap();
    repository
        .commit(Some("HEAD"), &sig, &sig, "fixture", &tree, &[])
        .unwrap();
}

fn run_primitive(dir: &Path, flags: &[&str]) -> serde_json::Value {
    run_primitive_checked(dir, flags).1
}

/// Returns `(exit code, payload)`. The exit code carries the CLI's blocking
/// contract — non-zero on drift under `--dry-run`, which is the CI check.
fn run_primitive_checked(dir: &Path, flags: &[&str]) -> (i32, serde_json::Value) {
    let output = ductus_command(env!("CARGO_BIN_EXE_ductus"))
        .arg("derive-references")
        .args(flags)
        .current_dir(dir)
        .output()
        .expect("binary runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("primitive emitted non-JSON: {e}\n--- stdout ---\n{stdout}"));
    (output.status.code().unwrap_or(-1), value)
}

fn read_specs(dir: &Path, specs_root: &str, specs: &[SpecFile]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = specs
        .iter()
        .map(|spec| {
            let path = dir.join(specs_root).join(spec.slug).join("spec.md");
            (spec.slug.to_string(), fs::read_to_string(path).unwrap())
        })
        .collect();
    out.sort();
    out
}

/// Build the fixture, run the primitive, and assert the output matches the
/// golden byte for byte.
fn assert_golden(
    name: &str,
    specs: &[SpecFile],
    config: Option<&str>,
    checkouts: &[(&str, &str)],
) -> (serde_json::Value, String) {
    let dir = tempfile::tempdir().unwrap();
    build_fixture(dir.path(), "specs", specs, config, checkouts);
    let result = run_primitive(dir.path(), &["--write"]);
    let produced = read_specs(dir.path(), "specs", specs);
    common::maybe_bless(
        &repo_root(),
        "derive-generators",
        &format!("refs-{name}"),
        &produced,
    );
    common::compare_golden(
        &repo_root(),
        "derive-generators",
        &format!("refs-{name}"),
        &produced,
    );
    (result, produced[0].1.clone())
}

const CONFIG_CHECKED_OUT: &str = "\
[services.api]
repo = \"https://github.com/acme/api\"
path = \"checkouts/api\"
";

const CONFIG_NOT_CHECKED_OUT: &str = "\
[services.api]
repo = \"https://github.com/acme/api\"
path = \"checkouts/absent\"
";

fn spec_with(body: &str) -> String {
    format!("---\nstatus: done\ndependencies: []\n---\n\n{body}\n")
}

#[test]
fn registered_service_with_matching_root_agrees() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [u](https://github.com/acme/api/specs/003-user/spec.md)\n",
    }];
    let (result, body) = assert_golden(
        "registered-matching-root",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "specs")],
    );
    assert_eq!(result["registered-services"], 1);
    assert!(body.contains("service: api"), "{body}");
    assert!(body.contains("spec: 003-user"), "{body}");
}

#[test]
fn reachable_checkout_harvests_the_wrong_root_segment_with_a_target() {
    // The referenced service renamed its root to `governance` (spec 040), so
    // a `specs/` URL for it is aimed at one of its specs by a path that does
    // not exist: the link is harvested with its path as `target`, and
    // `resolve-references` reports it `broken` (spec 030, scenario
    // `malformed-and-scenario-links-are-reported`).
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [wrong](https://github.com/acme/api/specs/003-user/spec.md)\n\
               [right](https://github.com/acme/api/governance/004-order/spec.md)\n",
    }];
    let (_, body) = assert_golden(
        "wrong-root-harvested",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "governance")],
    );
    assert!(
        body.contains("    spec: 003-user\n    target: specs/003-user/spec.md\n"),
        "{body}"
    );
    assert!(
        body.contains("    spec: 004-order\n---\n"),
        "the right-root link gained a target: {body}"
    );
}

#[test]
fn a_scenario_link_is_harvested_with_its_path_after_the_branch_ref() {
    // The scenario link is its own entry beside the spec's, written twice and
    // recorded once; the anchor and the branch ref are not the target's.
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [s](https://github.com/acme/api/blob/main/specs/003-user/scenarios/edge.md#behavior)\n\
               [again](https://github.com/acme/api/specs/003-user/scenarios/edge.md)\n\
               [spec](https://github.com/acme/api/specs/003-user/spec.md)\n",
    }];
    let (_, body) = assert_golden(
        "scenario-link",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "specs")],
    );
    assert_eq!(body.matches("spec: 003-user").count(), 2, "{body}");
    assert_eq!(body.matches("target:").count(), 1, "{body}");
    assert!(
        body.contains("target: specs/003-user/scenarios/edge.md\n"),
        "{body}"
    );
}

#[test]
fn a_mistyped_file_name_is_harvested_so_it_can_be_broken() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [typo](https://github.com/acme/api/specs/003-user/specc.md)\n",
    }];
    let (_, body) = assert_golden(
        "mistyped-file",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "specs")],
    );
    assert!(body.contains("target: specs/003-user/specc.md\n"), "{body}");
}

#[test]
fn a_bare_directory_link_is_the_specs_own_entry() {
    // With and without the trailing `/`, and beside the `spec.md` link: one
    // entry, `{service, spec}` with no `target`, as a `spec.md` link makes.
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [d](https://github.com/acme/api/tree/main/specs/003-user)\n\
               [e](https://github.com/acme/api/specs/003-user/)\n\
               [f](https://github.com/acme/api/specs/003-user/spec.md#goals)\n",
    }];
    let (_, body) = assert_golden(
        "directory-link",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "specs")],
    );
    assert_eq!(body.matches("spec: 003-user").count(), 1, "{body}");
    assert!(!body.contains("target:"), "{body}");
}

#[test]
fn a_link_with_no_feature_directory_stays_out_of_the_index() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [readme](https://github.com/acme/api/blob/main/README.md)\n\
               [root](https://github.com/acme/api/specs/README.md)\n\
               [src](https://github.com/acme/api/blob/main/src/main.rs)\n\
               [other](https://github.com/acme/api/src/003-user/notes.md)\n",
    }];
    let (_, body) = assert_golden(
        "no-feature-dir",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "specs")],
    );
    assert!(
        !body.contains("references:"),
        "a navigational link was harvested: {body}"
    );
}

#[test]
fn an_unreachable_checkout_harvests_only_the_anchored_shape() {
    // The root cannot be read, so a scenario link has no ground to be called
    // aimed at a spec, and no `target` is written for the one that is.
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [s](https://github.com/acme/api/specs/003-user/scenarios/edge.md)\n\
               [d](https://github.com/acme/api/specs/004-order)\n\
               [w](https://github.com/acme/api/anything/005-cart/spec.md)\n",
    }];
    let (_, body) = assert_golden(
        "unreachable-anchored-only",
        &specs,
        Some(CONFIG_NOT_CHECKED_OUT),
        &[],
    );
    assert!(body.contains("spec: 005-cart"), "{body}");
    assert!(!body.contains("spec: 003-user"), "{body}");
    assert!(!body.contains("spec: 004-order"), "{body}");
    assert!(!body.contains("target:"), "{body}");
}

/// What the shipped adopter CI runs on a runner with no sibling checkout: an
/// index a run reading the checkout derived and committed passes the
/// report-only check, exit 0 with nothing written, `--write` leaves the tree
/// clean, and the result names the spec not examined for the service
/// (scenario `unreachable-services-keep-their-entries`).
#[test]
fn an_index_derived_with_the_checkout_passes_the_sync_check_without_it() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [s](https://github.com/acme/api/blob/main/specs/003-user/scenarios/edge.md)\n\
               [d](https://github.com/acme/api/tree/main/specs/004-order)\n\
               [w](https://github.com/acme/api/blob/main/docs/005-cart/spec.md)\n",
    }];
    let dir = tempfile::tempdir().unwrap();
    build_fixture(
        dir.path(),
        "specs",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "specs")],
    );
    let (code, with) = run_primitive_checked(dir.path(), &["--write"]);
    assert_eq!(
        (code, &with["drift"]),
        (0, &serde_json::json!(true)),
        "{with}"
    );
    assert!(with.get("not-examined").is_none(), "{with}");
    let derived = fs::read_to_string(dir.path().join("specs/001-a/spec.md")).unwrap();
    assert!(
        derived.contains("    target: specs/003-user/scenarios/edge.md\n"),
        "{derived}"
    );
    // The contributor commits the derived index; the CI checkout holds no
    // sibling checkout.
    let repository = Repository::open(dir.path()).unwrap();
    let mut index = repository.index().unwrap();
    index.add_path(Path::new("specs/001-a/spec.md")).unwrap();
    index.write().unwrap();
    let tree = repository.find_tree(index.write_tree().unwrap()).unwrap();
    let sig = Signature::now("Test", "test@example.com").unwrap();
    let parent = repository.head().unwrap().peel_to_commit().unwrap();
    repository
        .commit(Some("HEAD"), &sig, &sig, "derive", &tree, &[&parent])
        .unwrap();
    fs::remove_dir_all(dir.path().join("checkouts")).unwrap();

    let unread = serde_json::json!([{ "spec": "specs/001-a/spec.md", "service": "api" }]);
    let (code, check) = run_primitive_checked(dir.path(), &[]);
    assert_eq!(code, 0, "{check}");
    assert_eq!(check["drift"], false, "{check}");
    assert_eq!(check["not-examined"], unread, "{check}");
    assert_eq!(check["not-examined-count"], 1, "{check}");
    let (code, write) = run_primitive_checked(dir.path(), &["--write"]);
    assert_eq!(
        (code, &write["drift"]),
        (0, &serde_json::json!(false)),
        "{write}"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("specs/001-a/spec.md")).unwrap(),
        derived
    );
    assert!(
        repository
            .statuses(None)
            .unwrap()
            .iter()
            .all(|entry| entry.path().ok() != Some("specs/001-a/spec.md")),
        "the derived index changed"
    );
}

#[test]
fn unreachable_checkout_accepts_any_root_segment() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [a](https://github.com/acme/api/anything/003-user/spec.md)\n",
    }];
    let (_, body) = assert_golden(
        "unreachable-permissive",
        &specs,
        Some(CONFIG_NOT_CHECKED_OUT),
        &[],
    );
    assert!(body.contains("service: api"), "{body}");
    assert!(body.contains("spec: 003-user"), "{body}");
}

#[test]
fn unregistered_repo_records_a_null_service() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [x](https://github.com/other/thing/specs/003-user/spec.md)\n",
    }];
    let (_, body) = assert_golden("unregistered", &specs, Some(CONFIG_CHECKED_OUT), &[]);
    assert!(body.contains("service: null"), "{body}");
    assert!(body.contains("spec: 003-user"), "{body}");
}

#[test]
fn branch_refs_collapse_to_one_reference() {
    // A ref holding `/` is a branch ref too (spec 030, tasks 19 and 21): `d`
    // and `e` each name a spec no one-segment link names, so the block holds
    // their entries only when their refs are read whole.
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [a](https://github.com/acme/api/blob/main/specs/003-user/spec.md)\n\
               [b](https://github.com/acme/api/tree/v2/specs/003-user/spec.md)\n\
               [c](https://github.com/acme/api/specs/003-user/spec.md)\n\
               [d](https://github.com/acme/api/blob/release/1.2/specs/004-order/spec.md)\n\
               [e](https://github.com/acme/api/-/tree/feature/x/specs/005-cart/spec.md)\n",
    }];
    let (_, body) = assert_golden(
        "branch-refs",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "specs")],
    );
    assert_eq!(body.matches("spec: 003-user").count(), 1, "{body}");
    assert!(body.contains("service: api"), "{body}");
    for spec in ["spec: 004-order", "spec: 005-cart"] {
        assert!(body.contains(spec), "{body}");
    }
    assert!(!body.contains("service: null"), "{body}");
}

#[test]
fn a_backticked_link_is_not_a_reference() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               Example: `[x](https://github.com/acme/api/specs/003-user/spec.md)`\n",
    }];
    let (_, body) = assert_golden(
        "backticked",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "specs")],
    );
    assert!(
        !body.contains("references:"),
        "backticked link harvested: {body}"
    );
}

#[test]
fn relative_sibling_links_are_never_references() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [b](../002-b/spec.md) and [c](specs/003-c/spec.md)\n",
    }];
    let (_, body) = assert_golden("relative", &specs, Some(CONFIG_CHECKED_OUT), &[]);
    assert!(!body.contains("references:"), "{body}");
}

#[test]
fn the_shared_exclusions_apply() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               ```\n[f](https://github.com/acme/api/specs/003-a/spec.md)\n```\n\n\
               > [q](https://github.com/acme/api/specs/004-b/spec.md)\n\n\
               ## See also\n\n\
               [n](https://github.com/acme/api/specs/005-c/spec.md)\n",
    }];
    let (_, body) = assert_golden(
        "exclusions",
        &specs,
        Some(CONFIG_CHECKED_OUT),
        &[("checkouts/api", "specs")],
    );
    assert!(
        !body.contains("references:"),
        "an excluded link was harvested: {body}"
    );
}

#[test]
fn a_stale_block_is_removed_when_the_last_link_goes() {
    // Absent-when-empty. The spec starts carrying a block its body no longer
    // justifies; both implementations must delete it outright.
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\nreferences:\n  - service: api\n    spec: 003-user\nnext-criterion: 2\n---\n\nno links now\n",
    }];
    let (_, body) = assert_golden("stale-removed", &specs, Some(CONFIG_CHECKED_OUT), &[]);
    assert!(
        !body.contains("references:"),
        "stale block survived: {body}"
    );
    assert!(body.contains("next-criterion: 2"), "key consumed: {body}");
}

#[test]
fn block_placement_without_a_dependencies_key_agrees() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\n---\n\n\
               [x](https://github.com/other/thing/specs/003-user/spec.md)\n",
    }];
    let (_, body) = assert_golden("no-deps-key", &specs, Some(CONFIG_CHECKED_OUT), &[]);
    assert!(body.contains("references:"), "{body}");
    assert!(body.contains("spec: 003-user"), "{body}");
}

#[test]
fn repo_normalization_agrees_on_git_suffix_and_trailing_slash() {
    let config = "\
[services.api]
repo = \"https://github.com/acme/api.git\"
path = \"checkouts/absent\"
";
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [x](https://github.com/acme/api/specs/003-user/spec.md)\n",
    }];
    let (_, body) = assert_golden("normalization", &specs, Some(config), &[]);
    assert!(
        body.contains("service: api"),
        "a .git-suffixed repo failed to match: {body}"
    );
}

#[test]
fn ordering_and_dedup_agree() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [d](https://github.com/acme/api/specs/009-z/spec.md)\n\
               [b](https://github.com/other/x/specs/004-b/spec.md)\n\
               [a](https://github.com/acme/api/specs/003-a/spec.md)\n\
               [dup](https://github.com/acme/api/specs/003-a/spec.md)\n",
    }];
    let (_, body) = assert_golden("ordering", &specs, Some(CONFIG_NOT_CHECKED_OUT), &[]);
    let first = body.find("003-a").unwrap();
    let second = body.find("004-b").unwrap();
    let third = body.find("009-z").unwrap();
    assert!(first < second && second < third, "wrong order:\n{body}");
    assert_eq!(body.matches("spec: 003-a").count(), 1, "{body}");
}

#[test]
fn no_config_means_every_reference_is_null_and_the_registry_is_reported_empty() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [x](https://github.com/acme/api/specs/003-user/spec.md)\n",
    }];
    let (result, body) = assert_golden("no-config", &specs, None, &[]);
    assert_eq!(
        result["registered-services"], 0,
        "an absent config must be distinguishable from a populated one: {result}"
    );
    assert!(body.contains("service: null"), "{body}");
}

#[test]
fn spec_and_plan_files_are_matched() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [x](https://github.com/other/t/specs/003-user/spec-and-plan.md)\n",
    }];
    let (_, body) = assert_golden("spec-and-plan", &specs, Some(CONFIG_CHECKED_OUT), &[]);
    assert!(body.contains("spec: 003-user"), "{body}");
}

#[test]
fn staged_scoping_agrees() {
    let specs = [
        SpecFile {
            slug: "001-a",
            body: "---\nstatus: done\ndependencies: []\n---\n\nnothing\n",
        },
        SpecFile {
            slug: "002-b",
            body: "---\nstatus: done\ndependencies: []\n---\n\nnothing\n",
        },
    ];
    let build = |dir: &Path| {
        build_fixture(dir, "specs", &specs, Some(CONFIG_CHECKED_OUT), &[]);
        for slug in ["001-a", "002-b"] {
            write(
                &dir.join("specs").join(slug).join("spec.md"),
                "---\nstatus: done\ndependencies: []\n---\n\n\
                 [x](https://github.com/other/t/specs/003-user/spec.md)\n",
            );
        }
        let repository = Repository::open(dir).unwrap();
        let mut index = repository.index().unwrap();
        index.add_path(Path::new("specs/001-a/spec.md")).unwrap();
        index.write().unwrap();
    };

    let rust_dir = tempfile::tempdir().unwrap();
    build(rust_dir.path());

    let result = run_primitive(rust_dir.path(), &["--write", "--staged"]);
    let rust_specs = read_specs(rust_dir.path(), "specs", &specs);
    assert!(
        rust_specs[0].1.contains("references:"),
        "staged spec not rewritten"
    );
    assert!(
        !rust_specs[1].1.contains("references:"),
        "unstaged spec was rewritten: {}",
        rust_specs[1].1
    );
    // The walk spans every tracked spec; `--staged` filters only the write.
    assert_eq!(result["examined"], 2, "{result}");
    // The unstaged spec was examined and found drifted, so it is reported
    // rather than folded into the silence of a clean run.
    assert_eq!(
        result["unwritten"][0], "specs/002-b/spec.md",
        "drifted-but-unstaged spec not reported: {result}"
    );
}

/// A spec tracked in the index but deleted from the worktree cannot be read,
/// so counting it in `examined` would assert a subject the run never inspected
/// — the QUAL-CLAIM-001 shape 022's own review flagged against this primitive.
#[test]
fn a_tracked_but_absent_spec_is_named_not_counted() {
    let specs = [
        SpecFile {
            slug: "001-a",
            body: "---\nstatus: done\ndependencies: []\n---\n\nnothing\n",
        },
        SpecFile {
            slug: "002-b",
            body: "---\nstatus: done\ndependencies: []\n---\n\nnothing\n",
        },
    ];
    let dir = tempfile::tempdir().unwrap();
    build_fixture(dir.path(), "specs", &specs, Some(CONFIG_CHECKED_OUT), &[]);

    // Delete one from the worktree without staging the deletion: git ls-files
    // still lists it.
    fs::remove_file(dir.path().join("specs/002-b/spec.md")).unwrap();

    let result = run_primitive(dir.path(), &[]);
    assert_eq!(
        result["absent"][0], "specs/002-b/spec.md",
        "absent spec not named: {result}"
    );
    assert_eq!(
        result["examined"], 1,
        "examined counted a spec that was never read: {result}"
    );
}

/// A `[services]` alias rename drifts every referencing spec while leaving
/// those specs untouched — so none of them is ever staged, and a run that
/// narrowed its enumeration to the staged set could never see them. An
/// adopter carried dead references for nine commits behind exactly this,
/// with the pre-commit hook reporting the tree in sync every time.
///
/// This is the case that distinguishes `references:` from `dependencies:`:
/// the registry is a second input, so drift here does not imply an edit.
#[test]
fn a_service_rename_drifts_specs_nobody_touched() {
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\nreferences:\n  \
               - service: api\n    spec: 003-user\n---\n\n\
               [x](https://github.com/acme/api/specs/003-user/spec.md)\n",
    }];

    let dir = tempfile::tempdir().unwrap();
    build_fixture(dir.path(), "specs", &specs, Some(CONFIG_CHECKED_OUT), &[]);

    // Baseline: the committed tree is in sync.
    let before = run_primitive(dir.path(), &[]);
    assert_eq!(before["drift"], false, "fixture not in sync: {before}");

    // Rename the alias, same repo URL. Stage only the config — spec 001 is
    // never edited, so it cannot be staged.
    write(
        &dir.path().join(".ductus/config.toml"),
        "[services.svc-api]\nrepo = \"https://github.com/acme/api\"\npath = \"checkouts/api\"\n",
    );
    let repository = Repository::open(dir.path()).unwrap();
    let mut index = repository.index().unwrap();
    index.add_path(Path::new(".ductus/config.toml")).unwrap();
    index.write().unwrap();

    let result = run_primitive(dir.path(), &["--staged"]);
    assert_eq!(
        result["unwritten"][0], "specs/001-a/spec.md",
        "registry-rename drift went unreported under --staged: {result}"
    );
    assert_eq!(result["examined"], 1, "{result}");
    // Nothing is written: the spec is not staged, and that rule is unchanged.
    assert_eq!(result["updated"].as_array().unwrap().len(), 0, "{result}");
}

#[test]
fn report_only_is_the_default_and_never_writes() {
    let dir = tempfile::tempdir().unwrap();
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [x](https://github.com/other/t/specs/003-user/spec.md)\n",
    }];
    build_fixture(dir.path(), "specs", &specs, Some(CONFIG_CHECKED_OUT), &[]);
    let before = fs::read_to_string(dir.path().join("specs/001-a/spec.md")).unwrap();

    let (code, result) = run_primitive_checked(dir.path(), &[]);
    assert_ne!(
        code, 0,
        "a report-only run with drift must fail the CI check"
    );

    assert_eq!(
        fs::read_to_string(dir.path().join("specs/001-a/spec.md")).unwrap(),
        before,
        "a run without --write touched the tree"
    );
    assert_eq!(result["drift"], true);
    assert_eq!(result["wrote"], false);
}

#[test]
fn a_second_run_is_a_no_op() {
    let dir = tempfile::tempdir().unwrap();
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [x](https://github.com/other/t/specs/003-user/spec.md)\n",
    }];
    build_fixture(dir.path(), "specs", &specs, Some(CONFIG_CHECKED_OUT), &[]);

    assert_eq!(run_primitive(dir.path(), &["--write"])["drift"], true);
    let converged = fs::read_to_string(dir.path().join("specs/001-a/spec.md")).unwrap();
    let second = run_primitive(dir.path(), &["--write"]);
    assert_eq!(
        second["drift"], false,
        "second run reported drift: {second}"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("specs/001-a/spec.md")).unwrap(),
        converged
    );
}

#[test]
fn dependencies_frontmatter_is_never_touched() {
    // The two indexes are strictly distinct (spec 030). This primitive must
    // leave `dependencies:` byte-identical even while rewriting around it.
    let dir = tempfile::tempdir().unwrap();
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: [002-b, 003-c]\n---\n\n\
               [x](https://github.com/other/t/specs/003-user/spec.md)\n",
    }];
    build_fixture(dir.path(), "specs", &specs, Some(CONFIG_CHECKED_OUT), &[]);
    run_primitive(dir.path(), &["--write"]);
    let body = fs::read_to_string(dir.path().join("specs/001-a/spec.md")).unwrap();
    assert!(body.contains("dependencies: [002-b, 003-c]"), "{body}");
    let _ = spec_with("");
}

#[test]
fn an_unterminated_frontmatter_block_is_reported_not_silently_skipped() {
    // QUAL-CLAIM-001: the spec is reachable and still goes underived, so an
    // zero `updated-count` must not read as examined-and-clean.
    let dir = tempfile::tempdir().unwrap();
    let specs = [SpecFile {
        slug: "001-a",
        // Frontmatter opened, never closed, and no `dependencies:` key — the
        // splice has neither anchor.
        body: "---\nstatus: done\n\n[x](https://github.com/other/t/specs/003-user/spec.md)\n",
    }];
    build_fixture(dir.path(), "specs", &specs, Some(CONFIG_CHECKED_OUT), &[]);
    let before = fs::read_to_string(dir.path().join("specs/001-a/spec.md")).unwrap();

    let result = run_primitive(dir.path(), &["--write"]);

    assert_eq!(
        fs::read_to_string(dir.path().join("specs/001-a/spec.md")).unwrap(),
        before,
        "an unparseable spec must not be rewritten"
    );
    assert_eq!(
        result["unparseable"][0], "specs/001-a/spec.md",
        "unparseable spec was silently skipped: {result}"
    );
    assert_eq!(result["updated"].as_array().unwrap().len(), 0, "{result}");
    assert_eq!(result["drift"], false);
}

#[test]
fn a_well_formed_corpus_reports_nothing_unparseable() {
    // The other half of the pair: empty `unparseable` has to mean something,
    // so it must be reachable on a clean corpus.
    let dir = tempfile::tempdir().unwrap();
    let specs = [SpecFile {
        slug: "001-a",
        body: "---\nstatus: done\ndependencies: []\n---\n\n\
               [x](https://github.com/other/t/specs/003-user/spec.md)\n",
    }];
    build_fixture(dir.path(), "specs", &specs, Some(CONFIG_CHECKED_OUT), &[]);
    let result = run_primitive(dir.path(), &["--write"]);
    assert_eq!(
        result["unparseable"].as_array().unwrap().len(),
        0,
        "{result}"
    );
    assert_eq!(result["drift"], true);
}

/// A key no reader recognizes, in a section this primitive reads, is written
/// to stderr by name, once, and the run still completes with its result
/// (spec 019). That a second read of the section writes nothing more is
/// `config_keys`' own unit test.
#[test]
fn an_unknown_config_key_warns_once_on_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let specs = [
        SpecFile {
            slug: "001-a",
            body: "---\nstatus: done\ndependencies: []\n---\n\n\
                   [u](https://github.com/acme/api/specs/003-user/spec.md)\n",
        },
        SpecFile {
            slug: "002-b",
            body: "---\nstatus: done\ndependencies: []\n---\n\n\
                   [u](https://github.com/acme/api/specs/004-team/spec.md)\n",
        },
    ];
    let config = "[services.api]\nrepo = \"https://github.com/acme/api\"\npath = \"../api\"\nurl = \"x\"\n\
                  [paths]\nspec-root = \"x\"\n";
    build_fixture(dir.path(), "specs", &specs, Some(config), &[]);
    let output = ductus_command(env!("CARGO_BIN_EXE_ductus"))
        .arg("derive-references")
        .current_dir(dir.path())
        .output()
        .expect("binary runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let result: serde_json::Value = serde_json::from_str(&stdout).expect("a JSON result");
    assert_eq!(result["examined"], 2, "{result}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    for key in ["[services.api] url", "[paths] spec-root"] {
        let line = format!("ductus: unknown config key: {key} (");
        assert_eq!(stderr.matches(&line).count(), 1, "{key}: {stderr}");
    }
    assert!(
        stderr.contains("— this version of ductus does not read it"),
        "{stderr}"
    );
}

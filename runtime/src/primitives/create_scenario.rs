//! `create-scenario` — write a new `scenarios/{slug}.md` file under a feature.
//!
//! Mirrors the scenario-creation phase of `/elaborate` (and, post-spec-023,
//! `/amend`'s scenario branch): writes a single file with `section` frontmatter
//! and prose body sections atomically via tempfile + rename, creating the
//! `scenarios/` subdirectory when absent. Refuses to overwrite an existing
//! scenario, exclusively: the rename never replaces a file, so of two calls
//! racing on one slug exactly one writes (BE-RACE-003; spec 022, task 33).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::primitives::{PrimitiveError, Result, rel_path, validate_slug, write_new_atomic};
use crate::schema::primitives::{CreateScenarioArgs, CreateScenarioResult};

/// Execute the `create-scenario` primitive.
///
/// `args.feature_path` is resolved relative to `repo`. The scenario file lands
/// at `{repo}/{feature_path}/scenarios/{slug}.md`. The atomic write pattern
/// leaves the destination unchanged on a crash mid-write; the orphaned
/// tempfile is the only recovery artifact. The write is also exclusive
/// ([`write_new_atomic`]): a file already at the destination, including one
/// another call created after this one began, is refused and left as it is.
///
/// # Errors
///
/// Returns [`PrimitiveError::FeaturePathNotFound`] when the resolved feature
/// directory does not exist, [`PrimitiveError::ScenarioConflict`] when a
/// file already lives at the destination path, or [`PrimitiveError::Io`]
/// for filesystem failures during the write.
pub fn run(args: &CreateScenarioArgs, repo: &Path) -> Result<CreateScenarioResult> {
    super::validate_feature_path(repo, &args.feature_path)?;
    validate_slug(&args.slug)?;
    let feature_dir = repo.join(&args.feature_path);
    // Refuse a feature path under an agent config directory or a host-protected
    // path, as `append-task` does (spec 022 tasks 11 and 20).
    super::host_config::check_no_destination(repo, &feature_dir, &args.feature_path)?;
    if !feature_dir.is_dir() {
        return Err(PrimitiveError::FeaturePathNotFound {
            path: PathBuf::from(&args.feature_path),
        });
    }

    let scenarios_dir = feature_dir.join("scenarios");
    let dest = scenarios_dir.join(format!("{}.md", args.slug));
    let body = render(args);
    if !write_new_atomic(&dest, &body)? {
        return Err(PrimitiveError::ScenarioConflict {
            path: PathBuf::from(rel_path(&dest, repo)),
        });
    }
    Ok(CreateScenarioResult {
        created: rel_path(&dest, repo),
    })
}

/// Render the scenario markdown body. The shape mirrors
/// `framework/templates/spec/scenario.md`: frontmatter, H1 from the slug, the
/// caller-assembled `body` (the `## Context` … `## Edge Cases` markdown), then
/// the auto-appended Open Questions / Resolved Questions scaffolding. Framing
/// stays with the primitive; section decomposition is the LLM's job, done
/// in-context and handed over as one `body` payload.
fn render(args: &CreateScenarioArgs) -> String {
    let title = title_from_slug(&args.slug);
    let mut out = String::new();
    out.push_str("---\n");
    let _ = writeln!(out, "section: {}", yaml_quoted(&args.section));
    out.push_str("---\n\n");
    let _ = writeln!(out, "# {title}\n");
    out.push_str(args.body.trim());
    out.push_str("\n\n");
    out.push_str("## Open Questions\n\n");
    out.push_str("*None — captured during scenario authoring.*\n\n");
    out.push_str("## Resolved Questions\n\n");
    out.push_str("*None yet.*\n");
    out
}

/// Serialize `value` as a double-quoted YAML scalar. JSON string escaping
/// is a strict subset of YAML's double-quoted scalar syntax, so
/// `serde_json` yields text any YAML parser reads back verbatim —
/// embedded `"` and `\` in the `section` argument no longer corrupt the
/// frontmatter (scenario primitive-robustness-hardening). Plain sections
/// render exactly as before (`section: "Follow-on scenarios"`). The
/// fallback arm is unreachable for strings; it exists to satisfy the
/// crate's no-unwrap policy without panicking.
fn yaml_quoted(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| format!("\"{value}\""))
}

/// Capitalize the slug's first character for the H1 heading. Hyphens are
/// preserved so the H1 mirrors the slug ("ask-consolidation" → "Ask-consolidation");
/// existing ductus scenarios follow this pattern. Callers are free to edit
/// the H1 afterward for a more descriptive title.
fn title_from_slug(slug: &str) -> String {
    let mut chars = slug.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect::<String>(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn args(feature_path: &str, slug: &str, edge_cases: Option<&str>) -> CreateScenarioArgs {
        // The LLM assembles the section markdown in-context and hands it over
        // as one `body` payload; `edge_cases` toggles the optional third
        // section so the retrofit still exercises with/without Edge Cases.
        let mut body = String::from(
            "## Context\n\nUpstream may time out.\n\n\
             ## Behavior\n\nClient retries up to three times.",
        );
        if let Some(edge) = edge_cases {
            body.push_str("\n\n## Edge Cases\n\n");
            body.push_str(edge);
        }
        CreateScenarioArgs {
            feature_path: feature_path.into(),
            slug: slug.into(),
            section: "Follow-on scenarios".into(),
            body,
        }
    }

    fn make_feature(tmp: &Path, feature_path: &str) {
        fs::create_dir_all(tmp.join(feature_path)).unwrap();
    }

    #[test]
    fn writes_scenario_with_full_sections() {
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        let result = run(
            &args("specs/042-foo", "retry-on-timeout", Some("Network jitter.")),
            tmp.path(),
        )
        .unwrap();
        assert_eq!(
            result.created,
            "specs/042-foo/scenarios/retry-on-timeout.md"
        );
        let body = fs::read_to_string(
            tmp.path()
                .join("specs/042-foo/scenarios/retry-on-timeout.md"),
        )
        .unwrap();
        assert!(body.starts_with("---\nsection: \"Follow-on scenarios\"\n---\n"));
        assert!(body.contains("# Retry-on-timeout"));
        assert!(body.contains("## Context\n\nUpstream may time out."));
        assert!(body.contains("## Behavior\n\nClient retries up to three times."));
        assert!(body.contains("## Edge Cases\n\nNetwork jitter."));
        assert!(body.contains("## Open Questions"));
        assert!(body.contains("## Resolved Questions"));
    }

    #[test]
    fn omits_edge_cases_section_when_absent() {
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        run(&args("specs/042-foo", "simple", None), tmp.path()).unwrap();
        let body =
            fs::read_to_string(tmp.path().join("specs/042-foo/scenarios/simple.md")).unwrap();
        assert!(!body.contains("## Edge Cases"));
        assert!(body.contains("## Behavior"));
    }

    #[test]
    fn creates_scenarios_subdirectory_when_absent() {
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        assert!(!tmp.path().join("specs/042-foo/scenarios").exists());
        run(&args("specs/042-foo", "first", None), tmp.path()).unwrap();
        assert!(tmp.path().join("specs/042-foo/scenarios").is_dir());
    }

    #[test]
    fn refuses_when_slug_already_exists() {
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        run(&args("specs/042-foo", "dupe", None), tmp.path()).unwrap();
        let err = run(&args("specs/042-foo", "dupe", None), tmp.path()).unwrap_err();
        match err {
            PrimitiveError::ScenarioConflict { path } => {
                // The project-relative path, as the success arm reports it,
                // never the absolute one.
                assert_eq!(path, PathBuf::from("specs/042-foo/scenarios/dupe.md"));
                assert_eq!(
                    PrimitiveError::ScenarioConflict { path }.to_string(),
                    "scenario already exists: specs/042-foo/scenarios/dupe.md"
                );
            }
            other => panic!("expected ScenarioConflict, got {other:?}"),
        }
    }

    /// A scenario that appears after a call began is never replaced: the
    /// create is exclusive, so of many calls racing on one slug exactly one
    /// writes and every other is refused, the file holding the winner's body.
    /// An exists-then-rename lets every racer through, each replacing the last
    /// (BE-RACE-003; spec 022, task 33).
    #[test]
    fn calls_racing_on_one_slug_create_it_once() {
        use std::sync::{Arc, Barrier};
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        let racers = 16;
        let barrier = Arc::new(Barrier::new(racers));
        let repo = Arc::new(tmp.path().to_path_buf());
        let handles: Vec<_> = (0..racers)
            .map(|n| {
                let barrier = Arc::clone(&barrier);
                let repo = Arc::clone(&repo);
                std::thread::spawn(move || {
                    let mut a = args("specs/042-foo", "raced", None);
                    a.section = format!("Racer {n}");
                    barrier.wait();
                    (n, run(&a, &repo))
                })
            })
            .collect();
        let outcomes: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        let winners: Vec<usize> = outcomes
            .iter()
            .filter(|(_, r)| r.is_ok())
            .map(|(n, _)| *n)
            .collect();
        assert_eq!(winners.len(), 1, "exactly one call creates the scenario");
        for (_, outcome) in outcomes.iter().filter(|(_, r)| r.is_err()) {
            assert!(
                matches!(outcome, Err(PrimitiveError::ScenarioConflict { .. })),
                "{outcome:?}"
            );
        }
        let text = fs::read_to_string(tmp.path().join("specs/042-foo/scenarios/raced.md")).unwrap();
        assert!(
            text.contains(&format!("section: \"Racer {}\"", winners[0])),
            "the file holds the winner's body: {text}"
        );
    }

    #[test]
    fn refuses_when_feature_path_is_missing() {
        let tmp = tempdir().unwrap();
        let err = run(&args("specs/999-nope", "x", None), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::FeaturePathNotFound { .. }));
    }

    #[test]
    #[cfg(unix)]
    fn a_failed_write_leaves_no_destination_and_no_tempfile() {
        use crate::primitives::unwritable_dir::{entries, while_unwritable};
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        let scenarios_dir = tmp.path().join("specs/042-foo/scenarios");
        fs::create_dir_all(&scenarios_dir).unwrap();
        let before = entries(&scenarios_dir);
        let err = while_unwritable(&scenarios_dir, || {
            run(&args("specs/042-foo", "interrupted", None), tmp.path())
        })
        .unwrap_err();
        assert!(matches!(err, PrimitiveError::Io { .. }), "{err:?}");
        assert!(!scenarios_dir.join("interrupted.md").exists());
        assert_eq!(
            before,
            entries(&scenarios_dir),
            "a tempfile was left behind"
        );
    }

    /// Minimal frontmatter shape for the YAML round-trip assertion.
    #[derive(serde::Deserialize)]
    struct SectionFm {
        section: String,
    }

    #[test]
    fn section_with_quotes_and_backslashes_yields_valid_yaml() {
        // Scenario primitive-robustness-hardening: `"` / `\` in the
        // section argument previously landed unescaped inside the
        // double-quoted scalar, corrupting the frontmatter.
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        let mut a = args("specs/042-foo", "escaped", None);
        a.section = r#"Authentication "flow" \ test"#.into();
        run(&a, tmp.path()).unwrap();

        let body =
            fs::read_to_string(tmp.path().join("specs/042-foo/scenarios/escaped.md")).unwrap();
        let (fm, _rest) =
            crate::primitives::split_frontmatter(&body, Path::new("escaped.md")).unwrap();
        let parsed: SectionFm =
            serde_norway::from_str(fm).expect("frontmatter must stay valid YAML");
        assert_eq!(
            parsed.section, r#"Authentication "flow" \ test"#,
            "section must round-trip verbatim through the YAML"
        );
    }

    #[test]
    fn plain_section_renders_exactly_as_before() {
        // The escaping change must not alter the shipped shape for
        // ordinary sections.
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        run(&args("specs/042-foo", "plain", None), tmp.path()).unwrap();
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/scenarios/plain.md")).unwrap();
        assert!(body.starts_with("---\nsection: \"Follow-on scenarios\"\n---\n"));
    }

    #[test]
    fn title_from_slug_capitalizes_first_letter_preserving_hyphens() {
        assert_eq!(title_from_slug("ask-consolidation"), "Ask-consolidation");
        assert_eq!(title_from_slug("retry"), "Retry");
        assert_eq!(title_from_slug(""), "");
    }

    #[test]
    fn refuses_when_slug_contains_path_separator() {
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        let err = run(&args("specs/042-foo", "../escape", None), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidSlug { .. }));
    }

    #[test]
    fn refuses_when_slug_starts_with_dot() {
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        let err = run(&args("specs/042-foo", ".hidden", None), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidSlug { .. }));
    }

    #[test]
    fn refuses_when_feature_path_has_parent_component() {
        let tmp = tempdir().unwrap();
        make_feature(tmp.path(), "specs/042-foo");
        let err = run(&args("specs/../target", "x", None), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }));
    }

    /// A feature path under an agent config directory or a host-protected path
    /// is refused (spec 022 tasks 11 and 20), as for `append-task`.
    #[test]
    fn refuses_a_feature_path_under_a_config_or_protected_directory() {
        let tmp = tempdir().unwrap();
        for path in [".claude/commands", ".git", ".vscode"] {
            make_feature(tmp.path(), path);
            let err = run(&args(path, "x", None), tmp.path()).unwrap_err();
            assert!(
                matches!(&err, PrimitiveError::InvalidPath { reason, .. }
                    if reason.contains("task 11") || reason.contains("task 20")),
                "{path}: {err:?}"
            );
        }
    }
}

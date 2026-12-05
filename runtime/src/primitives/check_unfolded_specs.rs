//! `check-unfolded-specs` — branch-scoped specs still present in the tree.
//!
//! A branch-scoped directory (`1234.1-slug`) is a staging form: it exists so
//! two branches can each create a spec without claiming the same sequential
//! number, and it is discharged by fold-back into the upstream spec its
//! `folds-into:` names (spec 051). Nothing runs on the merge itself, so the
//! merge that ends a branch's life leaves its staging directories behind and
//! says nothing about them. This check is what notices.
//!
//! Read-only but for the list file past the read size, and it **reports
//! rather than repairs**: which upstream section
//! a spec's content belongs in is a judgement `/{project}:fold` puts to the
//! operator, not one a scan can make.
//!
//! A `folds-into` naming a spec absent from this working tree is reported as
//! declared, not as broken. That absence is the feature's normal case before
//! a merge — a branch-scoped spec exists *because* upstream moved, so its
//! target usually lives on the upstream branch — and this check cannot see
//! the tree that would settle it. Existence is enforced at fold-back by
//! `retire-feature`, which runs after the merge, in the first tree holding
//! both.
//!
//! Defined by `specs/051-branch-scoped-spec-numbering/spec.md` (AC21).

use std::path::Path;

use crate::primitives::{
    FeatureForm, PrimitiveError, Result, list_feature_dirs, parse_feature_dir, read_text,
    split_frontmatter,
};
use crate::schema::paths;
use crate::schema::primitives::{
    CheckUnfoldedSpecsArgs, CheckUnfoldedSpecsResult, Frontmatter, ListsForm, UnfoldedSpec,
};

/// Execute the `check-unfolded-specs` primitive: [`compute`], returned inline
/// while it fits `[artifacts] read-size-bytes`, and past it with `unfolded` in
/// the file it names and only its count inline (`bounded_lists::place`; spec
/// 080, AC7).
///
/// # Errors
///
/// Every error [`compute`] returns, and those `bounded_lists::place` returns
/// for a malformed read size or a list file that cannot be written.
pub fn run(args: &CheckUnfoldedSpecsArgs, repo: &Path) -> Result<CheckUnfoldedSpecsResult> {
    let (unfolded, examined) = compute(args, repo)?;
    let lists = serde_json::json!({ "unfolded": unfolded });
    let mut result = CheckUnfoldedSpecsResult {
        unfolded_count: unfolded.len(),
        unfolded: Some(unfolded),
        examined,
        form: ListsForm::Inline,
        lists_file: None,
    };
    if let Some(file) = super::bounded_lists::place(
        repo,
        "check-unfolded-specs",
        super::bounded_lists::ALL_SPECS,
        &result,
        &lists,
    )? {
        result.form = ListsForm::File;
        result.unfolded = None;
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// Every surviving branch-scoped spec, whole, with the count of feature
/// directories scanned.
///
/// # Errors
///
/// Returns [`PrimitiveError::MissingSpecFile`] when a branch-scoped feature
/// directory lacks a `spec.md` (the naming convention promises one),
/// [`PrimitiveError::Io`] when that file is unreadable or the spec root exists
/// and cannot be listed, or
/// [`PrimitiveError::Yaml`] when its frontmatter is malformed. Halting there
/// rather than skipping is deliberate: this check's whole output is what each
/// surviving spec declares, so a directory whose declaration could not be read
/// has no honest row — and dropping it silently would understate the very
/// backlog the check exists to report. By the same stance
/// [`PrimitiveError::InvalidPath`] halts it for a spec root, or a branch-scoped
/// directory's `spec.md`, that is or runs through a symbolic link leaving the
/// project: the directory names it lists are committed state the code turns
/// into a path, so it is contained before it is listed or opened
/// (`BE-INPUT-004`), and a directory it refuses has no honest row either.
pub(crate) fn compute(
    _args: &CheckUnfoldedSpecsArgs,
    repo: &Path,
) -> Result<(Vec<UnfoldedSpec>, u32)> {
    let layout = paths::Paths::load(repo)?;
    let specs_dir = repo.join(&layout.specs_root);

    let mut unfolded: Vec<UnfoldedSpec> = Vec::new();

    let listed = list_feature_dirs(repo, &layout.specs_root)?;
    // A directory whose name is not UTF-8 is sequential by its name alone,
    // since the branch-scoped form holds its identifier and slug to the ASCII
    // slug grammar, so it is judged without being opened, and counted.
    let mut examined = u32::try_from(listed.undecodable.len()).unwrap_or(u32::MAX);
    for slug in listed.decoded {
        // Counted before the form check: `examined` bounds the claim by the
        // corpus that was walked, so a sequential directory contributes to
        // "we looked at 47 features and none of them staged" even though it
        // can never be a finding.
        examined = examined.saturating_add(1);
        let Some(FeatureForm::BranchScoped { identifier, .. }) = parse_feature_dir(&slug) else {
            continue;
        };

        super::validate_contained(repo, &format!("{}/{slug}/spec.md", layout.specs_root))?;
        let spec_path = specs_dir.join(&slug).join("spec.md");
        if !spec_path.is_file() {
            return Err(PrimitiveError::MissingSpecFile {
                root: layout.specs_root.clone(),
                feature: slug,
            });
        }
        let content = read_text(&spec_path)?;
        let (fm_text, _body) = split_frontmatter(&content, &spec_path)?;
        let frontmatter: Frontmatter =
            serde_norway::from_str(fm_text).map_err(|source| PrimitiveError::Yaml {
                path: spec_path.clone(),
                source,
            })?;

        unfolded.push(UnfoldedSpec {
            feature: slug,
            identifier,
            folds_into: frontmatter.folds_into,
            status: frontmatter.status,
        });
    }

    Ok((unfolded, examined))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::run;
    use crate::primitives::PrimitiveError;
    use crate::schema::primitives::CheckUnfoldedSpecsArgs;
    use std::fs;
    use std::path::Path;

    /// Write a feature directory with a `spec.md` carrying `frontmatter`.
    fn write_spec(repo: &Path, feature: &str, frontmatter: &str) {
        let dir = repo.join("specs").join(feature);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("spec.md"),
            format!("---\n{frontmatter}---\n\n# {feature}\n"),
        )
        .unwrap();
    }

    #[test]
    fn a_corpus_without_branch_scoped_specs_is_empty_but_examined() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", "status: done\ndependencies: []\n");
        write_spec(tmp.path(), "051-beta", "status: draft\ndependencies: []\n");

        let result = run(&CheckUnfoldedSpecsArgs {}, tmp.path()).unwrap();

        assert_eq!(
            result.unfolded.as_deref().unwrap(),
            [] as [crate::schema::primitives::UnfoldedSpec; 0]
        );
        // The distinction the count exists for: examined-and-clean, not
        // nothing-was-looked-at.
        assert_eq!(result.examined, 2);
    }

    #[test]
    fn an_empty_corpus_is_distinguishable_from_a_clean_one() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs")).unwrap();

        let result = run(&CheckUnfoldedSpecsArgs {}, tmp.path()).unwrap();

        assert_eq!(
            result.unfolded.as_deref().unwrap(),
            [] as [crate::schema::primitives::UnfoldedSpec; 0]
        );
        assert_eq!(result.examined, 0);
    }

    #[test]
    fn each_surviving_branch_scoped_spec_reports_its_declared_target() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "050-alpha", "status: done\ndependencies: []\n");
        write_spec(
            tmp.path(),
            "1234.1-widget-cache",
            "status: in-progress\ndependencies: []\nfolds-into: 050-alpha\n",
        );
        write_spec(
            tmp.path(),
            "proj-77.2-eviction",
            "status: draft\ndependencies: []\nfolds-into: 099-not-in-this-tree\n",
        );

        let result = run(&CheckUnfoldedSpecsArgs {}, tmp.path()).unwrap();

        assert_eq!(result.examined, 3);
        let rows: Vec<(&str, &str, Option<&str>, &str)> = result
            .unfolded
            .as_deref()
            .unwrap()
            .iter()
            .map(|s| {
                (
                    s.feature.as_str(),
                    s.identifier.as_str(),
                    s.folds_into.as_deref(),
                    s.status.as_str(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            vec![
                (
                    "1234.1-widget-cache",
                    "1234",
                    Some("050-alpha"),
                    "in-progress"
                ),
                // A target absent from this tree is still a declaration, not
                // a finding: the tree that would resolve it is the one this
                // branch forked from.
                (
                    "proj-77.2-eviction",
                    "proj-77",
                    Some("099-not-in-this-tree"),
                    "draft"
                ),
            ]
        );
    }

    /// A staging spec at `done` still owes its fold, so it is reported, with
    /// its status. That is the ordinary state, not an exception: a pending
    /// fold never holds `done`, and the fold is run after it (spec 051
    /// scenario `a-pending-fold-never-holds-done`).
    #[test]
    fn a_done_staging_spec_is_reported_with_its_status() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(
            tmp.path(),
            "1234.1-shipped",
            "status: done\ndependencies: []\nfolds-into: 099-not-in-this-tree\n",
        );

        let result = run(&CheckUnfoldedSpecsArgs {}, tmp.path()).unwrap();

        assert_eq!(result.unfolded_count, 1);
        assert_eq!(
            result.unfolded.as_deref().unwrap()[0].feature,
            "1234.1-shipped"
        );
        assert_eq!(result.unfolded.as_deref().unwrap()[0].status, "done");
    }

    #[test]
    fn a_spec_that_declares_no_target_reports_none_rather_than_vanishing() {
        let tmp = tempfile::tempdir().unwrap();
        write_spec(
            tmp.path(),
            "1234.1-standalone",
            "status: draft\ndependencies: []\n",
        );

        let result = run(&CheckUnfoldedSpecsArgs {}, tmp.path()).unwrap();

        assert_eq!(result.unfolded_count, 1);
        assert_eq!(result.unfolded.as_deref().unwrap()[0].folds_into, None);
    }

    #[test]
    fn a_branch_scoped_directory_without_a_spec_halts_rather_than_underreporting() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs/1234.1-empty")).unwrap();

        let err = run(&CheckUnfoldedSpecsArgs {}, tmp.path()).unwrap_err();

        assert!(
            matches!(err, PrimitiveError::MissingSpecFile { ref feature, .. } if feature == "1234.1-empty"),
            "unexpected error: {err:?}"
        );
    }

    /// A branch-scoped directory that is a link leaving the project halts the
    /// check, and its `spec.md` is not read: the directory beyond the link is
    /// well formed, so only the screen makes the run refuse it.
    #[cfg(unix)]
    #[test]
    fn a_branch_scoped_directory_that_leaves_the_project_halts_unread() {
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("project");
        write_spec(&project, "050-alpha", "status: done\ndependencies: []\n");
        let outside = tmp.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(
            outside.join("spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(&outside, project.join("specs/1234.1-linked")).unwrap();

        let err = run(&CheckUnfoldedSpecsArgs {}, &project).unwrap_err();

        assert!(
            matches!(err, PrimitiveError::InvalidPath { .. }),
            "unexpected error: {err:?}"
        );
    }

    /// A spec root that is a link leaving the project is refused before it is
    /// listed, so the names it holds are not read.
    #[cfg(unix)]
    #[test]
    fn a_spec_root_that_leaves_the_project_halts_unlisted() {
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("project");
        fs::create_dir_all(&project).unwrap();
        write_spec(tmp.path(), "050-alpha", "status: done\ndependencies: []\n");
        std::os::unix::fs::symlink(tmp.path().join("specs"), project.join("specs")).unwrap();

        let err = run(&CheckUnfoldedSpecsArgs {}, &project).unwrap_err();

        assert!(
            matches!(err, PrimitiveError::InvalidPath { .. }),
            "unexpected error: {err:?}"
        );
    }

    /// A feature directory whose name is not UTF-8 is sequential by its name
    /// alone, so it is judged no unfolded spec and counted examined (022 task
    /// 79).
    #[cfg(target_os = "linux")]
    #[test]
    fn an_undecodable_feature_directory_is_counted_and_never_unfolded() {
        let tmp = tempfile::tempdir().unwrap();
        crate::primitives::git_fixture::undecodable_feature(tmp.path());
        let (unfolded, examined) =
            super::compute(&CheckUnfoldedSpecsArgs::default(), tmp.path()).unwrap();
        assert_eq!(unfolded.len(), 0);
        assert_eq!(examined, 1);
    }
}

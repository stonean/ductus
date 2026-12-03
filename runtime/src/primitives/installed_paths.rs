//! The paths the installer writes with `update` strategy outside the project's
//! artifacts (spec 081, AC15): ductus's own content, overwritten by every
//! `/ductus` run, so a change to one is no code of the adopter's unless
//! `[pinned] files` lists it.
//!
//! The set is compiled in, since an adopter's tree holds no
//! `framework/bootstrap/ductus.md`, and the runtime ships in lockstep with the
//! framework (§runtime-boundary), so a release's set is its own manifest's.
//! `the_set_is_the_manifests_update_destinations` holds it to the manifest.
//!
//! An entry is a template over `{config_dir}` and `{project}`: one ending in
//! `/` covers every path under it, one holding `*` covers the paths that
//! match it within one segment, and any other names one path. A path is
//! matched as given, so a deletion is covered as a change is.

use crate::host::{AGENT_LAYOUTS, Layout};

use super::apply_manifest::pinned_match;

/// The `ductus`-owned shared files written outside the artifacts
/// (`framework/bootstrap/ductus.md` §`ductus`-owned shared files).
const SHARED: &[&str] = &[
    ".githooks/ductus-pre-commit",
    ".githooks/ductus-pre-push",
    ".markdownlint-cli2.jsonc",
];

/// A `claude-style` agent's: its command directory, which the slash-command
/// cleanup owns whole, and its `ductus` install path.
const CLAUDE_STYLE: &[&str] = &[
    "{config_dir}/commands/{project}/",
    "{config_dir}/commands/ductus.md",
];

/// A `pi` agent's: the prompt-template namespace its cleanup prunes, its
/// `ductus` install path, and the bridge.
const PI: &[&str] = &[
    "{config_dir}/prompts/{project}-*.md",
    "{config_dir}/prompts/ductus.md",
    "{config_dir}/extensions/ductus.ts",
];

/// The entries a layout's agents carry.
const fn layout_entries(layout: Layout) -> &'static [&'static str] {
    match layout {
        Layout::ClaudeStyle => CLAUDE_STYLE,
        Layout::Pi => PI,
    }
}

/// Whether the installer writes `path`, project-relative, with `update`
/// strategy outside the project's artifacts in a tree whose `{project}` is
/// `project`, for any agent in the registry, and `pinned` (`[pinned] files`)
/// does not list it. A pinned path stays code, matched as `apply-manifest`
/// matches a pin, so the installer and the check agree on what a pin names.
pub(crate) fn is_installer_written(path: &str, project: &str, pinned: &[String]) -> bool {
    !pinned_match(pinned, path) && installed(path, project)
}

/// Whether some entry, resolved for some agent, covers `path`.
fn installed(path: &str, project: &str) -> bool {
    SHARED.iter().any(|entry| covers(entry, "", project, path))
        || AGENT_LAYOUTS.iter().any(|&(config_dir, layout)| {
            layout_entries(layout)
                .iter()
                .any(|entry| covers(entry, config_dir, project, path))
        })
}

/// Whether `entry`, its placeholders resolved, covers `path`. A `*` is split
/// on before substitution, so a `{project}` holding one stays literal.
fn covers(entry: &str, config_dir: &str, project: &str, path: &str) -> bool {
    let resolve = |text: &str| {
        text.replace("{config_dir}", config_dir)
            .replace("{project}", project)
    };
    if let Some((head, tail)) = entry.split_once('*') {
        let (head, tail) = (resolve(head), resolve(tail));
        return path.len() >= head.len() + tail.len()
            && path.starts_with(&head)
            && path.ends_with(&tail)
            && !path[head.len()..path.len() - tail.len()].contains('/');
    }
    let entry = resolve(entry);
    match entry.strip_suffix('/') {
        Some(dir) => path
            .strip_prefix(dir)
            .is_some_and(|rest| rest.len() > 1 && rest.starts_with('/')),
        None => path == entry,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::collections::BTreeSet;
    use std::path::Path;

    use super::*;
    use crate::primitives::check_artifacts::{first_span, tables_under};
    use crate::primitives::{
        inline_code_spans, is_project_artifact, parse_atx_heading, section_line_indices_by,
    };

    /// The `{project}` the tests resolve entries with, `ductus` excluded so a
    /// literal in an entry cannot pass for a substitution.
    const PROJECT: &str = "acme";

    fn manifest() -> String {
        std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/bootstrap/ductus.md"),
        )
        .unwrap()
    }

    /// Every destination `text` writes with `update` strategy outside the
    /// artifacts, as written: under a heading containing `(strategy: update`,
    /// each table's `Destination Path` cell and each `{config_dir}/` span of
    /// its prose; under such a bold label, each `{config_dir}/` span of the
    /// paragraph it opens, which in the manifest is that one line.
    fn update_destinations(text: &str) -> BTreeSet<String> {
        let update = |h: &str| h.contains("(strategy: update");
        let lines: Vec<&str> = text.lines().collect();
        let mut out = BTreeSet::new();
        let headings: BTreeSet<String> = lines
            .iter()
            .filter_map(|line| parse_atx_heading(line))
            .map(|(_, heading)| heading)
            .filter(|heading| update(heading))
            .collect();
        for heading in &headings {
            for table in tables_under(text, heading) {
                let Some((header, rows)) = table.split_first() else {
                    continue;
                };
                let Some(column) = header.iter().position(|c| c.trim() == "Destination Path")
                else {
                    continue;
                };
                out.extend(
                    rows.iter()
                        .filter_map(|row| row.get(column).and_then(|cell| first_span(cell)))
                        .map(str::to_owned),
                );
            }
        }
        let (_, prose) = section_line_indices_by(&lines, update);
        let labels = (0..lines.len()).filter(|&i| lines[i].starts_with("**") && update(lines[i]));
        for idx in prose.into_iter().chain(labels) {
            let line = lines[idx];
            if line.trim_start().starts_with('|') {
                continue;
            }
            for range in inline_code_spans(line) {
                let span = line[range].trim();
                if span.starts_with("{config_dir}/") {
                    out.insert(span.to_owned());
                }
            }
        }
        out.retain(|dest| !is_project_artifact(dest, "specs"));
        out
    }

    /// `dest` resolved for the agent whose config directory is `config_dir`:
    /// a directory stands for a file in it, and `{name}` for a command.
    fn resolve(dest: &str, config_dir: &str) -> String {
        let path = dest
            .replace("{config_dir}", config_dir)
            .replace("{project}", PROJECT)
            .replace("{name}", "amend");
        if path.ends_with('/') {
            path + "amend.md"
        } else {
            path
        }
    }

    /// Each disagreement between the set and `text`: a destination no entry
    /// covers for any agent, or an entry no destination falls under.
    fn disagreements(text: &str) -> Vec<String> {
        let dests = update_destinations(text);
        let mut out = Vec::new();
        for dest in &dests {
            let covered = AGENT_LAYOUTS
                .iter()
                .any(|&(config_dir, _)| installed(&resolve(dest, config_dir), PROJECT));
            if !covered {
                out.push(format!(
                    "`{dest}` is written with `update` and no entry covers it"
                ));
            }
        }
        let resolved =
            SHARED
                .iter()
                .map(|entry| (*entry, ""))
                .chain(AGENT_LAYOUTS.iter().flat_map(|&(config_dir, layout)| {
                    layout_entries(layout)
                        .iter()
                        .map(move |entry| (*entry, config_dir))
                }));
        for (entry, config_dir) in resolved {
            let named = dests
                .iter()
                .any(|dest| covers(entry, config_dir, PROJECT, &resolve(dest, config_dir)));
            if !named {
                out.push(format!(
                    "`{entry}` for `{config_dir}` is named by no `update` destination"
                ));
            }
        }
        out
    }

    /// The compiled set and the manifest's `update` rows name the same paths,
    /// for every agent in the registry (spec 081, AC15).
    #[test]
    fn the_set_is_the_manifests_update_destinations() {
        let text = manifest();
        assert!(
            update_destinations(&text).len() >= 9,
            "the manifest's update destinations were not read: {:?}",
            update_destinations(&text)
        );
        assert_eq!(disagreements(&text), [] as [String; 0]);
    }

    /// A row the manifest adds with `update` strategy and the set lacks is a
    /// disagreement, so the parity test fails on it.
    #[test]
    fn an_update_row_the_set_lacks_is_a_disagreement() {
        let text = manifest().replace(
            "| `.markdownlint-cli2.jsonc` | `.markdownlint-cli2.jsonc` |\n",
            "| `.markdownlint-cli2.jsonc` | `.markdownlint-cli2.jsonc` |\n| `framework/x` | `.githooks/ductus-x` |\n",
        );
        assert_eq!(
            disagreements(&text),
            ["`.githooks/ductus-x` is written with `update` and no entry covers it"]
        );
    }

    #[test]
    fn a_path_under_a_command_directory_is_installer_written_whatever_its_name() {
        // A deleted command file is matched by its path, as a changed one is.
        assert!(is_installer_written(
            ".claude/commands/acme/retired.md",
            PROJECT,
            &[]
        ));
        assert!(is_installer_written(
            ".claude/commands/acme/amend.md",
            PROJECT,
            &[]
        ));
        assert!(is_installer_written(
            ".claude/commands/ductus.md",
            PROJECT,
            &[]
        ));
        assert!(!is_installer_written(
            ".claude/commands/other/amend.md",
            PROJECT,
            &[]
        ));
        assert!(!is_installer_written(".claude/commands/acme", PROJECT, &[]));
        assert!(!is_installer_written(
            ".claude/settings.local.json",
            PROJECT,
            &[]
        ));
    }

    #[test]
    fn a_pi_prompt_is_installer_written_only_in_the_projects_namespace() {
        assert!(is_installer_written(
            ".pi/prompts/acme-amend.md",
            PROJECT,
            &[]
        ));
        assert!(is_installer_written(
            ".pi/prompts/acme-retired.md",
            PROJECT,
            &[]
        ));
        assert!(is_installer_written(".pi/prompts/ductus.md", PROJECT, &[]));
        assert!(is_installer_written(
            ".pi/extensions/ductus.ts",
            PROJECT,
            &[]
        ));
        assert!(!is_installer_written(".pi/prompts/mine.md", PROJECT, &[]));
        assert!(!is_installer_written(
            ".pi/prompts/other-amend.md",
            PROJECT,
            &[]
        ));
        assert!(!is_installer_written(
            ".pi/prompts/acme-amend.txt",
            PROJECT,
            &[]
        ));
        assert!(!is_installer_written(
            ".pi/prompts/acme-x/amend.md",
            PROJECT,
            &[]
        ));
    }

    #[test]
    fn a_pinned_hook_stays_code() {
        let pinned = vec![".githooks/ductus-pre-commit".to_owned()];
        assert!(!is_installer_written(
            ".githooks/ductus-pre-commit",
            PROJECT,
            &pinned
        ));
        assert!(is_installer_written(
            ".githooks/ductus-pre-push",
            PROJECT,
            &pinned
        ));
        assert!(is_installer_written(
            ".githooks/ductus-pre-commit",
            PROJECT,
            &[]
        ));
        assert!(!is_installer_written(".githooks/pre-commit", PROJECT, &[]));
    }

    #[test]
    fn a_project_holding_a_wildcard_is_matched_as_its_text() {
        assert!(is_installer_written(".pi/prompts/a*b-amend.md", "a*b", &[]));
        assert!(!is_installer_written(
            ".pi/prompts/axxb-amend.md",
            "a*b",
            &[]
        ));
    }
}

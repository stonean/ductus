//! Host config loader — resolves the `{cli-config-dir}` and `{project}`
//! template variables used to locate slash-command files at `ductus exec`
//! time. See spec 022 scenario `commands-dir-parameterization`.
//!
//! The runtime resolves command files at two callsites
//! (`main::locate_exec_command` and `interpreter::payload::locate_command_file`),
//! and since spec 080 also in `tool_loading::AlwaysLoaded::resolve` and
//! `render_help::guide`; the first two used to bake in Claude Code's config-dir name and
//! this repo's slash-command namespace. This module reads `project` from
//! the resolved config file's `[host]` block (team-shared — the
//! slash-command namespace is identical for every contributor) and
//! `cli-config-dir` from the resolved, gitignored, per-contributor session
//! file (teammates may each use a different agent, so the config-dir name
//! must never be committed). Both paths come from [`crate::schema::paths`],
//! which resolves a newest-wins ladder — `.ductus/config.toml` /
//! `.ductus/session.toml` post-049, the `.govern/` tier between 042 and 049,
//! and the legacy root `.govern.toml` / `.govern.session.toml` before that —
//! so this module never spells a tier itself. For adopters predating the
//! session relocation, `cli-config-dir` falls back to the config file's
//! `[host]` value, then to defaults that preserve the framework repo's
//! behavior (`.claude` and the repo directory basename).
//!
//! Each callsite resolves the installed command file via
//! [`Host::command_file_candidates`], which covers the two layouts:
//! `claude-style`'s `commands/` (Claude Code) and `pi`'s flat
//! project-hyphenated `prompts/` (spec 064 — `.pi/prompts/{project}-{name}.md`).
//!
//! Both values are joined into those paths, so [`Host::load`] refuses one
//! that is not a single path component, naming the file it came from, and
//! each callsite runs [`Host::contain_candidate`] on a candidate before it
//! probes or reads it, so a symbolic link leaving the project is never
//! followed (`BE-INPUT-004`; spec 022 task 40, from 064's analysis).

use std::path::Path;

use serde::Deserialize;

use crate::primitives::{PrimitiveError, Result, read_text_if_present};
use crate::schema::config_keys;
use crate::schema::paths;

/// Default `cli-config-dir` when the resolved config file's `[host]` block
/// is missing the key. Matches the framework repo's own layout, so this
/// repo's behavior is unchanged when no `[host]` block is declared.
const DEFAULT_CLI_CONFIG_DIR: &str = ".claude";

/// Last-resort `project` fallback when the repo path has no
/// extractable file-name component (UTF-8-invalid name, root path,
/// trailing `..`). The normal fallback is the repo's directory
/// basename; this constant only fires on the degenerate path shape.
const FALLBACK_PROJECT: &str = "ductus";

/// The `config_dir` of every agent in the bootstrap's Agent Registry
/// (`framework/bootstrap/ductus.md` §Agent Registry). A repository can commit
/// more than one agent's generated command copies — this one commits Claude's
/// and Pi's — so a check that skips generated copies skips every agent's, not
/// only the session's. `agent_config_dirs_match_the_registry` holds this list
/// to the registry.
pub const AGENT_CONFIG_DIRS: &[&str] = &[".claude", ".pi"];

/// How an agent lays out the files `/ductus` writes in its config directory
/// (the `layout` column of the Agent Registry).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// `commands/<project>/<name>.md` and `commands/ductus.md`.
    ClaudeStyle,
    /// `prompts/<project>-<name>.md`, `prompts/ductus.md`, and the bridge
    /// `extensions/ductus.ts`.
    Pi,
}

/// The `config_dir` and `layout` of every agent in the Agent Registry, in its
/// order. `agent_config_dirs_match_the_registry` holds both columns, and
/// [`AGENT_CONFIG_DIRS`], to the registry.
pub const AGENT_LAYOUTS: &[(&str, Layout)] =
    &[(".claude", Layout::ClaudeStyle), (".pi", Layout::Pi)];

/// The `{project}` of a tree whose configuration holds no `[host] project`:
/// the checkout directory's name, or [`FALLBACK_PROJECT`] when that name is
/// absent or not UTF-8. [`Host::load`] takes it through [`Host::defaults`].
pub(crate) fn default_project(repo: &Path) -> String {
    repo.file_name()
        .and_then(|s| s.to_str())
        .map_or_else(|| FALLBACK_PROJECT.to_owned(), str::to_owned)
}

/// Resolved host config — the values the command-resolution callsites
/// need at lookup time. `cli_config_dir` is the host's per-user
/// config-dir name (e.g., `.claude` for Claude Code, `.pi` for
/// Pi); `project` is the slash-command namespace under that dir
/// (e.g., `ductus` in this repo, `acme` for an adopter that set its own).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    /// Host's per-user config-dir name (e.g., `.claude`, `.pi`).
    pub cli_config_dir: String,
    /// Slash-command namespace under the config dir (e.g., `ductus`).
    pub project: String,
}

impl Host {
    /// Load `Host` for `repo`: `project` from the resolved config file's
    /// `[host]` block (team-shared), `cli-config-dir` from the resolved
    /// per-contributor session file, then the config file's `[host]` value.
    /// A value found in neither file takes its default (`.claude` / repo
    /// directory basename).
    ///
    /// A file that does not exist is absent, the ordinary state. A config or
    /// session file that exists but cannot be read or parsed halts with an
    /// error naming it, never a default in its place (`CFG-ENV-008`): a
    /// silently-wrong `cli_config_dir` would surface far away, as a "command
    /// file not found" for an agent the contributor does use. Mismatches
    /// between the resolved values and the on-disk layout surface as the
    /// existing "command file not found" error at lookup time.
    ///
    /// # Errors
    ///
    /// [`PrimitiveError::Io`] or [`PrimitiveError::Toml`], naming the config
    /// or session file that failed.
    pub fn load(repo: &Path) -> Result<Self> {
        let defaults = Self::defaults(repo);
        let host_block = Self::load_host_block(repo)?;
        let config_path = paths::config_path(repo);
        // `project` is shared across the team — it names the slash-command
        // namespace and is identical for every contributor — so it stays in
        // the committed config file's `[host]` block.
        let project = match host_block.as_ref().and_then(|b| b.project.clone()) {
            Some(project) => screen_component(project, "project", &config_path)?,
            None => defaults.project,
        };
        // `cli-config-dir` is per-contributor: teammates on one project may
        // each use a different agent (`.claude` / `.pi`), so it must NOT live
        // in committed config. Prefer the gitignored session file; fall back
        // to the config file's `[host]` value for adopters predating the
        // relocation; then the default.
        let cli_config_dir = match Self::load_session_cli_config_dir(repo)? {
            Some(dir) => screen_component(dir, "cli-config-dir", &paths::session_path(repo))?,
            None => match host_block.and_then(|b| b.cli_config_dir) {
                Some(dir) => screen_component(dir, "cli-config-dir", &config_path)?,
                None => defaults.cli_config_dir,
            },
        };
        Ok(Self {
            cli_config_dir,
            project,
        })
    }

    /// Read the `[host]` block from the resolved config file. `Ok(None)` when
    /// the file is missing or has no `[host]` block; a file that cannot be
    /// read or does not parse is an error naming it.
    fn load_host_block(repo: &Path) -> Result<Option<HostBlock>> {
        let toml_path = paths::config_path(repo);
        crate::primitives::contained_file(repo, &toml_path)?;
        let Some(content) = read_text_if_present(&toml_path)? else {
            return Ok(None);
        };
        config_keys::warn_unknown_keys(&toml_path, &content, &["host"]);
        let parsed =
            toml::from_str::<HostFile>(&content).map_err(|source| PrimitiveError::Toml {
                path: toml_path,
                source,
            })?;
        Ok(parsed.host)
    }

    /// Read the per-contributor `cli-config-dir` from the resolved,
    /// gitignored session file. `Ok(None)` when the file is missing (the
    /// ordinary state) or carries no such key, so resolution falls through to
    /// the config file's `[host]` value and then the default. A file that
    /// exists but cannot be read or does not parse is an error naming it,
    /// matching [`Self::load_host_block`] (`CFG-ENV-008`), and a file that is a
    /// symbolic link leaving the project is refused unread
    /// ([`PrimitiveError::InvalidPath`], `BE-INPUT-004`); `write-session`
    /// replaces such a file, which is how `/target` repairs it.
    fn load_session_cli_config_dir(repo: &Path) -> Result<Option<String>> {
        let session_path = paths::session_path(repo);
        crate::session::contained(repo, &session_path)?;
        let Some(content) = read_text_if_present(&session_path)? else {
            return Ok(None);
        };
        let parsed =
            toml::from_str::<SessionHost>(&content).map_err(|source| PrimitiveError::Toml {
                path: session_path,
                source,
            })?;
        Ok(parsed.cli_config_dir)
    }

    /// Repo-relative paths where an installed slash-command file named
    /// `command_name` may live, in resolution order. Covers the two
    /// command layouts the runtime knows about:
    ///
    /// - `claude-style` (Claude Code) — `{dir}/commands/{project}/<name>.md`
    /// - `pi` — `{dir}/prompts/{project}-<name>.md` (flat project-hyphenated
    ///   prompt templates; spec 064)
    ///
    /// Each adopter installs into exactly one of these (selected by the
    /// agent's registry `layout`), and the directory names are agent-specific
    /// via `cli_config_dir` (`.claude` / `.pi`), so at most one candidate
    /// exists — trying both lets the runtime resolve any supported layout
    /// without knowing which agent wrote the file.
    #[must_use]
    pub fn command_file_candidates(&self, command_name: &str) -> Vec<String> {
        vec![
            format!(
                "{}/commands/{}/{command_name}.md",
                self.cli_config_dir, self.project
            ),
            format!(
                "{}/prompts/{}-{command_name}.md",
                self.cli_config_dir, self.project
            ),
        ]
    }

    /// Refuse `rel`, one of a command's candidate files relative to `repo`,
    /// when it leaves the project, lexically or through a symbolic link,
    /// before it is probed or read (`BE-INPUT-004`; spec 022 task 40, from
    /// 064's analysis). Every candidate a reader tries is checked, the
    /// `framework/commands/` and `framework/bootstrap/` ones included, since
    /// an installed copy or a directory above it can be a link. A link that
    /// stays inside the project is followed, as everywhere else.
    ///
    /// # Errors
    ///
    /// [`PrimitiveError::InvalidPath`] naming `rel` when it leaves the project
    /// or cannot be resolved; [`PrimitiveError::Io`] when `repo` cannot be.
    pub fn contain_candidate(repo: &Path, rel: &str) -> Result<()> {
        crate::primitives::validate_contained(repo, rel)
    }

    fn defaults(repo: &Path) -> Self {
        Self {
            cli_config_dir: DEFAULT_CLI_CONFIG_DIR.to_owned(),
            project: default_project(repo),
        }
    }
}

#[derive(Deserialize, Default)]
struct HostFile {
    #[serde(default)]
    host: Option<HostBlock>,
}

/// `value`, read as `key` from `file`, when it is one path component: not
/// empty, `.` or `..`, and holding no `/`, `\` or NUL. A command file's path
/// is built from `project` and `cli-config-dir`, so a value carrying a
/// separator or `..` would move it anywhere (`BE-INPUT-004`; spec 022 task
/// 40). Both name a directory inside the project, so the config-sourced
/// boundary on `validate_no_traversal`, which trusts a committed path naming
/// a checkout outside it, does not cover them.
fn screen_component(value: String, key: &str, file: &Path) -> Result<String> {
    if value.is_empty() || value == "." || value == ".." || value.contains(['/', '\\', '\0']) {
        return Err(PrimitiveError::InvalidPath {
            path: value,
            reason: format!(
                "`{key}` in {} must be one path component (not empty, `.` or `..`, and no `/`, `\\` or NUL), since command files' paths are built from it",
                file.display()
            ),
        });
    }
    Ok(value)
}

#[derive(Deserialize, Default)]
struct HostBlock {
    #[serde(default, rename = "cli-config-dir")]
    cli_config_dir: Option<String>,
    #[serde(default)]
    project: Option<String>,
}

/// The per-contributor slice of the resolved session file this module reads
/// — the flat top-level `cli-config-dir` key. Other session keys (`feature`,
/// `path`, `set-at`, …) are ignored here; serde drops unknown fields.
#[derive(Deserialize)]
struct SessionHost {
    #[serde(default, rename = "cli-config-dir")]
    cli_config_dir: Option<String>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use tempfile::TempDir;

    /// The shared registry declares every key this reader reads, so none of
    /// them is reported as unknown (spec 019).
    #[test]
    fn the_registry_recognizes_every_key_this_reader_reads() {
        use crate::schema::config_keys::{fields_of, unrecognized};
        assert_eq!(
            unrecognized(&[], fields_of::<HostFile>()),
            [] as [String; 0]
        );
        assert_eq!(
            unrecognized(&["host"], fields_of::<HostBlock>()),
            [] as [String; 0]
        );
    }

    fn tmp_repo(name: &str) -> TempDir {
        tempfile::Builder::new().prefix(name).tempdir().unwrap()
    }

    #[test]
    fn agent_config_dirs_match_the_registry() {
        let bootstrap = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/bootstrap/ductus.md"),
        )
        .unwrap();
        let registry = bootstrap
            .split("\n## Agent Registry\n")
            .nth(1)
            .and_then(|rest| rest.split("\n## ").next())
            .unwrap();
        // The section's first table is the registry (its later subsections
        // carry tables of their own). Data rows only: the header row starts
        // `| `key``, and the delimiter row `| ---`.
        let rows: Vec<(&str, &str)> = registry
            .lines()
            .skip_while(|line| !line.starts_with('|'))
            .take_while(|line| line.starts_with('|'))
            .filter(|line| line.starts_with("| `") && !line.starts_with("| `key`"))
            .filter_map(|line| {
                let mut cells = line.split('|').skip(3);
                Some((cells.next()?, cells.next()?))
            })
            .map(|(dir, layout)| {
                (
                    dir.trim().trim_matches('`'),
                    layout.trim().trim_matches('`'),
                )
            })
            .collect();
        let dirs: Vec<&str> = rows.iter().map(|(dir, _)| *dir).collect();
        assert_eq!(dirs, AGENT_CONFIG_DIRS, "§Agent Registry config_dir column");
        let layouts: Vec<(&str, &str)> = AGENT_LAYOUTS
            .iter()
            .map(|&(dir, layout)| {
                let name = match layout {
                    Layout::ClaudeStyle => "claude-style",
                    Layout::Pi => "pi",
                };
                (dir, name)
            })
            .collect();
        assert_eq!(
            rows, layouts,
            "§Agent Registry config_dir and layout columns"
        );
    }

    #[test]
    fn missing_file_returns_defaults() {
        let repo = tmp_repo("ductus-fixture");
        let host = Host::load(repo.path()).unwrap();
        assert_eq!(host.cli_config_dir, ".claude");
        assert_eq!(
            host.project,
            repo.path().file_name().unwrap().to_str().unwrap()
        );
    }

    #[test]
    fn empty_file_returns_defaults() {
        let repo = tmp_repo("ductus-fixture");
        std::fs::write(repo.path().join(".govern.toml"), "# empty\n").unwrap();
        let host = Host::load(repo.path()).unwrap();
        assert_eq!(host.cli_config_dir, ".claude");
    }

    #[test]
    fn host_block_absent_returns_defaults() {
        let repo = tmp_repo("ductus-fixture");
        std::fs::write(
            repo.path().join(".govern.toml"),
            "[pins]\n\"foo\" = \"v1\"\n",
        )
        .unwrap();
        let host = Host::load(repo.path()).unwrap();
        assert_eq!(host.cli_config_dir, ".claude");
    }

    #[test]
    fn host_block_full_overrides_defaults() {
        let repo = tmp_repo("ductus-fixture");
        std::fs::write(
            repo.path().join(".govern.toml"),
            "[host]\ncli-config-dir = \".pi\"\nproject = \"acme\"\n",
        )
        .unwrap();
        let host = Host::load(repo.path()).unwrap();
        assert_eq!(host.cli_config_dir, ".pi");
        assert_eq!(host.project, "acme");
    }

    #[test]
    fn host_block_partial_uses_defaults_for_missing() {
        let repo = tmp_repo("acme-fixture");
        std::fs::write(
            repo.path().join(".govern.toml"),
            "[host]\nproject = \"acme\"\n",
        )
        .unwrap();
        let host = Host::load(repo.path()).unwrap();
        assert_eq!(host.cli_config_dir, ".claude");
        assert_eq!(host.project, "acme");
    }

    #[test]
    fn session_cli_config_dir_overrides_legacy_root_config() {
        // Per-contributor session file wins for `cli-config-dir`; `project`
        // still comes from the committed `.govern.toml`. This is the team
        // case: the committed config may say `.claude` (or nothing), but a
        // contributor using Pi resolves their own `.pi`.
        let repo = tmp_repo("acme-fixture");
        std::fs::write(
            repo.path().join(".govern.toml"),
            "[host]\ncli-config-dir = \".claude\"\nproject = \"acme\"\n",
        )
        .unwrap();
        std::fs::write(
            repo.path().join(".govern.session.toml"),
            "feature = \"001-x\"\npath = \"specs/001-x\"\nset-at = \"2026-06-20T00:00:00Z\"\ncli-config-dir = \".pi\"\n",
        )
        .unwrap();
        let host = Host::load(repo.path()).unwrap();
        assert_eq!(host.cli_config_dir, ".pi");
        assert_eq!(host.project, "acme");
    }

    #[test]
    fn session_cli_config_dir_used_when_no_legacy_block() {
        let repo = tmp_repo("acme-fixture");
        std::fs::write(
            repo.path().join(".govern.session.toml"),
            "cli-config-dir = \".pi\"\n",
        )
        .unwrap();
        let host = Host::load(repo.path()).unwrap();
        assert_eq!(host.cli_config_dir, ".pi");
    }

    #[test]
    fn a_malformed_session_file_halts_naming_it_rather_than_reading_the_config_value() {
        let repo = tmp_repo("acme-fixture");
        std::fs::write(
            repo.path().join(".govern.toml"),
            "[host]\ncli-config-dir = \".pi\"\n",
        )
        .unwrap();
        std::fs::write(
            repo.path().join(".govern.session.toml"),
            "cli-config-dir = [broken\n",
        )
        .unwrap();
        let err = Host::load(repo.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::Toml { .. }), "{err}");
        assert!(err.to_string().contains(".govern.session.toml"), "{err}");
    }

    #[test]
    fn command_file_candidates_cover_claude_style_then_pi() {
        let host = Host {
            cli_config_dir: ".pi".to_owned(),
            project: "acme".to_owned(),
        };
        assert_eq!(
            host.command_file_candidates("specify"),
            vec![
                ".pi/commands/acme/specify.md".to_owned(),
                ".pi/prompts/acme-specify.md".to_owned(),
            ],
            "claude-style `commands/` tried first, then the pi flat shape"
        );
    }

    #[test]
    fn command_file_candidates_pi_shape_from_session_cli_config_dir() {
        let repo = tmp_repo("ductus-pi-fixture");
        std::fs::create_dir_all(repo.path().join(".ductus")).unwrap();
        std::fs::write(
            repo.path().join(".ductus/session.toml"),
            "cli-config-dir = \".pi\"\n",
        )
        .unwrap();
        let host = Host::load(repo.path()).unwrap();
        assert_eq!(host.cli_config_dir, ".pi");
        // The project falls back to the repo directory basename, so the pi
        // candidate names the flat project-hyphenated prompt-template form.
        let project = repo
            .path()
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap()
            .to_owned();
        assert_eq!(
            host.command_file_candidates("specify"),
            vec![
                format!(".pi/commands/{project}/specify.md"),
                format!(".pi/prompts/{project}-specify.md"),
            ],
            "pi session identity resolves the flat prompts/ candidate last"
        );
    }

    /// Each value a command file's path is built from is refused, naming its
    /// file, when it is not one path component (spec 022 task 40).
    #[test]
    fn a_value_that_is_not_one_path_component_halts_naming_its_file() {
        let cases = [
            // (config, session, refused key, file named)
            (
                "[host]\nproject = \"../outside\"\n",
                None,
                "project",
                "config.toml",
            ),
            (
                "[host]\ncli-config-dir = \"a/b\"\n",
                None,
                "cli-config-dir",
                "config.toml",
            ),
            (
                "",
                Some("cli-config-dir = \"../outside\"\n"),
                "cli-config-dir",
                "session.toml",
            ),
            (
                "",
                Some("cli-config-dir = \"..\"\n"),
                "cli-config-dir",
                "session.toml",
            ),
            (
                "[host]\nproject = \"a\\\\b\"\n",
                None,
                "project",
                "config.toml",
            ),
            ("[host]\nproject = \"\"\n", None, "project", "config.toml"),
        ];
        for (config, session, key, file) in cases {
            let repo = tmp_repo("ductus-fixture");
            std::fs::create_dir_all(repo.path().join(".ductus")).unwrap();
            std::fs::write(repo.path().join(".ductus/config.toml"), config).unwrap();
            if let Some(session) = session {
                std::fs::write(repo.path().join(".ductus/session.toml"), session).unwrap();
            }
            let err = Host::load(repo.path()).unwrap_err();
            assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err}");
            let text = err.to_string();
            assert!(
                text.contains(&format!("`{key}`")) && text.contains(file),
                "{text}"
            );
        }
    }

    /// A value that is one component loads as before, a dotted one included.
    #[test]
    fn a_one_component_value_loads() {
        let repo = tmp_repo("ductus-fixture");
        std::fs::create_dir_all(repo.path().join(".ductus")).unwrap();
        std::fs::write(
            repo.path().join(".ductus/config.toml"),
            "[host]\nproject = \"my.proj\"\n",
        )
        .unwrap();
        std::fs::write(
            repo.path().join(".ductus/session.toml"),
            "cli-config-dir = \".pi\"\n",
        )
        .unwrap();
        let host = Host::load(repo.path()).unwrap();
        assert_eq!(
            (host.cli_config_dir.as_str(), host.project.as_str()),
            (".pi", "my.proj")
        );
    }

    /// A candidate that is, or runs through, a link leaving the project is
    /// refused; one inside it, or absent, is not (spec 022 task 40).
    #[cfg(unix)]
    #[test]
    fn contain_candidate_refuses_a_link_leaving_the_project() {
        let repo = tmp_repo("ductus-fixture");
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("help.md"), "outside\n").unwrap();
        std::fs::create_dir_all(repo.path().join(".pi/prompts")).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("help.md"),
            repo.path().join(".pi/prompts/acme-help.md"),
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), repo.path().join(".claude")).unwrap();
        for rel in [".pi/prompts/acme-help.md", ".claude/commands/acme/help.md"] {
            let err = Host::contain_candidate(repo.path(), rel).unwrap_err();
            assert!(
                matches!(err, PrimitiveError::InvalidPath { .. }),
                "{rel}: {err}"
            );
        }
        std::fs::write(repo.path().join(".pi/prompts/acme-status.md"), "inside\n").unwrap();
        for rel in [".pi/prompts/acme-status.md", ".pi/prompts/acme-absent.md"] {
            Host::contain_candidate(repo.path(), rel).unwrap();
        }
    }

    #[test]
    fn a_malformed_config_halts_naming_the_file_rather_than_using_defaults() {
        let repo = tmp_repo("ductus-fixture");
        std::fs::write(repo.path().join(".govern.toml"), "[host\nbroken").unwrap();
        let err = Host::load(repo.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::Toml { .. }), "{err}");
        assert!(err.to_string().contains(".govern.toml"), "{err}");
    }

    /// A file that exists but cannot be read is not an absent one: a directory
    /// where the session file belongs halts naming it.
    #[test]
    fn an_unreadable_session_file_halts_naming_it_rather_than_reading_as_absent() {
        let repo = tmp_repo("ductus-fixture");
        std::fs::create_dir_all(repo.path().join(".ductus/session.toml")).unwrap();
        let err = Host::load(repo.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::Io { .. }), "{err}");
        assert!(err.to_string().contains("session.toml"), "{err}");
    }

    /// `BE-INPUT-004`: a session file that is a symbolic link leaving the
    /// project is refused unread, not taken for the contributor's setting.
    #[cfg(unix)]
    #[test]
    fn a_session_file_linked_outside_the_project_is_refused_unread() {
        let repo = tmp_repo("ductus-fixture");
        let far = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(far.path(), "cli-config-dir = \".pi\"\n").unwrap();
        std::fs::create_dir_all(repo.path().join(".ductus")).unwrap();
        std::os::unix::fs::symlink(far.path(), repo.path().join(".ductus/session.toml")).unwrap();
        let err = Host::load(repo.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }), "{err}");
    }

    /// `Host::load`'s config read refuses a `.ductus/config.toml` that is a link
    /// leaving the project, naming it, and reads nothing through it
    /// (`BE-INPUT-004`; 022 task 42).
    #[cfg(unix)]
    #[test]
    fn a_config_file_linked_outside_the_project_is_refused_unread() {
        let repo = tempfile::tempdir().unwrap();
        let _outside = crate::primitives::outward::file(
            repo.path(),
            ".ductus/config.toml",
            "[host]\nproject = \"x\"\n",
        );
        assert!(crate::primitives::outward::refused(&Host::load(
            repo.path()
        )));
    }
}

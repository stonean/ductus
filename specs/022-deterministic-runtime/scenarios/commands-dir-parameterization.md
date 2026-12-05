---
section: "Follow-on scenarios"
---

# Commands-dir parameterization

## Context

The runtime resolved command files at two callsites that both hardcoded the `gov` namespace under `.claude/commands/`:

- `runtime/src/main.rs` — `run_exec`'s candidate list for `ductus exec <command>`. The middle entry is `repo.join(".claude/commands/gov").join(format!("{command}.md"))`.
- `runtime/src/interpreter/payload.rs` — `locate_command_file`, used during anchor extraction (resolving `Reference: §<anchor>` lines under the `## Scope Boundaries` section of a command file). Same middle-entry shape.

Both paths baked in two assumptions that held in this repo but broke for adopters:

1. **The host's config dir was `.claude/`.** True for Claude Code, false for Pi (`.pi/`) and any future host. The constitution already establishes `{cli-config-dir}` as a template variable for exactly this reason (the configure-permission flow uses it), but the runtime's lookup table did not honor that variable.
2. **The project's slash-command namespace was `gov/`.** True for this repo then (the framework's own dogfooded slash commands lived under `/gov:*`), false for any adopter (`/acme:*` lives under `.claude/commands/acme/`, `/globex:*` under `.claude/commands/globex/`, etc.). The constitution establishes `{project}` as the namespace variable.

In this repo the bug was invisible because `framework/commands/<name>.md` (the first candidate) always won the search — the source files were sitting right there. In an adopter project that had only run `/ductus` (so it had `.claude/commands/<project>/*.md` but no `framework/commands/` tree), the runtime never found the command file and `ductus exec` errored out.

Surfaced 2026-05-24 during the `.ductus/session.toml` consolidation sweep on spec 022. Left out of scope at the time because the design space is non-obvious — multiple shapes are viable (env var, `.ductus/config.toml` config block, CLI flag, runtime config file written by `/ductus` at bootstrap) — and the bug doesn't bite in the framework repo itself.

## Behavior

The runtime needs to know two values at command-resolution time: the host's config-dir name (`{cli-config-dir}`) and the project's slash-command namespace (`{project}`). The same two values are substituted into generated command files at install time. The runtime reads `project` at exec time from a `[host]` block in the resolved config file, which `/ductus`'s bootstrap writes at install time, and `cli-config-dir` from the per-contributor session file, never committed (see `cli-config-dir-per-contributor`), as the Resolved Question records:

```toml
[host]
project = "ductus"
```

### Implementation shape

1. Add `Host { cli_config_dir: String, project: String }` to the runtime's config loader. Default values: `cli_config_dir = ".claude"`, `project` = the repo's directory basename.
2. Both callsites call `Host::load`, which reads `project` from the resolved config file's `[host]` block; `cli_config_dir` comes from the per-contributor session file instead — see `cli-config-dir-per-contributor`.
3. Replace the hardcoded path strings in both callsites with `Host::command_file_candidates`, which tries two layouts in order: `{cli_config_dir}/commands/{project}/{name}.md` (claude-style) and `{cli_config_dir}/prompts/{project}-{name}.md` (pi).
4. `/ductus`'s bootstrap (`framework/bootstrap/ductus.md`) writes a `[host]` block carrying only `project` into the adopter's active config file during the install, as a managed block — re-runs update it in place rather than appending duplicate sections. `cli-config-dir` goes to the session file — see `cli-config-dir-per-contributor`.
5. Fixtures under `runtime/tests/fixtures/` exercise `ductus exec` against a non-Claude layout: `exec-pi-legacy-host` (`.pi`, `project = "acme"`, with `cli-config-dir` in its legacy `[host]` block) is the regression test for this scenario, and `exec-pi-session` resolves the same layout with `cli-config-dir` in its session file.

### Scope

The hardcoded path is a runtime-only concern.

## Edge Cases

- **`.ductus/config.toml` missing or `[host]` block absent.** `project` defaults to the repo directory basename, and `cli_config_dir`, named neither in the session file nor in `[host]`, defaults to `.claude`.
- **`[host]` values disagree with the actual on-disk layout.** The lookup misses and the existing "command file not found" error fires, listing every candidate path tried (so the user can see the mismatch). No silent fallback to legacy hardcoded paths — fail loud.
- **An adopter migrates from one host to another (Claude → Pi or vice versa).** `cli-config-dir` is per-contributor and lives in the gitignored session file — see `cli-config-dir-per-contributor`.
- **A `project` or `cli-config-dir` that is not one path component.** `Host::load` refuses a value that is empty, `.` or `..`, or holds `/`, `\` or NUL, with `InvalidPath` naming the setting and the file it came from, since command files' paths are built from both (`BE-INPUT-004`; task 40). Within one component, `{project}` is still constrained by the bootstrap to lowercase ASCII per the template-substitution contract.
- **The framework's source repo.** Its `.ductus/config.toml` sets `[host] project = "ductus"`, and the first candidate (`framework/commands/<name>.md`) wins every lookup there, so the installed candidates are exercised by the fixtures rather than by this repository.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

**Source-of-truth shape — `.ductus/config.toml` `[host]` block (Option 1).** Resolved 2026-05-24 during task 41 implementation. The runtime loads `project` from a `[host]` block in `.ductus/config.toml`, defaulting to the repo directory basename when the block is missing. `/ductus`'s bootstrap writes the block idempotently. `cli_config_dir` comes from the per-contributor session file instead — see `cli-config-dir-per-contributor`. Option 2 (env vars) was rejected as invisible at the repo level; Option 3 (per-invocation CLI flags) was rejected for ergonomic cost.

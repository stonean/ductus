---
title: "002-project-scaffolding — spec"
status: in-progress
dependencies: [000-slash-commands, 001-system-spec-templates]
tags: [templates, bootstrap]
next-criterion: 8
---

# 002 — Project Scaffolding Templates

Templates for the project-level files that every `ductus`-adopting project needs beyond the constitution, AGENTS.md, and spec templates.

## Problem

Bootstrapping a new project requires creating several files that follow `ductus` conventions but are not currently provided as templates: a `.gitignore` that excludes claude settings but preserves commands, a `CLAUDE.md` with import directives, and a session state file. Adopter projects created all of these independently.

## Behavior

`ductus` provides additional templates in the `framework/templates/project/` directory for project-level files.

### .gitignore template

A minimal baseline `.gitignore` for `ductus`-adopting projects:

- Environment and secrets (`.env`, `.env.*`)
- Claude settings exclusion with commands exception (`.claude/*`, `!.claude/commands/`)
- IDE and OS files (`.vscode/`, `.idea/`, `.DS_Store`, etc.)

The template stays minimal — no language-specific patterns. Language-specific entries are populated during bootstrap (003) by fetching from github.com/github/gitignore based on the project's tech stack.

### CLAUDE.md template

A minimal file whose imports use Claude Code's `@path` form, the only one it resolves (Claude Code's memory documentation, *Import additional files*; measured in scenario `claude-md-template-imports-load`):

- Imports the constitution as `@.ductus/constitution.md`, which fits one read, and `AGENTS.md` as `@AGENTS.md` (scenario `claude-md-template-imports-load`)
- Carries the `ductus:constitutions` managed block, where `/ductus` imports each registered shared constitution

## Acceptance Criteria

- [x] AC2: `framework/templates/project/gitignore` exists with minimal sections for secrets, claude settings, IDE files, and OS files — no language-specific patterns
- [x] AC3: `framework/templates/project/claude-md.md` exists, imports `.ductus/constitution.md` as `@.ductus/constitution.md` and `AGENTS.md` as `@AGENTS.md`, and holds no `@import` line
- [x] AC4: Each template uses `{project}` placeholder where the project name appears
- [x] AC6: The .gitignore preserves `.claude/commands/` while excluding other `.claude/` contents
- [x] AC7: All markdown templates pass markdownlint

## Resolved Questions

- **Gitignore and language patterns** — the template stays minimal (secrets, claude settings, IDE, OS). Language-specific patterns are fetched from github.com/github/gitignore during bootstrap (spec 003) based on the project's tech stack.
- **Settings.local.json template** — no static template. The `/{project}:configure` command handles creation and configuration of `.claude/settings.local.json` as the single source of truth for permissions.

## References

Declared dependencies for this spec, surfaced here so the `derive-dependencies` runtime primitive sees them in the body.

- [000-slash-commands](../000-slash-commands/spec.md)
- [001-system-spec-templates](../001-system-spec-templates/spec.md)

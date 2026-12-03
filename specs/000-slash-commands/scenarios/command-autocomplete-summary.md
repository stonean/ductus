---
title: "000-slash-commands — scenario: command-autocomplete-summary"
spec-ref: "000-slash-commands — Command Set"
tags: [commands, ux]
---

# Command Autocomplete Summary

## Context

Claude Code's built-in slash commands (e.g., `/help`, `/clear`, `/model`) show a short summary next to each name in the autocomplete window, so the user can scan options without selecting one to see what it does. A custom command without a summary renders by its name or its `# Title` heading alone (Resolved Questions), which says nothing about what it does.

## Behavior

Each `ductus` command surfaces a one-line summary in the Claude Code autocomplete window, matching the visual treatment of built-in commands.

- Every command source under `framework/commands/*.md`, and `framework/bootstrap/configure/claude.md`, carries a `description:` field in YAML frontmatter: one short sentence, concrete enough to disambiguate it from sibling commands and short enough to fit beside the command name.
- `scripts/gen-claude-commands.sh` carries the field into each generated copy, so every installed command surfaces it.
- The `description:` field is the one source of a command's summary: autocomplete renders it, and `scripts/gen-help-tables.sh` builds the help tables from it.

## Edge Cases

- If Claude Code surfaces only the first N characters of `description:` in autocomplete, keep each summary under that limit. Verify by inspection in the Claude Code UI.
- If the platform later changes the field name or rendering rules, the framework's command-source layout — one file per command with frontmatter on top — keeps the migration mechanical (edit the field name across files; re-run the generator).
- If a description duplicates the `# Name` heading verbatim, it adds no information. Each command's `description:` should be substantively different from its bare name.

## Open Questions

_All open questions resolved. See Resolved Questions below._

## Resolved Questions

- **Frontmatter key for Claude Code autocomplete** — `description:`. Confirmed by adding `description:` frontmatter to a single command (`init.md`) and observing it surface in the Claude Code session-bound skills list ("gov:init: Scaffold a new project with governance files, templates, and commands.") while sibling commands without the field still rendered as bare names ("gov:specify: Specify"). After regenerating the rest, every gov command's description appeared in the same list. The same field name is reflected throughout Claude Code documentation as the canonical key for custom slash command summaries.
- **Frontmatter-only vs. body fallback** — frontmatter only, in practice. Commands without `description:` rendered using the `# Title` heading as a fallback label, not the first body line. So the explicit `description:` field is required to get a meaningful summary; relying on the body produces only the bare command name.

---
section: "Follow-on scenarios"
---

# Ask-consolidation — primitives for `/amend`'s scenario branch

## Context

Spec [023 — `ductus` Refinement](../../023-govern-refinement/spec.md) consolidates `/elaborate` into `/amend`. The merged `/amend` classifies its input as a question or a scenario; the scenario branch creates a `scenarios/{slug}.md` file under the targeted feature, appends a linked task to that feature's `tasks.md`, and on a `done` spec, once `check-owed-work` reports the appended task as owed work, flips status via the existing `set-status` primitive.

Two of those operations have no primitive today:

- Creating a scenario file from the template with `section` frontmatter and body content filled in. The existing `substitute-templates` primitive is shaped for bulk template→destination tree copy (the bootstrap pattern) and is overshaped for a single-file write.
- Appending a new task block to `tasks.md`. The existing `mark-task` primitive flips an existing checkbox; it does not append.

Falling back to host-side `Edit` calls for these two operations was considered and rejected — it breaks the spec 022 pattern ("every mechanical step is a primitive") and bypasses the atomic-write semantics that state-modifying primitives provide.

## Behavior

Two new primitives. Each is independently testable, atomic via tempfile + rename, and exposed on both surfaces (CLI subcommand and MCP tool, registered under its bare name on the `ductus` MCP server).

1. **`create-scenario`** — write a scenario file from the scenario template with frontmatter and body content populated.
   - Args: `feature-path: String` (e.g., `specs/042-foo`), `slug: String` (the scenario slug, no extension), `section: String` (the `section:` frontmatter value), `body: String` (the assembled `## Context` … `## Edge Cases` markdown the LLM authored, one payload per the content-ingestion convention; the primitive adds the frontmatter, the H1 and the Open and Resolved Questions scaffolding).
   - Behavior: frame the supplied `body` with the frontmatter (the primitive renders the frame inline to match `framework/templates/spec/scenario.md`; it reads no template file), write to `{feature-path}/scenarios/{slug}.md`. Create the scenarios subdirectory if absent. Atomic via tempfile-in-parent + `persist` rename. Refuse with a clean operational error if the destination already exists.
   - Result: `{ "created": "{feature-path}/scenarios/{slug}.md" }` on success; operational error on slug conflict or write failure.

2. **`append-task`** — append a new numbered task block to `tasks.md`.
   - Args: `feature-path: String`, `title: String` (the task title, e.g., "Implement scenario: ask-consolidation"), `done-when: String` (the "Done when" condition body), `body: Option<Vec<String>>` (optional list of checkbox sub-items; when absent, the primitive emits a single default `` - [ ] Implement the behavior described in `scenarios/{slug}.md` `` line from `slug`, which is then required; when `body` is supplied, a supplied `slug` still prepends that line above the caller's items — `append-task-honours-slug-with-explicit-body`).
   - Behavior: read `{feature-path}/tasks.md`, number the new task one past the highest number present, or at the file's `next-task:` counter when that is larger (spec 041's data model, *The `next-task:` counter*), append a new section block. If `tasks.md` does not exist, create it with the heading `# {NNN} — {Feature Name} Tasks` derived from the feature's spec title (or a minimal heading when the title can't be read). Atomic via tempfile-in-parent + `persist` rename.
   - Result: `{ "task-number": "N", "path": "{feature-path}/tasks.md", "created": false, "appended": true }`, the task number a string since 041 task 24 admits a suffixed number (`11a`). Operational error on write failure or unparseable existing tasks file.

Both primitives compose with existing primitives at the procedure level — `/amend`'s scenario branch in 023's `framework/commands/amend.md` rewrite will call `create-scenario` then `append-task` then (on a `done` spec, once `check-owed-work` reports owed work) `set-status` to reopen, then `write-session` targets the new scenario — in the process's own file under `.ductus/sessions/` when it has a session identity, and in the shared default `.ductus/session.toml` on every target write (062).

The CLI surfaces follow the same shape as existing write primitives:

```text
ductus create-scenario --feature-path specs/042-foo --slug retry-on-timeout \
  --section "Network failure handling" \
  --body "## Context\n\nConnections to the upstream may time out...\n\n## Behavior\n\nOn timeout, the client retries up to three times..."

ductus append-task --feature-path specs/042-foo \
  --title "Implement scenario: retry-on-timeout" \
  --done-when "the scenario's described behavior is correctly implemented and tested."
```

Both register under their bare names (`create-scenario`, `append-task`) on the `ductus` MCP server — each host adds its own prefix (§runtime-host-integration) — and join the existing tool list in `framework/runtime-tools.txt`. The pre-commit hook's MCP allow-list generator (added in spec 023 task 1) flows the new tool names through to `framework/bootstrap/configure/claude.md` automatically on the same commit that updates `runtime-tools.txt`.

## Edge Cases

- **`create-scenario` with a slug that already exists** — refuse with a clean operational error: `scenario already exists: {feature-path}/scenarios/{slug}.md`. The refusal is exclusive, not a check followed by a write: the tempfile is persisted with no-clobber (`write_new_atomic`, a no-replace rename or a hard link), so of two calls racing on one slug exactly one creates the file and the other is refused, never silently replacing the first's scenario (`BE-RACE-003`; task 33). The caller (host or `/amend`'s scenario branch) decides whether to surface the conflict to the user or to retry under a different slug.
- **`create-scenario` against a feature path that does not exist** — refuse with `feature path does not exist: {feature-path}`. Do not create the parent feature directory; `/specify` owns feature creation.
- **`create-scenario` with no Edge Cases content** — the caller omits the `## Edge Cases` section from `body`, matching the template's "remove this section if none apply" guidance.
- **`append-task` against a feature with no existing `tasks.md`** — create the file with the heading `# {NNN} — {Feature Name} Tasks`. When the feature's `spec.md` is unreadable (frontmatter parse failure, missing file), fall back to a minimal heading `# Tasks` and continue; do not halt on a soft failure to derive the feature name.
- **`append-task` with task numbers that skip values in the existing file** — use `max(existing) + 1` rather than `count + 1`, so a tasks file with `## 1.`, `## 3.` produces a new `## 4.` rather than overwriting `## 3.`. A `next-task:` counter written by `prune-tasks` raises that floor, so a number pruned from the top of the file is never reissued (spec 041).
- **Cross-platform tempfile-rename semantics** — same as the existing write primitives. `NamedTempFile` in the parent directory + `persist` rename. On Windows, fall back to the documented best-effort path (matching `mark-task` / `set-status` behavior) and surface the rename error if the platform rejects atomic semantics.
- **Concurrent invocation against the same `tasks.md`** — `append-task` holds one advisory lock, `.ductus/locks/append-task.lock`, across its read of `tasks.md`, its numbering and the write that replaces it, so the second call waits and reads what the first wrote, and both tasks land under their own numbers (`BE-TXN-002`). One lock serves every `tasks.md` in the project, since a hold lasts one small read-modify-write. A call that cannot take the lock within the session lock's bound (ten seconds, or 1,000 attempts) fails with an operational error naming the lock file, and writes nothing. The lock excludes only other `append-task` calls, so the write also goes through the compare-before-persist guard (plan §Compare before persist): a `mark-task` or `prune-tasks` that replaces `tasks.md` between the read and the write takes no such lock, and the guard refuses the append with a changed-since-read error naming `tasks.md` and writes nothing, so the other writer's change stands and a re-run lands the task. The lock and the guard together cover a writer that takes no lock of its own.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

- **Why two primitives and not one combined `create-scenario-with-task`?** Single responsibility. `create-scenario` writes a scenario file; `append-task` extends a tasks file. They compose at the procedure level for the `/amend` scenario branch, and each is independently useful (a future `/groom` integration, for example, may want `append-task` without creating a scenario). Combining them would couple two failure modes that callers want to handle separately.
- **Why not extend `substitute-templates` to also handle single-file writes?** Rejected — `substitute-templates`'s contract is "overwrite the destination tree from a source tree with substitutions applied," a single-strategy bulk copy. Conflating it with single-file scenario creation muddies the abstraction. `create-scenario` is the more specific primitive that names what it's for. `substitute-templates` was later retired (`coverage-residue-cleanup`).
- **Should the new primitives bump `ductus` to a major version?** No — they are additive (no existing primitive contract changes), so a minor bump is appropriate (same pattern as 0.2 → 0.3 when the apply-manifest scenario shipped). The next `ductus` release that ships these primitives moves `ductus` to 0.4.0.
- **Should the primitives know about `/amend`'s classifier heuristic?** No. The classifier lives in `framework/commands/amend.md` as prose the LLM applies (per spec 023's resolved question on classification mechanism). The primitives operate one layer below — they perform the writes whichever route the classifier selects.

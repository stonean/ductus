---
section: "LLM extension points"
---

# Writecode-payload-bundling

## Context

Spec 022's "LLM extension points" section declares the `writeCode` request payload as `{task description, plan-relevant files, write boundary}` and the `writeSpecBody` request as including optional `existing-content` for re-runs on partially-filled files. The runtime schema in `runtime/src/schema/extensions.rs` mirrors these shapes precisely. Before the bundling below, the interpreter emitted each `llm-request` with the walker context alone, whose scalar fields primitives seed (task-number, write-boundary, threshold, etc.), and left the list-shaped fields (`plan-relevant-files`, `constitution-excerpts`, `existing-content`) empty, so the host's LLM did its own context gathering before producing a response. `runtime/src/interpreter/payload.rs` builds those fields into each request, as the Behavior below states.

The per-task loop of `/ductus:implement` compounds the cost: across N tasks in one feature, the same constitution excerpts and plan-relevant files re-enter the host's prompt context N times. Without a deliberately cache-anchored payload shape, every task pays the full token cost for content that does not change between tasks.

## Behavior

1. **Populate `writeCode.plan-relevant-files`.** Before emitting the `llm-request` envelope for a `writeCode` extension point, the interpreter parses the targeted feature's `plan.md` Affected Files section, reads each listed repo-relative file from disk, and emits each as `{path, content}` in the request. Files listed in the plan but absent from disk (planned-new files) are omitted from the array, not errored.

2. **Populate `writeCode.constitution-excerpts`.** Before emitting, the interpreter parses the running slash command file's `Reference: §<anchor>, §<anchor>` line under Scope Boundaries, resolves each anchor via the existing `resolve-anchor` primitive, and emits each resolved section body as a string in the array. Command files with no `Reference:` line yield an empty array.

3. **Reorder `WriteCodeRequest` for cache anchoring.** The struct field order in `runtime/src/schema/extensions.rs` becomes: `constitution-excerpts`, `constitution-excerpts-unexaminable` (omitted from the wire when empty), `plan-relevant-files`, `gitignore-unchecked` (omitted from the wire when empty), `write-boundary`, `task`, then `task-unexaminable` and `content-form`, each omitted from the wire when absent. The stable prefix (every field before `task`) is contiguous and front; the per-task variable suffix (`task` and the fields after it) is last. Serialized JSON respects this order via `serde`'s declaration-order serialization.

4. **Cache-breakpoint contract.** Spec 022's LLM extension points section gains a one-paragraph contract: hosts SHOULD place a prompt-cache anchor immediately after `write-boundary` and before `task` in serialized `writeCode` request payloads. The contract is advisory — hosts that do not implement prompt caching produce correct results, just at higher token cost per task. Independent host integrations (Claude Code, Pi) converge on the same anchor position by following the contract.

5. **Populate `writeSpecBody.existing-content`.** When `/ductus:specify` or `/ductus:plan` re-runs on a partially-filled spec or plan section, the interpreter reads the current section body from disk and emits it in the `existing-content` field. Empty sections emit `None` (matching the current schema default).

6. **Read-side secret-exfiltration guard.** The `plan-relevant-files` read path adds a new guard analogous to `derive-boundary`'s write guard. Before inlining a file's contents, the interpreter refuses files matching common secret-bearing patterns: `.env`, `.env.*`, `*-secrets.*`, `credentials*`. The guard also respects the repo's `.gitignore`, and the request's `gitignore-unchecked` names each part of that layer it could not check for a file it sends, which still goes out: a project in no work tree the runtime can open, an existing `.gitignore` that cannot be read, which libgit2 reads as holding no rule, and a file whose ignore query errors (task 82). A matched path triggers a structured `secret-exfiltration-blocked` error envelope; the procedure halts and the plan author resolves by removing or renaming the entry in Affected Files.

7. **Parity discipline.** Every change in this scenario carries a `runtime/tests/parity.rs` golden-stream test proving the runtime walker produces the recorded state mutations against a fixture for `/ductus:implement` and `/ductus:plan`. The new bundled fields are exercised against fixtures with realistic plan tables, command `Reference:` lines, and re-run states.

## Edge Cases

- **Feature directory leaving the project** (a link out, a `..` feature, or a link beneath it): `plan.md` is not read and the procedure halts with `path-outside-project`, naming it (022 task 41).
- **A task `tasks.md` does not yield** (no tasks file the runtime could read, or no task by the walk's number, or no incomplete task when the walk seeds none): `task` carries the seeded number with an empty heading and no subtasks, and `task-unexaminable` names why, so it never reads as a task that has none (`QUAL-CLAIM-001`; 022 task 41).
- **Missing or malformed Affected Files table** in `plan.md`: `plan-relevant-files` emits as `[]`; the procedure continues. The host's LLM falls back to its existing context-gathering behavior.
- **Listed file absent from disk** (planned-new file or rename): omit from the array; do not error.
- **Command file has no `Reference:` line** (legacy command files yet to be rewritten under 022's conventions): `constitution-excerpts` emits as `[]`.
- **The `.gitignore` layer cannot run** on a file the request sends: `gitignore-unchecked` names it, `no-work-tree` once, `gitignore-unreadable: {name}` for each unreadable `.gitignore` named from the work tree's root, or `query-failed: {path}`, and the file goes out with the secret patterns checked, so it never reads as a file the layer passed (`QUAL-CLAIM-001`; task 82).
- **Secret-pattern match in Affected Files**: halt the procedure with `secret-exfiltration-blocked`. The author resolves by editing the plan; the runtime does not provide an override flag in v1.
- **Host has no prompt-cache anchoring** (third-party hosts): the bundle still works correctly; the host pays full token cost per task. The cache contract is SHOULD, not MUST.
- **Out-of-scope LLM extensions**: `assessSpecQuality` is not modified — its request payload is already complete today.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

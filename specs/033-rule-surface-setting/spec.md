---
status: done
dependencies: [017-derive-dont-ask, 020-code-review, 024-rule-loader, 025-rule-opt-out]
next-criterion: 11
cross-spec-impact: [067-analyze-and-audit-checks]
---

# 033 — Explicit project rule-surface setting

A `.ductus/config.toml` setting that declares which rule **surfaces** a project needs — backend, frontend, or both — so that rule-file installation and rule enforcement apply only the relevant surface. `/ductus` prompts for the value when it is unset and persists it; `/ductus:review` enforces only the configured surface(s); cross-cutting `-cross.md` rules always apply.

## Motivation

Rule files carry a closed-suffix surface signal (`-backend.md`, `-frontend.md`, `-cross.md`). [024-rule-loader](../024-rule-loader/spec.md) already *derives* which files `/ductus:review` loads from the project's detected tech stack, and [025-rule-opt-out](../025-rule-opt-out/spec.md) lets a project disable individual files. Two gaps remain:

1. **No persisted, operator-set source of truth for surface.** Derivation re-runs every time and can mis-read a project whose stack is ambiguous or whose intent differs from what the code currently shows (a backend-only API repo that has not yet added any frontend; a frontend app with a thin backend-for-frontend). There is no place for the operator to *state* "this project is backend-only" once and have every command honor it.

2. **`/ductus` installs every rule file regardless of surface.** A backend-only project receives `accessibility-frontend.md`, `performance-frontend.md`, and `security-frontend.md` on disk even though they never apply — noise in the tree, and (because `security-frontend.md` carries CSRF/secure-cookie rules) a confusing split where frontend-suffixed files hold server-side concerns.

This feature adds an explicit surface setting that both halves read: `/ductus` installs and updates only the matching rule files, and the review command enforces only those rules.

## Setting

A new `.ductus/config.toml` `[rules]` section carries a `surfaces` key whose value is a **list** of the surfaces the project needs:

```toml
[rules]
surfaces = ["backend"]          # backend-only
# surfaces = ["frontend"]       # frontend-only
# surfaces = ["backend", "frontend"]   # full-stack
```

A list (rather than a single enum) composes naturally with the suffix model and leaves room for future surfaces. Accepted member values are `"backend"` and `"frontend"`. Cross-cutting (`-cross.md`) rule files are **not a surface** — they are unconditional and always apply, so `"cross"` is not a valid member.

`[rules] surfaces` is the **operator-set source of truth** for surface selection. When it is unset, [024-rule-loader](../024-rule-loader/spec.md)'s stack derivation remains the fallback, preserving [017-derive-dont-ask](../017-derive-dont-ask/spec.md)'s default-derive posture for projects that never set it. The setting does not introduce an "ask" step anywhere except inside `/ductus` (see below); no other command prompts for it.

## `/ductus` behavior

- **Prompt when unset.** On a `/ductus` run where `[rules] surfaces` is absent, `/ductus` prompts the operator to choose the project's surface(s) and persists the answer to `.ductus/config.toml`. This is an explicit input prompt, consistent with `/ductus`'s existing first-run and agent-selection prompts. The prompt lives only in `/ductus`; it does not migrate the default-derive posture of any other command.
- **Selective install/update when set.** When the setting is present, `/ductus` fetches, writes, and updates only the rule files whose suffix matches a configured surface, plus all `-cross.md` files. Rule files for unconfigured surfaces are not installed, and the manifest does not flag their absence as drift.
- **Notice on contradiction.** When the explicit `surfaces` contradicts what `/ductus` would otherwise detect from the stack (e.g., `["backend"]` set on a repo with obvious frontend code), `/ductus` honors the operator's explicit choice but emits a one-line notice recording the discrepancy. The choice is final; the notice prevents a silent mismatch.
- **Surface change.** When `surfaces` gains a value (e.g., `["backend"]` → `["backend", "frontend"]`), the next `/ductus` run installs the newly-relevant rule files. Files that became irrelevant (a surface was removed) are **left in place** but no longer updated — removal is destructive and is left to the operator (or a future explicit prune).
- **Composes with `[pinned] files`.** A pinned rule file is never overwritten, regardless of surface.

## Enforcement behavior

- [020-code-review](../020-code-review/spec.md) (`/ductus:review`) loads and enforces only the rule files for the configured surface(s) plus `-cross.md`. When `[rules] surfaces` is unset, it falls back to 024's stack derivation.
- `/ductus:analyze` is **not scoped by `[rules] surfaces` at all**. It loads *every* rule file in the project's rule-file directory whatever the configured surfaces (§Rules (blocking and advisory) in `framework/reference/analyze.md`; the exec walker binds the same set in `derive_analyze_seeds`, `runtime/src/interpreter/mod.rs`). That load serves both of analyze's uses of rules: a citation to any rule ID in those files resolves (preserving 024's "citation verification spans surfaces" invariant), so a spec that legitimately cites an out-of-surface rule does not produce a spurious "unknown rule" finding; and steps 11 and 12 assess each loaded rule (spec 060, exec analyze assesses each loaded rule), out-of-surface rules included. An out-of-surface rule raises no analyze finding unless a spec artifact meets its Verification trigger — the trigger decides, not the surface setting. `[rules] surfaces` acts in exactly two places: which rule files `/ductus` installs and updates (above), and which files `/ductus:review` selects to enforce.
- The per-file and per-rule opt-outs from [025-rule-opt-out](../025-rule-opt-out/spec.md) compose: surface selection chooses the candidate set, `[[review.disabled-rule-files]]` removes individual files from it, and `[[review.disabled-rules]]` single rules. A file already excluded by surface needs no opt-out entry.

## Acceptance Criteria

- [x] AC1: `.ductus/config.toml` accepts a `[rules] surfaces` list with member values `"backend"` and/or `"frontend"`; `"cross"` is rejected as invalid (cross-cutting files are unconditional).
- [x] AC2: On a `/ductus` run with `[rules] surfaces` unset, `/ductus` prompts the operator to choose surface(s) and persists the choice to `.ductus/config.toml`.
- [x] AC3: On a `/ductus` run with `[rules] surfaces` set, only rule files whose suffix matches a configured surface — plus all `-cross.md` files — are installed/updated; files for unconfigured surfaces are not written and their absence is not reported as drift.
- [x] AC4: When `surfaces` contradicts the detected stack, `/ductus` installs per the explicit setting and emits a one-line notice naming the discrepancy.
- [x] AC5: When a surface is added to `surfaces`, the next `/ductus` run installs the newly-relevant rule files; a removed surface's files are left in place and no longer updated.
- [x] AC6: `/ductus:review` enforces only the configured surface(s) plus `-cross.md` when the setting is set, and falls back to 024 derivation when unset.
- [x] AC7: `/ductus:analyze` loads every rule file present regardless of `surfaces`, and a citation of a shipped rule whose file `surfaces` kept out of the project is reported by `check-rule-ids` as informational (known, not installed) and recorded unexamined, never as a blocking unknown rule.
- [x] AC8: A pinned rule file (`[pinned] files`) is never overwritten regardless of surface configuration.
- [x] AC9: When `surfaces` is unset, no command outside `/ductus` prompts for it and no command errors on its absence (behavior matches 024 derivation today).
- [x] AC10: The `[rules] surfaces` setting, its accepted values, and its precedence relative to 024 derivation are documented in the `.ductus/config.toml` schema documentation and the relevant command sources.

## Resolved Questions

- **Does the `/ductus` prompt replace 024's derivation or only make it explicit and persistent?** Resolved: it does **not** replace derivation. Derive by default; prompt *only* inside `/ductus`; persist the answer as an override. When `[rules] surfaces` is unset, 024's stack derivation is the fallback — preserving [017-derive-dont-ask](../017-derive-dont-ask/spec.md)'s posture for projects that never set it. No command other than `/ductus` introduces an "ask" step.
- **What is the setting's shape and location?** Resolved: a **list**, `[rules] surfaces = ["backend"]`, in a new `[rules]` section. Member values `"backend"` / `"frontend"`; full-stack is both entries. A list composes with the suffix model and future surfaces better than a single enum, and `-cross.md` stays outside the surface set (always applied).
- **How does surface selection interact with `/ductus:analyze`'s cross-surface citation verification?** Resolved: `/ductus:analyze` still **loads all** rule files for citation resolution (024's "citation verification spans surfaces" invariant is preserved), so an out-of-surface citation resolves rather than erroring. Surface selection does not reach analyze at all: the same load-all set feeds its per-rule assessments, less the files `[[review.disabled-rule-files]]` stands down since 025's AC10 and the rules `[[review.disabled-rules]]` stands down since its AC11, and an out-of-surface rule raises a finding only when a spec artifact meets its Verification trigger. `[rules] surfaces` scopes only which rule files `/ductus` installs and updates and which files `/ductus:review` enforces. *Corrected 2026-10-19 (rule-file review):* this answer earlier read "Only enforcement and findings are surface-scoped; citation resolution is global", which says analyze's findings are surface-scoped. That contradicted the Rules section of `framework/commands/analyze.md` ("`[rules] surfaces` scopes `/{project}:review` enforcement only … it never prunes the rule-file set `/{project}:analyze` loads") and the runtime, whose `derive_analyze_seeds` (`runtime/src/interpreter/mod.rs`) binds every rule file whatever the project's surfaces, as the test `an_analyze_walk_derives_the_list_seeds_a_session_cannot_carry` in `runtime/src/interpreter/mod.rs` asserts by loading `security-frontend.md` for a `surfaces = ["backend"]` project.
- **Should an explicit surface that contradicts the detected stack warn or stay silent?** Resolved: **honor the operator's explicit choice but emit a one-line notice** recording the discrepancy. The choice is final; the notice avoids a silent mismatch (consistent with the framework's "no silent" stance).
- **When `surfaces` changes, does `/ductus` install newly-relevant files and remove now-irrelevant ones?** Resolved: the next `/ductus` run **installs** newly-relevant files; now-irrelevant files are **left in place** but no longer updated. Removal is destructive and is left to the operator (or a future explicit prune), mirroring how the loader and opt-out avoid deleting operator-touched files.

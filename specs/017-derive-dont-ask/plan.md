# 017 — Derive, Don't Ask Plan

Implements [017 — Derive, Don't Ask](spec.md).

## Overview

Discipline-cleanup pass across templates, commands, constitution, `/analyze`, and the bootstrap installer. Adds a help-table generator (`gen-help-tables.sh`), frontmatter `dependencies` derived from body links (today the runtime's `derive-dependencies` primitive), one new pre-commit hook (`.githooks/pre-commit`), one new install script (`scripts/install-hooks.sh`), one new rule file (`framework/rules/configuration-cross.md`), and one new adopter hook surface under `framework/bootstrap/hooks/`. Migrates existing dogfood specs only insofar as adding inline links to spec bodies for any frontmatter dependency not already linked, so the derivation does not strip them. Frontmatter field deletions are not retroactively migrated; the open-schema rule ignores the stale fields. Collapses the twin constitutions to a single canonical file at `framework/constitution.md` and deletes root `constitution.md`.

The work is intentionally additive in mechanism (add generators and hooks) and subtractive in surface (remove fields, sections, and `--fix`'s checkbox and title fixes). No new agent-facing concepts are introduced.

## Technical Decisions

### Single canonical constitution at `framework/constitution.md`

Per spec Q2: collapse the twin constitutions. Root `constitution.md` is deleted. Root `CLAUDE.md` updates `@import constitution.md` → `@import framework/constitution.md`. Root `README.md` link to `constitution.md` updates likewise. In adopter installs the constitution lands at `.ductus/constitution.md` (`AGENTS.md` §Project Structure). The AGENTS.md "mirror constitutions" instruction is removed.

Alternative considered: generator with section markers — rejected because the historical divergence between the two files was zero at decision time — they coexist from `7de12166`, neither changes between it and Q2's commit `7e390d3c` (`git log 7de12166..7e390d3c -- constitution.md framework/constitution.md` is empty), and they compare equal there (spec Q2) — so the discipline trap was guarding nothing. Pre-emptive scaffolding for hypothetical divergence violates the "don't design for hypothetical future requirements" guidance in the system prompt.

### `/analyze --fix` changes no checkbox

Per spec Q1: checkboxes are flipped only by `/implement` (which marks parents and sub-items together at verification, `framework/commands/implement.md`, "including nested sub-item checkboxes" and "Walk through each acceptance criterion from the spec", at `7e390d3c`) and by `/clarify` (which moves resolved questions section-to-section). Hand-implementation that bypasses `/implement` is treated as out-of-framework — no fix-up tool ships for it. Combined with the title-field removal, `--fix` has no checkbox or title fix to make: `/analyze --fix` only reverts a `done` spec drifted by review state and never edits content (`framework/commands/analyze.md`, Context).

### Body inline links are authoritative for `dependencies`

Per spec Q7: frontmatter `dependencies` is fully derived from inline markdown links to sibling specs in the spec body, excluding code fences. The runtime's `derive-dependencies` primitive walks every `specs/*/spec.md`, computes the union, and rewrites the frontmatter list. The author maintains links in the body — no place to author the frontmatter list directly.

Sync runs in two places:

1. **Pre-commit hook** — primary sync. Runs `ductus derive-dependencies --write` on every commit and stages the result.
2. **Command-entry recompute** — `/clarify`, `/plan`, `/implement`, `/amend`, and `/target` recompute on entry as an idempotent safety net for uncommitted body edits.

Removal mechanism: remove the inline link, or move it inside a code fence (the scanner ignores fenced-code links). To mention a spec without depending on it, use a bare slug per Q4.

### Pre-commit hook architecture

ductus repo's `.githooks/pre-commit` orchestrates the generators and derivations, among them:

1. `scripts/gen-claude-commands.sh`
2. `scripts/gen-help-tables.sh` (new, this spec)
3. `ductus derive-dependencies` (the derivation this spec introduced)

Hook installation via `scripts/install-hooks.sh` (sets `git config core.hooksPath .githooks`). Idempotent — safe to run repeatedly.

Generators run unconditionally on every commit (no file-change gating). Trades a fraction of a second per commit for generation that has no gate logic to get wrong.

**Generation runs on the commit's index, not the working tree** (scenario `a-commit-stages-only-its-own-generated-files`). The hook builds a scratch repository under a temp dir: its own `git init`, this repository's object store through `objects/info/alternates`, a copy of the index the commit uses (`GIT_INDEX_FILE` when `commit -a` or a path list made a temporary one), and `checkout-index` of the staged blobs. The generators, both derivations, `label-criteria` and `markdownlint-cli2 --fix` run there with git's exported `GIT_*` variables cleared, and so do the runtime checks (`cargo fmt --check`, `clippy` and `test`, run when the commit stages a `runtime/` path). Git hands a hook `GIT_INDEX_FILE`, and in a linked worktree `GIT_DIR`, both absolute there (git 2.56.1, a hook printing them in a main and a linked worktree), so a test that runs git in a fixture repository would otherwise stage into the commit's own index (task 49). Each file the run changed is written to the real index as a blob (`git hash-object -w`, `update-index --cacheinfo`) when the commit may carry it: the commit already stages the path, or it stages a path under `framework/` or `scripts/gen-` and the path is one of the six generator outputs. Any other change is dropped. A path-list commit's `GIT_INDEX_FILE` is a temporary index while git holds the shared one as `index.lock`, so each file written to the real index is written to `index.lock` too, only where its entry there still holds the blob the commit started from, so another session's staged entry is left as it was (scenario `a-path-list-commit-leaves-the-shared-index-current`, tasks 48 and 50). The working-tree copy of a written file follows only when it equals the blob staged at entry, so another session's edit stays byte-identical and a partly staged markdown file keeps its unstaged hunks. When this repository's own `markdownlint-cli2` exits 1 there, leaving a violation `--fix` cannot repair, the hook prints its output and stops the commit before anything reaches the real index, because CI's markdownlint step would fail the push on it; the `npx` fallback's exit, which can be a failed fetch, and any other exit of the local install stay swallowed. The linter is called with its file list as arguments, not through `xargs`, which on a POSIX or GNU implementation reports a failing invocation's exit from 1 to 125 as 123 (an assumption about those implementations, unchecked here: this macOS `xargs` returns the invocation's own exit, `echo a | xargs sh -c 'exit 5'` giving 1, not 123). `scripts/tests/test-pre-commit-staging.sh` holds each case, and each fails under a mutation that removes its behavior.

Alternatives considered. A scratch `git worktree add --detach --no-checkout`: rejected for an independent scratch repository, because `worktree add` fails on an unborn `HEAD` (the first commit of a repository) and a killed hook leaves a registered worktree in `.git/worktrees` (on git 2.56.1 `git worktree add --detach --no-checkout` exits 128 with `invalid reference: HEAD` in a fresh `git init`, and after one that succeeds `.git/worktrees/` holds its entry until it is removed), where a temp dir with its own `.git` leaves nothing behind but the directory the exit trap removes. Staging an output only when its sources are staged, using the working-tree run: rejected, since the working-tree run reads another session's unstaged sources, so the staged output would still be derived from them.

### Adopter hook surface and `/ductus` integration

Per spec Q7 expansion: `framework/bootstrap/hooks/pre-commit`, an adopter-owned stub, and `framework/bootstrap/hooks/ductus-pre-commit`, which the stub calls, ship with the framework. The shipped hook calls only adopter-relevant primitives — `ductus derive-dependencies`, `derive-references`, `label-criteria`, `check-corpus-links` and `check-artifact-size` (AC21). Slot is extensible.

`/ductus` has a "Hook installation" section after **Per-Agent Scaffolding**. On every run it detects state and acts as below. `.githooks/pre-commit` is an adopter-owned `create`-strategy stub that carries no sentinel; `.githooks/ductus-pre-commit` is ductus-owned, `update` strategy, and carries the sentinel (this spec's `data-model.md`, *Hook sentinel comment*).

| Detected state | Action |
| --- | --- |
| `core.hooksPath` unset or already the project's hooks directory, and no third-party hook system detected | Place the hook files (outer `create`, inner `update`), wire `core.hooksPath`, report installed |
| `core.hooksPath` points elsewhere, OR husky/lefthook/`.pre-commit-config.yaml` detected, OR no non-comment line of `.githooks/pre-commit` names `ductus-pre-commit` | Skip wiring; report a warning with a manual integration snippet; continue |

The sentinel is the `# managed-by: ductus` line 2 of the shipped inner hook, which tells a reader the file is ductus-owned and rewritten on every run. No `/ductus` step reads it (`grep -rn 'managed-by: ductus' framework/bootstrap/ framework/migrations/` finds it only in the hooks themselves and in `framework/bootstrap/ductus-procedure.md` §Hook Installation's description of the inner hook, 2026-12-09): the Shared Files manifest's row decides each hook file's strategy, and an existing `.githooks/pre-commit` is told apart by whether a non-comment line of it names `ductus-pre-commit`.

### Generated artifacts use marker comments

The generated content blocks — `framework/commands/help.md`'s command tables — are bounded by HTML marker comments:

```markdown
<!-- generated:commands-pipeline:start -->
| Command | Pipeline Gate | Description |
| --- | --- | --- |
| ... |
<!-- generated:commands-pipeline:end -->
```

The generator finds the markers, splices the regenerated content between them, and leaves everything outside the markers untouched. This lets `help.md` retain hand-authored prose around the generated tables.

For `framework/commands/help.md`, each of the five command tables (Pipeline, Refine, Brownfield, Orient, Bootstrap) gets its own marker pair. The generator emits one block per table from the appropriate command-source frontmatter.

### `/analyze` schema and check changes

The frontmatter schema in `framework/constitution.md` §text-first-artifacts is updated to:

- **Spec files** (`spec.md`): required = `status`, `dependencies`. Removed = `tags` (deleted).
- **Scenario files** (`scenarios/{slug}.md`): required = `section`. Replaced from `spec-ref`. Removed = `tags`.
- **Other artifacts** (`plan.md`, `tasks.md`, `data-model.md`, `research.md`): no required frontmatter. The `title` field is deleted from all templates.

`/analyze` check changes:

- PKM `title` advisory check: **removed**.
- `tags` advisory check: **removed**.
- `spec-ref` hard fail check: **renamed** to `section`.
- `--fix`'s checkbox and title fixes: **removed** (Fix Mode section deleted); `--fix` keeps only the revert of a drifted `done` spec.
- Help-equivalence check: **changed from per-row description match to dry-run-of-generator check** — `/analyze` runs `gen-help-tables.sh --dry-run` and reports if it would produce a diff.
- New advisory: when a body inline link to a sibling spec is found that is not yet in the generator-managed `dependencies` list, surface as `Body link to {slug} not in dependencies; the next commit will add it.` (Generator runs at commit, so this is informational — a hint that the frontmatter is currently stale.)

### Configuration rule file

Per spec Q5/Q6: a single file at `framework/rules/configuration-cross.md` with `CFG-` prefix and `CONST`/`ENV`/`FLAG` categories — `FLAG` (feature flags) added 2026-10-19 by the rule-file review. Format `CFG-{CONST|ENV|FLAG}-{NNN}`. The first version shipped seven rules (`CFG-CONST-001`–`003`, `CFG-ENV-001`–`004`); the current rule set, with each rule's tier and obligation, is enumerated in `data-model.md` § Rule set rather than repeated here.

Rule format details (Statement, Verification, Source, ID stability) declared in `data-model.md` alongside this plan, mirroring the precedent set by `specs/008-security-rules/data-model.md`.

Adopter shipping: added to `framework/bootstrap/ductus.md`'s Shared Files manifest under "ductus-owned shared files (strategy: update)" — alongside the security rule files.

### Migration of existing dogfood specs

Done specs were not migrated for the deleted fields — stale `title:`, `tags:`, `spec-ref:`, and `track:` fields remain. `/analyze` does not check them, so they cause no findings.

The one exception that needs active migration: **inline links for dependencies**. Each existing spec's frontmatter `dependencies` list must be reflected in the spec body via inline markdown links — otherwise the first derivation strips them. Migration task: for each existing spec, scan the body for inline links to declared deps; add a "References" list at the bottom of the spec body for any declared dep not already inline-linked.

### CI safety net

A GitHub Actions workflow (`.github/workflows/generators.yml`) runs the generators and derivations on PR and fails on any diff. Catches contributors who never ran `scripts/install-hooks.sh`.

A second workflow file (`framework/templates/ci/adopter-generators.yml`) is a template kept in this repository, never installed: no Shared Files manifest row writes it into an adopter's tree, and nothing in `README.md` or `docs/` points at it (measured 2026-10-20, scenario `the-adopter-ci-template-can-run`). Adopters who want CI enforcement copy it into their own `.github/workflows/`. Auto-shipping CI files via `/ductus` would require platform detection (GitHub Actions vs. GitLab CI vs. Buildkite) that's out of scope for this spec.

Both workflows reference their actions by full commit SHA with the release tag in a same-line comment (`SEC-DEPS-001`), the template included, so an upstream that moves a tag changes nothing either one runs. `generators.yml` also installs the Rust toolchain through `dtolnay/rust-toolchain`, whose `toolchain:` input names the release; rustup checks each component against the sha256 that release's channel manifest records, and does not verify the manifest's signature (022's plan, **Pinned inputs**, cites the sources). The template's first step after the checkout installs the runtime its other steps call, because an adopter's checkout carries none: `/ductus` keeps it in a per-machine store and links it from the gitignored `.ductus/bin/` (`framework/bootstrap/ductus.md` §Pointer materialization). The step downloads the x86_64 Linux release archive at the version its `DUCTUS_VERSION` names, checks it against the `DUCTUS_SHA256` beside it before anything runs, and puts the binary on `PATH` from outside the work tree, so the sync check cannot see it. The download is bounded by `DOWNLOAD_CONNECT_TIMEOUT_SECONDS`, `DOWNLOAD_MAX_TIME_SECONDS` and the step's `timeout-minutes` (`BE-TIMEOUT-001`), and is not retried, so `BE-RETRY-001` has nothing to govern: a failed download fails the job, which can be re-run. It is fetched over HTTPS only, at TLS 1.2 or later (`--proto '=https' --tlsv1.2`, `BE-DATA-001`), with curl's certificate-chain and hostname verification left on, never `-k` or `--insecure` (`BE-DATA-011`). That needs no Rust or cargo, which is what the release binaries are for (owner decision, 2026-10-20, scenario `the-adopter-ci-template-can-run`). A release cannot carry its own archive's hash, so the template always names a release already published. Their update process is this repository's weekly currency check: the `pins` check of `scripts/check-runtime-currency.sh`, run every Monday by `runtime-currency.yml`, reads the template along with the repository's own workflows and fails when a pin is behind its action's latest release or no longer names the commit its tag does, when `DUCTUS_VERSION` is behind this repository's latest release, and when `DUCTUS_SHA256` is not the sha256 that release published. A bump to the template changes only this repository's copy; an adopter who copied it re-copies it.

## Affected Files

### Templates

| File | Action | Purpose |
| --- | --- | --- |
| `framework/templates/spec/spec.md` | Modify | Remove `title:` from frontmatter |
| `framework/templates/spec/plan.md` | Modify | Remove `title:` from frontmatter; keep "Open Questions Resolved" only as an optional design-record section (AC7) |
| `framework/templates/spec/tasks.md` | Modify | Remove `title:` from frontmatter; remove `[simple]` marker documentation |
| `framework/templates/spec/data-model.md` | Modify | Remove `title:` from frontmatter |
| `framework/templates/spec/research.md` | Modify | Remove `title:` from frontmatter |
| `framework/templates/spec/scenario.md` | Modify | Replace `spec-ref:` with `section:`; remove `title:` from frontmatter |

### Commands

| File | Action | Purpose |
| --- | --- | --- |
| `framework/commands/specify.md` | Modify | Remove tag prompt step; remove title fill-in; remove tags-related instructions |
| `framework/commands/clarify.md` | Modify | Remove title check; remove tags advisory; add cross-spec scan step; add deps recompute on entry |
| `framework/commands/plan.md` | Modify | Remove title fill-in; remove "Open Questions Resolved" reference; remove `[simple]` marker proposal step; reframe Affected Files as planning aid; add cross-spec scan; add deps recompute on entry |
| `framework/commands/implement.md` | Modify | Remove `[simple]` marker reading; replace Affected Files boundary with `git diff` derivation; add cross-spec scan; add deps recompute on entry |
| `framework/commands/groom.md` | Modify | Remove `[promote-to-rule]` prefix instruction; specify "always re-walk every item not migrated on next pass" |
| `framework/commands/analyze.md` | Modify | Remove Fix Mode section; remove PKM title check; remove tags advisory; rename `spec-ref` check to `section`; change help-equivalence to dry-run-of-generator check; add body-link-vs-deps advisory; add configuration rule file to rule-file list |
| `framework/commands/amend.md` | Modify | Add deps recompute on entry |
| `framework/commands/target.md` | Modify | Remove `tags` from frontmatter parse; add deps recompute on entry |
| `framework/commands/help.md` | Modify | Add HTML marker comments around the five command tables; tables become generator output |
| `framework/commands/log.md` | No change | — |
| `framework/commands/status.md` | No change | — |

### Constitution

| File | Action | Purpose |
| --- | --- | --- |
| `framework/constitution.md` | Modify | Remove `tags` from frontmatter schema; remove "Starter Tag Vocabulary" table; remove `[simple]` marker bullet from §cost-levers; replace §constants and §env-vars with one-line pointer to `framework/rules/configuration-cross.md` |
| `constitution.md` (root) | Delete | Collapse to single canonical at `framework/constitution.md` |

### Project root files

| File | Action | Purpose |
| --- | --- | --- |
| `CLAUDE.md` (root) | Modify | Update `@import constitution.md` → `@import framework/constitution.md` |
| `README.md` (root) | Modify | Update `constitution.md` link to `framework/constitution.md` |
| `AGENTS.md` (root) | Modify | Remove "mirror constitutions" instruction; remove "run gen-claude-commands.sh" instruction |

### Generators (new)

| File | Action | Purpose |
| --- | --- | --- |
| `scripts/gen-help-tables.sh` | Create | Rebuild the help.md command tables from each command's frontmatter |
| `scripts/install-hooks.sh` | Create | One-time `git config core.hooksPath .githooks`; idempotent |

### Hooks (new)

| File | Action | Purpose |
| --- | --- | --- |
| `.githooks/pre-commit` | Create | ductus repo's hook — runs the generators and derivations on the commit's index, stages only what the commit may carry |
| `framework/bootstrap/hooks/pre-commit` | Create | Adopter-shipped hook stub; calls `framework/bootstrap/hooks/ductus-pre-commit`, which runs the derivations and carries the `# managed-by: ductus` sentinel |

### New rule file

| File | Action | Purpose |
| --- | --- | --- |
| `framework/rules/configuration-cross.md` | Create | `CFG-CONST-NNN`, `CFG-ENV-NNN` and `CFG-FLAG-NNN` rules with Statement / Verification / Source per data-model |

### Bootstrap installer

| File | Action | Purpose |
| --- | --- | --- |
| `framework/bootstrap/ductus.md` | Modify | Point at §Hook Installation in `framework/bootstrap/ductus-procedure.md`, which holds it; add `framework/rules/configuration-cross.md` to Shared Files (update strategy); add `framework/bootstrap/hooks/pre-commit` to Shared Files (create strategy) |
| `framework/bootstrap/configure/claude.md` | Modify | Allow `Bash(git config --get core.hooksPath)`, the hook check a step runs; 022's tasks 18 and 43 dropped the hook-install and hook-run entries from the canonical set |

### CI

| File | Action | Purpose |
| --- | --- | --- |
| `.github/workflows/generators.yml` | Create | ductus repo CI: run the generators and derivations; fail on diff |
| `framework/templates/ci/adopter-generators.yml` | Create | Shipped template adopters can copy into their own `.github/workflows/` |

### Existing dogfood spec migration

| File | Action | Purpose |
| --- | --- | --- |
| `specs/{000,001,002,003,004,005,006,007,008,009,010,011,012,013,014,015,016}-*/spec.md` | Modify | Add inline links in body for any declared frontmatter dependency not already linked (so the first derivation does not strip them) |

(No frontmatter migration on done specs — see the trade-off below.)

### This spec's own artifacts

| File | Action | Purpose |
| --- | --- | --- |
| `specs/017-derive-dont-ask/spec.md` | Modify (final task) | Strip `title:` and `tags:` from frontmatter |
| `specs/017-derive-dont-ask/plan.md` | Modify (final task) | Strip `title:` from frontmatter |
| `specs/017-derive-dont-ask/tasks.md` | Modify (final task) | Strip `title:` from frontmatter |
| `specs/017-derive-dont-ask/data-model.md` | Modify (final task) | Strip `title:` from frontmatter |
| `runtime/tests/golden/plan-basic.jsonl`, `runtime/tests/golden/implement-basic.jsonl` | Modify | Re-blessed for the dependency safety net each command walks again as sub-step 1.1 (task 43) |

## Data Model

See `data-model.md` for the configuration rule file structure, ID format, category abbreviations, current rule set, and the new spec/scenario frontmatter schema after deletions.

## Trade-offs

- **Symmetric hooks across ductus and adopters.** Considered: command-entry recompute only, no adopter hook. Rejected because drift between commits is a real failure mode (a teammate pulls an out-of-date branch and reads stale deps without running a ductus command). The user explicitly pushed for symmetry — if hooks are right for ductus, they're right for adopters.
- **Adopter hook installs only when no existing hook system is detected.** Considered: always install (clobbering existing hooks). Rejected because an adopter project can already run husky, lefthook or pre-commit-py, which §Hook Installation in `framework/bootstrap/ductus-procedure.md` detects, and clobbering their setup is a pipeline-violating action. Skip-and-warn-with-snippet keeps the adopter in control.
- **No `gen-root-constitution.sh` generator.** Q2 collapsed the twin constitutions; the divergence the generator would have managed is gone.
- **Existing dogfood specs not migrated for deleted fields.** Stale `title:`, `tags:`, `spec-ref:`, `track:` fields remain in done specs; the open-schema rule ignores them. The result kept is visual noise in specs 000 to 016; the result given up is a stripped corpus, which would edit each spec numbered 000 to 016 for fields the open-schema rule already ignores and change no behavior.
- **CI templates ship but aren't auto-installed for adopters.** Auto-installing requires CI-platform detection (GHA vs. GitLab vs. Buildkite) that's out of scope. Adopters with CI enforcement opt in by copying the template.
- **The pre-commit hook runs all generators unconditionally** rather than gating on which files changed. Trades sub-second hook execution time (measured in `spec.md`) for a hook script that can't have wrong gate logic.
- **Removing the checkbox `--fix` is irreversible.** A user who relied on `--fix` to flip checkboxes after hand-implementation loses that workflow. The framework's position becomes "use `/implement`," and the trade-off is documented in the spec's Q1 resolution. Rolling back requires another spec.

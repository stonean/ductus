# 018 — Adopter-Owned Pre-Commit Plan

Implements [018 — Adopter-Owned Pre-Commit](spec.md).

## Overview

Three on-disk changes to `framework/bootstrap/hooks/`, one substantive rewrite of `framework/bootstrap/ductus-procedure.md` §Hook Installation plus `framework/bootstrap/ductus.md` §Shared Files, and a signpost block on spec 017. The split is plumbing — no new behavior the framework didn't already do, just a different ownership model for the hook file. Risk surface is the detection ladder's precondition for a wired outcome, which skips wiring a `.githooks/pre-commit` that does not invoke the inner hook. The runtime's `--staged` readers then read the index the pending commit records, and the inner hook copies a path-list commit's re-staged specs into the shared index (§The pending commit's index), so a `git commit -a` and a path-list commit are derived, labelled and size-checked as a plain commit is (AC15). No data model, no event contracts, no error codes.

## Technical Decisions

### Rename, don't recreate, the inner file

`framework/bootstrap/hooks/ductus-pre-commit` holds the former `framework/bootstrap/hooks/pre-commit`'s content, so its history carries across the split: `git log --follow --name-status -- framework/bootstrap/hooks/ductus-pre-commit` reads it at `ff4eae28` as a whole copy of the old hook (`C100`) and follows it back to `007b5960`, which added it. It keeps the sentinel on line 2, runs the frontmatter derivations (`ductus derive-dependencies` and `derive-references`), and stages their output.

### Outer stub is a fresh file

The new `framework/bootstrap/hooks/pre-commit` is written from scratch as the adopter-owned outer stub. Content per `spec.md` §Design > Outer file. It replaces the old hook at the same source path, so git records it as a change to that path (`git show --stat ff4eae28`), its history the old hook's. Acceptable — the file is fundamentally a different artifact under the new model, and an adopter's copy is written by `/ductus`'s manifest pass, so it carries none of this repository's history.

### Hook Installation rewrite

Two substantive edits to the section, each motivated by the spec:

1. **Detection ladder.** **§Hook Installation** in `framework/bootstrap/ductus-procedure.md` has five cases: already wired, the `.githooks` value a pre-059 run wrote from a project in a repository subdirectory (rewired), a custom hooks path, a third-party hook system, and no conflicts (fresh install). Every third-party hook system (`.husky/`, `.pre-commit-config.yaml`, `lefthook.yml`, `lefthook-local.yml`) is one branch with skip-and-warn behavior. No case detects `.githooks/pre-commit` by sentinel — under this model it is never ductus-managed, so its presence says nothing about ductus.

2. **Inline `core.hooksPath` + `chmod +x`.** `framework/bootstrap/hooks/install.sh` is deleted; its two actions move into `framework/bootstrap/ductus-procedure.md`'s §Hook Installation section's fresh-install path: `git config core.hooksPath {P}.githooks` (`.githooks` at the repository root) and `chmod +x` on the hook files. Both are idempotent on re-runs.

### Manual integration snippet path change

The snippet (printed when the detection ladder hits a third-party hook system or non-`.githooks` `core.hooksPath`) changes from `./.githooks/pre-commit` to `./.githooks/ductus-pre-commit`. Two callsites: the prose snippet in `framework/bootstrap/ductus-procedure.md` §Hook Installation > Manual integration snippet, and the hook installation status line of `framework/bootstrap/ductus-procedure.md` §Post-Scaffolding Output. Both update. The reason: a project whose own hook runner, not `core.hooksPath`, runs its hooks must call the file ductus keeps current, and the inner hook is the one `/ductus` updates on every run and is safe to call from another runner, while the outer stub is the adopter's own (**§Manual integration snippet** in `specs/018-adopter-owned-pre-commit/spec.md`).

### Spec 017 signpost

Inserted as a top-of-file block-quote, after the H1 and before the lead paragraph. Markdown form:

```markdown
> **Signpost (post-018):** The adopter pre-commit hook design is
> [018-adopter-owned-pre-commit](../018-adopter-owned-pre-commit/spec.md)'s.
> The shipped file at `framework/bootstrap/hooks/pre-commit` is an
> adopter-owned outer stub written via `create` strategy. The ductus-owned
> generator orchestration is `framework/bootstrap/hooks/ductus-pre-commit`,
> written via `update` strategy. No install script ships; the install actions
> are in `framework/bootstrap/ductus-procedure.md` §Hook Installation.
```

This spec edits nothing else in 017. The block-quote form makes the signpost visually distinct from 017's normal content.

### The pending commit's index

The runtime's `--staged` readers read the index the commit records, the one git names in `GIT_INDEX_FILE`, rather than the shipped hook re-running its passes in a scratch copy of that index as this repository's own hook does (the scratch repository its header comment describes, `.githooks/pre-commit`). A reader of what a commit stages then reads what the commit carries for every caller, and a commit pays for no checkout of the index into a temporary directory, which in this repository is 1,565 files and 33 MB (0.17 s, `git checkout-index -a`, 2026-12-09) and grows with an adopter's repository (the agent's recommendation, adopted by the operator, 2026-12-09). `ProjectRepository::staged_index` reads the named file only when its directory, canonicalized with `..` and symbolic links resolved, is the repository's own git directory canonicalized the same way, where git writes a hook's index (a linked worktree's own, under the common one), and compares the two by whole path (`BE-INPUT-004`; the agent's recommendation, adopted by the operator, 2026-12-09), so a test that builds its own repository under another repository's hook variables reads its own (066 task 8's `the_fixture_tests_pass_under_a_hooks_git_variables`), and it resolves a relative value, which a plain commit passes (`.git/index`), from the work tree's root, where git runs the hook. **§What a commit carries** in `specs/018-adopter-owned-pre-commit/spec.md` gives the probe that shows where git writes each kind's index and where it runs the hook. The variable is optional with no default: unset, or naming a file anywhere else, it reads no pending commit's index, and the readers read the repository's own (`CFG-ENV-001`). A named file that does not exist reads as an empty index, as git reads it (`GIT_INDEX_FILE=.git/no-such-index git ls-files` lists nothing and exits 0, git 2.56.1, 2026-12-09). The runtime reads `GIT_INDEX_FILE` once, when its process starts (`init_index_file_env`, which `main` calls beside the other environment captures; `CFG-ENV-001`), and `docs/runtime.md`'s environment-variable inventory lists it (`CFG-ENV-002`). The inner hook copies each spec it re-stages into a path-list commit's shared `index.lock` with `update-index --cacheinfo`, whose path is named from the work tree's root, so it is prefixed with `git rev-parse --show-prefix`. It writes the committed blob whatever the entry held, since git holds that lock from before the hook runs until the commit is made, so the entry is the one git staged from the working tree for the named path (**§What a commit carries** in `specs/018-adopter-owned-pre-commit/spec.md` gives the probe that shows the lock held during the hook, and `runtime/tests/commit_kinds_hook.rs`'s path-list cases, at the repository root and in a subdirectory, the copy and its prefix).

### Verification approach

The end-to-end ACs (AC9, AC11) require a real `/ductus` run against a sandbox project to verify the fresh-install path. The verification is manual — run `/ductus` against a temp directory (a clean repo with no hooks) and inspect the resulting file layout. The ductus repo's own CI does not exercise this code path (`.github/workflows/generators.yml` runs the generators and fails on a changed tree, and none of the six workflows under `.github/workflows/` boots a fresh adopter project: `runtime-acquisition.yml` exercises only the runtime's acquisition, and framework-checks' `scripts/tests/test-install.sh` only that `install.sh` writes the bootstrap command, read 2026-12-09). Manual sandbox verification is the discharge criterion for those ACs.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `framework/bootstrap/hooks/pre-commit` | Rename → `ductus-pre-commit`, then re-create at original path with new content | Old contents become the inner file (ductus-owned); new contents at the same path become the outer stub (adopter-owned) |
| `framework/bootstrap/hooks/ductus-pre-commit` | Create (via rename), then modify | Ductus-owned generator orchestration; sentinel on line 2 preserved; copies a path-list commit's re-staged specs into the shared index |
| `framework/bootstrap/hooks/install.sh` | Delete | Replaced by inlined actions in §Hook Installation |
| `framework/bootstrap/ductus.md` | Modify | §Shared Files manifest (split 1 row → 2) |
| `framework/bootstrap/ductus-procedure.md` | Modify | §Hook Installation (rewrite ladder, inline `core.hooksPath` + `chmod`); update Manual integration snippet path |
| `runtime/src/primitives/mod.rs` | Modify | `ProjectRepository::staged_index`, read by `list_staged_specs` |
| `runtime/src/primitives/check_artifact_size.rs` | Modify | The staged size check reads `staged_index`, once for the project files and once for the parts |
| `runtime/src/main.rs` | Modify | Captures `GIT_INDEX_FILE` at startup with the other environment variables |
| `runtime/src/schema/descriptions.rs` | Modify | `derive-dependencies`', `derive-references`' and `check-artifact-size`'s descriptions name the index `staged` reads |
| `runtime/tests/mcp.rs` | Modify | The descriptions hold the detail this spec points at |
| `scripts/mutation/pending-commit-index-018.py` | Create | Mutants of the index readers, the index-file rule, its startup read and the descriptions |
| `docs/runtime.md` | Modify | §Environment variables lists `GIT_INDEX_FILE` |
| `runtime/CHANGELOG.md` | Modify | `[Unreleased]` entries |
| `.github/workflows/runtime.yml` | Modify | Triggers on both shipped hooks, which `runtime/tests/commit_kinds_hook.rs` commits through |
| `runtime/tests/commit_kinds_hook.rs` | Create | A plain, `-a` and path-list commit through the shipped hooks, at the repository root and in a subdirectory |
| `runtime/tests/index_file_env_startup.rs` | Create | The `--staged` readers read the `GIT_INDEX_FILE` the process started with |
| `runtime/tests/common/mod.rs`, `runtime/tests/size_hook.rs`, `runtime/tests/consolidate_hook.rs` | Modify | The fixture helpers the hook tests share |
| `specs/017-derive-dont-ask/spec.md` | Modify (signpost only) | Insert block-quote signpost after the H1; do not touch body, ACs, or resolved questions |
| `specs/018-adopter-owned-pre-commit/plan.md` | Create | This file |
| `specs/018-adopter-owned-pre-commit/tasks.md` | Create | Task breakdown |

Of the CI workflows only `.github/workflows/runtime.yml` changes, to trigger on the outer stub as well as the inner hook.

## Trade-offs

- **Two files for adopters to inspect.** When debugging a failed pre-commit, the adopter has to know the wiring goes outer → inner. Mitigated by the outer stub's comments, which say the file is the adopter's and the hook beside it ductus's (`framework/bootstrap/hooks/pre-commit`), by the inner hook's `# managed-by: ductus` line, and by the manual-integration snippet pointing at the inner file as the public entry point.
- **No migration from a spec-017 hook.** No release shipped a spec-017 hook on its own (`spec.md` §Migration), and a project that still holds one gets the skip report of `framework/bootstrap/ductus-procedure.md` §Hook Installation, with the manual integration snippet.
- **`install.sh` deletion drops a (theoretical) manual reinstall path.** Adopters who deleted their hooks and don't want to re-run `/ductus` would have lost a single command (`bash framework/bootstrap/hooks/install.sh`). The replacement is two commands (`git config core.hooksPath .githooks; chmod +x .githooks/*`). This is fine on an assumption: that no adopter re-runs `install.sh` standalone. An adopter's history is out of reach from this repository, so it cannot be checked here, and no report has named the path.
- **The outer file's `set -euo pipefail` (`framework/bootstrap/hooks/pre-commit`) propagates the inner file's failures unchanged.** A failing generator in the inner file still aborts the commit, which is the desired behavior. The trade-off this avoids: trying to make the outer file "smart" about partial failures (e.g., letting the adopter's checks run even when ductus's checks fail). Out of scope and would invert the ownership model.

---
section: "Generators and Hooks"
---

# Tracked-specs-not-worktree

> **Note:** The derivations this scenario governs are the `derive-dependencies` and
> `derive-references` runtime primitives
> ([067-analyze-and-audit-checks](../../067-analyze-and-audit-checks/spec.md)'s `adopter-generator-promotion`).

## Context

`specs/017-derive-dont-ask/spec.md` §Generators and Hooks / AC12 specified the ductus-repo and adopter pre-commit hooks as: *"Runs all generators unconditionally on every commit and stages any changes — trades a fraction of a second per commit for a one-line implementation that can't get the gate logic wrong."* The implementation enumerated specs with a **worktree glob** (`specs/[0-9][0-9][0-9]-*/spec.md`) inside both `gen-spec-deps.sh` and `gen-readme-table.sh`, and the hooks then force-`git add`ed every matched `spec.md` plus `README.md`.

That conflates *what is in the worktree* with *what is being committed*. An untracked, in-progress draft — e.g. a `/specify` spec the author created but has not yet `git add`ed — sits in the worktree. So any commit, on any unrelated change, would: rewrite the draft's frontmatter, regenerate the README to list it, force-`git add` the draft (`A`) and the README, and commit both. A half-written draft with a malformed or circular link would additionally fail `gen-spec-deps.sh`'s cycle check under `set -e` and **block the unrelated commit entirely**.

This is the precise failure the spec exists to prevent. 017's governing principle (AGENTS.md: *"Never design framework features that depend on human diligence or discipline"*) is what motivated auto-staging in the first place — so authors need not *remember* to run generators. But the worktree-scoped implementation imposed a *new* discipline: "don't have a draft spec open when you commit unrelated work." The fix removes that discipline rather than documenting it.

## Behavior

- `derive-dependencies` and `derive-references` MUST enumerate the feature-spec set from the **git index**, not a worktree glob. A spec that is tracked or staged is processed; an untracked draft is not — it is never rewritten and never enters the dependency/cycle graph, and the result names it in `untracked-skipped`.
- The pre-commit hooks (`.githooks/pre-commit` and the shipped `framework/bootstrap/hooks/ductus-pre-commit`) MUST stage only spec files **already part of the commit** (`git diff --cached`). A derivation's `dependencies:` rewrite on an already-staged spec is captured; untracked drafts and unstaged edits to other tracked specs are not swept in.
- A brand-new spec is processed and staged on the commit that first `git add`s it (it is in the index from that point) — the common "create a spec, then commit it" flow is unchanged.
- Outside a git repo (no index to consult), the primitives fall back to walking the worktree (`list_tracked_specs` in `runtime/src/primitives/mod.rs`). This path is exercised by `the_worktree_walk_contains_the_spec_root_and_names_an_outward_feature` in the same file, which walks a temp dir holding no repository; the golden fixtures in `runtime/tests/derive_dependencies_golden.rs` each build a git repository.
- `untracked_specs_are_never_rewritten_and_are_reported` in `runtime/tests/derive_dependencies_golden.rs` covers the core invariant: in a git repo with one tracked spec and one untracked draft (both carrying body links), the tracked spec's `dependencies:` are derived and the untracked draft is left byte-for-byte untouched.

## Edge Cases

- **Unstaged edits to a tracked spec while committing something else**: neither hook rewrites that spec's worktree copy. The shipped hook runs `derive-dependencies --write --staged`, which rewrites only the specs in the pending commit, and the repository's hook derives in a scratch copy of the commit's index and writes back only a file the commit carries. The author's unstaged edits stay as they were, and the commit's scope is respected.
- **CI / fresh checkout**: every spec is tracked, so the index scope and the old worktree glob are identical — AC11's "fresh checkout produces no diff" invariant is preserved.
- **`git rm`'d spec**: removed from the index, so it drops out of the dep graph on the same commit, matching the deletion.

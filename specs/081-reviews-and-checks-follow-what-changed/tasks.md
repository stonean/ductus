---
next-task: 19
---

# 081 — Reviews and checks follow what changed Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 10. Share the helpers AC15 and AC16 reuse

- [x] Pin `.markdownlint-cli2.jsonc` in `.ductus/config.toml`, the shipped source here, so it stays code; this lands first, since each commit is judged by its own tree's pins and a commit before the pin would leave the file no code
- [x] Make `pinned_match` (`runtime/src/primitives/apply_manifest.rs`), `tables_under` and `first_span` (`runtime/src/primitives/check_artifacts.rs`) and the entry checks of `validate_disabled_entry` (`runtime/src/primitives/discover_rule_files.rs`) `pub(crate)`, with no change to what any caller does
- [x] Give `runtime/src/host.rs` one function for the default `{project}` that `Host::defaults` uses, and a `(config_dir, layout)` table beside `AGENT_CONFIG_DIRS`
- [x] Extend `host.rs`'s registry test to hold the `layout` column to `framework/bootstrap/ductus.md` §Agent Registry

- **Done when**: every existing test passes unchanged, and the registry test fails when a row's `layout` in the table differs from §Agent Registry

## 11. AC15's compiled set of installer-written paths

- [x] Create `runtime/src/primitives/installed_paths.rs`: the shared `update` destinations outside the artifacts, each `claude-style` agent's `{config_dir}/commands/{project}/` and `{config_dir}/commands/ductus.md`, and each `pi` agent's `{config_dir}/prompts/{project}-*.md`, `{config_dir}/prompts/ductus.md` and `{config_dir}/extensions/ductus.ts`, with `{project}` substituted and a pinned path left in code through `pinned_match`
- [x] Add the parity test reading `framework/bootstrap/ductus.md` from `CARGO_MANIFEST_DIR`: every destination under a `(strategy: update` heading or bold label that is not an artifact falls in the set, and every set entry is named by one

- **Done when**: the parity test passes, and is shown to fail with one entry removed from the set and with one `update` row added to a copy of the manifest; unit tests cover a deletion under a directory, a `{project}-*.md` match and a non-match, and a pinned hook

## 12. The `[[review.exempt-paths]]` key and its validation

- [x] Add the `exempt-paths` table with `path` and `reason` to the `review` section of `runtime/src/schema/config_keys.rs`
- [x] Validate each entry as a disabled rule file is validated, with `PrimitiveError::InvalidExemptPath` in `runtime/src/primitives/mod.rs` naming the entry's index, the field and the file
- [x] Add a checked variant of `entry_pattern` (`runtime/src/primitives/compute_review_scope.rs`) that tells a literal path from a pattern that does not compile, leaving the plan matcher's lenient use unchanged

- **Done when**: a unit test halts on each malformed shape (not a table, a missing or non-string `path` or `reason`, a pattern that does not compile, a reason under `MIN_REASON_LEN` once trimmed) with the entry and the file in the message, and accepts a literal path, a trailing-`/` directory and a glob

## 13. One rule per tree: `CodeRule`

- [x] Create `runtime/src/primitives/code_rule.rs`: a rule built from one configuration and the spec root, classifying a path as an artifact, installer-written (AC15), exempt by the first matching entry in file order (AC16), or code
- [x] A strict build, from the working tree or a named commit, halts on a configuration that does not parse or a malformed entry; a lenient build, from a walked commit's blob found by `paths::resolve_config`'s tiers, exempts nothing on either, and is memoized by blob id

- **Done when**: unit tests prove the classification order, first-match counting across two overlapping entries, a pinned path an entry matches left out, a tree with no configuration applying AC15 with no pins, a lenient malformed configuration exempting nothing, and a strict one halting; a `git_fixture::subdirectory_project` fixture and a configured-`specs-root` one each read a commit's configuration through `ProjectRepository::to_git`; each test fails with its behavior removed

## 14. `check-unreviewed-code` classifies by each commit's rule

- [x] Classify each walked commit's paths by that commit's lenient rule in `unclaimed_code` and the `done` spec share, a fold's brought paths by the rules of the commits that brought them, and halt only on `at`'s strict rule, under `--since` too
- [x] Add `installed-path-count`, `exempt-paths` and `exempt-paths-count` to `CheckUnreviewedCodeResult`, with `exempt-paths` moving to `lists-file` past the read size, and a CLI report line per entry that left a path out, in `runtime/src/main.rs`
- [x] Rewrite the module doc of `runtime/src/primitives/check_unreviewed_code.rs` to name each input it reads from the working tree

- **Done when**: fixtures prove an unpinned hook or command-file change unreported and a pinned hook's or a `create` destination's reported, a pin added after a commit leaving that commit's path no code, an entry's match left out and a non-match kept, an entry added after a commit leaving that commit's path code, a malformed entry at `at` halting and one in an earlier commit exempting nothing, and a `pi` prompt's deletion left out; `runtime/tests/result_sizes.rs` covers `exempt-paths`; the new CLI line starts with `check-unreviewed-code:` and a single space, never a path line's three-space indent, and holds no `was not examined:`, so neither `sed` pattern in `framework/templates/ci/adopter-generators.yml`'s unreviewed-code step reads it as a path or a subject, and the hooks, which pass stderr through, need no change

## 15. `compute-review-scope` classifies by each commit's rule

- [x] In `attribute_window`, classify each commit's paths for this spec by that commit's lenient rule; a path every giving commit left out, and not uncommitted code, leaves `scope` for `excluded`
- [x] Classify uncommitted paths and a first review's plan entries by the working tree's strict rule, keep a path the record leaves open or unread in scope, and add `installed-path-count`, `exempt-paths` and `exempt-paths-count` to the result

- **Done when**: fixtures prove AC15 both ways (an unpinned installer path owes no review and leaves scope, a pinned one owes one), AC16's match, non-match and halt, a path one commit exempts and a later commit's tree does not still owed, an open finding on an exempt path held in scope, and a first review's held files (`first_review_reads`' `hold_in_scope`) classified by the rules of the commits that changed them, so an installer-written or exempt path is not re-added; `runtime/tests/result_sizes.rs` covers `exempt-paths`

## 16. Descriptions and the changelog

- [x] State AC15's set, AC16's key and the per-commit tree in both primitives' descriptions in `runtime/src/schema/descriptions.rs`
- [x] Add the Unreleased entry to `runtime/CHANGELOG.md`, classifying the change as additive

- **Done when**: `runtime/target/release/ductus compute-review-scope --help` and `check-unreviewed-code --help` state the rule, and `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass

## 17. The governing text

- [x] `framework/constitution.md` §grounding's blast-radius rule gives unpinned installer-written paths the artifacts' checks, cutting what it adds
- [x] `framework/bootstrap/ductus.md` §Project Configuration and `docs/configuration.md` say pinning makes an installer-written file code, owing a review that under `unreviewed-push = "block"` stops a push, and list `exempt-paths`, with a commented example in the installer's block
- [x] `framework/reference/review.md` §Window and coverage states the rule

- **Done when**: 019's `the_configuration_doc_documents_the_registry` and `the_installer_documents_the_registry` pass, `framework/constitution.md` stays within the 49,000-byte ceiling `scripts/lint-governing-size.sh` holds it to, and a prose-claim sweep (`scripts/stale-literals.sh`, then a search for claims that every path outside the artifacts is code) finds no stale claim; after the push, a scratch-adopter bootstrap (`.ductus/docs/agents/developing-ductus.md` §Exercising an installer change without a push, on a subject far enough behind to cross the whole migration chain) has `check-unreviewed-code --at` the update's commit report none of its installer-written files, and an edit to a pinned hook reported

## 18. Cross-spec back-links

- [x] Correct 084's Edge Case "A later update's commit is unclaimed code like any other" and its Resolved Question "A seed's window starts after the commit that adds it", citing this spec
- [x] Add the new result fields and `exempt-paths` to 084's data model, and a pointer to them in 066's data model, keeping it under 50,000 bytes
- [x] Add a `> **Signpost:**` back-linking this spec to 019's and 022's `spec.md`

- **Done when**: `check-review-gate` on 081 reports no undischarged cross-spec impact, each edited spec lints clean, and no edit leaves 019, 022, 066 or 084 an unchecked box or unticked criterion

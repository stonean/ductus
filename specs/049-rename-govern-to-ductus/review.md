---
spec: 049-rename-govern-to-ductus
last-run: 2026-12-02T18:09:47Z
reviewed-against: 28450b8096c5d1e4fa266c8bc396e0cb11729c52
diff-base: 1b4779d9ba9344a8e1dce8ab758996c5eeaf9591
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 32
scope: 35
unread:
  - runtime/src/schema/primitives.rs
  - runtime/CHANGELOG.md
  - .ductus/reference/audit.md
excluded: 650
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest: {}
criteria-judged: 14
criteria-met: 14
criteria-verdicts:
  - label: AC1
    digest: b456763485439874246aa95078a69582c006e908fc91ed4ba0b88d53d82943ae
  - label: AC2
    digest: 6e2a759bebeae938141cf5e30a55b077524cd27278c7e73dfc0d864cc2b3952f
  - label: AC3
    digest: 35e44fbf35e881e2938bbc3a546177d5e0fa577dc76e694567095c5f794ff1ff
  - label: AC4
    digest: 1e0afe19be2eaad6f1b7d3f36ec0a3ba6109b95e5e51802ba86336605bdd23a0
  - label: AC11
    digest: 7b9785d01ead8d9d6377d6041c898c1616e53d8c5a9e785b59fd0b47a1257bd0
  - label: AC5
    digest: 02f607bbc786da24c2c01390bdb0374b4b964986d20fb0c2ec7a5f943177c9ab
  - label: AC6
    digest: 0b82da6ccc747c82955065e43af8a448e9cff67f2db26b58b69785774f32da34
  - label: AC12
    digest: 9f65dd308ee73e3d7775be4bb27d74745a863ebbb04c18eb1243b56a059c8634
  - label: AC13
    digest: b15f554566e3261a1aae914b5cdea87af24764adb83013aa5e6900d3b8f22549
  - label: AC7
    digest: 614f97d2e684c567439f4d3e0584b3d0305b6ed6790eb567dc4f6d034812e753
  - label: AC8
    digest: e26e8b98058be5ce70c4e93a7c99a4b1f1c3fd5ccbc51c541d295e479969a1d6
  - label: AC9
    digest: b6477db27733f0643da230af60bfa996b528f4ce84295af199832db74c98a555
  - label: AC10
    digest: 7032e10debb8d5e95b7b964acc0e772a1dc40009d0e39fe9de31e5f3e73f50db
  - label: AC14
    digest: 95e331835f42807b52fb3f4acfe65abcafe3b46b16af1ce431aba219b7e9f239
blocking: false
dispositions:
  fixed: 24
  deferred: 0
  waived: 3
  undispositioned: 0
decisions:
  - key: other — Host::load probes each config tier twice, once to read the file and once to name it in an error — `runtime/src/host.rs`
    outcome: waived
    reason: the second probe only names the file in an error and never decides which file is read; the window between the two probes is sub-millisecond, and a wrong name there misleads an error message, never a read
    decided-at: 2026-12-02T18:09:47Z
    decided-by: rule
  - key: convention — the spec records rename-time counts with no method (934 gvrn references, 210 and 69 in spec bodies) — `specs/049-rename-govern-to-ductus/spec.md`
    outcome: waived
    reason: the counts motivated a decision already shipped and were taken by a method the spec never recorded; this run's git grep -o at the sweep's parent 9da4a7ae^ gives other figures (1,074 gvrn in 148 files, 736 .govern/, 1,375 /gov:), so they can be restated but not re-derived, and no gate or later reader acts on them
    decided-at: 2026-12-02T18:09:47Z
    decided-by: rule
  - key: other — 049's analysis.md records a run against artifacts that have since changed — `specs/049-rename-govern-to-ductus/analysis.md`
    outcome: waived
    reason: /ductus:analyze runs next and rewrites the record; until then the completion gate's analyze-stale check holds done
    decided-at: 2026-12-02T18:09:47Z
    decided-by: rule
---

# Review — 049-rename-govern-to-ductus

## Summary

The five passes read 049's scope at 28450b80, in four parts, each briefed to read the five loaded rule files whole (231,962 bytes), plus a part that judged the criteria. No pass found a rule violation. Of 27 observations, 24 were fixed in this run (1f009cb6, bd38d92d, 28450b80) and 3 waived by the rule.

One observation broke AC11's contract: Pre-run Migrations steps 2 and 7.3 named `.ductus/config.toml` as the file `govern-dir-consolidate` makes active, so a host following them would write the marker into a partial file. It is fixed in 1f009cb6 and 28450b80. A host agent then drove Pre-run Migrations alone, not a whole `/ductus` run, on a pre-042 fixture through the 0.28.0 entries. AC11's met verdict rests on that run. It left ductus-rename step 10's settings rewrite, step 9's converge branch and the manifest's `.gitignore` rewrite unexercised. The same run found `criterion-label-backfill` reading pins from `.ductus/config.toml` before `ductus-rename` moves the config. The owner chose to fix that in this run (the agent's recommendation, adopted by the operator, 2026-12-02).

Three scope entries were not read whole. They are listed in unread:

- `runtime/src/schema/primitives.rs` (580,746 bytes): lines 9367 to 9456 and the whole `CheckStepReferencesArgs` item were read, not the rest.
- `runtime/CHANGELOG.md` (707,783 bytes): the window's diff (55,447 bytes) and `[Unreleased]` were read, not the released history before the window.
- `.ductus/reference/audit.md`: diffed whole against its source, `framework/reference/audit.md`, which was read whole, with `{project}` substituted; the diff was clean, and the file itself was not read line by line.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

25 of 366 commits in the window left a path to no spec.

14 of 14 acceptance criteria judged met.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

*None.*

## Low-confidence findings

*None.*

## Waived findings

*None.*

## Deferred findings

*None.*

## Acceptance criteria

- AC1 — met: grep -rniP '\bgovern\b|\.govern|govern[-_/]|gvrn|/gov:|\bgov:' over framework scripts runtime/src .github README.md AGENTS.md = 326 matches in 56 files, all read: every one is a legacy-tier fallback (`.govern/`, `.govern.toml`, `.govern.session.toml` in runtime/src/schema/paths.rs and its tests), a migration body or registry entry (framework/migrations*), the retired-path stub (framework/bootstrap/govern.md, scripts/audit/transitional-bootstrap-parity.sh), a history comment naming `gvrn-v*` tags (.github/workflows/runtime-release.yml, fetch_archive.rs), the sweep tests (mechanical_sweep.rs, analyze_subjects.rs) or the English verb 'govern' (api-backend.md, security-cross.md, AGENTS.md:9); README.md has zero matches; stonean/govern appears once, as the old self-update URL in transitional-bootstrap-parity.sh's header; scripts/tmp-rename-sweep.py is untracked and excluded via .git/info/exclude, so not an artifact; scripts/audit/rename-sweep-residue.sh (Family 24, 952 md files) and run-all.sh exit 0
- AC2 — met: `git show 9da4a7ae -- 'specs/*/spec.md'` changes no `status:` line (only criterion text, and the unchecked boxes shown are context lines renamed in place); `ductus check-audit-records` examined 83 specs, 81 done, 0 findings (no blocking record); run-all.sh exit 0 incl. done-spec-criteria (81 done) and analyze-record; the full `/ductus:analyze` was not run across the corpus
- AC3 — met: framework/migrations.toml entry `ductus-rename` (0.28.0) and framework/migrations/ductus-rename.md steps 2 (directory), 4 (pins), 6 (installed bootstrap), 7 (namespace when it named the project), 8 (hook), 9 (.mcp.json), 10 (permissions), 11 (markers) in one run; scripts/audit/migration-coverage.sh exit 0 and scripts/tests/test-migration-coverage.sh all cases pass; the procedure is host-executed prose, so no test drives its steps
- AC4 — met: framework/migrations/ductus-rename.md step 1 lists six present-state signals and 'If none is present, exit silently'; the convergence rule keeps every move idempotent; the registry marker `[migrations].last_applied` also skips it (ductus-procedure.md §Pre-run Migrations); read, not driven, since no runtime primitive runs it
- AC11 — met: Rests on Pre-run Migrations driven alone, not a whole /ductus run: ductus-procedure.md steps 2 and 7.3 now name `.govern/config.toml` after govern-dir-consolidate and `.ductus/config.toml` after ductus-rename, matching govern-dir-consolidate.md step 2; on a pre-042 fixture (root .govern.toml, pins, unknown [custom] key) the log and fixture show exactly one full config at every point, the config reaching .ductus/config.toml with [custom] mykey and the pins rewritten to .ductus/scripts/gen-spec-deps.sh and .ductus/constitution.md, every tracked file renamed with a destination (ac11-before.txt to ac11-after.txt, git status shows R entries), check-orphaned-references 0 findings; the host's late marker write was its own slip, the text says per entry in the file the entry made active; ductus-rename step 10 (settings permissions), the step 9 converge branch and the manifest .gitignore rewrite were not exercised
- AC5 — met: framework/bootstrap/govern.md (450 bytes) tells the agent to change nothing and the user to run README.md line 24's install.sh one-liner; `git show gvrn-v0.27.2:framework/bootstrap/govern.md` line 879 confirms the old bootstrap's post-write check wants the `# govern` heading; scripts/audit/transitional-bootstrap-parity.sh exit 0 and fails on each break (see AC14)
- AC6 — met: `git ls-remote --tags origin 'gvrn-v*'` = 47 tags, `gh release list` = 47 gvrn-v releases, gvrn-v0.27.2's 12 assets were created and last updated 2026-08-14 (before the rename); diff of runtime/CHANGELOG.md from `## [0.27.2]` down against `git show gvrn-v0.27.2:runtime/CHANGELOG.md` shows 4 changed lines, all the AGENTS.md exception (another project's name replaced by a description of its shape, e.g. 'from an adopter repo's own spec 017')
- AC12 — met: crates.io API for gvrn (User-Agent `ductus review (https://github.com/stonean/ductus)`): max_version 0.27.3, 49 versions, 0 yanked, description 'DEPRECATED — renamed to `ductus`. Install `ductus` instead…', repository `https://github.com/stonean/ductus`
- AC13 — met: `git tag -l`: gvrn-v0.27.2 then ductus-v0.28.0, v0.28.1 … v0.66.0 (no restart); crates.io ductus earliest version 0.28.0, newest 0.66.0; `bash scripts/audit/version-agreement.sh` exit 0 with version pin 0.66.0 = runtime/Cargo.toml version 0.66.0 = newest `## [0.66.0]` heading of runtime/CHANGELOG.md
- AC7 — met: `bash scripts/audit/run-all.sh` exit 0 at 6b97cf84 and again at 28450b80, after the commit: installer-registry-parity, installer-command-parity, host-namespace-parity (namespace "ductus"), transitional-bootstrap-parity, migration-coverage 10b-10f, sweep-residue all examined and clean; run-all.sh's only skip path is check-zero failing, which did not occur; 95f3c58f changed only comments in permission-wildcard-position.sh and shipped-anchor-resolution.sh and no family was disabled (the stub left check_step_references.rs BOOTSTRAP_FILES because it holds no procedure, a subject narrowing, not a family exemption)
- AC8 — met: CI `runtime` run 46920514611 on 95f3c58f = success; `runtime/` changed after it only in bf00dc58 (the pin-project-lite lockfile bump) and bd38d92d (a test renamed), and the pre-commit hook's fmt, clippy and cargo test passed on bd38d92d's tree with 0 failed; generators workflow run 46935470271 on 28450b80 = success; scripts/gen-claude-commands.sh (DUCTUS_BIN set), gen-help-tables.sh and gen-configure-mcp.sh run in a clone at HEAD leave `git status` clean; runtime/tests fixtures and goldens keep `.govern*` and `gvrn` only as deliberate legacy-tier fixtures (cross_service.rs, specs_root_override.rs and parity.rs comments say so); golden re-blessing goes through `common::maybe_bless` (BLESS=1), re-blessing itself not re-run
- AC9 — met: README.md has no `govern`, `gvrn` or `/gov:` match and its install.sh one-liners (lines 24 and 125) and `.ductus/config.toml` references use the new name; framework/bootstrap/ductus.md names the old identifiers only as read-fallback tiers (lines 133, 134, 607, 609, 1049) and as retired entry-point or server handling (lines 294, 296, 543)
- AC10 — met: specs/049-rename-govern-to-ductus/spec.md §What the name touches holds the maintainer checklist table (local checkout directory, `git remote`, per-project agent memory path slug, aliases/editors/worktrees); framework/constitution.md §drift-prevention bullet 'Renaming a repository orphans contributor-local state' and AGENTS.md §Workflow point at it
- AC14 — met: framework/bootstrap/govern.md is 450 B and scripts/audit/transitional-bootstrap-parity.sh exits 0; the committed scripts/tests/test-transitional-bootstrap-parity.sh (framework-checks step (af)) passes all 12 cases at 28450b80: a 1,023-byte stub passes, a 1,024-byte stub fails, a renamed heading fails, and a missing, altered or embedded installer line fails, so the three failure properties are held by a committed test; each check removed in a copy fails its cases

## Observations

- convention — Pre-run Migrations steps 2 and 7.3 said govern-dir-consolidate makes .ductus/config.toml the active config file, though it moves the config to .govern/config.toml, so a host following them would write the marker into a partial .ductus/config.toml — `framework/bootstrap/ductus-procedure.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention — Pre-run Migrations step 2 said each directory migration's procedure states its own config move; ductus-rename's does not — `framework/bootstrap/ductus-procedure.md` — **fixed** (decided by the rule)
- convention — criterion-label-backfill step 4 read pins from .ductus/config.toml, though it runs before ductus-rename for an adopter on 0.22 to 0.27 whose pins sit in .govern/config.toml — `framework/migrations/criterion-label-backfill.md` — **fixed**
- convention — ductus-rename step 8 moved .githooks/govern-pre-commit without re-pointing a pin on it, so the update pass would overwrite a pinned copy — `framework/migrations/ductus-rename.md` — **fixed** (decided by the rule)
- convention — the audit reference said Family 34 reads the two bootstrap procedures; it reads ductus.md alone since 95f3c58f — `framework/reference/audit.md` — **fixed** (decided by the rule)
- convention — the audit README said Family 34 reads the two bootstrap procedures; it reads ductus.md alone since 95f3c58f — `scripts/audit/README.md` — **fixed** (decided by the rule)
- convention — step-reference-integrity.sh's header named the two bootstrap procedures as its subject — `scripts/audit/step-reference-integrity.sh` — **fixed** (decided by the rule)
- convention — CheckStepReferencesArgs' doc comment named the two bootstrap procedures as the subject — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — .gitattributes said Family 21 keeps govern.md identical to ductus.md — `.gitattributes` — **fixed** (decided by the rule)
- other — promotion-coverage.sh kept its own copy of lib.sh's ductus_bin tiers — `scripts/audit/promotion-coverage.sh` — **fixed** (decided by the rule)
- other — no committed test held Family 21's failure cases — `scripts/audit/transitional-bootstrap-parity.sh` — **fixed** (decided by the rule)
- other — the Family 21 test did not pin the installer line as a whole line — `scripts/tests/test-transitional-bootstrap-parity.sh` — **fixed** (decided by the rule)
- convention — a host.rs test was named for a legacy ductus.toml no layout ever had — `runtime/src/host.rs` — **fixed** (decided by the rule)
- other — Host::load probes each config tier twice, once to read the file and once to name it in an error — `runtime/src/host.rs` — **waived**: the second probe only names the file in an error and never decides which file is read; the window between the two probes is sub-millisecond, and a wrong name there misleads an error message, never a read (decided by the rule)
- convention — the spec's shipping section said every criterion is met and that 0.28.1's entry sits under Unreleased — `specs/049-rename-govern-to-ductus/spec.md` — **fixed** (decided by the rule)
- convention — the spec quoted an AGENTS.md sentence AGENTS.md no longer holds — `specs/049-rename-govern-to-ductus/spec.md` — **fixed** (decided by the rule)
- convention — the spec linked 022's task 86, which pruning removed — `specs/049-rename-govern-to-ductus/spec.md` — **fixed** (decided by the rule)
- convention — the spec records rename-time counts with no method (934 gvrn references, 210 and 69 in spec bodies) — `specs/049-rename-govern-to-ductus/spec.md` — **waived**: the counts motivated a decision already shipped and were taken by a method the spec never recorded; this run's git grep -o at the sweep's parent 9da4a7ae^ gives other figures (1,074 gvrn in 148 files, 736 .govern/, 1,375 /gov:), so they can be restated but not re-derived, and no gate or later reader acts on them (decided by the rule)
- convention — the plan cited LEGACY_SESSION_FILE by line number — `specs/049-rename-govern-to-ductus/plan.md` — **fixed** (decided by the rule)
- convention — the plan narrated the pre-rename chain code and its own pre-implementation positions as current (path resolution, the two migration entries, the Overview, the host default) — `specs/049-rename-govern-to-ductus/plan.md` — **fixed** (decided by the rule)
- convention — the plan pointed at three AGENTS.md entries AGENTS.md no longer has — `specs/049-rename-govern-to-ductus/plan.md` — **fixed** (decided by the rule)
- convention — the plan counted 9 goldens; the directory holds 10 — `specs/049-rename-govern-to-ductus/plan.md` — **fixed** (decided by the rule)
- convention — the plan cited §Sequencing with 048 without naming spec.md, which Family 39 fails — `specs/049-rename-govern-to-ductus/plan.md` — **fixed** (decided by the rule)
- convention — the plan said reads default to the primary tier; they name the oldest when none exists — `specs/049-rename-govern-to-ductus/plan.md` — **fixed** (decided by the rule)
- convention — tasks.md task 14 named archive-contents.sh where 95f3c58f changed transitional-bootstrap-parity.sh — `specs/049-rename-govern-to-ductus/tasks.md` — **fixed** (decided by the rule)
- other — 049's analysis.md records a run against artifacts that have since changed — `specs/049-rename-govern-to-ductus/analysis.md` — **waived**: /ductus:analyze runs next and rewrites the record; until then the completion gate's analyze-stale check holds done (decided by the rule)
- convention — developing-ductus.md's Adding a slash command counted govern.md among the places a new command wires into — `.ductus/docs/agents/developing-ductus.md` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/help.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/log.md`
- `.claude/commands/ductus/plan.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/target.md`
- `.ductus/config.toml`
- `.ductus/reference/analyze.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/plan.md`
- `.ductus/reference/prune.md`
- `.ductus/reference/review.md`
- `.githooks/pre-commit`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-help.md`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-log.md`
- `.pi/prompts/ductus-plan.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-target.md`
- `README.md`
- `docs/analyze.md`
- `docs/cross-service-references.md`
- `docs/runtime.md`
- `docs/slash-commands.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/ductus.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/commands/amend.md`
- `framework/commands/clarify.md`
- `framework/commands/fold.md`
- `framework/commands/help.md`
- `framework/commands/link.md`
- `framework/commands/log.md`
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/target.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/report-project-file-links-into-docs.md`
- `framework/migrations/section-digest-backfill.md`
- `framework/reference/analyze.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/implement.md`
- `framework/reference/plan.md`
- `framework/reference/prune.md`
- `framework/reference/review.md`
- `framework/rules/observability-backend.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `install.sh`
- `runtime/README.md`
- `runtime/rust-toolchain.toml`
- `runtime/src/interpreter/analyze_tally.rs`
- `runtime/src/interpreter/mod.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/analyze_subjects.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/check_artifact_size.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
- `runtime/src/primitives/mod.rs`
- `runtime/src/primitives/pipeline_view.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/process_waivers.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/prune_project.rs`
- `runtime/src/primitives/prune_project/moves.rs`
- `runtime/src/primitives/prune_review.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/relocate_audit_records.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/review_subject.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/descriptions.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/check_audit_records_cli.rs`
- `runtime/tests/check_unreviewed_code_cli.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/cross_service.rs`
- `runtime/tests/derive_references_golden.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fixtures/cross-service-basic/checkouts/api/specs/003-user/scenarios/edge.md`
- `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md`
- `runtime/tests/fixtures/implement-basic/.govern.session.toml`
- `runtime/tests/fixtures/implement-basic/stdin.jsonl`
- `runtime/tests/fixtures/plan-basic/.govern.session.toml`
- `runtime/tests/fixtures/review-basic/specs/007-review/plan.md`
- `runtime/tests/fixtures/review-basic/specs/007-review/spec.md`
- `runtime/tests/fixtures/specify-basic/.govern.session.toml`
- `runtime/tests/golden/cross-service-targets.jsonl`
- `runtime/tests/golden/derive-generators/refs-branch-refs.md`
- `runtime/tests/golden/derive-generators/refs-directory-link.md`
- `runtime/tests/golden/derive-generators/refs-mistyped-file.md`
- `runtime/tests/golden/derive-generators/refs-no-feature-dir.md`
- `runtime/tests/golden/derive-generators/refs-scenario-link.md`
- `runtime/tests/golden/derive-generators/refs-unreachable-anchored-only.md`
- `runtime/tests/golden/derive-generators/refs-wrong-root-harvested.md`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/plan-basic.jsonl`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/mcp.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/size_hook.rs`
- `runtime/tests/walker.rs`
- `scripts/analyze/analyze_lib.py`
- `scripts/analyze/briefs.py`
- `scripts/analyze/check.py`
- `scripts/analyze/combine.py`
- `scripts/analyze/detect.py`
- `scripts/analyze/record.py`
- `scripts/analyze/scenario-brief.md`
- `scripts/analyze/split.py`
- `scripts/analyze/step15-brief.md`
- `scripts/audit/check-zero.sh`
- `scripts/audit/cross-doc-consistency.sh`
- `scripts/audit/run-all.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/lint-tool-coverage.sh`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/compare-and-set-041.py`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departure-waivers.py`
- `scripts/mutation/exec-arguments.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/loop-inputs-screened.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-count-084.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/unreviewed-code-084.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/stale-literals.sh`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-done-spec-owed-work.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-stale-literals.sh`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/a-done-stop-says-the-request-is-not-built.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/implement-stops-below-planned.md`
- `specs/000-slash-commands/scenarios/target-clear-flag.md`
- `specs/000-slash-commands/spec.md`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/003-bootstrap-automation/analysis.md`
- `specs/003-bootstrap-automation/plan.md`
- `specs/003-bootstrap-automation/review.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/spec.md`
- `specs/007-govern-workflow/tasks.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/review.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/spec.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/scenarios/settings-template-bash-allowlist.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/012-multi-agent-govern/tasks.md`
- `specs/013-text-first-artifacts/plan.md`
- `specs/013-text-first-artifacts/scenarios/criterion-identifiers.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/analysis.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/016-cross-cutting-rules/plan.md`
- `specs/016-cross-cutting-rules/review.md`
- `specs/016-cross-cutting-rules/spec.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/data-model.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/review.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/spec.md`
- `specs/020-code-review/analysis.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/plan.md`
- `specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md`
- `specs/020-code-review/scenarios/waiver-expiry.md`
- `specs/020-code-review/spec.md`
- `specs/020-code-review/tasks.md`
- `specs/021-runtime-boundary/plan.md`
- `specs/021-runtime-boundary/review.md`
- `specs/021-runtime-boundary/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md`
- `specs/022-deterministic-runtime/scenarios/append-primitive-marker-normalization.md`
- `specs/022-deterministic-runtime/scenarios/ask-consolidation.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/coverage-expansion-primitives.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
- `specs/022-deterministic-runtime/scenarios/parser-nested-list-continuation.md`
- `specs/022-deterministic-runtime/scenarios/parser-walker-conventions.md`
- `specs/022-deterministic-runtime/scenarios/resolve-references-cli-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/routing-ranks-by-claimed-path.md`
- `specs/022-deterministic-runtime/scenarios/runtime-review-019-hardening.md`
- `specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/scenarios/write-session-primitive.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
- `specs/024-rule-loader/plan.md`
- `specs/024-rule-loader/review.md`
- `specs/024-rule-loader/spec.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/analysis.md`
- `specs/027-bootstrap-migration-registry/plan.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/027-bootstrap-migration-registry/tasks.md`
- `specs/029-bootstrap-runtime-autowire/plan.md`
- `specs/029-bootstrap-runtime-autowire/review.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/archive-fetch-direct-codeload.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/project-inputs-asked-once.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/runtime-probe-parity-audit.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/state-a-deterministic-path-forcing.md`
- `specs/029-bootstrap-runtime-autowire/spec.md`
- `specs/029-bootstrap-runtime-autowire/tasks.md`
- `specs/030-cross-service-references/analysis.md`
- `specs/030-cross-service-references/data-model.md`
- `specs/030-cross-service-references/plan.md`
- `specs/030-cross-service-references/review.md`
- `specs/030-cross-service-references/scenarios/malformed-and-scenario-links-are-reported.md`
- `specs/030-cross-service-references/scenarios/referenced-service-spec-root.md`
- `specs/030-cross-service-references/scenarios/registration-writes-through-a-primitive.md`
- `specs/030-cross-service-references/scenarios/unreachable-services-keep-their-entries.md`
- `specs/030-cross-service-references/spec.md`
- `specs/030-cross-service-references/tasks.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/034-performance-backend-rules/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/035-groom-session-target/review.md`
- `specs/036-quality-cross-rules/analysis.md`
- `specs/036-quality-cross-rules/review.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/038-concurrency-backend-rules/review.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/tasks.md`
- `specs/039-reliability-backend-rules/plan.md`
- `specs/039-reliability-backend-rules/review.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/tasks.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/040-configurable-specs-dir/scenarios/command-prose-resolves-spec-root.md`
- `specs/040-configurable-specs-dir/spec.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/scenarios/prune-walks-the-project-files.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/analysis.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/review.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
- `specs/043-workflows-sunset/review.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/044-relocate-constitution-under-govern-directory/plan.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/plan.md`
- `specs/045-decision-state-drift-detection/review.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/046-scenario-open-question-visibility/tasks.md`
- `specs/047-analyze-findings-durability/plan.md`
- `specs/047-analyze-findings-durability/review.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-record-freshness.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-run-durability.md`
- `specs/047-analyze-findings-durability/spec.md`
- `specs/048-govern-acquired-runtime/analysis.md`
- `specs/048-govern-acquired-runtime/data-model.md`
- `specs/048-govern-acquired-runtime/plan.md`
- `specs/048-govern-acquired-runtime/review.md`
- `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
- `specs/048-govern-acquired-runtime/scenarios/pin-is-readable-when-acquisition-needs-it.md`
- `specs/048-govern-acquired-runtime/scenarios/pointer-follows-the-store.md`
- `specs/048-govern-acquired-runtime/scenarios/release-halves-publish-together.md`
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-canonical-source-is-pointed-at-not-copied.md`
- `specs/050-constitution/scenarios/a-decision-is-attributed-to-whoever-made-it.md`
- `specs/050-constitution/scenarios/a-declared-cross-spec-impact-gates-done.md`
- `specs/050-constitution/scenarios/a-primitive-is-probed-in-a-local-clone.md`
- `specs/050-constitution/scenarios/a-retired-filename-leaves-a-decision-record.md`
- `specs/050-constitution/scenarios/adopter-practices-classified-for-promotion.md`
- `specs/050-constitution/scenarios/findings-route-by-scope.md`
- `specs/050-constitution/scenarios/knowledge-routes-by-population-not-by-kind.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/052-spec-supersession-and-consolidation/analysis.md`
- `specs/052-spec-supersession-and-consolidation/review.md`
- `specs/052-spec-supersession-and-consolidation/scenarios/stranded-session-after-removal.md`
- `specs/052-spec-supersession-and-consolidation/tasks.md`
- `specs/054-remove-supersession/plan.md`
- `specs/054-remove-supersession/review.md`
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/data-model.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/review.md`
- `specs/055-shared-constitution/spec.md`
- `specs/055-shared-constitution/tasks.md`
- `specs/056-bootstrap-archive-boundary-split/analysis.md`
- `specs/056-bootstrap-archive-boundary-split/plan.md`
- `specs/056-bootstrap-archive-boundary-split/review.md`
- `specs/056-bootstrap-archive-boundary-split/scenarios/the-walker-places-every-archive-half-section.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/056-bootstrap-archive-boundary-split/tasks.md`
- `specs/057-analyze-artifact-and-record-relocation/data-model.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/review.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/analysis.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/scenarios/rule-judging-runs-from-repo-scripts.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/review.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/analysis.md`
- `specs/064-pi-host-support/plan.md`
- `specs/064-pi-host-support/scenarios/the-bridge-closes-its-server-at-shutdown.md`
- `specs/064-pi-host-support/spec.md`
- `specs/064-pi-host-support/tasks.md`
- `specs/065-configurable-source-repository/plan.md`
- `specs/065-configurable-source-repository/spec.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-commit-after-the-scope-was-resolved-refuses-the-write.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-multi-number-renumber-is-one-rewrite.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-renamed-file-contributes-its-rewrites.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-review-states-what-it-read.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-supplied-summary-carries-the-loops-account.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-base-includes-the-transition-commit.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-staleness-on-done-specs.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/scope-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-cross-spec-impact-gate.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/review.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/review.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/068-api-backend-rules/tasks.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/tasks.md`
- `specs/070-performance-frontend-rules/review.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/review.md`
- `specs/071-command-reference-split/spec.md`
- `specs/071-command-reference-split/tasks.md`
- `specs/072-governing-documents-stay-within-one-read/plan.md`
- `specs/072-governing-documents-stay-within-one-read/spec.md`
- `specs/073-decided-rule-departures-are-recorded/plan.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/073-decided-rule-departures-are-recorded/spec.md`
- `specs/073-decided-rule-departures-are-recorded/tasks.md`
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/tasks.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/077-security-cross-rules/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/research.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/082-rule-assessments-converge-across-runs/data-model.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/082-rule-assessments-converge-across-runs/tasks.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/review.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/review-owed-on-a-done-spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/uncommitted-paths-in-another-specs-directory.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/tasks.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/analysis.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/data-model.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/plan.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/review.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/spec.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/review.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/tasks.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/analysis.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/review.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/088-rule-judgments-cost-only-what-changed/tasks.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/analysis.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/README.md`
- `specs/inbox.md`
- `specs/review.md`
- `specs/056-bootstrap-archive-boundary-split/scenarios/the-walker-places-every-archive-half-section.md` — left out of fix round 1

## Unexamined governance

*None.*

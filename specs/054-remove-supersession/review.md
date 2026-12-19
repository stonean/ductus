---
spec: 054-remove-supersession
last-run: 2026-11-11T16:23:01Z
reviewed-against: 642e18672aaaebc033c891f16c3f040dcd82e1a7
diff-base: 27ad0c88b857523340b8d70cb7a2377073c8e3b6
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 3
scope: 5
excluded: 126
contract-breaks: 0
skipped-passes: []
fix-rounds: 0
re-reads: 0
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest: {}
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 8
  undispositioned: 0
decisions:
  - key: "other: docs/slash-commands.md says /consolidate re-points only the spec corpus's share of pointers, though it also re-points the root files check-orphaned-references reads — `docs/slash-commands.md`"
    outcome: waived
    reason: It understates rather than overstates what /consolidate re-points (README.md, AGENTS.md, CLAUDE.md and the pre-commit hook too), so no reader leaves a pointer dangling by trusting it, and its rewording is not mechanical.
    decided-at: 2026-11-09T23:27:44Z
    decided-by: rule
  - key: "convention: no numbered step of the bootstrap names the two managed-block merges — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: Instructions step 4 lists what apply-manifest replaces, not every Shared Files step, and two real adopter bootstraps on this text wrote both blocks from Shared Files
    decided-at: 2026-11-11T16:23:01Z
    decided-by: andy@stone.dev
  - key: "convention: a language with no github/gitignore template, such as markdown, prints a fetch failure on every run — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the run names the failed URL and writes nothing for it, which is the procedure's stated outcome; the subject's markdown language is an input no project has a template for
    decided-at: 2026-11-11T16:23:01Z
    decided-by: andy@stone.dev
  - key: "convention: the Pi Bridge step says verbatim while the per-agent apply-manifest call carries a substitutions map — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the Bridge step's verbatim copy is its own call, and the subject's bridge matched the framework source byte for byte
    decided-at: 2026-11-11T16:23:01Z
    decided-by: andy@stone.dev
  - key: "convention: the detection step counts deferred mcp__ductus__ tool names as State A — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: an artifact of the test harness, whose tool list belonged to another project's session; a real adopter session lists only its own
    decided-at: 2026-11-11T16:23:01Z
    decided-by: andy@stone.dev
  - key: "other: an adopter with an installed .augment, .agents or .opencode tree gets no notice from /ductus, nothing removes it, and the managed .gitignore block no longer ignores it — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the owner dropped the three hosts as a breaking change; the CHANGELOG's Removed entry tells such an adopter to remove the tree by hand, the runtime refuses writes there by the owner's exception, and detecting a dropped host's tree would be new bootstrap behavior rather than a fix to this change
    decided-at: 2026-11-11T16:23:01Z
    decided-by: rule
  - key: "other: with surface-instruction gone, the MCP registration table's mechanism column holds one value — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the column is the extension point the Adding a new agent steps cite; dropping it is a design change, not removal residue
    decided-at: 2026-11-11T16:23:01Z
    decided-by: rule
  - key: "stale: the Derived values row label Command/skill path still names the skill layout — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: "a label, not a claim: it still names the command-file path both layouts use, no parser keys on it, and renaming it is a seven-spec sweep, two of them scenarios, for no behavior change"
    decided-at: 2026-11-11T16:23:01Z
    decided-by: rule
  - key: "stale: task 13's handoff prose still describes the 2026-10-29 reopen as open, though its done-when was met when 054 closed at 0ab463a4 — `specs/054-remove-supersession/tasks.md`"
    outcome: waived
    reason: tasks.md is ephemeral work tracking that /prune may drop; task 13 carries no box, so no gate reads it, and rewriting a spent task's prose adds nothing a reader of the spec or its records needs
    decided-at: 2026-11-11T16:23:01Z
    decided-by: rule
---

# Review — 054-remove-supersession

## Summary

054's reopening window, 27ad0c88..642e1867 (base-source reopen), holds 5 scope entries from three commits. f6ed8d12 is its sweep, which dropped Auggie's configure file from the removal surface, AC14 and the plan, and the antigravity and opencode rows from the cleanup table, AC16 and two tasks. 0afc0c00 is the two-line edit to the bootstrap's Pi prompt-template paragraph that b1d319f1's agent-host removal owed, with govern.md mirroring it. 8c7c0ad6 is this spec's, made after the criteria verification and before this review: it annotates AC3 as never true as written, and adds 067's anchor-reference-kinds scenario (46793ce2) to AC19's Superseded in part note. Per AGENTS.md's shared-window rule, b1d319f1 and 0afc0c00 were read in depth once, by 064's review 2411dca9, whose window holds 0afc0c00. Since 064's close ductus.md has changed only in 015's abort-message line (4b6f0411, 015's), which none of the carried decisions concerns. This review re-read 0afc0c00's hunk and leans on 064's read for the rest of ductus.md. The seven decisions on ductus.md that 064's record stores are carried with byte-identical text and disposition. One of them waives the missing notice for a dropped host's leftover tree, which the owner has since scheduled as 012's task 13 (2026-11-11); each clause of its reason still holds. 054's own stored decision, on docs/slash-commands.md, is retained, as this window did not read that file. Examined counts the 3 in-scope files the passes read in full, of 5: 054's spec.md, plan.md and tasks.md. Not opened: ductus.md beyond 0afc0c00's paragraph, and govern.md, byte-identical to ductus.md by cmp. The removal's deliverables are unchanged in the window. All 12 rule files were selected. The 3 frontend files have no subject in this scope, and no rule of the 9 backend and cross files bears on the window's change, which narrowed mentions and annotated two criteria. 0 MUST, 0 SHOULD, 0 low-confidence. One new observation, task 13's spent handoff prose, is waived by the rule. This run made no fix.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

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

## Observations

- convention: no numbered step of the bootstrap names the two managed-block merges — `framework/bootstrap/ductus.md` — **waived**: Instructions step 4 lists what apply-manifest replaces, not every Shared Files step, and two real adopter bootstraps on this text wrote both blocks from Shared Files
- convention: a language with no github/gitignore template, such as markdown, prints a fetch failure on every run — `framework/bootstrap/ductus.md` — **waived**: the run names the failed URL and writes nothing for it, which is the procedure's stated outcome; the subject's markdown language is an input no project has a template for
- convention: the Pi Bridge step says verbatim while the per-agent apply-manifest call carries a substitutions map — `framework/bootstrap/ductus.md` — **waived**: the Bridge step's verbatim copy is its own call, and the subject's bridge matched the framework source byte for byte
- convention: the detection step counts deferred mcp__ductus__ tool names as State A — `framework/bootstrap/ductus.md` — **waived**: an artifact of the test harness, whose tool list belonged to another project's session; a real adopter session lists only its own
- other: an adopter with an installed .augment, .agents or .opencode tree gets no notice from /ductus, nothing removes it, and the managed .gitignore block no longer ignores it — `framework/bootstrap/ductus.md` — **waived**: the owner dropped the three hosts as a breaking change; the CHANGELOG's Removed entry tells such an adopter to remove the tree by hand, the runtime refuses writes there by the owner's exception, and detecting a dropped host's tree would be new bootstrap behavior rather than a fix to this change (decided by the rule)
- other: with surface-instruction gone, the MCP registration table's mechanism column holds one value — `framework/bootstrap/ductus.md` — **waived**: the column is the extension point the Adding a new agent steps cite; dropping it is a design change, not removal residue (decided by the rule)
- stale: the Derived values row label Command/skill path still names the skill layout — `framework/bootstrap/ductus.md` — **waived**: a label, not a claim: it still names the command-file path both layouts use, no parser keys on it, and renaming it is a seven-spec sweep, two of them scenarios, for no behavior change (decided by the rule)
- stale: task 13's handoff prose still describes the 2026-10-29 reopen as open, though its done-when was met when 054 closed at 0ab463a4 — `specs/054-remove-supersession/tasks.md` — **waived**: tasks.md is ephemeral work tracking that /prune may drop; task 13 carries no box, so no gate reads it, and rewriting a spent task's prose adds nothing a reader of the spec or its records needs (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/target.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.githooks/pre-commit`
- `.github/workflows/framework-checks.yml`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-configure.md`
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `README.md`
- `.ductus/docs/agents/developing-ductus.md`
- `framework/bootstrap/configure/pi.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/commands/analyze.md`
- `framework/commands/target.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `runtime/CHANGELOG.md`
- `runtime/src/host.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/enforce_manifest.rs`
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/merge_managed_block.rs`
- `runtime/src/primitives/merge_permissions.rs`
- `runtime/src/schema/descriptions.rs`
- `runtime/src/schema/primitives.rs`
- `scripts/audit/README.md`
- `scripts/audit/done-spec-criteria.sh`
- `scripts/audit/host-namespace-parity.sh`
- `scripts/audit/installer-registry-parity.sh`
- `scripts/audit/manifest-parity.sh`
- `scripts/audit/permission-entry-shape.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/runtime-probe-parity.sh`
- `scripts/gen-configure-mcp.sh`
- `scripts/tests/test-host-namespace-parity.sh`
- `scripts/tests/test-install.sh`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/review.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/review.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/009-scenario-targeting/tasks.md`
- `specs/012-multi-agent-govern/tasks.md`
- `specs/015-tarball-fetch/analysis.md`
- `specs/015-tarball-fetch/plan.md`
- `specs/015-tarball-fetch/review.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/the-constitutions-registry-validates-its-values.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/029-bootstrap-runtime-autowire/tasks.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/analysis.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/review.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
- `specs/043-workflows-sunset/analysis.md`
- `specs/043-workflows-sunset/plan.md`
- `specs/043-workflows-sunset/review.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/tasks.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/058-findings-route-at-discovery/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/061-updates-track-the-latest-release-tag/tasks.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/tasks.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/analysis.md`
- `specs/064-pi-host-support/plan.md`
- `specs/064-pi-host-support/review.md`
- `specs/064-pi-host-support/spec.md`
- `specs/064-pi-host-support/tasks.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/scenarios/a-scenario-file-is-checked-against-the-scenario-schema.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/body-path-existence-family.md`
- `specs/067-analyze-and-audit-checks/scenarios/criterion-adopter-scope-destinations.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/every-agents-generated-copies-are-excluded.md`
- `specs/067-analyze-and-audit-checks/scenarios/frontmatter-severity-tiers-on-both-sides.md`
- `specs/067-analyze-and-audit-checks/scenarios/per-agent-scaffold-paths-ship-to-adopter.md`
- `specs/067-analyze-and-audit-checks/scenarios/status-gated-families-are-not-silent.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/069-accessibility-frontend-rules/plan.md`
- `specs/071-command-reference-split/analysis.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/review.md`
- `specs/071-command-reference-split/spec.md`
- `specs/071-command-reference-split/tasks.md`
- `specs/072-governing-documents-stay-within-one-read/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/research.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/scenarios/configure-types-no-permission-entries.md`
- `specs/080-deterministic-runtime-efficiency/scenarios/help-answers-with-no-model-turn.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`

## Unexamined governance

*None.*

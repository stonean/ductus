---
spec: 042-consolidate-govern-per-project-files-under-govern-directory
last-run: 2026-11-11T16:08:29Z
reviewed-against: 406f7f7c2d9556f538bb5181a5629c8f5aafc2f7
diff-base: aaffd685677a704ddcdcfe7a737f762515a318c7
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 3
scope: 5
excluded: 140
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 0
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  scenarios/provenance-tags-name-resolved-config-path.md: aef26b78a9e3eab0f62f3947d24b08214c94809f3f77c480c9fb5049fba22296
  scenarios/runtime-doc-strings-name-active-paths.md: 5799c0f7c23e431c48a83c8d2a4696beded3861629e767b5fc1fa8e67e06c527
blocking: false
dispositions:
  fixed: 1
  deferred: 0
  waived: 7
  undispositioned: 0
decisions:
  - key: "convention: no numbered step of the bootstrap names the two managed-block merges — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: Instructions step 4 lists what apply-manifest replaces, not every Shared Files step, and two real adopter bootstraps on this text wrote both blocks from Shared Files
    decided-at: 2026-11-11T16:08:29Z
    decided-by: andy@stone.dev
  - key: "convention: a language with no github/gitignore template, such as markdown, prints a fetch failure on every run — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the run names the failed URL and writes nothing for it, which is the procedure's stated outcome; the subject's markdown language is an input no project has a template for
    decided-at: 2026-11-11T16:08:29Z
    decided-by: andy@stone.dev
  - key: "convention: the Pi Bridge step says verbatim while the per-agent apply-manifest call carries a substitutions map — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the Bridge step's verbatim copy is its own call, and the subject's bridge matched the framework source byte for byte
    decided-at: 2026-11-11T16:08:29Z
    decided-by: andy@stone.dev
  - key: "convention: the detection step counts deferred mcp__ductus__ tool names as State A — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: an artifact of the test harness, whose tool list belonged to another project's session; a real adopter session lists only its own
    decided-at: 2026-11-11T16:08:29Z
    decided-by: andy@stone.dev
  - key: "other: an adopter with an installed .augment, .agents or .opencode tree gets no notice from /ductus, nothing removes it, and the managed .gitignore block no longer ignores it — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the owner dropped the three hosts as a breaking change; the CHANGELOG's Removed entry tells such an adopter to remove the tree by hand, the runtime refuses writes there by the owner's exception, and detecting a dropped host's tree would be new bootstrap behavior rather than a fix to this change
    decided-at: 2026-11-11T16:08:29Z
    decided-by: rule
  - key: "other: with surface-instruction gone, the MCP registration table's mechanism column holds one value — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the column is the extension point the Adding a new agent steps cite; dropping it is a design change, not removal residue
    decided-at: 2026-11-11T16:08:29Z
    decided-by: rule
  - key: "stale: the Derived values row label Command/skill path still names the skill layout — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: "a label, not a claim: it still names the command-file path both layouts use, no parser keys on it, and renaming it is a seven-spec sweep, two of them scenarios, for no behavior change"
    decided-at: 2026-11-11T16:08:29Z
    decided-by: rule
---

# Review — 042-consolidate-govern-per-project-files-under-govern-directory

## Summary

042's reopening window, aaffd685..406f7f7c (base-source reopen), holds 5 scope entries from three commits. e6a91435 is its sweep, which narrowed the plan's configure row, AC12 and a ticked task to Claude's allowlist alone. 0afc0c00 is the two-line edit to the bootstrap's Pi prompt-template paragraph that b1d319f1's agent-host removal owed, with govern.md mirroring it. 406f7f7c is this spec's, made after the criteria verification and before this review: it annotates AC4 as superseded in part by 049. 049's sweep (9da4a7ae) renamed AC4's targets to .ductus/, while govern-dir-consolidate still lands the files under .govern/ and ductus-rename moves .govern/ to .ductus/. Per AGENTS.md's shared-window rule, b1d319f1 and 0afc0c00 were read in depth once, by 064's review 2411dca9, whose window holds 0afc0c00. Since 064's close ductus.md has changed only in 015's abort-message line (4b6f0411, 015's), which none of the carried decisions concerns. This review re-read 0afc0c00's hunk and leans on 064's read for the rest of ductus.md. The seven decisions on ductus.md that 064's record stores are carried with byte-identical text and disposition. One of them waives the missing notice for a dropped host's leftover tree, which the owner has since scheduled as 012's task 13 (2026-11-11); each clause of its reason still holds. Examined counts the 3 in-scope files the passes read in full, of 5: 042's spec.md, plan.md and tasks.md. Not opened: ductus.md beyond 0afc0c00's paragraph, and govern.md, byte-identical to ductus.md by cmp. 042's two scenarios and its deliverables (the path resolvers, the migration, the gitignore template) are unchanged in the window. All 12 rule files were selected. The 3 frontend files have no subject in this scope, and no rule of the 9 backend and cross files bears on the window's change, which narrowed mentions and annotated a criterion. 0 MUST, 0 SHOULD, 0 low-confidence. One new observation is fixed by the rule in this run: the spec's migration section and the plan's migration decision named .ductus/ as the migration's destination. The fix's one round holds only spec.md and plan.md, which the analysis reads again before done, so it is exempt from a re-read.

1 fix round(s): 0 re-read, 0 diff-checked, 1 exempt, 0 not re-read. Exempt: round 1.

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
- stale: the spec's migration section and the plan's migration decision say govern-dir-consolidate moves the files to .ductus/, where it lands them under .govern/ and ductus-rename moves .govern/ to .ductus/ — `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md` — **fixed** (decided by the rule)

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
- `specs/043-workflows-sunset/analysis.md`
- `specs/043-workflows-sunset/plan.md`
- `specs/043-workflows-sunset/review.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/043-workflows-sunset/tasks.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/048-govern-acquired-runtime/data-model.md`
- `specs/048-govern-acquired-runtime/plan.md`
- `specs/048-govern-acquired-runtime/scenarios/retired-namespace-tools-are-off-limits.md`
- `specs/048-govern-acquired-runtime/scenarios/state-b-continues-in-session.md`
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/049-rename-govern-to-ductus/plan.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/049-rename-govern-to-ductus/tasks.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/scenarios/memory-routing-lives-in-agents-md.md`
- `specs/050-constitution/scenarios/the-constitution-fits-one-read.md`
- `specs/054-remove-supersession/plan.md`
- `specs/054-remove-supersession/spec.md`
- `specs/054-remove-supersession/tasks.md`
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

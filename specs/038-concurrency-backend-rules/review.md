---
spec: 038-concurrency-backend-rules
last-run: 2026-11-22T00:14:24Z
reviewed-against: 8483159d634982cc960bd95c28d9303bd5fbb5cf
diff-base: 2983d2a34c07c501545bb76512b6c7c9555f11a5
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 2
scope: 2
unread: []
excluded: 65
contract-breaks: 0
skipped-passes: []
reviewed-digest:
  scenarios/a-declared-loss-tolerant-message-owes-no-outbox.md: 1d82638ef829a2b345d14a253f1bea673ce1aa730d0b44110fd17799ed1c929d
  scenarios/lock-the-parent-before-rewriting-its-children.md: 81701adaf3813bbd84be93d692c6f65e309c58822c3229991be923461aef601b
criteria-judged: 8
criteria-met: 8
criteria-verdicts:
  - label: AC1
    digest: 0b7a9077b1696aa02aedcc97b4f2ad1dcd691638165b9de7b67d2a47fe5f1b1d
  - label: AC2
    digest: a8a8cc603665eee387c32154dc458143928a8b8aae0bb4a1f418d70996eb8e48
  - label: AC3
    digest: 2bae2ae73f8f3aa65b9bc21a43ff00d34f96859a1a5bd7b8cf2429abd1b118eb
  - label: AC4
    digest: 7f8079d3edebc306f20a5903b6319b5ed3990e291ab1eb2e74a59c049f961872
  - label: AC5
    digest: 1fb0425ab1e428305107c43c8e68ac6d99f65b1caed0084849b433a706e950b9
  - label: AC6
    digest: baed24384dfb610c59b7610b74e3ea55d914bb9343e8a032fc0188003a34047b
  - label: AC7
    digest: 95424e2bfc8e2ea79d78345b7d26703a0e3659e41e567d68c9f301e059c4b237
  - label: AC8
    digest: 381356efb8942defe8343e1d973398f04b11534f1ad8e0670fef733da80af850
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 1
  undispositioned: 0
decisions:
  - key: "other: FE-SEMHTML-001 and FE-ARIA-001 both forbid a div with role=button — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: consistent overlap of two MUSTs with no contradiction; consolidating them changes rule ownership, which 069's clarify owns
    decided-at: 2026-10-20T00:49:42Z
    decided-by: andy@stone.dev
  - key: "other: FE-KBD-002 and FE-CONTRAST-001 both require 3:1 for focus indicators — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: the owner decided FE-KBD-002's MUST carries the 3:1 ratio (069 Resolved Questions, 2026-10-19); the overlap is consistent
    decided-at: 2026-10-20T00:49:42Z
    decided-by: andy@stone.dev
  - key: "other: accessibility-frontend.md's first header paragraph is long — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: style only; the content is accurate, and 069's first open question owns what the header claims about conformance
    decided-at: 2026-10-20T00:49:42Z
    decided-by: andy@stone.dev
  - key: "other: BE-REPR-001's Verification names specs/system.md for the API-wide representation — `framework/rules/api-backend.md`"
    outcome: waived
    reason: the Statement's one representation across the API needs a declared one to be checkable; the Verification names where it is declared
    decided-at: 2026-10-20T00:49:42Z
    decided-by: andy@stone.dev
  - key: "other: BE-SCHEMA-001's SDL-versus-introspection split and BE-ERRENV-001's overlap with BE-ERR-002 — `framework/rules/api-backend.md`"
    outcome: waived
    reason: both splits are recorded as intended in 068; low
    decided-at: 2026-10-20T00:49:42Z
    decided-by: andy@stone.dev
  - key: "other: BE-COORD-001's Verification asks a plan to say whether a lock guards correctness or efficiency — `framework/rules/concurrency-backend.md`"
    outcome: waived
    reason: the Statement's MAY turns on that classification; the Verification asks for exactly the fact it needs
    decided-at: 2026-10-20T00:49:42Z
    decided-by: andy@stone.dev
  - key: "other: concurrency, observability, reliability, quality and configuration section titles are sentence case — `framework/rules/concurrency-backend.md`"
    outcome: waived
    reason: 017's and 036's data models record their files' category names in sentence case (017 task 38, an owner decision); 008's title-case bullet describes the security files
    decided-at: 2026-10-20T00:49:42Z
    decided-by: andy@stone.dev
  - key: "other: `BE-COORD-003`'s Verification exempts a declared loss-tolerant message from both orderings, commit-then-publish and publish-then-commit, and nothing says whether a spurious publish before a rolled-back commit was meant to be covered — `framework/rules/concurrency-backend.md` — `framework/rules/concurrency-backend.md`"
    outcome: waived
    reason: the owner's decision of 2026-11-19 names loss-tolerant and the Statement is unchanged; a narrower or wider scope is the owner's, not an accuracy defect (low confidence)
    decided-at: 2026-11-20T04:14:30Z
    decided-by: rule
  - key: "other: task 8's done-when item that bytes before and after are measured has no record in the tree — `specs/038-concurrency-backend-rules/tasks.md` — `specs/038-concurrency-backend-rules/tasks.md`"
    outcome: waived
    reason: "spent task history: a ticked task's value is spent, git keeps the diff (19,388 to 19,512 bytes), and no gate reads the figure"
    decided-at: 2026-11-20T04:14:30Z
    decided-by: rule
  - key: "other: the COORD row of `specs/038-concurrency-backend-rules/spec.md`'s category table and the `BE-COORD-003` row of `specs/038-concurrency-backend-rules/plan.md` describe the Statement without the loss-tolerant scoping — `specs/038-concurrency-backend-rules/plan.md` — `specs/038-concurrency-backend-rules/plan.md`"
    outcome: waived
    reason: the Statement is unchanged and both rows describe it, so neither claim is false; the scoping is in the Verification, the scenario and the Resolved Question
    decided-at: 2026-11-20T04:14:30Z
    decided-by: rule
---

# Review — 038-concurrency-backend-rules

## Summary

Five-pass review of 038's reopening by 925c6905 (020's task 18, AC17), diff-base 2983d2a3, base-source reopen, at HEAD ba69ef5d. The scope is `specs/038-concurrency-backend-rules/spec.md` and `plan.md`, which 925c6905 edited to say a review leaves out a rule file whose header gives it to `/ductus:analyze`. Passes (part P1, one reviewer for 020 and the eight specs 925c6905 reopened) read those hunks and each scope file whole against the five rule files `discover-rule-files` selected (232,805 bytes, each read whole against `wc -c`): no finding and no observation. The seven other rule files are judged by analysis alone (020's AC17), so the efficiency pass ran on its own definition. The criteria step (part C6) judged every criterion individually: 8 of 8 met, with the rule file read whole, `scripts/lint-rule-ids.sh` exiting 0 (308 IDs), every cited ID present, no mention of pools or connections (AC6), and all 13 rules of the category table cited by ID (AC8). The stored waiver of the COORD row still applies. Examined 2 of 2; nothing unread.

8 of 8 acceptance criteria judged met.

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

- AC1 — met: `framework/rules/concurrency-backend.md` exists, `-backend.md` suffix, ### ID headings with `Statement/Verification/Source`, no Rationale (grep count 0)
- AC2 — met: `scripts/lint-rule-ids.sh` run: exit 0, 12 files, 308 IDs; categories BE-RACE, BE-LOCK, BE-TXN, BE-COORD are disjoint from every other `-backend.md` file's (listed from their ### headings)
- AC3 — met: header paragraph lists Categories: RACE, LOCK, TXN, COORD abbreviations
- AC4 — met: races (RACE-001..003), locking (LOCK-001..002), isolation (TXN-001..004) each with a design-time Verification
- AC5 — met: MUSTs: RACE-001, RACE-003, TXN-002, TXN-003, COORD-001..004 (corruption hazards); RACE-002, `LOCK-001/002`, `TXN-001/004` SHOULD
- AC6 — met: BE-IDEMP (`api-backend.md`), BE-COND-001 (TXN-002), `BE-RETRY-001/-005` (TXN-004, `COORD-002/004`), CFG-CONST-003 (LOCK-002), BE-CACHE-003 (RACE-003) all cited and exist; grep for `pool/connection` in the file finds nothing, as the criterion says
- AC7 — met: `framework/bootstrap/ductus.md` Shared Files row lists the file; ductus discover-rule-files (release binary) leaves it out with a 'judged by analysis alone' notice and selects the other five files; its header names analyze, not review
- AC8 — met: every concern in the Rule set scope table (RACE-001..003, LOCK-001..002, TXN-001..004, COORD-001..004) has a rule heading in `concurrency-backend.md`, and the table cites each by ID

## Observations

- other: the COORD row of `specs/038-concurrency-backend-rules/spec.md`'s category table and the `BE-COORD-003` row of `specs/038-concurrency-backend-rules/plan.md` describe the Statement without the loss-tolerant scoping — `specs/038-concurrency-backend-rules/plan.md` — `specs/038-concurrency-backend-rules/plan.md` — **waived**: the Statement is unchanged and both rows describe it, so neither claim is false; the scoping is in the Verification, the scenario and the Resolved Question (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/review.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/review.md`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-review.md`
- `.ductus/docs/agents/developing-ductus.md`
- `docs/rules.md`
- `framework/commands/analyze.md`
- `framework/commands/review.md`
- `framework/reference/analyze.md`
- `framework/reference/review.md`
- `runtime/CHANGELOG.md`
- `runtime/src/interpreter/mod.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/start_fix_rounds.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/schema/descriptions.rs`
- `runtime/src/schema/primitives.rs`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/line_ending_discipline.rs`
- `scripts/analyze/check.py`
- `scripts/analyze/detect.py`
- `scripts/analyze/step15-brief.md`
- `scripts/mutation/analysis-design-fix-067.py`
- `scripts/mutation/command-reference-split.py`
- `scripts/mutation/exec-scenario-anchors-067.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/tests/test-analyze-scripts.py`
- `specs/020-code-review/plan.md`
- `specs/020-code-review/spec.md`
- `specs/020-code-review/tasks.md`
- `specs/022-deterministic-runtime/scenarios/constitution-excerpts-as-skill-resources.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/024-rule-loader/review.md`
- `specs/024-rule-loader/spec.md`
- `specs/034-performance-backend-rules/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/plan.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/scenarios/a-record-cites-a-removed-rule.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
- `specs/079-review-and-analysis-work-converges/analysis.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/inbox.md`

## Unexamined governance

*None.*

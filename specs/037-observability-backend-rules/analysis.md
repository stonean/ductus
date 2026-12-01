---
spec: 037-observability-backend-rules
last-run: 2026-12-01T18:01:03Z
analyzed-against: cf4c3b46820c00ef8d95dad89b0688c26264c4e5
hard-fail: 0
blocking-findings: 0
advisory: 4
unexamined: 4
analyzed-digest:
  plan.md: 5341c5420fced07fe7ce6e7be86946e899c27cafe8cc2ea3c6ada06183a5a816
  review.md: e7aaa43e298b21f75e9a487f0b37bd70ee1413d0675c1286fcfc37da4fbb8efe
  spec.md: dc23b4e6ff4a62ea952d23671493e94f6b1429367baed02eed8685bd770142b7
  tasks.md: fe9e817691dfe026256781adf11f030931479ffc01c689c93cb663dfad39c250
unexamined-by-reason:
  anchor-target-unjudgeable: 4
rule-digest:
  accessibility-frontend.md: 20fb956e35bb749f061090adf631329bafe3e37662a4e47b0076b697784bbf50
  api-backend.md: 8e496f92a50b68b1ae8b1954e30a85dd142dc65d3b3882089f9c48560096d800
  concurrency-backend.md: 2650d82125bd67945fd327f7fb9f76c57ca10d165925733139afa3cd50562dd4
  configuration-cross.md: 050a5b8dd375fe4790f5d92753db27ae53ac730db1557cbee84b923b72499ca9
  observability-backend.md: 5bcb2fd18edbec49ac4d007deff21dbe838f5868039a77f98b3c6f443131ee47
  performance-backend.md: f14131dc59688f068afb1c239aa5a6031b163bfac1ec702f2d28df808e26b814
  performance-frontend.md: 892bcab669f003264587558fe8234c3efcdfd835e93b38c9eeb07060f1e9e037
  quality-cross.md: fe166676f0783399c7c2fba6182c65784cd5c429b02d831911823cad1bf608a6
  reliability-backend.md: 26c045df79b6a99319bd7dfa09490b4a2d5ac742eee70a6b3ad0235d49093d2a
  security-backend.md: c9d90cf6bfa6e4f5492e6d1a49e073fbee467ba08c7788bf6c7224ae8bd5d411
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "plan.md": e3b0c44298fc1c14
  "plan.md#037 — Backend observability rules Plan": 532944f2a58f3c0b
  "plan.md#Affected Files": 1c8db9ee8e985fa4
  "plan.md#Cross-spec impact": b2075bb28c15eb54
  "plan.md#Manifest wiring — `framework/bootstrap/ductus.md`": 70d130dc89cdac52
  "plan.md#Overview": 8e4448bd9f1fa899
  "plan.md#Rule set": 28edf744f1500b20
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The rule file — `framework/rules/observability-backend.md`": e67450d4d56144dc
  "plan.md#Trade-offs": f7cf76fc3f6e4561
  "plan.md#What this feature does NOT touch": 9b08790aacc14fd5
  "spec.md": 8d5c1fc524368007
  "spec.md#037 — Backend observability rules": 965bd400694f35b7
  "spec.md#Acceptance Criteria": 38adc9c5c54817ee
  "spec.md#Boundaries (cross-reference, do not duplicate)": 0518ecf88471d368
  "spec.md#Motivation": dbb6fdb804b03a73
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": ebda80b3a0c74818
  "spec.md#Rule set scope": eca11d8dbe3f8cbb
  "spec.md#Severity posture": 0fe6b78673bf71c6
rule-verdicts:
  BE-LOG-008: {verdict: addressed, cite: "spec.md#Rule set scope"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 2
  deferred: 0
  waived: 4
  undispositioned: 0
decisions:
  - key: grounding — Resolved Questions (readiness MUST for platforms without a hook) states as fact that AWS Lambda invokes an execution environment only after its Init phase ends and that the CreateFunction configuration has no readiness probe setting; it says 'from fetched primary documentation' but cites no URL, document name or artifact.
    outcome: waived
    reason: "advisory and no chore: the text summarizes BE-HEALTH-001, whose **Source:** line in `framework/rules/observability-backend.md` cites the AWS Lambda Developer Guide's execution environment lifecycle page and the `CreateFunction` API reference; the spec's Resolved Question points at the rule, and a second citation would copy it (§drift-prevention)"
    decided-at: 2026-11-22T02:11:36Z
    decided-by: rule
  - key: grounding — Resolved Questions (readiness MUST for platforms without a hook) and Boundaries state as fact that Cloud Run services accept readiness probes, with no citation to a primary source.
    outcome: waived
    reason: "advisory and no chore: the text summarizes BE-HEALTH-001, whose **Source:** line in `framework/rules/observability-backend.md` cites Cloud Run's Configure container health checks for services page; the spec points at the rule, and a second citation would copy it (§drift-prevention)"
    decided-at: 2026-11-22T02:11:36Z
    decided-by: rule
  - key: grounding — Rule set table, BE-HEALTH-001 row, restates the AWS Lambda Init-phase and no-readiness-probe claim as fact with no citation to the fetched documentation.
    outcome: waived
    reason: "advisory and no chore: the text summarizes BE-HEALTH-001, whose **Source:** line in `framework/rules/observability-backend.md` cites the AWS Lambda Developer Guide and `CreateFunction` API reference; the plan's rule-set row points at the rule, and a second citation would copy it (§drift-prevention)"
    decided-at: 2026-11-22T02:11:36Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'Categories disjoint', says 'verified: METRIC/TRACE/HEALTH appear in none' of the sibling rule files without naming the command or search that verified it."
    outcome: waived
    reason: "advisory and no chore: an authoring-time check that a grep of `framework/rules/` re-derives: `BE-METRIC`, `BE-TRACE` and `BE-HEALTH` headings occur only in `observability-backend.md` (checked 2026-11-22); it records that the check was made, not current behavior"
    decided-at: 2026-11-22T02:11:36Z
    decided-by: rule
---

# Analysis — 037-observability-backend-rules

## Summary

0 hard-fail, 0 blocking, 4 advisory; not blocking. 4 unexamined target(s). Dispositions: 2 fixed, 0 deferred, 4 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Resolved Questions (readiness on platforms with no hook): the claim that an AWS Lambda execution environment is invoked only after its Init phase and that CreateFunction has no readiness probe setting is an external-system fact sourced only to 'fetched primary documentation', with no link or named page. — `specs/037-observability-backend-rules/spec.md` — **waived**: advisory and no chore: the text summarizes BE-HEALTH-001, whose **Source:** line in `framework/rules/observability-backend.md` cites the AWS Lambda Developer Guide's execution environment lifecycle page and the `CreateFunction` API reference; the spec's Resolved Question points at the rule, and a second citation would copy it (§drift-prevention) (decided by the rule)
- grounding — Resolved Questions (readiness on platforms with no hook) and Boundaries: 'a Cloud Run service accepts a readiness probe' is an external-system fact with no citation or hedge. — `specs/037-observability-backend-rules/spec.md` — **waived**: advisory and no chore: the text summarizes BE-HEALTH-001, whose **Source:** line in `framework/rules/observability-backend.md` cites Cloud Run's Configure container health checks for services page; the spec points at the rule, and a second citation would copy it (§drift-prevention) (decided by the rule)
- grounding — Technical Decisions, rule file: 'Categories disjoint ... (verified: METRIC/TRACE/HEALTH appear in none)' asserts a check result without naming the command or files searched. — `specs/037-observability-backend-rules/plan.md` — **waived**: advisory and no chore: an authoring-time check that a grep of `framework/rules/` re-derives: `BE-METRIC`, `BE-TRACE` and `BE-HEALTH` headings occur only in `observability-backend.md` (checked 2026-11-22); it records that the check was made, not current behavior (decided by the rule)
- grounding — Technical Decisions, rule set (BE-HEALTH-001 row): the AWS Lambda Init-phase and no-readiness-probe claim repeats the external-system fact with no cited source. — `specs/037-observability-backend-rules/plan.md` — **waived**: advisory and no chore: the text summarizes BE-HEALTH-001, whose **Source:** line in `framework/rules/observability-backend.md` cites the AWS Lambda Developer Guide and `CreateFunction` API reference; the plan's rule-set row points at the rule, and a second citation would copy it (§drift-prevention) (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- anchor-target-unjudgeable: 4

## Fixed in this run

- grounding — Resolved Questions (BE-TRACE-002 scope): '/{project}:review already leaves observability-backend.md out, and /{project}:analyze reads no such key' states how current commands behave without a file-and-symbol citation (020's AC17 is cited elsewhere in the spec but not here). — `specs/037-observability-backend-rules/spec.md` — **fixed** (decided by the rule)
- grounding — Motivation: the constitution's principles list 'called the system to be Supportable and Observable until 050-constitution removed it' is a descriptive claim about prior constitution content, with no commit or file citation beyond the spec's name. — `specs/037-observability-backend-rules/spec.md` — **fixed** (decided by the rule)

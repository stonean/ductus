---
spec: 046-scenario-open-question-visibility
last-run: 2026-12-01T13:05:49Z
analyzed-against: 9a405e7ed8335f93c475d67324c6aee6e47b95bc
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 0
analyzed-digest:
  plan.md: 13b0c073aa35b73a0cafba57d4abffb63c8f0207d9eda4e9c698b42f4282aecc
  review.md: 69cc7d1cecbfd95defc43602de5985e9f47c2999a75afe4fcab8c01b99ce2a28
  spec.md: 896c8bf1c16b14707d91e4f275ae28275dc1bbdfa442cbf03f9e4c115a7b6619
  tasks.md: dd4db4f11f4c7d0d416598e0fc010ecabbad3c75c2fcab71f4b0eea7718377e1
rule-digest:
  accessibility-frontend.md: 20fb956e35bb749f061090adf631329bafe3e37662a4e47b0076b697784bbf50
  api-backend.md: 8e496f92a50b68b1ae8b1954e30a85dd142dc65d3b3882089f9c48560096d800
  concurrency-backend.md: 2650d82125bd67945fd327f7fb9f76c57ca10d165925733139afa3cd50562dd4
  configuration-cross.md: 050a5b8dd375fe4790f5d92753db27ae53ac730db1557cbee84b923b72499ca9
  observability-backend.md: c36af8f004e95bafdb260d1a639ece53d64099855dfe6bd2e1754795d83be6b2
  performance-backend.md: f14131dc59688f068afb1c239aa5a6031b163bfac1ec702f2d28df808e26b814
  performance-frontend.md: 892bcab669f003264587558fe8234c3efcdfd835e93b38c9eeb07060f1e9e037
  quality-cross.md: fe166676f0783399c7c2fba6182c65784cd5c429b02d831911823cad1bf608a6
  reliability-backend.md: 26c045df79b6a99319bd7dfa09490b4a2d5ac742eee70a6b3ad0235d49093d2a
  security-backend.md: c9d90cf6bfa6e4f5492e6d1a49e073fbee467ba08c7788bf6c7224ae8bd5d411
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "plan.md": e3b0c44298fc1c14
  "plan.md#046 — Scenario open-question visibility Plan": 2683a59d487a622c
  "plan.md#Affected Files": b2269fbbf37f705d
  "plan.md#Constitution amendments stay with this spec": 8d568b5add9258fb
  "plan.md#Detection mirrors review-state drift exactly": 01d2fe3d74981efc
  "plan.md#Feature-targeted clarify resolves scenario questions": 2678a2ee5472ba06
  "plan.md#No `data-model.md` for this feature": 5b267443c9b509cd
  "plan.md#Overview": d146a890cfd8fd85
  "plan.md#Rendering reuses the recovery-state shapes": 8c8356f39e425271
  "plan.md#Scenario questions are a sibling field, never merged": a346f1f792bb1d0e
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The gate extends `check-review-gate` rather than adding a primitive": 9ec0ced45a0bc25b
  "plan.md#The parser fix is a prerequisite, not a parallel task": 1ad36abd01fa99a0
  "plan.md#Trade-offs": e35a46daf6e04fb3
  "spec.md": 732861232dea255e
  "spec.md#046 — Scenario open-question visibility": 5c64ec3844d6ace7
  "spec.md#A distinct scenario-question signal": 741f8bd2b6ac0160
  "spec.md#Acceptance Criteria": fe72dc6b3db3e5b6
  "spec.md#Analyze coverage": 7430bee802815e73
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Completion gating": 4485be5744352603
  "spec.md#Design decision: separate counts, shared resolution and completion": a0e48102ab6a3937
  "spec.md#Edge Cases": 5516eac8a03da625
  "spec.md#Implementation ownership": 0c5b750209f7d863
  "spec.md#Motivation": e395cfae20d75f49
  "spec.md#Observed case": 28ca3e3729768e70
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Remaining work surfaces": de447a8d06cf9360
  "spec.md#Resolved Questions": 890aa4d3a520c0cb
  "spec.md#What already works": 65a3faceab3ee03b
  "spec.md#What counts as an open question": 1e60347888fc14e5
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#The gate extends `check-review-gate` rather than adding a primitive"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "spec.md#Edge Cases"}
  BE-RACE-003: {verdict: addressed, cite: "spec.md#Edge Cases"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 9
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 046-scenario-open-question-visibility

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 0 unexamined target(s). Dispositions: 9 fixed, 0 deferred, 0 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

*None.*

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

*None — every target was examined.*

## Fixed in this run

- grounding — What already works: the claim that /{project}:clarify has a scenario-targeted branch resolving scenario questions in place cites no file or step (framework/commands/clarify.md is not named). — `specs/046-scenario-open-question-visibility/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, parser question: the claim that create-scenario emits `*None — captured during scenario authoring.*` carries no file-and-symbol citation in the spec (only the plan's create_scenario.rs does). — `specs/046-scenario-open-question-visibility/spec.md` — **fixed** (decided by the rule)
- grounding — Edge Cases: the claim that set-status guards only the `from` status is stated as fact with no citation. — `specs/046-scenario-open-question-visibility/spec.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Rendering reuses the recovery-state shapes: the claim that the dashboard already carries a Next Action override and a callout naming specs cites no file or symbol. — `specs/046-scenario-open-question-visibility/plan.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, 'Where does the done gate live': the quoted §spec-lifecycle sentence ('composes with `/{project}:analyze` (which flags drifted `done` specs) and the shipped CI template … per the Design Principles rule: never depend on human diligence') is not in framework/constitution.md, whose §spec-lifecycle reads 'The gate composes with `/analyze`, which flags drifted `done` specs, and the shipped CI template.' The citation does not say what it is cited for. — `specs/046-scenario-open-question-visibility/spec.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, 'The gate extends check-review-gate': 'The runtime is within major version zero (pre-1.0), so a breaking change ships in a minor bump' is a descriptive claim about the runtime's version cited to no source; runtime/Cargo.toml's version (0.65.1 at HEAD) would ground it. — `specs/046-scenario-open-question-visibility/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, 'Feature-targeted clarify resolves scenario questions', BE-COMPAT-001 paragraph: 'The runtime is pre-1.0, so it ships in the next minor bump' is the same version claim, cited to no source; runtime/Cargo.toml's version would ground it. — `specs/046-scenario-open-question-visibility/plan.md` — **fixed** (decided by the rule)
- rule-assessment — BE-COMPAT-001: the plan classed the new `blocked-by` value scenario-open-questions as a strictly additive change to a closed enum, though the rule lists adding a value to a response enum the schema does not document as open as breaking — `specs/046-scenario-open-question-visibility/plan.md` — **fixed**
- rule-assessment — BE-COMPAT-001: the plan classed the change breaking but named only a minor release, with no major-version commitment — `specs/046-scenario-open-question-visibility/plan.md` — **fixed**

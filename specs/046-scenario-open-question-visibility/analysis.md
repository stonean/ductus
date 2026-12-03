---
spec: 046-scenario-open-question-visibility
last-run: 2026-12-03T22:26:18Z
analyzed-against: 4797e13fae0f2bb305701d4ac8422eef28c77fe1
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 0
analyzed-digest:
  plan.md: 940b984832546a4832e36f4e6b57f4085cdf33c5212b93dd4a239ed13929603d
  review.md: ae51413cfa01fcaf298415f2231953d5264e84371f393dfef029d5ffe71ad9a7
  spec.md: 5e0d9b96c436e2f080be49cedf3645e8c19eaab452f187261be4f6d45e4852fd
  tasks.md: a8baaca974af1be4da0bb0c0c1854fdc205da43e16e88f1ef92155821972f76b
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
  security-backend.md: 5743da5f3f99f549713b6dcc80f5d88ee6bed197536260d991689ca249ea824a
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "plan.md": e3b0c44298fc1c14
  "plan.md#046 — Scenario open-question visibility Plan": 2683a59d487a622c
  "plan.md#Affected Files": ba78e80bf4a322b2
  "plan.md#Constitution amendments stay with this spec": 8d568b5add9258fb
  "plan.md#Detection mirrors review-state drift exactly": 01d2fe3d74981efc
  "plan.md#Feature-targeted clarify resolves scenario questions": 3cd4df0f91164b5f
  "plan.md#No `data-model.md` for this feature": 5b267443c9b509cd
  "plan.md#Overview": d146a890cfd8fd85
  "plan.md#Rendering reuses the recovery-state shapes": 8c8356f39e425271
  "plan.md#Scenario questions are a sibling field, never merged": a346f1f792bb1d0e
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The gate extends `check-review-gate` rather than adding a primitive": 17ada9477cf09c5f
  "plan.md#The parser fix is a prerequisite, not a parallel task": 1ad36abd01fa99a0
  "plan.md#Trade-offs": e35a46daf6e04fb3
  "spec.md": 9ed56c66c7da428c
  "spec.md#046 — Scenario open-question visibility": 5c64ec3844d6ace7
  "spec.md#A distinct scenario-question signal": 741f8bd2b6ac0160
  "spec.md#Acceptance Criteria": fe72dc6b3db3e5b6
  "spec.md#Analyze coverage": 7430bee802815e73
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Completion gating": 4485be5744352603
  "spec.md#Design decision: separate counts, shared resolution and completion": a0e48102ab6a3937
  "spec.md#Edge Cases": cee6cd8ac0ee2fd9
  "spec.md#Implementation ownership": 0c5b750209f7d863
  "spec.md#Motivation": e395cfae20d75f49
  "spec.md#Observed case": 28ca3e3729768e70
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Remaining work surfaces": de447a8d06cf9360
  "spec.md#Resolved Questions": 890aa4d3a520c0cb
  "spec.md#What already works": 65a3faceab3ee03b
  "spec.md#What counts as an open question": 1e60347888fc14e5
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Feature-targeted clarify resolves scenario questions"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "spec.md#Edge Cases"}
  BE-RACE-003: {verdict: addressed, cite: "spec.md#Edge Cases"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Edge Cases"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 1
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 046-scenario-open-question-visibility

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 0 unexamined target(s). Dispositions: 1 fixed, 0 deferred, 0 waived, 0 undispositioned.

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

- grounding — Edge Cases, 'Non-.md files, and case-varying filenames, under scenarios/': asserts the shared scenario-file listing defines the set and is inherited, with no symbol citation in that bullet (list_scenario_files is cited only later, under Resolved Questions). — `specs/046-scenario-open-question-visibility/spec.md` — **fixed** (decided by the rule)

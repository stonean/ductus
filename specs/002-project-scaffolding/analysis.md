---
spec: 002-project-scaffolding
last-run: 2026-12-08T15:11:02Z
analyzed-against: b414b5494f81251efc2c414311051eca9feac36f
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 6
analyzed-digest:
  plan.md: 2a3c00f0f7340fde442c605dc1a3af858d04860c3d09c497c00d07df309789f0
  review.md: daba303b74eaa4e3d220df50b31ef5fafb9f4d5c6dad29ba95d27db653d701f8
  scenarios/claude-md-template-imports-load.md: 829f166c1f68a1b13a22e42139750d319dd4f4bdab91dec878bf28818808941a
  spec.md: 3efe9ce33008ab2c9ba6896f6582dcd722d89f1a528056d489750514813bb230
  tasks.md: abc8fbb69d46c054e4a5ecd9a86f90e17a7a7dde090bbd49803a6309469aea0e
unexamined-by-reason:
  root-absent: 4
  ships-to-adopter: 2
rule-digest:
  accessibility-frontend.md: 20fb956e35bb749f061090adf631329bafe3e37662a4e47b0076b697784bbf50
  api-backend.md: 8e496f92a50b68b1ae8b1954e30a85dd142dc65d3b3882089f9c48560096d800
  concurrency-backend.md: 2650d82125bd67945fd327f7fb9f76c57ca10d165925733139afa3cd50562dd4
  configuration-cross.md: 050a5b8dd375fe4790f5d92753db27ae53ac730db1557cbee84b923b72499ca9
  observability-backend.md: 5bcb2fd18edbec49ac4d007deff21dbe838f5868039a77f98b3c6f443131ee47
  performance-backend.md: c3ef56bf285d3a2c368cf67f855951ab889dc9ee381bc5b9b10556beb55fa585
  performance-frontend.md: 892bcab669f003264587558fe8234c3efcdfd835e93b38c9eeb07060f1e9e037
  quality-cross.md: d43c791c0365f61ced787e152b9e4c68117040db196818846fa74041ecb220e2
  reliability-backend.md: 26c045df79b6a99319bd7dfa09490b4a2d5ac742eee70a6b3ad0235d49093d2a
  security-backend.md: 5743da5f3f99f549713b6dcc80f5d88ee6bed197536260d991689ca249ea824a
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "plan.md": 47014f5083dc3c88
  "plan.md#002 — Project Scaffolding Templates Plan": 4a3ca63f181ba1d6
  "plan.md#Affected Files": e81daa22116385ef
  "plan.md#CLAUDE.md imports the constitution and AGENTS.md in the form Claude Code resolves": 98e30aa440818f49
  "plan.md#Considered: including `{description}` placeholder in templates": 602278f999cae6a9
  "plan.md#Gitignore stays minimal": 62a8d574834fbbfa
  "plan.md#Open Questions Resolved": 06f01e106515972f
  "plan.md#Overview": 5ae350e67563a475
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Trade-offs": 6d48e49804e54ced
  "scenarios/claude-md-template-imports-load.md": bed4644af848762e
  "scenarios/claude-md-template-imports-load.md#Behavior": 11f466421837c47d
  "scenarios/claude-md-template-imports-load.md#Claude-md-template-imports-load": 79711585dc639efc
  "scenarios/claude-md-template-imports-load.md#Context": 554f4f34f195a4bf
  "scenarios/claude-md-template-imports-load.md#Edge Cases": 547495df8754830b
  "scenarios/claude-md-template-imports-load.md#Open Questions": 9fc5979d590cdb97
  "scenarios/claude-md-template-imports-load.md#Resolved Questions": a87ab1db4bced931
  "spec.md": 4e6e98a9551bcbf5
  "spec.md#.gitignore template": 40b3b8223876f5bd
  "spec.md#002 — Project Scaffolding Templates": f15f3b7bad4868ca
  "spec.md#Acceptance Criteria": 80edf434f6a7f38b
  "spec.md#Behavior": 8a24897e3cf86d3e
  "spec.md#CLAUDE.md template": f7178e634e243d89
  "spec.md#Problem": 8b903e2390e26395
  "spec.md#References": 089f5066fb13a9a9
  "spec.md#Resolved Questions": ec891307a9fcb58e
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 1
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 002-project-scaffolding

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 6 unexamined target(s). Dispositions: 1 fixed, 0 deferred, 0 waived, 0 undispositioned.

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

- root-absent: 4
- ships-to-adopter: 2

## Fixed in this run

- grounding — Problem states as fact that adopter projects created the .gitignore and CLAUDE.md independently, with no citation or assumption marker. — `specs/002-project-scaffolding/spec.md` — **fixed** (decided by the rule)

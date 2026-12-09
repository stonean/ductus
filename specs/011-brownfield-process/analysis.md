---
spec: 011-brownfield-process
last-run: 2026-12-09T03:14:47Z
analyzed-against: 54729f3dd7e88f0cb0e2e42723afed5f598b2896
hard-fail: 0
blocking-findings: 0
advisory: 2
unexamined: 3
analyzed-digest:
  plan.md: fabb8dba7426e9c3389122c0ebf79509c92e0b13860463458032a606fef756ed
  review.md: 2b54e084f1bc77f419f814c03a4b4351595631efd08b0fadbb83752b665f5a68
  spec.md: eca03ab183b92affa96b1770042af1cf8344b6e782611de7878e3202519239b3
  tasks.md: 49efaa5c2da9009943e759ebabcfec11513daeb5aedee64baaa456fdd9717f0f
unexamined-by-reason:
  not-a-live-claim: 1
  root-absent: 2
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
  security-backend.md: c5e47af7136d57ef11eb97eae2e0cdb64d1ca30751f542b4d399afb33df730f8
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 688d1d86ece05da4ee067447d00f4f0e595e0111394ac77f9eefde8aa2402e46
section-digest:
  "plan.md": 1d386428c1eb3a3c
  "plan.md#011 — Brownfield Process Plan": 6e2db4ddde0b81be
  "plan.md#A spec edit writes no open question above `draft`": 62b0c1c15b452b1e
  "plan.md#Affected Files": 1fd84d130dad6b7b
  "plan.md#Capture is `/specify` with sparse input": 9d1a195eeca0c544
  "plan.md#Constitution additions": bec328bb730599d5
  "plan.md#Cross-spec signposts": 2c40c252220f48c3
  "plan.md#Ductus file manifest updates": 781fe028adf69f3b
  "plan.md#Inbox rename strategy": c14a330f06f54d89
  "plan.md#Open Questions Resolved": 210aaa5361743146
  "plan.md#Overview": 85cf84be53123ecb
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "spec.md": f634e2fe26e2d6fe
  "spec.md#011 — Brownfield Process": effb51a5e2b53af9
  "spec.md#Acceptance Criteria": f95c493ba3719b4d
  "spec.md#Behavior": ffe5f64193a26307
  "spec.md#Capture Phase via `/specify`": 383ef0bf42ca167c
  "spec.md#Cross-Spec Impact": 2a16581332546f4f
  "spec.md#Edge cases": 9bf1ce2d18cfc5fb
  "spec.md#Inbox": 8d5a537bf743c134
  "spec.md#Incremental Spec Growth": 0b3c2a10a8d0633a
  "spec.md#Open Questions": 2cb709293254af3a
  "spec.md#Post-capture": 7806ab47c841743e
  "spec.md#Problem": 3cc8ff83415add7a
  "spec.md#References": cd842b648699eaf4
  "spec.md#Rename from triage": a87036636180656e
  "spec.md#Resolved Questions": 559b589a7b088ab6
  "spec.md#Scenario Promotion": 8bae21d87577e323
rules-judged: 0
rules-carried: 307
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 2
  undispositioned: 0
decisions:
  - key: grounding — §Problem states as fact that before this spec the framework assumed specs are written before code, with no citation or assumption marker (descriptive claim about the prior system; historical, low confidence).
    outcome: waived
    reason: 011's spec.md is unchanged since its analysis of 2026-12-08 (320f0cc6d), whose step-15 reading raised no grounding finding on it; this run re-analyzes 011 for one checked task's text, which 079's task 54 edited. The claim states the motivation of 011's Problem, how the framework treated brownfield work before this spec, a history git keeps rather than a claim about the system as it stands, so grounding it is no mechanical edit and changes no requirement.
    decided-at: 2026-12-09T03:14:47Z
    decided-by: rule
  - key: grounding — §Problem states as fact that before this spec `/specify` assumed a new feature was being defined, with no citation or assumption marker (descriptive claim about the prior system; historical, low confidence).
    outcome: waived
    reason: 011's spec.md is unchanged since its analysis of 2026-12-08 (320f0cc6d), whose step-15 reading raised no grounding finding on it; this run re-analyzes 011 for one checked task's text, which 079's task 54 edited. The claim states the motivation of 011's Problem, how the framework treated brownfield work before this spec, a history git keeps rather than a claim about the system as it stands, so grounding it is no mechanical edit and changes no requirement.
    decided-at: 2026-12-09T03:14:47Z
    decided-by: rule
---

# Analysis — 011-brownfield-process

## Summary

0 hard-fail, 0 blocking, 2 advisory; not blocking. 3 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 2 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — §Problem states as fact that before this spec the framework assumed specs are written before code, with no citation or assumption marker (descriptive claim about the prior system; historical, low confidence). — `specs/011-brownfield-process/spec.md` — **waived**: 011's spec.md is unchanged since its analysis of 2026-12-08 (320f0cc6d), whose step-15 reading raised no grounding finding on it; this run re-analyzes 011 for one checked task's text, which 079's task 54 edited. The claim states the motivation of 011's Problem, how the framework treated brownfield work before this spec, a history git keeps rather than a claim about the system as it stands, so grounding it is no mechanical edit and changes no requirement. (decided by the rule)
- grounding — §Problem states as fact that before this spec `/specify` assumed a new feature was being defined, with no citation or assumption marker (descriptive claim about the prior system; historical, low confidence). — `specs/011-brownfield-process/spec.md` — **waived**: 011's spec.md is unchanged since its analysis of 2026-12-08 (320f0cc6d), whose step-15 reading raised no grounding finding on it; this run re-analyzes 011 for one checked task's text, which 079's task 54 edited. The claim states the motivation of 011's Problem, how the framework treated brownfield work before this spec, a history git keeps rather than a claim about the system as it stands, so grounding it is no mechanical edit and changes no requirement. (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- not-a-live-claim: 1
- root-absent: 2

## Fixed in this run

*None.*

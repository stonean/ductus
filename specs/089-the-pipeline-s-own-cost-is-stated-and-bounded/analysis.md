---
spec: 089-the-pipeline-s-own-cost-is-stated-and-bounded
last-run: 2026-12-09T21:30:04Z
analyzed-against: 098244c9bec8ef161cfbf4acd7f78989b2f37fc1
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 0
analyzed-digest:
  plan.md: cbd8203ba6a8ed8023d9bd51013da73474070b2c064099343d74979139df52d6
  review.md: 9ebdddbd0468b4cc03336bbb77f31e0c13bef7ad1f9f723ee56c37fce65dfac4
  spec.md: 61fd29c320fbd2aea067f7d41bffb0800b1f31ab76b5b1e3fe02e22ea59a773f
  tasks.md: c9d3796f953dbd037f6275b090646d6318fd65269d746d9c4da45c4ff61bae5d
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
  "plan.md": e3b0c44298fc1c14
  "plan.md#089 states its own cost": d01fc670da8772ca
  "plan.md#089 — The pipeline's own cost is stated and bounded Plan": ee480df63e9cd4ce
  "plan.md#Affected Files": a9ea176a0755d187
  "plan.md#Cross-spec impact": ceb21f6645ffe3e7
  "plan.md#Overview": 6d6d98be8d3fc609
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The analyze reference moves the primitives' rules into their descriptions": e443034f388a82db
  "plan.md#The byte ledger, cut in feeding order (AC3)": 03ec0793778050ac
  "plan.md#The constitution keeps every rule": 2cab0c8c4ae3cba4
  "plan.md#The cost rule is a §design-principles bullet (AC1)": 4ec39cabeafa522f
  "plan.md#The lint governs four rows, two of them globs (AC2)": 504ed5f257c4170d
  "plan.md#The review reference cuts copies only": 782b2b4595ec0c88
  "plan.md#Trade-offs": a807180c029e4110
  "plan.md#`AGENTS.md` is cut by `/ductus:prune --project`": ef8c50ea3cebb975
  "spec.md": 4e8795d03c46bf92
  "spec.md#089 — The pipeline's own cost is stated and bounded": d0e674e247d74595
  "spec.md#Acceptance Criteria": 99c5728b225e602d
  "spec.md#Applicable Rules": b0212b03ee3ea81d
  "spec.md#Behavior": c78a6a9964263ac0
  "spec.md#Cost": 9b02f25fec2cdc6d
  "spec.md#Edge Cases": ddc18ff8156adb2a
  "spec.md#Motivation": f51d0fa787ca4f3b
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": eaae5104d99837bb
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Cross-spec impact"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#The lint governs four rows, two of them globs (AC2)"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#The lint governs four rows, two of them globs (AC2)"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "plan.md#The lint governs four rows, two of them globs (AC2)"}
  QUAL-GROUND-001: {verdict: addressed, cite: "plan.md#The lint governs four rows, two of them globs (AC2)"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#The lint governs four rows, two of them globs (AC2)"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 2
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 089-the-pipeline-s-own-cost-is-stated-and-bounded

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 0 unexamined target(s). Dispositions: 2 fixed, 0 deferred, 0 waived, 0 undispositioned.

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

- grounding — Motivation, second bullet: 'Specs 078, 079, 081 and 082 each answered a convergence problem by adding primitives, and none retired one' is stated as fact about existing specs with no citation, query or assumption marker. — `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, 'Each command file and each reference file is held to the 50,000-byte read size': 'A command file loads whole on each run and a reference is read by section (each command's Instructions say to invoke read-section ...)' is a descriptive claim about the commands with no file or command cited. — `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md` — **fixed** (decided by the rule)

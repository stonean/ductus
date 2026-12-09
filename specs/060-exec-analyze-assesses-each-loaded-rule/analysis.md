---
spec: 060-exec-analyze-assesses-each-loaded-rule
last-run: 2026-12-09T16:37:39Z
analyzed-against: 4bda2d3bec0790c2ad394cb95df2f7ae7a578346
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 2
analyzed-digest:
  plan.md: d47bd0bcb53814433ca6888527a7ae2268d3191d06c06375d9a51341d3baf580
  review.md: 3493003665f3e41399ac54a2aa268c4bb5a6a657cda7346fc0de805f964b9667
  scenarios/an-assessment-sees-the-loaded-rule-files.md: 7a1341466362f69527aecd8d09472a6d9ba5ec6d9db5e30a0e316814fae06007
  scenarios/an-assessment-sees-the-rule-it-asks-about.md: 03489f5510e4b9cf5f38194f6a0e8ab6ffcff7272359914c991129ba72a9b70f
  scenarios/rule-judging-runs-from-repo-scripts.md: 3c3d8b962193afb84c80fddaf0d8e6144baa956d4f039fdb27e5dcca6593c08b
  spec.md: 69b39c7b6c05777307564e1a104509d9481ecb365ba620c4da43189e3799cd53
  tasks.md: 32c172916222eeefeb30838074b513526dc34920ba94f07b17d50454650526c2
unexamined-by-reason:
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
  security-backend.md: c5e47af7136d57ef11eb97eae2e0cdb64d1ca30751f542b4d399afb33df730f8
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 688d1d86ece05da4ee067447d00f4f0e595e0111394ac77f9eefde8aa2402e46
section-digest:
  "plan.md": e3b0c44298fc1c14
  "plan.md#022 is reopened, corrected, and re-reviewed": 6a9113f8a4314186
  "plan.md#060 — Exec analyze assesses each loaded rule Plan": 700ffe8a0753820b
  "plan.md#Affected Files": 7d90fd418fc2883a
  "plan.md#Documentation of the per-rule walk": c18402ec1508d2c8
  "plan.md#One request per rule of the step's tier": e14bd3e896fe51fa
  "plan.md#One rule-section parser, sharing check-rule-ids' heading grammar": a729d5846ab0f23c
  "plan.md#Overview": 928014077f8821f8
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The analyze-basic fixture's rule gains a keyword": abfebb071aabf1f1
  "plan.md#The tally takes the tier from the rule it asked about": 8e50edbbc0c6bc21
  "plan.md#The unexamined vocabulary: one new reason, one redefined": 522447290e80f751
  "plan.md#The walker loads the rule set once, on the first assessment step": 58063ada146b7ede
  "plan.md#This repository's host runs its rule judging from `scripts/analyze/`": da14220e2798b731
  "plan.md#Trade-offs": 35c11c59b30a3025
  "scenarios/an-assessment-sees-the-loaded-rule-files.md": b2cdecf1e3d2f467
  "scenarios/an-assessment-sees-the-loaded-rule-files.md#An-assessment-sees-the-loaded-rule-files": 496fc3f18870abe3
  "scenarios/an-assessment-sees-the-loaded-rule-files.md#Behavior": ca4461648bd83f4a
  "scenarios/an-assessment-sees-the-loaded-rule-files.md#Context": 4acedbd5beb7aba9
  "scenarios/an-assessment-sees-the-loaded-rule-files.md#Edge Cases": 2a5a73b9333344e7
  "scenarios/an-assessment-sees-the-loaded-rule-files.md#Open Questions": 9fc5979d590cdb97
  "scenarios/an-assessment-sees-the-loaded-rule-files.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/an-assessment-sees-the-rule-it-asks-about.md": 5473ad62d52d0e72
  "scenarios/an-assessment-sees-the-rule-it-asks-about.md#An-assessment-sees-the-rule-it-asks-about": 15d37e917fce8992
  "scenarios/an-assessment-sees-the-rule-it-asks-about.md#Behavior": 38e91d959278582c
  "scenarios/an-assessment-sees-the-rule-it-asks-about.md#Context": 12060fc03858b3c1
  "scenarios/an-assessment-sees-the-rule-it-asks-about.md#Edge Cases": 2627fe727b7cbda5
  "scenarios/an-assessment-sees-the-rule-it-asks-about.md#Open Questions": 9fc5979d590cdb97
  "scenarios/an-assessment-sees-the-rule-it-asks-about.md#Resolved Questions": 2f0609454bdda985
  "scenarios/rule-judging-runs-from-repo-scripts.md": 5473ad62d52d0e72
  "scenarios/rule-judging-runs-from-repo-scripts.md#Behavior": 7b686a88fa321a33
  "scenarios/rule-judging-runs-from-repo-scripts.md#Context": 7ed89d7d49155d20
  "scenarios/rule-judging-runs-from-repo-scripts.md#Edge Cases": da72e88ddc69c437
  "scenarios/rule-judging-runs-from-repo-scripts.md#Open Questions": 9fc5979d590cdb97
  "scenarios/rule-judging-runs-from-repo-scripts.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/rule-judging-runs-from-repo-scripts.md#Rule-judging-runs-from-repo-scripts": 613171fd65103777
  "spec.md": 95f3d24dca52a1a3
  "spec.md#060 — Exec analyze assesses each loaded rule": 992038454d49574d
  "spec.md#Acceptance Criteria": 183a46f12a8c8957
  "spec.md#Cost": 4c250b5741c89460
  "spec.md#Edge Cases": f8230bc0b5d3a84d
  "spec.md#Motivation": 37aef5db83e15c09
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 97a92600804204ea
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "scenarios/an-assessment-sees-the-loaded-rule-files.md#Edge Cases"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#One request per rule of the step's tier"}
  BE-INPUT-003: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#The walker loads the rule set once, on the first assessment step"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#One request per rule of the step's tier"}
  BE-TIMEOUT-001: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  CFG-CONST-004: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Affected Files"}
  CFG-ENV-004: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  CFG-ENV-005: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  CFG-ENV-007: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#This repository's host runs its rule judging from `scripts/analyze/`"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#One rule-section parser, sharing check-rule-ids' heading grammar"}
  QUAL-GROUND-001: {verdict: addressed, cite: "plan.md#One rule-section parser, sharing check-rule-ids' heading grammar"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#The analyze-basic fixture's rule gains a keyword"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 060-exec-analyze-assesses-each-loaded-rule

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 2 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 0 waived, 0 undispositioned.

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

- ships-to-adopter: 2

## Fixed in this run

*None.*

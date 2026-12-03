---
spec: 068-api-backend-rules
last-run: 2026-12-03T00:58:42Z
analyzed-against: 2cc3643b832cf1ab410b09637ba2f167ae9f1624
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 5
analyzed-digest:
  plan.md: 1075cb80482ee84d79e33948077ad7d4c00d8be59bd2deadb34912825a3e97af
  review.md: cb240b59595fe216a4a2b027ef8a8876cd955342d0bcb26efa7ad680159324b5
  scenarios/repr-003-bounded-numbers-and-patch-001-format-home.md: 10b60b309ac55e654cd8dbc0d973a585445fef6dc1109797c278b503e9ee988f
  spec.md: 85e1fc3f110a3d67bc00db4f1235cd0b2cebcda61ba732738eb6f41a2392f004
  tasks.md: cb924cdaee464e9d838ad84867e25c4574ce78330f5b021cb229231ebc8924de
unexamined-by-reason:
  anchor-target-unjudgeable: 1
  root-absent: 3
  ships-to-adopter: 1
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
  "plan.md#068 — Backend API contract rules Plan": 16f84ca6bb5b0d9d
  "plan.md#A declared versionless strategy (AC13)": aedf64d3b03aa80e
  "plan.md#A deprecated gRPC method carries the two headers as metadata (AC16)": 91716d5e631251ce
  "plan.md#Affected Files": 9e8da03e55fab062
  "plan.md#Cross-spec impact": f08da4018ed516fd
  "plan.md#Every Source is re-fetched after the edits (AC4)": 85b244ce9086465f
  "plan.md#Overview": 6adb1982a1690965
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The API serves its own schema (AC14)": 5c329ad327c9a121
  "plan.md#The header states the severity posture and the `ERRENV` reach (AC12, AC15)": 1d41b6e8f2e24fbf
  "plan.md#The remaining criteria are verified last (AC1–AC3, AC5–AC11)": 7aa1615e692d4ae1
  "plan.md#Three rules take the tier the posture gives them (AC12)": 40b9da41e3be2b22
  "plan.md#Trade-offs": 615e6eb6ad675d57
  "scenarios/repr-003-bounded-numbers-and-patch-001-format-home.md": 761f3959ea5ea586
  "scenarios/repr-003-bounded-numbers-and-patch-001-format-home.md#Behavior": ef4b72c5873ee21a
  "scenarios/repr-003-bounded-numbers-and-patch-001-format-home.md#Context": a66ea33ff88bd8b5
  "scenarios/repr-003-bounded-numbers-and-patch-001-format-home.md#Edge Cases": dd4abce5741cda7d
  "scenarios/repr-003-bounded-numbers-and-patch-001-format-home.md#Open Questions": 9fc5979d590cdb97
  "scenarios/repr-003-bounded-numbers-and-patch-001-format-home.md#Repr-003-bounded-numbers-and-patch-001-format-home": b1f8a78a3c14a30e
  "scenarios/repr-003-bounded-numbers-and-patch-001-format-home.md#Resolved Questions": b5f7b98fb3491576
  "spec.md": afc19d074ccefc29
  "spec.md#068 — Backend API contract rules": 2e24827e7c70cb39
  "spec.md#Acceptance Criteria": 2d9fe2714ce23f2a
  "spec.md#Boundaries (cross-reference, do not duplicate)": d5c0516bf8855faa
  "spec.md#Enforcement": 74968ea8c4d7b6ab
  "spec.md#Motivation": 438379f0835ee045
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 48c0b3e5813fe3ca
  "spec.md#Rule ID format": 7cf130c9268f7b65
  "spec.md#Rule set scope": c2bb4eca3ad32d01
  "spec.md#Severity posture": 269d8269476829fb
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 068-api-backend-rules

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 5 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 0 waived, 0 undispositioned.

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

- anchor-target-unjudgeable: 1
- root-absent: 3
- ships-to-adopter: 1

## Fixed in this run

*None.*

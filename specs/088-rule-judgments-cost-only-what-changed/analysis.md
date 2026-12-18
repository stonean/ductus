---
spec: 088-rule-judgments-cost-only-what-changed
last-run: 2026-12-18T18:19:00Z
analyzed-against: 9abf10b64a7cfd833311693a15fd78b787846d67
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 2
analyzed-digest:
  data-model.md: e79f769fdde21ebef07ac2832a3d4eff0c59d36a1fb8eec909bbc267ac84b5db
  plan.md: f00a1ffa28fe8f7c6582eb8c8ee07210ff2ae70e39376725f15d54782d6f4ae9
  review.md: 3860fce3b21f1dafd29ed23d2cf2f09e66798819913bb455d368b3fb25f0a6ac
  spec.md: 933cd4a1d795652b5f7f0f6eb735cbedb52586d823470cb137c3be379c1f7a7b
  tasks.md: c0d425e118b0d754d7a9eb743dcb034e1e7bb5a6ea4d9cbc6b2cfa39da5c9b37
unexamined-by-reason:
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
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#088 — Rule judgments cost only what changed Data Model": 821def2eea8b57e5
  "data-model.md#Record fields": 2f6fa6c806fc7aaa
  "data-model.md#`backfill-section-digest`": 0018860138e88164
  "data-model.md#`discover-rule-files` with a `feature`: `rejudged-files`": 97667c25f3808f46
  "plan.md": e3b0c44298fc1c14
  "plan.md#088 — Rule judgments cost only what changed Plan": 7af42861fcea065b
  "plan.md#A changed rule file is compared rule by rule at `analyzed-against` (AC2)": 75aa12faa898c0e0
  "plan.md#Affected Files": 9b04c438cc9fe778
  "plan.md#Cross-spec impact": 5d76621e3b1b54ff
  "plan.md#Data Model": 2d620264ae2ac773
  "plan.md#Overview": bc9743888dffee0a
  "plan.md#Primitive interface changes, classified under `BE-COMPAT-001`": c33d94bcd6153701
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Tests: each behavior fails with its condition removed": 967f52b31744df58
  "plan.md#The backfill is one corpus-wide primitive (AC3)": 1aa4a4334a752cf5
  "plan.md#The migration and this repository's records": c0a3d9d4f9963caf
  "plan.md#The narrowing lives in `standing`, which every caller shares": cf29514fb2ac2b63
  "plan.md#Trade-offs": 8dc6d977ee64999a
  "plan.md#What a run costs, and what it retires (089, AC4)": b50d443cd33bc010
  "plan.md#`write-analysis` records the two counts (AC1)": b28c7a728acfc28d
  "spec.md": f20fd1a22526896f
  "spec.md#088 — Rule judgments cost only what changed": cb853396b62d645b
  "spec.md#Acceptance Criteria": e688691ce9767ee2
  "spec.md#Applicable Rules": 98e74abd7041bb4d
  "spec.md#Behavior": b18130632d4fbe36
  "spec.md#Cost": d5535432342675bf
  "spec.md#Edge Cases": 1918a556ac31f48a
  "spec.md#Motivation": a139ecee198696aa
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 7bd29038bbaaaf21
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Primitive interface changes, classified under `BE-COMPAT-001`"}
  BE-INPUT-001: {verdict: addressed, cite: "data-model.md#`backfill-section-digest`"}
  BE-INPUT-004: {verdict: addressed, cite: "data-model.md#`backfill-section-digest`"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "data-model.md#`backfill-section-digest`"}
  BE-RACE-001: {verdict: addressed, cite: "plan.md#The backfill is one corpus-wide primitive (AC3)"}
  BE-RACE-003: {verdict: addressed, cite: "data-model.md#`backfill-section-digest`"}
  BE-TXN-002: {verdict: addressed, cite: "data-model.md#`backfill-section-digest`"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Applicable Rules"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#Tests: each behavior fails with its condition removed"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 088-rule-judgments-cost-only-what-changed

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

- root-absent: 2

## Fixed in this run

*None.*

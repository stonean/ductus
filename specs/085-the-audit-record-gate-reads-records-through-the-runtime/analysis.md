---
spec: 085-the-audit-record-gate-reads-records-through-the-runtime
last-run: 2026-12-18T18:15:53Z
analyzed-against: 4c0bc3f45771b6b2e345c93dfe6a7134e1859dc9
hard-fail: 0
blocking-findings: 0
advisory: 1
unexamined: 4
analyzed-digest:
  data-model.md: 7e471919d1385fe2729e5237e60145981d0a9c6377c01d72297bd1f4518d08f8
  plan.md: ef105c9c2997b7b649e163f8e45d9d02c060e592f04c5db3c880f56c9c4f1f6f
  review.md: 37e16ae3dcbf108bd370e872f1157461b139cf50dbd40ccf1f58560f0a6efd7a
  spec.md: f069587c83da90778015ea9686c1632fe6ae5991c43eea14bc23f6c7995dae7c
  tasks.md: f378678fba78b87a1766fd99d2abd29263fdab2f1ebcb811f02331030136b8b4
unexamined-by-reason:
  never-existed: 1
  root-absent: 2
  ships-to-adopter: 1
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
  "data-model.md#085 — The audit-record gate reads records through the runtime Data Model": 2aa976ce4e426e8d
  "data-model.md#Arguments": 8a36000d9fe8ebef
  "data-model.md#Baseline file": e1b76c6f7d3d6e93
  "data-model.md#CLI report and exit status": 0d30193e1985b5e2
  "data-model.md#Finding kinds": e90bbd1461d65b97
  "data-model.md#Result": 95aba80c27e08530
  "plan.md": e3b0c44298fc1c14
  "plan.md#085 — The audit-record gate reads records through the runtime Plan": 965a548016121e3e
  "plan.md#Affected Files": eb2124399c7dd135
  "plan.md#Cross-spec impact": 83e86f4254dc2cff
  "plan.md#Data Model": 504e96002b5143c2
  "plan.md#One corpus-wide primitive with no arguments": f45879f54487a3b0
  "plan.md#Overview": be35805b146ea2c4
  "plan.md#Records through the gate's loaders, with a probe for `blocking`": 6d0fe3921eb25306
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Tests: the primitive and the step, each finding both ways": 4ce69ba5e6d495e0
  "plan.md#The pin moves in the release that ships the primitive": 7e8075f73f2afa38
  "plan.md#The report and the exit status": c5e6bdf94b538618
  "plan.md#The runtime reads the baseline file": 76017aa9b65f46a0
  "plan.md#The template's step runs the primitive": 39d25883e847ad37
  "plan.md#The walk is `check-owed-work`'s corpus form": 281bdae91326d5cf
  "plan.md#Trade-offs": c3797ab1499f66ef
  "plan.md#What a run costs, and what it retires (089, AC4)": 2c80a18872a1f21b
  "spec.md": e1c749eb6d07ee6e
  "spec.md#085 — The audit-record gate reads records through the runtime": 578550cac7539a6e
  "spec.md#Acceptance Criteria": 55faaa3634d853aa
  "spec.md#Applicable Rules": 082b62cdc15c500c
  "spec.md#Behavior": ef8724f7de28a420
  "spec.md#Cost": c7567db88a3c767e
  "spec.md#Edge Cases": 75a11ed5d786f130
  "spec.md#Motivation": 408c465414c1e8cc
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 31d75776917326b0
rule-verdicts:
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Records through the gate's loaders, with a probe for `blocking`"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#The runtime reads the baseline file"}
  BE-INPUT-003: {verdict: addressed, cite: "plan.md#The template's step runs the primitive"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#The walk is `check-owed-work`'s corpus form"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#Records through the gate's loaders, with a probe for `blocking`"}
  BE-INPUT-011: {verdict: addressed, cite: "data-model.md#CLI report and exit status"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "data-model.md#Result"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Applicable Rules"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#Trade-offs"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#The pin moves in the release that ships the primitive"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 3
  deferred: 0
  waived: 1
  undispositioned: 0
decisions:
  - key: "decision-reasons — Resolved Questions, 'A new spec, built for the next release': the reason against a task on 057 or 066 is the reopen and held close it would cause, not the result that option would deliver; unchanged."
    outcome: waived
    reason: stating the result a task on 057 or 066 would have delivered re-decides the operator's adoption of 2026-11-24, which the rule does not make; the build it chose is done, and 085's own criteria hold the reader's properties either home would have held
    decided-at: 2026-11-26T16:46:44Z
    decided-by: rule
---

# Analysis — 085-the-audit-record-gate-reads-records-through-the-runtime

## Summary

0 hard-fail, 0 blocking, 1 advisory; not blocking. 4 unexamined target(s). Dispositions: 3 fixed, 0 deferred, 1 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- decision-reasons — Resolved Questions, 'A new spec': the rejection of a task on 057 or 066 rests on the reopen it would start ('would reopen it', 'would hold its close'), and of waiting for 084's bar on the release delay, without stating the result each option would have delivered. — `specs/085-the-audit-record-gate-reads-records-through-the-runtime/spec.md` — **waived**: stating the result a task on 057 or 066 would have delivered re-decides the operator's adoption of 2026-11-24, which the rule does not make; the build it chose is done, and 085's own criteria hold the reader's properties either home would have held (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 1
- root-absent: 2
- ships-to-adopter: 1

## Fixed in this run

- grounding — Trade-offs, 'Where the reader is narrower': 'A CI checkout holds none' (no untracked spec) is stated as fact about CI with no citation or assumption marker. — `specs/085-the-audit-record-gate-reads-records-through-the-runtime/plan.md` — **fixed** (decided by the rule)
- grounding — The pin moves in the release, 'Why the pin waits': 'DUCTUS_SHA256 is known only once the release's assets publish' and 'the tag waits on every spec being done' are stated as fact with no source cited. — `specs/085-the-audit-record-gate-reads-records-through-the-runtime/plan.md` — **fixed** (decided by the rule)
- grounding — Trade-offs, 'Rejected: a JSON parse in the step': the claim that the step 'Done specs owe no work' parses check-owed-work's JSON with python cites no file or symbol. — `specs/085-the-audit-record-gate-reads-records-through-the-runtime/plan.md` — **fixed** (decided by the rule)

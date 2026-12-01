---
spec: 083-commits-are-attributed-to-specs-without-a-subject-convention
last-run: 2026-12-01T22:56:12Z
analyzed-against: 7ffb119d7146bc9e9c1a9a43cc33e32aec8b5fd6
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 0
analyzed-digest:
  plan.md: 73b7a7edd1e31fb1ab2fc7f369d5c083f0810d531c0167954485b05bc1e84b1a
  review.md: 8b16c256843f396a2deac6baae428c40002a1716915b188dd46c5714ca85f790
  spec.md: 7fec3d6274853d0012849c6b315a1901587f9146f834a1f817484440674b636f
  tasks.md: ee968e0a54a7d755d5463a14de896b7845af583cf4ce494f0140ad1b4ee69e84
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
  "plan.md#083 — Commits are attributed to specs without a subject convention Plan": 337eedf1d8cc11d9
  "plan.md#A plan gives a path of a commit no spec claims": 422366dd0e225b5c
  "plan.md#Affected Files": 063420f41868d9d7
  "plan.md#Counting in the window walk": 4154dc8452283c6f
  "plan.md#Cross-spec impact": 15c2479ae82169e4
  "plan.md#Overview": 0b60f1f5a57a13f1
  "plan.md#Result fields": c0f9ea75c5530721
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The Summary line": fe4f4aaa70886006
  "plan.md#The commit step": 859b08d578097a73
  "plan.md#Trade-offs": d14348c9cb952528
  "plan.md#Where the shape is documented": cd195519c96386ca
  "spec.md": 8eaff160a6773c51
  "spec.md#083 — Commits are attributed to specs without a subject convention": 07b3a006024eb95a
  "spec.md#Acceptance Criteria": ec9b347f83ef57d1
  "spec.md#Applicable Rules": 2fadc9a870f17d68
  "spec.md#Behavior": eb21c9a1b7de0b56
  "spec.md#Edge Cases": eba756a8046457e6
  "spec.md#Motivation": ab7610c74532a949
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 0d4333e929e2465a
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Result fields"}
  BE-SCHEMA-002: {verdict: addressed, cite: "plan.md#Result fields"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Behavior"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 3
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 083-commits-are-attributed-to-specs-without-a-subject-convention

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 0 unexamined target(s). Dispositions: 3 fixed, 0 deferred, 0 waived, 0 undispositioned.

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

- grounding — plan.md Trade-offs says fix rounds, spec_ownership and the project's share read the same answer, with no citation for the fix rounds' reader — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md` — **fixed** (decided by the rule)
- grounding — 18 further descriptive claims across spec.md and plan.md stated without a source or method, among them the fold bullet, which said a fold moves the staging plan's entries upstream though fold reads no plan — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md` — **fixed** (decided by the rule)
- grounding — spec.md Motivation's 709 of 994 read as outside the 700 to 704 of 983 to 987 range stated beside it, so the figure's run could not be told — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md` — **fixed** (decided by the rule)

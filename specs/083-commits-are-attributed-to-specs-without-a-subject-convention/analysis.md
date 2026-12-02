---
spec: 083-commits-are-attributed-to-specs-without-a-subject-convention
last-run: 2026-12-02T02:57:06Z
analyzed-against: 211abc19feae3b5c87c529bffa6d58206c475d5d
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 0
analyzed-digest:
  plan.md: 2447d2eac3175d999f02e917539b652b0bf8730c363318416d8a79ac7285bef6
  review.md: 92a918df92193843c2f5d1c784704719c5ac52097986135404fee5b72a20ffe3
  spec.md: 26c0ef3de61f0e84c2ca98ff2e762bbfa3509c5899113f9878a3d840bf769058
  tasks.md: c8c339dbde34bd20b0370f2573f59ca8bed7c1fd5c09b24cd4020ce5eb80b2b1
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
  "plan.md#A plan gives a path of a commit no spec claims": 536164dc46e27443
  "plan.md#Affected Files": 8e1724439d5a16a9
  "plan.md#Counting in the window walk": 4154dc8452283c6f
  "plan.md#Cross-spec impact": d569f605329bbf25
  "plan.md#Overview": 0b60f1f5a57a13f1
  "plan.md#Result fields": c0f9ea75c5530721
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The Summary line": fe4f4aaa70886006
  "plan.md#The commit step": 859b08d578097a73
  "plan.md#Trade-offs": 074cbde67c529775
  "plan.md#Where the shape is documented": cd195519c96386ca
  "spec.md": 48c13160b5ea253e
  "spec.md#083 — Commits are attributed to specs without a subject convention": 07b3a006024eb95a
  "spec.md#Acceptance Criteria": 260601fd819b3ff3
  "spec.md#Applicable Rules": 2fadc9a870f17d68
  "spec.md#Behavior": c2c79cff0d0dab18
  "spec.md#Edge Cases": f5deacabdf84681e
  "spec.md#Motivation": ab7610c74532a949
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 9caefca740050903
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#A plan gives a path of a commit no spec claims"}
  BE-SCHEMA-002: {verdict: addressed, cite: "plan.md#Result fields"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Edge Cases"}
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

- grounding — Edge Cases, 'A squash merge on the host': asserts that a host squash makes one commit of the branch's changes carrying code and tick, stated as fact about an external system with no citation, command or assumption marker. — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md` — **fixed** (decided by the rule)
- grounding — Trade-offs, second Limitation: asserts that `git add -- <path>` stages the file whole, stated as fact about git behavior with no command or source cited. — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md` — **fixed** (decided by the rule)
- decision-reasons — Resolved Questions, 'When is a commit's plan claim read?': the option 'reading each path any entry change named' is rejected because it made 15 commits owe a project review (a review run owed), with no stated result the option would have delivered or the chosen one gives up. — `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md` — **fixed** (decided by the rule)

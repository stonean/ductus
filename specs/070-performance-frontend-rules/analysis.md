---
spec: 070-performance-frontend-rules
last-run: 2026-12-03T00:59:38Z
analyzed-against: 3b1dcd06b15c8153e184224273cf27d7e057931a
hard-fail: 0
blocking-findings: 0
advisory: 1
unexamined: 1
analyzed-digest:
  plan.md: 4e9a4170f026f55ce53ac99c5ae6574c6f31c138665b3be5ab8af09b059d523d
  review.md: 6a3378c54ec5d414a77cdf4ebcbbbcc32a713666aa43a3790890475c15b0f96c
  spec.md: a08f9fddbc27dab7ad0089399b1290f75b3352ec3f40c1e677c858638ec7a716
  tasks.md: 46341aa1e5778aa95b5510257d7a29de9f808600b23c2e302f93bb825e4bd24b
unexamined-by-reason:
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
  "plan.md#070 — Performance rules (frontend) Plan": 2ce298e0192a4001
  "plan.md#Affected Files": 05c5c2a1c6638116
  "plan.md#Cross-spec impact": cbec397c5674e3f5
  "plan.md#Every Source is re-fetched after the edits (AC3, AC4)": e240d446a71dc9a7
  "plan.md#Five rules move to SHOULD under their IDs (AC11)": 3bbf07888f663234
  "plan.md#Overview": c5f63e9542f7a910
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The header states the severity posture (AC11)": ac3c943f4e74af24
  "plan.md#The remaining criteria are verified last (AC1, AC2, AC3's schema, AC5–AC10)": 2aafdd171876a85b
  "plan.md#Trade-offs": 456873dbb31910e6
  "plan.md#`FE-VITALS-001` publishes its budgets in `specs/system.md` (AC12)": f84b7f51cbc6b744
  "spec.md": 03504910f3f74d31
  "spec.md#070 — Performance rules (frontend)": d8f669a21da1c7c1
  "spec.md#Acceptance Criteria": c4294a8b42c68231
  "spec.md#Boundaries (cross-reference, do not duplicate)": 0954c123fa3112a5
  "spec.md#Enforcement": a69deb87a577cc98
  "spec.md#ID format": fd2d8eb59999ead4
  "spec.md#Motivation": fed2bd40190f0504
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 4057270af5f528aa
  "spec.md#Rule set scope": 9da2a3cdc5f75072
  "spec.md#Severity posture": 9472f7b701988ef4
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 1
  undispositioned: 0
decisions:
  - key: "grounding — Trade-offs, Known limitation: 'no check watches rule Sources' is a descriptive claim about the pipeline's existing checks, stated as fact with no citation or hedge."
    outcome: waived
    reason: "advisory and no chore: an absence claim a grep re-derives: no script under `scripts/` and no primitive reads a rule's `**Source:**` line but `runtime/src/primitives/rule_sections.rs`, which uses it only to end a Verification (checked 2026-12-03); it states the limitation the plan accepts, and a citation would repeat the grep"
    decided-at: 2026-12-03T00:59:38Z
    decided-by: rule
---

# Analysis — 070-performance-frontend-rules

## Summary

0 hard-fail, 0 blocking, 1 advisory; not blocking. 1 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 1 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Trade-offs, Known limitation: 'no check watches rule Sources' is a descriptive claim about the pipeline's existing checks, stated as fact with no citation or hedge. — `specs/070-performance-frontend-rules/plan.md` — **waived**: advisory and no chore: an absence claim a grep re-derives: no script under `scripts/` and no primitive reads a rule's `**Source:**` line but `runtime/src/primitives/rule_sections.rs`, which uses it only to end a Verification (checked 2026-12-03); it states the limitation the plan accepts, and a citation would repeat the grep (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- ships-to-adopter: 1

## Fixed in this run

*None.*

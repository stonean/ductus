---
spec: 040-configurable-specs-dir
last-run: 2026-12-03T21:42:22Z
analyzed-against: 5b9733066305ae3457c3b20ffe7e7c87dc15b73d
hard-fail: 0
blocking-findings: 0
advisory: 1
unexamined: 5
analyzed-digest:
  plan.md: de9a53d1b2f06d9898e6d6ef6350757da32a42560e88ef8970288ff3c997407b
  review.md: 5280606253fec7d7067877b077f4f49edc5e8c350e59a1bfb1ed0baea958d0aa
  scenarios/command-prose-resolves-spec-root.md: 3de0deb3c83e45c19fc941f95d872cf2bbde8f4708de5a4a74545c83ab9e05ad
  scenarios/spec-root-rule-stated-once.md: 5052a667c592db856f7f22678dce99ba21fafb172cfc8968e81ccf0eb7a46507
  spec.md: a513a068f384e75d0eb5da93e150096343b6e5890289e6eed06151e670d2dec1
  tasks.md: 8808a07fd01dbdeac14d13afe063ac93e8e1c2d919fc3d2d6403de6a0800a9fe
unexamined-by-reason:
  not-a-live-claim: 2
  root-absent: 1
  ships-to-adopter: 2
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
  security-backend.md: 5743da5f3f99f549713b6dcc80f5d88ee6bed197536260d991689ca249ea824a
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "plan.md": e3b0c44298fc1c14
  "plan.md#040 — Configurable spec-root directory name Plan": 425ac3374f2128d8
  "plan.md#Affected Files": a9e3a92a2637c2c9
  "plan.md#Backward compatibility is the test strategy": ee4b596e764e4084
  "plan.md#Bootstrap (`/ductus`) gains the prompt, validation, and notices": 86df7e3da5e959ba
  "plan.md#Command sources resolve the root; prose keeps `specs/`": cba73ef8b384947f
  "plan.md#Config schema: `[paths] specs-root`, default `specs`": ebaeb12deec6710f
  "plan.md#No data model": 8e3b13d11f1ee9b8
  "plan.md#One shared runtime resolver": 24c28f43d9d7af27
  "plan.md#Overview": 4b66dc4f7f1ff583
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The derivations resolve the root": 62f6487fe3b98ba4
  "plan.md#Trade-offs": 1c6fde46a324a952
  "scenarios/command-prose-resolves-spec-root.md": 0ffa0f60224cec1d
  "scenarios/command-prose-resolves-spec-root.md#Behavior": 64857fad46d82e63
  "scenarios/command-prose-resolves-spec-root.md#Command-prose-resolves-spec-root": a644cf834b8bf1dc
  "scenarios/command-prose-resolves-spec-root.md#Context": 4f6674164cad072d
  "scenarios/command-prose-resolves-spec-root.md#Edge Cases": 086eea1078fd9c12
  "scenarios/command-prose-resolves-spec-root.md#Open Questions": 9fc5979d590cdb97
  "scenarios/command-prose-resolves-spec-root.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/spec-root-rule-stated-once.md": 0ffa0f60224cec1d
  "scenarios/spec-root-rule-stated-once.md#Behavior": 301ec06e56fb4741
  "scenarios/spec-root-rule-stated-once.md#Context": cc0067ee693e784c
  "scenarios/spec-root-rule-stated-once.md#Edge Cases": d2ed205eee4ba37b
  "scenarios/spec-root-rule-stated-once.md#Open Questions": 9fc5979d590cdb97
  "scenarios/spec-root-rule-stated-once.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/spec-root-rule-stated-once.md#Spec-root-rule-stated-once": efeb050f584cc955
  "spec.md": 9f124c4069bbb04f
  "spec.md#040 — Configurable spec-root directory name": e8b31dc4fe0a71a6
  "spec.md#Acceptance Criteria": fd70b578c34421d7
  "spec.md#Configuration behavior": 566c21a55e4cb684
  "spec.md#Motivation": 1171aa8c5cc1bf2e
  "spec.md#Open Questions": 14123c4c170fc722
  "spec.md#Resolution behavior": ed645311895062d7
  "spec.md#Resolved Questions": f6006aa627f3da69
  "spec.md#See also": a908d2f305d4c1db
  "spec.md#Setting": 19773868e50889b3
  "spec.md#Validation and notices": f3b7d21154f74b57
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "spec.md#Setting"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Config schema: `[paths] specs-root`, default `specs`"}
  BE-INPUT-002: {verdict: addressed, cite: "spec.md#Setting"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Config schema: `[paths] specs-root`, default `specs`"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#Config schema: `[paths] specs-root`, default `specs`"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#Config schema: `[paths] specs-root`, default `specs`"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#Config schema: `[paths] specs-root`, default `specs`"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Affected Files"}
  CFG-ENV-007: {verdict: addressed, cite: "plan.md#Config schema: `[paths] specs-root`, default `specs`"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#Config schema: `[paths] specs-root`, default `specs`"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#Config schema: `[paths] specs-root`, default `specs`"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 3
  deferred: 0
  waived: 1
  undispositioned: 0
decisions:
  - key: grounding — spec.md Motivation says the literal specs/ appears across roughly three dozen framework markdown files, with no command or file citation
    outcome: waived
    reason: a count taken when the spec was written, to size the sweep the feature required; the corpus has moved since, so re-deriving its method would count a different set and is no mechanical fix
    decided-at: 2026-11-18T13:01:04Z
    decided-by: rule
---

# Analysis — 040-configurable-specs-dir

## Summary

0 hard-fail, 0 blocking, 1 advisory; not blocking. 5 unexamined target(s). Dispositions: 3 fixed, 0 deferred, 1 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Motivation states the literal `specs/` appears across roughly three dozen framework markdown files, with no command or file list backing the count. — `specs/040-configurable-specs-dir/spec.md` — **waived**: a count taken when the spec was written, to size the sweep the feature required; the corpus has moved since, so re-deriving its method would count a different set and is no mechanical fix (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- not-a-live-claim: 2
- root-absent: 1
- ships-to-adopter: 2

## Fixed in this run

- grounding — The derivations resolve the root: the plan said the adopter pre-commit hook matches the spec root by shape with no file reference, where the spec cites framework/bootstrap/hooks/ductus-pre-commit — `specs/040-configurable-specs-dir/plan.md` — **fixed** (decided by the rule)
- plan-consistency — Config schema: the plan resolved an absent or empty specs-root to the default, while the spec's Setting, AC3 and Validation reject an empty value and the plan's own paragraph says a rejected value never falls back — `specs/040-configurable-specs-dir/plan.md` — **fixed** (decided by the rule)
- rule-assessment — CFG-ENV-008: plan.md's Config schema section resolved an empty specs-root to the default, a fallback for a present but invalid value — `specs/040-configurable-specs-dir/plan.md` — **fixed** (decided by the rule)

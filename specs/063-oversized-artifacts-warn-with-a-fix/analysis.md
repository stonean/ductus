---
spec: 063-oversized-artifacts-warn-with-a-fix
last-run: 2026-12-04T16:20:06Z
analyzed-against: b04f4958aa53fc793e6d18f28d25b9626a3bb8cc
hard-fail: 0
blocking-findings: 0
advisory: 2
unexamined: 4
analyzed-digest:
  data-model.md: dfd921e463011e0196cbcf832cb5d33556ce41189a0eab34021c8a8fa56f1993
  plan.md: d9614ce3d4554cb30aba7479db34f4ba0927f7ee6e042c289356f828b4a929a0
  review.md: db50f47b5cbee948945f0f2c6e9edda8d5cb07010b0c8c825208d93f548b008d
  scenarios/a-plan-trim-does-not-reopen-a-done-spec.md: 3e72d48e1cd56e507b7bbe178718a1e1b012ea22de0e33feda92ba7f6a510d19
  scenarios/an-invalid-threshold-fails-fast.md: a227c2118d2b12661a5c76f792d0cbcbef8a318d48eeae2136ab506c689810e3
  scenarios/an-unknown-artifacts-key-is-named.md: 912ce563e772f628884c9096a8fafb00526379e935c99f40d7ca96090d986e1a
  scenarios/project-files-are-measured.md: 0924ca29857afd89af9992077764b42e6c87a5ebe70fe4194c74f614f872db3d
  spec.md: 610ce5c377a235067afe2d35e71497c4e6f3fbe50620bd3a551dbdb9fd795c80
  tasks.md: 25380da455b34214dc4970bc283cdb54cbffb2b3c4659fce16f1a9f84263fd20
unexamined-by-reason:
  root-absent: 4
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
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#063 — Oversized artifacts warn with a fix Data Model": 9528bc4e673db00a
  "data-model.md#Configuration": c59a8dc4205a563c
  "data-model.md#The `artifact-size` finding": 083738b74fe22ca5
  "data-model.md#The decided rule": ceae6ffff20d4d0d
  "data-model.md#The invalid-threshold error": 69e5714c09fb5bf4
  "data-model.md#The project half (`SizeProjectHalf`), present with `project-files`": 45efcdaf42368dd4
  "data-model.md#The spec half (`SizeSpecHalf`), present with `feature`": 6e023e7238b93816
  "data-model.md#`ArtifactFix`": 6f05bfd6c8bb19d9
  "data-model.md#`CheckArtifactSizeArgs`": 64a832775e23f09e
  "data-model.md#`CheckArtifactSizeResult`": 976ed0a5dfab0c11
  "data-model.md#`DecisionsState`": 0d0d13b5919b39a2
  "data-model.md#`OversizedArtifact`": d75068f741733280
  "data-model.md#`ReadSizeThreshold`": fc116d7a32c7f7c9
  "plan.md": e3b0c44298fc1c14
  "plan.md#063 — Oversized artifacts warn with a fix Plan": aaced8205a3676f9
  "plan.md#A standalone primitive, called by three commands": 47f66df1f99f4790
  "plan.md#Affected Files": 9706cbdae60bf0b5
  "plan.md#Cross-spec impact": fd27057abbdeaf37
  "plan.md#Data Model": e84eb324e4174e93
  "plan.md#Documentation": a26647b90dcbad96
  "plan.md#Overview": 6b9c3601b5b32633
  "plan.md#Read-page count and the reporting line": 3d940404ba529bf3
  "plan.md#Registration": b4bcc72d2a1ec767
  "plan.md#Size is the file's length on disk": 4428b5f2570d39bb
  "plan.md#Subjects, absence, and readability": 6fbc6d74855bc99b
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The fixes, and their effect on a `done` spec": 139b8c71fa763ec8
  "plan.md#The rendered warning": 8140c00a87f5a2bc
  "plan.md#The result is bounded to one read": cccee87dc745a410
  "plan.md#The threshold: `[artifacts] read-size-bytes`": 769a75fcc85d6e40
  "plan.md#Trade-offs": db4c963ab3a51996
  "plan.md#Without the MCP server": d9088a1364ca68f8
  "plan.md#`/analyze`: the `artifact-size` family and the decided rule": 02d585decf533b41
  "plan.md#`/clarify` and `/plan`: a warning, never a gate": cf0bb84985e1db84
  "plan.md#`/plan` stops placing code in plans": 584702324fb21769
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md": 6e8549b67b7a8641
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#A-plan-trim-does-not-reopen-a-done-spec": 606d6d9d41c0d0bc
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Behavior": 7597a68c5b75b235
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Context": 5d9988dba9e2ae33
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Edge Cases": fcdaace62461826a
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/an-invalid-threshold-fails-fast.md": 579d908e50c0138f
  "scenarios/an-invalid-threshold-fails-fast.md#An-invalid-threshold-fails-fast": 4ba59f1aa34aecc2
  "scenarios/an-invalid-threshold-fails-fast.md#Behavior": b5fab433d91cbe25
  "scenarios/an-invalid-threshold-fails-fast.md#Context": 09083201b98fe9a5
  "scenarios/an-invalid-threshold-fails-fast.md#Edge Cases": ae8317692e0fa478
  "scenarios/an-invalid-threshold-fails-fast.md#Open Questions": 9fc5979d590cdb97
  "scenarios/an-invalid-threshold-fails-fast.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/an-unknown-artifacts-key-is-named.md": 579d908e50c0138f
  "scenarios/an-unknown-artifacts-key-is-named.md#An-unknown-artifacts-key-is-named": 42c0ec090060453b
  "scenarios/an-unknown-artifacts-key-is-named.md#Behavior": b2101e200fb0a843
  "scenarios/an-unknown-artifacts-key-is-named.md#Context": 314d896d966f45c8
  "scenarios/an-unknown-artifacts-key-is-named.md#Edge Cases": c43407c4fe27b362
  "scenarios/an-unknown-artifacts-key-is-named.md#Open Questions": 9fc5979d590cdb97
  "scenarios/an-unknown-artifacts-key-is-named.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/project-files-are-measured.md": 02e75f92514f2bbf
  "scenarios/project-files-are-measured.md#Behavior": a3b4b053ac3d44ba
  "scenarios/project-files-are-measured.md#Context": cbc5fe3cc699a08e
  "scenarios/project-files-are-measured.md#Edge Cases": 0a6a77fef2a53d30
  "scenarios/project-files-are-measured.md#Open Questions": 9fc5979d590cdb97
  "scenarios/project-files-are-measured.md#Project-files-are-measured": c48db1929479e496
  "scenarios/project-files-are-measured.md#Resolved Questions": b5f7b98fb3491576
  "spec.md": 80ea7cb755a9f220
  "spec.md#063 — Oversized artifacts warn with a fix": b6e79cfe1883b154
  "spec.md#A waiver re-fires on growth": 8738b6a8383d3867
  "spec.md#Acceptance Criteria": c1fb06d0e330cb2f
  "spec.md#Applicable Rules": 9ddf6d1eedb14e70
  "spec.md#Edge Cases": 896e8d80f8770c56
  "spec.md#Motivation": ab3083b8692a53a5
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Out of scope": 7be03834cc5f7841
  "spec.md#Plans stop regrowing": e7eef31b07a71b27
  "spec.md#Resolved Questions": 480f90bd9c7b4911
  "spec.md#The check": eb21b84267af5b90
  "spec.md#The warning names a fix": 73c6f67a1d451f68
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#The result is bounded to one read"}
  BE-ERR-002: {verdict: addressed, cite: "data-model.md#The invalid-threshold error"}
  BE-ERR-004: {verdict: addressed, cite: "data-model.md#The invalid-threshold error"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#Subjects, absence, and readability"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Subjects, absence, and readability"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#`/analyze`: the `artifact-size` family and the decided rule"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#The result is bounded to one read"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#A standalone primitive, called by three commands"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-CONST-004: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Documentation"}
  CFG-ENV-005: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  CFG-ENV-007: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-ENV-008: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 4
  deferred: 0
  waived: 2
  undispositioned: 0
decisions:
  - key: plan-consistency — Affected Files lists `framework/bootstrap/govern.md` as Modify, while Documentation records that 049's AC14 made it a stub.
    outcome: waived
    reason: Documentation states the file's current state; the row names a file the work touched before 049 made it a stub, and editing it changes no claim the plan makes about the design
    decided-at: 2026-12-04T16:14:35Z
    decided-by: rule
  - key: grounding — §Size is the file's length on disk states as fact that the file's length is 'the number of bytes an agent's reader receives' with no citation or assumption marker (the spec's Resolved Questions measure only two reads that disagree).
    outcome: waived
    reason: the sentence is the definition the spec adopts in its 'Bytes, not tokens' bullet, which cites its source; no requirement or behavior depends on it beyond that definition, and the run's two earlier readers judged the section grounded
    decided-at: 2026-12-04T16:20:06Z
    decided-by: rule
---

# Analysis — 063-oversized-artifacts-warn-with-a-fix

## Summary

0 hard-fail, 0 blocking, 2 advisory; not blocking. 4 unexamined target(s). Dispositions: 4 fixed, 0 deferred, 2 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- plan-consistency — Affected Files lists `framework/bootstrap/govern.md` as Modify, while Documentation records that 049's AC14 made it a stub. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **waived**: Documentation states the file's current state; the row names a file the work touched before 049 made it a stub, and editing it changes no claim the plan makes about the design (decided by the rule)
- grounding — §Size is the file's length on disk states as fact that the file's length is 'the number of bytes an agent's reader receives' with no citation or assumption marker (the spec's Resolved Questions measure only two reads that disagree). — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **waived**: the sentence is the definition the spec adopts in its 'Bytes, not tokens' bullet, which cites its source; no requirement or behavior depends on it beyond that definition, and the run's two earlier readers judged the section grounded (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- root-absent: 4

## Fixed in this run

- grounding — Out of scope, 'Moving existing spec content into a scenario': the claim that /amend records only new input and that its scenario route appends an implement task cited nothing; it now cites `framework/commands/amend.md`, Record the input. — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — **fixed** (decided by the rule)
- grounding — Motivation: the adopter's 2,200-line plan.md named no source; it now names the adopter's report groomed from the inbox on 2026-10-04. — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — **fixed** (decided by the rule)
- grounding — Cross-spec impact, 075: the claim about the shipped hook's comments named no file; it now names `framework/bootstrap/hooks/ductus-pre-commit`, whose comments on steps 3 and 4 now say what the bullet claims. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **fixed** (decided by the rule)
- grounding — Cross-spec impact, 075: the claim about what 075's plan said named no section; it now cites §The shipped hook refuses growth past the limit. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **fixed** (decided by the rule)

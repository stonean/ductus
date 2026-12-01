---
spec: 063-oversized-artifacts-warn-with-a-fix
last-run: 2026-12-01T22:45:55Z
analyzed-against: ab7cad383403168194056094dd7c35dafc15508b
hard-fail: 0
blocking-findings: 0
advisory: 11
unexamined: 4
analyzed-digest:
  data-model.md: 7c103e1501440ed8205059a4c7fda785267ae75bd112d9f0cb542fd7671d88dd
  plan.md: b7cdb863e511ae6a8219d9c72fd141c70b6980c7e80d6b825a36cf959b6959fb
  review.md: 7e2c022ee70276026482bcc6d734da0b30a64ad5bd5df612bbddd1cd4a48043b
  scenarios/a-plan-trim-does-not-reopen-a-done-spec.md: 3e72d48e1cd56e507b7bbe178718a1e1b012ea22de0e33feda92ba7f6a510d19
  scenarios/an-invalid-threshold-fails-fast.md: 5945eec14f64769ce85570033863a2f209ed8784a7fd1f00d0e9d7b647cd9112
  scenarios/an-unknown-artifacts-key-is-named.md: 912ce563e772f628884c9096a8fafb00526379e935c99f40d7ca96090d986e1a
  scenarios/project-files-are-measured.md: 1489b895d0acca23b17fbdb85c25973d9b80809adde3135e5c7ae81593c4b69d
  spec.md: 0ba7a6508b151f9be71fa5b820cf0e7de93fb173922d4db4e1fdb7122febe0d0
  tasks.md: d131e207c3aa85ef6b1b69a4abc1fe21a1889e43daa1073e28938e048d83539a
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
  security-backend.md: c9d90cf6bfa6e4f5492e6d1a49e073fbee467ba08c7788bf6c7224ae8bd5d411
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#063 — Oversized artifacts warn with a fix Data Model": 9528bc4e673db00a
  "data-model.md#Configuration": c59a8dc4205a563c
  "data-model.md#The `artifact-size` finding": 083738b74fe22ca5
  "data-model.md#The decided rule": ceae6ffff20d4d0d
  "data-model.md#The invalid-threshold error": 69e5714c09fb5bf4
  "data-model.md#The project half (`SizeProjectHalf`), present with `project-files`": 74fe461c23603b95
  "data-model.md#The spec half (`SizeSpecHalf`), present with `feature`": e1161d2b2193713b
  "data-model.md#`ArtifactFix`": 6f05bfd6c8bb19d9
  "data-model.md#`CheckArtifactSizeArgs`": 64a832775e23f09e
  "data-model.md#`CheckArtifactSizeResult`": 976ed0a5dfab0c11
  "data-model.md#`DecisionsState`": 0d0d13b5919b39a2
  "data-model.md#`OversizedArtifact`": d75068f741733280
  "data-model.md#`ReadSizeThreshold`": fc116d7a32c7f7c9
  "plan.md": e3b0c44298fc1c14
  "plan.md#063 — Oversized artifacts warn with a fix Plan": aaced8205a3676f9
  "plan.md#A standalone primitive, called by three commands": 7f34225660951939
  "plan.md#Affected Files": 8566b62b30d2b0ae
  "plan.md#Cross-spec impact": 86955282c18d5812
  "plan.md#Data Model": e84eb324e4174e93
  "plan.md#Documentation": e188fed1a5080baa
  "plan.md#Overview": b12334947b1b9493
  "plan.md#Read-page count and the reporting line": 3d940404ba529bf3
  "plan.md#Registration": b4bcc72d2a1ec767
  "plan.md#Size is the file's length on disk": 4428b5f2570d39bb
  "plan.md#Subjects, absence, and readability": 6fbc6d74855bc99b
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The fixes, and their effect on a `done` spec": 0f78bbe068b50904
  "plan.md#The rendered warning": 8140c00a87f5a2bc
  "plan.md#The result is bounded to one read": cccee87dc745a410
  "plan.md#The threshold: `[artifacts] read-size-bytes`": 769a75fcc85d6e40
  "plan.md#Trade-offs": 08b43dbf139c4576
  "plan.md#Without the MCP server": d9088a1364ca68f8
  "plan.md#`/analyze`: the `artifact-size` family and the decided rule": 02d585decf533b41
  "plan.md#`/clarify` and `/plan`: a warning, never a gate": cf0bb84985e1db84
  "plan.md#`/plan` stops placing code in plans": d01a79ab7a23610e
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md": 6e8549b67b7a8641
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#A-plan-trim-does-not-reopen-a-done-spec": 606d6d9d41c0d0bc
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Behavior": 7597a68c5b75b235
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Context": 5d9988dba9e2ae33
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Edge Cases": fcdaace62461826a
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-plan-trim-does-not-reopen-a-done-spec.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/an-invalid-threshold-fails-fast.md": 579d908e50c0138f
  "scenarios/an-invalid-threshold-fails-fast.md#An-invalid-threshold-fails-fast": 4ba59f1aa34aecc2
  "scenarios/an-invalid-threshold-fails-fast.md#Behavior": 39bc1e47cb678f3a
  "scenarios/an-invalid-threshold-fails-fast.md#Context": 1465967bf72da3a0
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
  "scenarios/project-files-are-measured.md#Edge Cases": 82e2e16418093533
  "scenarios/project-files-are-measured.md#Open Questions": 9fc5979d590cdb97
  "scenarios/project-files-are-measured.md#Project-files-are-measured": c48db1929479e496
  "scenarios/project-files-are-measured.md#Resolved Questions": b5f7b98fb3491576
  "spec.md": 808414542fb6471d
  "spec.md#063 — Oversized artifacts warn with a fix": b6e79cfe1883b154
  "spec.md#A waiver re-fires on growth": 8738b6a8383d3867
  "spec.md#Acceptance Criteria": 61d12166a636bc40
  "spec.md#Applicable Rules": 9ddf6d1eedb14e70
  "spec.md#Edge Cases": 896e8d80f8770c56
  "spec.md#Motivation": 8d22ade5dc34c081
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Out of scope": be0fef8e581f5535
  "spec.md#Plans stop regrowing": e7eef31b07a71b27
  "spec.md#Resolved Questions": 480f90bd9c7b4911
  "spec.md#The check": 2d0d47c6a2788236
  "spec.md#The warning names a fix": 73c6f67a1d451f68
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  BE-ERR-002: {verdict: addressed, cite: "data-model.md#The invalid-threshold error"}
  BE-ERR-004: {verdict: addressed, cite: "data-model.md#The invalid-threshold error"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#Subjects, absence, and readability"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Subjects, absence, and readability"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#`/analyze`: the `artifact-size` family and the decided rule"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#The result is bounded to one read"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-CONST-004: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Documentation"}
  CFG-ENV-005: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#The threshold: `[artifacts] read-size-bytes`"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "plan.md#Subjects, absence, and readability"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 11
  undispositioned: 0
decisions:
  - key: grounding — spec.md says an adopter's 2,200-line plan.md was never read in full, citing no source
    outcome: waived
    reason: motivation that cannot be cited without naming another project, which AGENTS.md forbids; the threshold rests on the 2026-09-28 and 2026-10-04 measurements the spec does cite
    decided-at: 2026-10-04T18:18:21Z
    decided-by: andy@stone.dev
  - key: grounding — Cross-spec impact states spec 081 retired Family 19 and review staleness with no link or citation
    outcome: waived
    reason: Historical aside explaining why 058 owes no review; it asserts no contract this spec depends on, and adding a link would create a dependencies edge for a citation
    decided-at: 2026-11-14T00:36:06Z
    decided-by: rule
  - key: grounding — New 075 bullet states that the shipped hook's comments call steps 3 and 4 read-only and that check-corpus-links writes a list file in .ductus/results/ since 080, naming no file or symbol
    outcome: waived
    reason: "advisory: the bullet records why the hooks' comments stay, and the facts it rests on are cited in the same plan's 'The result is bounded to one read' (bounded_lists::place, .ductus/results/) and in 075's plan, which names the hook's placement comment; adding the file-and-symbol citation here is what this waiver gives up, since editing plan.md now would change a design subject all 310 rule verdicts were judged against"
    decided-at: 2026-11-14T02:02:39Z
    decided-by: rule
  - key: "grounding — The check, Subjects: 'Their write primitives regenerate each whole on every run' is stated as fact about review.md and analysis.md writers with no primitive named or cited."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:45:55Z
    decided-by: rule
  - key: "grounding — The warning names a fix: 'No command splits a spec' is a claim about the current command set with no command or file cited."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:45:55Z
    decided-by: rule
  - key: "grounding — Out of scope: '/amend records only new input, and its scenario route appends an implement task for behavior that is already built' is a claim about /amend's behavior with no source cited."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:45:55Z
    decided-by: rule
  - key: "grounding — Registration: 'Exec matches no stored decision, so, as with prune-plan, a decided subject is counted live there' states how the exec walker behaves with no file or symbol cited."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:45:55Z
    decided-by: rule
  - key: "grounding — Cross-spec impact: 'Family 19's sweep exemption would not have excused it, since it counted a token pair only across files whose whole diff is a substitution' describes a retired check's behavior with no citation."
    outcome: waived
    reason: "advisory and no chore: a retired check's behavior, recorded where the decision it supported was made; the commits that retired it keep it, and no behavior rests on it"
    decided-at: 2026-12-01T22:45:55Z
    decided-by: rule
  - key: "grounding — Cross-spec impact (075): 'its plan said the staged size check only reads' quotes another plan with no section cited."
    outcome: waived
    reason: "advisory and no chore: it quotes 075's plan without naming the section, and finding it needs a read of 075's plan, outside this spec's subjects; no behavior rests on it"
    decided-at: 2026-12-01T22:45:55Z
    decided-by: rule
  - key: "grounding — Cross-spec impact: '022's primitive library is described as an initial set, not a complete one' is uncited."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:45:55Z
    decided-by: rule
  - key: "grounding — The fixes, and their effect: '/analyze's disposition rule already applies it to an advisory finding that is no chore at its fix-and-route step' names no step or reference section."
    outcome: waived
    reason: "advisory: the step is named by its own name, fix-and-route, which is how step 19 of framework/commands/analyze.md names itself, so a reader resolves it; no behavior rests on it"
    decided-at: 2026-12-01T22:45:55Z
    decided-by: rule
---

# Analysis — 063-oversized-artifacts-warn-with-a-fix

## Summary

0 hard-fail, 0 blocking, 11 advisory; not blocking. 4 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 11 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — The check, Subjects: 'Their write primitives regenerate each whole on every run' is stated as fact about review.md and analysis.md writers with no primitive named or cited. — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Motivation: 'An adopter's 2,200-line plan.md was therefore never read in full by that read' is an uncited, unhedged claim about an adopter's file and what the read did. — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — **waived**: motivation that cannot be cited without naming another project, which AGENTS.md forbids; the threshold rests on the 2026-09-28 and 2026-10-04 measurements the spec does cite
- grounding — The warning names a fix: 'No command splits a spec' is a claim about the current command set with no command or file cited. — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Out of scope: '/amend records only new input, and its scenario route appends an implement task for behavior that is already built' is a claim about /amend's behavior with no source cited. — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Registration: 'Exec matches no stored decision, so, as with prune-plan, a decided subject is counted live there' states how the exec walker behaves with no file or symbol cited. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Cross-spec impact: 'Family 19's sweep exemption would not have excused it, since it counted a token pair only across files whose whole diff is a substitution' describes a retired check's behavior with no citation. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **waived**: advisory and no chore: a retired check's behavior, recorded where the decision it supported was made; the commits that retired it keep it, and no behavior rests on it (decided by the rule)
- grounding — Cross-spec impact: 'spec 081 retired Family 19 and review staleness' is an uncited claim about another spec's effect. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **waived**: Historical aside explaining why 058 owes no review; it asserts no contract this spec depends on, and adding a link would create a dependencies edge for a citation (decided by the rule)
- grounding — Cross-spec impact (075): 'The shipped hook's comments call steps 3 and 4 read-only in that sense' and 'as it has for check-corpus-links since 080 bounded it' cite no hook file or symbol. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **waived**: advisory: the bullet records why the hooks' comments stay, and the facts it rests on are cited in the same plan's 'The result is bounded to one read' (bounded_lists::place, .ductus/results/) and in 075's plan, which names the hook's placement comment; adding the file-and-symbol citation here is what this waiver gives up, since editing plan.md now would change a design subject all 310 rule verdicts were judged against (decided by the rule)
- grounding — Cross-spec impact (075): 'its plan said the staged size check only reads' quotes another plan with no section cited. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **waived**: advisory and no chore: it quotes 075's plan without naming the section, and finding it needs a read of 075's plan, outside this spec's subjects; no behavior rests on it (decided by the rule)
- grounding — Cross-spec impact: '022's primitive library is described as an initial set, not a complete one' is uncited. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — The fixes, and their effect: '/analyze's disposition rule already applies it to an advisory finding that is no chore at its fix-and-route step' names no step or reference section. — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **waived**: advisory: the step is named by its own name, fix-and-route, which is how step 19 of framework/commands/analyze.md names itself, so a reader resolves it; no behavior rests on it (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- root-absent: 4

## Fixed in this run

*None.*

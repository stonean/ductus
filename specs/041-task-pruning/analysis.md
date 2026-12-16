---
spec: 041-task-pruning
last-run: 2026-12-16T16:43:33Z
analyzed-against: 18732df9fddca1bd8fa1547fd8c1773e0242d77d
hard-fail: 0
blocking-findings: 0
advisory: 3
unexamined: 30
analyzed-digest:
  data-model.md: 3a1219c98ed559ae187825923b8b89014c81b7510f14ae258c8432a3f1769d6f
  plan.md: acbc0b99856369e602449fb11498d4f17748dec61df50e88a2e9982138a6c44b
  review.md: 52991bc0ee381d9d9aa39cd321e0a3fbadf16433905c053d425157977f76df4e
  scenarios/a-plan-edit-does-not-reopen-a-done-spec.md: 24af928b2434d298b9d3b1e9fe389193e4488a61ce1af643ac3bfb4094e7ac72
  scenarios/a-pruned-task-number-is-never-reissued.md: c4f65d8a48b0157b89fa5d998ecd37e228ad684f07bf34b869c6af9274b7d7e8
  scenarios/a-suffixed-task-number-is-a-task.md: ffaec981a74fea1fea401b5abeae53d6c4f048269ff16d89447589dbff47df02
  scenarios/an-open-fenced-block-or-comment-is-not-examined.md: 4f9252380ba21bb4bd80e3f0ca308a75cc3fe001b7f688ecae7d1a84f08a00c5
  scenarios/plan-records-the-design-as-it-stands.md: ee5529204b2bf8ef81ef9887ceac47a0494d97ac06510e8c038484ea45f1d096
  scenarios/prune-all-walks-every-spec.md: cf3a0fea6a054194b629cc0fa7e81251eeadddf73c39952608790444209f7712
  scenarios/prune-reduces-the-spec-directory.md: 014a08c08d7859158a44ae47e5688f30694a4eecc38c27640aa0082981f925dc
  scenarios/prune-walks-the-project-files.md: 30bc1da9f4e64632b33648906f36c58ad07cd4e8773bc13d9d7efd5d8f88b1ef
  spec.md: 9878056d42406ec62bdc268de09b49d3042092789f95bb2c89891503e7a6563d
  tasks.md: 0d358f994558ca2a6e2e83c7d2515bf2f355e7967fbaffd4d8ca59fd3b6de922
unexamined-by-reason:
  anchor-target-unjudgeable: 3
  never-existed: 6
  not-a-live-claim: 2
  root-absent: 16
  ships-to-adopter: 3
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
  "data-model.md#041 — Spec Directory Pruning Data Model": fd1cebeeeba17546
  "data-model.md#Catalog identifiers and the literal search": b02b441fb1576761
  "data-model.md#Classification": af483f413dc032c6
  "data-model.md#Finding": f1b3ed1f7cdd3d36
  "data-model.md#Notes": 709ab2586c54a5ba
  "data-model.md#Operational errors": 0b88f79264a654d2
  "data-model.md#Primitive request/response schema": 1499c976167cdbff
  "data-model.md#Reduction modes": 5878aee936b44785
  "data-model.md#Request/response schema": a94157e9d7651ceb
  "data-model.md#Segmentation": 19edd44ea22b21d2
  "data-model.md#The `next-task:` counter": 9e45845e0f070fe9
  "data-model.md#The move": dabe9e2ad40b1af9
  "data-model.md#The write guard": 182c8753ee16ae2e
  "data-model.md#Walking every spec": b33b9fe591e4845a
  "data-model.md#`prune-plan`": 4cb2701d78b2f374
  "data-model.md#`prune-project`": d2d72dd587421673
  "data-model.md#`prune-review`": 63f435f19dec484e
  "data-model.md#`prune-tasks` — reduce a feature's `tasks.md`": 27e5c88bc62897a9
  "data-model.md#keep-pending (default)": 899238a182a261ce
  "data-model.md#reset (`--reset`)": 8fff81984aeda38f
  "plan.md": e3b0c44298fc1c14
  "plan.md#041 — Spec Directory Pruning Plan": 583c542e41850431
  "plan.md#A pruned task number is never reissued": 5cf8fda6a1914155
  "plan.md#A suffixed task number is a task": 3c139dd8f08ad9e8
  "plan.md#Affected Files": 3878e4ea1348087f
  "plan.md#An apply refuses a file that changed since it read it": 04a0450fbe372b7d
  "plan.md#Command layer — judgment, moves, and confirmation": ca3a4f4f2d78f6d3
  "plan.md#Constitution, templates and docs": bf0c1b75d2c090f8
  "plan.md#Cross-spec impact": d7154122467f6ca8
  "plan.md#Error taxonomy": 6f11007cb63a324d
  "plan.md#One finding key serves the advisory and prune": 7ae64a45e7a5d02c
  "plan.md#One primitive, two modes, an `apply` flag": 56bfb5bbab756929
  "plan.md#Overview": 8bd914643c5a8fe4
  "plan.md#Reuse the `tasks.md` parser — no new grammar": 415485a834ae5037
  "plan.md#Runtime wiring (fully-wired primitives)": 1f856d8df7320a03
  "plan.md#Segmentation → classification → rebuild": a21980a638ac8fc9
  "plan.md#Status gate for `--reset`": f10f1b7cea14e04b
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The design record is the plan template's `##` headings": 7d70258d545dd706
  "plan.md#The reopen trigger is computed from the diff": 5f9d8524abc3a08b
  "plan.md#Title and slug": c6bb17241b62f1d1
  "plan.md#Trade-offs": 0015e26b7296cccf
  "plan.md#`--all` repeats a one-spec reduction per spec": 226c5d16e930654e
  "plan.md#`/{project}:analyze` reports every section outside the record": 1c73da1d9365610d
  "plan.md#`prune-plan` — fence-aware sections, digest-guarded removal": a88f5552963ac63c
  "plan.md#`prune-project` — the four project files": beec49780a8d8dc5
  "plan.md#keep-pending vs reset output": 8237749de4c67199
  "scenarios/a-plan-edit-does-not-reopen-a-done-spec.md": 61a8884650d66815
  "scenarios/a-plan-edit-does-not-reopen-a-done-spec.md#A Plan Edit Does Not Reopen a Done Spec": cb75c880e6e0ff70
  "scenarios/a-plan-edit-does-not-reopen-a-done-spec.md#Behavior": ff4b192c17c15dc1
  "scenarios/a-plan-edit-does-not-reopen-a-done-spec.md#Context": 41880a622b22060a
  "scenarios/a-plan-edit-does-not-reopen-a-done-spec.md#Edge Cases": 75bac0def040d169
  "scenarios/a-plan-edit-does-not-reopen-a-done-spec.md#Open Questions": 35737a7fd1b7cc55
  "scenarios/a-plan-edit-does-not-reopen-a-done-spec.md#Resolved Questions": 87d58b76bf34d2a0
  "scenarios/a-pruned-task-number-is-never-reissued.md": 50d3794a575f214e
  "scenarios/a-pruned-task-number-is-never-reissued.md#A-pruned-task-number-is-never-reissued": 3a2e6d3726a20a35
  "scenarios/a-pruned-task-number-is-never-reissued.md#Behavior": 5d819a0ee9ed8008
  "scenarios/a-pruned-task-number-is-never-reissued.md#Context": 3293cfcfdf62c40f
  "scenarios/a-pruned-task-number-is-never-reissued.md#Edge Cases": 311139f454c10548
  "scenarios/a-pruned-task-number-is-never-reissued.md#Open Questions": 20edda8881516e4e
  "scenarios/a-pruned-task-number-is-never-reissued.md#Resolved Questions": 5bb05b7bd93ff5fb
  "scenarios/a-suffixed-task-number-is-a-task.md": 50d3794a575f214e
  "scenarios/a-suffixed-task-number-is-a-task.md#A-suffixed-task-number-is-a-task": 415ce9696f236602
  "scenarios/a-suffixed-task-number-is-a-task.md#Behavior": 176820c28ab8e01d
  "scenarios/a-suffixed-task-number-is-a-task.md#Context": d3cbb482ec0ee526
  "scenarios/a-suffixed-task-number-is-a-task.md#Edge Cases": 3fdc10e6b0974b47
  "scenarios/a-suffixed-task-number-is-a-task.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-suffixed-task-number-is-a-task.md#Resolved Questions": 78d914f4cbab33d8
  "scenarios/an-open-fenced-block-or-comment-is-not-examined.md": 579d908e50c0138f
  "scenarios/an-open-fenced-block-or-comment-is-not-examined.md#An-open-fenced-block-or-comment-is-not-examined": 7156aeeac6516b80
  "scenarios/an-open-fenced-block-or-comment-is-not-examined.md#Behavior": 78e854e5acfa3a9f
  "scenarios/an-open-fenced-block-or-comment-is-not-examined.md#Context": 2d87b8bc349d16b2
  "scenarios/an-open-fenced-block-or-comment-is-not-examined.md#Edge Cases": a708d3974bba19b1
  "scenarios/an-open-fenced-block-or-comment-is-not-examined.md#Open Questions": 9fc5979d590cdb97
  "scenarios/an-open-fenced-block-or-comment-is-not-examined.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/plan-records-the-design-as-it-stands.md": 61a8884650d66815
  "scenarios/plan-records-the-design-as-it-stands.md#Behavior": a064126d37230f84
  "scenarios/plan-records-the-design-as-it-stands.md#Context": 740e3bba5ba6d131
  "scenarios/plan-records-the-design-as-it-stands.md#Edge Cases": 6d0733ae5013b53a
  "scenarios/plan-records-the-design-as-it-stands.md#Open Questions": 20edda8881516e4e
  "scenarios/plan-records-the-design-as-it-stands.md#Plan-records-the-design-as-it-stands": 187f47c3328dd400
  "scenarios/plan-records-the-design-as-it-stands.md#Resolved Questions": db57ab7ada62e62d
  "scenarios/plan-records-the-design-as-it-stands.md#What this does not do": ad61ca1ac8173040
  "scenarios/prune-all-walks-every-spec.md": 50d3794a575f214e
  "scenarios/prune-all-walks-every-spec.md#Behavior": bb67fb3b08ed3d6f
  "scenarios/prune-all-walks-every-spec.md#Context": c84801791ea49023
  "scenarios/prune-all-walks-every-spec.md#Edge Cases": b4661c6a191bc6f3
  "scenarios/prune-all-walks-every-spec.md#Open Questions": 20edda8881516e4e
  "scenarios/prune-all-walks-every-spec.md#Prune-all-walks-every-spec": b0580d83fb257ca5
  "scenarios/prune-all-walks-every-spec.md#Resolved Questions": 1fc88b9622c0ea0c
  "scenarios/prune-all-walks-every-spec.md#What this does not do": 0595c9f9cd104434
  "scenarios/prune-reduces-the-spec-directory.md": 50d3794a575f214e
  "scenarios/prune-reduces-the-spec-directory.md#Behavior": 3ecdcce6fabf4f7c
  "scenarios/prune-reduces-the-spec-directory.md#Context": 43f5ddcccd2a566d
  "scenarios/prune-reduces-the-spec-directory.md#Edge Cases": d186c6f3216aff18
  "scenarios/prune-reduces-the-spec-directory.md#Open Questions": 20edda8881516e4e
  "scenarios/prune-reduces-the-spec-directory.md#Prune-reduces-the-spec-directory": 8563938521d152c7
  "scenarios/prune-reduces-the-spec-directory.md#Resolved Questions": d2f38c24eac892a6
  "scenarios/prune-reduces-the-spec-directory.md#What this does not do": 7cbec6fa22573e17
  "scenarios/prune-walks-the-project-files.md": 50d3794a575f214e
  "scenarios/prune-walks-the-project-files.md#Behavior": 656cdfa8672e565e
  "scenarios/prune-walks-the-project-files.md#Context": f99621bd20330637
  "scenarios/prune-walks-the-project-files.md#Edge Cases": ebd27ea125f7a3ce
  "scenarios/prune-walks-the-project-files.md#Open Questions": 9fc5979d590cdb97
  "scenarios/prune-walks-the-project-files.md#Prune-walks-the-project-files": d9d397879273f64b
  "scenarios/prune-walks-the-project-files.md#Resolved Questions": b5f7b98fb3491576
  "spec.md": e18bd8531aad0a56
  "spec.md#041 — Spec Directory Pruning": 6b1920ddcfb89af7
  "spec.md#Acceptance Criteria": 4edf11e8c72c2a3c
  "spec.md#Applicable Rules": 05a0a62eeaac5873
  "spec.md#Behavior": 34772fad81170cae
  "spec.md#Edge Cases": 48305e15167062e9
  "spec.md#Framework consistency — each artifact by its durability class": bf94d4e7ecf7e705
  "spec.md#Motivation": 45cb49cbc9980214
  "spec.md#Open Questions": d7c951591c2b93fe
  "spec.md#Resolved Questions": 447d1b7a6ff82319
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#A pruned task number is never reissued"}
  BE-ERR-002: {verdict: waived, reason: "041's primitives return their errors through the runtime's surface, which 022's departure from this rule decides: no error the runtime returns carries a correlation ID, and no MCP tool error a stable code, its response correlated by the request's JSON-RPC `id`. Each error 041 adds keeps a stable kebab code and a message, as its plan's Error taxonomy states (the agent's recommendation, adopted by the operator, 2026-12-16).", decided-by: "andy@stone.dev", decided-at: "2026-12-16T16:41:12Z"}
  BE-ERR-004: {verdict: addressed, cite: "plan.md#Error taxonomy"}
  BE-INPUT-001: {verdict: addressed, cite: "data-model.md#`prune-review`"}
  BE-INPUT-002: {verdict: addressed, cite: "data-model.md#`prune-review`"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Error taxonomy"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#Error taxonomy"}
  BE-LOCK-001: {verdict: addressed, cite: "plan.md#An apply refuses a file that changed since it read it"}
  BE-LOCK-002: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "data-model.md#`prune-review`"}
  BE-RACE-001: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-RACE-003: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-TIMEOUT-001: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-TXN-002: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-TXN-004: {verdict: addressed, cite: "data-model.md#The write guard"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "scenarios/an-open-fenced-block-or-comment-is-not-examined.md#Behavior"}
  QUAL-DELEG-001: {verdict: addressed, cite: "scenarios/a-suffixed-task-number-is-a-task.md#Behavior"}
  QUAL-GROUND-001: {verdict: addressed, cite: "plan.md#The design record is the plan template's `##` headings"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#Affected Files"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 6
  deferred: 0
  waived: 3
  undispositioned: 0
decisions:
  - key: "grounding — §`prune-plan` — fence-aware sections states \"this repository's 60 plans hold 7 `##` heading lines inside fenced blocks, across 010, 026 and 027\" as fact, with no command, query or method for the count"
    outcome: waived
    reason: 041's `plan.md` is unchanged since its analysis of 2026-12-05 (analyzed against 92953203b), whose step-15 reading raised no grounding finding on it; this run re-analyzes 041 for one sentence of its data model, which 083's review corrected. The claim records a measurement or a dependency fact with the decision it supports, so grounding it means re-deriving it at a tree it was not taken at, which is no mechanical edit and changes no requirement.
    decided-at: 2026-12-05T18:35:01Z
    decided-by: rule
  - key: grounding — §`prune-plan` — fence-aware sections states that none of those lines sits inside a real HTML comment and that 058's plan mentions `<!-- Rules:` in code font ahead of its last three sections, citing no scan or command
    outcome: waived
    reason: 041's `plan.md` is unchanged since its analysis of 2026-12-05 (analyzed against 92953203b), whose step-15 reading raised no grounding finding on it; this run re-analyzes 041 for one sentence of its data model, which 083's review corrected. The claim records a measurement or a dependency fact with the decision it supports, so grounding it means re-deriving it at a tree it was not taken at, which is no mechanical edit and changes no requirement.
    decided-at: 2026-12-05T18:35:01Z
    decided-by: rule
  - key: grounding — §`--all` repeats a one-spec reduction per spec states 842 task sections and 161,841 bytes over 60 specs, and 15,373 bytes for the compact lines, with no command or method behind the counts
    outcome: waived
    reason: 041's `plan.md` is unchanged since its analysis of 2026-12-05 (analyzed against 92953203b), whose step-15 reading raised no grounding finding on it; this run re-analyzes 041 for one sentence of its data model, which 083's review corrected. The claim records a measurement or a dependency fact with the decision it supports, so grounding it means re-deriving it at a tree it was not taken at, which is no mechanical edit and changes no requirement.
    decided-at: 2026-12-05T18:35:01Z
    decided-by: rule
---

# Analysis — 041-task-pruning

## Summary

0 hard-fail, 0 blocking, 3 advisory; not blocking. 30 unexamined target(s). Dispositions: 6 fixed, 0 deferred, 3 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — §`prune-plan` — fence-aware sections: the claim that this repository's 60 plans hold 7 `##` heading lines inside fenced blocks, across 010, 026 and 027, and that none sits inside a real HTML comment, is stated as fact with no command or query that produced it. — `specs/041-task-pruning/plan.md` — **waived**: 041's `plan.md` is unchanged since its analysis of 2026-12-05 (analyzed against 92953203b), whose step-15 reading raised no grounding finding on it; this run re-analyzes 041 for one sentence of its data model, which 083's review corrected. The claim records a measurement or a dependency fact with the decision it supports, so grounding it means re-deriving it at a tree it was not taken at, which is no mechanical edit and changes no requirement. (decided by the rule)
- grounding — §`prune-plan` — fence-aware sections: that none of the fenced `##` lines sits inside a real HTML comment, and that 058's plan mentions `<!-- Rules:` in code font, are stated with no scan or command — `specs/041-task-pruning/plan.md` — **waived**: 041's `plan.md` is unchanged since its analysis of 2026-12-05 (analyzed against 92953203b), whose step-15 reading raised no grounding finding on it; this run re-analyzes 041 for one sentence of its data model, which 083's review corrected. The claim records a measurement or a dependency fact with the decision it supports, so grounding it means re-deriving it at a tree it was not taken at, which is no mechanical edit and changes no requirement. (decided by the rule)
- grounding — §`--all` repeats a one-spec reduction per spec: the figures 842 task sections, 161,841 bytes and 15,373 bytes over this repository's 60 specs carry no command or method that re-derives them. — `specs/041-task-pruning/plan.md` — **waived**: 041's `plan.md` is unchanged since its analysis of 2026-12-05 (analyzed against 92953203b), whose step-15 reading raised no grounding finding on it; this run re-analyzes 041 for one sentence of its data model, which 083's review corrected. The claim records a measurement or a dependency fact with the decision it supports, so grounding it means re-deriving it at a tree it was not taken at, which is no mechanical edit and changes no requirement. (decided by the rule)

## Deferred to other specs

*None.*

## Waived rules

- BE-ERR-002 (MUST) — 041's primitives return their errors through the runtime's surface, which 022's departure from this rule decides: no error the runtime returns carries a correlation ID, and no MCP tool error a stable code, its response correlated by the request's JSON-RPC `id`. Each error 041 adds keeps a stable kebab code and a message, as its plan's Error taxonomy states (the agent's recommendation, adopted by the operator, 2026-12-16). — decided by `andy@stone.dev` at `2026-12-16T16:41:12Z`

## Contradictions

*None.*

## Unexamined targets

- anchor-target-unjudgeable: 3
- never-existed: 6
- not-a-live-claim: 2
- root-absent: 16
- ships-to-adopter: 3

## Fixed in this run

- plan-consistency — Technical Decision 'Segmentation → classification → rebuild' states the three passes and the classification but gives no reason for the design. — `specs/041-task-pruning/plan.md` — **fixed**
- plan-consistency — Technical Decision 'A suffixed task number is a task' states the grammar and which primitives read through it but gives no reason for accepting one lowercase suffix letter. — `specs/041-task-pruning/plan.md` — **fixed**
- plan-consistency — 'keep-pending vs reset output' and Trade-offs ('A phase container keep-pending empties is dropped') remove an emptied `## …` phase container, but spec Edge Cases 'Sections with no checkboxes' says structural blocks carrying no checkbox are always preserved. — `specs/041-task-pruning/plan.md` — **fixed**
- plan-consistency — The Command layer's write surface omits `review.md`, which the spec's Behavior says prune writes through `prune-review` — `specs/041-task-pruning/plan.md` — **fixed**
- rule-assessment — BE-ERR-002: 041's primitives return errors through the runtime's MCP surface, which carries no correlation ID and no stable MCP error code (022's departure), while the stored verdict recorded the rule addressed at plan.md#Error taxonomy — `specs/041-task-pruning/spec.md` — **fixed**
- anchor — spec.md's Edge Cases cited `data-model.md §keep-pending`, which resolves to no anchor — `specs/041-task-pruning/spec.md` — **fixed** (decided by the rule)

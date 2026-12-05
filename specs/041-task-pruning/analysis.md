---
spec: 041-task-pruning
last-run: 2026-12-05T00:55:17Z
analyzed-against: a9cc0b77cd53faae8fb320e56c4366e3492e189a
hard-fail: 0
blocking-findings: 0
advisory: 3
unexamined: 30
analyzed-digest:
  data-model.md: d0e548b46947c0b1b1d0d47dca1afda37034c15324d3ac6b816a47e64043d8a8
  plan.md: 79bad7b0a3bcb77a0e5e4d195fe6e983bc3f81ace1ca5bf331d5f03d26e00ad5
  review.md: 892e1d31c349d78fbb421ba3dde715276ef9a542a3da0490b45b6381a2c7adda
  scenarios/a-plan-edit-does-not-reopen-a-done-spec.md: 24af928b2434d298b9d3b1e9fe389193e4488a61ce1af643ac3bfb4094e7ac72
  scenarios/a-pruned-task-number-is-never-reissued.md: 7d97f1b790d2b12d3b1630cc78f24eac2aff167c9ab932b436964f0f50205d06
  scenarios/a-suffixed-task-number-is-a-task.md: 1e9ba09f8f209040b965e43d0276f8037baa46c811c0ea60b811738f7a6b5181
  scenarios/an-open-fenced-block-or-comment-is-not-examined.md: 4f9252380ba21bb4bd80e3f0ca308a75cc3fe001b7f688ecae7d1a84f08a00c5
  scenarios/plan-records-the-design-as-it-stands.md: ee5529204b2bf8ef81ef9887ceac47a0494d97ac06510e8c038484ea45f1d096
  scenarios/prune-all-walks-every-spec.md: cf3a0fea6a054194b629cc0fa7e81251eeadddf73c39952608790444209f7712
  scenarios/prune-reduces-the-spec-directory.md: 014a08c08d7859158a44ae47e5688f30694a4eecc38c27640aa0082981f925dc
  scenarios/prune-walks-the-project-files.md: 30bc1da9f4e64632b33648906f36c58ad07cd4e8773bc13d9d7efd5d8f88b1ef
  spec.md: 4ecec716cba902e2d0e5f76cb9cff6022197d23c53c7679d38ad03a61be87385
  tasks.md: d6b83e19f86bc1064a349675ce2558934dee8467963997fb8941b9f632346617
unexamined-by-reason:
  anchor-target-unjudgeable: 3
  never-existed: 7
  not-a-live-claim: 2
  root-absent: 15
  ships-to-adopter: 3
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
  "data-model.md#041 — Spec Directory Pruning Data Model": fd1cebeeeba17546
  "data-model.md#Catalog identifiers and the literal search": b02b441fb1576761
  "data-model.md#Classification": af483f413dc032c6
  "data-model.md#Finding": f1b3ed1f7cdd3d36
  "data-model.md#Notes": 709ab2586c54a5ba
  "data-model.md#Operational errors": 0b88f79264a654d2
  "data-model.md#Primitive request/response schema": 1499c976167cdbff
  "data-model.md#Reduction modes": 5878aee936b44785
  "data-model.md#Request/response schema": a2a090a5a4c65705
  "data-model.md#Segmentation": 19edd44ea22b21d2
  "data-model.md#The `next-task:` counter": d23de9123a5b4891
  "data-model.md#The move": dabe9e2ad40b1af9
  "data-model.md#The write guard": 182c8753ee16ae2e
  "data-model.md#Walking every spec": e932eccbf13bfe53
  "data-model.md#`prune-plan`": 4cb2701d78b2f374
  "data-model.md#`prune-project`": d2d72dd587421673
  "data-model.md#`prune-review`": 4b76e351d12ab818
  "data-model.md#`prune-tasks` — reduce a feature's `tasks.md`": 27e5c88bc62897a9
  "data-model.md#keep-pending (default)": 899238a182a261ce
  "data-model.md#reset (`--reset`)": 93a936f0f93535d2
  "plan.md": e3b0c44298fc1c14
  "plan.md#041 — Spec Directory Pruning Plan": 583c542e41850431
  "plan.md#A pruned task number is never reissued": 9d4d7d4298642483
  "plan.md#A suffixed task number is a task": 73306eca01b7a32e
  "plan.md#Affected Files": 82c2d9832255a713
  "plan.md#An apply refuses a file that changed since it read it": ebd136ee5b97ad06
  "plan.md#Command layer — judgment, moves, and confirmation": e5ebecb2d93e3206
  "plan.md#Constitution, templates and docs": 610b6793e57c0503
  "plan.md#Cross-spec impact": d7154122467f6ca8
  "plan.md#Error taxonomy": d3bccfde119416f9
  "plan.md#One finding key serves the advisory and prune": 7ae64a45e7a5d02c
  "plan.md#One primitive, two modes, an `apply` flag": 56bfb5bbab756929
  "plan.md#Overview": 8bd914643c5a8fe4
  "plan.md#Reuse the `tasks.md` parser — no new grammar": 415485a834ae5037
  "plan.md#Runtime wiring (fully-wired primitives)": f5dae27d8a9539d8
  "plan.md#Segmentation → classification → rebuild": bd2038233d0527e2
  "plan.md#Status gate for `--reset`": 1217518d209c7ed7
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The design record is the plan template's `##` headings": aa6d7ad46a6e07c5
  "plan.md#The reopen trigger is computed from the diff": 5f9d8524abc3a08b
  "plan.md#Title and slug": c6bb17241b62f1d1
  "plan.md#Trade-offs": 0015e26b7296cccf
  "plan.md#`--all` repeats a one-spec reduction per spec": 4dc0f7b5b8a41a81
  "plan.md#`/{project}:analyze` reports every section outside the record": 1c73da1d9365610d
  "plan.md#`prune-plan` — fence-aware sections, digest-guarded removal": a88f5552963ac63c
  "plan.md#`prune-project` — the four project files": beec49780a8d8dc5
  "plan.md#keep-pending vs reset output": c43725efb82479f8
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
  "scenarios/a-pruned-task-number-is-never-reissued.md#Edge Cases": 09a2ba6f90f9501f
  "scenarios/a-pruned-task-number-is-never-reissued.md#Open Questions": 20edda8881516e4e
  "scenarios/a-pruned-task-number-is-never-reissued.md#Resolved Questions": 5bb05b7bd93ff5fb
  "scenarios/a-suffixed-task-number-is-a-task.md": 50d3794a575f214e
  "scenarios/a-suffixed-task-number-is-a-task.md#A-suffixed-task-number-is-a-task": 415ce9696f236602
  "scenarios/a-suffixed-task-number-is-a-task.md#Behavior": 51974cad05e82289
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
  "spec.md#Behavior": 34772fad81170cae
  "spec.md#Edge Cases": e4a7ea01d09081b4
  "spec.md#Framework consistency — each artifact by its durability class": bf94d4e7ecf7e705
  "spec.md#Motivation": 45cb49cbc9980214
  "spec.md#Open Questions": d7c951591c2b93fe
  "spec.md#Resolved Questions": 447d1b7a6ff82319
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "scenarios/a-suffixed-task-number-is-a-task.md#Behavior"}
  BE-ERR-002: {verdict: addressed, cite: "plan.md#Error taxonomy"}
  BE-ERR-004: {verdict: addressed, cite: "plan.md#Error taxonomy"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Error taxonomy"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#Error taxonomy"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Error taxonomy"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#Error taxonomy"}
  BE-LOCK-001: {verdict: addressed, cite: "plan.md#An apply refuses a file that changed since it read it"}
  BE-LOCK-002: {verdict: addressed, cite: "plan.md#An apply refuses a file that changed since it read it"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#`--all` repeats a one-spec reduction per spec"}
  BE-RACE-001: {verdict: addressed, cite: "plan.md#An apply refuses a file that changed since it read it"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#An apply refuses a file that changed since it read it"}
  BE-TIMEOUT-001: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-TXN-002: {verdict: addressed, cite: "plan.md#An apply refuses a file that changed since it read it"}
  BE-TXN-004: {verdict: addressed, cite: "plan.md#An apply refuses a file that changed since it read it"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#The design record is the plan template's `##` headings"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Edge Cases"}
  QUAL-DELEG-001: {verdict: addressed, cite: "scenarios/a-suffixed-task-number-is-a-task.md#Behavior"}
  QUAL-GROUND-001: {verdict: addressed, cite: "plan.md#The design record is the plan template's `##` headings"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#Affected Files"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 2
  deferred: 0
  waived: 3
  undispositioned: 0
decisions:
  - key: grounding — plan.md gives 842 sections and 161,841 bytes over 60 specs with no command
    outcome: waived
    reason: a measurement the sentence dates to when the walk was built, kept as the reason the walk lists lines; re-deriving it changes no decision
    decided-at: 2026-10-01T18:58:23Z
    decided-by: andy@stone.dev
  - key: "grounding — plan.md counts 7 fenced ## lines across 010, 026 and 027 and a code-font comment in 058, with no command"
    outcome: waived
    reason: a measurement this run re-derived (2026-10-01) naming the files it counts
    decided-at: 2026-10-01T18:58:23Z
    decided-by: andy@stone.dev
  - key: "grounding — §Technical Decisions, `prune-plan` — fence-aware sections: \"None sits inside a real HTML comment\" is a descriptive claim about existing plans with no citation or method"
    outcome: waived
    reason: the second half of the measurement the operator's stored decision of 2026-10-01 waives with the fenced-heading count, re-derived that day naming the files it counts, the code-font comment in 058 among them; it decides nothing a re-derivation would change
    decided-at: 2026-12-05T00:55:17Z
    decided-by: rule
---

# Analysis — 041-task-pruning

## Summary

0 hard-fail, 0 blocking, 3 advisory; not blocking. 30 unexamined target(s). Dispositions: 2 fixed, 0 deferred, 3 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — §Technical Decisions, `prune-plan` — fence-aware sections: "this repository's 60 plans hold 7 `##` heading lines inside fenced blocks, across 010, 026 and 027" is a descriptive count of existing artifacts with no command or query that produced it — `specs/041-task-pruning/plan.md` — **waived**: a measurement this run re-derived (2026-10-01) naming the files it counts
- grounding — §Technical Decisions, `prune-plan` — fence-aware sections: "None sits inside a real HTML comment" is a descriptive claim about existing plans with no citation or method — `specs/041-task-pruning/plan.md` — **waived**: the second half of the measurement the operator's stored decision of 2026-10-01 waives with the fenced-heading count, re-derived that day naming the files it counts, the code-font comment in 058 among them; it decides nothing a re-derivation would change (decided by the rule)
- grounding — §Technical Decisions, `--all` repeats a one-spec reduction per spec: "842 of them and 161,841 bytes over this repository's 60 specs" and "15,373 bytes" are recorded measurements with no stated method (command, population, boundary), tied only to "when the walk was built" — `specs/041-task-pruning/plan.md` — **waived**: a measurement the sentence dates to when the walk was built, kept as the reason the walk lists lines; re-deriving it changes no decision

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- anchor-target-unjudgeable: 3
- never-existed: 7
- not-a-live-claim: 2
- root-absent: 15
- ships-to-adopter: 3

## Fixed in this run

- scenario-consistency — scenarios/prune-reduces-the-spec-directory.md: Behavior ends with a 'This spec's body was corrected to match' paragraph recounting past edits to this spec, AC1 and prune.md, which is history, not a requirement. — `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md` — **fixed** (decided by the rule)
- scenario-consistency — scenarios/plan-records-the-design-as-it-stands.md: Behavior's constitution bullet narrates what tasks-phase said before and how 050's cut and a later scenario changed it, history that belongs in Context or Resolved Questions. — `specs/041-task-pruning/scenarios/plan-records-the-design-as-it-stands.md` — **fixed** (decided by the rule)

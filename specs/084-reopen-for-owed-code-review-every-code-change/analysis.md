---
spec: 084-reopen-for-owed-code-review-every-code-change
last-run: 2026-12-02T01:51:30Z
analyzed-against: c826dfd448c05fc31ca2387d6623e8a3e31e674c
hard-fail: 0
blocking-findings: 0
advisory: 17
unexamined: 3
analyzed-digest:
  data-model.md: 33baf4c643bd116e563c46d2caecad4965c259bd2d1f40c752a6f93d1a9669e5
  plan.md: 477bca7205c822bcdb99012cec9c35b05fbc94b2f36e5a30a41c58aeb5638144
  review.md: 784c3c49c360d187ad7a2e020fd08dc76632304ee66509ae5322e3c59b1c9d55
  scenarios/review-owed-on-a-done-spec.md: 6b337ca146ecc499306629720e7c47481fa8caeb70696693ba6b01bb7de09790
  scenarios/uncommitted-paths-in-another-specs-directory.md: 2dd85ac9a33ec6e8372353c4ec35a5c4ee30c93bcb868d317f016f136ec14978
  spec.md: e085b1ee1e69b0954adc19ac4859e159ae629900a483fff72a5ea31267a95e1a
  tasks.md: 4c7e4a71cecea6cac7c3782a174f5dfaedd9afb57a3f5187f44d3d6c566f0ed0
unexamined-by-reason:
  never-existed: 1
  not-a-live-claim: 2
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
  "data-model.md#084 — Reopen for owed code, review every code change Data Model": 6d9348cbf25e4c84
  "data-model.md#Configuration": 08fdd25640f3b846
  "data-model.md#Project review record — `{specs-root}/review.md`": 9c8e8014dc55b99f
  "data-model.md#`check-owed-work` result": 9c9d95b7eec5308b
  "data-model.md#`check-unreviewed-code` result": d76772e27f78a44b
  "data-model.md#`compute-review-scope` addition": a0905655b35330e7
  "data-model.md#`dashboard` addition": 7d332155a95cd173
  "data-model.md#`measure-reopenings` additions": e5591735a19eca0e
  "plan.md": e3b0c44298fc1c14
  "plan.md#084 — Reopen for owed code, review every code change Plan": 8cba25571989fde9
  "plan.md#A scenario's open question on a `done` spec is reported, not reverted": 02f22f67eae3ab47
  "plan.md#Affected Files": 864a0c608d0c9966
  "plan.md#Code no spec claims leaves open specs' scopes": bb86c89207826b65
  "plan.md#Contract classification": c8e26eb84fff57cd
  "plan.md#Cross-spec impact": 410932a8a62df1d3
  "plan.md#Data Model": f9f49d6bfcf6b298
  "plan.md#Measuring the bar": 117d96b658650048
  "plan.md#One owed-work test, read everywhere": 040383224d30c26a
  "plan.md#Open Questions Resolved": 2f20c9b12e5f18d7
  "plan.md#Overview": 5633146ae55e728f
  "plan.md#Retiring `classify-spec-edit`": 006e142449288901
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The CI template and the audit backstop": 7cf2eacf9884b198
  "plan.md#The constitution, size-neutral": 998d8f8e96354740
  "plan.md#The pre-push hook": 778cdecd58c19505
  "plan.md#The project record": 5ddcd21daea11396
  "plan.md#The reopen decision reads state, not a diff": 9dd99285f4d93305
  "plan.md#The review window starts where the last review ended": c8be66d1a9e93346
  "plan.md#The seeded project record": cb73693561484210
  "plan.md#The status count": f19f815df336bc5c
  "plan.md#This repository's hook": a65e344dd907466a
  "plan.md#Trade-offs": 9f9d109f85848367
  "plan.md#When an owed review runs": b568f0336e2bbde3
  "plan.md#`/ductus:review` on a `done` spec": 17d527c1fe5aa6c2
  "plan.md#`check-artifact-size` names no per-fix reopen": 071c36b24227dedf
  "plan.md#`check-unreviewed-code`": d4c324332ef2bcbf
  "scenarios/review-owed-on-a-done-spec.md": 5905259c24539e7e
  "scenarios/review-owed-on-a-done-spec.md#Behavior": 645d35c5799aed39
  "scenarios/review-owed-on-a-done-spec.md#Context": 2569607b8f69e791
  "scenarios/review-owed-on-a-done-spec.md#Edge Cases": 7853c02b1237e0fc
  "scenarios/review-owed-on-a-done-spec.md#Open Questions": 20edda8881516e4e
  "scenarios/review-owed-on-a-done-spec.md#Resolved Questions": 3b2116e70d224ad9
  "scenarios/review-owed-on-a-done-spec.md#Review-owed-on-a-done-spec": 94413bc02d9334f7
  "scenarios/uncommitted-paths-in-another-specs-directory.md": dc7fb54ccaf77b44
  "scenarios/uncommitted-paths-in-another-specs-directory.md#Behavior": acb9fa4d7fc444d1
  "scenarios/uncommitted-paths-in-another-specs-directory.md#Context": 077e253d6cc59b78
  "scenarios/uncommitted-paths-in-another-specs-directory.md#Edge Cases": fc4ef6ac852e91be
  "scenarios/uncommitted-paths-in-another-specs-directory.md#Open Questions": 9fc5979d590cdb97
  "scenarios/uncommitted-paths-in-another-specs-directory.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/uncommitted-paths-in-another-specs-directory.md#Uncommitted-paths-in-another-specs-directory": 221113d72499b71d
  "spec.md": b099f7e17214557e
  "spec.md#084 — Reopen for owed code, review every code change": cf8a30e0116796bc
  "spec.md#A review is owed wherever code changed": 880be916b0df77fd
  "spec.md#A spec is open only while code is owed": 510c040501fbb7e9
  "spec.md#Acceptance Criteria": f40c9f5034ff7107
  "spec.md#Applicable Rules": ff54514dda2e24a3
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Edge Cases": 4d6f1a2eae1768a0
  "spec.md#Motivation": 88de8d401fc3f898
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": f09b208ba73c2f5b
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Contract classification"}
  BE-INPUT-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  BE-INPUT-002: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  BE-INPUT-003: {verdict: addressed, cite: "plan.md#The pre-push hook"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "data-model.md#`check-unreviewed-code` result"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#The project record"}
  BE-TXN-002: {verdict: addressed, cite: "plan.md#The project record"}
  BE-TXN-004: {verdict: addressed, cite: "spec.md#Edge Cases"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#The project record"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#`check-unreviewed-code`"}
  CFG-ENV-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Affected Files"}
  CFG-ENV-008: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#One owed-work test, read everywhere"}
  QUAL-GROUND-001: {verdict: addressed, cite: "plan.md#The pre-push hook"}
  QUAL-STUB-001: {verdict: addressed, cite: "plan.md#The project record"}
  QUAL-TEST-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#The CI template and the audit backstop"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 17
  undispositioned: 0
decisions:
  - key: grounding — Technical Decisions, `check-unreviewed-code`, states that a staging spec's commits naming it without touching its directory are claimed by no spec once a fold removes it, and that a consolidated spec leaves no `folds-into`, with no symbol or test cited.
    outcome: waived
    reason: the claim names the file or primitive it describes, which 084's review read against the code; adding a symbol citation would take `plan.md` past `[artifacts] read-size-bytes`, so it needs a trim that is not a mechanical fix
    decided-at: 2026-11-25T23:27:30Z
    decided-by: rule
  - key: "decision-reasons — Resolved Question `One new spec for both items`: the stated reason for rejecting new criteria on 079, or on 079 and 081, is that each would reopen those specs."
    outcome: waived
    reason: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand
    decided-at: 2026-11-25T23:27:30Z
    decided-by: rule
  - key: "decision-reasons — Resolved Question `The reopen rule lands before the sweep`: the sweep-first option is rejected for the 15 reopens, at least 15 analyses and 8 reviews it would owe, and the result it would deliver is not stated."
    outcome: waived
    reason: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand
    decided-at: 2026-11-25T23:27:30Z
    decided-by: rule
  - key: "decision-reasons — Resolved Question `A done spec no review has recorded`: reporting it as not examined is rejected because, under `block`, it owes a review of every such spec before the first push."
    outcome: waived
    reason: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand
    decided-at: 2026-11-25T23:27:30Z
    decided-by: rule
  - key: "decision-reasons — Resolved Question `The unreviewed-code check reports code only`: reporting a corrected criterion is rejected because it would owe a review per corrected spec while the spec stays `done`, and would stop the sweep's push under `block`."
    outcome: waived
    reason: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand
    decided-at: 2026-11-25T23:27:30Z
    decided-by: rule
  - key: "decision-reasons — Resolved Question `A scenario's open question on a done spec`: having amend append a task per question is rejected because it starts a reopen per question."
    outcome: waived
    reason: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand
    decided-at: 2026-11-25T23:27:30Z
    decided-by: rule
  - key: "decision-reasons — Resolved Question `Task numbering blocks a repeated number`: changing the rule in 067 after `done` is rejected for costing both edits and a reopen of 067."
    outcome: waived
    reason: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand
    decided-at: 2026-11-25T23:27:30Z
    decided-by: rule
  - key: "grounding — Technical Decisions, Code no spec claims leaves open specs' scopes: '`WindowClaims::take_unclaimed`, `ReadRecord`, `read_records` and `commits_between` ... have no other caller' is a descriptive claim about current code with no read-at marker or query."
    outcome: waived
    reason: the claim names the file or primitive it describes, which 084's review read against the code; adding a symbol citation would take `plan.md` past `[artifacts] read-size-bytes`, so it needs a trim that is not a mechanical fix
    decided-at: 2026-11-30T02:22:01Z
    decided-by: rule
  - key: "grounding — Technical Decisions, Contract classification: 'as `brief-re-read` leaves them out of a feature's round' states current primitive behavior with no citation."
    outcome: waived
    reason: the claim names the file or primitive it describes, which 084's review read against the code; adding a symbol citation would take `plan.md` past `[artifacts] read-size-bytes`, so it needs a trim that is not a mechanical fix
    decided-at: 2026-11-30T02:22:01Z
    decided-by: rule
  - key: "grounding — Resolved Questions, Task numbering blocks a repeated number: 'No reader needs the order ... `mark-task`, `append-task` and `prune-tasks` need a number only to be unique' is a claim about three primitives' current behavior with no file-and-symbol citation."
    outcome: waived
    reason: the claim names the primitives it describes, whose task-number handling 084's review read against the code under AC22; a file-and-symbol citation needs a read of source code, which an analysis does not make, so it is not a mechanical fix
    decided-at: 2026-11-30T02:22:01Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'Task numbering blocks a repeated number': claims '/implement walks file order' and 'No reader needs the order' as fact about current behavior, citing no source (the commit 2c838b20 cited covers only the rule's origin)."
    outcome: waived
    reason: the claim names the command it describes, `/{project}:implement`'s walk over `tasks.md` in file order, as the stored waiver beside it names the primitives; a file-and-symbol citation needs a read of `framework/commands/implement.md`, which an analysis does not make, so it is not a mechanical fix
    decided-at: 2026-12-02T01:51:30Z
    decided-by: rule
  - key: "grounding — Motivation, last bullet: 'nothing reported that a done spec's code had changed since its review' is a claim about the absence of existing behavior, stated without a citation or a command that shows it."
    outcome: waived
    reason: the bullet states in the past tense the state before this spec, which AC4's `check-unreviewed-code` changed, and the spec's criteria ground what replaced it; citing an absence needs a read of every check that existed then, which is not a mechanical fix
    decided-at: 2026-12-02T01:51:30Z
    decided-by: rule
  - key: "decision-reasons — Trade-offs, 'Rejected: a scenario's open question as a third reopen condition, or as a task amend appends': the second option is rejected because it starts a reopen for each question, a reopen cost as the reason."
    outcome: waived
    reason: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand
    decided-at: 2026-12-02T01:51:30Z
    decided-by: rule
  - key: "review-observation — `compute-review-scope` lists the reviewed spec's own uncommitted `review.md` in its scope (probed at `c826dfd4` in a local clone: an uncommitted edit to 084's `review.md` joined its 55-entry scope, none excluded), while `write-review` refuses that path in `unread`, as 084's review at `c826dfd4` reported, so its host dropped it by hand"
    outcome: waived
    reason: "an observation about the review machinery made while reviewing framework work, which `AGENTS.md` waives with its reason: the scope follows AC23, under which the spec's own directory's uncommitted paths join, and the record is not wrong, since a run's passes never review the record that run writes; aligning the two primitives changes runtime behavior and needs a test, which is not a mechanical fix"
    decided-at: 2026-12-02T01:51:30Z
    decided-by: rule
  - key: review-observation — 081's `spec.md` bullet **Uncommitted work** names only AC23's plan exception, not the one for a path under another spec's directory
    outcome: waived
    reason: the bullet's claim is about code, and a path under another spec's directory lies under the spec root, an artifact, which that exception alone reaches; the bullet is true as worded
    decided-at: 2026-12-02T01:51:30Z
    decided-by: rule
  - key: review-observation — AC20's proof, a fixture adopter shown its `done` spec's unreviewed code by an update that leaves `.ductus/config.toml` as it was, is a host procedure exercised only ad hoc on scratch adopters, with no automated test
    outcome: waived
    reason: an update is the installer's host procedure, and `AGENTS.md` names a scratch-adopter bootstrap as this project's only adopter evidence; 084's review at `c826dfd4` judged AC20 met; an automated adopter harness is new test authoring, not a mechanical fix
    decided-at: 2026-12-02T01:51:30Z
    decided-by: rule
  - key: review-observation — AC3's, AC5's and AC19's host steps, asking the owner which of a ticked criterion and its code is correct and the review and fold steps that act on the answer, have no automated test beyond the `ductus exec` walker's done-spec case
    outcome: waived
    reason: those steps are host judgment in command prose, which the runtime cannot run since it calls no LLM (§runtime-boundary), and the primitives they call are tested; 084's review at `c826dfd4` judged AC3, AC5 and AC19 met; new fixtures are authoring, not a mechanical fix
    decided-at: 2026-12-02T01:51:30Z
    decided-by: rule
---

# Analysis — 084-reopen-for-owed-code-review-every-code-change

## Summary

0 hard-fail, 0 blocking, 17 advisory; not blocking. 3 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 17 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Resolved Questions, 'Task numbering blocks a repeated number': claims mark-task, append-task and prune-tasks need a number only to be unique, mark-task takes the first heading carrying it, and append-task numbers past the highest present, with no file-and-symbol citation or command. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the claim names the primitives it describes, whose task-number handling 084's review read against the code under AC22; a file-and-symbol citation needs a read of source code, which an analysis does not make, so it is not a mechanical fix (decided by the rule)
- grounding — Resolved Questions, 'Task numbering blocks a repeated number': claims '/implement walks file order' and 'No reader needs the order' as fact about current behavior, citing no source (the commit 2c838b20 cited covers only the rule's origin). — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the claim names the command it describes, `/{project}:implement`'s walk over `tasks.md` in file order, as the stored waiver beside it names the primitives; a file-and-symbol citation needs a read of `framework/commands/implement.md`, which an analysis does not make, so it is not a mechanical fix (decided by the rule)
- grounding — Motivation, last bullet: 'nothing reported that a done spec's code had changed since its review' is a claim about the absence of existing behavior, stated without a citation or a command that shows it. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the bullet states in the past tense the state before this spec, which AC4's `check-unreviewed-code` changed, and the spec's criteria ground what replaced it; citing an absence needs a read of every check that existed then, which is not a mechanical fix (decided by the rule)
- decision-reasons — Resolved Questions, 'One new spec for both items': new criteria on 079 or a split are rejected because they would reopen 079 and 081; the reopen is the stated reason, and the result given up (criteria on the owning specs) is not stated. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'The reopen rule lands before the sweep': sweeping first is rejected for the 15 reopens and at least 15 analyses and 8 reviews it would owe; process cost is the stated reason. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'A done spec no review has recorded starts its window at the commit that set it done': 'reporting it as not examined' and 'starting at the first commit' are rejected because each owes a review of every such spec; the review run owed is the reason. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'The unreviewed-code check reports code only, never a corrected criterion': reporting it too is rejected because it would owe a review per corrected spec (up to 8) and stop the sweep's push; the review runs are the reason. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'A scenario's open question on a done spec is reported and reopens nothing': having amend append a task per question is rejected because it starts a reopen per question; the reopen is the stated reason. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'Task numbering blocks a repeated number': changing it in 067 after done is rejected for costing 'both edits and a reopen of 067', a process cost. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Trade-offs, 'Rejected: a scenario's open question as a third reopen condition, or as a task amend appends': the second option is rejected because it starts a reopen for each question, a reopen cost as the reason. — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- grounding — Technical Decisions, `check-unreviewed-code`, states that a staging spec's commits naming it without touching its directory are claimed by no spec once a fold removes it, and that a consolidated spec leaves no `folds-into`, with no symbol or test cited. — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: the claim names the file or primitive it describes, which 084's review read against the code; adding a symbol citation would take `plan.md` past `[artifacts] read-size-bytes`, so it needs a trim that is not a mechanical fix (decided by the rule)
- grounding — Technical Decisions, Code no spec claims leaves open specs' scopes: '`WindowClaims::take_unclaimed`, `ReadRecord`, `read_records` and `commits_between` ... have no other caller' is a descriptive claim about current code with no read-at marker or query. — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: the claim names the file or primitive it describes, which 084's review read against the code; adding a symbol citation would take `plan.md` past `[artifacts] read-size-bytes`, so it needs a trim that is not a mechanical fix (decided by the rule)
- grounding — Technical Decisions, Contract classification: 'as `brief-re-read` leaves them out of a feature's round' states current primitive behavior with no citation. — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: the claim names the file or primitive it describes, which 084's review read against the code; adding a symbol citation would take `plan.md` past `[artifacts] read-size-bytes`, so it needs a trim that is not a mechanical fix (decided by the rule)
- review-observation — `compute-review-scope` lists the reviewed spec's own uncommitted `review.md` in its scope (probed at `c826dfd4` in a local clone: an uncommitted edit to 084's `review.md` joined its 55-entry scope, none excluded), while `write-review` refuses that path in `unread`, as 084's review at `c826dfd4` reported, so its host dropped it by hand — `runtime/src/primitives/compute_review_scope.rs` — **waived**: an observation about the review machinery made while reviewing framework work, which `AGENTS.md` waives with its reason: the scope follows AC23, under which the spec's own directory's uncommitted paths join, and the record is not wrong, since a run's passes never review the record that run writes; aligning the two primitives changes runtime behavior and needs a test, which is not a mechanical fix (decided by the rule)
- review-observation — 081's `spec.md` bullet **Uncommitted work** names only AC23's plan exception, not the one for a path under another spec's directory — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **waived**: the bullet's claim is about code, and a path under another spec's directory lies under the spec root, an artifact, which that exception alone reaches; the bullet is true as worded (decided by the rule)
- review-observation — AC20's proof, a fixture adopter shown its `done` spec's unreviewed code by an update that leaves `.ductus/config.toml` as it was, is a host procedure exercised only ad hoc on scratch adopters, with no automated test — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: an update is the installer's host procedure, and `AGENTS.md` names a scratch-adopter bootstrap as this project's only adopter evidence; 084's review at `c826dfd4` judged AC20 met; an automated adopter harness is new test authoring, not a mechanical fix (decided by the rule)
- review-observation — AC3's, AC5's and AC19's host steps, asking the owner which of a ticked criterion and its code is correct and the review and fold steps that act on the answer, have no automated test beyond the `ductus exec` walker's done-spec case — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: those steps are host judgment in command prose, which the runtime cannot run since it calls no LLM (§runtime-boundary), and the primitives they call are tested; 084's review at `c826dfd4` judged AC3, AC5 and AC19 met; new fixtures are authoring, not a mechanical fix (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 1
- not-a-live-claim: 2

## Fixed in this run

*None.*

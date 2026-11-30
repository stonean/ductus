---
spec: 084-reopen-for-owed-code-review-every-code-change
last-run: 2026-11-30T02:22:01Z
analyzed-against: 2ddff23feb5a0ec53d06d914f81443b1553b4d46
hard-fail: 0
blocking-findings: 0
advisory: 10
unexamined: 3
analyzed-digest:
  data-model.md: 33baf4c643bd116e563c46d2caecad4965c259bd2d1f40c752a6f93d1a9669e5
  plan.md: bf0bff126f33ad5ee0c64878163c991daee4388344d82f6ccba8e9013ed1e15e
  review.md: 1e16211cf791b4c1c1b440e949960f6e813f56725200f5812bcd9a1ee3337898
  scenarios/review-owed-on-a-done-spec.md: 6b337ca146ecc499306629720e7c47481fa8caeb70696693ba6b01bb7de09790
  spec.md: 472f601c9e1139c8c4f06a5e18109f32bfab4768575181d76e4ae3307310b9a9
  tasks.md: 1e088f937fcdc7ad25a6983fba4ca4abb191afbe1249015313104ba2f33e4a21
unexamined-by-reason:
  never-existed: 1
  not-a-live-claim: 2
rule-digest:
  accessibility-frontend.md: 20fb956e35bb749f061090adf631329bafe3e37662a4e47b0076b697784bbf50
  api-backend.md: 8e496f92a50b68b1ae8b1954e30a85dd142dc65d3b3882089f9c48560096d800
  concurrency-backend.md: 2650d82125bd67945fd327f7fb9f76c57ca10d165925733139afa3cd50562dd4
  configuration-cross.md: 050a5b8dd375fe4790f5d92753db27ae53ac730db1557cbee84b923b72499ca9
  observability-backend.md: c36af8f004e95bafdb260d1a639ece53d64099855dfe6bd2e1754795d83be6b2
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
  "plan.md#Affected Files": 6872638454a0ad83
  "plan.md#Code no spec claims leaves open specs' scopes": 33ed6aa5e6317135
  "plan.md#Contract classification": 90d5561b5eae8925
  "plan.md#Cross-spec impact": 410932a8a62df1d3
  "plan.md#Data Model": f9f49d6bfcf6b298
  "plan.md#Measuring the bar": 117d96b658650048
  "plan.md#One owed-work test, read everywhere": 040383224d30c26a
  "plan.md#Open Questions Resolved": d114982ffcce3834
  "plan.md#Overview": 328e66fb94aad542
  "plan.md#Retiring `classify-spec-edit`": 912b6885614e54eb
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The CI template and the audit backstop": 9423f7247c8098e7
  "plan.md#The constitution, size-neutral": 74997e4bf4f2f0b5
  "plan.md#The pre-push hook": 778cdecd58c19505
  "plan.md#The project record": 5ddcd21daea11396
  "plan.md#The reopen decision reads state, not a diff": 9dd99285f4d93305
  "plan.md#The review window starts where the last review ended": c8be66d1a9e93346
  "plan.md#The seeded project record": cb73693561484210
  "plan.md#The status count": f19f815df336bc5c
  "plan.md#This repository's hook": 565b5ae045a85a94
  "plan.md#Trade-offs": 198e846014e16d29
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
  "spec.md": b099f7e17214557e
  "spec.md#084 — Reopen for owed code, review every code change": 64002e4896078bb9
  "spec.md#A review is owed wherever code changed": 880be916b0df77fd
  "spec.md#A spec is open only while code is owed": 510c040501fbb7e9
  "spec.md#Acceptance Criteria": 06f3407f00ea34ad
  "spec.md#Applicable Rules": ff54514dda2e24a3
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Edge Cases": 4d6f1a2eae1768a0
  "spec.md#Motivation": 88de8d401fc3f898
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 8c10734ccb31459b
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Contract classification"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#`check-unreviewed-code`"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#`check-unreviewed-code`"}
  BE-INPUT-003: {verdict: addressed, cite: "plan.md#The pre-push hook"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "data-model.md#`check-unreviewed-code` result"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#The project record"}
  BE-TXN-002: {verdict: addressed, cite: "plan.md#The project record"}
  BE-TXN-004: {verdict: addressed, cite: "spec.md#Edge Cases"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#The project record"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#`check-unreviewed-code`"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#`check-unreviewed-code`"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#`check-unreviewed-code`"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#`check-unreviewed-code`"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "plan.md#`check-unreviewed-code`"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#One owed-work test, read everywhere"}
  QUAL-GROUND-001: {verdict: addressed, cite: "plan.md#The pre-push hook"}
  QUAL-STUB-001: {verdict: addressed, cite: "plan.md#The project record"}
  QUAL-TEST-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#The CI template and the audit backstop"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 1
  deferred: 0
  waived: 10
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
---

# Analysis — 084-reopen-for-owed-code-review-every-code-change

## Summary

0 hard-fail, 0 blocking, 10 advisory; not blocking. 3 unexamined target(s). Dispositions: 1 fixed, 0 deferred, 10 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Technical Decisions, Code no spec claims leaves open specs' scopes: '`WindowClaims::take_unclaimed`, `ReadRecord`, `read_records` and `commits_between` ... have no other caller' is a descriptive claim about current code with no read-at marker or query. — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: the claim names the file or primitive it describes, which 084's review read against the code; adding a symbol citation would take `plan.md` past `[artifacts] read-size-bytes`, so it needs a trim that is not a mechanical fix (decided by the rule)
- grounding — Technical Decisions, `check-unreviewed-code`: 'A consolidated spec leaves no `folds-into`, so its named-only commits are the project's alike' asserts how consolidate behaves with no source cited. — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: the claim names the file or primitive it describes, which 084's review read against the code; adding a symbol citation would take `plan.md` past `[artifacts] read-size-bytes`, so it needs a trim that is not a mechanical fix (decided by the rule)
- grounding — Technical Decisions, Contract classification: 'as `brief-re-read` leaves them out of a feature's round' states current primitive behavior with no citation. — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: the claim names the file or primitive it describes, which 084's review read against the code; adding a symbol citation would take `plan.md` past `[artifacts] read-size-bytes`, so it needs a trim that is not a mechanical fix (decided by the rule)
- grounding — Resolved Questions, Task numbering blocks a repeated number: 'No reader needs the order ... `mark-task`, `append-task` and `prune-tasks` need a number only to be unique' is a claim about three primitives' current behavior with no file-and-symbol citation. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the claim names the primitives it describes, whose task-number handling 084's review read against the code under AC22; a file-and-symbol citation needs a read of source code, which an analysis does not make, so it is not a mechanical fix (decided by the rule)
- decision-reasons — Resolved Questions, 'One new spec for both items': the reason given is the reopens new criteria on 079 or a split would start (079, 081). — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'The reopen rule lands before the sweep': sweeping first is passed over for the 15 reopens and at least 15 analyses and 8 reviews it would owe. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'A `done` spec no review has recorded starts its window at the commit that set it `done`': the rejected options are rejected for the reviews they owe before the first push. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'The unreviewed-code check reports code only, never a corrected criterion': reporting it too is rejected for the review per corrected spec it would owe and the push it would stop. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'A scenario's open question on a `done` spec is reported': having amend append a task is rejected because it 'starts a reopen per question'. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Questions, 'Task numbering blocks a repeated number': changing it in 067 later is rejected for 'both edits and a reopen of 067', a process cost only. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 1
- not-a-live-claim: 2

## Fixed in this run

- grounding — Technical Decisions, The CI template and the audit backstop: 'The pinned `DUCTUS_VERSION` predates both primitives' states the current template's pin as fact with no citation of the file or a command. — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **fixed** (decided by the rule)

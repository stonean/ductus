---
spec: 084-reopen-for-owed-code-review-every-code-change
last-run: 2026-12-05T16:25:52Z
analyzed-against: 92953203b3c2edc97710828dc282d43b7039563d
hard-fail: 0
blocking-findings: 0
advisory: 11
unexamined: 2
analyzed-digest:
  data-model.md: e70cfae2bee098863507bdfce507cf722f64549415c0a933a5b3f66cbcd4ccc0
  plan.md: 983d0bd39f991e3059c02309419175f473d61553a548167c727ec04b36fb4645
  review.md: 6791c008f7e9c7092cdf5e7d45e7c3872e95a379209f17dfae44874d7f2af7cc
  scenarios/review-owed-on-a-done-spec.md: 6b337ca146ecc499306629720e7c47481fa8caeb70696693ba6b01bb7de09790
  scenarios/uncommitted-paths-in-another-specs-directory.md: 2dd85ac9a33ec6e8372353c4ec35a5c4ee30c93bcb868d317f016f136ec14978
  spec.md: ee36b40f00b8ab0f42c13ce4814d5b4ab0cdc088b836e59d6b817c6e9b8a0f92
  tasks.md: 4c7e4a71cecea6cac7c3782a174f5dfaedd9afb57a3f5187f44d3d6c566f0ed0
unexamined-by-reason:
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
  security-backend.md: 5743da5f3f99f549713b6dcc80f5d88ee6bed197536260d991689ca249ea824a
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#084 — Reopen for owed code, review every code change Data Model": 6d9348cbf25e4c84
  "data-model.md#Configuration": 33153ea21e36f912
  "data-model.md#Project review record — `{specs-root}/review.md`": 9c8e8014dc55b99f
  "data-model.md#`check-owed-work` result": 9c9d95b7eec5308b
  "data-model.md#`check-unreviewed-code` result": 068a12dad4c5220f
  "data-model.md#`compute-review-scope` addition": a1e2563913dae5da
  "data-model.md#`dashboard` addition": 7d332155a95cd173
  "data-model.md#`measure-reopenings` additions": e5591735a19eca0e
  "plan.md": e3b0c44298fc1c14
  "plan.md#084 — Reopen for owed code, review every code change Plan": 8cba25571989fde9
  "plan.md#A scenario's open question on a `done` spec is reported, not reverted": 02f22f67eae3ab47
  "plan.md#Affected Files": a941737cdc52d9b0
  "plan.md#Code no spec claims leaves open specs' scopes": bb86c89207826b65
  "plan.md#Contract classification": c8e26eb84fff57cd
  "plan.md#Cross-spec impact": 768d9ece0e1f1740
  "plan.md#Data Model": f9f49d6bfcf6b298
  "plan.md#Measuring the bar": 117d96b658650048
  "plan.md#One owed-work test, read everywhere": 040383224d30c26a
  "plan.md#Open Questions Resolved": 2f20c9b12e5f18d7
  "plan.md#Overview": 5633146ae55e728f
  "plan.md#Retiring `classify-spec-edit`": 006e142449288901
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The CI template and the audit backstop": 7cf2eacf9884b198
  "plan.md#The constitution, size-neutral": 998d8f8e96354740
  "plan.md#The pre-push hook": ec7c8d2c15f1616b
  "plan.md#The project record": 478039702e62890a
  "plan.md#The reopen decision reads state, not a diff": 9dd99285f4d93305
  "plan.md#The review window starts where the last review ended": c8be66d1a9e93346
  "plan.md#The seeded project record": 691e0a2cc8c2ba38
  "plan.md#The status count": f19f815df336bc5c
  "plan.md#This repository's hook": a65e344dd907466a
  "plan.md#Trade-offs": 8568f46f2f9cfaee
  "plan.md#When an owed review runs": b568f0336e2bbde3
  "plan.md#`/ductus:review` on a `done` spec": 17d527c1fe5aa6c2
  "plan.md#`check-artifact-size` names no per-fix reopen": 071c36b24227dedf
  "plan.md#`check-unreviewed-code`": 15b95497f1f9efe9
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
  "spec.md": f716672f716a7332
  "spec.md#084 — Reopen for owed code, review every code change": c506e79385a1d5dc
  "spec.md#A review is owed wherever code changed": 4d9a930bac6448f6
  "spec.md#A spec is open only while code is owed": 510c040501fbb7e9
  "spec.md#Acceptance Criteria": f40c9f5034ff7107
  "spec.md#Applicable Rules": ff54514dda2e24a3
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Edge Cases": 8a77135bba3aa031
  "spec.md#Motivation": 88de8d401fc3f898
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 04d7eca9055cab2e
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Contract classification"}
  BE-INPUT-001: {verdict: addressed, cite: "data-model.md#Configuration"}
  BE-INPUT-002: {verdict: addressed, cite: "data-model.md#Configuration"}
  BE-LOCK-001: {verdict: addressed, cite: "plan.md#The project record"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "data-model.md#`check-unreviewed-code` result"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#The project record"}
  BE-TXN-002: {verdict: addressed, cite: "plan.md#The project record"}
  CFG-ENV-001: {verdict: addressed, cite: "data-model.md#Configuration"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#`check-unreviewed-code`"}
  CFG-ENV-008: {verdict: addressed, cite: "data-model.md#Configuration"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#One owed-work test, read everywhere"}
  QUAL-TEST-001: {verdict: addressed, cite: "spec.md#Applicable Rules"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#The CI template and the audit backstop"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 11
  undispositioned: 0
decisions:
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
  - key: "decision-reasons — Trade-offs, 'Rejected: a scenario's open question as a third reopen condition, or as a task amend appends': the second option is rejected because it starts a reopen for each question, a reopen cost as the reason."
    outcome: waived
    reason: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand
    decided-at: 2026-12-02T01:51:30Z
    decided-by: rule
  - key: grounding — Section 'The pre-push hook' states as fact that Family 22 runs in framework-checks, which has no path filter, on every push, citing no read of '.github/workflows/framework-checks.yml'.
    outcome: waived
    reason: a claim about this repository's CI configuration, which the section names by file; citing the workflow's trigger block needs a read outside analyze's scope, so it is no mechanical fix
    decided-at: 2026-12-03T21:34:44Z
    decided-by: rule
  - key: grounding — Motivation's last bullet asserts as fact that before this spec 'nothing reported that a `done` spec's code had changed since its review', with no command, symbol or artifact cited for the absence (§Grounding).
    outcome: waived
    reason: history that motivates the spec and governs no behavior; the commits of its time keep it, and re-deriving it changes no decision
    decided-at: 2026-12-05T16:25:52Z
    decided-by: rule
  - key: grounding — Trade-offs Limitation 'a `done` spec can hold an open scenario question until an analysis reports it ... Nothing but `/ductus:analyze` reads it' states a fact about every reader of scenario open questions, citing no primitive or file (§Grounding).
    outcome: waived
    reason: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it
    decided-at: 2026-12-05T16:25:52Z
    decided-by: rule
  - key: grounding — The pre-push hook list says govern.md is 'held byte-identical to `ductus.md` by Family 21 (a stub since 049's AC14)', which asserts two incompatible states of the file; the spec's own Signpost says 049's AC14 made it a stub and no longer a byte-identical copy, and no source for Family 21's current behavior is cited (§Grounding).
    outcome: waived
    reason: "the bullet lists what shipping the hook added on 2026-11-24, when `framework/bootstrap/govern.md` was a copy Family 21 held byte-identical to `ductus.md`, and its parenthesis says the file has been a stub since 049's AC14 (95f3c58f6; it is 450 bytes): the two states are of two times, no requirement rests on the bullet, and rewording a done plan's account of what shipped is no mechanical fix"
    decided-at: 2026-12-05T16:25:52Z
    decided-by: rule
  - key: decision-reasons — Resolved Question 'A done spec no review has recorded starts its window at the commit that set it done' rejects 'not examined' and 'first commit' because under block they owe a review of every such spec before the first push; the reason is review runs owed.
    outcome: waived
    reason: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand
    decided-at: 2026-12-05T16:25:52Z
    decided-by: rule
  - key: artifact-size — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` is 51443 bytes, 2 read pages at the 50000-byte read size
    outcome: waived
    reason: "1,443 bytes over one read page: 084's review of 2026-12-03 expanded 90 abbreviated Affected Files entries to the full paths compute-review-scope reads (51,132 bytes), and 081's tasks 17 and 18 and its review and 083's tasks 14 and 15 since added 311 net; trimming rows or writing them as patterns changes what the plan claims, so it is no mechanical fix"
    decided-at: 2026-12-05T16:25:52Z
    decided-by: rule
---

# Analysis — 084-reopen-for-owed-code-review-every-code-change

## Summary

0 hard-fail, 0 blocking, 11 advisory; not blocking. 2 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 11 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Motivation's last bullet asserts as fact that before this spec 'nothing reported that a `done` spec's code had changed since its review', with no command, symbol or artifact cited for the absence (§Grounding). — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: history that motivates the spec and governs no behavior; the commits of its time keep it, and re-deriving it changes no decision (decided by the rule)
- grounding — Trade-offs Limitation 'a `done` spec can hold an open scenario question until an analysis reports it ... Nothing but `/ductus:analyze` reads it' states a fact about every reader of scenario open questions, citing no primitive or file (§Grounding). — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it (decided by the rule)
- grounding — The pre-push hook decision says Family 22 'runs in framework-checks, which has no path filter' and that no runtime test reads the hook, naming a workflow and family but no file/step reference to ground the absence of a filter (§Grounding). — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: a claim about this repository's CI configuration, which the section names by file; citing the workflow's trigger block needs a read outside analyze's scope, so it is no mechanical fix (decided by the rule)
- grounding — The pre-push hook list says govern.md is 'held byte-identical to `ductus.md` by Family 21 (a stub since 049's AC14)', which asserts two incompatible states of the file; the spec's own Signpost says 049's AC14 made it a stub and no longer a byte-identical copy, and no source for Family 21's current behavior is cited (§Grounding). — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: the bullet lists what shipping the hook added on 2026-11-24, when `framework/bootstrap/govern.md` was a copy Family 21 held byte-identical to `ductus.md`, and its parenthesis says the file has been a stub since 049's AC14 (95f3c58f6; it is 450 bytes): the two states are of two times, no requirement rests on the bullet, and rewording a done plan's account of what shipped is no mechanical fix (decided by the rule)
- decision-reasons — Resolved Question 'One new spec for both items' rejects new criteria on 079 / a split because they would reopen 079 and 081, a reopen cost as the reason. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Question 'The reopen rule lands before the sweep' passes over sweeping first because it would reopen 15 specs and owe 15 analyses and 8 reviews; the stated reason is the runs it would start. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Question 'The unreviewed-code check reports code only, never a corrected criterion' rejects reporting it because it would owe up to 8 reviews and stop the sweep's push; the reason is review runs owed. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Question 'A done spec no review has recorded starts its window at the commit that set it done' rejects 'not examined' and 'first commit' because under block they owe a review of every such spec before the first push; the reason is review runs owed. — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Resolved Question 'A scenario's open question on a done spec is reported' rejects having amend append a task per question because 'it starts a reopen per question'; reopen cost is the reason (the other rejection, a stated exception, rests on bar (a)'s measure). — `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- decision-reasons — Trade-offs 'Rejected: a scenario's open question as a third reopen condition, or as a task amend appends' gives for the second option that it 'starts a reopen for each question', a reopen cost as the reason. — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: the reason records the decision as it was taken and given, and rewording why an option was rejected rewrites that decision record, which is not a mechanical fix; the decisions stand (decided by the rule)
- artifact-size — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` is 51443 bytes, 2 read pages at the 50000-byte read size — `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` — **waived**: 1,443 bytes over one read page: 084's review of 2026-12-03 expanded 90 abbreviated Affected Files entries to the full paths compute-review-scope reads (51,132 bytes), and 081's tasks 17 and 18 and its review and 083's tasks 14 and 15 since added 311 net; trimming rows or writing them as patterns changes what the plan claims, so it is no mechanical fix (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- not-a-live-claim: 2

## Fixed in this run

*None.*

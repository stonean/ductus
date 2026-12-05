---
spec: 083-commit-attribution
last-run: 2026-12-05T18:07:47Z
analyzed-against: e81a2f3b6f0b4b51268ce2af356a37cdf23dfa71
hard-fail: 0
blocking-findings: 0
advisory: 4
unexamined: 3
analyzed-digest:
  plan.md: 475b8f9fef2c736d0dd8e58e690555aeb18038fe86faf78fe66687b2821bd51d
  review.md: 38837a883545df44dde86b63f6d59cd25ff319a5895683c02ce665d0d776267e
  spec.md: d1cb247d08fe1d61476664a6061575368cb6d90071fbbfa3f63a0b06bcd07c8d
  tasks.md: 3ceb547fa4b12beaca14b80090bedc98caad5bcb5e3173be80dcf0832a901357
unexamined-by-reason:
  not-a-live-claim: 3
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
  "plan.md#083 — Commit attribution Plan": d868ff823e0bfc88
  "plan.md#A commit several directories claim and none marks": b2f6115f8d35cec1
  "plan.md#A plan, then a tag, gives a path of a commit no directory claims": 1d62283d88478475
  "plan.md#Affected Files": eb5c1d16dffa0bad
  "plan.md#Counting in the window walk": 86b48de2d0597cdb
  "plan.md#Cross-spec impact": d603f8310b9affe0
  "plan.md#Measured before the rule ships": e6fc3816e23cbc08
  "plan.md#Names that are not UTF-8": e93118ce2cc2beed
  "plan.md#One home for the rule": e1c632ac884d9a86
  "plan.md#Overview": da60cf30902f0b54
  "plan.md#Reading the tag": cd3e6c5fb6a63a51
  "plan.md#Result fields": 75b0b3bea4543104
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The Summary line": 3d9df90b36f7767b
  "plan.md#The checked box": 66bd5343ff948fc0
  "plan.md#The commit step": 8d1fcac355ea00f1
  "plan.md#The setting's documentation": d796bb0ddaa33e91
  "plan.md#The sweep": 4e32d1f07228bc29
  "plan.md#Trade-offs": 44263180e943fe6c
  "plan.md#Where the shape is documented": d33ae4561ac07ce2
  "spec.md": 347def869722bc71
  "spec.md#083 — Commit attribution": bc8cf7e64aad91e8
  "spec.md#Acceptance Criteria": 5e74dc730e243630
  "spec.md#Applicable Rules": 2fadc9a870f17d68
  "spec.md#Behavior": c095c5c8cd403611
  "spec.md#Edge Cases": 224523117c68558c
  "spec.md#Motivation": 80c69156882a1f6e
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 50d26d2168b0ad75
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Measured before the rule ships"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#Reading the tag"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Reading the tag"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#Where the shape is documented"}
  BE-SCHEMA-002: {verdict: addressed, cite: "plan.md#Result fields"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#Reading the tag"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#The setting's documentation"}
  CFG-ENV-007: {verdict: addressed, cite: "plan.md#Reading the tag"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#Reading the tag"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Behavior"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 2
  deferred: 0
  waived: 4
  undispositioned: 0
decisions:
  - key: artifact-size — `specs/083-commit-attribution/spec.md` is 51319 bytes, 2 read pages at the 50000-byte read size
    outcome: waived
    reason: "The spec is 1,319 bytes (2.6%) past one read page, holding one rule, whose change a commit is, across its Behavior, Edge Cases and 21 criteria each with its fixture, and the Resolved Questions that keep the measurements the rule was chosen by. No mechanical edit brings it under: a cut needs a judgment of which required content goes, and the read size is an advisory bound on reading cost, not a defect (constitution §text-first-artifacts)."
    decided-at: 2026-12-05T18:07:47Z
    decided-by: rule
  - key: "decision-reasons — §One home for the rule passes over \"a replacing criterion\" for 081's AC13 because it \"reopened 081 for a review and an analysis\": the reopen and review run is the whole stated reason; state the result that option would have delivered and what the chosen one gives up."
    outcome: waived
    reason: "The decision is the operator's, adopted 2026-12-04, and the record states the result the chosen option gives up: 081 stays `done` and only its next review judges AC13's corrected text, where the replacing criterion passed over would have been judged by a review before 081 returned to `done`. Re-deciding it is the operator's, and this finding asks only a re-examination."
    decided-at: 2026-12-05T18:07:47Z
    decided-by: rule
  - key: "decision-reasons — Resolved Question \"Does attribution read a commit's message at all?\" rejects reading no message and the tag-before-tree order chiefly by duplicate-review counts (1,492 against 238; 90, 332 and 0); the reason is review runs started, lower confidence since the code being read twice is a result too."
    outcome: waived
    reason: "The counts measure the attribution rule's own outcome, which specs' reviews read a commit's code: a path read by two specs' reviews is code reviewed by a spec that did not write it, as the Motivation records, and one left to the project record is code its own spec's review never reads. Neither is a reopen or a review run the option would start."
    decided-at: 2026-12-05T18:07:47Z
    decided-by: rule
  - key: decision-reasons — Resolved Question on a commit that marks no task done and carries no tag rejects the previous division by its 537 spec-path reviews against 46; the reason is review runs owed, lower confidence for the same reason.
    outcome: waived
    reason: "The counts are the division's own outcome, how much code `done` specs a commit only swept would review in place of the spec whose work it was, and the Resolved Question states what the chosen division gives up: a `done` spec whose plan lists code a commit changed beside an open spec does not review it."
    decided-at: 2026-12-05T18:07:47Z
    decided-by: rule
---

# Analysis — 083-commit-attribution

## Summary

0 hard-fail, 0 blocking, 4 advisory; not blocking. 3 unexamined target(s). Dispositions: 2 fixed, 0 deferred, 4 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- artifact-size — `specs/083-commit-attribution/spec.md` is 51319 bytes, 2 read pages at the 50000-byte read size — `specs/083-commit-attribution/spec.md` — **waived**: The spec is 1,319 bytes (2.6%) past one read page, holding one rule, whose change a commit is, across its Behavior, Edge Cases and 21 criteria each with its fixture, and the Resolved Questions that keep the measurements the rule was chosen by. No mechanical edit brings it under: a cut needs a judgment of which required content goes, and the read size is an advisory bound on reading cost, not a defect (constitution §text-first-artifacts). (decided by the rule)
- decision-reasons — §One home for the rule passes over "a replacing criterion" for 081's AC13 because it "reopened 081 for a review and an analysis": the reopen and review run is the whole stated reason; state the result that option would have delivered and what the chosen one gives up. — `specs/083-commit-attribution/plan.md` — **waived**: The decision is the operator's, adopted 2026-12-04, and the record states the result the chosen option gives up: 081 stays `done` and only its next review judges AC13's corrected text, where the replacing criterion passed over would have been judged by a review before 081 returned to `done`. Re-deciding it is the operator's, and this finding asks only a re-examination. (decided by the rule)
- decision-reasons — Resolved Question "Does attribution read a commit's message at all?" rejects reading no message and the tag-before-tree order chiefly by duplicate-review counts (1,492 against 238; 90, 332 and 0); the reason is review runs started, lower confidence since the code being read twice is a result too. — `specs/083-commit-attribution/spec.md` — **waived**: The counts measure the attribution rule's own outcome, which specs' reviews read a commit's code: a path read by two specs' reviews is code reviewed by a spec that did not write it, as the Motivation records, and one left to the project record is code its own spec's review never reads. Neither is a reopen or a review run the option would start. (decided by the rule)
- decision-reasons — Resolved Question on a commit that marks no task done and carries no tag rejects the previous division by its 537 spec-path reviews against 46; the reason is review runs owed, lower confidence for the same reason. — `specs/083-commit-attribution/spec.md` — **waived**: The counts are the division's own outcome, how much code `done` specs a commit only swept would review in place of the spec whose work it was, and the Resolved Question states what the chosen division gives up: a `done` spec whose plan lists code a commit changed beside an open spec does not review it. (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- not-a-live-claim: 3

## Fixed in this run

- grounding — §Reading the tag states "`regex` is already a runtime dependency" as fact about the existing runtime with no citation (no Cargo.toml reference) and no assumption marker. — `specs/083-commit-attribution/plan.md` — **fixed** (decided by the rule)
- grounding — §Names that are not UTF-8 states "every release target being Unix" as fact about the existing build matrix with no citation to the release workflow or target list and no assumption marker. — `specs/083-commit-attribution/plan.md` — **fixed** (decided by the rule)

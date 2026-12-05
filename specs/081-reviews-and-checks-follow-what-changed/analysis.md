---
spec: 081-reviews-and-checks-follow-what-changed
last-run: 2026-12-05T16:25:50Z
analyzed-against: 92953203b3c2edc97710828dc282d43b7039563d
hard-fail: 0
blocking-findings: 0
advisory: 4
unexamined: 12
analyzed-digest:
  plan.md: 86240f253bfc357fd0cfa38f44b5f4377c1e75369d8db9b1c280fc631981e3f7
  review.md: 7d328eb8dd43ec563e387fb63de57d415710141160c7bea01c5637dfc6a047bf
  spec.md: ae5eef8f81a2b8c2fdc6990bfcb18ecd0eae73f3b89e653c862c61ffeb32821e
  tasks.md: 49fddc037148a53ed1bd3b3522e5dcb6b822001a947feca6bd56202d78e68fd5
unexamined-by-reason:
  anchor-target-unjudgeable: 1
  not-a-live-claim: 3
  root-absent: 6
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
  "plan.md#081 — Reviews and checks follow what changed Plan": ae198869de495c50
  "plan.md#AC15 and AC16 are additive": b355f096fb4c7430
  "plan.md#Affected Files": c6ebd9b72acf474e
  "plan.md#Attribution": 646b56965f1e6674
  "plan.md#Check selection in this repository's CI": 501fcfcaacdddb4b
  "plan.md#Cross-spec impact": 3e3e4630a9a2dd19
  "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)": e31e685b9ab99966
  "plan.md#One rule per tree decides what is code": 2a3b5a87fd75c630
  "plan.md#Overview": 763a0bbf4bb8938f
  "plan.md#Retiring `check-review-freshness` and Family 19": d241e7a511af75ad
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The artifact set is one predicate": 4ad04b76f0eb2ac9
  "plan.md#The change is breaking": d10581df2df11260
  "plan.md#The gate": 10d7a57819ae5ef1
  "plan.md#The governing text": f02cdbdf68b14e70
  "plan.md#The governing text for AC15 and AC16": a2e0b532d5767487
  "plan.md#Trade-offs": 9beac359ae1c5dcb
  "plan.md#What makes a review owed": 4bf64f0f454490b1
  "plan.md#What the installer writes is a compiled set (AC15)": 629efb21e9eb15f6
  "plan.md#`unread`": 64565042e9ba0a54
  "spec.md": 092b0505f5b124ba
  "spec.md#081 — Reviews and checks follow what changed": 1d613e5b6e85560b
  "spec.md#Acceptance Criteria": 688bdde88dfdddfb
  "spec.md#Applicable Rules": 8f8629c231ea37ed
  "spec.md#Behavior": 6a52366a87d6cbda
  "spec.md#Edge Cases": 4cd1eeb51f484b6d
  "spec.md#Motivation": b14c603847baf514
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": a097c5274843dced
  "spec.md#See also": dd95a8a192fa0afd
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#The change is breaking"}
  BE-DEPS-007: {verdict: addressed, cite: "plan.md#Check selection in this repository's CI"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#The gate"}
  BE-SCHEMA-002: {verdict: addressed, cite: "plan.md#The change is breaking"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  CFG-CONST-004: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#The governing text for AC15 and AC16"}
  CFG-ENV-005: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#One rule per tree decides what is code"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#One rule per tree decides what is code"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "plan.md#One rule per tree decides what is code"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#What the installer writes is a compiled set (AC15)"}
  QUAL-GROUND-001: {verdict: addressed, cite: "plan.md#What the installer writes is a compiled set (AC15)"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#What the installer writes is a compiled set (AC15)"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#Check selection in this repository's CI"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 4
  undispositioned: 0
decisions:
  - key: "decision-reasons — Resolved Question 'Do the paths the installer writes count as code?': rejecting 'keeping them code' rests on it owing a project review per update (3 of 4 releases), the review run the option starts, not on a result it gives up."
    outcome: waived
    reason: The Resolved Question states what keeping them code would deliver and the chosen option gives up, its 'What this gives up' (a hand edit to an unpinned installer-written file is read by no review), so the review per update is one cost beside a stated result, as Decision reasons' fix asks; decided 2026-12-03, the agent's recommendation adopted by the operator.
    decided-at: 2026-12-04T03:29:10Z
    decided-by: rule
  - key: "decision-reasons — Resolved Question 'Does AC15 cover the Pi layout?': both rejected options (Pi rows without the cleanup glob; claude-style alone) are rejected for the project review each would owe, a review-run cost."
    outcome: waived
    reason: The Resolved Question states what either rejected option would deliver and the chosen one gives up, its 'What this gives up' (a hand edit to an unpinned {project}-*.md prompt is read by no review), so the review each would owe is one cost beside a stated result, as Decision reasons' fix asks; decided 2026-12-03, the agent's recommendation adopted by the operator.
    decided-at: 2026-12-04T03:29:10Z
    decided-by: rule
  - key: "grounding — §The change is breaking states the tools' schemas \"are generated from their Args and Result types in runtime/src/schema/primitives.rs through schemars\" with a file but no symbol, command or substantiating artifact (§Grounding, advisory; low confidence)."
    outcome: waived
    reason: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it
    decided-at: 2026-12-05T16:25:50Z
    decided-by: rule
  - key: "grounding — §The change is breaking states compute-review-scope answered review-owed: true at 6158d7df for a path outside every spec's directory such as a rule file, .ductus/ or AGENTS.md, citing the Motivation measurement, which covers scenario/data-model edits and not those paths (§Grounding, advisory; low confidence)."
    outcome: waived
    reason: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it
    decided-at: 2026-12-05T16:25:50Z
    decided-by: rule
---

# Analysis — 081-reviews-and-checks-follow-what-changed

## Summary

0 hard-fail, 0 blocking, 4 advisory; not blocking. 12 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 4 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — §The change is breaking states the tools' schemas "are generated from their Args and Result types in runtime/src/schema/primitives.rs through schemars" with a file but no symbol, command or substantiating artifact (§Grounding, advisory; low confidence). — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **waived**: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it (decided by the rule)
- grounding — §The change is breaking states compute-review-scope answered review-owed: true at 6158d7df for a path outside every spec's directory such as a rule file, .ductus/ or AGENTS.md, citing the Motivation measurement, which covers scenario/data-model edits and not those paths (§Grounding, advisory; low confidence). — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **waived**: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it (decided by the rule)
- decision-reasons — Resolved Question "Do the paths the installer writes count as code?" rejects keeping them code because it "owes a project review per update"; the review owed is the stated reason, and the result given up (a review reading the adopter's own edits to those files) is unstated. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **waived**: The Resolved Question states what keeping them code would deliver and the chosen option gives up, its 'What this gives up' (a hand edit to an unpinned installer-written file is read by no review), so the review per update is one cost beside a stated result, as Decision reasons' fix asks; decided 2026-12-03, the agent's recommendation adopted by the operator. (decided by the rule)
- decision-reasons — Resolved Question "Does AC15 cover the Pi layout?" rejects Pi's rows without the cleanup glob and the claude-style layout alone each because they owe a project review (one per retiring release, one per /ductus update); the review run is the reason, not a result. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **waived**: The Resolved Question states what either rejected option would deliver and the chosen one gives up, its 'What this gives up' (a hand edit to an unpinned {project}-*.md prompt is read by no review), so the review each would owe is one cost beside a stated result, as Decision reasons' fix asks; decided 2026-12-03, the agent's recommendation adopted by the operator. (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- anchor-target-unjudgeable: 1
- not-a-live-claim: 3
- root-absent: 6
- ships-to-adopter: 2

## Fixed in this run

*None.*

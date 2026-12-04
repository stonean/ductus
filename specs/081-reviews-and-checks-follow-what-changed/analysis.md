---
spec: 081-reviews-and-checks-follow-what-changed
last-run: 2026-12-04T03:29:10Z
analyzed-against: fb6ec7fa18dedf7745d9a10333b1136440d8ca40
hard-fail: 0
blocking-findings: 0
advisory: 2
unexamined: 12
analyzed-digest:
  plan.md: 4692707aacc6a421ce8f8abef50a713e9133aacaeb19eb30797ee4b0fc0607fa
  review.md: 71831623c5f1a9034bb5e0b2ae678f43b697c6112a9f79a39cc89bbd4e4ffd07
  spec.md: 8e30921592521ca5f477583750945226528868f42861d9dae8e61d28f2384bbd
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
  "plan.md#Affected Files": d912124ac63f74fa
  "plan.md#Attribution": 2b5a3792f92d1527
  "plan.md#Check selection in this repository's CI": 501fcfcaacdddb4b
  "plan.md#Cross-spec impact": 3e3e4630a9a2dd19
  "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)": e31e685b9ab99966
  "plan.md#One rule per tree decides what is code": 2a3b5a87fd75c630
  "plan.md#Overview": 10c86c0807cd1b33
  "plan.md#Retiring `check-review-freshness` and Family 19": d241e7a511af75ad
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The artifact set is one predicate": 4ad04b76f0eb2ac9
  "plan.md#The change is breaking": 62bc6abcb21c0582
  "plan.md#The gate": 10d7a57819ae5ef1
  "plan.md#The governing text": c96751d627e22626
  "plan.md#The governing text for AC15 and AC16": a2e0b532d5767487
  "plan.md#Trade-offs": 9beac359ae1c5dcb
  "plan.md#What makes a review owed": 4bf64f0f454490b1
  "plan.md#What the installer writes is a compiled set (AC15)": 629efb21e9eb15f6
  "plan.md#`unread`": 64565042e9ba0a54
  "spec.md": c94ebcb8312b0e6a
  "spec.md#081 — Reviews and checks follow what changed": 1d613e5b6e85560b
  "spec.md#Acceptance Criteria": 76c9722de8037612
  "spec.md#Applicable Rules": 8f8629c231ea37ed
  "spec.md#Behavior": bb19eada59e49eb2
  "spec.md#Edge Cases": 4a6490c37b34126c
  "spec.md#Motivation": b14c603847baf514
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": a097c5274843dced
  "spec.md#See also": 2eb82e3f32338a5c
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#AC15 and AC16 are additive"}
  BE-DEPS-007: {verdict: addressed, cite: "plan.md#Check selection in this repository's CI"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  BE-INPUT-008: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#One rule per tree decides what is code"}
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
  fixed: 9
  deferred: 0
  waived: 2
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
---

# Analysis — 081-reviews-and-checks-follow-what-changed

## Summary

0 hard-fail, 0 blocking, 2 advisory; not blocking. 12 unexamined target(s). Dispositions: 9 fixed, 0 deferred, 2 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- decision-reasons — Resolved Question 'Do the paths the installer writes count as code?': rejecting 'keeping them code' rests on it owing a project review per update (3 of 4 releases), the review run the option starts, not on a result it gives up. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **waived**: The Resolved Question states what keeping them code would deliver and the chosen option gives up, its 'What this gives up' (a hand edit to an unpinned installer-written file is read by no review), so the review per update is one cost beside a stated result, as Decision reasons' fix asks; decided 2026-12-03, the agent's recommendation adopted by the operator. (decided by the rule)
- decision-reasons — Resolved Question 'Does AC15 cover the Pi layout?': both rejected options (Pi rows without the cleanup glob; claude-style alone) are rejected for the project review each would owe, a review-run cost. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **waived**: The Resolved Question states what either rejected option would deliver and the chosen one gives up, its 'What this gives up' (a hand edit to an unpinned {project}-*.md prompt is read by no review), so the review each would owe is one cost beside a stated result, as Decision reasons' fix asks; decided 2026-12-03, the agent's recommendation adopted by the operator. (decided by the rule)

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

- grounding — Resolved Questions, 'May a project declare paths that are not code?': the claim that since 084 such a path also owes a review and, under `[review] unreviewed-push = "block"`, stops the push is stated as fact with no file-and-symbol or spec-section citation (084 is named in prose only). — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Check selection in this repository's CI: 'the crate has no `build.rs` and `runtime/src` holds one `include_str!` ... no `include_bytes!`' cites only 're-checked at 033's review', no command or file that substantiates it. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- plan-consistency — Technical Decision '`unread`' states what write-review records and refuses but gives no reason for recording it. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed**
- grounding — Resolved Questions, 'Do the paths the installer writes count as code?': '.markdownlint-cli2.jsonc is the shipped source' in this repository cited nothing; it now cites ductus.md's shared-files table. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, 'Where do AC15 and AC16 land?': the owners named for cross-spec-impact (022, 050, 019) cited no source; each now cites AGENTS.md's shared-surface rule, the constitution's drift-prevention table or 019's signpost. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Edge Cases, 'A commit naming no spec touches no spec directory': the framework(bootstrap) example cited no commit; it now cites 0afc0c00. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Attribution: the table's row for a commit naming no spec described 079's rule with no citation; it now cites 079's AC6. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — What the installer writes is a compiled set (AC15): that an adopter's manifest has no destination under framework/ cited no source; it now cites ductus.md's tables. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — The governing text: the constitution's 50,000-byte ceiling at fa4b0dd2 cited no source, beside the 49,000-byte one at 176aa024; it now cites lint-governing-size.sh's CEILINGS at fa4b0dd2. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)

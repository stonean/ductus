---
spec: 086-review-records-hold-only-what-their-scope-judged
last-run: 2026-12-05T16:25:54Z
analyzed-against: 92953203b3c2edc97710828dc282d43b7039563d
hard-fail: 0
blocking-findings: 0
advisory: 2
unexamined: 0
analyzed-digest:
  plan.md: be6cad384dbadb3da813ff7872cf1b3ca29759de137378b256d8a7338a30d4dd
  review.md: 1765b3652587bc2683a1a787bd08fdf27d883c6f528ffc9787477d9df083ef63
  spec.md: a6f21f6f71ed6804428af3fb7bab440b3bbe6b72d16f20fe476ed22fe5503014
  tasks.md: 8141ad7c150237fbc192d5dc73aba8a967a67867550f499d44d9e817f3225af5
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
  "plan.md#086 — Review records hold only what their scope judged Plan": 8426b6432a9e578b
  "plan.md#A first review reads what the spec's commits changed (AC6)": 7ff688179913aa24
  "plan.md#Affected Files": e2e3d8f9b252ecef
  "plan.md#Compatibility": 0a3c551ab293dfd9
  "plan.md#Cross-spec impact": e6a282e6d6cede9f
  "plan.md#Data Model": 9286be7a1e099bf4
  "plan.md#Implementation follows 084's `done`": 43ca9da3263b899f
  "plan.md#One definition of \"belongs\"": b020de473839e6cf
  "plan.md#Overview": 45db8bf4e59f3096
  "plan.md#Review drops what does not belong (AC2, AC3, AC4)": 5db8fb194236c3ed
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Trade-offs": b53ae273034cfeeb
  "plan.md#`/prune` runs it": 4952592f8a6b9c9f
  "plan.md#`prune-review` reduces a record between reviews (AC3, AC5)": 255f78dd24873ffa
  "plan.md#`write-review` refuses an outcome outside the scope (AC1)": 57feb64970fba378
  "spec.md": 4a676fcbb33f82c9
  "spec.md#086 — Review records hold only what their scope judged": 285fa108c76f77af
  "spec.md#Acceptance Criteria": 8be186cb577c28fb
  "spec.md#Applicable Rules": 8385b0762ee2fcb4
  "spec.md#Behavior": 01018f96668cf0f8
  "spec.md#Cost": 1c2184f5bfc9c0f3
  "spec.md#Edge Cases": 562d594ba4187e75
  "spec.md#Motivation": d47d1ee5bcb4c562
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 63ff6d473f436806
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Compatibility"}
  BE-COND-001: {verdict: addressed, cite: "plan.md#`prune-review` reduces a record between reviews (AC3, AC5)"}
  BE-ERR-002: {verdict: addressed, cite: "plan.md#`write-review` refuses an outcome outside the scope (AC1)"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#`prune-review` reduces a record between reviews (AC3, AC5)"}
  BE-LOCK-001: {verdict: addressed, cite: "plan.md#`prune-review` reduces a record between reviews (AC3, AC5)"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#Review drops what does not belong (AC2, AC3, AC4)"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#`prune-review` reduces a record between reviews (AC3, AC5)"}
  BE-TXN-002: {verdict: addressed, cite: "plan.md#`prune-review` reduces a record between reviews (AC3, AC5)"}
  BE-TXN-004: {verdict: addressed, cite: "spec.md#Edge Cases"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "plan.md#Review drops what does not belong (AC2, AC3, AC4)"}
  QUAL-DELEG-001: {verdict: addressed, cite: "spec.md#Applicable Rules"}
  QUAL-TEST-001: {verdict: addressed, cite: "spec.md#Applicable Rules"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 2
  undispositioned: 0
decisions:
  - key: "grounding — Resolved Questions, 'A file belongs to a spec' (Rejected clause): states as fact that the run's `excluded` set 'never drops a decision on a file untouched in the window', with no file-and-symbol citation (§Grounding (advisory))."
    outcome: waived
    reason: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it
    decided-at: 2026-12-05T16:25:54Z
    decided-by: rule
  - key: "grounding — Technical Decisions, Compatibility: 'version reads 0.64.0' is stated as fact about the runtime with no citation to the file it is read from (only a pointer to 087's plan) (§Grounding (advisory))."
    outcome: waived
    reason: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it
    decided-at: 2026-12-05T16:25:54Z
    decided-by: rule
---

# Analysis — 086-review-records-hold-only-what-their-scope-judged

## Summary

0 hard-fail, 0 blocking, 2 advisory; not blocking. 0 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 2 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Resolved Questions, 'A file belongs to a spec' (Rejected clause): states as fact that the run's `excluded` set 'never drops a decision on a file untouched in the window', with no file-and-symbol citation (§Grounding (advisory)). — `specs/086-review-records-hold-only-what-their-scope-judged/spec.md` — **waived**: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it (decided by the rule)
- grounding — Technical Decisions, Compatibility: 'version reads 0.64.0' is stated as fact about the runtime with no citation to the file it is read from (only a pointer to 087's plan) (§Grounding (advisory)). — `specs/086-review-records-hold-only-what-their-scope-judged/plan.md` — **waived**: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

*None — every target was examined.*

## Fixed in this run

*None.*

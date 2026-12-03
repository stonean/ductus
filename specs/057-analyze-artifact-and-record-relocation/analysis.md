---
spec: 057-analyze-artifact-and-record-relocation
last-run: 2026-12-03T22:39:39Z
analyzed-against: f026dbcb6b5d9b824d01ded4fdc06c033776d023
hard-fail: 0
blocking-findings: 0
advisory: 4
unexamined: 4
analyzed-digest:
  data-model.md: 7bd4c85d0f291f19a1bbcc0da879249407b450f1f3822d0f1cbec0302832701d
  plan.md: d50591541264f72abac56d394aafca347ff3550e1616dc41095fda1c928c2642
  review.md: 3b82385de2dc22ef015f7be566add749b95ca2a81065ff38e2b851a2c5d8aa21
  scenarios/a-merge-carries-each-keys-whole-value.md: c0cc9145d9f13e8deb06d0befe848a21bcd48b3c6d6ad24cba2ae2e648fc4138
  spec.md: bef43b3fa72178f84114a3394ecf2b8901a17b810290b0334bf0515e66e51af8
  tasks.md: 95558b8a571c9a35e7a7f45c13dab463ce8ea323e08fd3265bc4447cbd4b8d49
unexamined-by-reason:
  not-a-live-claim: 3
  root-absent: 1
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
  "data-model.md#057 — Analyze artifact and record relocation Data Model": a62b7b413f1a57e0
  "data-model.md#Analyze record — `specs/{feature}/analysis.md` frontmatter": 2387e89b46340c2e
  "data-model.md#Errors": 36962a2c4c27b88b
  "data-model.md#Review record — `specs/{feature}/review.md` frontmatter": c26871a4c306bf38
  "data-model.md#`Frontmatter` — `specs/{feature}/spec.md`": 9d2c97ba75038a50
  "data-model.md#`analysis.md` body": 95b8c30d9fe67db2
  "data-model.md#`relocate-audit-records` result": 43976c80589e9dc7
  "plan.md": e3b0c44298fc1c14
  "plan.md#057 — Analyze artifact and record relocation Plan": 5f412a66a098d9f3
  "plan.md#Affected Files": bf6e6e59e33027f2
  "plan.md#No dual-read window": 26f312cad975e814
  "plan.md#One timestamp name: `last-run` on both records": fc49ca066dd49268
  "plan.md#Overview": 55724f0ebe2da97c
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The CI step borrows Family 37's baseline, because that predicate cannot go vacuous": 58bb132507ee0a64
  "plan.md#The constitution moves first, and it declares more than it relocates": 8e06d0bc7e156951
  "plan.md#The corpus sweep is a primitive, invoked per spec": deef5da16da253d7
  "plan.md#The migration must not reopen a `done` spec": 72f75bdd3945f88e
  "plan.md#Trade-offs": 95ef168e8ef667d3
  "plan.md#Two digest subject sets: one exclusion moves, one exclusion's *rationale* lapses": 8e62fc2fd29fdeab
  "plan.md#Why the runtime work is sequenced additively": c69ec74d3647786c
  "plan.md#`ReviewBlock` and `AnalyzeBlock` keep their shape and change their owner": 791eb6f3f105523c
  "plan.md#`check-review-agreement` is deleted, not re-pointed": 5aa21f681b6a89cc
  "scenarios/a-merge-carries-each-keys-whole-value.md": 50d3794a575f214e
  "scenarios/a-merge-carries-each-keys-whole-value.md#A-merge-carries-each-keys-whole-value": eba1f49caaafcb92
  "scenarios/a-merge-carries-each-keys-whole-value.md#Behavior": 55988a75859ab6d6
  "scenarios/a-merge-carries-each-keys-whole-value.md#Context": 15114ea584928114
  "scenarios/a-merge-carries-each-keys-whole-value.md#Edge Cases": 489f80f0226f014c
  "scenarios/a-merge-carries-each-keys-whole-value.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-merge-carries-each-keys-whole-value.md#Resolved Questions": b5f7b98fb3491576
  "spec.md": 46dcd826d95c9a9d
  "spec.md#057 — Analyze artifact and record relocation": 5968f3c2575382bb
  "spec.md#Acceptance Criteria": 7eaa52dd69c4d719
  "spec.md#Applicable Rules": a15605eb9eaf0b51
  "spec.md#Behavior": b9e0dbb438dbb10f
  "spec.md#Motivation": 4b052132b580ac6b
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 0c43c381cdb744fb
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Trade-offs"}
  BE-INPUT-004: {verdict: addressed, cite: "data-model.md#`relocate-audit-records` result"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "data-model.md#`relocate-audit-records` result"}
  BE-TXN-002: {verdict: addressed, cite: "plan.md#The corpus sweep is a primitive, invoked per spec"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Applicable Rules"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 2
  deferred: 0
  waived: 4
  undispositioned: 0
decisions:
  - key: grounding — Motivation states as fact that the audit family resolving `reviewed-against` never compares the counts on either side, naming no file, symbol or command for that audit family (Grounding advisory).
    outcome: waived
    reason: A dated historical account of the pre-relocation state this spec removed (the retired check-review-agreement and its audit family), which no command can reproduce now; it motivates the change and gates no criterion.
    decided-at: 2026-11-19T22:51:38Z
    decided-by: rule
  - key: grounding — The sequencing section states that three raw parsers own `waivers` with `#[serde(flatten)]` and that `schema/primitives.rs` carries no `serde_norway::Value`, without naming the three parsers or a command that substantiates it (Grounding advisory).
    outcome: waived
    reason: A rationale for a task ordering already delivered, recording why the waivers field stayed open-schema; the claim names the field and the file it concerns, a search for serde(flatten) in runtime/src/primitives finds the parsers, and no criterion depends on it.
    decided-at: 2026-11-19T22:51:38Z
    decided-by: rule
  - key: grounding — Motivation states 'every one of those 54 specs carried a review.md' as fact about the corpus with no command or query cited (§Motivation).
    outcome: waived
    reason: a count of the pre-relocation corpus, which the Motivation scopes to the 54 spec directories at the time of writing; the migration it motivated has since rewritten every record, so re-deriving it is a history read outside analyze's scope, and no gate or criterion acts on it
    decided-at: 2026-12-03T22:39:39Z
    decided-by: rule
  - key: grounding — Technical Decisions says 'a probe against real spec 047 showed' every pre-migration spec has a review.md, citing no command or output (§The corpus sweep... 'It merges; it does not refuse').
    outcome: waived
    reason: an implementation-time observation of the pre-migration tree, which the migration it explains has since changed, so no command reproduces it now; the merge behavior it motivated is AC10's and AC20's, and nothing gates on the probe
    decided-at: 2026-12-03T22:39:39Z
    decided-by: rule
---

# Analysis — 057-analyze-artifact-and-record-relocation

## Summary

0 hard-fail, 0 blocking, 4 advisory; not blocking. 4 unexamined target(s). Dispositions: 2 fixed, 0 deferred, 4 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Motivation states 'every one of those 54 specs carried a review.md' as fact about the corpus with no command or query cited (§Motivation). — `specs/057-analyze-artifact-and-record-relocation/spec.md` — **waived**: a count of the pre-relocation corpus, which the Motivation scopes to the 54 spec directories at the time of writing; the migration it motivated has since rewritten every record, so re-deriving it is a history read outside analyze's scope, and no gate or criterion acts on it (decided by the rule)
- grounding — Motivation states 'every gate reads exactly one of the two files' (check-review-gate and analyze's drift check read the block) with no file-and-symbol citation (§Motivation). — `specs/057-analyze-artifact-and-record-relocation/spec.md` — **waived**: A dated historical account of the pre-relocation state this spec removed (the retired check-review-agreement and its audit family), which no command can reproduce now; it motivates the change and gates no criterion. (decided by the rule)
- grounding — Technical Decisions claims 'three raw parsers own [waivers] with #[serde(flatten)]' without naming the three parsers (§`ReviewBlock` and `AnalyzeBlock`... / sequencing correction). — `specs/057-analyze-artifact-and-record-relocation/plan.md` — **waived**: A rationale for a task ordering already delivered, recording why the waivers field stayed open-schema; the claim names the field and the file it concerns, a search for serde(flatten) in runtime/src/primitives finds the parsers, and no criterion depends on it. (decided by the rule)
- grounding — Technical Decisions says 'a probe against real spec 047 showed' every pre-migration spec has a review.md, citing no command or output (§The corpus sweep... 'It merges; it does not refuse'). — `specs/057-analyze-artifact-and-record-relocation/plan.md` — **waived**: an implementation-time observation of the pre-migration tree, which the migration it explains has since changed, so no command reproduces it now; the merge behavior it motivated is AC10's and AC20's, and nothing gates on the probe (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- not-a-live-claim: 3
- root-absent: 1

## Fixed in this run

- grounding — Behavior states the shipped CI template skips any spec with no `review:` block without naming the file or step (§Behavior, 'The CI gate is rewritten'); the plan cites adopter-generators.yml but the spec does not. — `specs/057-analyze-artifact-and-record-relocation/spec.md` — **fixed** (decided by the rule)
- stale-claim — Behavior, 'Documentation moves with the record': 'Twelve documents describe the blocks today' stated the pre-relocation state as current, though the relocation moved every one of them off the spec.md blocks — `specs/057-analyze-artifact-and-record-relocation/spec.md` — **fixed** (decided by the rule)

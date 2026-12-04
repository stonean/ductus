---
spec: 081-reviews-and-checks-follow-what-changed
last-run: 2026-12-04T01:54:38Z
analyzed-against: c906f7e4123e1e6efe82609c2d87041e42cd473c
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 12
analyzed-digest:
  plan.md: 11487db87e4cbdc934ed67d0d7e546cdf90e7003ce6e3efacb218a2d38822019
  review.md: f3d659d9219c6ced4e9b651770d99b94485d5c142b4493f8d12b87a6e8fb0a66
  spec.md: fce7c322ceb458b43a6ff7138e755b66af59ca531ac45982aad259b580c634ef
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
  "plan.md#Attribution": 708633afc3846700
  "plan.md#Check selection in this repository's CI": 13b4caf2fe52ab66
  "plan.md#Cross-spec impact": 3e3e4630a9a2dd19
  "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)": e31e685b9ab99966
  "plan.md#One rule per tree decides what is code": f620bff2830cc60d
  "plan.md#Overview": 10c86c0807cd1b33
  "plan.md#Retiring `check-review-freshness` and Family 19": d241e7a511af75ad
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The artifact set is one predicate": 4ad04b76f0eb2ac9
  "plan.md#The change is breaking": 62bc6abcb21c0582
  "plan.md#The gate": 10d7a57819ae5ef1
  "plan.md#The governing text": 7c5c31dedad66184
  "plan.md#The governing text for AC15 and AC16": a2e0b532d5767487
  "plan.md#Trade-offs": 9beac359ae1c5dcb
  "plan.md#What makes a review owed": 4bf64f0f454490b1
  "plan.md#What the installer writes is a compiled set (AC15)": 446dc056df226965
  "plan.md#`unread`": 7396f1d1db047ff8
  "spec.md": c94ebcb8312b0e6a
  "spec.md#081 — Reviews and checks follow what changed": 1d613e5b6e85560b
  "spec.md#Acceptance Criteria": 76c9722de8037612
  "spec.md#Applicable Rules": 8f8629c231ea37ed
  "spec.md#Behavior": bb19eada59e49eb2
  "spec.md#Edge Cases": adf4b436fc9cdad0
  "spec.md#Motivation": b14c603847baf514
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 50a10b8c5a502e12
  "spec.md#See also": 2eb82e3f32338a5c
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#The change is breaking"}
  BE-DEPS-007: {verdict: addressed, cite: "plan.md#Check selection in this repository's CI"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  BE-INPUT-008: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#One rule per tree decides what is code"}
  BE-SCHEMA-002: {verdict: addressed, cite: "plan.md#The change is breaking"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  CFG-CONST-004: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#One rule per tree decides what is code"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#The governing text for AC15 and AC16"}
  CFG-ENV-005: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#Declared paths: `[[review.exempt-paths]]` (AC16)"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#One rule per tree decides what is code"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Applicable Rules"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#What the installer writes is a compiled set (AC15)"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#What the installer writes is a compiled set (AC15)"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#Check selection in this repository's CI"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 21
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 081-reviews-and-checks-follow-what-changed

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 12 unexamined target(s). Dispositions: 21 fixed, 0 deferred, 0 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

*None.*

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

- grounding — Motivation, An adopter's report: 'The report matched ductus-v0.59.11: its constitution still prescribed the flip, and it lacked review-owed' states what that release held as fact with no file, command or tag-show citation. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Check-unreviewed-code results (Results bullet): 'The hooks pass stderr through unparsed' asserts how the existing hooks behave with no file reference. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — Parity test bullet under 'What the installer writes is a compiled set': '`runtime.yml` already runs on `framework/bootstrap/ductus.md`' asserts the workflow's current path filter with no citation to its paths list. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Check selection in this repository's CI (borderline): 'That includes the ones `scripts/lint-procedure-parseability.sh` and `scripts/audit/check-zero.sh` run themselves' asserts those scripts call `cargo build`, with no command or line-free symbol cited; Trade-offs, Caching only the release binary, repeats it. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Check selection in this repository's CI (borderline): 'which `runtime-currency.yml` runs every Monday' asserts the workflow's schedule, citing only the script it runs. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — Motivation, Runtime builds on spec-only pushes: '`.github/workflows/generators.yml` filtered by path only on pull requests' and 'Both cached `runtime/target` under a key of `Cargo.lock` alone' state what the workflows held with no citation to their `on:` and `key:`. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Motivation, Runtime builds on spec-only pushes: 'the artifact checks they ran are run by the runtime' gives the reason for the compile with no source. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Motivation, Runtime builds on spec-only pushes: '`AGENTS.md` then had each run read before `done` or a tag' cites no rule. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Motivation, An adopter's report: 'On the interactive path no primitive listed the rules, and nothing counted the rules a host left unjudged' states runtime behaviour at the reported release with no citation. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, Which paths are the project's artifacts: 'a project's own `docs/` is code here, so it still runs code CI unless the project filters it' cites no workflow or rule. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, Do the paths the installer writes count as code: '(the CI template's hand-set `DUCTUS_VERSION`, a `[runtime] path` binary)' names no file. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, What pattern syntax do AC16's entries take: 'a gitignore-style matcher, which adds a crate the runtime does not carry' cites no manifest. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, Why split from review-and-analysis-work-converges: '079 reopens either way, since its AC4 annotation names a stale digest' quotes no text and names no commit. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, For a commit's paths, which tree: '`write-review`'s project scope shares `check-unreviewed-code`'s functions' names no symbol. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, Is an AC16 entry bounded: 'since nothing reaches `done` without both records' cites no gate check. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, Which paths are the project's artifacts: 'In this repository `framework/` is the product' cites no source. — `specs/081-reviews-and-checks-follow-what-changed/spec.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, The change is breaking: '`compute-review-scope` answers `review-owed: false` ... where it answered `true`' states prior behaviour with no commit or measurement cited. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, What the installer writes is a compiled set, and Trade-offs: 'an adopter's tree holds no `framework/bootstrap/ductus.md`' states it with no source. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Agents and layouts: 'That file's test already holds the `config_dir` column to §Agent Registry' names no test. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Retiring `check-review-freshness` and Family 19: 'Its other case, a record that could not be compared, depended on the same digest' cites nothing and overstates, since an unparseable record was that case too. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Attribution: '`attribute_window`'s one caller is `compute-review-scope`' states it with no method. — `specs/081-reviews-and-checks-follow-what-changed/plan.md` — **fixed** (decided by the rule)

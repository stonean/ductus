---
spec: 025-rule-opt-out
last-run: 2026-12-18T17:12:31Z
analyzed-against: cadcc5bd9964b2aad78f47831bc80bc85395ea61
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 9
analyzed-digest:
  plan.md: 97e73d75e71cb6088f8b2f8bb4183af544e01a7e0fd52f37bc9807f0c289d153
  review.md: c61b908dc980f2d91d4de7f905cb03bcb74472a72347e0c87c490a1e4efdfda4
  scenarios/a-malformed-disabled-entry-fails-fast.md: 2c8cdef7961d88bdad1855cc774ca812583a0ae13d74ee033efd7c36a1c7575f
  spec.md: 199cf76706fafaaf5e7aa2527baad6ea430a07fd8a9ee693be1783cbfff2fbfb
  tasks.md: e7da8a638684623d0570b346bc9d6cd791af8667d327dc7a46998179070c57a6
unexamined-by-reason:
  never-existed: 1
  not-a-live-claim: 7
  root-absent: 1
rule-digest:
  accessibility-frontend.md: 20fb956e35bb749f061090adf631329bafe3e37662a4e47b0076b697784bbf50
  api-backend.md: 8e496f92a50b68b1ae8b1954e30a85dd142dc65d3b3882089f9c48560096d800
  concurrency-backend.md: 2650d82125bd67945fd327f7fb9f76c57ca10d165925733139afa3cd50562dd4
  configuration-cross.md: 050a5b8dd375fe4790f5d92753db27ae53ac730db1557cbee84b923b72499ca9
  observability-backend.md: 5bcb2fd18edbec49ac4d007deff21dbe838f5868039a77f98b3c6f443131ee47
  performance-backend.md: c3ef56bf285d3a2c368cf67f855951ab889dc9ee381bc5b9b10556beb55fa585
  performance-frontend.md: 892bcab669f003264587558fe8234c3efcdfd835e93b38c9eeb07060f1e9e037
  quality-cross.md: d43c791c0365f61ced787e152b9e4c68117040db196818846fa74041ecb220e2
  reliability-backend.md: 26c045df79b6a99319bd7dfa09490b4a2d5ac742eee70a6b3ad0235d49093d2a
  security-backend.md: c5e47af7136d57ef11eb97eae2e0cdb64d1ca30751f542b4d399afb33df730f8
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 688d1d86ece05da4ee067447d00f4f0e595e0111394ac77f9eefde8aa2402e46
section-digest:
  "plan.md": e3b0c44298fc1c14
  "plan.md#025 — Rule opt-out via `.ductus/config.toml` Plan": a655fa4cb2234464
  "plan.md#A hand-off to a disabled owner": 3d4ffdee4bf7e884
  "plan.md#A re-enabled rule or file owes a review (AC23)": b7146c4eb345a49b
  "plan.md#A review judges no disabled rule (AC11)": bd227e9bea00f5bf
  "plan.md#Affected Files": 04df1fe4bfe22055
  "plan.md#An analysis judges no disabled rule": 6601f5cdb7ea842c
  "plan.md#Analysis honors the list (AC10)": 5ec460518dd1d1b6
  "plan.md#Considered and rejected": 9e22b760fc54adf3
  "plan.md#Constitution edit": e6280e7350fa7177
  "plan.md#Cross-spec impact": a8558b6ecac7b7a2
  "plan.md#Data Model": 1f662ed264c24014
  "plan.md#Example TOML block": 8840d70cd17d4d2c
  "plan.md#Exit code invariance": 06862e0b330592be
  "plan.md#Known limitations": 40081ed4bf4f9d1f
  "plan.md#Notice ordering and whitespace handling": 1c7221fc8eb59b34
  "plan.md#One derivation of what is disabled": 136634b879d4bf58
  "plan.md#Overview": fa2c0bba3795df66
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Trade-offs": 6d48e49804e54ced
  "plan.md#Where the disabled list is consulted": 65c80230f71b6b2b
  "plan.md#`/ductus:status` integration": 2816126f6ac612f4
  "plan.md#`scripts/lint-ductus-toml.sh` — out of scope": c0fbf125ab480954
  "scenarios/a-malformed-disabled-entry-fails-fast.md": 5473ad62d52d0e72
  "scenarios/a-malformed-disabled-entry-fails-fast.md#A-malformed-disabled-entry-fails-fast": 1328f46bb8650253
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Behavior": d4cf38900169fd4f
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Context": 43648bdb796b6ad8
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Edge Cases": b9cba0fa39d6ba24
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Resolved Questions": b5f7b98fb3491576
  "spec.md": 4d8775e0b7131777
  "spec.md#025 — Rule opt-out via `.ductus/config.toml`": abc93a69c57f3463
  "spec.md#Acceptance Criteria": c0c8eb872fb6289d
  "spec.md#Affected files": 48bebfc5cbdde38c
  "spec.md#Motivation": 228ddbeea784ab8d
  "spec.md#Non-goals": f1d7518f36e14ce0
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 5060cf5301e15709
rule-verdicts:
  BE-CACHE-002: {verdict: addressed, cite: "plan.md#An analysis judges no disabled rule"}
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Exit code invariance"}
  BE-INPUT-011: {verdict: addressed, cite: "plan.md#Exit code invariance"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#One derivation of what is disabled"}
  CFG-CONST-001: {verdict: addressed, cite: "spec.md#Resolved Questions"}
  CFG-CONST-003: {verdict: addressed, cite: "spec.md#Resolved Questions"}
  CFG-CONST-004: {verdict: addressed, cite: "spec.md#Resolved Questions"}
  CFG-ENV-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Affected Files"}
  CFG-ENV-003: {verdict: addressed, cite: "plan.md#One derivation of what is disabled"}
  CFG-ENV-005: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  CFG-ENV-008: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  CFG-ENV-012: {verdict: addressed, cite: "spec.md#Resolved Questions"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "plan.md#A re-enabled rule or file owes a review (AC23)"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 13
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 025-rule-opt-out

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 9 unexamined target(s). Dispositions: 13 fixed, 0 deferred, 0 waived, 0 undispositioned.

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

- never-existed: 1
- not-a-live-claim: 7
- root-absent: 1

## Fixed in this run

- grounding — Resolved Questions, 'Which key carries a disabled rule': 'A runtime that predates the key reports it unknown and keeps judging the rule' states existing runtime behavior as fact with no file-and-symbol citation (the adjacent test name grounds only the entry-field claim). — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- grounding — Known limitations: 'write-review and compute-review-scope are given no stack' describes current primitive inputs as fact with no file, symbol or description cited. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Known limitations: 'a rule or rule file whose header gives it to /ductus:analyze alone ... no review loads' asserts how rule headers and review loading behave with no citation. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Known limitations: 'Neither /ductus:status nor check-unreviewed-code reports a review a re-enable owes on a done spec. Both read commits' asserts what two existing primitives read, with no citation to their descriptions or source. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Acceptance Criteria, AC3 note: 'because the directory is `specs/rules/` in an adopting project and `framework/rules/` here' states how the runtime resolves the rule-file directory with no symbol or description cited. — `specs/025-rule-opt-out/spec.md` — **fixed**
- grounding — Acceptance Criteria, AC3 note: 'no later spec countered this criterion' is an absence-in-history claim with no query (git log -S or a grep of specs/*/spec.md) stated. — `specs/025-rule-opt-out/spec.md` — **fixed**
- grounding — Acceptance Criteria, AC9: 'Spec 020 established this precedent for `[review] tech-stack-verified`' is a claim about another spec's content, not linked or cited to a section there. — `specs/025-rule-opt-out/spec.md` — **fixed**
- grounding — Resolved Questions, Splitting rule files instead: the rule-file split 'proposed on 2026-12-05' (six named files) is a historical claim with no commit, artifact or query cited. — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, A re-enabled rule or file owes a review (AC23), Cleared: 'just as a review clears `review-owed` once its record is committed' states existing compute-review-scope behaviour with no description, spec or symbol cited. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Affected Files, the invalidate_review / prune_review / relocate_audit_records row: 'These rewrite `review.md`'s frontmatter' states what three primitives do with no description or symbol cited. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Affected Files, the `framework/bootstrap/ductus.md` row, and Technical Decisions, Example TOML block: '`[workflows]`, since sunset by 043' states another spec's outcome with no link or section cited. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Exit code invariance: 'a configuration that returned a selection with a `malformed ...` notice now returns an error, and that notice form is gone' states prior and current behaviour with no test, scenario or symbol cited at that sentence. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- anchor — unresolved reference §Rules in specs/025-rule-opt-out/spec.md (An unknown or deprecated rule ID): the constitution's marker is §rules — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)

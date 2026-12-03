---
spec: 043-workflows-sunset
last-run: 2026-12-03T22:19:57Z
analyzed-against: 974182fc8b0699f6e2a04a2b158eb17a0c519c8d
hard-fail: 0
blocking-findings: 0
advisory: 5
unexamined: 11
analyzed-digest:
  plan.md: 95aaa385f724d6d2d7226af48bf9ce75b26692e9057f2a509d20195d0dd692c8
  review.md: 34b58e8258f9f63d382cb2ab74fbadf078098b7ebe86d11522a4d8578450ca05
  spec.md: d08cac6b20cd1c7658ba5a97d348170ff14127a4204f6663f33f94a862df466b
  tasks.md: 7ed37fd169a91102e6a8dcdbb95e68438a61c75416ea984904bd1790a6e9fabc
unexamined-by-reason:
  never-existed: 1
  not-a-live-claim: 9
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
  "plan.md": e3b0c44298fc1c14
  "plan.md#043 — Workflows sunset Plan": e7247ee7a7db5c45
  "plan.md#Affected Files": 3833244230b5625f
  "plan.md#Archive per 027's sunset flow": f7cbe651c7f32520
  "plan.md#Command-source and template rewording": 94875167701b2ac5
  "plan.md#Constitution edits": 08440c2cdc364d7d
  "plan.md#Overview": cb15f5734b0e6990
  "plan.md#Runtime: comment-only code changes, version bump, no golden re-bless for the version": 46325b262c9aa0e1
  "plan.md#Sweep verification": 7783bd7ee4636b2e
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Trade-offs": 97c705c9274a4b28
  "plan.md#`framework/bootstrap/ductus.md` surgery": f05e5b2ea900fcba
  "spec.md": 960ac0d10c6e1e73
  "spec.md#043 — Workflows sunset": f93ecd7c44c42e6d
  "spec.md#Acceptance Criteria": a266c7cc0bddc963
  "spec.md#Motivation": b898c9349f447ea0
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Out of scope": 478dcdae443b2b5f
  "spec.md#Removal surface (framework side)": 69b4475864768d07
  "spec.md#Resolved Questions": d49b22831cdf5ff8
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 3
  deferred: 0
  waived: 5
  undispositioned: 0
decisions:
  - key: grounding — Motivation asserts as fact that the scaffolded workflow commands 'are never run as slash commands' in practice, with no source or assumption marker.
    outcome: waived
    reason: a judgment of how adopters used the scaffolded commands, which nothing reachable from this repository can measure, since an adopter's tree is out of reach (AGENTS.md); restating it as an assumption edits a done spec's motivation, so it is no mechanical fix, and no criterion rests on it
    decided-at: 2026-12-03T22:19:57Z
    decided-by: rule
  - key: grounding — Motivation states the carrying cost as fact (a 13-template directory, an ~80-line recommendation flow, two dedicated historical migrations) with no citation to the artifacts measured.
    outcome: waived
    reason: the counts describe the surface the removal deleted, so a citation names the tree before it, a history read outside analyze's scope; it is no mechanical fix, and no criterion rests on the counts
    decided-at: 2026-12-03T22:19:57Z
    decided-by: rule
  - key: "grounding — Technical Decisions, Runtime: asserts parity goldens store the version as {{runtime-version}} with no file or test cited."
    outcome: waived
    reason: a claim about this repository's parity goldens; citing them needs a read of runtime/tests/golden/, test files analyze does not read, so it is no mechanical fix
    decided-at: 2026-12-03T22:19:57Z
    decided-by: rule
  - key: "grounding — Technical Decisions, Runtime: asserts the enforce_manifest test identifiers and the ductus-basic fixture have 'no feature coupling' with no file-and-symbol citation or marker."
    outcome: waived
    reason: a judgment about test data and a fixture, which analyze does not read, so citing the symbols is no mechanical fix
    decided-at: 2026-12-03T22:19:57Z
    decided-by: rule
  - key: "grounding — Trade-offs, Deprecate-in-place: asserts the manifest's update strategy would keep rewriting workflows/registry.json into adopter repos, with no manifest row or primitive cited."
    outcome: waived
    reason: the consequence of an option the plan rejected, under the Shared Files manifest of framework/bootstrap/ductus.md, outside analyze's read scope; citing the row is no mechanical fix, and the rejection rests on the drift itself
    decided-at: 2026-12-03T22:19:57Z
    decided-by: rule
---

# Analysis — 043-workflows-sunset

## Summary

0 hard-fail, 0 blocking, 5 advisory; not blocking. 11 unexamined target(s). Dispositions: 3 fixed, 0 deferred, 5 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Motivation asserts as fact that the scaffolded workflow commands 'are never run as slash commands' in practice, with no source or assumption marker. — `specs/043-workflows-sunset/spec.md` — **waived**: a judgment of how adopters used the scaffolded commands, which nothing reachable from this repository can measure, since an adopter's tree is out of reach (AGENTS.md); restating it as an assumption edits a done spec's motivation, so it is no mechanical fix, and no criterion rests on it (decided by the rule)
- grounding — Motivation states the carrying cost as fact (a 13-template directory, an ~80-line recommendation flow, two dedicated historical migrations) with no citation to the artifacts measured. — `specs/043-workflows-sunset/spec.md` — **waived**: the counts describe the surface the removal deleted, so a citation names the tree before it, a history read outside analyze's scope; it is no mechanical fix, and no criterion rests on the counts (decided by the rule)
- grounding — Technical Decisions, Runtime: asserts parity goldens store the version as {{runtime-version}} with no file or test cited. — `specs/043-workflows-sunset/plan.md` — **waived**: a claim about this repository's parity goldens; citing them needs a read of runtime/tests/golden/, test files analyze does not read, so it is no mechanical fix (decided by the rule)
- grounding — Technical Decisions, Runtime: asserts the enforce_manifest test identifiers and the ductus-basic fixture have 'no feature coupling' with no file-and-symbol citation or marker. — `specs/043-workflows-sunset/plan.md` — **waived**: a judgment about test data and a fixture, which analyze does not read, so citing the symbols is no mechanical fix (decided by the rule)
- grounding — Trade-offs, Deprecate-in-place: asserts the manifest's update strategy would keep rewriting workflows/registry.json into adopter repos, with no manifest row or primitive cited. — `specs/043-workflows-sunset/plan.md` — **waived**: the consequence of an option the plan rejected, under the Shared Files manifest of framework/bootstrap/ductus.md, outside analyze's read scope; citing the row is no mechanical fix, and the rejection rests on the drift itself (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 1
- not-a-live-claim: 9
- root-absent: 1

## Fixed in this run

- plan-consistency — Overview says to 'annotate the affected done specs' and Sweep verification classifies remaining hits as '(b) sunset annotation', but the spec's Removal surface (Sibling spec bodies) says no sunset note is kept and those bodies state only what holds now. — `specs/043-workflows-sunset/plan.md` — **fixed**
- plan-consistency — Sweep verification: no class held AC1's records of the removal, so the unknown-key report's retired [workflows] section (framework/bootstrap/ductus.md, Unknown keys; runtime/src/schema/config_keys.rs) failed the sweep, a hit AC1 permits — `specs/043-workflows-sunset/plan.md` — **fixed**
- plan-consistency — Sweep verification: the sweep's scope omitted docs/, which AC1's live-artifact list names, so the plan's verification left part of AC1 unchecked by design — `specs/043-workflows-sunset/plan.md` — **fixed**

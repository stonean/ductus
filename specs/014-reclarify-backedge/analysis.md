---
spec: 014-reclarify-backedge
last-run: 2026-12-01T22:50:37Z
analyzed-against: 475afefadbdddfed7b0beea67e26d2d646b32208
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 1
analyzed-digest:
  plan.md: bf0a54b70a94fa0133a3dbd393b14b6ab7ace1f6c5be97410a0b4d66dfc50c3b
  review.md: 0fdd861091363d94e301086b1cfe99b112a08427178ff0c1be132d3e199dcc11
  scenarios/reopen-after-informal-edits.md: 941803b45e4f704e48d400c187c2513e69305a160e38cd9e9d9830bbfac58bfc
  spec.md: 2e70036754fa1ddd0c0a8e00dd380edc924a59e415cfb5833e90cd0c065cb8b2
  tasks.md: 43021d9c68a3b631e2d4f30b6378c9e5f19ff4f6f8251345557fabea0c83f331
unexamined-by-reason:
  not-a-live-claim: 1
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
  security-backend.md: c9d90cf6bfa6e4f5492e6d1a49e073fbee467ba08c7788bf6c7224ae8bd5d411
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "plan.md": fd8009c15853a2fa
  "plan.md#014 — Re-clarify Back-Edge Plan": 58698b27d6c1cc1c
  "plan.md#Affected Files": a69e191dc04e69c6
  "plan.md#Constitution bullet rewrite": 096baa4269759cfa
  "plan.md#Impact display before mutation": a3091868f6c938f2
  "plan.md#Open Questions Resolved": 82eadc37fe350599
  "plan.md#Overview": 6139cb2e96438146
  "plan.md#Regeneration of `.claude/commands/ductus/` mirrors": bd9b7ee9ef9210f5
  "plan.md#Spec 000 signpost": 737098b1290fcba9
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Trade-offs": dbc966a77a0df274
  "plan.md#`/amend` becomes the status-mutation owner": f03d274e1f58d289
  "plan.md#`/amend` duplicate detection": af08f9c3af69915d
  "plan.md#`/clarify` gate becomes data-driven": d5662d60660c890b
  "plan.md#`/clarify` recovery path": 74dc600ef95a50bf
  "plan.md#`/plan` overwrite-protection": 02ad3a50c4429436
  "scenarios/reopen-after-informal-edits.md": b7f3baf567a187c6
  "scenarios/reopen-after-informal-edits.md#Behavior": e771556080ed24b7
  "scenarios/reopen-after-informal-edits.md#Context": aa39644fc1e27811
  "scenarios/reopen-after-informal-edits.md#Edge Cases": cecad976337063ba
  "scenarios/reopen-after-informal-edits.md#Open Questions": 53da4848f78baf7b
  "scenarios/reopen-after-informal-edits.md#Option A — agent-side: skip `/ductus:amend` when re-open is the only intent": 889908dd9b7c9dad
  "scenarios/reopen-after-informal-edits.md#Option B — command-side: `/ductus:amend` detects on-disk delta and treats it as an explicit re-open trigger": 99c39b71697944b0
  "scenarios/reopen-after-informal-edits.md#Recommended pick": f05e5a9c6a99d25d
  "scenarios/reopen-after-informal-edits.md#Reopen-after-informal-edits": da6b975ad5318008
  "scenarios/reopen-after-informal-edits.md#Resolved Questions": 104e334bcab104dd
  "spec.md": 5990b76e2637d2a1
  "spec.md#014 — Re-clarify Back-Edge": 0a7eb557422c57de
  "spec.md#Acceptance Criteria": 22162e6761ba81f1
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Constitution Updates": db9ef666565865ca
  "spec.md#Cross-spec deliverables": d2f6e470eb8aafec
  "spec.md#Edge Cases": 2871546a08ee3809
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Ownership": 60e0624440bf7e8e
  "spec.md#Plan re-run safety": ef4fc8105644d9fd
  "spec.md#Problem": cdbd1257febc2297
  "spec.md#References": 5aa65341057d0f9b
  "spec.md#Resolved Questions": a5632c7fb5096871
  "spec.md#Validation impact": 783b2f9e5e736c7e
  "spec.md#`/amend`": b8ab672098e2c47a
  "spec.md#`/amend` back-edge": 75702bfad0980ba8
  "spec.md#`/amend` status mutation": f5fc4983fa242306
  "spec.md#`/clarify` gate": 1216e0cca4ab9e99
  "spec.md#`/clarify` gate behavior": 7b4690f67ff34c93
  "spec.md#`/clarify` recovery path": e28129d0f1552c5d
  "spec.md#`/plan` re-run safety": 9b4c135e3e0eda6b
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 6
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 014-reclarify-backedge

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 1 unexamined target(s). Dispositions: 6 fixed, 0 deferred, 0 waived, 0 undispositioned.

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

- not-a-live-claim: 1

## Fixed in this run

- grounding — Behavior, Plan re-run safety: 'Today, `/plan` unconditionally copies `framework/templates/spec/plan.md` over any existing `plan.md`' is stated as fact about current behavior with no pointer to plan.md's step or a prior-state marker. — `specs/014-reclarify-backedge/spec.md` — **fixed** (decided by the rule)
- grounding — Edge Cases, `/amend` on a clarified spec that is a dependency: 'since `/clarify` and `/plan` both check that dependencies are at `clarified` or later' asserts existing gate behavior without citing the command source or a reference. — `specs/014-reclarify-backedge/spec.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Spec 000 signpost: 'specs/000-slash-commands/spec.md already carries a "subsequent specs renamed several commands" note near the top' asserts the existing content of that file with no heading or quoted anchor to verify it. — `specs/014-reclarify-backedge/plan.md` — **fixed** (decided by the rule)
- plan-consistency — Technical Decision '/amend duplicate detection' states the mechanism (normalized-whitespace match, skip-or-refine) but no reason for choosing it. — `specs/014-reclarify-backedge/plan.md` — **fixed**
- plan-consistency — Technical Decision '/clarify gate becomes data-driven' states the (status, open-question count) branching but no reason; the why lives only in the spec's Resolved Questions, not in the decision. — `specs/014-reclarify-backedge/plan.md` — **fixed**
- grounding — Problem: states the pre-014 state in the present tense ('Back-edge 2 is not implemented anywhere', the amend Status warning 'only warns', the clarify Gate 'refuses'), which the tree no longer bears out (named by 014's review) — `specs/014-reclarify-backedge/spec.md` — **fixed** (decided by the rule)

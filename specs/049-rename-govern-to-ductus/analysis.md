---
spec: 049-rename-govern-to-ductus
last-run: 2026-12-03T22:32:45Z
analyzed-against: 5a1e47374f8f422873e07bbe6bd0a4a5f3fb1861
hard-fail: 0
blocking-findings: 0
advisory: 3
unexamined: 7
analyzed-digest:
  plan.md: 65949c9bf9c3bf987277c359cfe519be7f7b7b297aa15ab615f0a49ac9fa10f6
  review.md: 97f35f139836009d43d444751234775a0285c454a2a12f6e27b667efe92f210d
  spec.md: 7e5cc585838d236bb39a30adad172019af3373f252a82121bb9a7b5321099a92
  tasks.md: d18bc6e982c9e9eba7c7476047460b2142cb95178cce4bdae7986b58d4aeb98d
unexamined-by-reason:
  not-a-live-claim: 1
  root-absent: 6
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
  "plan.md#049 — Rename govern to ductus Plan": 1bc13e664bbc3220
  "plan.md#Affected Files": fe53b5a0a540f5e8
  "plan.md#Goldens are re-blessed, never hand-edited": 55bb59a9f9afbbca
  "plan.md#No `data-model.md`": 03394d2b8b3f6612
  "plan.md#Overview": 3b8d9d1c27229927
  "plan.md#Path resolution becomes a three-tier chain": 61e468419653f684
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The bootstrap renames its own entry point mid-run": 508056ec931b2c2d
  "plan.md#The retired path holds a stub, not a copy (AC14)": 9b66e31abfed3ff2
  "plan.md#The retired-name guard gets the new tokens": e62c6a12478cd5b5
  "plan.md#The substitution table, and the order it must be applied in": a111bfad77f5704f
  "plan.md#Trade-offs": c444472db9cde1b5
  "plan.md#Two migration entries, not one": 1a68f90bc2fd516b
  "plan.md#`[host] project` default and the basename fallback": 05e32c490912cc50
  "plan.md#`govern-dir-consolidate` keeps writing `.govern/`; the new migration completes the second hop": 47286cfc698d9191
  "spec.md": 0084ab1f7850f5b0
  "spec.md#049 — Rename govern to ductus": 4593e27edee3c31c
  "spec.md#Acceptance Criteria": 7c0a39158c8d236e
  "spec.md#Adopter migration": ff0c941ff75d2061
  "spec.md#How the rename shipped": fd7dc8c9436c72f9
  "spec.md#Motivation": d3e6c656daceb9e8
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 6658dd064bada21b
  "spec.md#Sequencing with 048": 9de94a9173d5fe8c
  "spec.md#What the name touches": 7fe5e1be3799a004
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 1
  deferred: 0
  waived: 3
  undispositioned: 0
decisions:
  - key: "grounding — Motivation states '934 gvrn references across 137 files', '794 .govern/ path references' and '1322 /gov: namespace references' as measured counts with no method or command naming the method (§Grounding)."
    outcome: waived
    reason: "the counts motivated a decision that shipped in ductus-v0.28.0 and were taken by a method the spec never recorded: at their introducing commit's parent ecb1f173^ no occurrence or line count reproduces them (gvrn: 1,124 occurrences and 906 lines in 171 files; .govern/: 810 and 658; /gov:: 1,510 and 1,203), so they cannot be re-derived, and no gate or later reader acts on them"
    decided-at: 2026-12-02T18:22:32Z
    decided-by: rule
  - key: grounding — Resolved Question on done-spec bodies states 'of 210 gvrn occurrences in spec bodies, 69 sit adjacent to a version or tag' with no method or command (§Grounding).
    outcome: waived
    reason: "the figures supported the spec-body sweep rule, which shipped in ductus-v0.28.0, and were taken by a method the spec never recorded: at the sweep's parent 9da4a7ae^, specs/*/spec.md holds 159 lines naming gvrn, 14 specs naming gvrn and 48 naming gvrn or govern, so none re-derives, and no gate or later reader acts on them"
    decided-at: 2026-12-02T18:22:32Z
    decided-by: rule
  - key: grounding — Resolved Question on done-spec bodies states 'Leaving them would have 50 specs describing a project by a name it no longer has' as a count with no method or command (§Grounding).
    outcome: waived
    reason: "the figures supported the spec-body sweep rule, which shipped in ductus-v0.28.0, and were taken by a method the spec never recorded: at the sweep's parent 9da4a7ae^, specs/*/spec.md holds 159 lines naming gvrn, 14 specs naming gvrn and 48 naming gvrn or govern, so none re-derives, and no gate or later reader acts on them"
    decided-at: 2026-12-02T18:22:32Z
    decided-by: rule
---

# Analysis — 049-rename-govern-to-ductus

## Summary

0 hard-fail, 0 blocking, 3 advisory; not blocking. 7 unexamined target(s). Dispositions: 1 fixed, 0 deferred, 3 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — §Motivation states 934 `gvrn` references across 137 files, 794 `.govern/` and 1322 `/gov:` references as a measured count, naming no command, pattern or file set that produced it. — `specs/049-rename-govern-to-ductus/spec.md` — **waived**: the counts motivated a decision that shipped in ductus-v0.28.0 and were taken by a method the spec never recorded: at their introducing commit's parent ecb1f173^ no occurrence or line count reproduces them (gvrn: 1,124 occurrences and 906 lines in 171 files; .govern/: 810 and 658; /gov:: 1,510 and 1,203), so they cannot be re-derived, and no gate or later reader acts on them (decided by the rule)
- grounding — §Resolved Questions (are done spec bodies swept) states 210 `gvrn` occurrences in spec bodies, 69 adjacent to a version or tag, with no stated search or adjacency rule that produced the counts. — `specs/049-rename-govern-to-ductus/spec.md` — **waived**: the figures supported the spec-body sweep rule, which shipped in ductus-v0.28.0, and were taken by a method the spec never recorded: at the sweep's parent 9da4a7ae^, specs/*/spec.md holds 159 lines naming gvrn, 14 specs naming gvrn and 48 naming gvrn or govern, so none re-derives, and no gate or later reader acts on them (decided by the rule)
- grounding — Resolved Question on done-spec bodies states 'Leaving them would have 50 specs describing a project by a name it no longer has' as a count with no method or command (§Grounding). — `specs/049-rename-govern-to-ductus/spec.md` — **waived**: the figures supported the spec-body sweep rule, which shipped in ductus-v0.28.0, and were taken by a method the spec never recorded: at the sweep's parent 9da4a7ae^, specs/*/spec.md holds 159 lines naming gvrn, 14 specs naming gvrn and 48 naming gvrn or govern, so none re-derives, and no gate or later reader acts on them (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- not-a-live-claim: 1
- root-absent: 6

## Fixed in this run

- grounding — §Resolved Questions (are done spec bodies swept) asserts that no `ductus 0.22.0` was ever published, with no tag listing or registry query cited. — `specs/049-rename-govern-to-ductus/spec.md` — **fixed** (decided by the rule)

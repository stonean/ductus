---
spec: 048-govern-acquired-runtime
last-run: 2026-12-09T16:28:12Z
analyzed-against: b39ebdf66e0e7452b3084a0c61cd08bee856b8e8
hard-fail: 0
blocking-findings: 0
advisory: 2
unexamined: 11
analyzed-digest:
  data-model.md: a444b33d436753905280c35f45402343224c3cb39f3d31c6fd3f60b5c2cb338b
  plan.md: 44e539aa78679bace0b367ee5dc10b1d6e1d6a8f383c1c85994be46e6a64e721
  review.md: aa766f90868a995042d5be5ba936fa1c7b3860bea396c687aa914541120f0573
  scenarios/fetch-archive-reads-its-proxy-once.md: 5f41bb63ddb854ca6f845fa7b7aa9b04f4c227b3c3834cc57ee127c1569c2e6d
  scenarios/pin-is-readable-when-acquisition-needs-it.md: 9ce0b58dd2e36d5b925f8f88c8ceb7b6a516d959d2887f2d612ebd9261e61879
  scenarios/pointer-follows-the-store.md: 7912073c505a3b5ddde56abf91cdb56c4d2103cd103ad3921d23bcc29c00b565
  scenarios/release-halves-publish-together.md: 5741e34475d6a8c376e9d83566ee65df18b4c37fc6242128f6a31b624ddd6803
  scenarios/retired-namespace-tools-are-off-limits.md: 5ef3496d8bdb180f65970682d1070cd217acd391127cfbf05fa8ffd7032be637
  scenarios/state-a-version-checks-the-pin.md: af9f474c87d09ad7ddb9f1433e04fc42574fe5f4900375268e2db3aaadeff389
  scenarios/state-b-continues-in-session.md: eaf650d5444e8d060e46a97668779bfcf648b086b77bb6ba881afca0759f947a
  spec.md: ccd285650da7500ab20d423c93ff54ba3c8588138be93eda06ca160420df465e
  tasks.md: af51a973bfec3098bcd2a34be3efa6e1d8f4ef9ad7994788bf99bf6adfa7f87e
unexamined-by-reason:
  not-a-live-claim: 1
  root-absent: 10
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
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#048 — Ductus-Acquired Runtime Data Model": 2986995e14ed5575
  "data-model.md#Acquisition command set": 4170b1ed4bb33d34
  "data-model.md#Detection states": fac8b5e5c8e0b6d8
  "data-model.md#Filesystem layout": 633d5cd0e3eba799
  "data-model.md#Release assets": a5b31c546ac5a9e0
  "data-model.md#The `[runtime]` config section": 8554de59849599ee
  "data-model.md#The `version` file": 8920800682d8a096
  "plan.md": e3b0c44298fc1c14
  "plan.md#048 — Ductus-Acquired Runtime Plan": 2a7c58f6b21407eb
  "plan.md#Acquisition is host shell work, and that is not a workaround": 4cd4a7e1c33495d3
  "plan.md#Affected Files": 1094ea4dd844d1eb
  "plan.md#Detection states collapse from three to two": b5245acedb6b626b
  "plan.md#Overview": 8c1a50153c07a451
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The amendment and the sweep land together": 7fa21b2891df3fb9
  "plan.md#The crates.io publish needs the push CI on the tagged commit": 1fec3d196bff7783
  "plan.md#The pin lives in a repo-root `version` file": dd1b7888e8259311
  "plan.md#The pointer: symlink attempted, copy on failure, compared on every run": 60bfae5b08978db0
  "plan.md#The release surface changes are independently landable": 150ef63f3f6ec003
  "plan.md#The version probe executes the binary": f900a3b1225bc8b8
  "plan.md#Trade-offs": 66b8f8f8c5a05881
  "plan.md#`fetch-archive`'s HTTP configuration is read once": 4bb610647911c2ac
  "scenarios/fetch-archive-reads-its-proxy-once.md": c9feb2732316d562
  "scenarios/fetch-archive-reads-its-proxy-once.md#Behavior": a45402c0116004df
  "scenarios/fetch-archive-reads-its-proxy-once.md#Context": 0fcbce25adef7501
  "scenarios/fetch-archive-reads-its-proxy-once.md#Edge Cases": b8d75bde68707358
  "scenarios/fetch-archive-reads-its-proxy-once.md#Fetch-archive-reads-its-proxy-once": 5bf96dbdf1f81c02
  "scenarios/fetch-archive-reads-its-proxy-once.md#Open Questions": 20edda8881516e4e
  "scenarios/fetch-archive-reads-its-proxy-once.md#Resolved Questions": 2d7e59eca2ce095a
  "scenarios/pin-is-readable-when-acquisition-needs-it.md": c9feb2732316d562
  "scenarios/pin-is-readable-when-acquisition-needs-it.md#Behavior": af180b16d5262c43
  "scenarios/pin-is-readable-when-acquisition-needs-it.md#Context": 69bf3bfaef11c464
  "scenarios/pin-is-readable-when-acquisition-needs-it.md#Edge Cases": d65cb728d1ea7590
  "scenarios/pin-is-readable-when-acquisition-needs-it.md#Open Questions": 9fc5979d590cdb97
  "scenarios/pin-is-readable-when-acquisition-needs-it.md#Pin-is-readable-when-acquisition-needs-it": 779c6bac27524e16
  "scenarios/pin-is-readable-when-acquisition-needs-it.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/pointer-follows-the-store.md": b67e8da28f51b0fe
  "scenarios/pointer-follows-the-store.md#Behavior": c2cc330e930f3a04
  "scenarios/pointer-follows-the-store.md#Context": 67a7acb768d1f2a3
  "scenarios/pointer-follows-the-store.md#Edge Cases": 4befce48a0a15d0b
  "scenarios/pointer-follows-the-store.md#Open Questions": 9fc5979d590cdb97
  "scenarios/pointer-follows-the-store.md#Pointer-follows-the-store": 17cad6394ab88f0d
  "scenarios/pointer-follows-the-store.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/release-halves-publish-together.md": c9feb2732316d562
  "scenarios/release-halves-publish-together.md#Behavior": ef0a75a7611e387b
  "scenarios/release-halves-publish-together.md#Context": 54f47de9b3f292e7
  "scenarios/release-halves-publish-together.md#Edge Cases": 083791568a02bf70
  "scenarios/release-halves-publish-together.md#Open Questions": 9fc5979d590cdb97
  "scenarios/release-halves-publish-together.md#Release-halves-publish-together": bc608b0fee9a9459
  "scenarios/release-halves-publish-together.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/retired-namespace-tools-are-off-limits.md": f4036d4aa3763d17
  "scenarios/retired-namespace-tools-are-off-limits.md#Behavior": a7dabd963703f296
  "scenarios/retired-namespace-tools-are-off-limits.md#Context": cf687e6e8b69038c
  "scenarios/retired-namespace-tools-are-off-limits.md#Edge Cases": 293757efa52420f6
  "scenarios/retired-namespace-tools-are-off-limits.md#Open Questions": 9fc5979d590cdb97
  "scenarios/retired-namespace-tools-are-off-limits.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/retired-namespace-tools-are-off-limits.md#Retired-namespace-tools-are-off-limits": 8dc8778de330e010
  "scenarios/state-a-version-checks-the-pin.md": c9feb2732316d562
  "scenarios/state-a-version-checks-the-pin.md#Behavior": 6ff388d4a70ffe46
  "scenarios/state-a-version-checks-the-pin.md#Context": fc31c467c0f567f7
  "scenarios/state-a-version-checks-the-pin.md#Edge Cases": f109d870013a74a6
  "scenarios/state-a-version-checks-the-pin.md#Open Questions": 9fc5979d590cdb97
  "scenarios/state-a-version-checks-the-pin.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/state-a-version-checks-the-pin.md#State-a-version-checks-the-pin": e3d61641b998663c
  "scenarios/state-b-continues-in-session.md": f4036d4aa3763d17
  "scenarios/state-b-continues-in-session.md#Behavior": 28b844138b461bf3
  "scenarios/state-b-continues-in-session.md#Context": 7ca8ddf51585a349
  "scenarios/state-b-continues-in-session.md#Edge Cases": effdfd20bd4ea653
  "scenarios/state-b-continues-in-session.md#Open Questions": a474af12b9f56e5a
  "scenarios/state-b-continues-in-session.md#Resolved Questions": bf3dadf44e62219a
  "scenarios/state-b-continues-in-session.md#State-b-continues-in-session": 06ee6c7e57324078
  "spec.md": 4bfbaae86da21281
  "spec.md#048 — Ductus-Acquired Runtime": 5885131f8a176fcc
  "spec.md#Acceptance Criteria": 65d9b07f6b108d1e
  "spec.md#Acquisition": 4e9d30b1b2635352
  "spec.md#Adopter migration": 940bc19f05415b7d
  "spec.md#Detection states": 8013132fd851c9c9
  "spec.md#Edge Cases": 727e7eed04f4241f
  "spec.md#Install location": d5209ae8a6e3c292
  "spec.md#MCP registration": 0966d824686d36ca
  "spec.md#Motivation": 679d3e9eaf806869
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Reference migration": fd5e900b34aec303
  "spec.md#Resolved Questions": 8064544998489cc2
  "spec.md#Runtime requirement": d55c67e3e584dedf
  "spec.md#Version currency, and what the store gives up": 4f7307853d330ba7
rule-verdicts:
  BE-DATA-001: {verdict: addressed, cite: "spec.md#Acquisition"}
  BE-DATA-003: {verdict: addressed, cite: "plan.md#`fetch-archive`'s HTTP configuration is read once"}
  BE-DATA-011: {verdict: addressed, cite: "spec.md#Acquisition"}
  BE-DEPS-001: {verdict: addressed, cite: "spec.md#Resolved Questions"}
  BE-DEPS-002: {verdict: addressed, cite: "plan.md#Affected Files"}
  BE-DEPS-003: {verdict: addressed, cite: "data-model.md#Release assets"}
  BE-DEPS-004: {verdict: addressed, cite: "plan.md#Affected Files"}
  BE-DEPS-005: {verdict: addressed, cite: "plan.md#Affected Files"}
  BE-DEPS-007: {verdict: addressed, cite: "plan.md#Affected Files"}
  BE-ERR-005: {verdict: addressed, cite: "spec.md#Acquisition"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Acquisition is host shell work, and that is not a workaround"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#Acquisition is host shell work, and that is not a workaround"}
  BE-INPUT-003: {verdict: addressed, cite: "plan.md#Acquisition is host shell work, and that is not a workaround"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Acquisition is host shell work, and that is not a workaround"}
  BE-INPUT-007: {verdict: addressed, cite: "scenarios/fetch-archive-reads-its-proxy-once.md#Behavior"}
  BE-INPUT-008: {verdict: addressed, cite: "scenarios/state-b-continues-in-session.md#Behavior"}
  BE-INPUT-011: {verdict: addressed, cite: "scenarios/state-a-version-checks-the-pin.md#Edge Cases"}
  BE-INPUT-016: {verdict: addressed, cite: "scenarios/fetch-archive-reads-its-proxy-once.md#Behavior"}
  BE-LOCK-001: {verdict: addressed, cite: "spec.md#Edge Cases"}
  BE-LOG-002: {verdict: addressed, cite: "plan.md#`fetch-archive`'s HTTP configuration is read once"}
  BE-RACE-001: {verdict: addressed, cite: "plan.md#`fetch-archive`'s HTTP configuration is read once"}
  BE-RACE-002: {verdict: addressed, cite: "plan.md#`fetch-archive`'s HTTP configuration is read once"}
  BE-RACE-003: {verdict: addressed, cite: "spec.md#Edge Cases"}
  BE-TIMEOUT-001: {verdict: addressed, cite: "spec.md#Acquisition"}
  CFG-CONST-001: {verdict: addressed, cite: "spec.md#Acquisition"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#`fetch-archive`'s HTTP configuration is read once"}
  CFG-CONST-003: {verdict: addressed, cite: "spec.md#Acquisition"}
  CFG-ENV-001: {verdict: addressed, cite: "data-model.md#The `[runtime]` config section"}
  CFG-ENV-002: {verdict: addressed, cite: "data-model.md#The `[runtime]` config section"}
  CFG-ENV-006: {verdict: addressed, cite: "plan.md#`fetch-archive`'s HTTP configuration is read once"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#`fetch-archive`'s HTTP configuration is read once"}
  CFG-ENV-009: {verdict: addressed, cite: "plan.md#Acquisition is host shell work, and that is not a workaround"}
  CFG-ENV-012: {verdict: addressed, cite: "data-model.md#The `[runtime]` config section"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#Affected Files"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 2
  undispositioned: 0
decisions:
  - key: artifact-size — `specs/048-govern-acquired-runtime/spec.md` is 53478 bytes, 2 read pages at the 50000-byte read size
    outcome: waived
    reason: Bringing the spec under the read size means cutting required content by judgment, since its Resolved Questions alone hold 20,311 bytes of recorded decisions (the `## Resolved Questions` section up to the next `##` heading, `wc -c`, 2026-12-09), and no slice of 048 reaches done on its own to split off; an agent reads it in two calls, the read-size rule's stated fallback.
    decided-at: 2026-12-09T16:28:12Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'Which version does /ductus resolve?', rejected alternative 'The GitHub \"latest release\" API': states as fact that it is an unauthenticated, rate-limited call, with no citation to GitHub's documentation or a measurement (the parenthetical cites 061 only for the unmetered redirect)."
    outcome: waived
    reason: "the claim is grounded: its parenthetical cites 061's Resolved Questions, whose 'What resolves the latest release?' entry records the REST API's limit of 60 unauthenticated calls an hour (`x-ratelimit-limit: 60`, probed 2026-09-28)"
    decided-at: 2026-12-09T16:28:12Z
    decided-by: rule
---

# Analysis — 048-govern-acquired-runtime

## Summary

0 hard-fail, 0 blocking, 2 advisory; not blocking. 11 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 2 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- artifact-size — `specs/048-govern-acquired-runtime/spec.md` is 53478 bytes, 2 read pages at the 50000-byte read size — `specs/048-govern-acquired-runtime/spec.md` — **waived**: Bringing the spec under the read size means cutting required content by judgment, since its Resolved Questions alone hold 20,311 bytes of recorded decisions (the `## Resolved Questions` section up to the next `##` heading, `wc -c`, 2026-12-09), and no slice of 048 reaches done on its own to split off; an agent reads it in two calls, the read-size rule's stated fallback. (decided by the rule)
- grounding — Resolved Questions, 'Which version does /ductus resolve?', rejected alternative 'The GitHub "latest release" API': states as fact that it is an unauthenticated, rate-limited call, with no citation to GitHub's documentation or a measurement (the parenthetical cites 061 only for the unmetered redirect). — `specs/048-govern-acquired-runtime/spec.md` — **waived**: the claim is grounded: its parenthetical cites 061's Resolved Questions, whose 'What resolves the latest release?' entry records the REST API's limit of 60 unauthenticated calls an hour (`x-ratelimit-limit: 60`, probed 2026-09-28) (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- not-a-live-claim: 1
- root-absent: 10

## Fixed in this run

*None.*

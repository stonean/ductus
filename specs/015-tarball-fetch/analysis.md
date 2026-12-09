---
spec: 015-tarball-fetch
last-run: 2026-12-09T16:03:23Z
analyzed-against: 1a001d15e1968de5d2a433099cd88edf675170e4
hard-fail: 0
blocking-findings: 0
advisory: 3
unexamined: 5
analyzed-digest:
  plan.md: 5c5fcd62a6523d2cf9f8104981d7fe09651cc977ae04aeb56def563e56c75820
  review.md: 7e9d6f57321e8900ebb7d666d36bfdd502885f5d9c3002ecff02925bb30f7877
  spec.md: 50dc7f576fedfe5ef98aad1f24bdc39fa294680a7ab08e5243d28741ca1169bc
  tasks.md: a7e5bd96fae778e59bc8596bd2a29eb29e4f6e0fbcf8fb79ae1a09c09f095c87
unexamined-by-reason:
  root-absent: 4
  ships-to-adopter: 1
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
  "plan.md": e284325a920dcc5b
  "plan.md#015 — Tarball Fetch Plan": 5fc7c73eadbf7fb9
  "plan.md#Affected Files": 5ffd7ac8e4627ec3
  "plan.md#Agent registry edits": 9fe8305f98986472
  "plan.md#Configure surface stays unchanged": 3fdcc302edd6223f
  "plan.md#Edge Cases reconciliation": cb5417738e98a187
  "plan.md#Fetch and extract sequencing": 495a7d715207e43a
  "plan.md#Manifest source resolution": 8ca23e52adb94f90
  "plan.md#Open Questions Resolved": dd385d5c97193a55
  "plan.md#Overview": 0961abb262b3fb58
  "plan.md#Per-language gitignore fetches stay separate": 4dec29d612182c4b
  "plan.md#Post-Write Integrity Check wording": 249d5675cf272e79
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The archive carries only what a run reads": af6c8b5b6fee6eb4
  "plan.md#Trade-offs": 579a4ee20f9bc2da
  "spec.md": bb76dc9a06906bc7
  "spec.md#015 — Tarball Fetch": e32291e484449df4
  "spec.md#Acceptance Criteria": fce25d77bf27c1d6
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Cleanup": 33fbab1635ebdd0d
  "spec.md#Extract": 50c370f8da0fc716
  "spec.md#One-time cleanup of stale per-run entries": a9ec3564f78bf009
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Per-file resolution": caf910781d00bdb8
  "spec.md#Permission bootstrap": f2b64089ca6d2631
  "spec.md#Problem": c53d38901122b5cf
  "spec.md#References": 18e51cf7cb66a56f
  "spec.md#Resolved Questions": 7549d53c5fb57d6a
  "spec.md#Self-update notice": 51adf527a03677a2
  "spec.md#Source": c001eba53288cef0
  "spec.md#Tradeoffs": 9dcb71dc28477d52
  "spec.md#Why pre-allow the temp-path Read globs": 505003187988d1a5
  "spec.md#Why the double-leading-slash form": 789311eacbc17666
rule-verdicts:
  BE-BULK-002: {verdict: addressed, cite: "spec.md#Tradeoffs"}
  BE-DATA-001: {verdict: addressed, cite: "plan.md#Technical Decisions"}
  BE-DATA-011: {verdict: addressed, cite: "plan.md#Technical Decisions"}
  BE-INPUT-001: {verdict: addressed, cite: "spec.md#Extract"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#Technical Decisions"}
  BE-INPUT-003: {verdict: addressed, cite: "plan.md#Technical Decisions"}
  BE-INPUT-004: {verdict: addressed, cite: "spec.md#Extract"}
  BE-INPUT-006: {verdict: addressed, cite: "spec.md#Extract"}
  BE-TIMEOUT-001: {verdict: addressed, cite: "plan.md#Fetch and extract sequencing"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#Fetch and extract sequencing"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#Fetch and extract sequencing"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 3
  undispositioned: 0
decisions:
  - key: grounding — Source asserts that GitHub names the archive's top-level directory after the ref (ductus-main/, ductus-ductus-v0.55.0/) with no cited source or command.
    outcome: waived
    reason: "the run never relies on the naming: Extract step 2 reads the framework root from the extraction, so the names only illustrate it (the scratch-adopter runs of 2026-11-23 extracted main to ductus-main/)"
    decided-at: 2026-11-23T21:47:13Z
    decided-by: rule
  - key: "grounding — Behavior, Permission bootstrap, 'Why pre-allow the temp-path Read globs': states as fact that Claude Code records a `Read(...)` allow with the exact absolute path on first out-of-project read, with no citation (the doc quote in the next subsection covers only anchoring)."
    outcome: waived
    reason: "the observation the globs were added on: adopters' `settings.local.json` files held per-run `Read(...)` entries for earlier `ductus-*` paths, as One-time cleanup of stale per-run entries records, and the globs are needed whichever form a prompt records"
    decided-at: 2026-12-09T16:03:23Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'Fallback to per-file fetch': states that `codeload.github.com` and `raw.githubusercontent.com` are GitHub-fronted CDNs with correlated availability, so partial outages are rare, with no citation or assumption marker."
    outcome: waived
    reason: one of three reasons the Resolved Question gives for no fallback; the decision also rests on a second transport path's permanent cost and on an idempotent re-run being the recovery, which the claim does not decide
    decided-at: 2026-12-09T16:03:23Z
    decided-by: rule
---

# Analysis — 015-tarball-fetch

## Summary

0 hard-fail, 0 blocking, 3 advisory; not blocking. 5 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 3 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Behavior, Source: states as fact that GitHub names the archive's top-level directory after the ref (`ductus-main/`, `ductus-ductus-v0.55.0/`) with no citation, command or assumption marker. — `specs/015-tarball-fetch/spec.md` — **waived**: the run never relies on the naming: Extract step 2 reads the framework root from the extraction, so the names only illustrate it (the scratch-adopter runs of 2026-11-23 extracted main to ductus-main/) (decided by the rule)
- grounding — Behavior, Permission bootstrap, 'Why pre-allow the temp-path Read globs': states as fact that Claude Code records a `Read(...)` allow with the exact absolute path on first out-of-project read, with no citation (the doc quote in the next subsection covers only anchoring). — `specs/015-tarball-fetch/spec.md` — **waived**: the observation the globs were added on: adopters' `settings.local.json` files held per-run `Read(...)` entries for earlier `ductus-*` paths, as One-time cleanup of stale per-run entries records, and the globs are needed whichever form a prompt records (decided by the rule)
- grounding — Resolved Questions, 'Fallback to per-file fetch': states that `codeload.github.com` and `raw.githubusercontent.com` are GitHub-fronted CDNs with correlated availability, so partial outages are rare, with no citation or assumption marker. — `specs/015-tarball-fetch/spec.md` — **waived**: one of three reasons the Resolved Question gives for no fallback; the decision also rests on a second transport path's permanent cost and on an idempotent re-run being the recovery, which the claim does not decide (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- root-absent: 4
- ships-to-adopter: 1

## Fixed in this run

*None.*

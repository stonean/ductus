---
spec: 061-updates-track-the-latest-release-tag
last-run: 2026-12-09T17:55:17Z
analyzed-against: 56e6bc56678ec100b8cf163317bb84b6b3666b48
hard-fail: 0
blocking-findings: 0
advisory: 1
unexamined: 9
analyzed-digest:
  data-model.md: c0392200385f4900b25aceeca1a4e38c0d9d19526e4cd7ee66030731512a7622
  plan.md: 07f6ef0188b25d1eed552382507140d123bbbdb0e4e45e05a73aa66b4ae46186
  review.md: 1d941befb3275cd384ac00a9c8af6440780767323b1b594f72c4f3f86c011e15
  spec.md: 42f4fe42114fbec1b846518cf727ce0a597cc6c8f5c8ecef0ecad0bca957df5f
  tasks.md: a97d11c1325921facb5fa95b11c38d0c8e4787500980f6678197208f253b1130
unexamined-by-reason:
  root-absent: 9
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
  "data-model.md#061 — Updates track the latest release tag Data Model": c7d4bdaceb024413
  "data-model.md#Floors": 75704c6580ba1b3c
  "data-model.md#Release asset": 76551f6c864fa8e3
  "data-model.md#Resolved source": 1f900af714590e6d
  "data-model.md#`--ref` grammar": 9272f06494792d88
  "data-model.md#`.ductus/config.toml` `[source]`": 9b66a9d0715d214f
  "plan.md": e3b0c44298fc1c14
  "plan.md#061 — Updates track the latest release tag Plan": fa2f4f3abe9caa65
  "plan.md#Affected Files": dddd7b7773213e92
  "plan.md#Both floors apply to any resolved tag, not only a named one": de6a6c111b833b9d
  "plan.md#Discharging nine declared impacts": b9f786ee20882e5d
  "plan.md#Documentation, release procedure, and the retired path": e40e56ce6c620851
  "plan.md#Installer": 6e101ef0fbba3846
  "plan.md#One ref, three URL forms": c0ab1503ae654818
  "plan.md#Overview": dbac1f1dad535b7c
  "plan.md#Rollout: the bootstrap reaches `origin` only together with its release": 1fb57e75265cab8f
  "plan.md#Source resolution runs host-side, first in pre-flight": 0a1436028db8c17a
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The framework root is derived from the extraction, not predicted": 4296e8934935c98f
  "plan.md#The installer ships as a release asset": d469b48920dcfc76
  "plan.md#The migration floor reads two small registries": 2dfac547d1dda867
  "plan.md#The ref is recorded after acquisition, before the self-update check": 817b182eb9055891
  "plan.md#The self-update check names its source": 4cc757199cacde5f
  "plan.md#Trade-offs": f4e92715fd8cb581
  "plan.md#`{ref-floor}` is a constant written in two places": c44414c026083137
  "spec.md": 110cd288b6bdabf8
  "spec.md#061 — Updates track the latest release tag": 1c8c6d000204f512
  "spec.md#Acceptance Criteria": 73b9240b41d74f23
  "spec.md#Edge Cases": f96eac9c4d7924d3
  "spec.md#Failure behavior": c7a765f5c11d2689
  "spec.md#Installer": e5fc51c1b6f8909e
  "spec.md#Motivation": 4fad7fa05ecefffd
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": bbc67c15a4f47be4
  "spec.md#Source selection": d0e348896b497815
rule-verdicts:
  BE-BULK-002: {verdict: addressed, cite: "plan.md#The migration floor reads two small registries"}
  BE-DATA-001: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  BE-DATA-011: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  BE-DEPS-007: {verdict: addressed, cite: "plan.md#The installer ships as a release asset"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#The migration floor reads two small registries"}
  BE-TIMEOUT-001: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#`{ref-floor}` is a constant written in two places"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#Installer"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-ENV-001: {verdict: addressed, cite: "data-model.md#`.ductus/config.toml` `[source]`"}
  CFG-ENV-002: {verdict: addressed, cite: "data-model.md#`.ductus/config.toml` `[source]`"}
  CFG-ENV-005: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-ENV-007: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#The ref is recorded after acquisition, before the self-update check"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#The installer ships as a release asset"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 1
  undispositioned: 0
decisions:
  - key: "grounding — Resolved Questions, 'What resolves the latest release?': the 'roughly eleven minutes' between a tag push and its release is stated as fact with no measurement, command or source (the plan cites AGENTS.md for it, the spec does not)."
    outcome: waived
    reason: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix
    decided-at: 2026-12-02T02:09:44Z
    decided-by: rule
---

# Analysis — 061-updates-track-the-latest-release-tag

## Summary

0 hard-fail, 0 blocking, 1 advisory; not blocking. 9 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 1 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Resolved Questions, 'What resolves the latest release?': the 'roughly eleven minutes between its push and its release' window is stated as fact with no measurement, command or source cited (the plan's Rollout section cites AGENTS.md at 1e80e04d for the same figure, the spec does not). — `specs/061-updates-track-the-latest-release-tag/spec.md` — **waived**: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- root-absent: 9

## Fixed in this run

*None.*

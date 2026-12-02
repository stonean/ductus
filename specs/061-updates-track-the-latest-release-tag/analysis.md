---
spec: 061-updates-track-the-latest-release-tag
last-run: 2026-12-02T02:09:44Z
analyzed-against: 92841b381c91ee3f696b6616c423a366e29896ab
hard-fail: 0
blocking-findings: 0
advisory: 6
unexamined: 9
analyzed-digest:
  data-model.md: c0392200385f4900b25aceeca1a4e38c0d9d19526e4cd7ee66030731512a7622
  plan.md: 48408f7b8272f5568de527b147e8d668c3ec88c7ba5e21f87f049f0fa85d7d11
  review.md: f6da95bda28a537b42ca4393d08ff6cf59a06f0ce7604877cf4cb75d954e5477
  spec.md: 887300deab04ecd20c7cc79654eddf1a80e4c561b5162501945008004e372406
  tasks.md: 671cfedb68aba003348f440698cef8bb05c7793b0f804c049d59d2c98d5d5e8b
unexamined-by-reason:
  root-absent: 9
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
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#061 — Updates track the latest release tag Data Model": c7d4bdaceb024413
  "data-model.md#Floors": 75704c6580ba1b3c
  "data-model.md#Release asset": 76551f6c864fa8e3
  "data-model.md#Resolved source": 1f900af714590e6d
  "data-model.md#`--ref` grammar": 9272f06494792d88
  "data-model.md#`.ductus/config.toml` `[source]`": 9b66a9d0715d214f
  "plan.md": e3b0c44298fc1c14
  "plan.md#061 — Updates track the latest release tag Plan": fa2f4f3abe9caa65
  "plan.md#Affected Files": 2a4b63139ae00989
  "plan.md#Both floors apply to any resolved tag, not only a named one": 5e7d86d82d311a0d
  "plan.md#Discharging nine declared impacts": b9f786ee20882e5d
  "plan.md#Documentation, release procedure, and the retired path": 74e3cfb4da0f3729
  "plan.md#Installer": 923664c1e211954e
  "plan.md#One ref, three URL forms": c0ab1503ae654818
  "plan.md#Overview": dbac1f1dad535b7c
  "plan.md#Rollout: the bootstrap reaches `origin` only together with its release": aea0d9696411bead
  "plan.md#Source resolution runs host-side, first in pre-flight": 108aed6ef719b1b9
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The framework root is derived from the extraction, not predicted": 4296e8934935c98f
  "plan.md#The installer ships as a release asset": d469b48920dcfc76
  "plan.md#The migration floor reads two small registries": 2dfac547d1dda867
  "plan.md#The ref is recorded after acquisition, before the self-update check": 5b7a38006994dc44
  "plan.md#The self-update check names its source": 4cc757199cacde5f
  "plan.md#Trade-offs": f510ed41aef07e3d
  "plan.md#`{ref-floor}` is a constant written in two places": 9fe4510b7dc47acc
  "spec.md": 948e07bc4a3dfcf2
  "spec.md#061 — Updates track the latest release tag": 1c8c6d000204f512
  "spec.md#Acceptance Criteria": 916b77931fab7c22
  "spec.md#Edge Cases": 8e39dad1bebc98f5
  "spec.md#Failure behavior": c7a765f5c11d2689
  "spec.md#Installer": e5fc51c1b6f8909e
  "spec.md#Motivation": 4fad7fa05ecefffd
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": bcd48e83db161ff2
  "spec.md#Source selection": d0e348896b497815
rule-verdicts:
  BE-BULK-002: {verdict: addressed, cite: "spec.md#Failure behavior"}
  BE-DATA-001: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  BE-DATA-011: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  BE-DEPS-007: {verdict: addressed, cite: "plan.md#The installer ships as a release asset"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  BE-INPUT-002: {verdict: addressed, cite: "data-model.md#`--ref` grammar"}
  BE-INPUT-003: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#The migration floor reads two small registries"}
  BE-TIMEOUT-001: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#`{ref-floor}` is a constant written in two places"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#Installer"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-CONST-004: {verdict: addressed, cite: "plan.md#`{ref-floor}` is a constant written in two places"}
  CFG-ENV-001: {verdict: addressed, cite: "data-model.md#`.ductus/config.toml` `[source]`"}
  CFG-ENV-002: {verdict: addressed, cite: "data-model.md#`.ductus/config.toml` `[source]`"}
  CFG-ENV-005: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-ENV-007: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#Source resolution runs host-side, first in pre-flight"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#The ref is recorded after acquisition, before the self-update check"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#The installer ships as a release asset"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 1
  deferred: 0
  waived: 6
  undispositioned: 0
decisions:
  - key: "grounding — Resolved Questions, 'What resolves the latest release?': the 'roughly eleven minutes' between a tag push and its release is stated as fact with no measurement, command or source (the plan cites AGENTS.md for it, the spec does not)."
    outcome: waived
    reason: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix
    decided-at: 2026-12-02T02:09:44Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'installer's syntax': 'the installer changed in 9 commits ... 3 of those commits changed the bootstrap' states counts with no command or query, and 'three of its agent branches carry a keep-in-sync comment' names no file."
    outcome: waived
    reason: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix
    decided-at: 2026-12-02T02:09:44Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'Which tags are valid named targets': 'every ductus-v* tag, from ductus-v0.28.0 on, carries a version file' is asserted with no command or source, unlike the preceding 'all 50 tags' claim, which cites the bootstrap at each tag."
    outcome: waived
    reason: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix
    decided-at: 2026-12-02T02:09:44Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'How do framework-only changes reach adopters?': the '45 of the 49 intervals contained a framework/ commit' figure names no command or query, so it cannot be re-derived."
    outcome: waived
    reason: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix
    decided-at: 2026-12-02T02:09:44Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'How does an installer --ref reach the first /ductus run?': 'its only .ductus/ strings are permission entries' is a claim about install.sh with no file or search cited."
    outcome: waived
    reason: the claim names what it describes; a file-and-symbol citation needs a read of the source it describes, which an analysis does not make, so it is not a mechanical fix
    decided-at: 2026-12-02T02:09:44Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'The migration floor reads two small registries': 'Registry entries are appended, and removed only when they sunset' is a claim about framework/migrations.toml with no citation to the file or its documented convention."
    outcome: waived
    reason: the claim names what it describes; a file-and-symbol citation needs a read of the source it describes, which an analysis does not make, so it is not a mechanical fix
    decided-at: 2026-12-02T02:09:44Z
    decided-by: rule
---

# Analysis — 061-updates-track-the-latest-release-tag

## Summary

0 hard-fail, 0 blocking, 6 advisory; not blocking. 9 unexamined target(s). Dispositions: 1 fixed, 0 deferred, 6 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Resolved Questions, 'What resolves the latest release?': the 'roughly eleven minutes' between a tag push and its release is stated as fact with no measurement, command or source (the plan cites AGENTS.md for it, the spec does not). — `specs/061-updates-track-the-latest-release-tag/spec.md` — **waived**: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix (decided by the rule)
- grounding — Resolved Questions, 'installer's syntax': 'the installer changed in 9 commits ... 3 of those commits changed the bootstrap' states counts with no command or query, and 'three of its agent branches carry a keep-in-sync comment' names no file. — `specs/061-updates-track-the-latest-release-tag/spec.md` — **waived**: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix (decided by the rule)
- grounding — Resolved Questions, 'Which tags are valid named targets': 'every ductus-v* tag, from ductus-v0.28.0 on, carries a version file' is asserted with no command or source, unlike the preceding 'all 50 tags' claim, which cites the bootstrap at each tag. — `specs/061-updates-track-the-latest-release-tag/spec.md` — **waived**: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix (decided by the rule)
- grounding — Resolved Questions, 'How do framework-only changes reach adopters?': the '45 of the 49 intervals contained a framework/ commit' figure names no command or query, so it cannot be re-derived. — `specs/061-updates-track-the-latest-release-tag/spec.md` — **waived**: the figure was measured when the question was resolved; stating its method means re-deriving it at its own commit (§grounding's measurement rule), which is research, not a mechanical fix (decided by the rule)
- grounding — Resolved Questions, 'How does an installer --ref reach the first /ductus run?': 'its only .ductus/ strings are permission entries' is a claim about install.sh with no file or search cited. — `specs/061-updates-track-the-latest-release-tag/spec.md` — **waived**: the claim names what it describes; a file-and-symbol citation needs a read of the source it describes, which an analysis does not make, so it is not a mechanical fix (decided by the rule)
- grounding — Technical Decisions, 'The migration floor reads two small registries': 'Registry entries are appended, and removed only when they sunset' is a claim about framework/migrations.toml with no citation to the file or its documented convention. — `specs/061-updates-track-the-latest-release-tag/plan.md` — **waived**: the claim names what it describes; a file-and-symbol citation needs a read of the source it describes, which an analysis does not make, so it is not a mechanical fix (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- root-absent: 9

## Fixed in this run

- rule-assessment — SEC-DEPS-001: Plan adds a checkout step, an upload `files` entry and a post-release job to runtime-release.yml but commits to no immutable pin (full SHA or lockfile) for those actions and no update process for the pins. — `specs/061-updates-track-the-latest-release-tag/plan.md` — **fixed**

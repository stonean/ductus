---
spec: 059-project-in-a-repository-subdirectory
last-run: 2026-12-09T17:30:32Z
analyzed-against: 7c385736dc896654caed3488f62e3fa012d0e058
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 6
analyzed-digest:
  plan.md: 272c0b594541ce54ab5d4cc0945c77921daba8c85e9b1447fbed8cce0f1accd5
  review.md: b7557a936f7dbe81a0aadd7be0c23d007c6edeb7b70d59afe38c66688a473546
  spec.md: cbcab55491c46ef1323e390692612b86f1508d16e76241baf65fe0bae0b0932c
  tasks.md: 7e7992487d7841ca373ad15089e99908c48b8ae3d7575d8523a96c9a4b227a13
unexamined-by-reason:
  never-existed: 2
  root-absent: 3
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
  "plan.md": e3b0c44298fc1c14
  "plan.md#059 — Project in a repository subdirectory Plan": f6ad4880b1aa50ea
  "plan.md#Affected Files": b2f7166a9eeea20d
  "plan.md#An unresolvable project path is the no-repository case, not the root": 61b868df31519453
  "plan.md#Each reader converts where it touches git": 8bbf5baba3e2a0d9
  "plan.md#Family 22 drives the hook from the work-tree root": fa1005643987bbf5
  "plan.md#One helper opens a project's repository, and every reader uses it": b6922f0a60dcd48c
  "plan.md#Overview": 9d6e1dac526ebed0
  "plan.md#Prose-claim sweep": fbb87bc79b671ad7
  "plan.md#Release": 0f62334faf9cede9
  "plan.md#Spec 018 is corrected, which discharges the declared impact": 9435727582093817
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Tests build a repository with the project in a subdirectory": cde48e2d92c65c15
  "plan.md#The CI template names the working directory a subdirectory project sets": 263ef3bcce0b5ab5
  "plan.md#The hook finds its project root from its own location": c4e16eda61b967ba
  "plan.md#Trade-offs": 05f77746bfa548b3
  "plan.md#`/ductus` wires the hooks directory named from the work tree": 476c8404d6312694
  "plan.md#`check-corpus-links` names the reason it could not run": 646b54239a7d0229
  "spec.md": 8c060f38e20fe900
  "spec.md#059 — Project in a repository subdirectory": 53279380427226a0
  "spec.md#Acceptance Criteria": 28b46f8bc83b15d8
  "spec.md#Edge Cases": bb38ff47e2ee192d
  "spec.md#Motivation": 19cd224c06b555f5
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 70a204e7f644ba08
rule-verdicts:
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Each reader converts where it touches git"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "plan.md#An unresolvable project path is the no-repository case, not the root"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#An unresolvable project path is the no-repository case, not the root"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#Tests build a repository with the project in a subdirectory"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 2
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 059-project-in-a-repository-subdirectory

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 6 unexamined target(s). Dispositions: 2 fixed, 0 deferred, 0 waived, 0 undispositioned.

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

- never-existed: 2
- root-absent: 3
- ships-to-adopter: 1

## Fixed in this run

- grounding — Trade-offs, Limitation 'a hook reached through a symlink placed elsewhere resolves the link's directory' asserts how BASH_SOURCE[0]/dirname resolve a symlinked hook as fact, with no citation, command, or assumption marker. — `specs/059-project-in-a-repository-subdirectory/plan.md` — **fixed** (decided by the rule)
- grounding — Prose-claim sweep, last bullet: 'The other git instructions in framework/commands/ and framework/bootstrap/ test only emptiness, an exit code, or a commit count, and read their pathspecs from the working directory' is stated as fact about existing sources; the sweep's stated method (git grep for core.hooksPath, show-toplevel, the hook path) does not cover git instructions in commands, and no command or file-and-symbol citation is given. — `specs/059-project-in-a-repository-subdirectory/plan.md` — **fixed** (decided by the rule)

---
spec: 018-adopter-owned-pre-commit
last-run: 2026-12-10T03:08:16Z
analyzed-against: f85c19eecab6868cb9323847458ddd8fa889b0c6
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 8
analyzed-digest:
  plan.md: f8b3e68409761feb31da6264d6ebbb511052272ff99c8860a79ebc0d41543fb1
  review.md: 5b3bd294908be3ae3e03b9e508648098165292f0cc502a93230fd0a2c881f75b
  spec.md: ecf45efbd0f3e3b822c903474c227f7bcec1a10f6bf37077502aec0a683b89d9
  tasks.md: 10770a5b05a7c99615e6e2f84d60705df01bfdcf8472c34e05c856173cb424a6
unexamined-by-reason:
  never-existed: 1
  not-a-live-claim: 4
  ships-to-adopter: 3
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
  "plan.md#018 — Adopter-Owned Pre-Commit Plan": 546e945f8067ff94
  "plan.md#Affected Files": cc264e1e4e5c1f8b
  "plan.md#Hook Installation rewrite": 3e884cb599b8b020
  "plan.md#Manual integration snippet path change": d5dc38d68a21ef0f
  "plan.md#Outer stub is a fresh file": 55307d8bce67b119
  "plan.md#Overview": bc678fe9167e46ab
  "plan.md#Rename, don't recreate, the inner file": 15441dc59482b817
  "plan.md#Spec 017 signpost": ed88ac37334571d8
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The pending commit's index": 6eab40afb9f4fc7b
  "plan.md#Trade-offs": 75c0709e01e54ded
  "plan.md#Verification approach": f2ab9f8d53011697
  "spec.md": 64d3b1b08a673bfb
  "spec.md#018 — Adopter-Owned Pre-Commit": cfef2fd2877bec20
  "spec.md#Acceptance Criteria": 83cf005f5b724c4e
  "spec.md#Affected Surfaces": 7d1bc1fbb1639e2f
  "spec.md#Design": 0a7a0e6f075ffd59
  "spec.md#Edge Cases": c95a9a400348bad1
  "spec.md#File layout": 4b02e18ffb1fa339
  "spec.md#Hook Installation logic": c7a44daaa247b1ed
  "spec.md#Inner file (ductus-owned)": 67ed50a0eee5ac61
  "spec.md#Manual integration snippet": 64fda96b55b41a62
  "spec.md#Migration": d241d25d9db3da28
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Outer file (initial content)": 42a80d5c13646443
  "spec.md#Pinning": 7ccd4a695d8f4baa
  "spec.md#Problem": cebe7e95add982e8
  "spec.md#Resolved Questions": 2d297957e03c639f
  "spec.md#What a commit carries": 6cc9cc3a383e3b23
rule-verdicts:
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#The pending commit's index"}
  BE-LOCK-001: {verdict: addressed, cite: "spec.md#What a commit carries"}
  BE-RACE-001: {verdict: addressed, cite: "spec.md#What a commit carries"}
  BE-RACE-002: {verdict: addressed, cite: "spec.md#What a commit carries"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#The pending commit's index"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Affected Files"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#The pending commit's index"}
  QUAL-TEST-001: {verdict: addressed, cite: "spec.md#What a commit carries"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 26
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 018-adopter-owned-pre-commit

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 8 unexamined target(s). Dispositions: 26 fixed, 0 deferred, 0 waived, 0 undispositioned.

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
- not-a-live-claim: 4
- ships-to-adopter: 3

## Fixed in this run

- grounding — §Design > What a commit carries states as fact which index git names in GIT_INDEX_FILE for a plain, `-a` and path-list commit (`.git/index`, `index.lock`, `next-index-*.lock`), citing no githooks(5) section, command or artifact for git's behavior. — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Design > What a commit carries states as fact that git holds the shared `index.lock` until the commit is made, so nothing else stages there in between, with no source cited. — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Technical Decisions > The pending commit's index repeats that git holds the lock from before the hook runs until the commit is made, so the entry is the one git staged from the working tree, with no source cited. — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Design > What a commit carries states as fact that a path-list commit's shared index is renamed over `index` after the commit, with no source; the added probe shows the lock held and the names, not the rename. — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Design > What a commit carries states as fact that the shared index holds each named path as it was before the hook ran, with no source; the added probe does not show it and the mutation script's notes are cited only for the write's removal. — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Design > What a commit carries states as fact that git resolves a relative GIT_INDEX_FILE from the work tree's root, with no source; the probe shows the relative `.git/index` value, not how git resolves it. — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Technical Decisions > The pending commit's index repeats that git resolves a relative `.git/index` from the work tree's root, uncited. — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Technical Decisions > The pending commit's index states that git writes a hook's index directly in the repository's own git directory, with no source beyond the spec's probe, which names that directory only for the lock files. — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Affected Files' closing paragraph states that the inner file's rename is byte-identical so generators.yml sees no diff, with no source; the plan's own rows for the inner hook say it was then modified. — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Technical Decisions > Rename, don't recreate, the inner file states as fact that `git mv` makes git blame and `git log --follow` carry across, with no source. — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Technical Decisions > Outer stub is a fresh file states as fact that git sees the new outer stub as a delete+add because its content differs significantly, with no source for git's rename detection. — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Verification approach states as fact that no workflow boots a fresh adopter project, an absence claim that names two workflows and no search over the rest. — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Resolved Questions Q6 states as fact that CI generator dry-runs watch only generator outputs and do not span the hook layout, with no workflow or step cited. — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Edge Cases > Outer file deleted states as fact that a `create`-strategy pass detects a missing destination and rewrites the stub, citing githooks(5) only for git's skipping of a missing hook and nothing for the manifest's behavior. — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Resolved Questions Q6 states as fact that no generator writes a hook file, an absence claim with no search or generator list cited. — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Design > Pinning states as fact how `pinned.files` treats the inner and outer files (inner frozen, outer a harmless no-op), with no apply-manifest symbol or test cited. — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Technical Decisions > The pending commit's index states as fact that this repository's own hook re-runs its passes in a scratch copy of the index, naming neither the hook file nor the step. — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Trade-offs > The outer file's `set -euo pipefail` states as fact what the shipped outer stub contains and that a failing inner hook aborts the commit, without citing `framework/bootstrap/hooks/pre-commit`. — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Trade-offs > Two files for adopters to inspect states that comment blocks on each file name the ownership boundary, while spec.md §Outer file describes the comment blocks only for the outer file; the inner file's content is uncited (borderline). — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Technical Decisions > Manual integration snippet path change names a second callsite, the post-scaffolding output's per-condition skip message, with no file or section cited (borderline). — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Technical Decisions > Outer stub is a fresh file states that adopter projects have no history on the file, an adopter-side claim with no source (borderline). — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed** (decided by the rule)
- grounding — §Design > What a commit carries states that `.git/index` still holds what was staged before during a path-list commit and that nothing else stages in the shared index while the lock is held; the probe shows the lock held, not the former claim or any other writer (borderline). — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Design > File layout states that the outer file is skipped on every later run like every other `create` file in the manifest; apply-manifest's `create_writes_only_when_dest_absent` is cited only in Edge Cases (borderline). — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Affected Surfaces states that CI still runs the same generators for real and the new outer file changes what runs not at all; it cites 017 AC24 but no workflow step (borderline). — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- grounding — §Affected Surfaces and Q3 state that the conflict-detection logic `install.sh` duplicated already lives in the ladder, and Q3 describes what the deleted script did, with the script's history uncited (borderline). — `specs/018-adopter-owned-pre-commit/spec.md` — **fixed** (decided by the rule)
- rule-assessment — BE-INPUT-004: plan.md's §The pending commit's index committed to reading the file GIT_INDEX_FILE names only inside the repository's own git directory, but not to canonicalizing the path before that containment check — `specs/018-adopter-owned-pre-commit/plan.md` — **fixed**

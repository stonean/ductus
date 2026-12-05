---
spec: 087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file
last-run: 2026-12-05T01:28:59Z
analyzed-against: 55c93a9a7056adf084bbf4019daafe8e45ff3bee
hard-fail: 0
blocking-findings: 0
advisory: 6
unexamined: 13
analyzed-digest:
  plan.md: 223bcab9b450c78ce223f473e13ad5f900dcfd4a6d9777937416e93590e91206
  review.md: 4e518e821afcd096c80ccf554001385ae78c60b10445cddcd81978e06fb91bac
  spec.md: 3a86661aff57319e19adbbc84caccca20c6ea78c79fd22f583657a7cbdc06a1c
  tasks.md: da53bfc1abae9494aa10fbdf6442b4d77df84fe80c5b9209cdad16b96dd619f2
unexamined-by-reason:
  never-existed: 9
  not-a-live-claim: 2
  ships-to-adopter: 2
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
  "plan.md#087 — Parts moved out of a project file are read, measured and pruned as that file Plan": ff33e0a405a17b2a
  "plan.md#A shared constitution's parts (AC16, AC17)": 1ead629d03be9fbf
  "plan.md#Affected Files": 3c9981ace2bda4ab
  "plan.md#An absent parts directory is no orphaned reference (AC22)": 6a9aa6b259d1a5b9
  "plan.md#Cross-spec impact": d9b1c65425be6c27
  "plan.md#Data Model": 25d6b66052211187
  "plan.md#Every registry layout (AC18)": 6a6d32e203bd6f79
  "plan.md#No regression without parts (AC8)": e23fa74c80b61aef
  "plan.md#One definition of the part set": 6482e6320970b27f
  "plan.md#Overview": a144f9b3e1ca0504
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Tests fail without their behavior (AC10)": 7c3d0269325cab34
  "plan.md#Text surfaces (AC9, AC13, AC19)": 43dbd931af74792e
  "plan.md#The migration entry announces the move (AC15)": d52e2fbc8b675d55
  "plan.md#This repository's procedure file moves": 6c71c7964a67852d
  "plan.md#Trade-offs": 41fdf601931a1da5
  "plan.md#`/analyze` records the integrity findings (AC6, AC12, AC20)": f75f919a48aed14a
  "plan.md#`/implement` and `/review` read by pointer (AC3)": f9e8489b2cdd1f71
  "plan.md#`/plan` and `/analyze` read every part before judging the plan (AC1, AC2)": 5cf7cd1b9563aa22
  "plan.md#`check-artifact-size` supplies the list (AC1, AC2, AC4–AC6, AC11, AC12, AC20)": 7ac55bff8ef60a81
  "plan.md#`prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)": 865af1d8b0329a0b
  "spec.md": b0f65bcb8ba730cc
  "spec.md#087 — Parts moved out of a project file are read, measured and pruned as that file": 6c47fc9043c2ba10
  "spec.md#Acceptance Criteria": c52ea7a397b81b23
  "spec.md#Applicable Rules": f02f5bcd6ecacf08
  "spec.md#Cost": 70ad633e6291a3b4
  "spec.md#Edge Cases": 59ccca11d90dc733
  "spec.md#Motivation": f9c484596b075215
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Parts": 159c8cd1224469a4
  "spec.md#Resolved Questions": 66154009932756e0
  "spec.md#The parts are the file": 3fafa47ed76188e9
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#No regression without parts (AC8)"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#`prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#`prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#`prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)"}
  BE-LOCK-001: {verdict: addressed, cite: "plan.md#`prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "spec.md#Cost"}
  BE-RACE-001: {verdict: addressed, cite: "plan.md#`prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#`prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)"}
  BE-TXN-002: {verdict: addressed, cite: "plan.md#`prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)"}
  BE-TXN-004: {verdict: addressed, cite: "plan.md#`prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#Affected Files"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "plan.md#No regression without parts (AC8)"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#One definition of the part set"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#Tests fail without their behavior (AC10)"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 6
  undispositioned: 0
decisions:
  - key: "criterion-path-existence — acceptance criterion names `.ductus/docs/system/`, which no longer resolves: \"AC11: A markdown file directly under each of `.ductus/docs/agents/`, `.ductus/docs/system/`, `.ductus/docs/events/` and `.ductus/docs/errors/` is measured as a part of its project file whether or not the index links it, and a file there that is not markdown is neither measured nor reported, except one that is a symbolic link leaving the project, which is reported as not looked at.\""
    outcome: waived
    reason: They name the directories any project's parts live in, not claims about this tree, and backticked full paths stay where a rename sweep greps for them (the operator's decision for 087's analysis, 2026-11-26).
    decided-at: 2026-11-26T21:42:42Z
    decided-by: rule
  - key: "criterion-path-existence — acceptance criterion names `.ductus/docs/events/`, which no longer resolves: \"AC11: A markdown file directly under each of `.ductus/docs/agents/`, `.ductus/docs/system/`, `.ductus/docs/events/` and `.ductus/docs/errors/` is measured as a part of its project file whether or not the index links it, and a file there that is not markdown is neither measured nor reported, except one that is a symbolic link leaving the project, which is reported as not looked at.\""
    outcome: waived
    reason: They name the directories any project's parts live in, not claims about this tree, and backticked full paths stay where a rename sweep greps for them (the operator's decision for 087's analysis, 2026-11-26).
    decided-at: 2026-11-26T21:42:42Z
    decided-by: rule
  - key: "criterion-path-existence — acceptance criterion names `.ductus/docs/errors/`, which no longer resolves: \"AC11: A markdown file directly under each of `.ductus/docs/agents/`, `.ductus/docs/system/`, `.ductus/docs/events/` and `.ductus/docs/errors/` is measured as a part of its project file whether or not the index links it, and a file there that is not markdown is neither measured nor reported, except one that is a symbolic link leaving the project, which is reported as not looked at.\""
    outcome: waived
    reason: They name the directories any project's parts live in, not claims about this tree, and backticked full paths stay where a rename sweep greps for them (the operator's decision for 087's analysis, 2026-11-26).
    decided-at: 2026-11-26T21:42:42Z
    decided-by: rule
  - key: "criterion-path-existence — acceptance criterion names `.ductus/docs/constitution/`, which no longer resolves: \"AC16: `/target`'s report of a loaded shared constitution gives each part under its checkout's `.ductus/docs/constitution/` with its bytes, names a fixture part one byte over the limit with its owning repository as the fix, reports the parts of one not checked out as not measured, and the run continues.\""
    outcome: waived
    reason: They name the directories any project's parts live in, not claims about this tree, and backticked full paths stay where a rename sweep greps for them (the operator's decision for 087's analysis, 2026-11-26).
    decided-at: 2026-11-26T21:42:42Z
    decided-by: rule
  - key: "body-path-existence — names `.ductus/scripts/`, which existed in this repository and no longer resolves: \"- **Where do parts live?** Under `.ductus/docs/{file}/`, one directory per project file: `.ductus/docs/system/`, `.ductus/docs/agents/` (the owner's proposal, recommended by the agent and chosen by the owner, 2026-11-24). It costs no setting, cannot collide with a project's own `docs/`, and is inside 081's artifact set, so a part edit owes artifact checks and no review. `/ductus` leaves it alone: of the 1,069 lines of `framework/bootstrap/ductus.md`, those that name both `.ductus` and a removal cover only the top-level `*.md` files of `.ductus/reference/` and the runtime pointer, and the shipped `.gitignore` template ignores `session.toml`, `sessions/`, `bin/` and `results/` under `.ductus/` and nothing else (`framework/templates/project/gitignore`, its `/.ductus/` lines). Of the 13 files under `framework/migrations/` that mention `.ductus/`, the lines naming both it and a removal cover `.ductus/scripts/`, the legacy session file and the emptied directory spec 049 renamed to `.ductus/`, never `.ductus/docs/`; the files were searched by line, not read whole. What this gives up: a hidden directory is less visible to someone browsing the repository. Rejected: a `[paths]` key, which costs a setting and leaves a part under `docs/` as code unless 081's set reads the key, the configurable list 081 rejected; and a directory under the spec root, which leaves `AGENTS.md`, at the project root, without a home beside it.\""
    outcome: waived
    reason: The sentence names `.ductus/scripts/` as a legacy directory the migrations remove from an adopter's tree, which is its point; it is no claim that the path exists in this repository.
    decided-at: 2026-12-05T01:28:59Z
    decided-by: rule
  - key: "decision-reasons — Trade-offs, 'Rejected: scenarios on the owning specs': the stated reason is that it reopens six done specs, each then owing a review and an analysis, beside a shared-surface-rule reason; state the result the scenario route would have delivered (the 075 route) and what the chosen route gives up, then decide again."
    outcome: waived
    reason: the Trade-off records the decision as it was taken at 7d16922c with two reasons, and the second, that the scenario route moves the work out of the spec that requires it against AGENTS.md's shared-surface rule, holds without the reopen cost; restating the rejected route's result would rewrite a decision record, not correct a claim
    decided-at: 2026-12-05T01:28:59Z
    decided-by: rule
---

# Analysis — 087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file

## Summary

0 hard-fail, 0 blocking, 6 advisory; not blocking. 13 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 6 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- criterion-path-existence — acceptance criterion names `.ductus/docs/system/`, which no longer resolves: "AC11: A markdown file directly under each of `.ductus/docs/agents/`, `.ductus/docs/system/`, `.ductus/docs/events/` and `.ductus/docs/errors/` is measured as a part of its project file whether or not the index links it, and a file there that is not markdown is neither measured nor reported, except one that is a symbolic link leaving the project, which is reported as not looked at." — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md` — **waived**: They name the directories any project's parts live in, not claims about this tree, and backticked full paths stay where a rename sweep greps for them (the operator's decision for 087's analysis, 2026-11-26). (decided by the rule)
- criterion-path-existence — acceptance criterion names `.ductus/docs/events/`, which no longer resolves: "AC11: A markdown file directly under each of `.ductus/docs/agents/`, `.ductus/docs/system/`, `.ductus/docs/events/` and `.ductus/docs/errors/` is measured as a part of its project file whether or not the index links it, and a file there that is not markdown is neither measured nor reported, except one that is a symbolic link leaving the project, which is reported as not looked at." — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md` — **waived**: They name the directories any project's parts live in, not claims about this tree, and backticked full paths stay where a rename sweep greps for them (the operator's decision for 087's analysis, 2026-11-26). (decided by the rule)
- criterion-path-existence — acceptance criterion names `.ductus/docs/errors/`, which no longer resolves: "AC11: A markdown file directly under each of `.ductus/docs/agents/`, `.ductus/docs/system/`, `.ductus/docs/events/` and `.ductus/docs/errors/` is measured as a part of its project file whether or not the index links it, and a file there that is not markdown is neither measured nor reported, except one that is a symbolic link leaving the project, which is reported as not looked at." — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md` — **waived**: They name the directories any project's parts live in, not claims about this tree, and backticked full paths stay where a rename sweep greps for them (the operator's decision for 087's analysis, 2026-11-26). (decided by the rule)
- criterion-path-existence — acceptance criterion names `.ductus/docs/constitution/`, which no longer resolves: "AC16: `/target`'s report of a loaded shared constitution gives each part under its checkout's `.ductus/docs/constitution/` with its bytes, names a fixture part one byte over the limit with its owning repository as the fix, reports the parts of one not checked out as not measured, and the run continues." — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md` — **waived**: They name the directories any project's parts live in, not claims about this tree, and backticked full paths stay where a rename sweep greps for them (the operator's decision for 087's analysis, 2026-11-26). (decided by the rule)
- body-path-existence — names `.ductus/scripts/`, which existed in this repository and no longer resolves: "- **Where do parts live?** Under `.ductus/docs/{file}/`, one directory per project file: `.ductus/docs/system/`, `.ductus/docs/agents/` (the owner's proposal, recommended by the agent and chosen by the owner, 2026-11-24). It costs no setting, cannot collide with a project's own `docs/`, and is inside 081's artifact set, so a part edit owes artifact checks and no review. `/ductus` leaves it alone: of the 1,069 lines of `framework/bootstrap/ductus.md`, those that name both `.ductus` and a removal cover only the top-level `*.md` files of `.ductus/reference/` and the runtime pointer, and the shipped `.gitignore` template ignores `session.toml`, `sessions/`, `bin/` and `results/` under `.ductus/` and nothing else (`framework/templates/project/gitignore`, its `/.ductus/` lines). Of the 13 files under `framework/migrations/` that mention `.ductus/`, the lines naming both it and a removal cover `.ductus/scripts/`, the legacy session file and the emptied directory spec 049 renamed to `.ductus/`, never `.ductus/docs/`; the files were searched by line, not read whole. What this gives up: a hidden directory is less visible to someone browsing the repository. Rejected: a `[paths]` key, which costs a setting and leaves a part under `docs/` as code unless 081's set reads the key, the configurable list 081 rejected; and a directory under the spec root, which leaves `AGENTS.md`, at the project root, without a home beside it." — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md` — **waived**: The sentence names `.ductus/scripts/` as a legacy directory the migrations remove from an adopter's tree, which is its point; it is no claim that the path exists in this repository. (decided by the rule)
- decision-reasons — Trade-offs, 'Rejected: scenarios on the owning specs': the stated reason is that it reopens six done specs, each then owing a review and an analysis, beside a shared-surface-rule reason; state the result the scenario route would have delivered (the 075 route) and what the chosen route gives up, then decide again. — `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md` — **waived**: the Trade-off records the decision as it was taken at 7d16922c with two reasons, and the second, that the scenario route moves the work out of the spec that requires it against AGENTS.md's shared-surface rule, holds without the reopen cost; restating the rejected route's result would rewrite a decision record, not correct a claim (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 9
- not-a-live-claim: 2
- ships-to-adopter: 2

## Fixed in this run

*None.*

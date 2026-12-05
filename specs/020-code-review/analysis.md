---
spec: 020-code-review
last-run: 2026-12-05T16:25:43Z
analyzed-against: 92953203b3c2edc97710828dc282d43b7039563d
hard-fail: 0
blocking-findings: 0
advisory: 2
unexamined: 3
analyzed-digest:
  data-model.md: a31c21a97e360f4c69d4d377a72695b997b009ec2ec36bb3bae3aaed644e4086
  plan.md: b0ea966ac158a0ab13c17183ea58ba7e8cf413c3e77d12640411d5d7d148f61d
  review.md: 7dfa0bc2ef544caf6d39e2d93763180f9fbdf1203bc16a9c257040bf11957763
  scenarios/every-loaded-rule-file-has-a-pass.md: f459a292c44e90c0bed9a7d5534215090b83175d7e2b2d3da8a31457cd3815d9
  scenarios/review-flag-parsing-is-specified.md: a19fe0f4f50c954363f7cca4d913a81d96374535d31a986792243be5263631c1
  scenarios/review-reports-a-defect-under-its-owner.md: ef91f01e38d96520853db62f5ee62b9b8893d41582f055f4f01a25d5a796b665
  scenarios/waiver-expiry.md: 7af9cca9898f82fe9ef9cb6e80dd518479ac232658bcb89a67df78eea22df09e
  scenarios/waiver-file-lists.md: 3a76e64b910f1a1e0be02c6b603909803a959b70c71b1c50ff5ed12c2420684c
  spec.md: 0d48c711d809794e97d5e7ef2226c580edac9e86c2ac1fa844da2971d72e2c39
  tasks.md: 4015a54fa45eaa9b4bacffaf9ed28ac2993236dc7b737cf29afc4481a48b873e
unexamined-by-reason:
  never-existed: 1
  not-a-live-claim: 1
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
  "data-model.md": 6d0edc78b49e423e
  "data-model.md#020 — `/ductus:review` Data Model": 54f5af9079b74344
  "data-model.md#Body sections (in order)": 3b1ac59bf8d1531d
  "data-model.md#Cross-references": 7d5d4ed52c0e9e9d
  "data-model.md#Expiry rule": 2cb43b2af4c9c5a3
  "data-model.md#Finding record": ba352a2cc63de14d
  "data-model.md#Frontmatter": 9217a117fd2db9d6
  "data-model.md#Idempotency invariant": a4a51c2919108454
  "data-model.md#Waiver record": 113f75b6c1942bce
  "data-model.md#`.ductus/config.toml [review]` section": 8382d121440a2075
  "data-model.md#`review.md` artifact": 0b42aeda787bd798
  "plan.md": 6d0edc78b49e423e
  "plan.md#020 — `/ductus:review` Plan": 55d3c5e776a78643
  "plan.md#A finding needs a trigger the project can reach (AC18)": d3f828da6c5dda55
  "plan.md#A review leaves out a rule file its header gives to analysis (AC17)": e83ba5fc4ee77c68
  "plan.md#A stored disposition covers only the findings at its anchor (AC19)": 94ead8555aaa2d9b
  "plan.md#Affected Files": 3ccbce15efaf1ff6
  "plan.md#CI template stays minimal": be6e9b91cf873a3e
  "plan.md#Considered and rejected": 602b7ae4ca3f08fa
  "plan.md#Idempotency invariant is a property of inputs, not state": 0343a31e40e23799
  "plan.md#Known limitations": a9bea509caab499d
  "plan.md#Markdown-instructed passes, runtime-backed steps": e15c58794fbf7a13
  "plan.md#Overview": 28069084c17c2ac3
  "plan.md#Rule files map to passes in one compiled table, and the reference states it in prose a test holds to it": 637c39364c07cb04
  "plan.md#Tech-stack alignment is an agent judgment, not a parser": 2ccdadbcf5c12a7a
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The review record is `review.md`'s and is created lazily": 95e450564408b6da
  "plan.md#Three-mechanism gate composes": bc99d38b9a493630
  "plan.md#Trade-offs": 6d48e49804e54ced
  "plan.md#Waiver-expiry warrants a scenario file": 1deab654b53ccd49
  "plan.md#`.ductus/config.toml` follows the shared-database convention": ad2dba81bdf29dcc
  "scenarios/every-loaded-rule-file-has-a-pass.md": 5473ad62d52d0e72
  "scenarios/every-loaded-rule-file-has-a-pass.md#Behavior": 0018d2e9b84af09d
  "scenarios/every-loaded-rule-file-has-a-pass.md#Context": 13cfff61d35e455b
  "scenarios/every-loaded-rule-file-has-a-pass.md#Edge Cases": be73ae3fd7638fe0
  "scenarios/every-loaded-rule-file-has-a-pass.md#Every-loaded-rule-file-has-a-pass": 0824a9630e665873
  "scenarios/every-loaded-rule-file-has-a-pass.md#Open Questions": 20edda8881516e4e
  "scenarios/every-loaded-rule-file-has-a-pass.md#Resolved Questions": 39d48c1357bdd68d
  "scenarios/review-flag-parsing-is-specified.md": 82aa59a00be3eada
  "scenarios/review-flag-parsing-is-specified.md#Behavior": 393a93e81915f4ff
  "scenarios/review-flag-parsing-is-specified.md#Context": 60a7a444f5e0e0db
  "scenarios/review-flag-parsing-is-specified.md#Edge Cases": deed301377702b1d
  "scenarios/review-flag-parsing-is-specified.md#Open Questions": 9fc5979d590cdb97
  "scenarios/review-flag-parsing-is-specified.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/review-flag-parsing-is-specified.md#Review-flag-parsing-is-specified": 761cb277269a43b0
  "scenarios/review-reports-a-defect-under-its-owner.md": 5473ad62d52d0e72
  "scenarios/review-reports-a-defect-under-its-owner.md#Behavior": f6c2b9e694785cf8
  "scenarios/review-reports-a-defect-under-its-owner.md#Context": cf6a0ea19dd8c192
  "scenarios/review-reports-a-defect-under-its-owner.md#Edge Cases": 5db4245ab6021b2d
  "scenarios/review-reports-a-defect-under-its-owner.md#Open Questions": 9fc5979d590cdb97
  "scenarios/review-reports-a-defect-under-its-owner.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/review-reports-a-defect-under-its-owner.md#Review-reports-a-defect-under-its-owner": b39ee6493626bbcd
  "scenarios/waiver-expiry.md": 9aab3f2b95e73eb4
  "scenarios/waiver-expiry.md#Behavior": 7a97fe13214edc03
  "scenarios/waiver-expiry.md#Context": 1de38e95779075d0
  "scenarios/waiver-expiry.md#Edge Cases": 8b9f09198a9003c6
  "scenarios/waiver-expiry.md#Open Questions": 35737a7fd1b7cc55
  "scenarios/waiver-expiry.md#Resolved Questions": be6b892010f3abcb
  "scenarios/waiver-expiry.md#Waiver expiry": 9b70b9059f43e7fe
  "scenarios/waiver-file-lists.md": 9aab3f2b95e73eb4
  "scenarios/waiver-file-lists.md#Behavior": 7c32827e84b18bbe
  "scenarios/waiver-file-lists.md#Context": b59b6c514e97f6f5
  "scenarios/waiver-file-lists.md#Edge Cases": 7a3a5bb29a95dbb1
  "scenarios/waiver-file-lists.md#Open Questions": 9fc5979d590cdb97
  "scenarios/waiver-file-lists.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/waiver-file-lists.md#Waiver-file-lists": aaf1e1299b50c29a
  "spec.md": 49c43f6371a81033
  "spec.md#020 — `/ductus:review` code review command with blocking gate": d0700ae9828ee0ac
  "spec.md#Acceptance Criteria": 48f57cb16068ca3d
  "spec.md#Affected files": 557b69e8db519772
  "spec.md#Blocking message": 3036df323c1e8b1f
  "spec.md#Embedded artifacts": 38fed4e29a5a94d2
  "spec.md#Frontmatter schema": 7d701d3bac4640fc
  "spec.md#Motivation": 9dbe9adea9d2bfce
  "spec.md#Non-goals": e5be029c645275f6
  "spec.md#Open questions": 4a8a652831ceeeb8
  "spec.md#Resolved questions": 21903c2d36eab967
  "spec.md#Summary": b16d9e57f8341894
  "spec.md#Tasks": 24e36cf55621d5ed
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#A review leaves out a rule file its header gives to analysis (AC17)"}
  BE-INPUT-001: {verdict: addressed, cite: "data-model.md#Waiver record"}
  BE-INPUT-002: {verdict: addressed, cite: "data-model.md#Waiver record"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#Waiver-expiry warrants a scenario file"}
  CFG-ENV-001: {verdict: addressed, cite: "data-model.md#`.ductus/config.toml [review]` section"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#`.ductus/config.toml` follows the shared-database convention"}
  CFG-ENV-008: {verdict: addressed, cite: "data-model.md#`.ductus/config.toml [review]` section"}
  CFG-ENV-012: {verdict: addressed, cite: "data-model.md#`.ductus/config.toml [review]` section"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "data-model.md#Frontmatter"}
  QUAL-TEST-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 2
  undispositioned: 0
decisions:
  - key: grounding — Decision 'A finding needs a trigger the project can reach (AC18)' states that an adopter's review on 0.60.0 spent about four hours of fix rounds on unreachable cases, citing only 'the adopter's report', which is no reachable artifact, query or command.
    outcome: waived
    reason: "advisory and no chore: the figure comes from an adopter's report, recorded where the decision it motivated was made; this repository names no adopter and cannot open its tree (AGENTS.md), so no reachable artifact can be cited, and no behavior rests on it"
    decided-at: 2026-11-22T02:09:17Z
    decided-by: rule
  - key: grounding — §Resolved questions, `--all` scope, states that the `/ductus:analyze` drift check fires only when the review record's `blocking` is already true or its `last-run` is missing, naming no file or primitive (e.g. `check-artifacts` review-state-drift) as its source.
    outcome: waived
    reason: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it
    decided-at: 2026-12-05T16:25:43Z
    decided-by: rule
---

# Analysis — 020-code-review

## Summary

0 hard-fail, 0 blocking, 2 advisory; not blocking. 3 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 2 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — §A finding needs a trigger the project can reach (AC18) states as fact that an adopter's review on 0.60.0 spent about four hours of fix rounds on cases a scratch directory could build, citing only 'the adopter's report' with no artifact, link or command a reader can re-derive. — `specs/020-code-review/plan.md` — **waived**: advisory and no chore: the figure comes from an adopter's report, recorded where the decision it motivated was made; this repository names no adopter and cannot open its tree (AGENTS.md), so no reachable artifact can be cited, and no behavior rests on it (decided by the rule)
- grounding — §Resolved questions, `--all` scope, states that the `/ductus:analyze` drift check fires only when the review record's `blocking` is already true or its `last-run` is missing, naming no file or primitive (e.g. `check-artifacts` review-state-drift) as its source. — `specs/020-code-review/spec.md` — **waived**: a claim about existing code or a file the sentence names; citing the symbol or search behind it needs a read outside analyze's scope, so it is no mechanical fix, and this done spec's requirements do not rest on it (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 1
- not-a-live-claim: 1
- root-absent: 1

## Fixed in this run

*None.*

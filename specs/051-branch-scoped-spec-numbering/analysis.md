---
spec: 051-branch-scoped-spec-numbering
last-run: 2026-12-07T17:06:22Z
analyzed-against: 1ea25915c47a5a237b079586b7c453c078d18f80
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 5
analyzed-digest:
  data-model.md: 2b6c327b9607c412c6a376131bc63258f79a4ff2fca273cc28520031da003424
  plan.md: d084e801769c10b024e300d0dd0c31bc5c740d89b9e12803a9cba92274b6ab3d
  review.md: a39855ddc59ad7c283452c090da04a2a4f0f334cd15f12fba5197e6c65566ac3
  scenarios/a-definition-and-a-title-follow-the-link-grammar.md: fef8585771df20e1845e743ac4f6ef3d14684cabc8dc9f0b4caf4e8d3284b2e0
  scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md: bd02c2452cc2ad8bb1ade4c48bb86f6cceeeb8fe1676ac96f6ce142a96988761
  scenarios/a-fold-target-is-held-to-the-name-grammar.md: dd15a827e2e30c67606ed2b49c965773d69e0356283264ed639f97c5f4adc901
  scenarios/a-link-inside-the-target-stays-inside-it.md: a367c3a7c1e260f98b27eb73a87958625422a4e458b758399fd5fa526eb2e1a4
  scenarios/a-pending-fold-never-holds-done.md: e9bd506c80ed9911935e07e748522831988dad3861ca8ed0f81b7304d54e132e
  scenarios/fold-target-checked-before-the-rewrite.md: 2111b91f122f553d31bc3a9e80c9c4bcfe75c2d48ea63ef47447ad11d3bf292a
  scenarios/rewrites-preserve-line-endings.md: 4389080643595553497a9a10a89e7320d157623df1a825094c2bb1599ba84d9c
  scenarios/the-numbering-grammar-reaches-every-surface.md: d4f11334754c65e3cf73346d224aaf8d782f5385a266a2bf22d3339a1079089a
  scenarios/the-spec-root-is-read-before-the-first-write.md: ccf10584e584b2f0f83808e7e1413a30cd98c1b5691a4c464da9432b0fd53ff9
  spec.md: d455c1278209199760cb0c795cee989df54c341412b5e4ce19b7bfc98f8ce1e4
  tasks.md: 34165b56e46427736f8e7896d10c647e9f0acd9aabdece820529cabe0dae9b7a
unexamined-by-reason:
  never-existed: 1
  root-absent: 3
  ships-to-adopter: 1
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
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#051 — Branch-scoped spec numbering Data Model": d246207abb83318e
  "data-model.md#Directory-name grammar": 83178b421124cf50
  "data-model.md#Frontmatter": ce079c2acab4ed7b
  "data-model.md#Notes": 23fff219300d795e
  "data-model.md#Parsed form": d487721513dcc9af
  "data-model.md#Primitive argument and result shapes": 7a22c0140395b614
  "data-model.md#The write guard": 6539ac590e507beb
  "data-model.md#`append-task` (extended)": 9ed2e26d6f217f33
  "data-model.md#`check-unfolded-specs` (new)": a74c8a722f49d0ea
  "data-model.md#`create-feature` (extended)": 85a3fc5da37c56d3
  "data-model.md#`invalidate-review` (new)": 48086ae222db6ee2
  "data-model.md#`retire-feature` (new)": 612bc7c3a6bf5d9d
  "data-model.md#`rewrite-spec-links` (new)": 4bab078e37e8aaf1
  "plan.md": e3b0c44298fc1c14
  "plan.md#051 — Branch-scoped spec numbering Plan": b14e33d0356a95ff
  "plan.md#Affected Files": a179290309cb17ba
  "plan.md#Considered and rejected": da5847cff1d1b2c0
  "plan.md#Documentation and registration changes": ba2fc5f3422a379c
  "plan.md#Feature resolution reports ambiguity rather than choosing": 1cfdad3fffcc8353
  "plan.md#Fold-back is a command over deterministic primitives": 6f47ed943477e014
  "plan.md#Known limitations": 99d78508b0430abc
  "plan.md#One directory-form parse, not a boolean predicate": b73368c71ae8091e
  "plan.md#Overview": 6a4d041dcd88fb32
  "plan.md#Reopening the upstream spec only for owed work": c8a107dc629cd66e
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The fold target is a declared frontmatter key": 563eb4b17f1d1a68
  "plan.md#Trade-offs": 6d48e49804e54ced
  "plan.md#`create-feature` gains optional arguments rather than a sibling primitive": 7e9813f1e3327262
  "scenarios/a-definition-and-a-title-follow-the-link-grammar.md": 50e790d73e026169
  "scenarios/a-definition-and-a-title-follow-the-link-grammar.md#A-definition-and-a-title-follow-the-link-grammar": 166c59532f00bff8
  "scenarios/a-definition-and-a-title-follow-the-link-grammar.md#Behavior": 9936dc914dd7b4db
  "scenarios/a-definition-and-a-title-follow-the-link-grammar.md#Context": dce7fbb66db829d0
  "scenarios/a-definition-and-a-title-follow-the-link-grammar.md#Edge Cases": 085a05b775a6ac69
  "scenarios/a-definition-and-a-title-follow-the-link-grammar.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-definition-and-a-title-follow-the-link-grammar.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md": 50e790d73e026169
  "scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md#A-fold-owed-to-another-tree-does-not-hold-done": 5c49934fc0b53fcf
  "scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md#Behavior": 652276f8ecac2fe8
  "scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md#Context": e5054672b77f587f
  "scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md#Edge Cases": 917baecc562ff4f0
  "scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md#Resolved Questions": e4d2289a2a3b9bcd
  "scenarios/a-fold-target-is-held-to-the-name-grammar.md": 50e790d73e026169
  "scenarios/a-fold-target-is-held-to-the-name-grammar.md#A-fold-target-is-held-to-the-name-grammar": b4064976cee3a515
  "scenarios/a-fold-target-is-held-to-the-name-grammar.md#Behavior": 93c796fe69f148d9
  "scenarios/a-fold-target-is-held-to-the-name-grammar.md#Context": 1fb685900abe0ec9
  "scenarios/a-fold-target-is-held-to-the-name-grammar.md#Edge Cases": 4e3669023f805839
  "scenarios/a-fold-target-is-held-to-the-name-grammar.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-fold-target-is-held-to-the-name-grammar.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/a-link-inside-the-target-stays-inside-it.md": 50e790d73e026169
  "scenarios/a-link-inside-the-target-stays-inside-it.md#A-link-inside-the-target-stays-inside-it": 60e9fe02e59187ca
  "scenarios/a-link-inside-the-target-stays-inside-it.md#Behavior": 6f6978ecc06ca86b
  "scenarios/a-link-inside-the-target-stays-inside-it.md#Context": 96c2a8202a937892
  "scenarios/a-link-inside-the-target-stays-inside-it.md#Edge Cases": a9a3d8ba90aa7530
  "scenarios/a-link-inside-the-target-stays-inside-it.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-link-inside-the-target-stays-inside-it.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/a-pending-fold-never-holds-done.md": 50e790d73e026169
  "scenarios/a-pending-fold-never-holds-done.md#A-pending-fold-never-holds-done": 6d6f93a11929cb3a
  "scenarios/a-pending-fold-never-holds-done.md#Behavior": b90fa70f8d32a308
  "scenarios/a-pending-fold-never-holds-done.md#Context": 86bb2823a375d97b
  "scenarios/a-pending-fold-never-holds-done.md#Edge Cases": 965ad0747d21eb94
  "scenarios/a-pending-fold-never-holds-done.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-pending-fold-never-holds-done.md#Resolved Questions": e9f8767f7f2206ed
  "scenarios/fold-target-checked-before-the-rewrite.md": 50e790d73e026169
  "scenarios/fold-target-checked-before-the-rewrite.md#Behavior": a17b904eb45dcc44
  "scenarios/fold-target-checked-before-the-rewrite.md#Context": 3e572004afc67725
  "scenarios/fold-target-checked-before-the-rewrite.md#Edge Cases": b43d833bb641bacf
  "scenarios/fold-target-checked-before-the-rewrite.md#Fold-target-checked-before-the-rewrite": 384aab271036a825
  "scenarios/fold-target-checked-before-the-rewrite.md#Open Questions": 9fc5979d590cdb97
  "scenarios/fold-target-checked-before-the-rewrite.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/rewrites-preserve-line-endings.md": 50e790d73e026169
  "scenarios/rewrites-preserve-line-endings.md#Behavior": 23fc39a900f6cade
  "scenarios/rewrites-preserve-line-endings.md#Context": 6110c31c5f3e7c20
  "scenarios/rewrites-preserve-line-endings.md#Edge Cases": a7a72d868e553306
  "scenarios/rewrites-preserve-line-endings.md#Open Questions": 9fc5979d590cdb97
  "scenarios/rewrites-preserve-line-endings.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/rewrites-preserve-line-endings.md#Rewrites-preserve-line-endings": 8159e03a216318a9
  "scenarios/the-numbering-grammar-reaches-every-surface.md": ffe6d315a336c8cb
  "scenarios/the-numbering-grammar-reaches-every-surface.md#Behavior": 5fca90d0fae91ff9
  "scenarios/the-numbering-grammar-reaches-every-surface.md#Context": d7b6adc147e8fc89
  "scenarios/the-numbering-grammar-reaches-every-surface.md#Edge Cases": 50e145cf6bff3718
  "scenarios/the-numbering-grammar-reaches-every-surface.md#Open Questions": 9fc5979d590cdb97
  "scenarios/the-numbering-grammar-reaches-every-surface.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/the-numbering-grammar-reaches-every-surface.md#The-numbering-grammar-reaches-every-surface": 4c6251f26e63d507
  "scenarios/the-spec-root-is-read-before-the-first-write.md": 50e790d73e026169
  "scenarios/the-spec-root-is-read-before-the-first-write.md#Behavior": a3e1e489a5393539
  "scenarios/the-spec-root-is-read-before-the-first-write.md#Context": 2821d05159a8e5ef
  "scenarios/the-spec-root-is-read-before-the-first-write.md#Edge Cases": c40030e786865f17
  "scenarios/the-spec-root-is-read-before-the-first-write.md#Open Questions": 9fc5979d590cdb97
  "scenarios/the-spec-root-is-read-before-the-first-write.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/the-spec-root-is-read-before-the-first-write.md#The-spec-root-is-read-before-the-first-write": 130e622801cecf75
  "spec.md": a6ca52cadb3df9b9
  "spec.md#051 — Branch-scoped spec numbering": 2bd4fcde51f5ade6
  "spec.md#Acceptance Criteria": f207b81c77e51d0f
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Branch-scoped numbers": 041dedd728cd6057
  "spec.md#Edge cases and failure modes": cb5331df4674ca66
  "spec.md#Fold-back on merge": ff17fefadf8f380b
  "spec.md#Interaction with existing surfaces": d3e5ba5f612f0362
  "spec.md#Mode selection": 13d2ed9d1190dbdd
  "spec.md#Motivation": 280b0815734d0524
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": c73bfc1500559eb8
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-COORD-002: {verdict: addressed, cite: "plan.md#Fold-back is a command over deterministic primitives"}
  BE-ERR-002: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#`create-feature` gains optional arguments rather than a sibling primitive"}
  BE-INPUT-002: {verdict: addressed, cite: "data-model.md#Directory-name grammar"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#`create-feature` gains optional arguments rather than a sibling primitive"}
  BE-LOCK-001: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "data-model.md#`rewrite-spec-links` (new)"}
  BE-RACE-001: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#`create-feature` gains optional arguments rather than a sibling primitive"}
  BE-TXN-002: {verdict: addressed, cite: "data-model.md#The write guard"}
  BE-TXN-004: {verdict: addressed, cite: "data-model.md#The write guard"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#One directory-form parse, not a boolean predicate"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 20
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 051-branch-scoped-spec-numbering

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 5 unexamined target(s). Dispositions: 20 fixed, 0 deferred, 0 waived, 0 undispositioned.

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
- root-absent: 3
- ships-to-adopter: 1

## Fixed in this run

- grounding — §Branch-scoped numbers states as fact that a Jira branch carries `PROJ-1111` and a GitLab work-item branch `1111-PROJ`, an external-system claim with no citation or assumption marker (repeated in Resolved Questions, 'How is the branch identifier supplied?') — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §Branch-scoped numbers states 'every Jira-style identifier is uppercase' as fact, with no source or assumption marker (repeated in Resolved Questions, 'What grammar constrains the operator-supplied identifier?') — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §`create-feature` gains optional arguments states that 'a gate step dispatches unconditionally on the exec path' with no file-and-symbol citation (only the re-blessed specify-basic.jsonl is named as evidence) — `specs/051-branch-scoped-spec-numbering/plan.md` — **fixed** (decided by the rule)
- grounding — §`check-unfolded-specs` bullet in Fold-back is a command states that 'nothing in the tree records that a branch merged' as fact about the current system, with no citation — `specs/051-branch-scoped-spec-numbering/plan.md` — **fixed** (decided by the rule)
- grounding — §Motivation states as fact that two branches that each ran `/ductus:specify` both claimed the same next number and that the collision surfaced only at merge ('Number collisions'), with no citation or assumption marker — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §Motivation states as fact that contributors wrote a new spec and numbered it out of the shared sequence as a workaround, undocumented and unsupported, with no citation or assumption marker — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §Motivation, 'Edit conflicts on a shared spec': states as fact that a scenario or body edit on a feature branch conflicted textually with upstream edits to the same spec, with no citation or assumption marker, the sibling account the fix marked for its neighbours but not this one — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §Fold-back on merge, 'Retiring the directory includes re-pointing...': "the derived indexes follow on the next commit, since `derive-dependencies` and `derive-references` regenerate `dependencies:` and `references:` from body links through the pre-commit hook" states the hook's behavior with no citation here (Resolved Questions cites `.githooks/pre-commit`); borderline, cite `.githooks/pre-commit` — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §Interaction with existing surfaces: "a duplicated membership predicate is how the shell versions of these generators drifted" is a historical account with no citation of the drift (AC15 shows the copy existed, not that it drifted); borderline, cite `scripts/audit/feature-dir-grammar-parity.sh` (audit Family 41), which exists to compare the copies, or mark it an assumption — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §Edge cases and failure modes: "the outcome feature resolution already produces for multiple matches" describes current behavior with no citation; borderline, cite `runtime/src/primitives/resolve_feature.rs`'s `classify` — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §Edge cases and failure modes: "exactly as `create-feature` treats an existing directory today" describes current behavior with no citation; borderline, cite `runtime/src/primitives/create_feature.rs`'s `claim_feature_dir` — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §Mode selection: "`.ductus/config.toml` is shared, so a mode recorded there applies on every branch" states that the file is committed with no citation; borderline, cite `git ls-files .ductus/config.toml` or the absence of the path from `.gitignore` — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, 'How is the branch identifier supplied?': "a value stored there is invisible to teammates on the same branch and goes stale on checkout" is an inference about `.ductus/session.toml` beyond the cited "gitignored either way" doc; borderline, mark "goes stale on checkout" an assumption — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, 'What holds the link to the upstream spec?': "`validate-frontmatter` checked only `status` and `dependencies` when this question was resolved" is a historical claim with no citation in the spec (plan.md cites `runtime/src/primitives/validate_frontmatter.rs`); borderline, cite that file at the resolving commit — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, 'Should a pending fold hold a spec short of `done`?': "an adopting project followed that gate to the conclusion that a spec must be folded before it can be `done`" is an account of an adopter's behavior no artifact here records (the adopter cannot be named, AGENTS.md); mark it as an account no artifact in this repository records, like the Motivation's — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — §Overview and §Trade-offs: "adding a second copy of the rule anywhere is how these generators drifted before (`runtime/src/primitives/mod.rs`'s `is_spec_path`)" and "the same reason the shell generators were consolidated: a duplicated membership rule is how they drifted" are historical drift accounts whose citation, `is_spec_path`, shows the current predicate, not the drift; borderline, same fix as spec.md's — `specs/051-branch-scoped-spec-numbering/plan.md` — **fixed** (decided by the rule)
- grounding — §Fold-back is a command: "`append-task`'s scenario-pointer dedup provides that for the one step that lacked it" describes a primitive with no file citation; borderline, cite `runtime/src/primitives/append_task.rs` — `specs/051-branch-scoped-spec-numbering/plan.md` — **fixed** (decided by the rule)
- grounding — §Documentation and registration changes: "while audit Family 21 held it byte-identical to `ductus.md`" describes an audit family with no script citation; borderline, cite the script under `scripts/audit/` that runs Family 21 — `specs/051-branch-scoped-spec-numbering/plan.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, 'What holds the link to the upstream spec?', and the plan's frontmatter-key decision: '`validate-frontmatter` checked only `status` and `dependencies`' before `e86f6121`, where that version, as at `83d98cec`, also checked a residual `review:` block (spec.md) — `specs/051-branch-scoped-spec-numbering/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, 'What holds the link to the upstream spec?', and the plan's frontmatter-key decision: '`validate-frontmatter` checked only `status` and `dependencies`' before `e86f6121`, where that version, as at `83d98cec`, also checked a residual `review:` block (plan.md) — `specs/051-branch-scoped-spec-numbering/plan.md` — **fixed** (decided by the rule)

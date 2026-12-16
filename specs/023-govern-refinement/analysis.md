---
spec: 023-govern-refinement
last-run: 2026-12-16T13:25:39Z
analyzed-against: 076e79c25d379ad9a6a682d01f8b768cac8f4139
hard-fail: 0
blocking-findings: 0
advisory: 8
unexamined: 24
analyzed-digest:
  plan.md: efa846a66edbd8ef9267bcf7583becdd7a3bcb643e3c48b5ce2c9a43d0b9d5bd
  review.md: 7257824a340ddbf63bf1b1b088f8ce4c9617e2e52df81bfef441a5d032f5bd2c
  scenarios/configure-dedup-permissions.md: bf3690f13886de1650ad52685c636082dbb34e89028f6f81a674e6206d843a41
  scenarios/configure-inert-write-path-entries.md: c0a7e299775f949be1e72583a8f007f06c7056d17025cf8ac2a1467613525569
  scenarios/configure-permission-pattern-safety.md: 086fff5b06e285711369255942d6af015eca4999d53d61f04d2fe04e832b8ea1
  scenarios/configure-retires-formerly-canonical-entries.md: 511c5de231b2ee36c9fb50ecbc31ce377052010159127bae49b447b1ab3eb85d
  scenarios/extend-existing-scenario-task.md: 70df3af27fc39ca140538dbe470a13112dc0ca007913b4f07bb2baf9dbb617e6
  scenarios/living-specs.md: 98b6e48debd052d80f44e57c9216cd2cf68bc07662f58586daed2fb4ac61fc33
  spec.md: 3506b81a037808069ad178293ffbd74051e0172e5ab8e158d9a3f370b350619f
  tasks.md: 2f42e680ae375952a73dd647e33de8f1b842ca1c8501939f78ff1011efb15cfa
unexamined-by-reason:
  anchor-target-unjudgeable: 1
  never-existed: 1
  not-a-live-claim: 14
  root-absent: 8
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
  "plan.md#023 — `ductus` Refinement Plan": ec8eb5471866c481
  "plan.md#Adopter migration": fb2ac5747c2e2aea
  "plan.md#Affected Files": 3d98685f04764fcf
  "plan.md#Considered and rejected": 3c3ec71fae86886a
  "plan.md#Constitution slash-command sweep": ca947fc8e2ceb47d
  "plan.md#Description tightening for `/analyze` and `/review`": 4c8a3265f01d2f4c
  "plan.md#Help-tables generator update": 2d6f471272621a7d
  "plan.md#Known limitations": 793451894b46d237
  "plan.md#Lightweight track sweep strategy": e42408fee8657d4d
  "plan.md#MCP allow-list generator — `scripts/gen-configure-mcp.sh`": dfaeff86a7f8e083
  "plan.md#Overview": aa200be8d33a2133
  "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third": b379b737cadbbf2e
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Trade-offs": 6d48e49804e54ced
  "plan.md#`/amend` rewrite — classifier + scenario branch": f3917652caa08d4c
  "plan.md#`/capture` deletion strategy": c5a8fc45c5c1d117
  "plan.md#`/validate` → `/analyze` rename": 78ceaae071521bf3
  "scenarios/configure-dedup-permissions.md": d3822901deaad9bc
  "scenarios/configure-dedup-permissions.md#Behavior": 0a40166e6fd0c551
  "scenarios/configure-dedup-permissions.md#Configure-dedup-permissions": 744f4366955b048f
  "scenarios/configure-dedup-permissions.md#Context": 3aacf9f702122bd6
  "scenarios/configure-dedup-permissions.md#Edge Cases": 24361ad213c5da1b
  "scenarios/configure-dedup-permissions.md#Open Questions": 9fc5979d590cdb97
  "scenarios/configure-dedup-permissions.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/configure-inert-write-path-entries.md": d3822901deaad9bc
  "scenarios/configure-inert-write-path-entries.md#Behavior": 028523ec0a991344
  "scenarios/configure-inert-write-path-entries.md#Configure-inert-write-path-entries": d586fccd16cd8db8
  "scenarios/configure-inert-write-path-entries.md#Context": e11502fcef188bb0
  "scenarios/configure-inert-write-path-entries.md#Edge Cases": b9f07ae27de2ef76
  "scenarios/configure-inert-write-path-entries.md#Open Questions": 9fc5979d590cdb97
  "scenarios/configure-inert-write-path-entries.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/configure-permission-pattern-safety.md": d3822901deaad9bc
  "scenarios/configure-permission-pattern-safety.md#Behavior": e3040e65ad57fa9d
  "scenarios/configure-permission-pattern-safety.md#Configure-permission-pattern-safety": 9bd68758b41ee377
  "scenarios/configure-permission-pattern-safety.md#Context": fca079f151d35cc1
  "scenarios/configure-permission-pattern-safety.md#Edge Cases": 085f5efbbc56bcbf
  "scenarios/configure-permission-pattern-safety.md#Open Questions": 9fc5979d590cdb97
  "scenarios/configure-permission-pattern-safety.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/configure-retires-formerly-canonical-entries.md": d3822901deaad9bc
  "scenarios/configure-retires-formerly-canonical-entries.md#Behavior": fcf625408d898fa9
  "scenarios/configure-retires-formerly-canonical-entries.md#Configure-retires-formerly-canonical-entries": cbfd08ae54af1acd
  "scenarios/configure-retires-formerly-canonical-entries.md#Context": cc5d8a0a5dd2bfe6
  "scenarios/configure-retires-formerly-canonical-entries.md#Edge Cases": 0f27899be0707d9e
  "scenarios/configure-retires-formerly-canonical-entries.md#Open Questions": 9fc5979d590cdb97
  "scenarios/configure-retires-formerly-canonical-entries.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/extend-existing-scenario-task.md": a0f44d9b66843b66
  "scenarios/extend-existing-scenario-task.md#Behavior": 0a20e4dec1c4fdee
  "scenarios/extend-existing-scenario-task.md#Context": 7b90ca097bf6f50d
  "scenarios/extend-existing-scenario-task.md#Edge Cases": c8a5c42c0eefcf10
  "scenarios/extend-existing-scenario-task.md#Extend-existing-scenario-task": 273409643164897c
  "scenarios/extend-existing-scenario-task.md#Open Questions": 20edda8881516e4e
  "scenarios/extend-existing-scenario-task.md#Resolved Questions": 282a2fe696fd61e2
  "scenarios/living-specs.md": f4036d4aa3763d17
  "scenarios/living-specs.md#Behavior": 5428d6d06844d526
  "scenarios/living-specs.md#Context": 3e85949ddbd4bd21
  "scenarios/living-specs.md#Edge Cases": 28d8c476c9328d0b
  "scenarios/living-specs.md#Living-specs": 54c46e4cc2407099
  "scenarios/living-specs.md#Open Questions": 9fc5979d590cdb97
  "scenarios/living-specs.md#Resolved Questions": 5e0aa97cc9afe8fc
  "spec.md": a4367157bcd74091
  "spec.md#023 — `ductus` Refinement": d70bb4929db6b68a
  "spec.md#1. Lightweight track removed": a74ffabd0fdb1859
  "spec.md#2. `/capture` consolidated into `/specify`": 34572638b9db4def
  "spec.md#3. `/elaborate` consolidated into `/amend`": 2b22a2f30e8e0628
  "spec.md#4. `/validate` renamed to `/analyze`": e5627e1be83e040d
  "spec.md#5. `/configure` allow entries for ductus-owned state files": 58b5058552aee3d4
  "spec.md#6. `/configure` allow statements for runtime MCP tools": 4cd878ded6ad593a
  "spec.md#Acceptance Criteria": 40600530225e41a2
  "spec.md#Motivation": a763a4167c3595fe
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 80238476fa2d35ca
  "spec.md#Scope of change": 4b29331134337f59
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
  BE-LOCK-001: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
  BE-RACE-001: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
  BE-SCHEMA-002: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
  BE-TXN-002: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
  BE-TXN-004: {verdict: addressed, cite: "plan.md#Phase sequencing — invariant first, runtime primitives second, command consolidation third"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 2
  deferred: 0
  waived: 8
  undispositioned: 0
decisions:
  - key: grounding — plan.md states that scripts/gen-help-tables.sh's existing splice logic handles marker renames without code changes, citing no line of the script
    outcome: waived
    reason: a design-time claim about a script this spec's task 13 then changed and ran in sync; grounding it means reading the script, which this command does not do, so it is no chore
    decided-at: 2026-11-07T23:45:39Z
    decided-by: rule
  - key: grounding — Resolved Questions (Impact on spec 022) states 'substitute-templates is shaped for bulk template->destination tree copy' and 'mark-task ... does not append' as facts about existing primitives, citing no primitive description or source.
    outcome: waived
    reason: claims about 022's primitives as they stood when the question was decided; grounding them means reading runtime source, which this command does not do, so it is no chore
    decided-at: 2026-11-22T04:26:44Z
    decided-by: rule
  - key: grounding — Section 5 states adopters are 'repeatedly prompted to confirm writes' to .ductus/session.toml and that the explicit entry 'disambiguate[s] from any agent-host heuristic that otherwise prompts', an external-host behavior claim with no cited source.
    outcome: waived
    reason: the observation that motivated section 5 comes from adopters' sessions, which this repository cannot open, and a host's prompting is documented outside it; no edit here can ground it, so it is no chore
    decided-at: 2026-11-22T04:26:44Z
    decided-by: rule
  - key: grounding — Motivation states 'ductus exposed 14 user-visible slash commands across 5 categories' with no command or source cited, though it is framed as when the spec was written.
    outcome: waived
    reason: a count of the command set as it stood when 023 was written, which 023 itself then changed; grounding it means counting at that commit, so it is no chore
    decided-at: 2026-11-22T04:26:44Z
    decided-by: rule
  - key: grounding — Motivation says '/specify' asks lightweight-track qualifying questions while '/capture' does not, describing the old command behavior with no citation (§Grounding).
    outcome: waived
    reason: a claim about the commands or configure source as they stood when 023 was written, which 023 itself then changed; grounding it means reading them at that commit, so it is no chore
    decided-at: 2026-12-16T13:25:39Z
    decided-by: rule
  - key: grounding — Scope of change §6 says '/configure' before this change populated bash, file and web permissions and no MCP entries, with no citation to the prior configure source (§Grounding).
    outcome: waived
    reason: a claim about the commands or configure source as they stood when 023 was written, which 023 itself then changed; grounding it means reading them at that commit, so it is no chore
    decided-at: 2026-12-16T13:25:39Z
    decided-by: rule
  - key: grounding — Resolved Questions (read-fallback lifetime) says the read-side fallback 'exists in every pipeline command' and lists nine, with no file or grep citation (§Grounding).
    outcome: waived
    reason: a claim about the commands or configure source as they stood when 023 was written, which 023 itself then changed; grounding it means reading them at that commit, so it is no chore
    decided-at: 2026-12-16T13:25:39Z
    decided-by: rule
  - key: grounding — Technical Decisions (MCP allow-list generator, Phase A) says the generator is 'empty-load' at task 1 and 'simply emits the current canonical set', stated as fact with no cited source (§Grounding).
    outcome: waived
    reason: a design-time claim about a script this spec created and then ran in sync; grounding it means reading the script, which this command does not do, so it is no chore
    decided-at: 2026-12-16T13:25:39Z
    decided-by: rule
---

# Analysis — 023-govern-refinement

## Summary

0 hard-fail, 0 blocking, 8 advisory; not blocking. 24 unexamined target(s). Dispositions: 2 fixed, 0 deferred, 8 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Motivation states ductus 'exposed 14 user-visible slash commands across 5 categories' with no file, command or count source cited (§Grounding). — `specs/023-govern-refinement/spec.md` — **waived**: a count of the command set as it stood when 023 was written, which 023 itself then changed; grounding it means counting at that commit, so it is no chore (decided by the rule)
- grounding — Motivation says '/specify' asks lightweight-track qualifying questions while '/capture' does not, describing the old command behavior with no citation (§Grounding). — `specs/023-govern-refinement/spec.md` — **waived**: a claim about the commands or configure source as they stood when 023 was written, which 023 itself then changed; grounding it means reading them at that commit, so it is no chore (decided by the rule)
- grounding — Scope of change §5 says '/target', '/specify' and '/amend's scenario branch all mutate .ductus/session.toml' and that adopters are 'repeatedly prompted', with no cited source for either (§Grounding). — `specs/023-govern-refinement/spec.md` — **waived**: the observation that motivated section 5 comes from adopters' sessions, which this repository cannot open, and a host's prompting is documented outside it; no edit here can ground it, so it is no chore (decided by the rule)
- grounding — Scope of change §6 says '/configure' before this change populated bash, file and web permissions and no MCP entries, with no citation to the prior configure source (§Grounding). — `specs/023-govern-refinement/spec.md` — **waived**: a claim about the commands or configure source as they stood when 023 was written, which 023 itself then changed; grounding it means reading them at that commit, so it is no chore (decided by the rule)
- grounding — Resolved Questions (022 impact) says 'substitute-templates' is shaped for bulk tree copy and 'mark-task' does not append, uncited beyond a link to the whole 022 spec (§Grounding). — `specs/023-govern-refinement/spec.md` — **waived**: claims about 022's primitives as they stood when the question was decided; grounding them means reading runtime source, which this command does not do, so it is no chore (decided by the rule)
- grounding — Resolved Questions (read-fallback lifetime) says the read-side fallback 'exists in every pipeline command' and lists nine, with no file or grep citation (§Grounding). — `specs/023-govern-refinement/spec.md` — **waived**: a claim about the commands or configure source as they stood when 023 was written, which 023 itself then changed; grounding it means reading them at that commit, so it is no chore (decided by the rule)
- grounding — Technical Decisions (MCP allow-list generator, Phase A) says the generator is 'empty-load' at task 1 and 'simply emits the current canonical set', stated as fact with no cited source (§Grounding). — `specs/023-govern-refinement/plan.md` — **waived**: a design-time claim about a script this spec created and then ran in sync; grounding it means reading the script, which this command does not do, so it is no chore (decided by the rule)
- grounding — Technical Decisions (Help-tables generator update) says the script's 'existing splice logic handles marker renames without code changes' and 'markers are data, not hardcoded structure', with no function or file-and-symbol cited (§Grounding). — `specs/023-govern-refinement/plan.md` — **waived**: a design-time claim about a script this spec's task 13 then changed and ran in sync; grounding it means reading the script, which this command does not do, so it is no chore (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- anchor-target-unjudgeable: 1
- never-existed: 1
- not-a-live-claim: 14
- root-absent: 8

## Fixed in this run

- grounding — Technical Decisions (/capture deletion strategy) quotes the spec template's 'At least one concrete, testable criterion...' gate without naming the template file (§Grounding). — `specs/023-govern-refinement/plan.md` — **fixed** (decided by the rule)
- plan-consistency — Technical Decision '/amend rewrite - classifier + scenario branch' states what changes but gives no rationale for it, unlike its sibling decisions. — `specs/023-govern-refinement/plan.md` — **fixed**

---
spec: 019-config-decisions
last-run: 2026-12-03T18:48:05Z
analyzed-against: 48f785d0766f599790277ecf6cd31b0e148474fc
hard-fail: 0
blocking-findings: 0
advisory: 6
unexamined: 1
analyzed-digest:
  data-model.md: 4c7811ab7e7812b839f3db01310225ebd433fedb6c1ec2708c5c483e76b5802e
  plan.md: 6f8c904a10b3f2328aab4b8071e8af5744c980f9660a9543df6f910d4f4d6508
  review.md: b491b5db6453d031a23c80bbcb7c8164cff827e501cf80c54a692935a2f30c95
  scenarios/an-unknown-config-key-is-named.md: 5921d3583d3215956bd741092fcd2c5451d6c2d37a3679bb2ecfd276c008ab10
  spec.md: 132cb3f81e9972cb86c3b202b543aa26ced5a3e73ad5a4703e558fb1a5b9a242
  tasks.md: 3c5c977a908f62319b1e8d588d26b7ea15c92ef284e68925fb7769b3a2f8f200
unexamined-by-reason:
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
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#019 — Config-Persisted Decisions Data Model": f5ee2009a16d0322
  "data-model.md#File location and lifecycle": f868ec8617d06824
  "data-model.md#Future sections": 63b1e62ebb30fa5d
  "data-model.md#Schema validation": e5c74c3edc7d32f1
  "data-model.md#Sections": cf30abd5da1d781c
  "data-model.md#Unknown keys": ab497b80a316a74c
  "data-model.md#`[pinned]` — file pinning": fd8aff40a9434ca2
  "plan.md": e3b0c44298fc1c14
  "plan.md#019 — Config-Persisted Decisions Plan": 5b492138ee59af31
  "plan.md#Affected Files": 048ef9d3cd36302a
  "plan.md#Overview": 0ee8a08b5a937d78
  "plan.md#Persisted decisions are config sections": ee7ac1a901d5136d
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The runtime half is owned by 022 and 063": 9481c881ad53ba7a
  "plan.md#Trade-offs": 1c882df2d2e71c4a
  "plan.md#Unknown keys are reported by name, never dropped": c4dc619d1b966b54
  "plan.md#Validation is per key, at the point of use": cefa1846a72a809e
  "plan.md#Writes leave the rest of the file intact": ef4410c91e9394a1
  "scenarios/an-unknown-config-key-is-named.md": 5473ad62d52d0e72
  "scenarios/an-unknown-config-key-is-named.md#An-unknown-config-key-is-named": f50be02c6a33947a
  "scenarios/an-unknown-config-key-is-named.md#Behavior": b9fd62cecf1ff32e
  "scenarios/an-unknown-config-key-is-named.md#Context": 50bae7c555fbd0a4
  "scenarios/an-unknown-config-key-is-named.md#Edge Cases": 33aab20b82b64845
  "scenarios/an-unknown-config-key-is-named.md#Open Questions": 20edda8881516e4e
  "scenarios/an-unknown-config-key-is-named.md#Resolved Questions": 2353c885aac392ee
  "spec.md": 6aec90b966930eea
  "spec.md#019 — Config-Persisted Decisions": 6e43d5f63c85f70b
  "spec.md#Acceptance Criteria": e94067cfaef904b3
  "spec.md#Applicable Rules": 9eb4723f2dc57f8b
  "spec.md#Behavior": e3b0053c8cdb6f9b
  "spec.md#Motivation": d87e2b9b042f0846
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 7ee60f2606073e0f
  "spec.md#Schema": 7fd26662310479aa
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#The runtime half is owned by 022 and 063"}
  BE-DEPS-007: {verdict: finding, tier: should, at: "plan.md#Affected Files", message: "The plan adds framework/bootstrap/ductus.md and docs/configuration.md to .github/workflows/runtime.yml's trigger paths, which is CI configuration, but commits to no automated dependency-vulnerability scan on dependency-set changes."}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Validation is per key, at the point of use"}
  BE-INPUT-002: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-INPUT-008: {verdict: addressed, cite: "data-model.md#File location and lifecycle"}
  BE-INPUT-011: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-LOCK-001: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-LOG-002: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#The runtime half is owned by 022 and 063"}
  BE-RACE-001: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-RACE-002: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  CFG-ENV-002: {verdict: waived, reason: "`docs/configuration.md` is the adopter's reference to `.ductus/config.toml`, read in the repository and installed by no row of the installer's Shared Files, beside the inventory the host reads, the installer's Project Configuration; `the_installer_documents_the_registry` and `the_configuration_doc_documents_the_registry` hold both to the registry's key set, so neither can omit or invent a key, while their descriptions of a key can drift (the plan's Trade-offs; the agent's recommendation, adopted by the operator, 2026-12-03)", decided-by: "unattributed"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  SEC-LOG-001: {verdict: addressed, cite: "data-model.md#Unknown keys"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 7
  deferred: 0
  waived: 6
  undispositioned: 0
decisions:
  - key: decision-reasons — Plan Trade-off 'Over MCP, stderr reaches the server log' rejects a notice list on every reader because it 'would have reopened 063, 062, 055, 030 and 067'; the reopens are the stated reason.
    outcome: waived
    reason: "advisory and no chore: the owner's 2026-10-20 decision (the scenario's Resolved Questions) chose where unknown keys are reported, and the trade-off also states the result the chosen option gives up; rewording its reason would re-decide it, which is the owner's"
    decided-at: 2026-11-14T02:18:25Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'Unknown keys are reported by name': 'serde drops every key its struct does not name' is an external-library claim with no citation."
    outcome: waived
    reason: "advisory and no chore: the sentence goes on to name what the runtime builds on it, `runtime/src/schema/config_keys.rs`, whose module docs state the same and whose per-reader tests fail when a reader's struct reads a key the registry lacks; it is serde's derive default, which those tests exercise, and a citation of serde's documentation would copy it"
    decided-at: 2026-12-03T01:04:12Z
    decided-by: rule
  - key: "grounding — Technical Decisions, Unknown keys: 'most halt or warn' (how the other readers treat a document that does not parse) is stated as fact with a citation for only two of them (derive-references, check-orphaned-references)."
    outcome: waived
    reason: "advisory and no chore: citing each other reader's parse-error contract is a survey of every config reader, not a mechanical edit; the two the sentence cites are the readers this plan changed, and each reader's own description states its contract"
    decided-at: 2026-12-03T18:48:05Z
    decided-by: rule
  - key: "grounding — Technical Decisions, Unknown keys, and Trade-offs, The session file: 'its top level is the exec walker's open seed' is a claim about how current code treats the session file, with no file-and-symbol citation or assumption marker."
    outcome: waived
    reason: "advisory and no chore: the sentence cites the scenario's second Resolved Question, which records the owner's decision not to examine the session file and its reason, and runtime/src/schema/config_keys.rs's module doc states the same"
    decided-at: 2026-12-03T18:48:05Z
    decided-by: rule
  - key: "grounding — Motivation: 'It surfaced interactive prompts for opt-in scaffolding (agent selection) that the adopter had already answered' is a descriptive claim about prior /ductus behavior with no citation, query or assumption marker."
    outcome: waived
    reason: "advisory and no chore: the Motivation describes /ductus before this spec, which git history holds, and states no current behaviour"
    decided-at: 2026-12-03T18:48:05Z
    decided-by: rule
  - key: "rule-assessment — BE-DEPS-007: The plan adds framework/bootstrap/ductus.md and docs/configuration.md to .github/workflows/runtime.yml's trigger paths, which is CI configuration, but commits to no automated dependency-vulnerability scan on dependency-set changes."
    outcome: waived
    reason: "advisory and no chore: the plan changes runtime.yml only by adding framework/bootstrap/ductus.md and docs/configuration.md to its trigger paths, so no dependency set changes; cargo audit --deny warnings runs in runtime.yml's audit job on every runtime/** change, the manifest and lockfile included"
    decided-at: 2026-12-03T18:48:05Z
    decided-by: rule
---

# Analysis — 019-config-decisions

## Summary

0 hard-fail, 0 blocking, 6 advisory; not blocking. 1 unexamined target(s). Dispositions: 7 fixed, 0 deferred, 6 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Technical Decisions, Unknown keys: 'most halt or warn' (how the other readers treat a document that does not parse) is stated as fact with a citation for only two of them (derive-references, check-orphaned-references). — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: citing each other reader's parse-error contract is a survey of every config reader, not a mechanical edit; the two the sentence cites are the readers this plan changed, and each reader's own description states its contract (decided by the rule)
- grounding — Technical Decisions, Unknown keys, and Trade-offs, The session file: 'its top level is the exec walker's open seed' is a claim about how current code treats the session file, with no file-and-symbol citation or assumption marker. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: the sentence cites the scenario's second Resolved Question, which records the owner's decision not to examine the session file and its reason, and runtime/src/schema/config_keys.rs's module doc states the same (decided by the rule)
- grounding — Motivation: 'It surfaced interactive prompts for opt-in scaffolding (agent selection) that the adopter had already answered' is a descriptive claim about prior /ductus behavior with no citation, query or assumption marker. — `specs/019-config-decisions/spec.md` — **waived**: advisory and no chore: the Motivation describes /ductus before this spec, which git history holds, and states no current behaviour (decided by the rule)
- decision-reasons — Trade-offs, Over MCP: the notice-list option is rejected 'at the cost of changing result contracts ... each reopening for it'; the reopen cost is the stated reason, beside the result given up (visibility to the agent). — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: the owner's 2026-10-20 decision (the scenario's Resolved Questions) chose where unknown keys are reported, and the trade-off also states the result the chosen option gives up; rewording its reason would re-decide it, which is the owner's (decided by the rule)
- grounding — Unknown keys section: 'serde drops every key its struct does not name' states a descriptive claim about library behavior with no citation or assumption marker. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: the sentence goes on to name what the runtime builds on it, `runtime/src/schema/config_keys.rs`, whose module docs state the same and whose per-reader tests fail when a reader's struct reads a key the registry lacks; it is serde's derive default, which those tests exercise, and a citation of serde's documentation would copy it (decided by the rule)
- rule-assessment — BE-DEPS-007: The plan adds framework/bootstrap/ductus.md and docs/configuration.md to .github/workflows/runtime.yml's trigger paths, which is CI configuration, but commits to no automated dependency-vulnerability scan on dependency-set changes. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: the plan changes runtime.yml only by adding framework/bootstrap/ductus.md and docs/configuration.md to its trigger paths, so no dependency set changes; cargo audit --deny warnings runs in runtime.yml's audit job on every runtime/** change, the manifest and lockfile included (decided by the rule)

## Deferred to other specs

*None.*

## Waived rules

- CFG-ENV-002 (MUST) — `docs/configuration.md` is the adopter's reference to `.ductus/config.toml`, read in the repository and installed by no row of the installer's Shared Files, beside the inventory the host reads, the installer's Project Configuration; `the_installer_documents_the_registry` and `the_configuration_doc_documents_the_registry` hold both to the registry's key set, so neither can omit or invent a key, while their descriptions of a key can drift (the plan's Trade-offs; the agent's recommendation, adopted by the operator, 2026-12-03) — decided by `unattributed`

## Contradictions

*None.*

## Unexamined targets

- root-absent: 1

## Fixed in this run

- grounding — Technical Decisions §Unknown keys are reported by name: 'Cargo's caret requirements treat 0.y as the compatibility boundary' is an external-system claim stated as fact with no link or command. — `specs/019-config-decisions/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions §Unknown keys are reported by name: 'the MCP server handles tool calls concurrently' describes current runtime behavior with no file-and-symbol citation. — `specs/019-config-decisions/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions §Unknown keys are reported by name: '`eprintln!` would panic on a broken pipe' is a claim about std behavior with no citation (the test config_unknown_keys.rs is named only elsewhere in Affected Files). — `specs/019-config-decisions/plan.md` — **fixed** (decided by the rule)
- grounding — Trade-offs: 'Over MCP, stderr reaches the server log, not the agent' describes host behavior as fact without a cited source. — `specs/019-config-decisions/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions 'Unknown keys...' states that `[host] cli-config-dir` is one 'which `Host::load` still reads as a fallback' without a file-and-symbol citation (runtime/src/host.rs is named only in Affected Files). — `specs/019-config-decisions/plan.md` — **fixed** (decided by the rule)
- grounding — Trade-offs states as fact that the README list 'lost `[review] unreviewed-push`' and that 'nothing held' it, citing no commit, file or command (§Grounding). — `specs/019-config-decisions/plan.md` — **fixed** (decided by the rule)
- grounding — Trade-offs, two documents: 'the host reads Project Configuration before the archive is fetched' states how the installer behaves with no citation to the procedure that orders it. — `specs/019-config-decisions/plan.md` — **fixed** (decided by the rule)

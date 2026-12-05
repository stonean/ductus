---
spec: 019-config-decisions
last-run: 2026-12-05T16:25:41Z
analyzed-against: 92953203b3c2edc97710828dc282d43b7039563d
hard-fail: 0
blocking-findings: 0
advisory: 3
unexamined: 1
analyzed-digest:
  data-model.md: 4c7811ab7e7812b839f3db01310225ebd433fedb6c1ec2708c5c483e76b5802e
  plan.md: dccb25ff8eb8b4cf607bbea0a6674e730951d9a29913e6564e1c683e782e9552
  review.md: a212df886827542110ba5b8346ca923297c2dbf2bd14278a23aff883a0986ca8
  scenarios/an-unknown-config-key-is-named.md: 5921d3583d3215956bd741092fcd2c5451d6c2d37a3679bb2ecfd276c008ab10
  spec.md: f01f6786b417f85c354b8e965126d51124c5ca11d806d52bca8b12c02f5913ce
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
  "plan.md#Trade-offs": 3bc885a9e15e9663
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
  "spec.md": b49be48cbc9b513b
  "spec.md#019 — Config-Persisted Decisions": 99f816fc34706959
  "spec.md#Acceptance Criteria": e94067cfaef904b3
  "spec.md#Applicable Rules": acb515c548a7bce3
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
  CFG-ENV-002: {verdict: waived, reason: "`docs/configuration.md` is the adopter's reference to `.ductus/config.toml`, read in the repository and installed by no row of the installer's Shared Files, beside the inventory the host reads, the installer's Project Configuration; `the_installer_documents_the_registry` and `the_configuration_doc_documents_the_registry` hold the page to every key the registry recognizes and the installer's section to all but the retired `[workflows]` and the legacy `[host] cli-config-dir`, so neither names a key the registry lacks and the page omits none, while their descriptions of a key can drift (the plan's Trade-offs; the agent's recommendation, adopted by the operator, 2026-12-03)", decided-by: "andy@stone.dev", decided-at: "2026-12-03T18:48:19Z"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  SEC-LOG-001: {verdict: addressed, cite: "data-model.md#Unknown keys"}
rules-judged: 305
rules-carried: 1
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 3
  undispositioned: 0
decisions:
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

0 hard-fail, 0 blocking, 3 advisory; not blocking. 1 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 3 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Motivation states as fact that before this spec /ductus surfaced interactive prompts for opt-in scaffolding (agent selection) the adopter had already answered, with no citation or assumption marker. — `specs/019-config-decisions/spec.md` — **waived**: advisory and no chore: the Motivation describes /ductus before this spec, which git history holds, and states no current behaviour (decided by the rule)
- grounding — Unknown keys (Trade-offs, session file) states that the session file's top level is the exec walker's open seed, a descriptive claim about existing code with no file-and-symbol citation. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: the sentence cites the scenario's second Resolved Question, which records the owner's decision not to examine the session file and its reason, and runtime/src/schema/config_keys.rs's module doc states the same (decided by the rule)
- rule-assessment — BE-DEPS-007: The plan adds framework/bootstrap/ductus.md and docs/configuration.md to .github/workflows/runtime.yml's trigger paths, which is CI configuration, but commits to no automated dependency-vulnerability scan on dependency-set changes. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: the plan changes runtime.yml only by adding framework/bootstrap/ductus.md and docs/configuration.md to its trigger paths, so no dependency set changes; cargo audit --deny warnings runs in runtime.yml's audit job on every runtime/** change, the manifest and lockfile included (decided by the rule)

## Deferred to other specs

*None.*

## Waived rules

- CFG-ENV-002 (MUST) — `docs/configuration.md` is the adopter's reference to `.ductus/config.toml`, read in the repository and installed by no row of the installer's Shared Files, beside the inventory the host reads, the installer's Project Configuration; `the_installer_documents_the_registry` and `the_configuration_doc_documents_the_registry` hold the page to every key the registry recognizes and the installer's section to all but the retired `[workflows]` and the legacy `[host] cli-config-dir`, so neither names a key the registry lacks and the page omits none, while their descriptions of a key can drift (the plan's Trade-offs; the agent's recommendation, adopted by the operator, 2026-12-03) — decided by `andy@stone.dev` at `2026-12-03T18:48:19Z`

## Contradictions

*None.*

## Unexamined targets

- root-absent: 1

## Fixed in this run

*None.*

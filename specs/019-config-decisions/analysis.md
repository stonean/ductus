---
spec: 019-config-decisions
last-run: 2026-12-03T01:04:12Z
analyzed-against: 6626af33f17d13b3cff5f0e2bcdc85734d7fb1d7
hard-fail: 0
blocking-findings: 0
advisory: 7
unexamined: 1
analyzed-digest:
  data-model.md: 4987aa08476438494a0c8351e96db5c6cd577e5359cf9baaf945f48fe63726aa
  plan.md: 367c285a127466e594996961809f06501134b6f44c069bbe9be766cd9119db12
  review.md: 646460b31c4aa628ef4886b082db1b862b3a1bf4fb06845ee7eecf73aa6bdf45
  scenarios/an-unknown-config-key-is-named.md: 5921d3583d3215956bd741092fcd2c5451d6c2d37a3679bb2ecfd276c008ab10
  spec.md: f95a8ee7883dc340af5b826cc8a9ecc64f9f7ab5b9312c8e72134e731ce8dc4e
  tasks.md: 77b717340cc91d53eedb1d81bf085a0eff1e1c07e20193f6ad7fd7cf064260af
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
  security-backend.md: c9d90cf6bfa6e4f5492e6d1a49e073fbee467ba08c7788bf6c7224ae8bd5d411
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#019 — Config-Persisted Decisions Data Model": f5ee2009a16d0322
  "data-model.md#File location and lifecycle": f868ec8617d06824
  "data-model.md#Future sections": 63b1e62ebb30fa5d
  "data-model.md#Schema validation": e5c74c3edc7d32f1
  "data-model.md#Sections": cf30abd5da1d781c
  "data-model.md#Unknown keys": d398166703c967d7
  "data-model.md#`[pinned]` — file pinning": fd8aff40a9434ca2
  "plan.md": e3b0c44298fc1c14
  "plan.md#019 — Config-Persisted Decisions Plan": 5b492138ee59af31
  "plan.md#Affected Files": d69d91c808243d54
  "plan.md#Overview": d4768fd6378e2efd
  "plan.md#Persisted decisions are config sections": ee7ac1a901d5136d
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The runtime half is owned by 022 and 063": b5ccb2c65cccf6c2
  "plan.md#Trade-offs": 311797268e9ff4fa
  "plan.md#Unknown keys are reported by name, never dropped": 346d71ec6d432648
  "plan.md#Validation is per key, at the point of use": cefa1846a72a809e
  "plan.md#Writes leave the rest of the file intact": ef4410c91e9394a1
  "scenarios/an-unknown-config-key-is-named.md": 5473ad62d52d0e72
  "scenarios/an-unknown-config-key-is-named.md#An-unknown-config-key-is-named": f50be02c6a33947a
  "scenarios/an-unknown-config-key-is-named.md#Behavior": b9fd62cecf1ff32e
  "scenarios/an-unknown-config-key-is-named.md#Context": 50bae7c555fbd0a4
  "scenarios/an-unknown-config-key-is-named.md#Edge Cases": 33aab20b82b64845
  "scenarios/an-unknown-config-key-is-named.md#Open Questions": 20edda8881516e4e
  "scenarios/an-unknown-config-key-is-named.md#Resolved Questions": 2353c885aac392ee
  "spec.md": dd2dd9233bcd4513
  "spec.md#019 — Config-Persisted Decisions": 6e43d5f63c85f70b
  "spec.md#Acceptance Criteria": ad61be07cfbea7dc
  "spec.md#Behavior": e3b0053c8cdb6f9b
  "spec.md#Motivation": d87e2b9b042f0846
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 7ee60f2606073e0f
  "spec.md#Schema": be439c2d5f5f8ead
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#The runtime half is owned by 022 and 063"}
  BE-DEPS-007: {verdict: finding, tier: should, at: "plan.md#Affected Files", message: "The plan changes CI configuration (.github/workflows/runtime.yml trigger paths) but commits to no automated dependency-vulnerability scan on dependency-set changes."}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Validation is per key, at the point of use"}
  BE-INPUT-002: {verdict: addressed, cite: "data-model.md#Unknown keys"}
  BE-INPUT-008: {verdict: addressed, cite: "data-model.md#File location and lifecycle"}
  BE-INPUT-011: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-LOCK-001: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-LOG-002: {verdict: addressed, cite: "data-model.md#Unknown keys"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#The runtime half is owned by 022 and 063"}
  BE-RACE-001: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-RACE-002: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  BE-RACE-003: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
  SEC-LOG-001: {verdict: addressed, cite: "plan.md#Unknown keys are reported by name, never dropped"}
rules-judged: 305
rules-carried: 1
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 7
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
  - key: "grounding — Technical Decisions, 'Unknown keys are reported by name': 'Host::load still reads [host] cli-config-dir as a fallback' is a claim about current code, cited only to the registry's own list."
    outcome: waived
    reason: "advisory and no chore: `runtime/src/host.rs`'s module docs state the fallback to the config file's `[host] cli-config-dir`, and the registry the sentence names is held to each reader's struct by its `fields_of` test"
    decided-at: 2026-12-03T01:04:12Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'Unknown keys are reported by name' (stderr readers paragraph): 'the MCP server handles tool calls concurrently' has no citation."
    outcome: waived
    reason: "advisory and no chore: a premise about the MCP SDK's request handling, not this repository's code; the design it motivates, a process-wide record held under a `Mutex` only for the check-and-insert, is correct whether or not calls overlap, so no requirement rests on the claim"
    decided-at: 2026-12-03T01:04:12Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'The runtime half is owned by 022 and 063': 'Cargo's caret requirements treat 0.y as the compatibility boundary' is an external-tool claim with no link."
    outcome: waived
    reason: "advisory and no chore: 022's data model (Versioning of these schemas) states the same rule with its source, the Cargo Book's Specifying Dependencies, Caret requirements; a link here would copy it"
    decided-at: 2026-12-03T01:04:12Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'Unknown keys are reported by name' (stderr readers paragraph): 'eprintln! would panic on a broken pipe' has no citation beside the claim."
    outcome: waived
    reason: "advisory and no chore: `runtime/tests/config_unknown_keys.rs`'s `a_warning_stderr_cannot_take_does_not_fail_the_run` holds the drop against a pipe whose reader has gone, and `AGENTS.md`'s Gotchas state the panic; the sentence says why the code drops the write"
    decided-at: 2026-12-03T01:04:12Z
    decided-by: rule
  - key: "rule-assessment — BE-DEPS-007: The plan changes CI configuration (.github/workflows/runtime.yml trigger paths) but commits to no automated dependency-vulnerability scan on dependency-set changes."
    outcome: waived
    reason: "advisory and no chore: 019's plan changes runtime.yml only to add framework/bootstrap/ductus.md to its trigger paths, so no dependency set changes; cargo audit --deny warnings runs in runtime.yml's audit job on every runtime/** change (as 024's analysis waived the same finding)"
    decided-at: 2026-12-03T01:04:12Z
    decided-by: rule
---

# Analysis — 019-config-decisions

## Summary

0 hard-fail, 0 blocking, 7 advisory; not blocking. 1 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 7 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Technical Decisions, 'Unknown keys are reported by name': 'serde drops every key its struct does not name' is an external-library claim with no citation. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: the sentence goes on to name what the runtime builds on it, `runtime/src/schema/config_keys.rs`, whose module docs state the same and whose per-reader tests fail when a reader's struct reads a key the registry lacks; it is serde's derive default, which those tests exercise, and a citation of serde's documentation would copy it (decided by the rule)
- grounding — Technical Decisions, 'Unknown keys are reported by name': 'Host::load still reads [host] cli-config-dir as a fallback' is a claim about current code, cited only to the registry's own list. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: `runtime/src/host.rs`'s module docs state the fallback to the config file's `[host] cli-config-dir`, and the registry the sentence names is held to each reader's struct by its `fields_of` test (decided by the rule)
- grounding — Technical Decisions, 'Unknown keys are reported by name' (stderr readers paragraph): 'the MCP server handles tool calls concurrently' has no citation. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: a premise about the MCP SDK's request handling, not this repository's code; the design it motivates, a process-wide record held under a `Mutex` only for the check-and-insert, is correct whether or not calls overlap, so no requirement rests on the claim (decided by the rule)
- grounding — Technical Decisions, 'The runtime half is owned by 022 and 063': 'Cargo's caret requirements treat 0.y as the compatibility boundary' is an external-tool claim with no link. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: 022's data model (Versioning of these schemas) states the same rule with its source, the Cargo Book's Specifying Dependencies, Caret requirements; a link here would copy it (decided by the rule)
- grounding — Technical Decisions, 'Unknown keys are reported by name' (stderr readers paragraph): 'eprintln! would panic on a broken pipe' has no citation beside the claim. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: `runtime/tests/config_unknown_keys.rs`'s `a_warning_stderr_cannot_take_does_not_fail_the_run` holds the drop against a pipe whose reader has gone, and `AGENTS.md`'s Gotchas state the panic; the sentence says why the code drops the write (decided by the rule)
- decision-reasons — Trade-offs, 'Over MCP, stderr reaches the server log': the reason for rejecting a notice list on every reader is that it 'would have reopened 063, 062, 055, 030 and 067 for their result contracts' (a reopen cost); the result given up is not stated. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: the owner's 2026-10-20 decision (the scenario's Resolved Questions) chose where unknown keys are reported, and the trade-off also states the result the chosen option gives up; rewording its reason would re-decide it, which is the owner's (decided by the rule)
- rule-assessment — BE-DEPS-007: The plan changes CI configuration (.github/workflows/runtime.yml trigger paths) but commits to no automated dependency-vulnerability scan on dependency-set changes. — `specs/019-config-decisions/plan.md` — **waived**: advisory and no chore: 019's plan changes runtime.yml only to add framework/bootstrap/ductus.md to its trigger paths, so no dependency set changes; cargo audit --deny warnings runs in runtime.yml's audit job on every runtime/** change (as 024's analysis waived the same finding) (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- root-absent: 1

## Fixed in this run

*None.*

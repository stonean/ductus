---
spec: 030-cross-service-references
last-run: 2026-11-29T18:49:48Z
analyzed-against: ccecdd5a59478086fd1347c0e578e55001fe0091
hard-fail: 0
blocking-findings: 0
advisory: 1
unexamined: 7
analyzed-digest:
  data-model.md: b740572c415889b731fefbf482f91315fbbcf4fbd8a7867b581a8eeadcb069c6
  plan.md: adea797b49c43fccd662a366a6ae2751530d779fb8c48800bbed1dcb63d03edc
  review.md: 6ae3655fc82ac253f26dd2eb921679daa90c9658e22f333a5a1bd99a02eeed6b
  scenarios/malformed-and-scenario-links-are-reported.md: c172f4ce6fb2039c127f2a0767b1e289977fafdd4facfc3e5a65d092f1a8f30e
  scenarios/referenced-service-spec-root.md: bc1bdcbfac6d001a4592a20dec35f9976cefa4e17df43ae7eb961bab4283c166
  scenarios/registration-writes-through-a-primitive.md: b13f9c155b491f0b5b25e2a87efce7841e676f205f1ca2f5d28496d0176ae388
  scenarios/unreachable-services-keep-their-entries.md: 859f50743f4ba9a1f0a6cf57b0fc2fa075abb822e0858442d917d4a1c11b775c
  spec.md: 6ce3225c1f6669f513cc43e5309ebbd8fe1d5f5ee1948fc13d89f562f9ab6d6f
  tasks.md: 32a61d9d7275af54a6b1078c2524a02f589599915a25d3d92041415169327465
unexamined-by-reason:
  never-existed: 1
  root-absent: 6
rule-digest:
  accessibility-frontend.md: 20fb956e35bb749f061090adf631329bafe3e37662a4e47b0076b697784bbf50
  api-backend.md: 8e496f92a50b68b1ae8b1954e30a85dd142dc65d3b3882089f9c48560096d800
  concurrency-backend.md: 2650d82125bd67945fd327f7fb9f76c57ca10d165925733139afa3cd50562dd4
  configuration-cross.md: 050a5b8dd375fe4790f5d92753db27ae53ac730db1557cbee84b923b72499ca9
  observability-backend.md: c36af8f004e95bafdb260d1a639ece53d64099855dfe6bd2e1754795d83be6b2
  performance-backend.md: f14131dc59688f068afb1c239aa5a6031b163bfac1ec702f2d28df808e26b814
  performance-frontend.md: 892bcab669f003264587558fe8234c3efcdfd835e93b38c9eeb07060f1e9e037
  quality-cross.md: fe166676f0783399c7c2fba6182c65784cd5c429b02d831911823cad1bf608a6
  reliability-backend.md: 26c045df79b6a99319bd7dfa09490b4a2d5ac742eee70a6b3ad0235d49093d2a
  security-backend.md: c9d90cf6bfa6e4f5492e6d1a49e073fbee467ba08c7788bf6c7224ae8bd5d411
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#030 — Cross-Service References Data Model": 4d4d1c029383a56a
  "data-model.md#Cross-service reference": 3c520bf99504492c
  "data-model.md#References index (`references:` frontmatter)": 84c4bd679a4dac63
  "data-model.md#Resolution outcome": 7c7c4597805fdb0c
  "data-model.md#Resolution record": 338f233bb96ef331
  "data-model.md#Service registry entry": bc7de0dda630bec4
  "plan.md": e3b0c44298fc1c14
  "plan.md#030 — Cross-Service References Plan": 5751a698f85a0fac
  "plan.md#Affected Files": 4916465ddd9340c5
  "plan.md#D1 — Registry: `.ductus/config.toml [services]`": 24ba852821f48ad2
  "plan.md#D2 — Reference syntax and harvesting": acb32df9f8026dc4
  "plan.md#D3 — Runtime primitive: `resolve-references`": de626c1f51140fe5
  "plan.md#D4 — Command integration": aec5deede8a74291
  "plan.md#D5 — Constitution and frontmatter schema": 358c18a492f3451a
  "plan.md#D6 — Registration command `/{project}:link`": 9697f99ec5c16039
  "plan.md#Overview": 482240b8df44e9ed
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Trade-offs": 1299064b26066d83
  "scenarios/malformed-and-scenario-links-are-reported.md": a7a2042f15d46a29
  "scenarios/malformed-and-scenario-links-are-reported.md#Behavior": 1b82da08fabb4768
  "scenarios/malformed-and-scenario-links-are-reported.md#Context": afdbc74f22317ff4
  "scenarios/malformed-and-scenario-links-are-reported.md#Edge Cases": a43f41fa3a915486
  "scenarios/malformed-and-scenario-links-are-reported.md#Malformed-and-scenario-links-are-reported": 4fee2e0646ad2958
  "scenarios/malformed-and-scenario-links-are-reported.md#Open Questions": a912e848c668b5b9
  "scenarios/malformed-and-scenario-links-are-reported.md#Resolved Questions": 34cc1a6081eff573
  "scenarios/referenced-service-spec-root.md": 916aeeccaaf50dc4
  "scenarios/referenced-service-spec-root.md#Behavior": a15d5266a59e9577
  "scenarios/referenced-service-spec-root.md#Context": 0f7d14829859ca30
  "scenarios/referenced-service-spec-root.md#Edge Cases": 64757ee6228507f1
  "scenarios/referenced-service-spec-root.md#Open Questions": a912e848c668b5b9
  "scenarios/referenced-service-spec-root.md#Referenced-service-spec-root": e3c80da29313ebcd
  "scenarios/referenced-service-spec-root.md#Resolved Questions": f57e2fe97be8dc2e
  "scenarios/registration-writes-through-a-primitive.md": a7a2042f15d46a29
  "scenarios/registration-writes-through-a-primitive.md#Behavior": 6aa26e88c50b22fa
  "scenarios/registration-writes-through-a-primitive.md#Context": 76e4542d041d0ebf
  "scenarios/registration-writes-through-a-primitive.md#Edge Cases": 67a0731706f0b72f
  "scenarios/registration-writes-through-a-primitive.md#Open Questions": 9fc5979d590cdb97
  "scenarios/registration-writes-through-a-primitive.md#Registration-writes-through-a-primitive": 8c5f3df8f5a12752
  "scenarios/registration-writes-through-a-primitive.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/unreachable-services-keep-their-entries.md": 916aeeccaaf50dc4
  "scenarios/unreachable-services-keep-their-entries.md#Behavior": afe731ce15624d06
  "scenarios/unreachable-services-keep-their-entries.md#Context": 39fb9e7cf0a80fd7
  "scenarios/unreachable-services-keep-their-entries.md#Edge Cases": 06b9c0018a17237b
  "scenarios/unreachable-services-keep-their-entries.md#Open Questions": 9fc5979d590cdb97
  "scenarios/unreachable-services-keep-their-entries.md#Resolved Questions": 5bd51d5fece16b12
  "scenarios/unreachable-services-keep-their-entries.md#Unreachable-services-keep-their-entries": 71f3964742bb9f78
  "spec.md": 2cf6ceba4009aada
  "spec.md#030 — Cross-Service References": f8d8230a7db2735d
  "spec.md#Acceptance Criteria": 957228c8cfc5af49
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Brownfield adoption": c54959a03c72304c
  "spec.md#Declaring a reference": 2c9223acf8b00884
  "spec.md#Informative, not a dependency": f7fef8b2b5b3059c
  "spec.md#Non-Goals": 626690a1320398cf
  "spec.md#Open Questions": debdbe365599690e
  "spec.md#Resolved Questions": 247fd2d14127aae3
  "spec.md#Resolving the linked status": 313e86b9a855f6a9
  "spec.md#See also": a45e1580c86d86c4
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "scenarios/malformed-and-scenario-links-are-reported.md#Behavior"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#D1 — Registry: `.ductus/config.toml [services]`"}
  BE-INPUT-002: {verdict: addressed, cite: "scenarios/referenced-service-spec-root.md#Behavior"}
  BE-INPUT-004: {verdict: addressed, cite: "scenarios/malformed-and-scenario-links-are-reported.md#Edge Cases"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#D3 — Runtime primitive: `resolve-references`"}
  BE-RACE-003: {verdict: addressed, cite: "scenarios/registration-writes-through-a-primitive.md#Behavior"}
  BE-TXN-002: {verdict: addressed, cite: "scenarios/registration-writes-through-a-primitive.md#Edge Cases"}
  BE-TXN-004: {verdict: addressed, cite: "scenarios/registration-writes-through-a-primitive.md#Edge Cases"}
  CFG-ENV-001: {verdict: addressed, cite: "data-model.md#Service registry entry"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#D1 — Registry: `.ductus/config.toml [services]`"}
  CFG-ENV-003: {verdict: addressed, cite: "data-model.md#Service registry entry"}
  CFG-ENV-008: {verdict: addressed, cite: "data-model.md#Service registry entry"}
  CFG-ENV-009: {verdict: addressed, cite: "data-model.md#Service registry entry"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#D1 — Registry: `.ductus/config.toml [services]`"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "scenarios/unreachable-services-keep-their-entries.md#Behavior"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#Affected Files"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 9
  deferred: 0
  waived: 1
  undispositioned: 0
decisions:
  - key: "body-path-existence — names `runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md`, which existed in this repository and no longer resolves: \"Spec 030's review of 2026-11-28 judged AC7 and AC8 not met. `derive-references` (`runtime/src/primitives/derive_references.rs`, `find_spec_segment` and `reference_of`) harvested a body link only when its path held `/<root>/NNN-slug/spec.md` or `spec-and-plan.md`, and, for a registered service whose checkout is reachable, only when `<root>` is that checkout's own spec root. Any other link to a registered repo never entered the `references:` index, so `resolve-references` never classified it: a spec-shaped link with the wrong root segment (`runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md`, since renamed `refs-wrong-root-harvested.md`, pinned that as intended), one with a mistyped file name, and a link to a scenario. Each got no status and no finding. The spec's Behavior called such a reference `broken`, and a scenario target `unknown — status unreadable`, and its Resolved Questions say a broken link never hides behind a benign unknown. No version built either case: the first harvester folded a scenario link into its feature's status, and the `spec.md` anchor the scenario `referenced-service-spec-root` added drops it. The operator decided the code is wrong (the agent's recommendation, adopted by the operator, 2026-11-28).\""
    outcome: waived
    reason: the scenario's Context is the account of what task 17 fixed and names the golden by the name it had then, beside its successor `refs-wrong-root-harvested.md`; a retired filename stays in the record of a decision (constitution §drift-prevention), so it is no chore to remove
    decided-at: 2026-11-29T18:49:48Z
    decided-by: rule
---

# Analysis — 030-cross-service-references

## Summary

0 hard-fail, 0 blocking, 1 advisory; not blocking. 7 unexamined target(s). Dispositions: 9 fixed, 0 deferred, 1 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- body-path-existence — names `runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md`, which existed in this repository and no longer resolves: "Spec 030's review of 2026-11-28 judged AC7 and AC8 not met. `derive-references` (`runtime/src/primitives/derive_references.rs`, `find_spec_segment` and `reference_of`) harvested a body link only when its path held `/<root>/NNN-slug/spec.md` or `spec-and-plan.md`, and, for a registered service whose checkout is reachable, only when `<root>` is that checkout's own spec root. Any other link to a registered repo never entered the `references:` index, so `resolve-references` never classified it: a spec-shaped link with the wrong root segment (`runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md`, since renamed `refs-wrong-root-harvested.md`, pinned that as intended), one with a mistyped file name, and a link to a scenario. Each got no status and no finding. The spec's Behavior called such a reference `broken`, and a scenario target `unknown — status unreadable`, and its Resolved Questions say a broken link never hides behind a benign unknown. No version built either case: the first harvester folded a scenario link into its feature's status, and the `spec.md` anchor the scenario `referenced-service-spec-root` added drops it. The operator decided the code is wrong (the agent's recommendation, adopted by the operator, 2026-11-28)." — `specs/030-cross-service-references/scenarios/malformed-and-scenario-links-are-reported.md` — **waived**: the scenario's Context is the account of what task 17 fixed and names the golden by the name it had then, beside its successor `refs-wrong-root-harvested.md`; a retired filename stays in the record of a decision (constitution §drift-prevention), so it is no chore to remove (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 1
- root-absent: 6

## Fixed in this run

- grounding — the opening paragraph states as fact that `derive-dependencies` resolves `](../NNN-slug/…)` and nothing else, with no file-and-symbol citation; it now cites `derive_dependencies.rs` `harvest` — `specs/030-cross-service-references/spec.md` — **fixed** (decided by the rule)
- grounding — the opening paragraph's claim that `/{project}:analyze`'s reference checks are sibling-only was cited only for §cross-spec-impact; it now cites `check-artifacts`' families in `check_artifacts.rs` — `specs/030-cross-service-references/spec.md` — **fixed** (decided by the rule)
- grounding — the opening paragraph said in the present tense that `ductus` has no way to express a cross-repo relationship, which this spec now provides; it reads in the past tense — `specs/030-cross-service-references/spec.md` — **fixed** (decided by the rule)
- grounding — the Resolved Question on a usable checkout stated as fact that an uninitialised submodule leaves an empty directory, with no command; it now cites `git submodule status` on a clone without `--recurse-submodules`, run on git 2.56.1 — `specs/030-cross-service-references/spec.md` — **fixed** (decided by the rule)
- grounding — D1 states that `[constitutions.*]` halts the same way on a malformed entry, citing nothing; it now cites `resolve_constitutions.rs` and `ductus.md`'s Validating the registry — `specs/030-cross-service-references/plan.md` — **fixed** (decided by the rule)
- grounding — D2 states that `derive-references` honors `derive-dependencies`' exclusions from one scanner both use, citing no file or symbol; it now cites `spec_links.rs` `harvestable_lines` — `specs/030-cross-service-references/plan.md` — **fixed** (decided by the rule)
- grounding — D3 states the established primitive pattern with no file named; it now cites `traverse_deps.rs` `run` and `PrimitiveError` in `primitives/mod.rs` — `specs/030-cross-service-references/plan.md` — **fixed** (decided by the rule)
- grounding — D6 states that `/{project}:link` uses the same one-at-a-time interaction as `/{project}:clarify`, with its command file not named; it now cites `clarify.md` step 6 — `specs/030-cross-service-references/plan.md` — **fixed** (decided by the rule)
- grounding — D6 states the additive discipline already used for `.mcp.json` and permission merges, with no primitive or file citation; it now cites `ductus.md` §MCP wiring and `merge_permissions.rs` — `specs/030-cross-service-references/plan.md` — **fixed** (decided by the rule)

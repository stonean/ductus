---
spec: 025-rule-opt-out
last-run: 2026-12-02T23:49:35Z
analyzed-against: 4f0511ef8878617bc75914fce757cc7bc1665d83
hard-fail: 0
blocking-findings: 0
advisory: 2
unexamined: 9
analyzed-digest:
  plan.md: c280be62d2678948490ff6035b324bdee2af07817f22489e635192aec21e76d9
  review.md: 777ea9bd1e86ef186354d3555c71e6224860ac160093dae01091efb83e311bb5
  scenarios/a-malformed-disabled-entry-fails-fast.md: 2c8cdef7961d88bdad1855cc774ca812583a0ae13d74ee033efd7c36a1c7575f
  spec.md: 3f9f4e4ea12439dcf7e364d3d686f899596d0789604fd0e16f8cfcd49d6ea8fc
  tasks.md: 60ec1171fef49298129383ddf6afe24c720fdb963530012e26fbec5a51d4f7ca
unexamined-by-reason:
  never-existed: 2
  not-a-live-claim: 7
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
  "plan.md": e3b0c44298fc1c14
  "plan.md#025 — Rule-file opt-out via `.ductus/config.toml` Plan": fe0e9d1890f2a023
  "plan.md#Affected Files": 2d07aefab84c92e2
  "plan.md#Analysis honors the list (AC10)": 8ff1df94bbc6898e
  "plan.md#Considered and rejected": 8ca9ace16631a3a8
  "plan.md#Constitution edit": edb1082aecf0fb1c
  "plan.md#Cross-spec impact": db74afc74b20e063
  "plan.md#Example TOML block": 9b216a56aec3cb56
  "plan.md#Exit code invariance": f694385288401295
  "plan.md#Known limitations": 953b897af972cfe0
  "plan.md#Notice ordering and whitespace handling": 1c7221fc8eb59b34
  "plan.md#Overview": 43b3789fc3f40b19
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Trade-offs": 6d48e49804e54ced
  "plan.md#Where the disabled list is consulted": c3b51c5f0f5fd3cb
  "plan.md#`/ductus:status` integration": 5ccce644b35ec293
  "plan.md#`scripts/lint-ductus-toml.sh` — out of scope": 2d464aa72d4020f1
  "scenarios/a-malformed-disabled-entry-fails-fast.md": 5473ad62d52d0e72
  "scenarios/a-malformed-disabled-entry-fails-fast.md#A-malformed-disabled-entry-fails-fast": 1328f46bb8650253
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Behavior": d4cf38900169fd4f
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Context": 43648bdb796b6ad8
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Edge Cases": b9cba0fa39d6ba24
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-malformed-disabled-entry-fails-fast.md#Resolved Questions": b5f7b98fb3491576
  "spec.md": 89606a2b3fa271da
  "spec.md#025 — Rule-file opt-out via `.ductus/config.toml`": 1bc3217b651d7741
  "spec.md#Acceptance Criteria": 4ebb7d38b6800a84
  "spec.md#Affected files": eea7f96f1a5e4aa4
  "spec.md#Motivation": 720922535b53cdac
  "spec.md#Non-goals": 8c1e4bb710b25b12
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 789bb55d0f767a68
rule-verdicts:
  BE-CACHE-002: {verdict: addressed, cite: "plan.md#Analysis honors the list (AC10)"}
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Exit code invariance"}
  BE-INPUT-011: {verdict: addressed, cite: "plan.md#Exit code invariance"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#Analysis honors the list (AC10)"}
  CFG-ENV-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Affected Files"}
  CFG-ENV-003: {verdict: addressed, cite: "scenarios/a-malformed-disabled-entry-fails-fast.md#Behavior"}
  CFG-ENV-008: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  CFG-ENV-012: {verdict: addressed, cite: "spec.md#Non-goals"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 16
  deferred: 0
  waived: 2
  undispositioned: 0
decisions:
  - key: "grounding — Acceptance Criteria AC3 (rewording note): 'the directory is specs/rules/ in an adopting project and framework/rules/ here' is an uncited claim about project layout (borderline; waived by the host as ticked-criterion text)."
    outcome: waived
    reason: the claim sits in a ticked criterion's text, which the review judged met against the code; a citation added there changes the criterion's text and leaves it unjudged for no change of claim, and the layout it states is the one framework/commands/review.md's Inputs states
    decided-at: 2026-12-02T23:49:35Z
    decided-by: rule
  - key: "grounding — Overview: 'There was no new module, no new parser, no new CLI surface — .ductus/config.toml was read ad-hoc by the agent runtime in each command' describes the system as it was; it is tensed and tied to spec 020's tech-stack-verified precedent but cites no file (borderline)."
    outcome: waived
    reason: the sentence states the change's shape when the spec was planned, tensed so and tied to spec 020's precedent, which it cites; a file at that commit adds no claim the precedent does not
    decided-at: 2026-12-02T23:49:35Z
    decided-by: rule
---

# Analysis — 025-rule-opt-out

## Summary

0 hard-fail, 0 blocking, 2 advisory; not blocking. 9 unexamined target(s). Dispositions: 16 fixed, 0 deferred, 2 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Acceptance Criteria AC3 (rewording note): 'the directory is specs/rules/ in an adopting project and framework/rules/ here' is an uncited claim about project layout (borderline; waived by the host as ticked-criterion text). — `specs/025-rule-opt-out/spec.md` — **waived**: the claim sits in a ticked criterion's text, which the review judged met against the code; a citation added there changes the criterion's text and leaves it unjudged for no change of claim, and the layout it states is the one framework/commands/review.md's Inputs states (decided by the rule)
- grounding — Overview: 'There was no new module, no new parser, no new CLI surface — .ductus/config.toml was read ad-hoc by the agent runtime in each command' describes the system as it was; it is tensed and tied to spec 020's tech-stack-verified precedent but cites no file (borderline). — `specs/025-rule-opt-out/plan.md` — **waived**: the sentence states the change's shape when the spec was planned, tensed so and tied to spec 020's precedent, which it cites; a file at that commit adds no claim the precedent does not (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 2
- not-a-live-claim: 7

## Fixed in this run

- grounding — Trade-offs, Considered and rejected: 'Ductus has no shared parser — each command's markdown instructions tell the agent to read the file ad-hoc' is a descriptive claim about the existing system with no file-and-symbol citation (the plan itself cites runtime/src/primitives/dashboard.rs and discover_rule_files.rs as readers). — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Trade-offs, Known limitations: 'consistent with the rest of .ductus/config.toml reads in the codebase' asserts how current reads behave, uncited and unhedged. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Exit code invariance: 'The runtime is pre-1.0' and 'Cargo's caret requirements make the minor version the compatibility boundary below 1.0' are stated as fact, citing neither runtime/Cargo.toml nor Cargo's documentation. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Motivation, option 1: that pinning a file in .ductus/config.toml [pinned] files means 'the next ductus update can't push improvements to a file the adopter is now maintaining' describes current pin behavior with no citation. — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, Exit code for malformed disabled entries: 'Waivers live in review.md, not in configuration, and keep their warn-and-skip handling' describes existing behavior with no cited source (framework/reference/review.md section on malformed waivers is named only in the plan). — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, `scripts/lint-ductus-toml.sh` out of scope: 'Verified during planning: the script does not exist' states an absence as verified with no command or query cited. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Example TOML block: 'a framework/templates/project/ductus-toml.md file that does not exist' is an uncited claim about the existing tree. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Analysis honors the list (AC10): that without the file a shipped rule's citation 'would read as not installed and go unexamined' and a project-authored file's 'as an unknown rule, which blocks' (also under Trade-offs) describes check-rule-ids behavior with no cited primitive description or test (borderline). — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, Analysis honors the list (AC10): 'check-departures still finds its tiers' and 'the rule-file integrity checks still read the file' describe current check behavior uncited (borderline). — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Cross-spec impact: 'Both owners are done' states 022's and 082's current status as fact without a cited source (borderline; status is derivable from frontmatter). — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Non-goals, approval requirements: 'ductus has no runtime that can verify a second person approved' is an uncited descriptive claim, cited only indirectly to spec 020's Resolved Questions, and the runtime now exists (borderline). — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- grounding — Non-goals, CLI shortcut: 'the waiver design itself avoids gratuitous symmetry (no --unwaive, no --list-waivers)' describes the existing review waiver surface with no cited source (borderline). — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- grounding — Resolved Questions, Section placement: 'The existing [review] tech-stack-verified precedent' and 'keys that affect /ductus:review behavior live in [review]' are uncited in that entry (AC9 cites spec 020 elsewhere) (borderline). — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- grounding — Technical Decisions, /ductus:status integration: 'framework/commands/status.md step 6 already lists below-the-table callouts' and the lowercase callout format no longer state the code: the pipeline view renders 'Disabled rule files: <N> (<config file>) — <basenames>' (runtime/src/primitives/pipeline_view.rs, config_items), and the Affected Files row named status.md for it. — `specs/025-rule-opt-out/plan.md` — **fixed** (decided by the rule)
- grounding — Motivation, option 2: 'Waivers are per-(rule, file, site)' describes the existing waiver design with no cited source. — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)
- grounding — Non-goals, CLI shortcut: 'waivers are added dozens of times across a project's life; a disabled-rule-file entry one to three times total' states a frequency with no method or source. — `specs/025-rule-opt-out/spec.md` — **fixed** (decided by the rule)

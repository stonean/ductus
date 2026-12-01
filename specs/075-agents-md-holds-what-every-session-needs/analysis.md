---
spec: 075-agents-md-holds-what-every-session-needs
last-run: 2026-12-01T22:53:02Z
analyzed-against: 12728077a93d34a0fe1caecae1e9a7317456ca6a
hard-fail: 0
blocking-findings: 0
advisory: 20
unexamined: 6
analyzed-digest:
  plan.md: 840e8a5a3e17767ccda7a4c188f3bfd8f899c25708c3270009817857605ec63b
  review.md: f587c44177638c6a0958b67f98c633596e7262f2011e9410ee1758cc38d65890
  spec.md: 859a0c4e46731d0655d186bf54d0f5ae528d51a4556040e2d5ab25c74d53a129
  tasks.md: f8bce1454095a898744082165efa34baea9b09abce45e676387c407542e7cc17
unexamined-by-reason:
  never-existed: 1
  ships-to-adopter: 5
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
  "plan.md#075 — AGENTS.md holds what every session needs Plan": c1a579fed49e5f8d
  "plan.md#Affected Files": 5ffbc2a1cea0a1f0
  "plan.md#Cross-spec impact": e8615f3edcf51318
  "plan.md#Data Model": 7c97b7ec5faf2e74
  "plan.md#Landing order and release": cd0200465aafbfc2
  "plan.md#Open Questions Resolved": a2841bb9146ebc85
  "plan.md#Overview": 746bff701f1fcaaf
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The constitution's text (050)": 7e94ae21ad195b90
  "plan.md#The memory-routing block and the templates (075)": 9dddbc50d8eaf9c3
  "plan.md#The shipped hook refuses growth past the limit (075)": f3284e6227cf4891
  "plan.md#Trade-offs": 37eddf71f2489bd0
  "plan.md#Verification": 3332156dd716a227
  "plan.md#Work lands on the owning specs": a66deedba2060931
  "plan.md#`/prune --project` and a `prune-project` primitive (041)": ef4138e5d60b3deb
  "plan.md#`check-artifact-size` measures the project files (063)": d43cb84f55de608d
  "plan.md#`resolve-constitutions` measures what it loads (055)": 868b78e07a8a7717
  "spec.md": 2a82a4e2d11a344d
  "spec.md#075 — AGENTS.md holds what every session needs": f5b79139f74bef49
  "spec.md#Acceptance Criteria": c08015cbebfc540c
  "spec.md#Applicable Rules": e4094f3bedb11ac0
  "spec.md#Edge Cases": d2fb1cbfb47510af
  "spec.md#Motivation": bd8b4a24ced792c3
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": e72d293aa18d18c3
  "spec.md#Surfaces": fa5d4ac3dcfc974b
  "spec.md#The size check": 1ab61c35eecb41cb
  "spec.md#What AGENTS.md holds": cf111f350460f530
  "spec.md#What the other project files hold": 9ea5b272563e9363
  "spec.md#Where everything else goes": 8198d5bbaf31cdba
  "spec.md#`/prune` reduces the project files": 9c0b20940773c8f4
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#`check-artifact-size` measures the project files (063)"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#`/prune --project` and a `prune-project` primitive (041)"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "plan.md#`check-artifact-size` measures the project files (063)"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#The size check"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#`resolve-constitutions` measures what it loads (055)"}
  QUAL-TEST-001: {verdict: addressed, cite: "plan.md#Verification"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 3
  deferred: 0
  waived: 20
  undispositioned: 0
decisions:
  - key: grounding — Motivation states that Pi reads AGENTS.md natively with no citation, command or assumption marker
    outcome: waived
    reason: "The claim holds: framework/bootstrap/ductus.md's agent registry row for pi says Pi reads AGENTS.md natively; advisory, and no requirement rests on it."
    decided-at: 2026-11-15T16:57:17Z
    decided-by: rule
  - key: "grounding — Resolved Question on reaching homes states that Claude Code's path-scoped .claude/rules/ files and skills load on demand and that a paths: glob must name which code is architecture, uncited"
    outcome: waived
    reason: A claim about Claude Code's own loading, from the memory documentation the Motivation cites as read 2026-10-29; the chosen option stands on the memory-routing block alone, so the claim is not load-bearing.
    decided-at: 2026-11-15T16:57:17Z
    decided-by: rule
  - key: grounding — Motivation states that /plan read system.md on every run and /analyze and /review checked against all three project files, uncited
    outcome: waived
    reason: "The claim holds: framework/commands/plan.md's scope boundary reads specs/system.md, and the analyze and review references check against events.md and errors.md; it is historical motivation, advisory."
    decided-at: 2026-11-15T16:57:17Z
    decided-by: rule
  - key: "grounding — Motivation, 'The other project files had no definition and no exit': 'No command wrote specs/system.md, events.md or errors.md after adoption seeded them' is an absence claim about existing commands with no citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Motivation, 'The other project files had no definition and no exit': '/analyze and /review checked against all three' is stated as fact with no citation."
    outcome: waived
    reason: "advisory: the other half of the Motivation sentence whose stored decision judges it true (the analyze and review references check against events.md and errors.md); historical motivation, and no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Motivation, 'Routing asked only who a learning was true for': 'No surface named another project artifact, and none removed an entry' is an absence claim with no citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Surfaces, 'The templates' headers': 'AGENTS.md installs with the skip strategy' is stated as fact with no citation (the create strategy for the other three is cited elsewhere, under Resolved Questions)."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Edge Cases, 'A pinned AGENTS.md': 'still gets the managed block, as today' describes current /ductus behavior with no citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Edge Cases, 'A registered shared constitution that is not checked out': 'is already reported as skipped by /target' describes current behavior with no citation to the command step or primitive."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'Does the check extend check-artifact-size': 'The primitive already reads the limit, refuses a malformed one, words each kind's fix and matches stored discards' describes the primitive with no file-and-symbol citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'Is a file measured on disk': 'Claude Code strips block-level HTML comments' is an external-system claim with no source or date (the Pi half is hedged as unverified)."
    outcome: waived
    reason: "advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'Does /prune read source': '/analyze checks a spec's events against events.md and /review checks code against errors.md' describes existing commands with no citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'Does /prune read source': 'neither reports an entry the code no longer has' is an absence claim about existing commands with no citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Resolved Questions, 'How does a session that runs no pipeline command reach the homes': 'both registry agents load [AGENTS.md] in every session' is stated as fact with no source."
    outcome: waived
    reason: "advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'check-artifact-size measures the project files', Absent and unreadable: 'This departs from 063's rule that a missing spec subject goes unreported' describes 063 with no section or symbol citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'check-artifact-size measures the project files', Absent and unreadable: 'An unreadable one goes to skipped under artifact-unreadable, as now' describes current behavior with no citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'The shipped hook refuses growth past the limit': 'The hook's capability loop probes subcommand names only, and older runtimes already have check-artifact-size' is stated as fact with no citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'The shipped hook refuses growth past the limit': 'this repository has no events.md or errors.md' is an absence claim with no citation."
    outcome: waived
    reason: "advisory: true of the tree, which holds neither file under specs/, an absence one listing re-derives; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'The memory-routing block and the templates', This repository's AGENTS.md: 'Its header carries the same append to the matching section instruction' describes the current file with no citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
  - key: "grounding — Trade-offs, 'Measuring shared constitutions in check-artifact-size': '/target already resolves them through resolve-constitutions' describes the current command with no step citation."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:53:02Z
    decided-by: rule
---

# Analysis — 075-agents-md-holds-what-every-session-needs

## Summary

0 hard-fail, 0 blocking, 20 advisory; not blocking. 6 unexamined target(s). Dispositions: 3 fixed, 0 deferred, 20 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Motivation, 'The file loaded whole in every session': 'Pi reads it natively' is stated as fact with no source (the memory-documentation citation covers Claude Code only). — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: The claim holds: framework/bootstrap/ductus.md's agent registry row for pi says Pi reads AGENTS.md natively; advisory, and no requirement rests on it. (decided by the rule)
- grounding — Motivation, 'The other project files had no definition and no exit': 'No command wrote specs/system.md, events.md or errors.md after adoption seeded them' is an absence claim about existing commands with no citation. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Motivation, 'The other project files had no definition and no exit': '/plan read system.md on every run' is stated as fact with no command-source citation (plan.md's Trade-offs says /plan does not read the project files, so the two artifacts disagree). — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: The claim holds: framework/commands/plan.md's scope boundary reads specs/system.md, and the analyze and review references check against events.md and errors.md; it is historical motivation, advisory. (decided by the rule)
- grounding — Motivation, 'The other project files had no definition and no exit': '/analyze and /review checked against all three' is stated as fact with no citation. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory: the other half of the Motivation sentence whose stored decision judges it true (the analyze and review references check against events.md and errors.md); historical motivation, and no requirement rests on it (decided by the rule)
- grounding — Motivation, 'Routing asked only who a learning was true for': 'No surface named another project artifact, and none removed an entry' is an absence claim with no citation. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Surfaces, 'The templates' headers': 'AGENTS.md installs with the skip strategy' is stated as fact with no citation (the create strategy for the other three is cited elsewhere, under Resolved Questions). — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Edge Cases, 'A pinned AGENTS.md': 'still gets the managed block, as today' describes current /ductus behavior with no citation. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Edge Cases, 'A registered shared constitution that is not checked out': 'is already reported as skipped by /target' describes current behavior with no citation to the command step or primitive. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions, 'Does the check extend check-artifact-size': 'The primitive already reads the limit, refuses a malformed one, words each kind's fix and matches stored discards' describes the primitive with no file-and-symbol citation. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions, 'Is a file measured on disk': 'Claude Code strips block-level HTML comments' is an external-system claim with no source or date (the Pi half is hedged as unverified). — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions, 'Does /prune read source': '/analyze checks a spec's events against events.md and /review checks code against errors.md' describes existing commands with no citation. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions, 'Does /prune read source': 'neither reports an entry the code no longer has' is an absence claim about existing commands with no citation. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions, 'How does a session that runs no pipeline command reach the homes': 'both registry agents load [AGENTS.md] in every session' is stated as fact with no source. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions, 'How does a session that runs no pipeline command reach the homes': 'Claude Code's path-scoped .claude/rules/ files and skills load on demand, but a paths: glob must name which code' is an external-system claim with no source. — `specs/075-agents-md-holds-what-every-session-needs/spec.md` — **waived**: A claim about Claude Code's own loading, from the memory documentation the Motivation cites as read 2026-10-29; the chosen option stands on the memory-routing block alone, so the claim is not load-bearing. (decided by the rule)
- grounding — Technical Decisions, 'check-artifact-size measures the project files', Absent and unreadable: 'This departs from 063's rule that a missing spec subject goes unreported' describes 063 with no section or symbol citation. — `specs/075-agents-md-holds-what-every-session-needs/plan.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Technical Decisions, 'check-artifact-size measures the project files', Absent and unreadable: 'An unreadable one goes to skipped under artifact-unreadable, as now' describes current behavior with no citation. — `specs/075-agents-md-holds-what-every-session-needs/plan.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Technical Decisions, 'The shipped hook refuses growth past the limit': 'The hook's capability loop probes subcommand names only, and older runtimes already have check-artifact-size' is stated as fact with no citation. — `specs/075-agents-md-holds-what-every-session-needs/plan.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Technical Decisions, 'The shipped hook refuses growth past the limit': 'this repository has no events.md or errors.md' is an absence claim with no citation. — `specs/075-agents-md-holds-what-every-session-needs/plan.md` — **waived**: advisory: true of the tree, which holds neither file under specs/, an absence one listing re-derives; no requirement rests on it (decided by the rule)
- grounding — Technical Decisions, 'The memory-routing block and the templates', This repository's AGENTS.md: 'Its header carries the same append to the matching section instruction' describes the current file with no citation. — `specs/075-agents-md-holds-what-every-session-needs/plan.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Trade-offs, 'Measuring shared constitutions in check-artifact-size': '/target already resolves them through resolve-constitutions' describes the current command with no step citation. — `specs/075-agents-md-holds-what-every-session-needs/plan.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 1
- ships-to-adopter: 5

## Fixed in this run

- grounding — Technical Decisions, 'Work lands on the owning specs': '041 and 050 are already in-progress' is a point-in-time status claim about other specs with no citation. — `specs/075-agents-md-holds-what-every-session-needs/plan.md` — **fixed** (decided by the rule)
- grounding — Trade-offs, 'Measuring project files in /clarify and /plan': 'neither command reads those files' is stated as fact with no citation, and it conflicts with spec.md's Motivation claim that /plan read system.md on every run. — `specs/075-agents-md-holds-what-every-session-needs/plan.md` — **fixed** (decided by the rule)
- grounding — Trade-offs, 'Measuring project files in /clarify and /plan': 'never their size' and the list of what /plan reads are incomplete against the cited framework/reference/plan.md: /plan also reads specs/events.md and specs/errors.md and their parts conditionally, and it calls check-artifact-size with project-files, which measures the files, to list the parts. /clarify reading none of the files is supported (framework/commands/clarify.md names none). — `specs/075-agents-md-holds-what-every-session-needs/plan.md` — **fixed** (decided by the rule)

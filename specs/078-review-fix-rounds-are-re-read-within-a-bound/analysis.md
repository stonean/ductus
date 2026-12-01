---
spec: 078-review-fix-rounds-are-re-read-within-a-bound
last-run: 2026-12-01T22:46:06Z
analyzed-against: ab7cad383403168194056094dd7c35dafc15508b
hard-fail: 0
blocking-findings: 0
advisory: 8
unexamined: 3
analyzed-digest:
  data-model.md: c048df0d01a547fd538c9c3fecf52bf258212580a29873f9ad0ccf88fad75581
  plan.md: e0d817691ed08f273e726422c6c1958fb0340bc55c5efa2af776f9adccc91919
  review.md: 8361549933930879ff1b30cecdb99406ee818126a828ae17e794bf79bed4724a
  scenarios/a-reviews-own-record-is-no-fix-round.md: 8a0190ef5a926425199a4381d558f52db626cdd81803b4e23c9aa1055b130440
  scenarios/fix-round-results-have-a-bounded-size.md: 3cf9dc7ebb4213d371eadee7db64826448d2da4ed0bf3ffa96b4fecb897f78d9
  spec.md: 4fb4334803cde2a0311dd159dbb3809ea390aa6ec868ee4a68acc8e9e62b8b8c
  tasks.md: a30ccdbe188cb26681b678d78bf066b97b7e73ba67a39d5f1553ae1ed4833c00
unexamined-by-reason:
  never-existed: 2
  not-a-live-claim: 1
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
  "data-model.md#078 — Review fix rounds are re-read within a bound: Data Model": 40879fe4a29eba24
  "data-model.md#Result file": 0e19e16fb21a3913
  "data-model.md#Round directory": 0972b4ff298e6f27
  "data-model.md#`[review] re-reads-off`": 2a05c9a8d3e2849b
  "data-model.md#`brief-re-read`": dfdefa13b5873dd7
  "data-model.md#`check-prescriptions`": 03ed796b190b3535
  "data-model.md#`check-review-gate` — the fix-round check": b8713ded490c86dd
  "data-model.md#`read-re-read`": 387d60471b04d3f2
  "data-model.md#`start-fix-rounds`": 3c32d2f1992531df
  "data-model.md#`write-review` — the loop's argument and record fields": 7ec1da947fed384a
  "plan.md": e3b0c44298fc1c14
  "plan.md#078 — Review fix rounds are re-read within a bound Plan": 402f9bd506161815
  "plan.md#A round's paths are a tree-to-tree diff": ee6c925be5c7b7d4
  "plan.md#Affected Files": 7231037ce483d6e9
  "plan.md#Cross-spec impact": 61e2bcd9ccb4ba66
  "plan.md#Data Model": 612c8030662cf56d
  "plan.md#Every agent gets the same procedure": 855805f377eb9169
  "plan.md#Exemption is a path predicate the runtime evaluates": 41f77aa34e9aca42
  "plan.md#Four primitives, owned by this feature": fab979df762dc96c
  "plan.md#Overview": 7277cf2a54e1ee5d
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The exec path makes no round": 5875380230e5b3b8
  "plan.md#The loop's end and its budget": f32686b195dec18a
  "plan.md#The re-read reports through a file the runtime reads": 7471b4594c20c31f
  "plan.md#The record and the gate are 066's": 1c15f82f548cd402
  "plan.md#The round directory ignores itself": ea3f14850d27063f
  "plan.md#The runtime writes the brief": 73c4e25f2892af48
  "plan.md#The snapshot is an unreferenced commit object": e65135f7a471a7b8
  "plan.md#The switch is read by the runtime": a4db01d04ccc371b
  "plan.md#Trade-offs": 97562be797245232
  "scenarios/a-reviews-own-record-is-no-fix-round.md": 9bad63fce44c0b72
  "scenarios/a-reviews-own-record-is-no-fix-round.md#A-reviews-own-record-is-no-fix-round": a4e5ff5be5a9945c
  "scenarios/a-reviews-own-record-is-no-fix-round.md#Behavior": 822878e85d168158
  "scenarios/a-reviews-own-record-is-no-fix-round.md#Context": e2683faa0c1632cd
  "scenarios/a-reviews-own-record-is-no-fix-round.md#Edge Cases": b529a0d2c904987d
  "scenarios/a-reviews-own-record-is-no-fix-round.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-reviews-own-record-is-no-fix-round.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/fix-round-results-have-a-bounded-size.md": 950580b43a29d1d1
  "scenarios/fix-round-results-have-a-bounded-size.md#Behavior": 944315d93029c1ff
  "scenarios/fix-round-results-have-a-bounded-size.md#Context": 843dda83f3bdec5c
  "scenarios/fix-round-results-have-a-bounded-size.md#Edge Cases": ea550395c6b36cf6
  "scenarios/fix-round-results-have-a-bounded-size.md#Fix-round-results-have-a-bounded-size": de186b4ebc296908
  "scenarios/fix-round-results-have-a-bounded-size.md#Open Questions": 9fc5979d590cdb97
  "scenarios/fix-round-results-have-a-bounded-size.md#Resolved Questions": b5f7b98fb3491576
  "spec.md": fd464b9df54e24d0
  "spec.md#078 — Review fix rounds are re-read within a bound": 6af00909f0161e70
  "spec.md#A prescribed edit is checked by diff": cc1bbef59da9609a
  "spec.md#Acceptance Criteria": d62ad02aeeda483f
  "spec.md#Applicable Rules": bd26e5c22e91f4c8
  "spec.md#Behavior": 29ab98cdbf8ff7c1
  "spec.md#Edge Cases": f623a68869e7ba77
  "spec.md#Hosts": d11c66ea78fd2a44
  "spec.md#Motivation": 6a01d3c44afa77f2
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 79a4122dc6bd5211
  "spec.md#The budget": c0ad31930edf4097
  "spec.md#The loop": 1b2c1536965f39af
  "spec.md#The record": e1f9cf073a10065c
  "spec.md#The scope is derived": 1abb065a3c44cd1b
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#The record and the gate are 066's"}
  BE-INPUT-001: {verdict: addressed, cite: "data-model.md#Round directory"}
  BE-INPUT-002: {verdict: addressed, cite: "data-model.md#Round directory"}
  BE-INPUT-003: {verdict: addressed, cite: "data-model.md#`brief-re-read`"}
  BE-INPUT-004: {verdict: addressed, cite: "data-model.md#Round directory"}
  BE-INPUT-008: {verdict: addressed, cite: "data-model.md#Result file"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "scenarios/fix-round-results-have-a-bounded-size.md#Behavior"}
  BE-RACE-001: {verdict: addressed, cite: "plan.md#Trade-offs"}
  BE-RACE-002: {verdict: addressed, cite: "plan.md#Trade-offs"}
  BE-RACE-003: {verdict: addressed, cite: "data-model.md#Round directory"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#The loop's end and its budget"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#The runtime writes the brief"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#The loop's end and its budget"}
  CFG-CONST-004: {verdict: addressed, cite: "plan.md#The switch is read by the runtime"}
  CFG-ENV-001: {verdict: addressed, cite: "data-model.md#`[review] re-reads-off`"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#The switch is read by the runtime"}
  CFG-ENV-005: {verdict: addressed, cite: "data-model.md#`[review] re-reads-off`"}
  CFG-ENV-008: {verdict: addressed, cite: "data-model.md#`[review] re-reads-off`"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "spec.md#Acceptance Criteria"}
  QUAL-DELEG-001: {verdict: addressed, cite: "plan.md#A round's paths are a tree-to-tree diff"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 8
  undispositioned: 0
decisions:
  - key: grounding — the Motivation's account of 076's avoidable rounds cites no commit or record
    outcome: waived
    reason: History that motivates the spec and governs no behavior; 076's review commits keep it.
    decided-at: 2026-11-04T14:34:33Z
    decided-by: andy@stone.dev
  - key: "grounding — Technical Decisions, 'The runtime writes the brief': asserts an adopter's report of a review on 0.60.0 found the earlier bar admitted contrived NOTEs, with no citation to the report or any artifact holding it (Grounding, form check)."
    outcome: waived
    reason: "advisory and no chore: the figure comes from an adopter's report, recorded where the decision it motivated was made; this repository names no adopter and cannot open its tree (AGENTS.md), so no reachable artifact can be cited, and no behavior rests on it"
    decided-at: 2026-11-22T02:12:39Z
    decided-by: rule
  - key: "grounding — Technical Decisions, 'The loop's end and its budget': asserts an adopter's review on 0.60.0 ran six fix rounds and four re-reads over about four hours, with no citation or stated measurement method (Grounding, form check)."
    outcome: waived
    reason: "advisory and no chore: the figure comes from an adopter's report, recorded where the decision it motivated was made; this repository names no adopter and cannot open its tree (AGENTS.md), so no reachable artifact can be cited, and no behavior rests on it"
    decided-at: 2026-11-22T02:12:39Z
    decided-by: rule
  - key: "decision-reasons — Resolved Questions, 'Does check-review-gate hold done...': rejects 'blocking on every such round' because declining then has no path to done but a whole /review re-run, a review-run cost stated as the reason rather than the result the option gives up."
    outcome: waived
    reason: "advisory and no chore: the entry states the result the rejected option delivers, not only its cost: under it a declined re-read has no path to done, removing the decline the first resolution gives the operator, and the passing gate's guidance is named as the caveat §design-principles rules out"
    decided-at: 2026-11-22T02:12:39Z
    decided-by: rule
  - key: "grounding — Motivation: 'This repository ran the loop by hand under a rule in its own AGENTS.md' is stated as fact about existing practice with no section or commit cited."
    outcome: waived
    reason: "advisory and no chore: history that motivates the spec and governs no behavior; the commits that made it keep it"
    decided-at: 2026-12-01T22:46:06Z
    decided-by: rule
  - key: "grounding — Motivation: 'The loop also ran five fix rounds and four re-reads in one session' (spec 076's review) is stated as fact; it cites no record, commit or review.md field."
    outcome: waived
    reason: "advisory and no chore: history that motivates the spec and governs no behavior; 076's review commits keep it"
    decided-at: 2026-12-01T22:46:06Z
    decided-by: rule
  - key: "grounding — Resolved Questions (Where does a re-read's derived scope come from?): rejecting a `diff_since` that compares the working tree without the index 'which hashes every file on every review' is a claim about existing code behavior and cites no symbol or measurement."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:06Z
    decided-by: rule
  - key: "grounding — Technical Decisions (The record and the gate are 066's): 'scripts/lint-governing-size.sh holds [the constitution] to 50,000 bytes' is a claim about the script's behavior with no symbol or command beyond the script name."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:06Z
    decided-by: rule
---

# Analysis — 078-review-fix-rounds-are-re-read-within-a-bound

## Summary

0 hard-fail, 0 blocking, 8 advisory; not blocking. 3 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 8 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- grounding — Motivation: 'This repository ran the loop by hand under a rule in its own AGENTS.md' is stated as fact about existing practice with no section or commit cited. — `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md` — **waived**: advisory and no chore: history that motivates the spec and governs no behavior; the commits that made it keep it (decided by the rule)
- grounding — Motivation: 'The loop also ran five fix rounds and four re-reads in one session' (spec 076's review) is stated as fact; it cites no record, commit or review.md field. — `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md` — **waived**: advisory and no chore: history that motivates the spec and governs no behavior; 076's review commits keep it (decided by the rule)
- grounding — Motivation: the three bullets saying why rounds were avoidable (the fixer's sweep missed sentences, the fixer widened a brief, a re-read verified a round of prescribed edits) are descriptive claims about 076's run with no cited source. — `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md` — **waived**: History that motivates the spec and governs no behavior; 076's review commits keep it.
- grounding — Resolved Questions (Where does a re-read's derived scope come from?): rejecting a `diff_since` that compares the working tree without the index 'which hashes every file on every review' is a claim about existing code behavior and cites no symbol or measurement. — `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Trade-offs and Technical Decisions (The runtime writes the brief): 'an adopter's report of a review on 0.60.0 found the earlier bar admitted' contrived-input NOTEs is stated as fact and cites no artifact; the report cannot be opened. — `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md` — **waived**: advisory and no chore: the figure comes from an adopter's report, recorded where the decision it motivated was made; this repository names no adopter and cannot open its tree (AGENTS.md), so no reachable artifact can be cited, and no behavior rests on it (decided by the rule)
- grounding — Technical Decisions (The loop's end and its budget): 'an adopter's report of a review on 0.60.0 ran six fix rounds and four re-reads over about four hours' is stated as fact and cites no artifact. — `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md` — **waived**: advisory and no chore: the figure comes from an adopter's report, recorded where the decision it motivated was made; this repository names no adopter and cannot open its tree (AGENTS.md), so no reachable artifact can be cited, and no behavior rests on it (decided by the rule)
- grounding — Technical Decisions (The record and the gate are 066's): 'scripts/lint-governing-size.sh holds [the constitution] to 50,000 bytes' is a claim about the script's behavior with no symbol or command beyond the script name. — `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- decision-reasons — Resolved Questions (Does check-review-gate hold done...): 'Rejected: blocking on every such round, which leaves declining no path to done but a whole /review re-run' gives a review re-run as the stated reason; it does not state the result that option would give up. — `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md` — **waived**: advisory and no chore: the entry states the result the rejected option delivers, not only its cost: under it a declined re-read has no path to done, removing the decline the first resolution gives the operator, and the passing gate's guidance is named as the caveat §design-principles rules out (decided by the rule)

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- never-existed: 2
- not-a-live-claim: 1

## Fixed in this run

*None.*

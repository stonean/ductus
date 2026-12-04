---
next-task: 46
---

# 079 — Review and analysis work converges Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 44. AC31 and AC32 hold in every home of the disposition rule

083's re-plan sweeps this spec's `spec.md` for attribution claims (AC6, its two signposts, and Edge Cases *A fold* and *Unusual commits*), passages this task does not edit. Pull before editing `spec.md`, and tell the session working 083 first; whichever change lands second rebases onto the other (agreed between the two sessions, 2026-12-04).

Until this task lands, a review or analysis applies AC31 and AC32 over the shipped commands' older rule, by the operator's decision of 2026-12-04, as 063's review of that day did: a real bug goes to the operator, and the rule waives only an observation showing no bug.

- [ ] Settle first what a real bug gets under `ductus exec`, which has no operator: today a gating finding there is recorded undispositioned and blocks
- [ ] `write-review`'s `open-findings` and `check-review-gate` (066's code) release `done` for a real bug the operator recorded as an external work item, a gating finding's included, with tests that fail when the release is removed
- [ ] `runtime/tests/review_command.rs`'s gate-confirm test admits a real bug's deferral (AC32)
- [ ] The constitution's §brownfield-inbox Finding dispositions: "creates work only for a gating finding" and "only one to another spec's work releases one"; 48,999 of its 49,000 bytes at `04d72746`
- [ ] `framework/commands/review.md` step 10, `framework/reference/review.md` §Observations (49,966 of 50,000 bytes) and `framework/reference/analyze.md` §Finding dispositions (49,996 of 50,000)
- [ ] `AGENTS.md`'s machinery line and its closed-spec line (38,996 of 39,000 bytes)
- [ ] 079's opening sentence, its Behavior bullet *A run creates work only where it is owed*, its Edge Cases *A broken contract* and *A rule-decided disposition*, and its Resolved Question on how a run's findings are dispositioned; 058's spec where it states the machinery rule
- [ ] A Resolved Question on 079 records AC31 to AC33's decisions, each attributed as the criteria are

- **Done when**: every listed home states AC31 and AC32's rule and none states the one AC2 and AC17 held, the release is tested, and `scripts/lint-governing-size.sh` passes

## 45. After task 44, re-judge every stored waiver against AC31 (AC33)

- [ ] Start only once task 44's rule has landed, since each waiver is judged against it
- [ ] The population is pinned at `f8277b86`: each `outcome: waived` entry of the `decisions:` list in `specs/*/review.md` and `specs/review.md`, 1,606 in 71 records (837 `decided-by: rule`, 769 a person's), counted by splitting each record's frontmatter `decisions:` list at its `- key:` entries
- [ ] Settle how a re-judged decision is written into its record (a review run per record, or a primitive) before judging, never by hand
- [ ] Each rule waiver showing a real bug is fixed when mechanical and otherwise put to the operator one at a time; a person's waiver goes back only when its reason does not address the bug

- **Done when**: AC33 holds: no record keeps the rule's waiver of a real bug, each person's waiver put back has the operator's answer, and the count judged matches the pinned population

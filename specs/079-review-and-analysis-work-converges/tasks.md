---
next-task: 47
---

# 079 — Review and analysis work converges Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 44. AC31 and AC32 hold in every home of the disposition rule

083's re-plan sweeps this spec's `spec.md` for attribution claims (AC6, its two signposts, and Edge Cases *A fold* and *Unusual commits*), passages this task does not edit. Pull before editing `spec.md`, and tell the session working 083 first; whichever change lands second rebases onto the other (agreed between the two sessions, 2026-12-04).

Until this task lands, a review or analysis applies AC31 and AC32 over the shipped commands' older rule, by the operator's decision of 2026-12-04, as 063's review of that day did: a real bug goes to the operator, and the rule waives only an observation showing no bug.

The exec case is settled: under `ductus exec`, a real bug a review cannot fix mechanically is recorded undispositioned and holds `done` until a person decides it in an interactive run, as a broken contract does (the agent's recommendation, adopted by the operator, 2026-12-04). Rejected: a new extension point asking the host per bug (breaking under `BE-COMPAT-001`, and the runtime cannot tell a person's answer from the host's), halting the walk (loses the run's other findings), and today's behavior (nothing forces an interactive run). An exec analysis itemizes no finding, so its real bugs reach a person only interactively. 079's plan §Dispositions ("Under `ductus exec` nothing changes") changes with this task.

- [x] Settle first what a real bug gets under `ductus exec`, which has no operator: today a gating finding there is recorded undispositioned and blocks
- [x] `performReview`'s observation and `write-review`'s carry an optional `real-bug` flag; `write-review` lists an unfixed, unwaived, unreleased real bug's path in `open-findings` as it does a broken contract's, so `check-review-gate` holds `done` on it; the gate's and `check-artifacts`' wording names it beside a broken contract; additive, no protocol message added, with tests that fail when the hold is removed
- [x] `write-review`'s `open-findings` and `check-review-gate` (066's code) release `done` for a real bug the operator recorded as an external work item, a gating finding's included, with tests that fail when the release is removed
- [x] `runtime/tests/review_command.rs`'s gate-confirm test admits a real bug's deferral (AC32)
- [x] The constitution's §brownfield-inbox Finding dispositions: "creates work only for a gating finding" and "only one to another spec's work releases one"; 48,999 of its 49,000 bytes at `04d72746`
- [x] `framework/commands/review.md` step 10, `framework/reference/review.md` §Observations (49,966 of 50,000 bytes) and `framework/reference/analyze.md` §Finding dispositions (49,996 of 50,000)
- [x] `AGENTS.md`'s machinery line and its closed-spec line (38,996 of 39,000 bytes)
- [x] 079's opening sentence, its Behavior bullet *A run creates work only where it is owed*, its Edge Cases *A broken contract* and *A rule-decided disposition*, and its Resolved Question on how a run's findings are dispositioned; 058's spec where it states the machinery rule
- [x] A Resolved Question on 079 records AC31 to AC33's decisions, each attributed as the criteria are

- **Done when**: every listed home states AC31 and AC32's rule and none states the one AC2 and AC17 held, the release is tested, and `scripts/lint-governing-size.sh` passes

## 45. After task 44, re-judge every stored waiver against AC31 (AC33)

Its writes go through task 46's primitive, so its judging waits on task 46 (the agent's recommendation, adopted by the operator, 2026-12-07; spec.md's Resolved Question on AC31 to AC33).

- [x] Start only once task 44's rule has landed, since each waiver is judged against it
- [ ] The population is pinned at `f8277b86`: each `outcome: waived` entry of the `decisions:` list in `specs/*/review.md` and `specs/review.md`, 1,606 in 71 records (837 `decided-by: rule`, 769 a person's), counted by splitting each record's frontmatter `decisions:` list at its `- key:` entries
- [x] Settle how a re-judged decision is written into its record (a review run per record, or a primitive) before judging, never by hand
- [ ] Each rule waiver showing a real bug is fixed when mechanical and otherwise put to the operator one at a time; a person's waiver goes back only when its reason does not address the bug

- **Done when**: AC33 holds: no record keeps the rule's waiver of a real bug, each person's waiver put back has the operator's answer, and the count judged matches the pinned population

## 46. A primitive rewrites one named decision in a review record (AC33)

- [x] Design it in plan.md and data-model.md: its name, its arguments (the feature or the project record, the decision's key, the new disposition with its companion, the real-bug mark, decided-by), its result, its refusals, and the compare-before-persist guard (BE-TXN-002); and state in spec.md what a run of it costs and which primitive it retires, or why none
- [x] Register it at the seven sites .ductus/docs/agents/developing-ductus.md §Adding or removing a runtime primitive lists, with its one description in runtime/src/schema/descriptions.rs
- [x] Tests and mutants for the rewrite and each refusal, and a runtime/CHANGELOG.md entry

- **Done when**: the primitive rewrites one named decision in a review record and leaves every other byte as it was but the `open-findings` entry that decision derives (the agent's recommendation, adopted by the operator, 2026-12-07), refuses what it must, and each test's mutant is killed

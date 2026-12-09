---
title: "011-brownfield-process — tasks"
next-task: 9
---

# 011 — Brownfield Process Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 6. Fix the real bug 079's re-judging of stored waivers deferred here (AC34)

- [x] `framework/commands/groom.md`'s spec route writes an open question into a `done` spec's body with no guard, leaving it `done` with an open question, where `framework/commands/amend.md` rejects that case: make the route reject it as amend does and send the item to a scenario or criterion, or give it the back-edge §spec-lifecycle names, with the command's test

- **Done when**: groom's spec route never leaves a `done` spec holding an open question; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

## 7. Fix groom's spec edit writing an open question into a `clarified`, `planned` or `in-progress` spec

- [x] `framework/commands/groom.md`'s spec route, and Step 3 of §Groom decision tree in `framework/reference/groom.md`, let a confirmed spec edit write an `## Open Questions` entry into a `clarified`, `planned` or `in-progress` spec with no `→ draft` back-edge, which §spec-lifecycle makes `/amend`'s alone (spec 014), leaving the spec past `draft` with an open question: the guard task 6 adds covers every status above `draft`, with the command's test

- **Done when**: groom's spec route never leaves a spec above `draft` holding an open question it wrote; found while implementing task 6 and fixed with it (the agent's recommendation, adopted by the operator, 2026-12-08)

## 8. Disposition out-of-spec finding: amend's offer to edit an ambiguous spec can write an open question into a spec above `draft`

- [x] `framework/commands/amend.md` — the scenario route's tree walk (Refine the input (scenario route), step 1) offers to help edit an ambiguous or incomplete spec with no guard against writing an `## Open Questions` entry: on a `done` spec it stays `done` holding a question the question route refuses there, and on a `clarified`, `planned` or `in-progress` spec it skips the `→ draft` edge `append-question` takes — deferred to 014 task 10, reopening 014 (the agent's recommendation, adopted by the operator, 2026-12-08), then waived by 079's task 54: no real bug under AC34, since the step never directs writing an open question (the agent's recommendation, adopted by the operator, 2026-12-09)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

---
title: "011-brownfield-process — tasks"
next-task: 7
---

# 011 — Brownfield Process Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 6. Fix the real bug 079's re-judging of stored waivers deferred here (AC31)

- [ ] `framework/commands/groom.md`'s spec route writes an open question into a `done` spec's body with no guard, leaving it `done` with an open question, where `framework/commands/amend.md` rejects that case: make the route reject it as amend does and send the item to a scenario or criterion, or give it the back-edge §spec-lifecycle names, with the command's test

- **Done when**: groom's spec route never leaves a `done` spec holding an open question; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

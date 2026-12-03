---
title: "000-slash-commands — tasks"
next-task: 25
---

# 000 — Slash Command Templates Tasks

Tasks derived from the [plan](plan.md). Complete in order.

> **Note:** these tasks were written against the original layout and command names. Command sources now live in `framework/commands/`; several names were later renamed (`about → help`, `setup → configure`, `next` retired). See `spec.md` for the full rename history.

## 23. `/amend`'s criterion route deletes a criterion its new one replaces (AC16)

- [x] `framework/commands/amend.md`: the criterion route names each existing criterion the draft would contradict and asks at the approval gate whether it replaces one; the record step deletes the replaced item in the same write and rewrites each reference to its label in the live artifacts; Purpose, Scope Boundaries, the impact display, the status table and the closing report follow
- [x] `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`: Behavior and Edge Cases state the replacement
- [x] `specs/000-slash-commands/plan.md`: the criterion-route decision states the replacement step

- **Done when**: AC16's behavior is stated in `framework/commands/amend.md`, the scenario and plan agree with it, a prose-claim sweep finds no live artifact still describing the route as changing nothing else in `spec.md`, and the framework-checks, generators and runtime test steps pass

## 24. Remove `tasks.md`'s stale layout note

- [ ] `specs/000-slash-commands/tasks.md` — the note under the heading points at a rename history `spec.md` no longer holds, about tasks the file no longer holds

- **Done when**: the note is gone and `tasks.md` lints clean

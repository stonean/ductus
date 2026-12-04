---
next-task: 19
---

# 063 — Oversized artifacts warn with a fix Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 18. The staged size refusal names the installed prune command

- [x] Correct 063's `data-model.md` to name `/{project}:prune --project`, as the `check-artifact-size` compiled description does
- [x] Have `refused_size_lines` (`runtime/src/main.rs`) name `/{project}:prune --project` with the host's project, with a test that a staged refusal names the project's command, shown to fail before the fix

- **Done when**: A staged `check-artifact-size` refusal names the command an agent layout installs, `/{project}:prune --project`, and 063's data model and the description agree. Found by 022's review of 2026-12-04, deferred here by the operator.

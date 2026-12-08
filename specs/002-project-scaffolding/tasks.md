---
title: "002-project-scaffolding — tasks"
next-task: 9
---

# 002 — Project Scaffolding Templates Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 8. Fix the real bug 079's re-judging of stored waivers deferred here (AC31)

- [x] `framework/bootstrap/ductus.md`'s `.gitignore` merge appends a template two languages share once per run under no stated header, and a re-run, finding no `# {Language}` header for the second language, appends it again: state which header the shared template takes, and make a re-run leave it as written

- **Done when**: the merge states the header and a re-run leaves the file as the first run wrote it, with a bootstrap run showing it; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

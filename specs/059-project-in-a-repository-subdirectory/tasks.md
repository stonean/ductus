---
next-task: 24
---

# 059 — Project in a repository subdirectory Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 23. Fix the real bug 079's re-judging of stored waivers deferred here (AC34)

- [ ] `framework/bootstrap/ductus-procedure.md` §Hook Installation case 5 and the manual snippets interpolate `{H}` and `{P}` (`git rev-parse --show-prefix`) unquoted into `git config core.hooksPath {H}` and `./{P}.githooks/ductus-pre-commit`, so a subdirectory project whose path holds a space or shell metacharacter splits the command; at the work-tree root `{H}` is the constant the seeded rule `Bash(git config core.hooksPath .githooks)` matches exactly: decide how the subdirectory form is quoted without making every root project prompt, and show it in a subdirectory bootstrap whose path holds a space

- **Done when**: a subdirectory project whose path holds a space installs its hook, and a root project prompts no more than before; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

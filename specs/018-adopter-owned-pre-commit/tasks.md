---
next-task: 14
---

# 018 — Adopter-Owned Pre-Commit Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 13. Fix the real bug 079's re-judging of stored waivers deferred here (079's AC34)

- [x] In a path-list commit (`git commit -- path`), `framework/bootstrap/hooks/ductus-pre-commit`'s `derive-dependencies --staged` and `derive-references --staged` skip the named spec without a word, since the runtime reads the repository's index and never `GIT_INDEX_FILE`, and the `label-criteria` rewrite stays in the temporary index only: decide whether the runtime reads the index `GIT_INDEX_FILE` names (022's surface) or the shipped hook carries scratch-run results as this repository's hook does, state path-list behavior, and test it

- **Done when**: a path-list commit derives and labels the named spec as a full commit does, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

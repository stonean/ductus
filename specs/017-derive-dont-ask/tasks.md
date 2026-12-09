---
next-task: 52
---

# 017 — Derive, Don't Ask Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 51. Fix the real bugs 079's re-judging of stored waivers deferred here (AC34)

- [ ] `framework/rules/configuration-cross.md` `CFG-ENV-006` (and `security-frontend.md` `FE-STORAGE-003`) hand a sensitive configuration value the build injects into a client artifact to `CFG-ENV-010`, which bars only secrets, so a build-injected personal-data value has no owner: decide which rule bars it, with its sources
- [ ] `.githooks/pre-commit` matches its quoted `git diff --cached --name-only` lists (`staged_names`, `staged_md`, `to_fix`) against the raw `-z` list, so a staged path git quotes (non-ASCII, a control character) is never carried and its scratch-run change is dropped: read every staged-name list NUL-delimited, as the carry loop does, with a case in `scripts/tests/test-pre-commit-staging.sh`

- **Done when**: a rule owns a build-injected personal-data value, and the hook carries a staged path git quotes, its test failing without the fix; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

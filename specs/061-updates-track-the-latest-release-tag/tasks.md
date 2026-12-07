---
next-task: 27
---

# 061 — Updates track the latest release tag Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 26. Fix the real bug 079's re-judging of stored waivers deferred here (AC31)

- [ ] `.github/workflows/runtime-release.yml`'s verify-installer reads `Retry-After` as digits only, ignoring the HTTP-date form `BE-RETRY-003` names, and keeps every redirect hop's headers: support the HTTP-date form under the existing cap, or record the departure with its reason

- **Done when**: a `Retry-After` HTTP-date is honored under the cap, or the departure is recorded; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

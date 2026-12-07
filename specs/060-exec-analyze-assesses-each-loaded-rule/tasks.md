---
next-task: 17
---

# 060 — Exec analyze assesses each loaded rule Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 16. Fix the real bugs 079's re-judging of stored waivers deferred here (AC31)

- [ ] The scenario `rule-judging-runs-from-repo-scripts` says settling disagreeing cells is the host's, while `scripts/analyze/combine.py` settles an addressed answer beside a not-fired cell itself, printing `cells differ`, as `.ductus/docs/agents/developing-ductus.md` §Sizing an analysis's judges states: decide which governs and align the other
- [ ] `scripts/analyze/split.py --rules-json FILE`, older than a rule-file edit, takes the rule text from FILE but records `rule-file-digest` from the files as they stand, so `check_rule_files_current` cannot see the stale shares: refuse such a file, digest the text it used, or restrict the flag to tests, with a test

- **Done when**: the scenario and the merge rule agree, and no share holding older rule text passes as current, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

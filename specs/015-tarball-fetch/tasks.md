---
title: "015-tarball-fetch — tasks"
next-task: 9
---

# 015 — Tarball Fetch Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 8. Fix the real bug 079's re-judging of stored waivers deferred here (AC34)

- [ ] `git archive HEAD`, which is also the release page's source download, carries no `LICENSE` and no notice of the MIT terms, since AC14 limits the archive to the files a `/ductus` run reads: decide how the notice ships with the archive (exempting `/LICENSE` from `export-ignore` in `.gitattributes`, with AC14 and Family 42 allowing it, or another carrier), and make it so

- **Done when**: the archive carries the license notice and Family 42 holds it; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

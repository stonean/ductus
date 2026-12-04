---
next-task: 31
---

# 041 — Spec Directory Pruning Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 30. prune-project's catalog search names each tracked file it could not read

The same `ProjectSearch` field serves 087's move search (087's task 18), so the two land as one change.

- [ ] `search` in `runtime/src/primitives/prune_project.rs` skips a tracked file whose read fails (`let Ok(bytes) = std::fs::read(..) else { continue }`: a permission denied, a submodule's directory) and names it nowhere, while it lists a link leaving the project in `outside-project`; list each such file with its count in `ProjectSearch` and say so in its description, as QUAL-CLAIM-001 asks (deferred here from 022's review by the operator, 2026-12-04)
- [ ] A test with an unreadable tracked file names it and fails with the listing removed

- **Done when**: a catalog search that could not read a tracked file names it and counts it, so a removal proposal with no referrer no longer reads the same over a file nobody read

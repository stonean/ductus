---
next-task: 66
---

# 022 — Deterministic Runtime Tasks

Tasks derived from the [plan](plan.md). Complete in order. Each task is small enough to complete and verify in a single session; later tasks depend on earlier ones.

## 65. registerService is an extension point ductus exec serves

- [x] Implement the behavior described in `scenarios/link-registration-is-an-extension-point.md`

- **Done when**: `registerService` is in spec.md's §LLM extension points and the data model with its request and response schemas, `runtime/src/schema/extensions.rs` types and validates them, `build_extension_request` in `runtime/src/interpreter/payload.rs` builds its request, the scenario's open question is resolved, and a test walks `ductus exec link` to its end on a fixture with a canned response and holds the block the walk wrote, each as `scenarios/link-registration-is-an-extension-point.md` states.

This task waits on spec 030's task adding the primitive that performs `link.md`'s **Additive write**, which the walk calls (the scenario's resolved question).

The review of this task's window, the commit `review(022): the window since 24497bf7; …` (2026-11-29), holds its fix-round loop open: its second batch of fixes was not re-read, and AC18 could not be judged, since `analysis.md` predated the spec's text. So `/ductus:analyze 022` runs next, then `/ductus:review 022` with `--since` at that commit's parent, which reads the fixes it holds, the entries its record lists unread, and judges AC18 against the new analysis; the analysis then runs once more, reusing every rule verdict, since `review.md` is one of its subjects (the agent's recommendation, 2026-11-29, not yet put to the operator).

---
section: "A spec is open only while code is owed"
---

# Review-owed-on-a-done-spec

## Context

An edit that does not reopen a `done` spec owes nothing while it is `done`, and its next reopening's review reads what changed (the parent section; the owner's decision of 2026-11-23, kept 2026-11-27). `compute-review-scope` still answers `review-owed: true` for such a spec when its `spec.md` holds a ticked criterion the last review's `criteria-verdicts` do not hold judged met (066 task 27), so the field reads as a review owed now.

Measured at `248b9236` by `runtime/target/release/ductus` 0.65.0 `compute-review-scope --feature` over every `specs/[0-9]*` directory, 83 specs, all `done`: 67 read `review-owed: true`, and each of the 67 has a `criteria-owing-count` of at least 1. Whether code in its window alone would also make each one owed was not measured, except for 084 below. `/ductus:status` shows none of it: `render-status` at the same commit renders every row `done (spec is complete)` and the summary `Unreviewed code: none`.

## Behavior

- For a `done` spec, `compute-review-scope` reports a ticked criterion no review judged met as work its next reopening's review judges, never as a review owed now, and still names each one so that review reads it.
- For a spec below `done` nothing changes: `review-owed` and `criteria-owing` read as they do, and `check-review-gate` holds `done` on them.
- The primitive's description states the `done` case.

## Edge Cases

- A `done` spec whose window holds code: 084 at `248b9236` holds 88 code entries among its 108, while `check-unreviewed-code` reports no code owed, so its `review-owed` would read true with no criterion owing.
- `check-review-gate` stops a `done` spec at `already-done` before it reads `review-owed`, so a `done` spec's answer holds no gate.

## Open Questions

- What shape does the `done` case take: `review-owed` false for a `done` spec with the criteria its next reopening judges in a field of their own, `review-owed` kept as it reads beside a field saying it is read at the next reopening, or another? Either changes a field's meaning or adds one to the primitive's contract (`BE-COMPAT-001`).
- Does the same reading apply to code in a `done` spec's window that `check-unreviewed-code` does not report as owed, as with 084's 88 code entries at `248b9236`, or only to its unjudged criteria?

## Resolved Questions

*None yet.*

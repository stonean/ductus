---
section: "A spec is open only while code is owed"
---

# Review-owed-on-a-done-spec

## Context

An edit that does not reopen a `done` spec owes nothing while it is `done`, and its next reopening's review reads what changed (the parent section; the owner's decision of 2026-11-23, kept 2026-11-27). `compute-review-scope` still answers `review-owed: true` for such a spec when its `spec.md` holds a ticked criterion the last review's `criteria-verdicts` do not hold judged met (066 task 27), so the field reads as a review owed now.

Measured at `248b9236` by `runtime/target/release/ductus` 0.65.0 `compute-review-scope --feature` over every `specs/[0-9]*` directory, 83 specs, all `done`: 67 read `review-owed: true`, and each of the 67 has a `criteria-owing-count` of at least 1. Re-run at `a5cf119d` (084 then `in-progress`), no scope among the 67 holds code other than entries its last review's record lists in `unread`, which owe no review of their own (`compute-review-scope`'s description; spec 079, AC30), and `check-unreviewed-code --at 248b9236` reports no code owed under any `done` spec. `/ductus:status` shows none of it: `render-status` at `248b9236` renders every row `done (spec is complete)` and the summary `Unreviewed code: none`.

## Behavior

- `compute-review-scope` adds `owed-at`, present exactly when `review-owed` is true: `before-done` for a spec below `done`; on a `done` spec, `next-reopening` when its owing criteria are all that make `review-owed` true, and `now` otherwise. `review-owed` and `criteria-owing` keep their values, so `/ductus:review`'s step 1 still runs on such a `done` spec and its next reopening's review still reads each named criterion.
- For a spec below `done` nothing else changes, and `check-review-gate` holds `done` as it does.
- The primitive's description states the `done` case and `owed-at`'s three values.

## Edge Cases

- A `done` spec whose scope holds code only as unread entries: 084 at `248b9236` holds 62 code entries among its 108, every one from its record's `unread`, so its `review-owed` rests on its 3 owing criteria (AC11, AC19, AC21) alone.
- `check-review-gate` stops a `done` spec at `already-done` before it reads `review-owed`, so a `done` spec's answer holds no gate.
- Code under a `done` spec reads `now` whether it is committed or not, since uncommitted work joins the scope as committed work does.
- A `done` spec holding an unticked criterion and owing no code reads `next-reopening`: it owes work, which reopens it (`check-owed-work`), and that reopening's review judges the criterion.
- A `done` spec owing both code and criteria reads `now`: a review of a `done` spec's code is the whole review, its criteria step included (the parent spec's section "A review is owed wherever code changed").
- A `done` spec whose `review.md` is absent or names no run reads `now`, since only a review clears that state; at `248b9236` every one of the 83 specs has a `review.md`.

## Open Questions

*None — all resolved.*

## Resolved Questions

- **What shape does the `done` case take?** `review-owed` keeps its value and a new `owed-at` field says when the owed review runs (the agent's recommendation, adopted by the operator, 2026-11-29). Adding a response field is compatible under `BE-COMPAT-001`, while `review-owed` false on a `done` spec would change a populated field's value, a breaking change, and would stop `/ductus:review`'s step 1 on a `done` spec with the false reason that every criterion is judged met (`framework/commands/review.md` step 1). `check-review-gate` stops a `done` spec at `already-done` first, so no gate changes. Rejected: `review-owed` false while `done`, and a description-only change that leaves the output reading as before.
- **What does `owed-at` read on a `done` spec owing code, or a record state only a review clears?** `now`, and `next-reopening` only when owing criteria alone make `review-owed` true (the agent's recommendation, adopted by the operator, 2026-11-29). The parent spec owes a review for a code change whatever the spec's status, without a reopen, and `check-unreviewed-code` reports that code as owed, which the pre-push hook refuses under `block`. Rejected: `next-reopening` for code too, which contradicts both.

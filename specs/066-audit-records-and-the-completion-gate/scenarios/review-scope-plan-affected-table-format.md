---
section: "The review record"
---

# Review-scope plan-affected — parse the canonical `## Affected Files` table

## Context

The [review-runtime-acceleration](../../022-deterministic-runtime/scenarios/review-runtime-acceleration.md) scenario's
`compute-review-scope` resolves the review file scope as "the plan's Affected
Files unioned with the files modified since `diff-base`, larger set wins." Its
`read_plan_affected` helper (`runtime/src/primitives/compute_review_scope.rs`)
parsed the `## Affected Files` section as a **bullet list** (dash + backticked
path). But the canonical plan format — the `/ductus:plan` writeSpecBody template
and every real `specs/*/plan.md` — is a **Markdown table**
(`| File | Action | Purpose |`), which `parse_affected_files`, then in
`payload.rs` (the writeCode plan reader), already parsed correctly.

The two Affected-Files parsers disagreed on format, so for real (table-format)
plans `read_plan_affected` returned empty: the `plan_affected` half of the review
scope was silently dropped and scope collapsed to `modified-since` alone,
defeating the "unioned, larger wins" contract. Surfaced 2026-07-06 while building 022's `review-basic` exec fixture, whose
table-format plan yielded an empty scope, and recorded as a low-confidence `QUAL-STUB-001` finding in the 022 review.

## Behavior

- **One canonical format.** `read_plan_affected` reads a plan's
  `## Affected Files` through the shared `parse_affected_files`
  (`runtime/src/primitives/mod.rs`), the parser the writeCode plan reader uses,
  so `compute-review-scope` and that reader agree on one format. For a real
  table-format plan, `plan_affected` is non-empty and contributes to the scope,
  as `compute-review-scope` states (`review-scope-union`).

## Edge Cases

- **Bullet-form back-compat.** No real plan uses the bullet form, so the
  bullet parser is dropped, not kept alongside the table parser — a single
  canonical format avoids a second divergence. (If a caller ever needs the old
  form, that is a separate, explicitly-scoped change.)
- **Absent / empty section.** A plan with no `## Affected Files` section, or an
  empty one, still yields an empty `plan_affected` (unchanged) and scope draws on
  `modified-since` alone.
- **No tie-break.** The scope draws on both sets by `compute-review-scope`'s rule, so neither wins
  over the other (`review-scope-union`).

## Open Questions

*None — captured during grooming.*

## Resolved Questions

*None yet.*

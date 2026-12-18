---
section: "The review record"
---

# A-supplied-summary-carries-the-loops-account

## Context

[078 — Review fix rounds are re-read within a bound](../../078-review-fix-rounds-are-re-read-within-a-bound/spec.md) requires that a round not re-read because every path is exempt be named in the record's Summary (its AC2), and that the Summary name each waived round. `write-review` rendered that account only in the Summary it generated: a Summary the caller supplied was returned as given (`runtime/src/primitives/write_review.rs`, `report_summary`), and a real review always supplies one, since the review reference's **Window and coverage** section requires it to say what the passes did not read. So the account reached the record only when the host remembered to write it, which §design-principles rules out. 078's first review (2026-11-04) found it, and the owner routed it here (2026-11-04), as the spec owning the audit records; 078's `5f1235e8` delivered it (owner, 2026-11-09).

## Behavior

- **The loop's account follows the Summary whoever wrote it.** When the run passes `fix-rounds`, `write-review` appends the account it renders today — the rounds run, the re-reads finished, the rounds diff-checked, each exempt round, each waived one and each un-re-read one without a waiver, and a budget stop — to a Summary the caller supplies, as a paragraph of its own, as it appends it after a space to the one it generates.
- **A run that passes no `fix-rounds` appends no loop account** to a supplied Summary. The paragraphs every record carries still follow it, each its own paragraph: the window's commits, any path the window gives the spec that no review can read, when the record would keep the disabled set of the one at `HEAD` and cannot read it, that the set is unknown (spec 025), and, when the run passes `criteria`, the criteria it judged.

## Edge Cases

- **A supplied Summary that already names the rounds.** The account is still appended: the record's own derivation is the one a reader can trust, and a duplicate sentence costs nothing a gate reads.
- **A supplied Summary ending in a code fence, a table row or a list item.** The account follows as a paragraph of its own, so the fence still closes and every later section of the record stays a heading; text joined to that last line would break it (078's review, 2026-11-09; the owner chose the paragraph).

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

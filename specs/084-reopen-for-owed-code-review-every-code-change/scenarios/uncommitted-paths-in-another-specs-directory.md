---
section: "A review is owed wherever code changed"
---

# Uncommitted-paths-in-another-specs-directory

## Context

AC23 left an uncommitted path out of a spec's review scope only when another open spec's `plan.md` listed it under Affected Files. A spec's own directory is not among its own plan's Affected Files, so another session's uncommitted edits to its `spec.md`, `plan.md` or `tasks.md` joined every other spec's scope. Seen at `8c53adc7`, when a session's uncommitted 083 edits joined 066's scope, and reproduced at `2a715b4c` in a `git clone --local` probe through the release binary: uncommitted edits to 083's `spec.md` and `tasks.md` joined 066's scope, while 083's committed `plan.md` went to `excluded`, given to 083 by the directory rule. `review-owed` stayed false, since artifacts owe no review, so such paths widen what another spec's review reads and gate nothing.

## Behavior

- An uncommitted path under another spec's directory leaves the reviewed spec's scope and is listed in `excluded`, as a committed path there is that spec's by the directory rule.
- The reviewed spec's own directory, and its own uncommitted work, planned or not, still join its scope, as 066's scenario `review-scope-includes-uncommitted-work` requires.
- AC23's plan-based exclusion is unchanged for a path outside every spec directory. AC23's "every other uncommitted path joins the scope" is corrected to name this rule, and a test proves both directions.

## Edge Cases

- An uncommitted edit the reviewed spec's own work makes in another spec's directory, such as a cross-spec signpost, leaves its scope too, as the same edit committed is that spec's by the directory rule. It is an artifact, owing no review, and the other spec's next analysis reads it.
- A branch-scoped feature directory (`{identifier}.{n}-{slug}`) is a spec directory here as it is for the directory rule, recognized by `parse_feature_dir`, never by its first three bytes.
- A path under the spec root outside every feature directory (`inbox.md`, `system.md`, the project record) is no spec's directory, so AC23's plan rule still decides it.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

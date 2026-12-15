---
section: "Record freshness"
---

# Freshness-results-have-a-bounded-size

## Context

`write-review`'s `analyze-freshness` carries `freshness.paths`, a `RecordFreshness` shape (`runtime/src/schema/primitives.rs`), and `check-review-gate`'s `analyze-stale-paths` carries the same list. The data model's only bound was "`paths` holds at most the spec's durable contracts", which was no size limit, and it was inaccurate: `freshness_of` (`runtime/src/primitives/analyze_subjects.rs`) also lists each recorded digest key no longer on disk. `BE-PAYLOAD-001` requires a response that returns a collection to commit to a maximum size. 078's second review (2026-11-04) found it in this spec's work delivered by `02bda11a5` and deferred it here.

## Behavior

- **Every result that carries `RecordFreshness.paths`, or its list, has a stated maximum size**, stated in `data-model.md` beside the result's shape, by the mechanism `scope-results-have-a-bounded-size` settles: `write-review`'s `analyze-freshness`, and `check-review-gate`'s `analyze-stale-paths`.
- **The stated contents match what the list holds**: the changed subject files, and each recorded key no longer on disk.
- **A bound never hides a changed path.** A result past the bound gives the caller a way to reach every path, and never reads as a short complete list.

## Edge Cases

- **A spec whose freshness lists fit.** The result is returned whole, as now.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

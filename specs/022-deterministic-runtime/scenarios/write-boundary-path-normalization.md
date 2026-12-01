---
section: "Follow-on scenarios"
---

# Write-boundary-path-normalization

## Context

`validate_write_code_boundary` matched each `writeCode` edit path against the boundary patterns with raw string prefix comparison and no path normalization. An edit path containing `..` segments — e.g. `runtime/../framework/constitution.md` — satisfied the pattern `runtime/**` because the string starts with `runtime/`, so a hallucinated or hostile LLM response could write outside the boundary the runtime exists to enforce. The data model states the runtime rejects out-of-boundary edits; the canonicalized-containment discipline already existed in `payload.rs::classify_contained` but was not applied there. Surfaced in the 2026-07-11 runtime review.

## Behavior

Edit paths in a `writeCode` response are validated before boundary matching: absolute paths and paths containing `.` or `..` segments are rejected outright, never resolved and re-checked, so no edit path can escape the declared write boundary via traversal segments. The rejection reaches the host as an out-of-boundary edit's does, an `out-of-boundary-edit` error envelope that halts the walk.

## Edge Cases

- A path that is lexically inside the boundary but contains a redundant `./` segment is rejected rather than normalized silently — the LLM is asked for clean repo-relative paths.
- Boundary patterns themselves are trusted (they come from `derive-boundary`), only response paths are suspect.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

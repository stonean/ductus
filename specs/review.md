---
spec: project
last-run: 2026-12-02T17:37:12Z
reviewed-against: c7493a94f5ef39b02c6c90b13a15b3a8eea4aaa0
diff-base: 2a651c67423e041a8567ba8be7831534499df011
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 2
scope: 2
unread: []
excluded: 0
contract-breaks: 0
skipped-passes: []
fix-rounds: 0
re-reads: 0
diff-checked: 0
not-re-read: 0
budget-stop: false
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 0
  undispositioned: 0
decisions:
  - key: "other: scripts/analyze/detect.py `run` and scripts/analyze/split.py now carry the same check (a `selected` that is not a list is Unreadable) and the same `[s if \"/\" in s else f\"{rules_dir}/{s}\" for s in selected]` expansion; a shared helper in analyze_lib.py would hold the discover-rule-files `selected` contract once. The two messages already agree on the phrase `no selected list`, which cases AY and the new detect case both match. — `scripts/analyze/detect.py`"
    outcome: waived
    reason: two short call sites whose messages tell the operator different things (the judges' brief, the detection digest); folding them into analyze_lib.py is a refactor, not a chore
    decided-at: 2026-11-30T04:30:49Z
    decided-by: rule
  - key: "other: the released [0.65.0] Lockfile entry says no advisory is open, of a lockfile that held chrono 0.4.45, which RUSTSEC-2026-0543 names unmaintained — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: "published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.65.0] section is that release's record of what its currency check reported, and the [0.66.0] entry states the advisory and chrono's removal"
    decided-at: 2026-12-02T13:20:20Z
    decided-by: rule
---

# Review — project

## Summary

The window holds the code no spec claims after `2a651c67`: `bf00dc58`, which replaces the yanked `pin-project-lite` 0.2.18 with 0.2.19 in `runtime/Cargo.lock`, and `c7493a94`, which makes `runtime.yml`'s audit job, the push and release dependency gate, run `cargo audit --deny warnings`. The second applies the owner's decision of 2026-12-02 (the agent's recommendation, adopted by the operator).

One passes part read both files whole, read all five loaded rule files whole (231,962 bytes), and ran every pass. It found no rule violation and no observation.

Checked:

- `cargo audit --deny warnings` exits 0 at HEAD.
- On the lockfile before `bf00dc58`, plain `cargo audit` prints the yanked crate as allowed and exits 0, and `--deny warnings` exits 1, so the gate is proven to fail.
- 0.2.19 is not yanked, and its index checksum equals the lock's; `cargo fetch --locked` passes in a fresh `CARGO_HOME`.
- Nothing else in the lock moved.
- The job's changed comment holds: the release run calls `runtime.yml`, and `publish` needs it.
- 022's plan sentence "any advisory affecting the resolved Cargo.lock graph fails the build" is now true of the job.
- `actionlint` passes.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

2 of 5 commits in the window left a path to no spec.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

*None.*

## Low-confidence findings

*None.*

## Waived findings

*None.*

## Deferred findings

*None.*

## Observations

*None.*

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

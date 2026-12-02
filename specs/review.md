---
spec: project
last-run: 2026-12-02T16:52:28Z
reviewed-against: 7fce531a48c67ae6af235c3cac79fc14d1076d42
diff-base: a3cfbf0744e5bd494a550e090d840ba3d167118a
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 2
scope: 2
unread: []
excluded: 0
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
blocking: false
dispositions:
  fixed: 2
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

The window holds the code no spec claims after `a3cfbf07`: two chore commits, `07277363` and `7fce531a`, both touching `scripts/check-runtime-currency.sh` and `scripts/tests/test-check-runtime-currency.sh`. One passes part read both files whole, read all five loaded rule files whole (231,962 bytes), and ran every pass.

`07277363` applies the owner's decision of 2026-12-02 (the agent's recommendation, adopted by the operator): the weekly currency check fails on a warning-class advisory.

There is no rule violation. The passes made two observations, both fixed in `7fce531a`:

- A yanked crate, whose report carries no `ID:` line, read as NOT EXAMINED rather than behind.
- No test held check 4's NOT EXAMINED or yanked outcomes.

The passes part re-ran over the fix. Against real cargo-audit 0.23.0, a lockfile holding yanked `sha2` 0.1.0 now exits 1, and an audit that could not run exits 2. The new cases AG and AH each fail, in mutated copies outside the tree, with the behaviour they pin removed.

Not examined here: whether 022's plan sentence "any advisory affecting the resolved Cargo.lock graph fails the build" should also hold for `runtime.yml`'s push audit, which runs plain `cargo audit`. That sentence predates this window, and the owner was told it is a separate decision.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

2 of 8 commits in the window left a path to no spec.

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

- bug — check 4 read a yanked crate's cargo audit report, which carries no `ID:` line, as NOT EXAMINED (exit 2) rather than behind, and counted advisories by `ID:` — `scripts/check-runtime-currency.sh` — **fixed** (decided by the rule)
- other — no case held check 4's NOT EXAMINED outcome under `--deny warnings` or a yanked warning — `scripts/tests/test-check-runtime-currency.sh` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

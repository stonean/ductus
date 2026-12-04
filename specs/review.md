---
spec: project
last-run: 2026-12-04T04:10:10Z
reviewed-against: 76009284168bb0a2a2a64c48502f7b32f486fbc9
diff-base: 019dc7d9292525ee9970a1df1635f393086630f9
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 1
scope: 1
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
  fixed: 1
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
  - key: "convention: the released [0.52.0] Changed entry on severity being a closed set quotes its example error with an unbalanced code span, so a renderer splits the example across two spans — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: "published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.52.0] section is that release's published record, markdownlint passes on it, and the example still reads"
    decided-at: 2026-12-03T00:22:02Z
    decided-by: rule
  - key: "other: the declared MSRV 1.89 is checked only by crates' rust-version declarations, never by a build on 1.89, so 40 of the lockfile's 264 packages, which declare none, are unchecked — `runtime/Cargo.toml`"
    outcome: waived
    reason: "Not mechanical: a build on the MSRV is a new CI job, a design choice; the resolver honours rust-version, all 224 packages that declare one sit at or below 1.89, the lockfile changed only the runtime's own entry since 0.67.0, and no loaded rule requires an MSRV build."
    decided-at: 2026-12-03T14:25:21Z
    decided-by: rule
---

# Review — project

## Summary

Reviewed the code no spec claims since the project record's window start `019dc7d9`, read at `76009284`: one commit, `76009284` (a chore naming no spec), whose one path, `scripts/audit/run-all.sh`, was read whole (examined 1 of 1, unread empty) by one passes part that ran all five passes over all five loaded rule files read to their last line. No finding. One observation, fixed in the run as a chore: the header's list of retired family numbers left out Family 31 (spec 057); it now names Family 3, 19 and 31, without a count. The same one-family enumeration stood in two files outside the scope, `scripts/audit/audit-family-parity.sh`'s header and `scripts/audit/README.md`'s Family 4 entry; both now point at `run-all.sh`'s header instead, fixed in this run and re-read in its fix round, and recorded nowhere else. `scripts/audit/run-all.sh` exits 0 on the fixed tree, its Family 28 comparing 39 families against 39. The reuse pass applied no rule file and needed no part of `specs/system.md`.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

2 of 82 commits in the window left a path to no spec.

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

- convention — the header's list of retired family numbers named Family 3 and, since 76009284, Family 19, but not Family 31, which spec 057 retired, so it read as every gap when it was two of three — `scripts/audit/run-all.sh` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

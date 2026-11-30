---
spec: project
last-run: 2026-11-30T15:46:34Z
reviewed-against: 49f3985c47f3834dfc9e44efdba1d9c2b0448e0f
diff-base: 17fc028204ce7dcf3760d06bb8aeed54e116c2ba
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
---

# Review — project

## Summary

A review of the code no spec claims after `17fc0282`, the 0.65.1 release's project review: two commits, `chore: the adopter CI template installs ductus 0.65.1` and `chore: the lockfile takes cargo update's 1 change — sha2 0.11.3`, and their two paths, run in this checkout at `49f3985c`, clean, before it is pushed. The window's other commit, `ac1f5252`, changed only `.ductus/docs/agents/developing-ductus.md`, an artifact. One passes part ran all five passes against the five loaded rule files read whole (231,962 bytes, `wc -c`), and read `framework/templates/ci/adopter-generators.yml` (14,423 bytes) and `runtime/Cargo.lock` (64,413 bytes) whole, applying `AGENTS.md`'s sections from the copy loaded at its start. Every claim the window adds holds against the tree: `DUCTUS_VERSION` names the published 0.65.1 and `DUCTUS_SHA256` its x86_64 Linux sidecar, which the downloaded archive matches; the lockfile diff is `sha2` 0.11.2 to 0.11.3 alone, its checksum crates.io's and its `rust_version` 1.88 within the MSRV of 1.89; `scripts/check-runtime-currency.sh` reports every family current and no advisory; and the template commit's correction of `fb97080d` holds, v3.0.5's release lookup falling back to a GraphQL listing where v3.0.4 used REST. No MUST, SHOULD or observation. The Linux archive was not executed on this macOS host; the release run's acquisition jobs executed it on each target. `specs/errors.md` does not exist and `specs/system.md` names no part bearing on this code. The record's one stored decision, on `scripts/analyze/detect.py`, is outside this window and retained.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

3 of 3 commits in the window no spec claimed.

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

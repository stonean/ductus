---
spec: project
last-run: 2026-12-02T15:11:42Z
reviewed-against: 970aa871dea620ac77e522d478f7b588100985a4
diff-base: 0dc635202095cc68c5ee5ce5580363941775848b
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 1
scope: 1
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

The project review of the code no spec claims after `0dc63520`, the commit `ductus-v0.66.0` tags, at `970aa871`: one commit, chore: the adopter CI template installs ductus 0.66.0, and its one path, `framework/templates/ci/adopter-generators.yml` (14,423 bytes), read whole by one passes part running all five passes against the four loaded rule files, also read whole (181,621 bytes); `[rules] surfaces` is unset and the detected stack is backend, so `security-frontend.md` is not loaded, and five rule files are judged by analysis alone, by their headers. The window's claims hold: `DUCTUS_VERSION` names the published 0.66.0 (2026-12-02T14:47:24Z), and `DUCTUS_SHA256` its x86_64 Linux sidecar, which the downloaded archive matches, in the step's own `printf` form too; the download URL names an existing asset, whose one member, `ductus`, is an x86-64 ELF carrying 0.66.0; the steps' subcommands and the stderr prefixes they parse are the 0.66.0 runtime's; and actionlint passes. Not run: the extracted Linux binary, which cannot execute on the macOS host the part ran on, so its steps were checked against the 0.66.0 source and the local build. No MUST, SHOULD or observation, and no fix round. The record's two stored decisions, on `scripts/analyze/detect.py` and `runtime/CHANGELOG.md`, are outside the window and retained.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

1 of 1 commits in the window left a path to no spec.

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

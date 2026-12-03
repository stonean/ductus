---
spec: project
last-run: 2026-12-03T01:48:24Z
reviewed-against: 47e435814cfc2f41f94e952e004935621566b807
diff-base: 8b6c8aaf51d95b50813c8a238c0d170722563b70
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
  - key: "convention: the released [0.52.0] Changed entry on severity being a closed set quotes its example error with an unbalanced code span, so a renderer splits the example across two spans — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: "published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.52.0] section is that release's published record, markdownlint passes on it, and the example still reads"
    decided-at: 2026-12-03T00:22:02Z
    decided-by: rule
---

# Review — project

## Summary

The project review of the code no spec claims after 8b6c8aaf, at 47e43581: one commit, chore: the adopter CI template installs ductus 0.67.0, and its one path, `framework/templates/ci/adopter-generators.yml` (14,423 bytes), read whole. The six commits between them that specs 019, 068 and 070 claim are reviewed under those specs' records. One part ran all five passes against the four loaded rule files, read whole (181,621 bytes, unchanged since this session's 0.67.0 release review read them); [rules] surfaces is unset and the detected stack is backend, so security-frontend.md is not loaded. `specs/system.md` was not read, since the template holds no code for the reuse pass to compare.

The pin holds against its sources: `DUCTUS_VERSION` 0.67.0 is the `version` file's, and `DUCTUS_SHA256` is the sha256 the published `ductus-x86_64-unknown-linux-gnu.tar.gz.sha256` sidecar of ductus-v0.67.0 holds, which the downloaded archive matches. The checkout's commit pin is v7.0.1's, and the download is verified by that sha256 before it is extracted, so `SEC-DEPS-001` does not fire. No MUST or SHOULD, and no observation. The three stored decisions name files outside this window and are retained. The run fixed nothing, so it has no fix round.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

1 of 7 commits in the window left a path to no spec.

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

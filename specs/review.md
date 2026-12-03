---
spec: project
last-run: 2026-12-03T15:57:33Z
reviewed-against: 2c4801d5b6efa2813955825939ac610dc33a7f4a
diff-base: b60d6d67101834d6b3e423e199b34bf4efe2bbca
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
  - key: "other: the declared MSRV 1.89 is checked only by crates' rust-version declarations, never by a build on 1.89, so 40 of the lockfile's 264 packages, which declare none, are unchecked — `runtime/Cargo.toml`"
    outcome: waived
    reason: "Not mechanical: a build on the MSRV is a new CI job, a design choice; the resolver honours rust-version, all 224 packages that declare one sit at or below 1.89, the lockfile changed only the runtime's own entry since 0.67.0, and no loaded rule requires an MSRV build."
    decided-at: 2026-12-03T14:25:21Z
    decided-by: rule
---

# Review — project

## Summary

The project review of the code no spec claims after b60d6d67, at 2c4801d5: one commit, chore: the adopter CI template installs ductus 0.67.1, and its one path, framework/templates/ci/adopter-generators.yml (14,423 bytes), read whole. One part ran the passes against the four loaded rule files, read whole (181,907 bytes); [rules] surfaces is unset and the detected stack is backend, so security-frontend.md is not loaded. The commit's claims hold: DUCTUS_VERSION is 0.67.1 and DUCTUS_SHA256 equals the published sidecar of ductus-v0.67.1's x86_64 Linux archive, which the downloaded archive matches and which holds the one member the step extracts. The install step fetches over https with TLS 1.2 and bounded timeouts, verifies the checksum before extraction, and actions/checkout is pinned to v7.0.1's commit. No MUST or SHOULD, and no observation. The four stored decisions name files outside the window and are retained.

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

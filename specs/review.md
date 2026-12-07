---
spec: project
last-run: 2026-12-07T15:08:03Z
reviewed-against: 38aa754626d1d5a38837446a0974262d7cdcf6ef
diff-base: dd2ce65d01363f3520d33626780561394cdf99de
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 3
scope: 3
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

Reviewed the code no spec claims after the project record's window start `dd2ce65d`: three commits, each a chore naming no spec (`chore: serde_json 1.0.157, for RUSTSEC-2026-0649 and RUSTSEC-2026-0650`, `chore: the lockfile takes cargo update's 10 changes — rustls 0.23.48, cc 1.13.0, r-efi 7.2.0` and `chore: taiki-e/install-action v2.90.16`), and their three paths, `runtime/Cargo.lock` (64,208 bytes), `.github/workflows/runtime.yml` (14,780) and `.github/workflows/runtime-currency.yml` (2,858), each read whole and unfiltered (examined 3 of 3, unread empty) by one passes part that ran all five passes over the five loaded rule files, read whole (232,248 bytes); `[rules] surfaces` is unset, and the seven rule files whose headers give them to analysis alone are not loaded. No finding and no observation. The changes' claims hold against their sources: `ba5e746c` is the `v2.90.16` tag of `taiki-e/install-action` (`git ls-remote`) and its latest release, and no `v2.90.12` pin remains under `.github/`, `framework/`, `scripts/` or `docs/`; the lockfile changes 11 registry packages, serde_json in the first commit and the 10 the second's subject counts, each keeping the crates.io registry source and a checksum; RUSTSEC-2026-0649 and RUSTSEC-2026-0650 name serde_json, patched at 1.0.157, and `cargo audit --deny warnings` reports nothing over 264 crates; no changed package declares a `rust-version` above 1.85, under the MSRV 1.89; `actionlint` passes on both workflows. The reuse pass applied no rule file and needed no part `specs/system.md` points at. The four stored decisions name files outside the window and are retained.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

4 of 102 commits in the window left a path to no spec.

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

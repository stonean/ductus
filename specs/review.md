---
spec: project
last-run: 2026-12-03T14:25:21Z
reviewed-against: 4e618d4319ca3c601ea365ca336fb8deb9fa3ccf
diff-base: 88776f46a195f8aee8b471aa4af53b54a16e7ece
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 4
scope: 4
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
  waived: 3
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

The project review of the code no spec claims after 88776f46, at 4e618d43: one commit, release: ductus 0.67.1, and its four paths, all read whole. The nine commits between them that specs 008 and 050 claim are reviewed by those specs' own records. Three parts each ran the passes against the four loaded rule files, read whole (181,907 bytes); [rules] surfaces is unset and the detected stack is backend, so security-frontend.md is not loaded. Part A read version, runtime/Cargo.toml (2,498 bytes), runtime/Cargo.lock (64,208) and the changelog's first 1,180 lines (81,540); parts B and C read its released history, split at ## [0.56.0] (318,740 + 316,570 bytes), so the whole 716,850-byte file was read. Part C ran no efficiency pass over released prose, which holds no code, and no performance-*.md file is loaded. The release's claims hold against the tree: the three version sites and the newest changelog heading agree at 0.67.1 and scripts/check-release-tag.sh ductus-v0.67.1 passes; the [0.67.1] section holds 2 entries, none BREAKING, each matching its diff since ductus-v0.67.0 (BE-ERR-001's Verification, the constitution's closing-line bullet and §rules); the lockfile changes only the runtime's own entry, its 263 other packages from crates.io's registry with a checksum; the toolchain pin is 1.100.1 and the MSRV 1.89. The notes hold no credential, token, internal host, personal data, other project's name or dead link. No MUST or SHOULD. One observation waived by the rule: the MSRV is held by declarations and the resolver, not by a 1.89 build. Two stored decisions on released history matched; the one on scripts/analyze/detect.py is outside the window and retained.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

1 of 11 commits in the window left a path to no spec.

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

- other: the declared MSRV 1.89 is checked only by crates' rust-version declarations, never by a build on 1.89, so 40 of the lockfile's 264 packages, which declare none, are unchecked — `runtime/Cargo.toml` — **waived**: Not mechanical: a build on the MSRV is a new CI job, a design choice; the resolver honours rust-version, all 224 packages that declare one sit at or below 1.89, the lockfile changed only the runtime's own entry since 0.67.0, and no loaded rule requires an MSRV build. (decided by the rule)
- other: the released [0.65.0] Lockfile entry says no advisory is open, of a lockfile that held chrono 0.4.45, which RUSTSEC-2026-0543 names unmaintained — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.65.0] section is that release's record of what its currency check reported, and the [0.66.0] entry states the advisory and chrono's removal (decided by the rule)
- convention: the released [0.52.0] Changed entry on severity being a closed set quotes its example error with an unbalanced code span, so a renderer splits the example across two spans — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.52.0] section is that release's published record, markdownlint passes on it, and the example still reads (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

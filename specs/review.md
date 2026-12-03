---
spec: project
last-run: 2026-12-03T00:22:02Z
reviewed-against: 48fc5749a08bd020dd41fafd28fea7e5590eb23b
diff-base: fafe3144751dd24a4e3e719356400f0988642c60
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
  waived: 2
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

The project review of the code no spec claims after fafe3144, at 48fc5749: two commits, chore: the lockfile takes cargo update's 10 changes, and release: ductus 0.67.0, and their four paths, all read whole. The seven commits between them that specs 025 and 050 claim are reviewed by those specs' own records. Three parts each ran all five passes against the four loaded rule files, read whole (181,621 bytes); [rules] surfaces is unset and the detected stack is backend, so security-frontend.md is not loaded, and the api, concurrency, observability, performance and reliability backend files are judged by analysis alone. One part read `version`, `runtime/Cargo.toml`, `runtime/Cargo.lock` and the changelog's first 1,140 lines; two read its released history, split at ## [0.56.0] (318,740 + 316,571 bytes), so the whole 714,422-byte file was read. The parts read this text earlier in the session, in a window for an unreleased 0.66.1; each confirmed by cmp that its range is byte-identical to the text it read, the rule files and the three small files differing only in their version lines, and read the new [0.67.0] section (lines 1 to 115) whole. No part read `specs/system.md`, since the scope holds no code for the reuse pass to compare.

The release's claims hold against the tree:

- the three version sites and the newest changelog heading agree at 0.67.0, and `scripts/check-release-tag.sh ductus-v0.67.0` passes;
- the [0.67.0] section holds 8 entries, 1 BREAKING, 5 Changed and 3 Fixed; the spec 025 entry holds against `runtime/src/primitives/discover_rule_files.rs`, `check_departures.rs`, `rule_verdicts.rs` and the exec analyze walk, and the constitution entry against its diff since c37f26c8;
- the lockfile's changes are the 9 version moves and 2 additions its entry names, 262 entries becoming 264, each within the 1.89 MSRV, from crates.io's registry with a checksum.

The released notes hold no credential, token, internal host, personal data, other project's name or dead link. No MUST or SHOULD.

Two observations, both on released history and waived by the rule, since published release notes stay as written: the [0.52.0] entry's unbalanced code span, new, and the [0.65.0] entry's advisory claim, its stored decision matched. The stored decision on `scripts/analyze/detect.py` is outside the window and retained. The run fixed nothing, so it has no fix round.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

2 of 26 commits in the window left a path to no spec.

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

- other: the released [0.65.0] Lockfile entry says no advisory is open, of a lockfile that held chrono 0.4.45, which RUSTSEC-2026-0543 names unmaintained — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.65.0] section is that release's record of what its currency check reported, and the [0.66.0] entry states the advisory and chrono's removal (decided by the rule)
- convention: the released [0.52.0] Changed entry on severity being a closed set quotes its example error with an unbalanced code span, so a renderer splits the example across two spans — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.52.0] section is that release's published record, markdownlint passes on it, and the example still reads (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

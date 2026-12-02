---
spec: project
last-run: 2026-12-02T13:20:20Z
reviewed-against: 51d9b6f687c55a687aebdb1754b8511a7cef93a3
diff-base: c8942d8cf0e6bb4d4875f998bf3ba750f0e2968a
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 7
scope: 7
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
  waived: 1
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

The project review of the code no spec claims after `c8942d8c`, at `51d9b6f6`: three commits, bd4d2f2a (chore: taiki-e/install-action moves to v2.90.12), 831acf95 (chore: the lockfile takes cargo update's 5 changes — http 1.6.0, jiff 1.1.0, rustls 0.23.47) and 51d9b6f6 (release: ductus 0.66.0), and their seven paths, all read whole. Three passes parts each ran all five passes against the four loaded rule files, read whole (181,621 bytes): `[rules] surfaces` is unset and the detected stack is backend (Rust, Bash and Python, no browser code), so `security-frontend.md` is not loaded, and five rule files are judged by analysis alone, by their headers. One part read the three workflows, `version`, `runtime/Cargo.toml`, `runtime/Cargo.lock` and the changelog's lines 1 to 1025 (71,612 bytes); two read its released history, split at `## [0.56.0]` (318,740 + 316,570 bytes), so the whole 706,922-byte file was read. Two of the parts were sent back once to read the rule files whole before their passes counted. The release's claims hold against the tree: the three pins name v2.90.12's commit, 43dc658e, and actionlint passes; the version sites agree at 0.66.0 and the tag check passes; the [0.66.0] section holds 16 entries, 11 BREAKING, all under Changed, its summary borne out entry by entry; and the lockfile's version changes are the six it names, each crate within the 1.89 MSRV. The released notes hold no credential, token, internal host, personal data, other project's name or misleading link. No MUST or SHOULD. Three observations. cargo audit reported RUSTSEC-2026-0543, chrono 0.4.45 unmaintained with no fixed upgrade, which neither the currency check's `advisories: none` nor the [0.66.0] Lockfile entry stated; the runtime took chrono only through rmcp's default `chrono` feature, which in rmcp 3.12.0 gates two typed `Annotations` constructors the runtime never calls. Both are fixed in the run by the rule, under AGENTS.md's standing rule that an advisory is fixed as soon as it is found: `runtime/Cargo.toml` takes rmcp's default features but `chrono`, so chrono, num-traits and autocfg leave the lockfile (265 entries become 262), and the [0.66.0] entry and summary state it; cargo fmt --check, clippy with -D warnings and the whole cargo test pass (4,258 passed, 0 failed, 2 ignored, over 42 binaries), and cargo audit reports nothing over 262 crates. The released [0.65.0] entry's same claim is waived by the rule, since published release notes stay as written. The fix round's independent re-read, of the three changed paths, was clean. The record's one stored decision, on `scripts/analyze/detect.py`, is outside the window and retained.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

3 of 113 commits in the window left a path to no spec.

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

- security: cargo audit reports RUSTSEC-2026-0543, chrono 0.4.45 unmaintained with no fixed upgrade, which the runtime takes only through rmcp's default `chrono` feature — `runtime/Cargo.toml` — **fixed** (decided by the rule)
- other: the [0.66.0] Lockfile entry says no advisory is open and that the currency check found none, which cargo audit's RUSTSEC-2026-0543 warning contradicts — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- other: the released [0.65.0] Lockfile entry says no advisory is open, of a lockfile that held chrono 0.4.45, which RUSTSEC-2026-0543 names unmaintained — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.65.0] section is that release's record of what its currency check reported, and the [0.66.0] entry states the advisory and chrono's removal (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

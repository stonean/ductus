---
spec: project
last-run: 2026-11-29T22:49:39Z
reviewed-against: fb50d2f39dfa76ba98010a41f3468170c90ab99f
diff-base: 3e74aa8bea204624eba605534c5fdf42f0c43734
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
  waived: 0
  undispositioned: 0
---

# Review — project

## Summary

A review of the code no spec claims after `3e74aa8b`: one commit, the `release: ductus 0.65.0` commit, and its four paths `version`, `runtime/Cargo.toml`, `runtime/Cargo.lock` and `runtime/CHANGELOG.md`, run in a clean worktree at that commit before it is pushed. Three passes parts each ran all five passes against the five loaded rule files read whole (231,962 bytes): one over `version`, `runtime/Cargo.toml` and `runtime/Cargo.lock`, read whole, and `runtime/CHANGELOG.md`'s `[0.65.0]` section (51,395 bytes), and two over the changelog's released history, split at `## [0.56.0]` (319,203 and 316,570 bytes), so the whole 687,168-byte file was read; a path a project record leaves unread stays code no review covers. The released notes were judged for what a rule governs in their own text, a credential, token, internal host or personal data, or a link that misleads, and none holds one; a claim the current tree no longer bears out is their history, not a finding. Every claim the release adds was checked against the tree: the three version sites agree at 0.65.0 and `scripts/check-release-tag.sh ductus-v0.65.0` passes; the summary's 64 entries and 22 BREAKING, under Changed, Removed and Fixed, and the specs it names, match the section; the Lockfile entry's 15 changed, 5 added and 8 removed packages, 268 to 265, match `git diff ductus-v0.64.0 HEAD -- runtime/Cargo.lock` name for name; and Rust 1.100.1 is the pinned toolchain and every workflow's input, with `rust-version` still 1.89. Each dependency being the highest compatible with Rust 1.89 rests on `scripts/check-runtime-currency.sh`, which reports the lockfile current. `specs/errors.md` does not exist and `specs/system.md` names no part bearing on this code. No MUST, SHOULD or observation, and no stored decision.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

13 of 233 commits in the window no spec claimed.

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

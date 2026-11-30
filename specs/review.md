---
spec: project
last-run: 2026-11-30T14:03:40Z
reviewed-against: 1b09d7b23d5bace3d10e0793c67d31604ec9f740
diff-base: 71bce6cc91259d95956d8135ee5e050beaaf6363
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 6
scope: 6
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
---

# Review — project

## Summary

A review of the code no spec claims after `71bce6cc`: three commits, `chore: softprops/action-gh-release moves to v3.0.5`, `chore: test-analyze-scripts fails on a reused case label or name` and `release: ductus 0.65.1`, and their six paths; the window's fourth commit no spec claims, `12d2b345`, changed only `.ductus/docs/agents/developing-ductus.md`, an artifact, and `797978f9` is 084's. Run in this checkout at `1b09d7b2`, clean, before it is pushed. Three passes parts each ran all five passes against the five loaded rule files read whole (231,962 bytes, `wc -c`). One read `.github/workflows/runtime-release.yml`, `scripts/tests/test-analyze-scripts.py`, `version`, `runtime/Cargo.toml` and `runtime/Cargo.lock` whole, with `runtime/CHANGELOG.md`'s first 766 lines (53,639 bytes: `[Unreleased]`, `[0.65.1]` and `[0.65.0]`). Two read the changelog's released history, split at `## [0.56.0]` (318,740 and 316,570 bytes), so the whole 688,949-byte file was read. Each part applied `AGENTS.md`'s sections from the copy loaded at its start. The released notes hold no credential, token, internal host, personal data, other project's name or misleading link. Every claim the window adds holds against the tree: the pin names v3.0.5's commit `88b78393`, the annotated tag dereferenced, and `actionlint` passes; `scripts/check-runtime-currency.sh` reports every family current; the three version sites agree at 0.65.1 and `scripts/check-release-tag.sh ductus-v0.65.1` passes; the `[0.65.1]` section holds two entries, none BREAKING; the lockfile is unchanged since `ductus-v0.65.0` but for the crate's own version; Rust 1.100.1 at an MSRV of 1.89; and the test file's self-check fails on each mutation its commit names. No MUST or SHOULD. One observation, fixed in the run by the rule: `unique_names`' guard against comparing nothing fired only at zero labels, so renaming the `case` helper passed with one label. It now fails when no `case()` or no `z()` call is read, and its `not names` half is gone, unreachable while `unique_names` is itself a top-level def of the file it parses. With every `case(` call renamed in a scratch copy it fails, and the suite passes, 75 of 75. The passes re-ran over the fix diff, clean. The fix round's re-read was sent back once, having read the changed function and grep hits, and finished over the whole file, clean. `specs/errors.md` does not exist and `specs/system.md` names no part bearing on this code. The record's one stored decision, on `scripts/analyze/detect.py`, is outside this window and retained.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

4 of 5 commits in the window no spec claimed.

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

- other: `unique_names` failed on zero labels only, so renaming the `case` helper left `z`'s one label and the check passed with `(1 labels, 72 names)`, comparing no case label — `scripts/tests/test-analyze-scripts.py` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

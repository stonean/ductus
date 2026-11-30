---
spec: project
last-run: 2026-11-30T20:53:25Z
reviewed-against: 9aba6d1cfc6f0bbaf772a8caef40b0b467fa417b
diff-base: 99aead4bc8d086f9bb869e099ed08371bd48d385
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 1
scope: 1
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

The project review of the code no spec claims after `99aead4b`, at `9aba6d1c`: one commit, 1de06229 (chore: install-hooks.sh makes the pre-push hook executable too), and its one path, `scripts/install-hooks.sh` (3,012 bytes at that commit), read whole by one passes part running all five passes over the five loaded rule files (231,962 bytes, read whole); no pass was skipped, and seven rule files are judged by analysis alone, by their headers. The part also drove the script in a `git clone --local` copy with both hooks' bits cleared and cargo off PATH: the chmod restored both bits, a second run changed nothing, and it exits 0 with its missing-binary warning. No rule finding. One observation, fixed by the rule: the script's comment on the runtime check and its missing-cargo and failed-build warnings named only the pre-commit hook as halting without the runtime, while `.githooks/pre-push`, which the same script installs, halts too; they now name both hooks. The passes, re-run over the whole fix diff with the fixed file read whole (3,118 bytes) and driven again in a fresh clone, found nothing. The fix round's re-read, sent back once to read the fixed file whole, was clean. The record's one stored decision, on `scripts/analyze/detect.py`, is outside the window and retained.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

1 of 7 commits in the window no spec claimed.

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

- other: `scripts/install-hooks.sh`'s comment on the runtime check and its missing-cargo and failed-build warnings say only the pre-commit hook halts until the runtime binary exists, while `.githooks/pre-push`, which the same script installs, halts too — `scripts/install-hooks.sh` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

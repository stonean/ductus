---
spec: project
last-run: 2026-11-30T04:30:49Z
reviewed-against: f282332b54784728059380dabdf1f75645d9c7ae
diff-base: a4688cf2899c3c71f71b9fbe5b5957cc38cf5a69
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 9
scope: 9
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
  fixed: 0
  deferred: 0
  waived: 1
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

A review of the code no spec claims after `a4688cf2`: one commit, `eaa6b3f8`, the chores applying the carried handoff items (the `mechanical_sweep_parity.rs` doc, Family 38's message, `analyze.md`'s step-13 scope, step (ab)'s comment, `detect.py`'s strict `selected` read and fallback summary, and `runtime.yml`'s trigger path), and its nine paths, run in a clean worktree at `f282332b`, where `HEAD` had moved past `64ba2ea2` only by 022's review commit, which touches none of them. One passes part ran all five passes against the five loaded rule files read whole (231,962 bytes, `wc -c`) and read all nine paths whole, 269,877 bytes: the two generated copies, `.claude/commands/ductus/analyze.md` and `.pi/prompts/ductus-analyze.md`, as full diffs against their source read whole, which they match but for `{project}` and the generator's Claude Code block, every byte accounted for. It found one SHOULD, `QUAL-TEST-001` in `scripts/tests/test-analyze-scripts.py`: the new detect.py case reused the label `BT.` and the name `def bt`, which a record.py case already held, so the later definition won and the new case never ran, shown by mutation. Fixed in the run: the case is `BV.` with its own `def bv`, and with detect.py's strict read reverted in a scratch copy BV fails while BU passes. The passes re-ran over the fix diff. One observation, waived by the rule: detect.py and split.py both validate `selected`. The record held no stored waiver or decision. The fix round's re-read was sent back once, having read the changed file at its diff and grep hits, and finished over the whole file, clean.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

3 of 20 commits in the window no spec claimed.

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

- other: scripts/analyze/detect.py `run` and scripts/analyze/split.py now carry the same check (a `selected` that is not a list is Unreadable) and the same `[s if "/" in s else f"{rules_dir}/{s}" for s in selected]` expansion; a shared helper in analyze_lib.py would hold the discover-rule-files `selected` contract once. The two messages already agree on the phrase `no selected list`, which cases AY and the new detect case both match. — `scripts/analyze/detect.py` — **waived**: two short call sites whose messages tell the operator different things (the judges' brief, the detection digest); folding them into analyze_lib.py is a refactor, not a chore (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

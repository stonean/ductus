---
spec: project
last-run: 2026-12-18T18:41:10Z
reviewed-against: 91a3147437b4ad379121d867d03a843c2d67a497
diff-base: 23bb6a75478910e021a51224b741af7b1bcc4e0d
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
  - key: "other: the released [0.29.10] entry's closing pointer names `specs/022-deterministic-runtime/scenarios/review-scope-union.md`, which no longer resolves: the scenario now lives under `specs/066-audit-records-and-the-completion-gate/scenarios/` — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: "published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.29.10] section is that release's published record, and the scenario it names is found under 066 by its file name"
    decided-at: 2026-12-16T20:48:00Z
    decided-by: rule
  - key: "other: the released [0.55.0] introduction says the runtime's code is unchanged apart from a doc comment, a test and one lockfile entry, but 0.55.0 also adds a private helper, `RuleSection::tokens`, that `RuleSection::tier` now reads its Statement through, in `runtime/src/primitives/rule_sections.rs` (767b5b892), behavior unchanged — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: "published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.55.0] section is that release's published record, and the helper it leaves out changes no behavior, so what the section tells an adopter holds"
    decided-at: 2026-12-16T20:48:00Z
    decided-by: rule
---

# Review — project

## Summary

Project review of the code no spec claims after 23bb6a75 (window-start from check-unreviewed-code), reviewed against 91a31474: one path, runtime/src/primitives/prune_tasks.rs, changed by 91a31474 (the chore that names the reset-counter test for what it asserts, inbox item 4). The five passes ran in one subagent, which read the scope file whole (77,972 of 77,972 bytes) and each of the five loaded rule files whole (configuration-cross.md, quality-cross.md, security-backend.md, security-cross.md, security-frontend.md: 233,270 bytes, all read); seven rule files are judged by analysis alone and were not loaded. No finding. One observation, fixed by the rule in the run: read_status's doc comment listed three readers where check_artifact_size.rs and interpreter/stops.rs also call it in production; it now states the function's errors instead of an enumeration of callers. The host checked the fixed comment against the function body; fmt and clippy pass.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

4 of 35 commits in the window left a path to no spec.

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

- convention: the `read_status` doc comment names the `--reset` gate, the `all` walk and `prune-plan` as its readers, while `check_artifact_size.rs` and `interpreter/stops.rs` call it in production too; a stale doc comment — `runtime/src/primitives/prune_tasks.rs` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

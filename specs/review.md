---
spec: project
last-run: 2026-12-18T20:32:08Z
reviewed-against: 98dca190b2c74cc1a190c320ae444d762cdec3e7
diff-base: f75ef48d22871402096e742beb86c816fa913e98
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 4
scope: 4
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
  waived: 5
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
  - key: "other: the note that the earlier run's disabled set is unknown exists only in the report's Summary, which the next review regenerates whole; no frontmatter field carries `re_enabled::to_record`'s `reason` — `runtime/src/primitives/write_review.rs`"
    outcome: waived
    reason: the operator chose the Summary over a record field (2026-12-18), as 025's plan records; and no debt is lost by it, since a run that takes the union is either cut short, so its next review is a first review that reads the spec's code against every current rule, or left a code entry unread, which keeps its next window's start
    decided-at: 2026-12-18T19:16:37Z
    decided-by: rule
  - key: "other: no CI run fails when `scripts/lint-frontmatter.sh`'s `${files[@]+\"${files[@]}\"}` guard is removed, since it matters only under bash before 4.4 and CI's Ubuntu runs bash 5 — `scripts/lint-frontmatter.sh`"
    outcome: waived
    reason: no workflow runs a bash before 4.4; under macOS's bash 3.2, where contributors and the audit's check-zero run the lint, case D of scripts/tests/test-lint-frontmatter.sh fails without the guard, as it did before the guard was added
    decided-at: 2026-12-18T19:16:37Z
    decided-by: rule
  - key: "perf: framework-checks step (e) runs the whole-corpus lint twice, once directly and once as its test's control case A, about 5 s of the job — `.github/workflows/framework-checks.yml`"
    outcome: waived
    reason: the control case runs the lint over the real tree as scripts/tests/test-lint-tool-coverage.sh's does beside step (d), so the test run alone still shows the corpus passes; the repeat costs about 5 s of one job
    decided-at: 2026-12-18T19:16:37Z
    decided-by: rule
---

# Review — project

## Summary

Project review of the code no spec claims after f75ef48d (window-start from check-unreviewed-code), reviewed against 98dca190: the code of one commit, release: ductus 0.69.0, its four paths all read whole. The window's other commit, e6b3aa28, changed only .ductus/docs/agents/developing-ductus.md, an artifact and no code. Three passes parts each ran all five passes against the five loaded rule files, read whole (233,270 bytes); seven rule files are judged by analysis alone and were not loaded. Part A read version (7 bytes), runtime/Cargo.toml (2,590), runtime/Cargo.lock (64,436) and runtime/CHANGELOG.md's lines 1 to 3097 (214,840); part B its lines 3098 to 7077 (276,647); part C its lines 7078 to 9729 (279,982), so the whole 771,469-byte file was read. Parts A and C were each sent back once to finish what they had compared or skipped instead of read, and did. The parts read commit 5f7f8b32, whose tree is identical: the commit was amended for its message alone. The window holds no source code, so no part of specs/system.md or specs/errors.md bears on it.

The release's claims hold against the tree: the three version sites, the lockfile's own entry and the newest versioned changelog heading agree at 0.69.0, and scripts/check-release-tag.sh ductus-v0.69.0 passes; the [0.69.0] section holds 10 entries, 2 BREAKING, 6 under Added and 4 under Changed, each entry checked against the code or text it describes; the lockfile's net change since ductus-v0.68.0 is 5 versions, none added or removed, every registry package from crates.io with a checksum; and everything from the [0.68.0] heading down is byte-identical to ductus-v0.68.0's. No change an adopter would notice in ductus-v0.68.0..HEAD was found missing from the section.

No finding. One observation is fixed in the run, the empty [Unreleased] heading restored, and five match stored decisions, each checked again and still standing. Three reported paths in released entries, scripts/audit/review-freshness.sh in [0.29.1], two files in [0.11.0] and the exec-auggie fixture in [0.11.0] and [0.49.5], are no observation: each existed at its own release's tag, and the entry describes that release rather than sending a reader to the file.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

2 of 2 commits in the window left a path to no spec.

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

- convention: the release commit replaced the `## [Unreleased]` heading with `## [0.69.0]` and left no empty one above it, where the tags from 0.65.1 to 0.68.0 each keep one, so the next entry's author would have had to add it by hand — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- other: the released [0.65.0] Lockfile entry says no advisory is open, of a lockfile that held chrono 0.4.45, which RUSTSEC-2026-0543 names unmaintained — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.65.0] section is that release's record of what its currency check reported, and the [0.66.0] entry states the advisory and chrono's removal (decided by the rule)
- convention: the released [0.52.0] Changed entry on severity being a closed set quotes its example error with an unbalanced code span, so a renderer splits the example across two spans — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.52.0] section is that release's published record, markdownlint passes on it, and the example still reads (decided by the rule)
- other: the declared MSRV 1.89 is checked only by crates' rust-version declarations, never by a build on 1.89, so 38 of the lockfile's 265 packages, which declare none, are unchecked — `runtime/Cargo.toml` — **waived**: Not mechanical: a build on the MSRV is a new CI job, a design choice; the resolver honours rust-version, all 224 packages that declare one sit at or below 1.89, the lockfile changed only the runtime's own entry since 0.67.0, and no loaded rule requires an MSRV build. (decided by the rule)
- other: the released [0.29.10] entry's closing pointer names `specs/022-deterministic-runtime/scenarios/review-scope-union.md`, which no longer resolves: the scenario now lives under `specs/066-audit-records-and-the-completion-gate/scenarios/` — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.29.10] section is that release's published record, and the scenario it names is found under 066 by its file name (decided by the rule)
- other: the released [0.55.0] introduction says the runtime's code is unchanged apart from a doc comment, a test and one lockfile entry, but 0.55.0 also adds a private helper, `RuleSection::tokens`, that `RuleSection::tier` now reads its Statement through, in `runtime/src/primitives/rule_sections.rs` (767b5b892), behavior unchanged — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.55.0] section is that release's published record, and the helper it leaves out changes no behavior, so what the section tells an adopter holds (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

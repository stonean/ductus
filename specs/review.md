---
spec: project
last-run: 2026-12-18T21:41:24Z
reviewed-against: 46993fa0a31591ac1216b36b2d398c4491a70c57
diff-base: 6cb156c1208a32c6ffee44eeb78fe17209190566
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 1
scope: 1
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

Project review of the code no spec claims after 6cb156c1 (window-start from check-unreviewed-code), reviewed against 46993fa0: one commit, chore: the adopter CI template installs ductus 0.69.0, and its one path, framework/templates/ci/adopter-generators.yml. The five passes ran in one subagent, which read the file whole (14,423 bytes) and the five loaded rule files whole (233,270 bytes); seven rule files are judged by analysis alone and were not loaded. The window holds a workflow template and no runtime code, so no part of specs/system.md or specs/errors.md bears on it. No finding and no observation.

Checked against primary sources: the diff moves only DUCTUS_VERSION and DUCTUS_SHA256; ductus-v0.69.0 is published (2026-12-18T21:36:56Z), its x86_64 Linux sidecar holds the pinned digest, and the archive, downloaded apart, matches it; no other 0.68.0 pin remains in framework/, scripts/, .github/, docs/ or README.md; the one action, actions/checkout, is pinned to the commit tag v7.0.1 names; and the install step checks the digest before it extracts or runs anything, within time bounds.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

1 of 1 commits in the window left a path to no spec.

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

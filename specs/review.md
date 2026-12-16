---
spec: project
last-run: 2026-12-16T22:08:25Z
reviewed-against: 33c1ecd62efbabeec9bedccf1ebf6cc06159bb26
diff-base: a9810d391ac2d88b0eacd5e5436922fd01815720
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
---

# Review — project

## Summary

Reviewed the code no spec claims after the project record's window start `a9810d39` up to `33c1ecd6`: one commit naming no spec, `chore: the adopter CI template installs ductus 0.68.0`, and its one path, `framework/templates/ci/adopter-generators.yml`, read whole (examined 1 of 1, unread empty). One passes part ran all five passes over the five loaded rule files, read whole (233,270 bytes); `[rules] surfaces` is unset, and the seven rule files whose headers give them to analysis alone are not loaded. The part also read `specs/system.md` for the reuse pass, and `AGENTS.md`'s Gotchas and Boundaries.

The chore's claims hold against the release. `ductus-v0.68.0` is published (2026-12-16T21:49:41Z, neither a draft nor a prerelease), and its `ductus-x86_64-unknown-linux-gnu.tar.gz.sha256` sidecar publishes the digest the template now pins, `f793ee85…a0d8`. The archive, downloaded apart, matches it and holds the one member the step extracts. The diff moves only `DUCTUS_VERSION` and `DUCTUS_SHA256`, and no other 0.67.1 pin remains in the templates, `.github/`, `docs/` or `README.md`. The template's `actions/checkout` pin names v7.0.1's commit (`git ls-remote`). Its download step verifies the digest before it extracts or runs anything, over HTTPS at TLS 1.2 or later, within connect, transfer and step time bounds. The host ran `actionlint` on the template, which passes, and `scripts/check-runtime-currency.sh`, which reads the template's `DUCTUS_VERSION` and exits 0 with every pin current. The part could not run the Linux binary on its macOS host, so it read the step's `--version` comparison as shell logic. The release workflow's own acquisition check of that archive passed.

No MUST or SHOULD, and no observation. The six stored decisions name files outside this window and are retained. The run fixed nothing.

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

---
spec: project
last-run: 2026-12-15T23:10:09Z
reviewed-against: 104ef72b1ad4ed24aab18476b5acd1f4ad9b55a0
diff-base: 0c5ff6f4cac57289f324a95e77448cbaf8246918
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 8
scope: 8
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
---

# Review — project

## Summary

Reviewed the code no spec claims after the project record's window start `0c5ff6f4` up to `104ef72b`: seven `chore:` commits naming no spec (the currency check reading cargo's output uncolored; the `dtolnay/rust-toolchain`, `softprops/action-gh-release`, `taiki-e/install-action` and `cargo-zigbuild` pins; the lockfile's 32 changes; walkdir 3) and their eight paths, `.github/workflows/framework-checks.yml`, `.github/workflows/generators.yml`, `.github/workflows/runtime-currency.yml`, `.github/workflows/runtime-release.yml`, `runtime/Cargo.lock`, `runtime/Cargo.toml`, `scripts/check-runtime-currency.sh` and `scripts/tests/test-check-runtime-currency.sh`, each read whole (examined 8 of 8, unread empty) by one passes part that ran all five passes over the five loaded rule files, read whole (233,270 bytes); `[rules] surfaces` is unset, and the seven rule files whose headers give them to analysis alone are not loaded. `.github/workflows/runtime.yml`, which two of the commits also changed, is given to 066 by its plan's Affected Files and is reviewed under 066's record. One SHOULD finding, `QUAL-GROUND-001` at low confidence on `scripts/check-runtime-currency.sh` (checks 1 and 2 read `current` from a dry-run parse nothing cross-checked against cargo's own `Locking N packages` count), was fixed in the run: only `Locking 0` reads as current, and a count beside no change line the check reads, or no count, is NOT EXAMINED for both checks (cases AN and AO, each failing without the fix); the re-run of the passes over the fix diff found it resolved and nothing new. Two observations were fixed in the run by the rule and one matched its stored decision, waived by the rule, re-measured at 38 of the lockfile's 265 packages declaring no `rust-version` and none above 1.89. The changes' claims hold against their sources: each pin's SHA against its tag (`git ls-remote`), every lockfile package's crates.io source and checksum, the two crates the lockfile adds (`android_system_properties`, `serde_path_to_error`) under `BE-DEPS-005`, rmcp 3.15.0 moving sha2 behind `skill-digest`, walkdir 3.1.1's build script, and the color fix's cases AJ to AL failing without it; `actionlint` and `shellcheck` pass, and the currency check exits 0 at `HEAD` with every check examined. The reuse pass read `specs/system.md` and the parts of `specs/022-deterministic-runtime/plan.md` it points at for dependency pinning and `fetch-archive`'s transport. The three stored decisions on files outside the window are retained.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

7 of 70 commits in the window left a path to no spec.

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

- other: the declared MSRV 1.89 is still checked only by crates' rust-version declarations, never by a build on 1.89 (every workflow builds with 1.100.1): of the lockfile's 265 packages (264 from crates.io plus the runtime's own entry) 38 declare none and 227 declare one, none above 1.89, so the unchecked share is 38 against 40 of 264 at the stored decision, android_system_properties 0.1.7 being the one package this window added to it — `runtime/Cargo.toml` — **waived**: Not mechanical: a build on the MSRV is a new CI job, a design choice; the resolver honours rust-version, all 224 packages that declare one sit at or below 1.89, the lockfile changed only the runtime's own entry since 0.67.0, and no loaded rule requires an MSRV build. (decided by the rule)
- convention: four comments cited a `tasks.md` task that no longer exists — 022 task 3 in `scripts/check-runtime-currency.sh`, 022 task 13 in `.github/workflows/runtime-currency.yml`, 022 task 18 in `.github/workflows/runtime-release.yml` and 080 task 26 in `.github/workflows/generators.yml` — the dead-reference class the window's sweeps 913d04ce4 and c20d6ed5e closed in `.github/workflows/framework-checks.yml`; each now cites its spec — `scripts/check-runtime-currency.sh` — **fixed** (decided by the rule)
- convention: AGENTS.md's gotcha on identifying an outside request names `scripts/check-runtime-currency.sh` as the pattern, but the script sent its User-Agent only on the crates.io and npm lookups; `fetch` and `github_api` now send it on every lookup, the stable-channel manifest, PyPI, the release sidecar and the GitHub API included, which the test's case AM holds — `scripts/check-runtime-currency.sh` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

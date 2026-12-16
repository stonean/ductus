---
spec: project
last-run: 2026-12-16T20:48:00Z
reviewed-against: c9845410e8e36db8b79d7682309ff7f5ceab139e
diff-base: 1a3f9aa2b9ef44ccc7737188bb1ab93bb228fbc2
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 6
scope: 6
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
---

# Review — project

## Summary

Reviewed the code no spec claims after the project record's window start `1a3f9aa2` up to `c9845410`: three commits naming no spec, `chore: taiki-e/install-action v2.91.3`, `chore: the lockfile takes cargo update's 2 changes` (libgit2-sys 0.18.9+1.9.8, jobserver 0.1.36) and `release: ductus 0.68.0`, and their six paths, `.github/workflows/runtime-currency.yml`, `.github/workflows/runtime.yml`, `runtime/CHANGELOG.md`, `runtime/Cargo.lock`, `runtime/Cargo.toml` and `version`, each read whole (examined 6 of 6, unread empty). The window's four other commits that left a path to no spec, of the 7 counted below, changed only artifacts, `.ductus/docs/agents/developing-ductus.md` and `specs/inbox.md`, which owe no review. Three passes parts each ran all five passes over the five loaded rule files, read whole (233,270 bytes); `[rules] surfaces` is unset, and the seven rule files whose headers give them to analysis alone are not loaded. Part A read the five other paths and `runtime/CHANGELOG.md` lines 1-2968, its header through `[0.60.0]`'s Added (291,125 bytes); part B lines 2969-6704 (262,796 bytes); part C line 6705 to the end (294,656 bytes, through a `fold -w 1500 -s` copy). So the whole 763,697-byte file was read, the coverage the operator chose (the agent's recommendation, adopted by the operator, 2026-12-16), since a path the record leaves unread stays unreviewed code. Each part also read `specs/system.md` for the reuse pass, and `AGENTS.md`'s Gotchas and Boundaries from the copy its session loaded.

The release's claims hold against the tree. The three version sites, the lockfile's own entry and the newest changelog heading agree at 0.68.0, and `scripts/check-release-tag.sh ductus-v0.68.0` passes. The `[0.68.0]` section holds 60 entries, 22 BREAKING (4 of the 10 under Changed, 18 of the 44 under Fixed, none of the 6 under Added), each theme of its summary borne out by an entry. The four entries added with the release hold against their sources: the constitution's diff since `ductus-v0.67.1`, `BE-POOL-005` against `BE-COORD-003`'s own scope, `QUAL-STUB-001` against 008's data model (Verification phrasing, item 6), and the lockfile's net 43 version changes, 3 added and 2 removed, 264 to 265 entries. Both install-action references name v2.91.3's commit, `501bf359` (`git ls-remote`). libgit2 1.9.8's release notes bear out the lockfile chore, and every git2 checkout call in `runtime/src` lies in a `#[cfg(test)]` module. `scripts/check-runtime-currency.sh`, run by the host at `c9845410`, exits 0 with every check examined and no advisory over 265 crates. The released sections below `[0.68.0]` are byte-identical to `ductus-v0.67.1`'s, and they hold no credential, token, internal host, personal data, other project's name or misleading link.

No MUST or SHOULD. Five observations, each waived by the rule. Three matched their stored decisions, the MSRV one re-measured at 38 of 265 packages declaring no `rust-version` and none above 1.89. Two are new, both in published notes kept as written: a scenario path in `[0.29.10]` that moved to 066, and `[0.55.0]`'s summary leaving out a behavior-preserving helper. The stored decision on `scripts/analyze/detect.py` is outside the window and retained. The run fixed nothing.

0 fix round(s): 0 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

7 of 39 commits in the window left a path to no spec.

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

- other: the declared MSRV 1.89 is still checked only by crates' rust-version declarations, never by a build on 1.89 (every workflow builds with 1.100.1): of the 265 packages `cargo metadata --locked --offline` lists, the runtime's own included, 38 declare none and 227 declare one, none above 1.89, as at the last review — `runtime/Cargo.toml` — **waived**: Not mechanical: a build on the MSRV is a new CI job, a design choice; the resolver honours rust-version, all 224 packages that declare one sit at or below 1.89, the lockfile changed only the runtime's own entry since 0.67.0, and no loaded rule requires an MSRV build. (decided by the rule)
- other: the released [0.65.0] Lockfile entry says no advisory is open, of a lockfile that held chrono 0.4.45, which RUSTSEC-2026-0543 names unmaintained — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.65.0] section is that release's record of what its currency check reported, and the [0.66.0] entry states the advisory and chrono's removal (decided by the rule)
- convention: the released [0.52.0] Changed entry on severity being a closed set quotes its example error with an unbalanced code span, so a renderer splits the example across two spans — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.52.0] section is that release's published record, markdownlint passes on it, and the example still reads (decided by the rule)
- other: the released [0.29.10] entry's closing pointer names `specs/022-deterministic-runtime/scenarios/review-scope-union.md`, which no longer resolves: the scenario now lives under `specs/066-audit-records-and-the-completion-gate/scenarios/` — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.29.10] section is that release's published record, and the scenario it names is found under 066 by its file name (decided by the rule)
- other: the released [0.55.0] introduction says the runtime's code is unchanged apart from a doc comment, a test and one lockfile entry, but 0.55.0 also adds a private helper, `RuleSection::tokens`, that `RuleSection::tier` now reads its Statement through, in `runtime/src/primitives/rule_sections.rs` (767b5b892), behavior unchanged — `runtime/CHANGELOG.md` — **waived**: published release notes stay as written (AGENTS.md, beside the live-artifact set): the [0.55.0] section is that release's published record, and the helper it leaves out changes no behavior, so what the section tells an adopter holds (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

---
spec: 049-rename-govern-to-ductus
last-run: 2026-12-02T18:53:24Z
reviewed-against: 067ec6d154127f60da44a1c6de46dcea95b71161
diff-base: a994ebb4192b58fc57688d9cc8fdda9003d4ab7b
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 6
scope: 8
unread:
  - runtime/src/schema/primitives.rs
  - runtime/CHANGELOG.md
excluded: 0
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest: {}
criteria-judged: 14
criteria-met: 14
criteria-verdicts:
  - label: AC1
    digest: b456763485439874246aa95078a69582c006e908fc91ed4ba0b88d53d82943ae
  - label: AC2
    digest: 6e2a759bebeae938141cf5e30a55b077524cd27278c7e73dfc0d864cc2b3952f
  - label: AC3
    digest: 35e44fbf35e881e2938bbc3a546177d5e0fa577dc76e694567095c5f794ff1ff
  - label: AC4
    digest: 1e0afe19be2eaad6f1b7d3f36ec0a3ba6109b95e5e51802ba86336605bdd23a0
  - label: AC11
    digest: 7b9785d01ead8d9d6377d6041c898c1616e53d8c5a9e785b59fd0b47a1257bd0
  - label: AC5
    digest: 02f607bbc786da24c2c01390bdb0374b4b964986d20fb0c2ec7a5f943177c9ab
  - label: AC6
    digest: 0b82da6ccc747c82955065e43af8a448e9cff67f2db26b58b69785774f32da34
  - label: AC12
    digest: 9f65dd308ee73e3d7775be4bb27d74745a863ebbb04c18eb1243b56a059c8634
  - label: AC13
    digest: b15f554566e3261a1aae914b5cdea87af24764adb83013aa5e6900d3b8f22549
  - label: AC7
    digest: 614f97d2e684c567439f4d3e0584b3d0305b6ed6790eb567dc4f6d034812e753
  - label: AC8
    digest: e26e8b98058be5ce70c4e93a7c99a4b1f1c3fd5ccbc51c541d295e479969a1d6
  - label: AC9
    digest: b6477db27733f0643da230af60bfa996b528f4ce84295af199832db74c98a555
  - label: AC10
    digest: 7032e10debb8d5e95b7b964acc0e772a1dc40009d0e39fe9de31e5f3e73f50db
  - label: AC14
    digest: 95e331835f42807b52fb3f4acfe65abcafe3b46b16af1ce431aba219b7e9f239
blocking: false
dispositions:
  fixed: 3
  deferred: 0
  waived: 3
  undispositioned: 0
decisions:
  - key: other — Host::load probes each config tier twice, once to read the file and once to name it in an error — `runtime/src/host.rs`
    outcome: waived
    reason: the second probe only names the file in an error and never decides which file is read; the window between the two probes is sub-millisecond, and a wrong name there misleads an error message, never a read
    decided-at: 2026-12-02T18:09:47Z
    decided-by: rule
  - key: other — a pinned hook still naming the pre-042 root generator paths, on an adopter already past 0.22.0, is warned of by neither step 5 that ductus-rename step 8 cites — `framework/migrations/ductus-rename.md`
    outcome: waived
    reason: govern-dir-consolidate's step 5 warned that adopter of the root paths when it crossed 0.22.0, no adopter is shown to have kept such a body since, and widening ductus-rename's step 5 to root paths is a design choice no shown case asks for
    decided-at: 2026-12-02T18:53:24Z
    decided-by: rule
  - key: other — in the AC11 exercise label-criteria created .ductus/locks/ in a pre-042 tree before any config existed under .ductus/
    outcome: waived
    reason: tier resolution tests each config and session file path, never the directory (runtime/src/schema/paths.rs active_path, exists() on each CONFIG_CHAIN entry), so a .ductus/ holding only locks/ leaves .govern/config.toml active, as the exercise showed
    decided-at: 2026-12-02T18:53:24Z
    decided-by: rule
  - key: other — after Pre-run Migrations alone, the AC11 fixture's .gitignore still ignored only the legacy root session file, so .ductus/session.toml was not ignored
    outcome: waived
    reason: framework/bootstrap/ductus.md runs step 5's merge-managed-block on .gitignore after step 3a's migrations, rewriting the block from framework/templates/project/gitignore, which ignores /.ductus/session.toml; the exercise drove the migrations alone, so that merge did not run
    decided-at: 2026-12-02T18:53:24Z
    decided-by: rule
---

# Review — 049-rename-govern-to-ductus

## Summary

This review is owed because d6d44be8 changed code 049 claims after 049 reached done. One part ran the five passes over the 8 scope entries at 067ec6d1, after reading the five loaded rule files whole (231,962 bytes), and judged the criteria. No pass found a rule violation, and all 14 criteria are met.

The review that closed 049 recorded ductus-rename step 8's pin re-point (28450b80) as fixed by the rule. In fact the agent made that design choice without asking the owner. It also left step 8's clause about the update pass false for a pinned hook. The owner kept the re-point, and d6d44be8 corrects the clause (the agent's recommendation, adopted by the operator, 2026-12-02). Of this run's 6 observations, 3 were fixed (d6d44be8, 067ec6d1) and 3 were waived by the rule. Two of the waived ones are side observations from AC11's exercise, so they anchor to no file.

Two scope entries were not read, and both are listed in unread. `runtime/src/schema/primitives.rs` (580,746 bytes) and `runtime/CHANGELOG.md` (707,783 bytes) are in scope only because the last review read them in part, and no commit in this window changes either.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 6 commits in the window left a path to no spec.

14 of 14 acceptance criteria judged met.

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

## Acceptance criteria

- AC1 — met: Re-ran: `git grep -niP '\bgovern\b|\.govern|govern[-_/]|gvrn|/gov:|\bgov:'` over framework scripts runtime/src .github README.md AGENTS.md = 319 tracked matches in 59 files (last run's 326/56 used a non-git grep that counted an untracked script), README.md zero matches, AGENTS.md two (the English verb and the retired-repository-name rule); the window changed only `framework/migrations/ductus-rename.md`, a migration body inside the history carve-out, so the last run's per-match reading stands; `rename-sweep-residue.sh` exit 0 over 952 md files
- AC2 — met: Re-ran: `ductus check-audit-records` examined 83 specs, 83 done, 0 findings; `scripts/audit/done-spec-criteria.sh` exit 0; `check-owed-work` on 049 owes false; last run's `git show 9da4a7ae` status-line check stands (no window commit touches a status but 049's own); the full /ductus:analyze across the corpus was not run
- AC3 — met: Re-read `framework/migrations/ductus-rename.md` whole at d6d44be8: steps 2, 4, 6, 7, 8, 9, 10, 11 cover the directory, pins, bootstrap entry point, namespace, hook, MCP registration, permissions and markers, and step 8's `d6d44be8` clause is consistent with steps 2, 4, 5 and `govern-dir-consolidate` step 5; `migration-coverage.sh` exit 0 (18 entries); the procedure is host-executed prose, so no test drives its steps
- AC4 — met: Re-read step 1 (six present-state signals, 'If none is present, exit silently') and the convergence rule, unchanged in the window; the registry marker also skips it; read, not driven
- AC11 — met: Not re-run: the whole-chain fixture drive is last run's; re-read instead that step 8's `d6d44be8` clause agrees with step 4's pin rewrite and with `ductus-procedure.md` §Pre-run Migrations; the step 8 pin-follow, step 10, step 9's converge branch and the manifest .gitignore rewrite were never exercised
- AC5 — met: Re-ran: `framework/bootstrap/govern.md` is 450 bytes and `scripts/audit/transitional-bootstrap-parity.sh` exit 0; the ductus-rename Notes still state the stub and the installer line; the old bootstrap's `# govern` post-write check is last run's `git show gvrn-v0.27.2` read
- AC6 — met: Re-ran locally: `git tag -l 'gvrn-v*'` = 47; no window commit touches a tag or `runtime/CHANGELOG.md`; `gh release list`, the asset dates and the CHANGELOG diff were not re-run (network or unread), so last run's note stands for them
- AC12 — met: External source not re-fetched (no outside service): the spec's `17fe4531` text (max_version 0.27.3, 49 versions, none yanked, 2026-12-02) matches last run's crates.io API note; the criterion's claim is unchanged
- AC13 — met: Re-ran: `git tag -l` gives gvrn-v0.27.2 then ductus-v0.28.0, v0.28.1 ... v0.66.0 and `scripts/audit/version-agreement.sh` exit 0 (pin 0.66.0, `runtime/Cargo.toml`, newest changelog heading); crates.io side not re-fetched
- AC7 — met: Re-ran: installer-registry-parity, installer-command-parity, runtime-probe-parity, host-namespace-parity (namespace "ductus"), transitional-bootstrap-parity, migration-coverage, introducing-drift, version-agreement, audit-family-parity (39/39/39), sweep-target-manifest-parity and rename-sweep-residue all exit 0; run-all.sh as a whole was not re-run; the window changes no script and disables no family
- AC8 — met: Not re-run: `git diff a994ebb4 HEAD` names no file under `runtime/`, `.github/`, `scripts/`, `framework/bootstrap/` or `README.md`, so the evidence stands: CI runtime run 46935470260 on 28450b80, the last commit touching `runtime/`, = success, as are generators runs 46935470271 (28450b80) and 46939860126 (5107536a), plus the generator clean-tree and golden-bless evidence
- AC9 — met: Re-ran: README.md has no `govern`, `gvrn` or `/gov:` match under the strict pattern (its 'governed' and 'governance' hits are English words and a user-chosen directory name); the window changes neither README.md nor the bootstrap, so last run's line citations stand
- AC10 — met: Re-read the spec's §What the name touches: the maintainer checklist table (local checkout directory, `git remote`, per-project agent memory slug, aliases/editors/worktrees) is intact after `17fe4531`, now citing `ls ~/.claude/projects/` (path-slug directories seen); the constitution §drift-prevention bullet and the AGENTS.md pointer are present
- AC14 — met: Re-ran: stub is 450 bytes, `transitional-bootstrap-parity.sh` exit 0, and `scripts/tests/test-transitional-bootstrap-parity.sh` passes all cases including 'a README.md with no installer line fails'; the AC text is unchanged in the window

## Observations

- convention — ductus-rename step 8 said the update pass rewrites the renamed hook's contents, false for a pinned hook once 28450b80 re-pointed its pin; the re-point was the agent's design choice, which the owner kept — `framework/migrations/ductus-rename.md` — **fixed**
- other — a pinned hook still naming the pre-042 root generator paths, on an adopter already past 0.22.0, is warned of by neither step 5 that ductus-rename step 8 cites — `framework/migrations/ductus-rename.md` — **waived**: govern-dir-consolidate's step 5 warned that adopter of the root paths when it crossed 0.22.0, no adopter is shown to have kept such a body since, and widening ductus-rename's step 5 to root paths is a design choice no shown case asks for (decided by the rule)
- convention — three Resolved Questions pointers ran the wrong way: the binary name is resolved below the tag-scheme and MCP-key answers, and the command namespace above the binary answer — `specs/049-rename-govern-to-ductus/spec.md` — **fixed** (decided by the rule)
- convention — the ductus-rename registry summary, which the consent prompt shows, omitted the constitution references its procedure re-points, and its target_paths omitted .githooks/pre-commit, which step 8 edits — `framework/migrations.toml` — **fixed** (decided by the rule)
- other — in the AC11 exercise label-criteria created .ductus/locks/ in a pre-042 tree before any config existed under .ductus/ — **waived**: tier resolution tests each config and session file path, never the directory (runtime/src/schema/paths.rs active_path, exists() on each CONFIG_CHAIN entry), so a .ductus/ holding only locks/ leaves .govern/config.toml active, as the exercise showed (decided by the rule)
- other — after Pre-run Migrations alone, the AC11 fixture's .gitignore still ignored only the legacy root session file, so .ductus/session.toml was not ignored — **waived**: framework/bootstrap/ductus.md runs step 5's merge-managed-block on .gitignore after step 3a's migrations, rewriting the block from framework/templates/project/gitignore, which ignores /.ductus/session.toml; the exercise drove the migrations alone, so that merge did not run (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

*None.*

## Unexamined governance

*None.*

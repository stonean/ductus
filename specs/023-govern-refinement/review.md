---
spec: 023-govern-refinement
last-run: 2026-12-16T12:51:17Z
reviewed-against: 308873861b5d147f4fd144635efcf93ca4e88bbb
diff-base: d2e834fe358fdd068075723cb25f96e71b5f5bcf
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 18
scope: 26
unread:
  - runtime/CHANGELOG.md
  - .ductus/reference/audit.md
  - framework/bootstrap/configure/claude.md
  - framework/commands/amend.md
  - framework/commands/groom.md
  - runtime/src/primitives/append_task.rs
  - runtime/tests/mcp.rs
  - scripts/audit/permission-entry-shape.sh
excluded: 948
contract-breaks: 0
skipped-passes: []
fix-rounds: 2
re-reads: 2
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  scenarios/configure-dedup-permissions.md: bf3690f13886de1650ad52685c636082dbb34e89028f6f81a674e6206d843a41
  scenarios/configure-inert-write-path-entries.md: c0a7e299775f949be1e72583a8f007f06c7056d17025cf8ac2a1467613525569
  scenarios/configure-permission-pattern-safety.md: 086fff5b06e285711369255942d6af015eca4999d53d61f04d2fe04e832b8ea1
  scenarios/configure-retires-formerly-canonical-entries.md: 511c5de231b2ee36c9fb50ecbc31ce377052010159127bae49b447b1ab3eb85d
  scenarios/extend-existing-scenario-task.md: 70df3af27fc39ca140538dbe470a13112dc0ca007913b4f07bb2baf9dbb617e6
  scenarios/living-specs.md: 98b6e48debd052d80f44e57c9216cd2cf68bc07662f58586daed2fb4ac61fc33
criteria-judged: 36
criteria-met: 36
criteria-verdicts:
  - label: AC1
    digest: 730fe028a9ef3c4205a22daefcd556a51d8ce34b28dc5c4d9c47fe8b7e82bd77
  - label: AC2
    digest: 6e981a249e6b7d567712084a6504019f55c88a6e9514b6024cf9fb3f00324e09
  - label: AC3
    digest: 03eac33f0258b90172d413b22786f7d1f0c02ed786b9552661fd56c6082a65d0
  - label: AC4
    digest: dd7f1ba3c96131e18bc9b846440462c2a4cff72bf5b2e2f31ee6b8d5c7f01132
  - label: AC5
    digest: 83b45f2e9e5b467d88b07eeae55aee38864561c606b1eace94cd2f8e42e9b8bf
  - label: AC6
    digest: ac812f9671cc3e5276ce3ff09e2ae479f6c0887dae0f34f7df57eb72a17be568
  - label: AC7
    digest: e1526231050667998b03085199879f507e3233e185a322ddf0afed54068809c1
  - label: AC8
    digest: c1a37effd0a4a0640f40ad7279617d849d6fddb5ebca8c8cb6cf8eff4b55d2b1
  - label: AC9
    digest: 31e325841b139e6fd4f9e3fba0985368549083301e5ca6c52ecb3ad5bda413be
  - label: AC10
    digest: 0884d218724824d41e0dd1aa6bd1b44ebe0cfbdf4a6432d22aa6f1d610087cab
  - label: AC12
    digest: 7b67626f9b900b45f45aaf7d0ba8a46bc87db139f8f8dcb3e6ae3296b8d8f9b5
  - label: AC14
    digest: db4c7836edb0d2c2528c8ab6d5dc686aaa5fdac21e7d6f67a0b9ba409ab695d4
  - label: AC16
    digest: cce0c7c5ec0fdf481b5e8316729faac1a3259076d1ea2fcc1fc4eb1d5075e13a
  - label: AC17
    digest: 6b6973cf25145410e074a777bac364bbaa3f1464ffb7d3ddea8af1789ce69f44
  - label: AC18
    digest: 448428e1b0f0cb21b8794c4cd9443629a34ffaee39deb337c3cfc535070c5a70
  - label: AC19
    digest: 422a71f527e188895b7e66749d84cf0b9caf0d97aa640fe277ad568d913200fa
  - label: AC20
    digest: 0b2f2b7ea07342447448429d3467155d9e798e4c443560944d6ceca6a3a38fe8
  - label: AC21
    digest: 55eaba6157399830658562fd032732d4513e2bccd3ee14e9cc50278fd5921cff
  - label: AC22
    digest: dd70dd74f8e8cfa19c371022bc19fcf06941c71305282570b699c36f3c9eae3f
  - label: AC23
    digest: 600f88d1ab5f48c1a518ddc39ebb0ecca8165a27162635bf0b9778430382a8eb
  - label: AC24
    digest: 450613575ded74ae14cc2c9a793bb49a2f6077aaee7e97ee94a3617245b41cbd
  - label: AC25
    digest: 4193bee69a5bac0bbe769ba40afd422dc3f42ccf7d88e1b56ae100c76d0dfc25
  - label: AC26
    digest: 316baa8bbea5e024a54ca1dc385dbfdcf212792d0afb7582e12269d4504a5cbb
  - label: AC28
    digest: ebd6a0d2d1b7e6225aa8dbbc975b46746267539bf72325635b72d9d7f32cd987
  - label: AC29
    digest: 3e6ce4157037df75ce262dbf807e0842f18d744ce5e4b1d3487a80933f82240b
  - label: AC30
    digest: 2598b36ce1eb0269cabeafc55e57627e2ab3cf48b9efb2335ef675216d10c6d0
  - label: AC31
    digest: 1614010093e014c0cadb591025f76e34e4eec49519f5d3cbd17d585678c1f128
  - label: AC32
    digest: 72b6ae64e86ea1e3521b3ddcb384bb343e0f7ad5464d9db9016903a6b8d8a632
  - label: AC33
    digest: 8358b3fc33c8668e00b3b0fdbc5419cead52c53fbba1025acdd002e991b39262
  - label: AC34
    digest: efc83fec5f0d51b252dbb5c0d23ec311956dbe2da99ead620b404626e81a1bd6
  - label: AC35
    digest: 3bf0100f5b4df8a883a0ca85e102ad7e2bc6a423fa12ed383556e2da8f1b7e01
  - label: AC36
    digest: 19c3f7862d37dea4ce209b53674dbd7057b4a155524131727884b83f759a6e1c
  - label: AC37
    digest: 6687547e795b21ec575729acc492d336243ae526f4b71a9d380fbec7ad21e39d
  - label: AC38
    digest: 70ee0adba2e6eb0779d086e84e38fca9cb106a758fa0646687b1c57569009050
  - label: AC39
    digest: 5ad23f16411257eaedf39dc9d972217cbb7fffe41243446225ec57b16c4f5e78
  - label: AC40
    digest: 4803eebd5d1f8d12c19217bb446e08e43146c9705c177f2253de1c9dddb654c1
blocking: false
dispositions:
  fixed: 24
  deferred: 0
  waived: 1
  undispositioned: 0
decisions:
  - key: "convention: 016's AC8 names its spec, template and validate changes by the command's old name — `specs/016-cross-cutting-rules/spec.md`"
    outcome: waived
    reason: the phrase records the changes 016 made under the command's name at the time, outside AC21's four-form claim, and editing the criterion would reopen 016 for one token
    decided-at: 2026-11-22T04:14:13Z
    decided-by: rule
  - key: "convention: the Context sections of the dedup, inert-write, retires and pattern-safety scenarios state their problem in the present tense as it stood when each was written — `specs/023-govern-refinement/scenarios/configure-dedup-permissions.md`"
    outcome: waived
    reason: a scenario's Context is the problem it was written against; each Behavior, its superseded annotations and the criteria state the current shape
    decided-at: 2026-11-22T04:14:13Z
    decided-by: rule
  - key: "convention: Permission Setup's closing rationale against a prompt on every bootstrap stands beside the Windows configured binary's per-run digest prompt — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: "the agent's recommendation, adopted by the operator, 2026-11-21: that prompt over a trailing wildcard or no entry, and the same paragraph states it"
    decided-at: 2026-11-22T04:14:13Z
    decided-by: rule
  - key: "other: the pinned certutil -hashfile .ductus/bin/ductus.exe SHA256, a Git Bash relative path, is unmeasured on Windows, where the measurement harness passes a cygpath -w path — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the procedure passed Git Bash paths to certutil before this change too, and no Windows runner exists since 048's AC25 (owner, 2026-11-19)
    decided-at: 2026-11-22T04:14:13Z
    decided-by: rule
  - key: "other: Family 29's seed parse is a third copy of the Agent Registry row read that Families 32c and 14 also carry — `scripts/audit/permission-wildcard-position.sh`"
    outcome: waived
    reason: each family is a standalone script by the audit contract and lib.sh holds bash helpers only, so a shared reader is a new surface rather than a mechanical fix; a broken parse reports findings, never a pass
    decided-at: 2026-11-22T04:14:13Z
    decided-by: rule
---

# Review — 023-govern-refinement

## Summary

Five passes over the scope step 1 resolved for the window d2e834fe..308873861, against the five rule files review loads, each read whole, with AGENTS.md. Parts P1 and P2 read 17 entries at c38cf18e7, none changed since, among them specs/023-govern-refinement/review.md, which this record's own scope leaves out; P3 read runtime/src/interpreter/mod.rs, runtime/src/interpreter/stops.rs and specs/023-govern-refinement/tasks.md whole at 308873861. Of the record's 26 scope entries, 18 are examined and 8 unread: runtime/CHANGELOG.md, read at its [Unreleased] section only by the owner's decision of 2026-12-15, and the seven entries this run's fixes added (.ductus/reference/audit.md, framework/bootstrap/configure/claude.md, framework/commands/amend.md, framework/commands/groom.md, runtime/src/primitives/append_task.rs, runtime/tests/mcp.rs, scripts/audit/permission-entry-shape.sh), which the passes did not read and the fix-round loop re-read as diffs, in two rounds, both clean. The three deleted paths (docs/developing-ductus.md, runtime/src/primitives/classify_spec_edit.rs, runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md) could not be read. No MUST or SHOULD. 25 observations: 24 fixed in the run, and one matched the stored waiver on 016's AC8. Criteria: 36 of 36 met. AC3, AC7, AC8, AC10, AC17, AC18, AC28 and AC36 were corrected by the owner's decisions of 2026-12-16 (AC36's 0.33.0 was never true), AC27 was removed as a restatement of the completion gate's analyze checks, and AC33's real bug, append-task matching a completed task, was fixed with a test that fails without the fix. Outside the scope, fixed as chores: configure/claude.md step 4's release figure, permission-entry-shape.sh's comments, the append-task text in amend.md, groom.md and fold.md, 066's review-scope-union.md, the #rules anchors in 036 and 069, and mutant M4's anchor in scripts/mutation/suffixed-task-number.py, which the slug guard's rewrite moved and which is re-anchored and still killed.

2 fix round(s): 2 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

70 of 973 commits in the window left a path to no spec.

36 of 36 acceptance criteria judged met.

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

- AC1 — met: framework/templates/spec/ holds data-model, plan, research, scenario, spec, tasks only; spec-and-plan.md is absent from the clone at HEAD.
- AC2 — met: framework/constitution.md: grep -i 'lightweight|spec-and-plan' returns no line; no §lightweight-track marker or heading remains.
- AC3 — met: framework/constitution.md: grep for /capture and /elaborate returns none; §brownfield-process step 1, §runtime-boundary principle 2 and §scenario-promotion name /specify, and §spec-lifecycle's back-edges name /amend (the criterion's stale section list dropped in this run)
- AC4 — met: framework/commands/capture.md and .claude/commands/ductus/capture.md are absent; scripts/gen-claude-commands.sh --check exits 0 against the clone's release binary.
- AC5 — met: framework/commands/elaborate.md and .claude/commands/ductus/elaborate.md are absent; gen-claude-commands.sh --check exits 0.
- AC6 — met: framework/commands/specify.md has no qualifying-question step (grep qualif|lightweight|spec-and-plan empty); step 7 create-feature copies spec.md only (runtime/src/primitives/create_feature.rs resolve_template("spec.md"), tests there).
- AC7 — met: framework/commands/amend.md ## Classify the input routes question, scenario and the criterion route spec 000 added; Refine (scenario route) walks the bug decision tree; Record the input's scenario route calls create-scenario then append-task
- AC8 — met: amend.md ## Classify the input lists question, scenario and criterion signals and the Status tiebreaker; the approval gate prints 'Recording as [...]', and `flip` switches route, naming it when more than one remains, and re-enters Refine under it
- AC9 — met: framework/commands/amend.md Purpose and Status mutation summary: question route clarified/planned/in-progress to draft via append-question; scenario route done to in-progress via check-owed-work then set-status.
- AC10 — met: framework/commands/*.md hold no spec.md-then-spec-and-plan.md fallback for a project's own specs; the only mention, analyze.md's Scope Boundaries for step 13, reads a linked service's spec as 030's AC7 and resolve_references.rs SPEC_FILES require
- AC12 — met: framework/bootstrap/configure/claude.md step 2 lists Edit(.ductus/session.toml) then Edit(.ductus/config.toml); merge-permissions --canonical on a fixture wrote both (indexes 3 and 4); the_ceiling_is_configure_claudes_canonical_allow_set passes.
- AC14 — met: claude.md generated:mcp-allow block equals the 79 names of framework/runtime-tools.txt (diff identical); --canonical on a fixture installed 79 mcp__ductus__ entries unconditionally; runtime/tests/mcp.rs (56 tests) passes.
- AC16 — met: scripts/gen-configure-mcp.sh regenerates the block from runtime-tools.txt (--dry-run: in sync), wired in .githooks/pre-commit and generators.yml, and the_ceiling test ties the runtime's canonical set to claude.md.
- AC17 — met: specs/022-deterministic-runtime/scenarios/ask-consolidation.md introduces create-scenario and append-task; it was created by /elaborate in c15a66afc, the route since folded into /amend's scenario route; 022 is done
- AC18 — met: `ductus create-scenario --help` and `append-task --help` exist; both are in framework/runtime-tools.txt and served as MCP tools of the ductus server by runtime/src/mcp/server.rs; cargo test --test mcp passes 56
- AC19 — met: framework/commands/amend.md Record the input, scenario route steps 1 and 2 invoke create-scenario and append-task.
- AC20 — met: framework/commands/validate.md is absent, framework/commands/analyze.md exists with '# Analyze' as its H1.
- AC21 — met: grep of /validate, :validate and validate.md over framework, scripts, .github, docs, README.md, AGENTS.md and specs finds only scripts/audit/introducing-drift.sh's catalog, 023's own files, specs/README.md:9's historical-rename sentence and records; no bare-prose 'validate agent' phrasing remains in framework/.
- AC22 — met: scripts/gen-help-tables.sh pipeline_entries names '$CMD_DIR/analyze.md'; the script's dry-run reports 'No changes (16 command(s) in sync)'.
- AC23 — met: specs/README.md has no 'Past Renames' heading (headings: Design Decisions, Future Considerations, Conventions); line 9 says renames are recorded in git history.
- AC24 — met: framework/commands/analyze.md frontmatter description opens exactly 'Audit artifacts against each other — spec, plan, tasks, scenarios, frontmatter, dependencies, rule IDs.'
- AC25 — met: framework/commands/review.md line 2 matches the required description byte for byte (grep -c of the full line returns 1).
- AC26 — met: analyze.md's description begins 'Audit artifacts' and review.md's 'Audit code'; both render that way in framework/commands/help.md lines 53-54.
- AC28 — met: the /capture, /elaborate and lightweight-track mentions left under framework/, specs/ and docs/ are records of the change (specs/README.md's rename line; 000, 001, 014, 026, 027, 067 and 022's ask-consolidation); 066's review-scope-union.md current-usage clause dropped in this run; gen-help-tables.sh reports 16 commands in sync
- AC29 — met: framework/constitution.md ### Brownfield Process keeps 'Capture → incremental growth → promotion', step 1 reads '/specify ... sparse acceptance criteria are expected and valid for brownfield use', and resolve-anchor resolves §brownfield-process from specify.md.
- AC30 — met: framework/commands/target.md row 'done | any | complete for what it specifies; run /{project}:amend to record new work' and framework/commands/status.md row 'done | done (spec is complete)'; neither names /elaborate.
- AC31 — met: scripts/lint-tool-coverage.sh and scripts/lint-procedure-parseability.sh exit 0 after this run's edits; `ductus parse --check` exits 0 on specify.md, and amend.md is legacy prose allowlisted in runtime/legacy-prose-commands.txt
- AC32 — met: runtime.yml run 49686294173 on 308873861, the reviewed head, concluded success, as did framework-checks 49686294078 and generators 49686294456
- AC33 — met: amend.md's reconcile pass appends with append-task and the slug; append_task.rs pending_task_referencing_scenario matches only a pending task, so a scenario whose only tasks are complete gets one; test a_completed_task_for_the_scenario_does_not_stop_a_new_one fails with the pending check removed
- AC34 — met: claude.md step 2 holds no Write(...) entry (the audit script's 28 allow and deny entries checked), keeps Edit and Write under File operations and both Edit(.ductus/...) entries, and its rationale paragraph names both removed Write entries; .claude/commands/ductus/configure.md is in sync.
- AC35 — met: scripts/audit/permission-entry-shape.sh: a Write(...) bullet planted in the allow and in the deny section of the clone's claude.md each produced a finding; the clean tree passes; bare Edit/Write bullets and the rationale prose are not matched; an empty extraction emits a finding.
- AC36 — met: claude.md step 4 groups the seven git -C entries, dropped in ductus 0.32.0 (ductus-v0.31.0 lists them, ductus-v0.32.0 does not), and the two Write entries with their reasons and the migration-registry rationale; RETIRED_ALLOW in merge_permissions.rs holds them; the_retired_set_is_configure_claudes_step_4 passes
- AC37 — met: merge_permissions.rs: revoke is allow-side only (merge_array's deny call has none), runs before dedup, validate_revoke_disjoint raises ConflictingRevoke before the file is read; a fixture with a doubled retired entry gave allow-revoked 10, allow-deduped 0, and --allow a --allow b --revoke b --revoke a was refused naming 'a, b' with the file untouched.
- AC38 — met: merge-permissions --canonical on a fixture with the nine retired entries removed all nine (revoked list names each), a second run returned unchanged with the same mtime, the near-miss git -C ~/mine status *, the deny git -C* rm *, ask and the other top-level key survived, and a malformed file errored and stayed byte-identical; claude.md step 7 reports each removal.
- AC39 — met: scripts/audit/permission-entry-shape.sh 32b: a retired entry planted in the canonical allow set was reported; an absent retired section is skipped in 32b with a 'no overlap was examined' summary (32c separately flags the missing list); a section with zero bullets is a finding.
- AC40 — met: specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md Behavior says /ductus:configure retires the seven entries through merge-permissions revoke and cites configure-retires-formerly-canonical-entries (AC36-AC38); nothing there contradicts them.

## Observations

- convention: `framework/reference/audit.md` Family 32 still places the canonical allow entries and the prose naming the two removed `Write(...)` entries in `configure/claude.md` "§5", where the file now holds them in step 2 (step 5 is the `additionalDirectories` step), so "Anchored to the bullet form so §5's prose naming both removed entries ... is not reported" points a maintainer at the wrong section; `scripts/audit/permission-entry-shape.sh` says step 2 in one comment and §5 in two others. — `framework/reference/audit.md` — **fixed** (decided by the rule)
- other: `framework/reference/audit.md` Family 37 justifies its design with a live backlog ("A ratchet, not a wall ... 54 pre-existing specs reported as findings would red-line every run", "the part of that exempt set that drains"), while `scripts/audit/analyze-record-baseline.txt` records the backlog drained to 0 on 2026-09-06, so at the committed baseline of 0 any growth is a finding and the family is a wall in practice; the paragraph states the introduction-time state as the present one. — `framework/reference/audit.md` — **fixed** (decided by the rule)
- convention: `framework/commands/specify.md` step 5 drafts the body before `create-feature` (step 7) assigns the number, and step 8 writes the reviewed draft "below the frontmatter" without saying the template's `# {NNN} — {Feature Name}` heading takes the number step 7 returned, so a host following the steps literally can write a spec whose H1 still holds the literal `{NNN}`; the pre-reorder command filled the body after the number was known. — `framework/commands/specify.md` — **fixed** (decided by the rule)
- convention: `runtime/CHANGELOG.md` [Unreleased] omits the `ductus exec specify` stream change of 023 task 27: the walk's steps renumber (gates `step-3` and `step-6` replace `step-3` and `step-9`, `create-feature` moves from step 5 to 7, `label-criteria`, `lint-markdown` and `write-session` to 9, 10 and 11) and the `writeSpecBody` request's legacy context tail now carries the session's earlier `feature` and `path` where it carried `create-feature`'s result (the `specify-basic` golden was re-blessed), while the earlier `exec specify` change (022 task 71) has its own entry. — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- convention: `specs/016-cross-cutting-rules/spec.md` AC8 still reads 'the spec/template/validate changes themselves', naming the command by the name it held before 023 renamed it to `/analyze` — `specs/016-cross-cutting-rules/spec.md` — **waived**: the phrase records the changes 016 made under the command's name at the time, outside AC21's four-form claim, and editing the criterion would reopen 016 for one token (decided by the rule)
- convention: `specs/016-cross-cutting-rules/spec.md` Out of scope and Edge Cases state current-tense claims about the command as 'validate' ('Changing validate's enforcement logic', 'validate's existing reference check ... continues to work', 'Validate's existing unknown-reference check ... flags this as blocking') though it is `/analyze`; the Resolved Questions and the 'Pure-advisory validate' rejected alternative in `specs/013-text-first-artifacts/plan.md` are decision records and keep the old name — `specs/016-cross-cutting-rules/spec.md` — **fixed** (decided by the rule)
- convention: `specs/016-cross-cutting-rules/spec.md` Resolved Questions ('Validate alignment') says the deferred stronger Applicable Rules check is captured in `specs/inbox.md`, which holds no such item, and `framework/commands/analyze.md` step 14 now carries that comparison — `specs/016-cross-cutting-rules/spec.md` — **fixed** (decided by the rule)
- convention: `specs/013-text-first-artifacts/plan.md` Migration logic step 4 lists four per-file summary outcomes, while `framework/bootstrap/ductus-procedure.md` Frontmatter Migration Summary prints six (also `skipped (malformed metadata)` and `skipped (symbolic link leaving the spec root)`) — `specs/013-text-first-artifacts/plan.md` — **fixed** (decided by the rule)
- other: `specs/023-govern-refinement/spec.md` AC36 says the seven `Bash(git -C * <sub> *)` entries were dropped in 0.33.0, but `ductus-v0.31.0` carries them and `ductus-v0.32.0` does not (commit `171474569`, first contained in `ductus-v0.32.0`) — `specs/023-govern-refinement/spec.md` — **fixed**
- convention: `specs/023-govern-refinement/spec.md` AC3 names sections the constitution no longer has as 'known to require sweeping' (a three-cycles subsection, and the intro and Inbox integration of the brownfield process), an enumeration that has drifted from `framework/constitution.md` — `specs/023-govern-refinement/spec.md` — **fixed**
- convention: `specs/023-govern-refinement/spec.md` Motivation links `[§rules](../../framework/constitution.md#rules)`, which resolves to the Grounding section's `### Rules` heading, while the rules tier is the later duplicate heading, `#rules-1` — `specs/023-govern-refinement/spec.md` — **fixed** (decided by the rule)
- convention: `specs/023-govern-refinement/spec.md` AC18 says `create-scenario` and `append-task` are MCP tools 'under the `gov-rt:` namespace', but the server is `ductus` (`mcp__ductus__create-scenario` in `framework/bootstrap/configure/claude.md`) and `framework/runtime-tools.txt` lists bare names — `specs/023-govern-refinement/spec.md` — **fixed**
- convention: `specs/023-govern-refinement/plan.md` MCP allow-list generator maps `gov-rt:<verb>-<noun>` to `mcp__gov-rt__<verb>-<noun>`, and Phase A task 5 and Affected Files append `gov-rt:`-prefixed names to `framework/runtime-tools.txt`, but `scripts/gen-configure-mcp.sh` emits `mcp__ductus__<verb>-<noun>` from bare names — `specs/023-govern-refinement/plan.md` — **fixed** (decided by the rule)
- convention: `specs/023-govern-refinement/plan.md` `/amend` rewrite says the scenario branch calls `set-status` on a `done` spec and that updating the session target has 'no session primitive', but `framework/commands/amend.md` gates the reopen on `check-owed-work` and calls `write-session` — `specs/023-govern-refinement/plan.md` — **fixed** (decided by the rule)
- convention: `specs/023-govern-refinement/spec.md` section 3 and AC8 describe `/amend` as classifying a question or a scenario, with question signals, scenario signals and a status tiebreaker, while `framework/commands/amend.md` also routes a criterion route (spec 000) with its own signals and a `flip` target — `specs/023-govern-refinement/spec.md` — **fixed**
- convention: `specs/023-govern-refinement/plan.md` Description tightening, like section 4 of `specs/023-govern-refinement/spec.md`, gives `/analyze`'s description as ending 'Read-only.', while `framework/commands/analyze.md` carries a longer tail that AC24 leaves to its owner — `specs/023-govern-refinement/plan.md` — **fixed** (decided by the rule)
- convention: `specs/023-govern-refinement/plan.md` cites task numbers its task list no longer holds (tasks 12 and 13 in the rename paragraph, Phase B task 14 in the `framework/bootstrap/ductus.md` Affected Files row) and line numbers in that row, which the grounding rule bars from a plan — `specs/023-govern-refinement/plan.md` — **fixed** (decided by the rule)
- convention: `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md` Behavior says `govern.md`'s copy of the seed is held to the registry's by Family 21, but `framework/bootstrap/govern.md` is now a 450-byte stub and Family 21 checks the stub's size, heading and installer line — `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md` — **fixed** (decided by the rule)
- convention: `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md` Behavior points at `framework/bootstrap/configure/claude.md` section 5 for the canonical allow set (and the pattern-safety scenario at sections 5 to 6), but that file holds the set in step 2 and step 5 is the `additionalDirectories` check — `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md` — **fixed** (decided by the rule)
- convention: `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md` Context cites `framework/bootstrap/ductus.md` Does Not Do and Post-Scaffolding Output, headings that live in `framework/bootstrap/ductus-procedure.md` (as 'What This Command Does NOT Do'), and 'Task 21', a task `specs/023-govern-refinement/tasks.md` no longer holds — `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md` — **fixed** (decided by the rule)
- convention: `specs/023-govern-refinement/scenarios/living-specs.md` Edge Cases say 023's AC #21 cites the 'frozen archaeology' exception, but `specs/023-govern-refinement/spec.md` AC21 now says 'now uniformly live per the `living-specs` follow-on scenario' — `specs/023-govern-refinement/scenarios/living-specs.md` — **fixed** (decided by the rule)
- other: `specs/023-govern-refinement/spec.md` section 1 says 'no command reads' `spec-and-plan.md`, but `framework/commands/analyze.md` Scope Boundaries has step 13 read a registered service's linked 'spec.md or spec-and-plan.md', added in the window by `eaa6b3f85`; whether that falls under AC10 (the target spec's detection fallback) is the criteria judgment, and section 1's claim is over-broad either way — `specs/023-govern-refinement/spec.md` — **fixed**
- convention: the test `a_specify_walk_lints_the_spec_file_alone` labels its synthetic `lint-markdown` step 8, the number `/specify`'s lint step had before task 27's renumbering. `framework/commands/specify.md` now has that step at 10 (its step 8 is the host's write of the reviewed draft). Task 29 renumbered the sibling test `a_specify_walk_lints_the_spec_its_create_feature_step_created` to 7 and 10 but left this one, so task 29's done-when, that every site names /specify's current step numbers, does not hold for it. — `runtime/src/interpreter/mod.rs` — **fixed** (decided by the rule)
- convention: task 29's checked done-when in `specs/023-govern-refinement/tasks.md` says a search for `specify`'s old step 5 and 8 across the live-artifact set "finds none", but the commit that ticked it (308873861) records that such hits remain, as records of an earlier numbering, and states them only in its message. The checked text carries no qualification (spec 054's incident account, 022's checked task 71, 080's research measurement, the review records) and does not name the one live code site the search still reaches (the `a_specify_walk_lints_the_spec_file_alone` step label in `runtime/src/interpreter/mod.rs`), so the checked task does not state what was done. — `specs/023-govern-refinement/tasks.md` — **fixed** (decided by the rule)
- convention: `specs/023-govern-refinement/plan.md`'s Affected Files names `framework/templates/project/project-readme.md`, a template no longer in `framework/templates/project/`, so the row points at a file that does not resolve — `specs/023-govern-refinement/plan.md` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/consolidate.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/groom.md`
- `.claude/commands/ductus/help.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/log.md`
- `.claude/commands/ductus/plan.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/specify.md`
- `.claude/commands/ductus/status.md`
- `.claude/commands/ductus/target.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/groom.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/plan.md`
- `.ductus/reference/prune.md`
- `.ductus/reference/review.md`
- `.gitattributes`
- `.githooks/pre-commit`
- `.githooks/pre-push`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-configure.md`
- `.pi/prompts/ductus-consolidate.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-groom.md`
- `.pi/prompts/ductus-help.md`
- `.pi/prompts/ductus-implement.md`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-log.md`
- `.pi/prompts/ductus-plan.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-specify.md`
- `.pi/prompts/ductus-status.md`
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `README.md`
- `docs/analyze.md`
- `docs/configuration.md`
- `docs/cross-service-references.md`
- `docs/rules.md`
- `docs/runtime.md`
- `docs/slash-commands.md`
- `framework/bootstrap/configure/pi.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/ductus.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/bootstrap/hooks/ductus-pre-push`
- `framework/bootstrap/hooks/pre-push`
- `framework/commands/analyze.md`
- `framework/commands/clarify.md`
- `framework/commands/consolidate.md`
- `framework/commands/fold.md`
- `framework/commands/help.md`
- `framework/commands/implement.md`
- `framework/commands/link.md`
- `framework/commands/log.md`
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/status.md`
- `framework/commands/target.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/audit-record-relocate.md`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/migrations/project-review-record.md`
- `framework/migrations/report-project-file-links-into-docs.md`
- `framework/migrations/section-digest-backfill.md`
- `framework/reference/analyze.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/groom.md`
- `framework/reference/implement.md`
- `framework/reference/plan.md`
- `framework/reference/prune.md`
- `framework/reference/review.md`
- `framework/rules/accessibility-frontend.md`
- `framework/rules/observability-backend.md`
- `framework/rules/performance-backend.md`
- `framework/rules/quality-cross.md`
- `framework/rules/security-backend.md`
- `framework/rules/security-frontend.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `framework/templates/spec/spec.md`
- `install.sh`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/README.md`
- `runtime/legacy-prose-commands.txt`
- `runtime/rust-toolchain.toml`
- `runtime/src/host.rs`
- `runtime/src/interpreter/analyze_tally.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/main.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/analyze_subjects.rs`
- `runtime/src/primitives/append_inbox.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifact_size.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unfolded_specs.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/code_rule.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/commit_tag.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/create_feature.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/departures.rs`
- `runtime/src/primitives/derive_dependencies.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/derive_routing_candidates.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/gate_confirm.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/installed_paths.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/label_criteria.rs`
- `runtime/src/primitives/line_citations.rs`
- `runtime/src/primitives/lint_markdown.rs`
- `runtime/src/primitives/mark_criterion.rs`
- `runtime/src/primitives/mark_task.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
- `runtime/src/primitives/merge_managed_block.rs`
- `runtime/src/primitives/merge_status_hook.rs`
- `runtime/src/primitives/mod.rs`
- `runtime/src/primitives/owed_work.rs`
- `runtime/src/primitives/pipeline_view.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/process_waivers.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/prune_plan.rs`
- `runtime/src/primitives/prune_project.rs`
- `runtime/src/primitives/prune_project/moves.rs`
- `runtime/src/primitives/prune_review.rs`
- `runtime/src/primitives/prune_tasks.rs`
- `runtime/src/primitives/read_deprecation_labels.rs`
- `runtime/src/primitives/read_re_read.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/relocate_audit_records.rs`
- `runtime/src/primitives/remove_inbox_item.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_feature.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/review_subject.rs`
- `runtime/src/primitives/rewrite_decision.rs`
- `runtime/src/primitives/rewrite_spec_links.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/set_status.rs`
- `runtime/src/primitives/shipped_rule_ids.txt`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/start_fix_rounds.rs`
- `runtime/src/primitives/validate_frontmatter.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/primitives/write_review/seed.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/descriptions.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/primitives.rs`
- `runtime/src/schema/protocol.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/check_audit_records_cli.rs`
- `runtime/tests/check_unreviewed_code_cli.rs`
- `runtime/tests/commit_kinds_hook.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/config_unknown_keys.rs`
- `runtime/tests/consolidate_hook.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/cross_service.rs`
- `runtime/tests/derive_references_golden.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/fixtures/cross-service-basic/checkouts/api/specs/003-user/scenarios/edge.md`
- `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md`
- `runtime/tests/fixtures/implement-basic/.govern.session.toml`
- `runtime/tests/fixtures/implement-basic/stdin.jsonl`
- `runtime/tests/fixtures/plan-basic/.govern.session.toml`
- `runtime/tests/fixtures/review-basic/specs/007-review/plan.md`
- `runtime/tests/fixtures/review-basic/specs/007-review/spec.md`
- `runtime/tests/fixtures/specify-basic/.govern.session.toml`
- `runtime/tests/golden/cross-service-targets.jsonl`
- `runtime/tests/golden/derive-generators/refs-branch-refs.md`
- `runtime/tests/golden/derive-generators/refs-directory-link.md`
- `runtime/tests/golden/derive-generators/refs-mistyped-file.md`
- `runtime/tests/golden/derive-generators/refs-no-feature-dir.md`
- `runtime/tests/golden/derive-generators/refs-scenario-link.md`
- `runtime/tests/golden/derive-generators/refs-unreachable-anchored-only.md`
- `runtime/tests/golden/derive-generators/refs-wrong-root-harvested.md`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/plan-basic.jsonl`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/groom_command.rs`
- `runtime/tests/index_file_env_startup.rs`
- `runtime/tests/measure_reopenings.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/merge_status_hook.rs`
- `runtime/tests/mixed_corpus.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/size_hook.rs`
- `runtime/tests/walker.rs`
- `scripts/analyze/analyze_lib.py`
- `scripts/analyze/briefs.py`
- `scripts/analyze/check.py`
- `scripts/analyze/combine.py`
- `scripts/analyze/detect.py`
- `scripts/analyze/record.py`
- `scripts/analyze/scenario-brief.md`
- `scripts/analyze/split.py`
- `scripts/analyze/step15-brief.md`
- `scripts/audit/README.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/archive-contents.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/command-flag-hint-parity.sh`
- `scripts/audit/cross-doc-consistency.sh`
- `scripts/audit/done-spec-criteria.sh`
- `scripts/audit/lib.sh`
- `scripts/audit/migration-coverage.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/primitive-promotion-candidates.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/rename-sweep-residue.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/ssot-invariants.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/sweep-target-manifest-parity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-release-tag.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/gen-claude-commands.sh`
- `scripts/gen-configure-mcp.sh`
- `scripts/gen-help-tables.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/lint-rule-ids.sh`
- `scripts/lint-tool-coverage.sh`
- `scripts/measure-command-cost.py`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
- `scripts/mutation/checked-task-prose-079.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/compare-and-set-041.py`
- `scripts/mutation/compare-and-set-066.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/containment-and-bounds-067.py`
- `scripts/mutation/corpus-walk-visits-once-022.py`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/criterion-ticks-outside-the-digest.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departure-waivers.py`
- `scripts/mutation/departures-bounded.py`
- `scripts/mutation/departures.py`
- `scripts/mutation/destination-checks.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/dotted-sequential-names-051.py`
- `scripts/mutation/exec-arguments.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-fold-write-spec-body-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/exec-requests-bounded.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/freshness-results-have-a-bounded-size.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/gitignore-layer-named-022.py`
- `scripts/mutation/line-citation-strip-066.py`
- `scripts/mutation/line-number-citations-067.py`
- `scripts/mutation/loop-inputs-screened.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/moved-scope-066.py`
- `scripts/mutation/never-owed-084.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/outward-link-reads-067.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owed-work-084.py`
- `scripts/mutation/owner-reviews-067-checks.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/pending-commit-index-018.py`
- `scripts/mutation/plan-edit-takes-no-back-edge.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/quoted-heading-forms-067.py`
- `scripts/mutation/real-bug-definition-079.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/render-help.py`
- `scripts/mutation/reopen-measure.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-022-task-46.py`
- `scripts/mutation/review-022-task-48.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-read-credit.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rewrite-decision-079.py`
- `scripts/mutation/routing-path-claims.py`
- `scripts/mutation/routing-status-and-slugs-022.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/rule-headings-fences-008.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scenario-listing-drops-022.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/session-file-containment.py`
- `scripts/mutation/site-anchors-020.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-count-084.py`
- `scripts/mutation/status-view-fit-022.py`
- `scripts/mutation/status-view-identity.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/stored-waiver-fixes-079-a.py`
- `scripts/mutation/stored-waiver-fixes-079-b.py`
- `scripts/mutation/stored-waiver-fixes-079-c.py`
- `scripts/mutation/suffixed-task-number.py`
- `scripts/mutation/tool-loading.py`
- `scripts/mutation/undecodable-attribution-083.py`
- `scripts/mutation/undecodable-feature-dirs-022.py`
- `scripts/mutation/undecodable-tracked-paths-022.py`
- `scripts/mutation/undecodable-untracked-specs-022.py`
- `scripts/mutation/unlistable-spec-root-022.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/unreviewed-code-084.py`
- `scripts/mutation/waiver-notices-flatten.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/mutation/writecode-no-incomplete-task-022.py`
- `scripts/stale-literals.sh`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-anchor-and-label-families.sh`
- `scripts/tests/test-archive-contents.sh`
- `scripts/tests/test-audit-family-cases.sh`
- `scripts/tests/test-audit-path-containment.sh`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-check-release-tag.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-departure-attribution.sh`
- `scripts/tests/test-deprecation-removal.sh`
- `scripts/tests/test-done-spec-owed-work.sh`
- `scripts/tests/test-gen-claude-commands.sh`
- `scripts/tests/test-gen-configure-mcp.sh`
- `scripts/tests/test-gen-help-tables.sh`
- `scripts/tests/test-install.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-lint-rule-ids.sh`
- `scripts/tests/test-migration-coverage.sh`
- `scripts/tests/test-mutation-run.py`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-run-workflow-steps.sh`
- `scripts/tests/test-stale-literals.sh`
- `scripts/tests/test-transitional-bootstrap-parity.sh`
- `specs/000-slash-commands/analysis.md`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/a-done-stop-says-the-request-is-not-built.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/implement-stops-below-planned.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/scenarios/target-clear-flag.md`
- `specs/000-slash-commands/spec.md`
- `specs/000-slash-commands/tasks.md`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/review.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/002-project-scaffolding/tasks.md`
- `specs/003-bootstrap-automation/analysis.md`
- `specs/003-bootstrap-automation/plan.md`
- `specs/003-bootstrap-automation/review.md`
- `specs/003-bootstrap-automation/scenarios/a-language-with-no-template-of-its-name.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/spec.md`
- `specs/007-govern-workflow/tasks.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/data-model.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-cache-partition-is-purged-when-the-session-ends.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/a-throwaway-credential-owes-no-revocation-path.md`
- `specs/008-security-rules/scenarios/an-absent-origin-on-a-cookie-connection-is-flagged.md`
- `specs/008-security-rules/scenarios/be-deps-005-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/independent-review-findings-await-the-owner.md`
- `specs/008-security-rules/scenarios/rules-are-as-short-as-their-required-content.md`
- `specs/008-security-rules/scenarios/security-rules-flag-what-their-sources-support.md`
- `specs/008-security-rules/scenarios/the-tag-check-reads-every-entry-above-the-newest-version.md`
- `specs/008-security-rules/scenarios/x-frame-options-carries-one-strength.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/review.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/review.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/analysis.md`
- `specs/011-brownfield-process/plan.md`
- `specs/011-brownfield-process/review.md`
- `specs/011-brownfield-process/spec.md`
- `specs/011-brownfield-process/tasks.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/scenarios/settings-template-bash-allowlist.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/012-multi-agent-govern/tasks.md`
- `specs/013-text-first-artifacts/scenarios/criterion-identifiers.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/analysis.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/014-reclarify-backedge/tasks.md`
- `specs/015-tarball-fetch/analysis.md`
- `specs/015-tarball-fetch/plan.md`
- `specs/015-tarball-fetch/review.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/016-cross-cutting-rules/plan.md`
- `specs/016-cross-cutting-rules/review.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/data-model.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/analysis.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/review.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/018-adopter-owned-pre-commit/tasks.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
- `specs/019-config-decisions/tasks.md`
- `specs/020-code-review/analysis.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/plan.md`
- `specs/020-code-review/review.md`
- `specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md`
- `specs/020-code-review/scenarios/waiver-expiry.md`
- `specs/020-code-review/scenarios/waiver-file-lists.md`
- `specs/020-code-review/spec.md`
- `specs/020-code-review/tasks.md`
- `specs/021-runtime-boundary/plan.md`
- `specs/021-runtime-boundary/review.md`
- `specs/021-runtime-boundary/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md`
- `specs/022-deterministic-runtime/scenarios/append-primitive-marker-normalization.md`
- `specs/022-deterministic-runtime/scenarios/apply-manifest-substitution-contract.md`
- `specs/022-deterministic-runtime/scenarios/ask-consolidation.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/constitution-excerpts-as-skill-resources.md`
- `specs/022-deterministic-runtime/scenarios/coverage-expansion-primitives.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/dashboard-primitive.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/extension-request-hygiene.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/groom-command-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
- `specs/022-deterministic-runtime/scenarios/mcp-arg-unknown-field-strictness.md`
- `specs/022-deterministic-runtime/scenarios/parser-nested-list-continuation.md`
- `specs/022-deterministic-runtime/scenarios/parser-walker-conventions.md`
- `specs/022-deterministic-runtime/scenarios/resolve-references-cli-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/routing-ranks-by-claimed-path.md`
- `specs/022-deterministic-runtime/scenarios/runtime-primitive-structural-bugs.md`
- `specs/022-deterministic-runtime/scenarios/runtime-review-019-hardening.md`
- `specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/spec-side-parser-hardening.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/unreadable-scenario-is-reported.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/scenarios/write-session-primitive.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-bundling.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-canonicalize-paths.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/024-rule-loader/plan.md`
- `specs/024-rule-loader/review.md`
- `specs/024-rule-loader/spec.md`
- `specs/025-rule-opt-out/analysis.md`
- `specs/025-rule-opt-out/plan.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/025-rule-opt-out/spec.md`
- `specs/025-rule-opt-out/tasks.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/review.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md`
- `specs/026-framework-self-audit/scenarios/family-23-sweep-target-manifest-parity.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/analysis.md`
- `specs/027-bootstrap-migration-registry/plan.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/027-bootstrap-migration-registry/tasks.md`
- `specs/029-bootstrap-runtime-autowire/plan.md`
- `specs/029-bootstrap-runtime-autowire/review.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/archive-fetch-direct-codeload.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/project-inputs-asked-once.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/runtime-probe-parity-audit.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/state-a-deterministic-path-forcing.md`
- `specs/029-bootstrap-runtime-autowire/spec.md`
- `specs/029-bootstrap-runtime-autowire/tasks.md`
- `specs/030-cross-service-references/analysis.md`
- `specs/030-cross-service-references/data-model.md`
- `specs/030-cross-service-references/plan.md`
- `specs/030-cross-service-references/review.md`
- `specs/030-cross-service-references/scenarios/malformed-and-scenario-links-are-reported.md`
- `specs/030-cross-service-references/scenarios/referenced-service-spec-root.md`
- `specs/030-cross-service-references/scenarios/registration-writes-through-a-primitive.md`
- `specs/030-cross-service-references/scenarios/unreachable-services-keep-their-entries.md`
- `specs/030-cross-service-references/spec.md`
- `specs/030-cross-service-references/tasks.md`
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/033-rule-surface-setting/spec.md`
- `specs/034-performance-backend-rules/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/035-groom-session-target/review.md`
- `specs/035-groom-session-target/scenarios/confirmation-names-reopen.md`
- `specs/035-groom-session-target/scenarios/reopen-done-spec-on-scenario.md`
- `specs/036-quality-cross-rules/analysis.md`
- `specs/036-quality-cross-rules/review.md`
- `specs/036-quality-cross-rules/spec.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/038-concurrency-backend-rules/review.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/tasks.md`
- `specs/039-reliability-backend-rules/plan.md`
- `specs/039-reliability-backend-rules/review.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/tasks.md`
- `specs/040-configurable-specs-dir/analysis.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/040-configurable-specs-dir/scenarios/command-prose-resolves-spec-root.md`
- `specs/040-configurable-specs-dir/spec.md`
- `specs/041-task-pruning/analysis.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/a-plan-edit-does-not-reopen-a-done-spec.md`
- `specs/041-task-pruning/scenarios/a-suffixed-task-number-is-a-task.md`
- `specs/041-task-pruning/scenarios/plan-records-the-design-as-it-stands.md`
- `specs/041-task-pruning/scenarios/prune-all-walks-every-spec.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/scenarios/prune-walks-the-project-files.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/analysis.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/review.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
- `specs/043-workflows-sunset/analysis.md`
- `specs/043-workflows-sunset/plan.md`
- `specs/043-workflows-sunset/review.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/044-relocate-constitution-under-govern-directory/plan.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/plan.md`
- `specs/045-decision-state-drift-detection/review.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/046-scenario-open-question-visibility/tasks.md`
- `specs/047-analyze-findings-durability/plan.md`
- `specs/047-analyze-findings-durability/review.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-record-freshness.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-run-durability.md`
- `specs/047-analyze-findings-durability/spec.md`
- `specs/048-govern-acquired-runtime/analysis.md`
- `specs/048-govern-acquired-runtime/data-model.md`
- `specs/048-govern-acquired-runtime/plan.md`
- `specs/048-govern-acquired-runtime/review.md`
- `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
- `specs/048-govern-acquired-runtime/scenarios/pin-is-readable-when-acquisition-needs-it.md`
- `specs/048-govern-acquired-runtime/scenarios/pointer-follows-the-store.md`
- `specs/048-govern-acquired-runtime/scenarios/release-halves-publish-together.md`
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/049-rename-govern-to-ductus/analysis.md`
- `specs/049-rename-govern-to-ductus/plan.md`
- `specs/049-rename-govern-to-ductus/review.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/049-rename-govern-to-ductus/tasks.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-canonical-source-is-pointed-at-not-copied.md`
- `specs/050-constitution/scenarios/a-decision-is-attributed-to-whoever-made-it.md`
- `specs/050-constitution/scenarios/a-declared-cross-spec-impact-gates-done.md`
- `specs/050-constitution/scenarios/a-hand-off-prompt-carries-the-closing-line.md`
- `specs/050-constitution/scenarios/a-primitive-is-probed-in-a-local-clone.md`
- `specs/050-constitution/scenarios/a-retired-filename-leaves-a-decision-record.md`
- `specs/050-constitution/scenarios/adopter-practices-classified-for-promotion.md`
- `specs/050-constitution/scenarios/artifacts-are-as-short-as-their-required-content.md`
- `specs/050-constitution/scenarios/findings-route-by-scope.md`
- `specs/050-constitution/scenarios/knowledge-routes-by-population-not-by-kind.md`
- `specs/050-constitution/scenarios/reports-end-with-the-remaining-work.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/analysis.md`
- `specs/051-branch-scoped-spec-numbering/data-model.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/review.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/052-spec-supersession-and-consolidation/analysis.md`
- `specs/052-spec-supersession-and-consolidation/review.md`
- `specs/052-spec-supersession-and-consolidation/scenarios/stranded-session-after-removal.md`
- `specs/052-spec-supersession-and-consolidation/tasks.md`
- `specs/054-remove-supersession/plan.md`
- `specs/054-remove-supersession/review.md`
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/data-model.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/review.md`
- `specs/055-shared-constitution/spec.md`
- `specs/055-shared-constitution/tasks.md`
- `specs/056-bootstrap-archive-boundary-split/analysis.md`
- `specs/056-bootstrap-archive-boundary-split/plan.md`
- `specs/056-bootstrap-archive-boundary-split/review.md`
- `specs/056-bootstrap-archive-boundary-split/scenarios/the-walker-places-every-archive-half-section.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/056-bootstrap-archive-boundary-split/tasks.md`
- `specs/057-analyze-artifact-and-record-relocation/analysis.md`
- `specs/057-analyze-artifact-and-record-relocation/data-model.md`
- `specs/057-analyze-artifact-and-record-relocation/plan.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/data-model.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/analysis.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/review.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/059-project-in-a-repository-subdirectory/tasks.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/analysis.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/scenarios/rule-judging-runs-from-repo-scripts.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/review.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/061-updates-track-the-latest-release-tag/tasks.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/review.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/a-plan-trim-does-not-reopen-a-done-spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/analysis.md`
- `specs/064-pi-host-support/plan.md`
- `specs/064-pi-host-support/scenarios/the-bridge-closes-its-server-at-shutdown.md`
- `specs/064-pi-host-support/spec.md`
- `specs/064-pi-host-support/tasks.md`
- `specs/065-configurable-source-repository/plan.md`
- `specs/065-configurable-source-repository/spec.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-commit-after-the-scope-was-resolved-refuses-the-write.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-multi-number-renumber-is-one-rewrite.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-renamed-file-contributes-its-rewrites.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-review-states-what-it-read.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-supplied-summary-carries-the-loops-account.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-write-result-states-what-it-wrote.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/process-decisions-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/process-waivers-file-lists.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-base-includes-the-transition-commit.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-reads-every-cell-path-and-sets-deleted-files-apart.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-union.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-staleness-on-done-specs.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/scope-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-cross-spec-impact-gate.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/review.md`
- `specs/067-analyze-and-audit-checks/scenarios/a-none-list-item-is-no-open-question.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/deprecation-labels-are-read-by-the-runtime.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
- `specs/067-analyze-and-audit-checks/scenarios/frontmatter-severity-tiers-on-both-sides.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-link-grammar-is-the-shared-one.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/review.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/068-api-backend-rules/tasks.md`
- `specs/069-accessibility-frontend-rules/plan.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/tasks.md`
- `specs/070-performance-frontend-rules/analysis.md`
- `specs/070-performance-frontend-rules/review.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/review.md`
- `specs/071-command-reference-split/spec.md`
- `specs/071-command-reference-split/tasks.md`
- `specs/072-governing-documents-stay-within-one-read/plan.md`
- `specs/072-governing-documents-stay-within-one-read/spec.md`
- `specs/073-decided-rule-departures-are-recorded/analysis.md`
- `specs/073-decided-rule-departures-are-recorded/data-model.md`
- `specs/073-decided-rule-departures-are-recorded/plan.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/073-decided-rule-departures-are-recorded/spec.md`
- `specs/073-decided-rule-departures-are-recorded/tasks.md`
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/tasks.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/data-model.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/review.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/077-security-cross-rules/analysis.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/review.md`
- `specs/077-security-cross-rules/scenarios/url-pii-query-only-and-oauth-stricter-than-rfc-9700.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/077-security-cross-rules/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
- `specs/079-review-and-analysis-work-converges/analysis.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/research.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/scenarios/groom-derives-routing-candidates.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/tasks.md`
- `specs/082-rule-assessments-converge-across-runs/data-model.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/082-rule-assessments-converge-across-runs/tasks.md`
- `specs/083-commit-attribution/analysis.md`
- `specs/083-commit-attribution/plan.md`
- `specs/083-commit-attribution/review.md`
- `specs/083-commit-attribution/spec.md`
- `specs/083-commit-attribution/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/review-owed-on-a-done-spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/uncommitted-paths-in-another-specs-directory.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/tasks.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/analysis.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/data-model.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/plan.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/review.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/spec.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/review.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/tasks.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/analysis.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/review.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/088-rule-judgments-cost-only-what-changed/tasks.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/analysis.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/README.md`
- `specs/inbox.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

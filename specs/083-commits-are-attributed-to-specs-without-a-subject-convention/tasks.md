---
next-task: 19
---

# 083 — Commits are attributed to specs without a subject convention Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 11. Attribution reads no message, and the checked box decides a multi-spec commit (AC20)

- [x] Delete `subject_scope_forms`, `scope_token_form` and `CommitClaims::named`; `claims`, `may_claim` and `belongs_to` read directories only, per the plan's "Retiring the message"
- [x] `CommitClaims::marked` for a commit with two or more claimants, its checked lines counted by a helper beside `unchecked_lines` in `runtime/src/primitives/read_tasks.rs`, and `SpecShare::split` reading it, per the plan's "The checked box"
- [x] Rewrite each test that fails once no message is read to assert the directory and box rule, in `runtime/src/primitives/commit_attribution.rs`, `compute_review_scope.rs`, `check_unreviewed_code.rs`, `spec_ownership.rs`, `diff_cross_spec.rs` and `runtime/tests/fix_rounds.rs`
- [x] AC20's fixtures: one commit checking a box of spec 021, changing code and editing the `spec.md` of two `done` specs whose plans list that code, under `x`, `feat(021): x` and `fix(030): x`, gives 021 every path outside those directories and `check-unreviewed-code` reports neither `done` spec; a commit checking a box in each of two specs gives each a path neither plan lists; a code-only commit under `feat(021): x` touching no spec directory gives 021 no path its plan does not list; each proven to fail with its rule removed (`QUAL-TEST-001`), with mutants in `scripts/mutation/scope-attribution.py`
- [x] `HOW_A_COMMIT_IS_CLAIMED`, `COMPUTE_REVIEW_SCOPE` and `CHECK_UNREVIEWED_CODE` name no message, and `runtime/tests/mcp.rs` pins it
- [x] Anchors the change moved in `scripts/mutation/reviews-follow-what-changed.py` and `scripts/mutation/unreviewed-code-084.py`
- [x] `runtime/CHANGELOG.md` unreleased entry, breaking within 0.x

- **Done when**: AC20's fixtures pass and fail without their rules, no code under `runtime/src/primitives/commit_attribution.rs` reads a commit's summary, and the descriptions and the CLI report state attribution without a message.

## 12. A `done` spec a commit only swept keeps its directory (AC21)

- [x] `CommitClaims::done_before`, read from the parent's spec root by `FeatureForm`, and `SpecShare::split`'s rule for a commit no box marks, per the plan's "A commit several directories claim and none marks"
- [x] AC21's fixtures: an open and a `done` spec's directories edited with code the `done` spec's plan lists gives the code to the open spec and `check-unreviewed-code` reports nothing for the `done` one; both `done` gives it to the spec whose plan lists it; a commit setting a spec `done` beside an open spec gives the first spec the code its plan lists; a claimant whose status the parent holds unreadably takes its share; each proven to fail with its rule removed, with mutants in `scripts/mutation/scope-attribution.py`
- [x] The descriptions state the rule
- [x] `runtime/CHANGELOG.md` unreleased entry

- **Done when**: AC21's fixtures pass and fail without their rules, and both descriptions state it.

## 13. AC17 to AC19 hold with no message read

- [x] Fixtures for AC17, AC18 and AC19 that named a spec in a subject are rewritten to commit with a message naming no spec and again with one naming a spec, with the same result
- [x] AC18's fold brings commits its staging spec claimed by its directory only, and the description says so
- [x] A fixture in `runtime/tests/fix_rounds.rs`: a fix committed mid-round under a message naming the spec, touching no spec directory and listed by no plan, leaves the round's re-read and is in the project record's scope, the plan's limitation

- **Done when**: AC17, AC18 and AC19's fixtures pass under any message and fail with their rules removed.

## 14. 083 alone states the rule (AC22)

Blocked on the open question in `spec.md`, a one-spec commit tag as tie-breaker, which `/ductus:clarify` resolves and `/ductus:plan` re-plans: with a tag read again, what 081's AC9 (a subject naming a spec) must become changes, and 079's AC6 points at 083 either way. 081 is `done` since `f7d736ec7`, so agreeing the edit with its session no longer applies. Still ask the operator which way before editing 081, since `/ductus:amend` deletes a criterion only as one a new criterion replaces: replace AC9, AC10 and AC13 with one criterion, which lands unticked, reopens 081 and owes it a review, or correct AC13's text in place, kept ticked, and delete AC9 and AC10 by hand, 081 staying `done` with the changed text judged at its next reopening.

- [ ] 079's AC6 keeps the scope composition and points at 083 for whose change a commit is, and its signpost links back
- [ ] `/ductus:target 081` then `/ductus:amend`: delete AC9 and AC10, and trim AC13 to a review record's `unread` crediting no path
- [ ] Rewrite each reference to 081's AC9 and AC10: the doc comment in `runtime/src/primitives/compute_review_scope.rs`, 084's `spec.md` and `plan.md`, and 081's signpost and references

- **Done when**: no criterion outside 083 states whose change a commit is, and `grep -rn "081's AC9\|081's AC10"` over the live artifacts finds only decision records.

## 15. No current text attributes a commit by its message (AC23)

Blocked on the open question in `spec.md`: with a tag read as a tie-breaker, the sweep keeps text that states the tag, so `/ductus:plan` rewrites this task.

- [ ] Sweep by meaning per the plan's "The sweep": `framework/reference/implement.md` step 8, `framework/reference/review.md` §Window and coverage, `.ductus/docs/agents/developing-ductus.md` §Keeping the runtime current, 079's and 081's Behavior, Edge Cases and plans, 084's plan, and the signposts of 020 and 084
- [ ] `scripts/stale-literals.sh` and a grep for `subject names`, `kind(scope)` and `naming it` over the AC23 set, each remaining hit a record of what was measured or decided

- **Done when**: no file in AC23's set attributes a commit by its message, and each hit the grep keeps is a Motivation, Cost or Resolved Question.

## 16. Measure the switch before it ships

Blocked on the rule the open question in `spec.md` settles: it compares that rule's release build with the build of `138343414`, the parent of task 11's commit. The emulation that question records gives the expected figures.

- [ ] Release builds of the change and of its parent run `compute-review-scope` for each spec below `done` and `check-unreviewed-code` at the change's commit; the commit landing this states, per spec, the paths that moved into or out of its scope and the paths newly owed to the project record
- [ ] `check-unreviewed-code --since` over the 150 first-parent commits to the change's parent, one run of each release build in a scratch clone, timed; the figures go in the commit and the plan's Cost

- **Done when**: the commit records both measurements with their method, and the plan's Cost states the timing.

## 17. Disposition out-of-spec finding: the new attribution owes seven `done` specs a review of 30 code paths

Fixed by a `/ductus:review` of each spec, its record committed, once tasks 13 to 15 land, so 079's and 020's reviews also judge the criteria and signposts task 14 rewords: the agent's recommendation, adopted by the operator, 2026-12-04. That choice was made for these 30 paths of the tree-only rule. By the emulation the open question in `spec.md` records, the one-spec tie-breaker leaves one, 079's deleted `docs/developing-ductus.md`, so once that rule lands, re-run `check-unreviewed-code` with its release build, and ask the operator again if what it reports is not these seven. The commits of tasks 11 to 13 stay unpushed until it passes: the pre-push hook (`[review] unreviewed-push = "block"`) refuses them while it reports code.

- [ ] `specs/013-text-first-artifacts` — 3 code paths owed a review since `3f8cc1045` (`check-unreviewed-code`, release build of tasks 11 and 12 at `01de646f8`)
- [ ] `specs/020-code-review` — 8 code paths owed a review since `a641a31e5`
- [ ] `specs/045-decision-state-drift-detection` — 12 code paths owed a review since `d15d9dccf`
- [ ] `specs/063-oversized-artifacts-warn-with-a-fix` — 2 code paths owed a review since `e6f633341`, given by the all-`done` sweep `5771f98be`
- [ ] `specs/066-audit-records-and-the-completion-gate` — 2 code paths owed a review since `9d408215a`, given by `5771f98be`
- [ ] `specs/067-analyze-and-audit-checks` — 2 code paths owed a review since `fc5bbfea0`, given by `5771f98be`
- [ ] `specs/079-review-and-analysis-work-converges` — 1 deleted path owed a review since `60fc2033f`

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task; the session-start binary reports none of the 30 at the same head, so the change alone owes them, and until they are disposed of the pre-push hook blocks a push of tasks 11 to 13

## 18. Disposition out-of-spec finding: 081's mutant M62 survives at `origin/main`

- [ ] `scripts/mutation/reviews-follow-what-changed.py` — M62, "neither noting nor a join keeps a path to one entry" (`runtime/src/primitives/code_rule.rs`), survives at `f7d736ec7` before any 083 change (`run.py` in a worktree of `origin/main`, 2026-12-03), so its two `a_path_two_trees_exempt_under_different_entries_is_counted_once` tests do not fail without the behaviour it removes (`QUAL-TEST-001`)

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

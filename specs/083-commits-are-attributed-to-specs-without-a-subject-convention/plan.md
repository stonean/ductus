# 083 — Commits are attributed to specs without a subject convention Plan

Implements [083 — Commits are attributed to specs without a subject convention](spec.md).

## Overview

Attribution reads no commit message. A commit belongs to each spec whose directory it touches; of a commit several directories claim, each spec whose `tasks.md` box it checks takes its code, and with no box checked a spec `done` before the commit keeps only its directory while an open spec shares the commit; a commit no directory claims gives each path the one open plan listing it, else the project record's review. `/{project}:implement`'s per-task commit holds the task's code and its checked box, so the directory and the box attribute it. `compute-review-scope` counts the commits its window examined and those that left a path to no spec, and `write-review` renders both in `review.md`'s `## Summary`. The rule lives in `Attributor::claims` and `SpecShare::split` in `runtime/src/primitives/commit_attribution.rs`, so every caller of the one answer (scope, fix rounds, `spec_ownership`, `check-unreviewed-code`, `diff-cross-spec`) reads it, and this spec alone states it (AC22).

## Technical Decisions

### The commit step

`framework/reference/implement.md` §Walk through tasks (per task, in order) step 8 is the commit step. After step 7's tick, the host stages exactly the paths the task edited and `tasks.md`, never the whole tree, so another session's files stay out, and commits them in one commit. With `--auto` it commits on its own. Without it, it shows the staged paths and a proposed subject and commits once the operator confirms, taking any subject the operator gives instead. A declined commit commits nothing and the walk goes on to step 9's next-step offer. A commit the hook refuses halts the walk, reporting the refusal, with the task's changes left on disk. Nothing is pushed. The subject follows the project's own conventions and attributes nothing (AC14, AC20), so the step stops saying a subject naming another spec takes the code (AC23). In `framework/commands/implement.md`, the `--auto` Flags bullet and step 7 point at that step.

The commit is host work with no primitive, so `ductus exec`'s walker makes no commit: it no-ops a step's prose (`Step::Prose` in `runtime/src/interpreter/mod.rs`) and runs only the primitives a step names (`PRIMITIVE_NAMES` in `runtime/src/parser/mod.rs`), none of which commits to a branch (`snapshot` in `runtime/src/primitives/fix_rounds.rs` writes a commit object no ref points at).

### Retiring the message

`subject_scope_forms` and `scope_token_form` are deleted, with `CommitClaims::named`, and nothing in `commit_attribution.rs` reads `Commit::summary` (AC20). `Attributor::claims` takes its claimants from the spec directories the commit's paths touch, `Attributor::may_claim` from the spec directories whose tree entries the commit and its parent hold differently, and `Attributor::belongs_to` from that tree entry alone. `Attributor::may_give` keeps its rule: a commit may give a spec a path when it may claim it, or when it may claim no spec the source holds, since a plan may then give the path. `HOW_A_COMMIT_IS_CLAIMED` in `runtime/src/main.rs`, which `check-unreviewed-code`'s report prints, and `COMPUTE_REVIEW_SCOPE` and `CHECK_UNREVIEWED_CODE` in `runtime/src/schema/descriptions.rs` state the directory, the checked box, the done-before rule and the plan, and no message (AC17, AC23). `moved_scope` in `runtime/src/primitives/write_review/moved_scope.rs` still prints a commit's subject beside its sha in a refusal, to name the commit, which attributes nothing.

### The checked box

`CommitClaims` gains `marked`: the claimants in whose `tasks.md` the commit checks a box, computed only for a commit with two or more claimants, since one claimant takes every path whatever it marks. For each claimant, the `tasks.md` blob ids of the commit's tree and its parent's are compared, and only when they differ are both read and compared by line, outside fenced blocks and HTML comments, as `read_tasks::unchecked_lines` reads them for `adds_unchecked_box`: a box is marked when a box line's text, its marker aside, occurs unchecked fewer times and checked more times in the commit than in the parent. So a box counts under any heading, as what `tasks.md` owes is read (owner, 2026-11-06), and a new helper beside `unchecked_lines` counts checked lines by the same text. A box added already checked, a root commit's boxes and a `tasks.md` that is no UTF-8 text mark nothing; a tree that cannot be read is an error, so a commit that could not be attributed never reads as one that marks nothing.

`SpecShare::split` reads `marked` where it read `named`: a marked spec takes every path outside the other claimants' directories, each marked spec alike when several are (AC20; the agent's recommendation, adopted by the operator, 2026-12-03), and a claimant it does not mark only its own directory's paths.

### A commit several directories claim and none marks

With no box checked, `CommitClaims` carries `done_before`: the claimants `done` in the commit's parent, read from the parent's spec root by `FeatureForm`, so a slug renamed in the commit is the same spec. A claimant the parent does not hold is below `done`, and so is one whose status there cannot be read, which then takes its share rather than losing it to the others. While a claimant below `done` exists, a spec in `done_before` takes only its own directory's paths, and each claimant below `done` takes its directory's paths, the paths its `plan.md` lists as the commit's own tree holds it, and every path no such plan lists outside the other claimants' directories (AC21). When every claimant is `done`, each takes its directory's paths, its plan's paths and every path no claimant's plan lists, as before this spec. Status is read before the commit so the commit that sets a spec `done` keeps that spec's share (the agent's recommendation, adopted by the operator, 2026-12-03).

### Counting in the window walk

`attribute_window` in `runtime/src/primitives/compute_review_scope.rs` counts each commit its walk visits as examined, and one as unclaimed when `CommitClaims::is_unclaimed` holds, before its paths are placed: the commit leaves a path to no spec. The paths it leaves to no spec go to `excluded`. A clean merge has no paths, since `Attributor::own_paths` keeps only what a merge changed itself, so it is examined and never unclaimed. The counts travel on `WindowClaims` into `ReviewScope` as an `Option`: `None` on the branch of `compute` that skips `attribute_window` because `diff_base` is empty, and `Some` with zeros for a window that walks no commit.

### A plan gives a path of a commit no directory claims

`Attributor::claims` fills `CommitClaims::planned`, path to spec, for a commit with no claimant: a path the Affected Files of exactly one spec below `done` the commit's own tree holds name (`PlanEntries::names`, by name or pattern) is that spec's (AC17). A `done` spec's plan gives none, nor does a spec whose status cannot be read (`Attributor::open_plan`). The specs, their statuses and their plans are read from the commit's own tree (AC19): `Attributor::open_plans_at` lists the commit's spec root and reads each spec directory's `spec.md` and `plan.md` once per version, kept by tree id. `CommitClaims::is_unclaimed` holds when the commit has no claimant and a path outside `planned`; `project_share` gives the project only the paths outside `planned`; `SpecShare::split` gives a spec the paths `planned` maps to it; `CommitClaims::gives_to` serves `spec_ownership` and `check-unreviewed-code`'s `done` spec walk, which keeps its `ClaimsMemo`. `diff-cross-spec` keeps `is_claimed_by` (`runtime/src/primitives/diff_cross_spec.rs`).

A fold from below `done` brings the upstream spec, beside the commits its staging spec claimed by its directory, each path the staging plan alone gave a commit (AC18): `FoldTest::brought` in `runtime/src/primitives/compute_review_scope.rs` reads, of each commit `Attributor::may_give` says may give a staging spec a path, the `planned` that commit's own tree gives. Since no message is read, a commit that named the staging spec without touching its directory is brought only for a path its plan gave.

### One home for the rule

079's AC6 keeps what a review's scope holds and points at 083 for whose change a commit is. 081's AC9 and AC10 are deleted and its AC13 keeps only that a review record's `unread` credits no path (AC22; the agent's recommendation, adopted by the operator, 2026-12-03), through `/{project}:amend` on 081, its owner, since a criterion of another spec is that spec's to replace, and coordinated with the session working 081. Each reference to the deleted labels is rewritten: the doc comment in `runtime/src/primitives/compute_review_scope.rs` naming 081's AC10, 084's `spec.md` and `plan.md`, and 081's signpost and references section. `AGENTS.md` names 083 the owner of commit attribution, changed only in 083.

### The sweep

AC23's set is every file under `framework/`, `.ductus/docs/` and `runtime/src/schema/`, `AGENTS.md`, and each spec stating current behavior, its Motivation, Cost and Resolved Questions excepted. Swept by meaning, not by token (§drift-prevention): `grep -rniE 'subject|kind\(scope\)|names? (a|no|the|this) spec|naming (it|a spec)'` over that set, each hit read and kept only where it names a commit's subject without attributing by it. Known at planning: `framework/reference/implement.md` step 8, `framework/reference/review.md` §Window and coverage, `.ductus/docs/agents/developing-ductus.md` §Keeping the runtime current, the two descriptions, 079's Behavior, Edge Cases and plan, 081's Behavior and plan, 084's signpost and plan, and 020's signpost.

### Measured before the rule ships

The rule applies to every commit, whenever made (the agent's recommendation, adopted by the operator, 2026-12-03), so before release the release builds of the change's parent and of the change run `compute-review-scope` for each spec below `done` and `check-unreviewed-code` at the change's commit, and the commit landing the measurement states, per spec, the paths that moved into or out of its scope and the paths newly owed to the project record. At planning, one commit after the project record's last committed run, `350d76e31`, named a spec without touching its directory.

**Cost:** for each commit with two or more claimants, two tree lookups per claimant for the `tasks.md` blob ids and, when they differ, two blob reads and two parses; with no box checked, one `spec.md` blob read per claimant in the parent's tree, and one `plan.md` read per claimant below `done` in the commit's tree. Measured at `2845185c5`, 290 of the 1,212 non-merge code commits since 2026-10-01 touched two or more spec directories (`git log --no-merges --since='2026-10-01 00:00:00' --name-only`, a code commit listing a path outside the spec root, `.ductus/`, `AGENTS.md` and `CLAUDE.md`). Retired: reading each commit's summary and parsing its scope, in `claims`, `may_claim` and `belongs_to`. A walk's wall time is measured by the task that lands the rule, with `check-unreviewed-code --since` over the 150 first-parent commits to the change's parent, one run of each release build in a scratch clone, as AC19's was. The plan rule's reads are as before: a walk meeting a commit with no claimant lists each version of the spec root once and reads each version of a spec directory's `spec.md` and `plan.md` once, kept by tree id (AC19). Measured with `check-unreviewed-code --since` over 150 first-parent commits, one run of each release build in a scratch clone: to `5554ef0d`, 231 s and 29 commits reporting before AC19 against 228 s and 29 with it, and to `b6c43d6f`, 222 s and 29 against 218 s and 29. The `done` spec walk reads its claims from the memo it shares across a `--since` walk, diffing each commit in a `done` spec's window that names no spec on disk: one run at `c826dfd4`'s history, 82 subjects, took 2.90 s before that read and 3.37 to 3.38 s with it, three runs of each release build alternating in a clone (083's review, 2026-12-02). `spec_ownership` reads the diff of each commit no spec claimed by its subject or a directory: 548 more of the 5,407 commits at `2a715b4c` than before AC17 (counted by 083's review over every commit `git log --name-only --no-renames 2a715b4c` lists, a commit counted when neither a spec its subject's leading `kind(scope)` named nor a spec directory its paths touch had a directory under `specs/` at `2a715b4c`), about 0.86 s a walk at the 1.57 ms a diff 086's `spec.md` records under Cost, an estimate, not a timing; with no message read that population grows by each commit that named a spec without touching its directory, measured by task 16. A fold below `done` adds to `FoldTest::brought`'s walk a diff of each such commit, and a project with no fold pays nothing, as this repository has (`git log --format= --name-only --no-renames dd387df2 -- specs` found no branch-scoped directory in 5,430 commits).

**`BE-COMPAT-001`**, within major version zero: breaking. No field is added, removed or retyped, but for the same history a commit a message attributed now goes by directory, box and plan, so an open spec's `scope`, `excluded`, `review-owed` and `commits-unclaimed`, and `check-unreviewed-code`'s report, change, as the `runtime/CHANGELOG.md` entry marks it. AC17, AC18 and AC19 were breaking the same way when they landed: a path one open plan lists moved from the project record's scope to that spec's, a fold below `done` brings the paths its staging plan gave, and a plan edit moves no earlier commit's path.

### Result fields

`ComputeReviewScopeResult` in `runtime/src/schema/primitives.rs` carries `commits-examined` and `commits-unclaimed`, both `Option<usize>`, omitted when `None` and inline in both forms like `scope-count`; they are counts, so the lists file is unchanged. **`BE-COMPAT-001`:** additive: two optional response fields, absent with no window, and one Summary line, so a consumer reading either as before reads it unchanged. **`BE-SCHEMA-002`:** the result's published schema is derived from `ComputeReviewScopeResult` (`#[derive(JsonSchema)]`, served through `runtime/src/mcp/mod.rs`), its single source.

### The Summary line

`write-review`'s `resolve_scope` in `runtime/src/primitives/write_review.rs` calls `compute_review_scope::compute` with the run's diff base and returns the counts beside the scope count and `excluded`. `report_summary` appends `{unclaimed} of {examined} commits in the window left a path to no spec.`, or `The scope had no window, so no commit was examined.` when the counts are `None`. The record's frontmatter gains no field, and the `WRITE_REVIEW` description states the line. 020's data model lists `## Summary` among the body sections without fixing its lines (its **Body sections (in order)** table's row reads only `Always`), so it needs no edit.

### Where the shape is documented

066's data model, section `compute-review-scope`, is the result's documented host contract, so the two fields are documented there, and its **Size** paragraph's file-form bytes, which grew with the two inline counts, were re-measured with the release binary by the method that paragraph states. A blockquoted signpost in each affected spec's `spec.md` links back to 083, the link `check-review-gate`'s cross-spec-impact check reads (`links_back` in `runtime/src/primitives/check_review_gate.rs`), and as a blockquote it induces no `dependencies:` edge (`DERIVE_DEPENDENCIES` in `runtime/src/schema/descriptions.rs`).

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `runtime/src/primitives/commit_attribution.rs` | Modify | No message read; `marked` and `done_before`; `SpecShare::split` by them (AC20, AC21) |
| `runtime/src/primitives/compute_review_scope.rs` | Modify | Fixtures for AC20, AC21 and the AC17 to AC19 directions; the doc comment naming 081's AC10 |
| `runtime/src/primitives/check_unreviewed_code.rs` | Modify | Fixtures: a swept `done` spec reports nothing (AC20, AC21) |
| `runtime/src/primitives/spec_ownership.rs` | Modify | Tests that relied on a message |
| `runtime/src/primitives/diff_cross_spec.rs` | Modify | Tests that relied on a message |
| `runtime/tests/fix_rounds.rs` | Modify | Tests that relied on a message |
| `runtime/src/primitives/read_tasks.rs` | Modify | Checked box lines counted by text, beside `unchecked_lines` |
| `runtime/src/primitives/write_review.rs` | Modify | The Summary line of the window's counts, and its tests |
| `runtime/src/primitives/write_review/project_record.rs` | Modify | Its test asserting the Summary line |
| `runtime/src/schema/primitives.rs` | Modify | `commits-examined` and `commits-unclaimed` on the result |
| `runtime/src/main.rs` | Modify | `HOW_A_COMMIT_IS_CLAIMED` names no message |
| `runtime/src/schema/descriptions.rs` | Modify | `COMPUTE_REVIEW_SCOPE` and `CHECK_UNREVIEWED_CODE` (AC17, AC23) |
| `runtime/tests/mcp.rs` | Modify | The pin of what both descriptions state |
| `scripts/mutation/scope-attribution.py` | Modify | Mutants for AC20 and AC21, anchors the change moved |
| `scripts/mutation/reviews-follow-what-changed.py` | Modify | Anchors the change moved |
| `scripts/mutation/unreviewed-code-084.py` | Modify | Anchors the change moved |
| `scripts/mutation/commit-counts.py` | Modify | AC17's mutants, and anchors the change moved |
| `scripts/mutation/project-record-084.py` | Modify | Anchors the change moved |
| `scripts/mutation/spec-ownership-086.py` | Modify | Anchors the change moved |
| `runtime/CHANGELOG.md` | Modify | Unreleased entry, breaking within 0.x |
| `framework/commands/implement.md` | Modify | The `--auto` bullet and step 7 point at the commit step |
| `framework/reference/implement.md` | Modify | Step 8 is the commit step, whose subject attributes nothing (AC23) |
| `framework/reference/review.md` | Modify | §Window and coverage states attribution without a message (AC23) |
| `.ductus/docs/agents/developing-ductus.md` | Modify | §Keeping the runtime current: a chore touches no spec directory (AC23) |
| `specs/079-review-and-analysis-work-converges/spec.md` | Modify | AC6 points at 083; Behavior and Edge Cases (AC22, AC23) |
| `specs/079-review-and-analysis-work-converges/plan.md` | Modify | Passages stating the message rule (AC23) |
| `specs/081-reviews-and-checks-follow-what-changed/spec.md` | Modify | AC9 and AC10 deleted, AC13 trimmed, Behavior, signpost (AC22, AC23) |
| `specs/081-reviews-and-checks-follow-what-changed/plan.md` | Modify | Passages stating the message rule (AC23) |
| `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` | Modify | Signpost; reference to 081's AC10 |
| `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` | Modify | Reference to 081's AC10; passages stating the message rule |
| `specs/020-code-review/spec.md` | Modify | Signpost (AC23) |
| `specs/066-audit-records-and-the-completion-gate/data-model.md` | Modify | The two fields and the re-measured Size figures; `commits-unclaimed` counted path by path |
| `specs/066-audit-records-and-the-completion-gate/spec.md` | Modify | Signpost linking back to 083 |
| `specs/051-branch-scoped-spec-numbering/spec.md` | Modify | Signpost linking back to 083 for AC18 |

## Trade-offs

- **A data model of 083's own** was rejected: 066's data model documents the result's host contract, and a second would put it in two specs.
- **A plan rule in `compute-review-scope` and `check-unreviewed-code` alone** was rejected: fix rounds (`SpecShare` in `runtime/src/primitives/fix_rounds.rs`), `spec_ownership` and `project_share` read the same answer, `Attributor::claims`, and two answers would let a path be one spec's in its scope and the project's in its record.
- **Matching a box within its task, through `parse_tasks`,** was rejected: what `tasks.md` owes is read by line under any heading (owner, 2026-11-06), and a box under a heading `parse_tasks` reads as no task would mark nothing.
- **Counting after credit** was rejected (Resolved Questions): the count would fall to zero after one crediting review.
- **Computing `marked` and `done_before` for every commit** was rejected: a commit one directory claims gives that spec every path whatever it marks, so only a commit with two or more claimants pays the reads.
- **Limitation:** a task's code committed without its checked box, by hand or before its tick, goes to its spec only for each path one open plan lists when it touches no spec directory; the count reports the rest, which owes the project record's review (spec 084).
- **Limitation:** a commit marking a box in one spec gives that spec every other claimant's code outside their directories; the plans do not split it (Resolved Questions).
- **Limitation:** a commit one `done` spec's directory alone claims gives it every path, so a commit sweeping a lone `done` spec with no box checked gives it the code (spec Edge Cases): extending AC21 to one claimant would take 20 of the 32 such code commits since 2026-10-01 away from the spec whose own review or record they carried.
- **Limitation:** a review's fix committed mid-round that touches no spec directory leaves that round's re-read (`SpecShare::split` in `runtime/src/primitives/fix_rounds.rs` gives it only the paths the spec's plan lists) whatever its message names, and the project record's review reads it instead. A message once kept such a fix in the round; no path goes unread either way.
- **Limitation:** staging only the task's paths cannot keep another session's hunks out of a file both sessions edited, since `git add -- <path>` stages the file's whole content (`git help add`). Isolating edits stays `git worktree`'s job (§concurrent-features).

## Cross-spec impact

- **079 — Review and analysis work converges** owns the scope composition its AC6 states; AC6 keeps that and points at 083, and its Behavior, Edge Cases and plan drop the message rule. A ticked criterion reworded owes a review at 079's next reopening and no work now, so 079 stays `done`; its signpost links back to 083.
- **081 — Reviews and checks follow what changed** loses AC9 and AC10 and keeps AC13's `unread` rule, through `/{project}:amend` on 081 by agreement with the session working it; its Behavior and plan drop the message rule, and its signpost links back to 083.
- **084 — Reopen for owed code, review every code change** owns `check-unreviewed-code`, whose description and report change; its signpost and its references to 081's AC10 are corrected, and its signpost links back to 083.
- **020 — Code review** and **051 — Branch-scoped spec numbering** keep their signposts to 083, 020's restated without the message rule.
- **066 — Audit Records and the Completion Gate** documents `compute-review-scope`'s result, which keeps its fields; its signpost links back to 083.

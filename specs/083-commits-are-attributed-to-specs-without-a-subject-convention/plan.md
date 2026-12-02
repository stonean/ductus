# 083 — Commits are attributed to specs without a subject convention Plan

Implements [083 — Commits are attributed to specs without a subject convention](spec.md).

## Overview

Three changes. `/{project}:implement`'s per-task commit holds the task's code and its `tasks.md` tick, so the attribution rule that already reads spec directories claims it. `compute-review-scope` counts the commits its window walk examined and those that left a path to no spec, and `write-review` renders both in `review.md`'s `## Summary`. And a commit no spec claims by its subject or a directory gives each path the plan of exactly one spec below `done` lists to that spec (AC17). That rule sits in `Attributor::claims` in `runtime/src/primitives/commit_attribution.rs`, so every caller of the one answer reads it; `subject_scope_forms` is untouched.

## Technical Decisions

### The commit step

`framework/reference/implement.md` §Walk through tasks (per task, in order) step 8 becomes the commit step. After step 7's tick, the host stages exactly the paths the task edited and `tasks.md`, never the whole tree, so another session's files stay out, and commits them in one commit. With `--auto` it commits on its own. Without it, it shows the staged paths and a proposed subject and commits once the operator confirms, taking any subject the operator gives instead. A declined commit commits nothing and the walk goes on to step 9's next-step offer. A commit the hook refuses halts the walk, reporting the refusal, with the task's changes left on disk. Nothing is pushed. The proposed subject follows no form the framework names, since it prescribes none (AC14). In `framework/commands/implement.md`, the `--auto` Flags bullet and step 7's "remind the user to commit" point at that step instead of a reminder.

The commit is host work with no primitive, like the rest of step 7's summary, so `ductus exec`'s walker makes no commit, as before this spec: it no-ops a step's prose (`Step::Prose` in `runtime/src/interpreter/mod.rs`) and runs only the primitives a step names (`PRIMITIVE_NAMES` in `runtime/src/parser/mod.rs`), none of which commits to a branch: `git grep -n -F -e '.commit(' -e '"commit"' 2a715b4c -- runtime/src` finds 116 hits, each in a `#[cfg(test)]` module or the test module `runtime/src/primitives/write_review/departure_waivers.rs` but `snapshot` in `runtime/src/primitives/fix_rounds.rs`, whose fix-round snapshot is a commit object no ref points at.

Why the tick decides: `attribute_window` in `runtime/src/primitives/compute_review_scope.rs` gives a commit whose subject names no spec, and which touches one spec's directory, to that spec alone, every changed path in its scope and none in another's (079's AC6 and 081's rule, read at `0db66fcc` and after `c55f7222`).

### Counting in the window walk

`attribute_window` counts each commit its walk visits as examined. It counts one as unclaimed when `CommitClaims::is_unclaimed` holds, before its paths are placed: the commit leaves a path to no spec (Resolved Questions). The paths it leaves to no spec go to `excluded`. A clean merge has no paths, since `Attributor::own_paths` keeps only what a merge changed itself, so it is examined and never unclaimed. The counts travel on `WindowClaims` into `ReviewScope` as an `Option`. It is `None` on the branch of `compute` that skips `attribute_window` because `diff_base` is empty, and `Some` with zeros for a window that walks no commit, such as a `HEAD` base.

### A plan gives a path of a commit no spec claims

`Attributor::claims` fills a new `CommitClaims::planned`, path to spec, for a commit whose `claimants` is empty: a path the Affected Files of exactly one spec below `done` the commit's own tree holds name (`PlanEntries::names`, by name or pattern) is that spec's. A `done` spec's plan records delivered work and gives none, nor does a spec whose status cannot be read, which is not known to be below `done` (`Attributor::open_plan`; the agent's recommendation, adopted by the operator, 2026-12-01). A path no such plan or several name is left out. The specs, their statuses and their plans are read from the commit's own tree, not the attributor's source (AC19; the agent's recommendation, adopted by the operator, 2026-12-01): `Attributor::open_plans_at` lists the commit's spec root, reads each spec directory's `spec.md` and `plan.md` once per version of the directory, and keeps both by tree id, so a commit no spec directory changed reuses its parent's reading. A plan edit after a commit therefore moves none of its paths, and a plan the tree holds as no UTF-8 text names no path.

- `CommitClaims::is_unclaimed` holds when the commit has no claimant and a path outside `planned`.
- `project_share` gives the project only the paths outside `planned`.
- `SpecShare::split` gives a spec, for a commit with no claimant, the paths `planned` maps to it.
- A new `CommitClaims::gives_to`, true for a claimant or a spec `planned` names, replaces `is_claimed_by` in `spec_ownership`, a first review's ownership walk, which skips a commit's diff on `Attributor::may_claim`, reading none, so it reads the diff of each commit `may_claim` names no spec the source holds for (`Attributor::may_give`).
- `check-unreviewed-code`'s `done` spec walk (`runtime/src/primitives/check_unreviewed_code.rs`) reads `gives_to` and `may_give`, as `spec_ownership` does, and keeps its `ClaimsMemo`, since `planned` is read from each commit's own tree: a commit with no claimant gives a spec `done` now each path its plan alone listed while it was below `done`, so code that spec's review never read, a commit after that review or one merged from a branch that set the spec `done`, is reported under it (AC19). Its project walk reads the rule through `project_share`.
- `diff-cross-spec` keeps `is_claimed_by` (`runtime/src/primitives/diff_cross_spec.rs`): a commit with no claimant touches no other spec's directory, and a spec-root file it changes, such as `specs/system.md`, is a spec's impact only when a commit the spec claims changed it too. The fold walk (`Attributor::belongs_to`) and `moved_scope` read `paths` alone and are unchanged.
- A fold from below `done` brings the upstream spec, beside the commits its staging spec claimed by a directory or its subject, each path the staging plan alone gave a commit (AC18). `FoldTest::brought` in `runtime/src/primitives/compute_review_scope.rs` reads, of each other commit of `tip`'s history that `Attributor::may_give` says may give a staging spec a path, the `planned` that commit's own tree gives (AC19), and brings each path it gives a staging spec. A commit made before the staging spec existed gives it nothing, so its path stays the project record's, read when the commit was in that record's window. The fold command reads no plan (`framework/commands/fold.md`), and needs none: the staging plan is read from each commit. Without it, a project review run between such a commit and the fold leaves the path out, since the staging spec held it. Once the staging directory is gone the commit lies before the project record's window, so no review reads the path and `check-unreviewed-code` reports nothing (a probe test in a scratch clone of `dd387df2`, 2026-12-01).

`COMPUTE_REVIEW_SCOPE` and `CHECK_UNREVIEWED_CODE` in `runtime/src/schema/descriptions.rs` state the three ways a commit is claimed: its subject's leading `kind(scope)`, a spec directory it touches, and, path by path for a commit claimed neither way, the one plan listing the path. The CLI report of code no spec claims (`runtime/src/main.rs`) names them. Both descriptions also state that a fold from below `done` brings the paths its staging plan gave (AC18), and that the plans are read as each commit's own tree holds them (AC19).

**Cost:** a walk that meets a commit with no claimant lists each version of the spec root the commits it attributes hold once, and reads each version of a spec directory there, its `spec.md` and `plan.md`, once, both kept by tree id (AC19), so a commit no spec directory changed reuses its parent's reading. Measured with `check-unreviewed-code --since` over 150 first-parent commits, one run of each release build in a scratch clone: to `5554ef0d`, 231 s and 29 commits reporting before AC19 against 228 s and 29 with it, and to `b6c43d6f`, 222 s and 29 against 218 s and 29. `compute-review-scope` and `check-unreviewed-code`'s project walk each pay it once per version they meet; the `done` spec walk reads its claims from the memo it shares across a `--since` walk, diffing each commit in a `done` spec's window that names no spec on disk, since such a commit may give the spec a path (AC19): one run at `c826dfd4`'s history, 82 subjects, took 2.90 s before that read and 3.37 to 3.38 s with it, three runs of each release build alternating in a clone (083's review, 2026-12-02); and `spec_ownership` reads the diff of each commit no spec claims by its subject or a directory: 548 more of the 5,407 commits at `2a715b4c` than before AC17, those whose subject's scope and touched spec directories name no spec on disk, the 5 merges among them (counted by 083's review over every commit `git log --name-only --no-renames 2a715b4c` lists, merges included, a commit counted when neither a spec its subject's leading `kind(scope)` names nor a spec directory its paths touch has a directory under `specs/` at `2a715b4c`), about 0.86 s a walk at the 1.57 ms a diff 086's `spec.md` records under Cost (7.371 to 7.407 s for 4,701), an estimate, not a timing. A fold below `done` adds to `FoldTest::brought`'s walk of all history a diff of each commit that names no spec on disk, the population of the 548 above. A project with no fold pays nothing, as this repository has: no branch-scoped directory under `specs/` appears in the history of `dd387df2`, 5,430 commits by `git rev-list --count`, scanned with `git log --format= --name-only --no-renames dd387df2 -- specs`, a scan that found 083's two directory names when pointed at them. No check is retired: the rule extends to a commit with no claimant the plan rule 079's AC6 applies among claimants.

**`BE-COMPAT-001`**, within major version zero: breaking, as 084's plan classifies the reverse move for its AC6. No field is added, removed or retyped, but a path exactly one open spec's plan lists moves from the project record's scope and `excluded` to that spec's scope and leaves the counts, so an open spec's `scope`, `excluded`, `review-owed` and `commits-unclaimed`, and `check-unreviewed-code`'s `unclaimed`, change for the same history, as the `runtime/CHANGELOG.md` entry marks it. AC18 is breaking the same way: a path a fold below `done` brings joins the upstream spec's scope, and `check-unreviewed-code` reports it under a `done` upstream spec. So is AC19: a path a plan edit would have moved stays where the commit's own plans gave it.

### Result fields

`ComputeReviewScopeResult` in `runtime/src/schema/primitives.rs` gains `commits-examined` and `commits-unclaimed`. Both are `Option<usize>`, omitted when `None`, and carried inline in both forms like `scope-count`, as `COMPUTE_REVIEW_SCOPE` states ("Both are inline in either form"). They are counts, not lists, so the lists file is unchanged. The `COMPUTE_REVIEW_SCOPE` description in `runtime/src/schema/descriptions.rs` states both fields and their absence without a window.

**`BE-COMPAT-001`:** additive. `compute-review-scope`'s result gains two optional response fields, absent with no window, and `write-review`'s regenerated `## Summary` gains one line; no field is removed, retyped or made required, so a consumer reading either as before reads it unchanged. It ships in the next `ductus-v` release, as the unreleased entry in `runtime/CHANGELOG.md` records. **`BE-SCHEMA-002`:** the result's published schema is derived from `ComputeReviewScopeResult` itself (`#[derive(JsonSchema)]`, served through `runtime/src/mcp/mod.rs`), its single source.

### The Summary line

`write-review`'s `resolve_scope` in `runtime/src/primitives/write_review.rs` already calls `compute_review_scope::compute` with the run's diff base, and returns early when that base is empty. It returns the counts from that call alongside the scope count and `excluded`. `Record` carries them, and `report_summary` appends one line on both its branches, as it appends `loop_summary`: `{unclaimed} of {examined} commits in the window left a path to no spec.`, or `The scope had no window, so no commit was examined.` when the counts are `None`. The record's frontmatter gains no field. 020's data model lists `## Summary` among the body sections without fixing its lines (its **Body sections (in order)** table's row reads only `Always`), so it needs no edit. The `WRITE_REVIEW` description states the line.

### Where the shape is documented

066's data model, section `compute-review-scope`, is the result's documented host contract, so the two fields are documented there, not in a data model of 083's own. Its **Size** paragraph's measured file-form bytes grow with the two inline counts, so they are re-measured with the release binary by the method the paragraph states. A blockquoted signpost in 066's `spec.md` links back to 083, which is the link `check-review-gate`'s cross-spec-impact check reads (`spec.md` body or a scenario: `links_back` in `runtime/src/primitives/check_review_gate.rs`, and its test `a_blockquoted_signpost_discharges_the_obligation`). As a blockquote it induces no `dependencies:` edge, since `derive-dependencies` reads no link on a blockquote-prefixed line (`DERIVE_DEPENDENCIES` in `runtime/src/schema/descriptions.rs`).

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `framework/reference/implement.md` | Modify | Step 8 becomes the commit step |
| `framework/commands/implement.md` | Modify | The `--auto` bullet and step 7 point at the commit step |
| `runtime/src/primitives/commit_attribution.rs` | Modify | `CommitClaims::planned` and the rules reading it (AC17) |
| `runtime/src/primitives/compute_review_scope.rs` | Modify | Count examined and unclaimed commits; fixtures for AC11, AC12, AC13, AC17 |
| `runtime/src/primitives/check_unreviewed_code.rs` | Modify | The path-led count's docs, and the AC17 fixture |
| `runtime/src/primitives/spec_ownership.rs` | Modify | `gives_to` and `may_give`, and an AC17 fixture |
| `runtime/src/main.rs` | Modify | The unclaimed-code report names how a commit is claimed |
| `runtime/src/schema/primitives.rs` | Modify | `commits-examined` and `commits-unclaimed` on the result |
| `runtime/src/schema/descriptions.rs` | Modify | `COMPUTE_REVIEW_SCOPE`, `WRITE_REVIEW` and `CHECK_UNREVIEWED_CODE` |
| `runtime/tests/mcp.rs` | Modify | The pin that both descriptions state every way a commit is claimed (AC17, AC18, AC19) |
| `runtime/src/primitives/write_review.rs` | Modify | Summary line, and its tests, including those asserting the Summary's exact text |
| `runtime/src/primitives/write_review/project_record.rs` | Modify | Its test asserting the Summary line |
| `scripts/mutation/commit-counts.py` | Modify | AC17's mutants, and anchors the change moved |
| `scripts/mutation/project-record-084.py` | Modify | Anchors the change moved |
| `scripts/mutation/scope-attribution.py` | Modify | Anchors the change moved |
| `scripts/mutation/spec-ownership-086.py` | Modify | Anchors the change moved |
| `runtime/CHANGELOG.md` | Modify | Unreleased entry |
| `specs/066-audit-records-and-the-completion-gate/data-model.md` | Modify | The two fields and the re-measured Size figures; `commits-unclaimed` counted path by path (AC17) |
| `specs/066-audit-records-and-the-completion-gate/spec.md` | Modify | Signpost linking back to 083 |
| `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` | Modify | Signpost linking back to 083 |
| `specs/079-review-and-analysis-work-converges/spec.md` | Modify | Signpost linking back to 083, and the passages AC17 and AC18 make false |
| `specs/081-reviews-and-checks-follow-what-changed/spec.md` | Modify | Signpost linking back to 083, and the passages AC17 makes false |
| `specs/079-review-and-analysis-work-converges/plan.md` | Modify | The passages AC17 and AC18 make false |
| `specs/081-reviews-and-checks-follow-what-changed/plan.md` | Modify | The passages AC17 makes false |
| `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` | Modify | The passages AC17 makes false |
| `specs/051-branch-scoped-spec-numbering/spec.md` | Modify | Signpost linking back to 083 for AC18 |

## Trade-offs

- **A data model of 083's own** was rejected. 066's data model would still need its Size figures re-measured, so 066's data model changes either way, and the result's contract would sit in two specs.
- **Counting after credit** was rejected (Resolved Questions): the count would fall to zero after one crediting review.
- **Limitation:** a task's code committed before its tick, by hand, through `ductus exec`, or outside `/{project}:implement`, is still unclaimed unless exactly one plan listed its path when it was committed (AC19). The count reports it, and since spec 084 it owes the project record's review.
- **A plan rule in `compute-review-scope` and `check-unreviewed-code` alone** was rejected: fix rounds (`SpecShare` in `runtime/src/primitives/fix_rounds.rs`), `spec_ownership` and the project's share (`project_share`) read the same answer, `Attributor::claims`, and two answers would let a path be one spec's in its scope and the project's in its record.
- **Limitation:** staging only the task's paths cannot keep another session's hunks out of a file both sessions edited, since `git add -- <path>` stages the file's whole content, only `--patch` choosing hunks (`git help add`). Isolating edits stays `git worktree`'s job (§concurrent-features).

## Cross-spec impact

- **066 — Audit Records and the Completion Gate** owes the data-model sync above. An edit to a data model leaves a `done` spec `done` (spec 084), and because the change is confined to artifacts it owes an analysis and no review (081). Its signpost discharges 083's `cross-spec-impact:` entry.
- **084 — Reopen for owed code, review every code change** owns `check-unreviewed-code`, a feature-specific primitive living with its feature (`AGENTS.md`), whose description and report change. A blockquoted signpost in its `spec.md` links back to 083, which discharges the `cross-spec-impact:` entry 083 gains for it; a signpost leaves a `done` spec `done`.
- **079 — Review and analysis work converges** and **081 — Reviews and checks follow what changed** state the scope rule AC17 changes: 079's AC6 and 081's AC10 and AC13, ticked, are corrected to it and stay ticked, as are their Behavior, Resolved Questions and plans, and a blockquoted signpost in each `spec.md` links back to 083. Neither spec owes work, so each stays `done`. AC18 corrects 079's AC6, its fold edge case, Resolved Question and plan the same way, and extends its signpost.
- **051 — Branch-scoped spec numbering** owns the fold, whose code a fold below `done` brings, as its 079 signpost reads AC24. AC18 widens that code to the paths a staging plan gave. A blockquoted signpost in its `spec.md` links back to 083, which discharges the `cross-spec-impact:` entry 083 gains for it; a signpost leaves a `done` spec `done`.

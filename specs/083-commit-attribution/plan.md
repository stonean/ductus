# 083 — Commit attribution Plan

Implements [083 — Commit attribution](spec.md).

## Overview

A commit belongs to each spec whose directory it touches. Of a commit several directories claim, each spec whose `tasks.md` box it checks takes its code. A commit that claims checks no box, then its tag breaks the tie, and with no tag a spec `done` before the commit keeps only its directory while an open spec shares the commit. A commit no directory claims gives each path the one open plan listing it, else the spec its tag names, else the project record's review. The tag is read by the template `[review] commit-tag`, `{kind}({spec}){message}` by default, as each commit's own tree holds it. `/{project}:implement`'s per-task commit holds the task's code and its checked box, so the directory and the box attribute it whatever its tag. `compute-review-scope` counts the commits its window examined and those that left a path to no spec, and `write-review` renders both in `review.md`'s `## Summary`. The rule lives in `Attributor::claims` and `SpecShare::split` in `runtime/src/primitives/commit_attribution.rs`, so every caller of the one answer (scope, fix rounds, `spec_ownership`, `check-unreviewed-code`, `diff-cross-spec`) reads it, and this spec alone states it (AC22).

## Technical Decisions

### The commit step

`framework/reference/implement.md` §Walk through tasks (per task, in order) step 8 is the commit step. After step 7's tick, the host stages exactly the paths the task edited and `tasks.md`, never the whole tree, so another session's files stay out, and commits them in one commit. With `--auto` it commits on its own. Without it, it shows the staged paths and a proposed subject and commits once the operator confirms, taking any subject the operator gives instead. A declined commit commits nothing and the walk goes on to step 9's next-step offer. A commit the hook refuses halts the walk, reporting the refusal, with the task's changes left on disk. Nothing is pushed. The subject follows the project's own conventions, and since the commit checks the task's box, the box decides it whatever its tag names (AC20), so the step asks for no subject form (AC14) and says a tag decides only a tie (AC30). In `framework/commands/implement.md`, the `--auto` Flags bullet and step 7 point at that step.

The commit is host work with no primitive, so `ductus exec`'s walker makes no commit: it no-ops a step's prose (`Step::Prose` in `runtime/src/interpreter/mod.rs`) and runs only the primitives a step names (`PRIMITIVE_NAMES` in `runtime/src/parser/mod.rs`), none of which commits to a branch (`snapshot` in `runtime/src/primitives/fix_rounds.rs` writes a commit object no ref points at).

### Reading the tag

A new `runtime/src/primitives/commit_tag.rs` holds `Template`. `Template::parse` compiles a template into one anchored regular expression (`regex` is already a runtime dependency): literal text is escaped, `{spec}` becomes a lazy capture of one or more characters, each other placeholder before the last a lazy run of non-space characters, and the last placeholder, when it is not `{spec}`, the rest of the subject. Adjacent placeholders and `{spec}` in last place are allowed, each placeholder taking the shortest match that lets the rest match. A template with no `{spec}`, more than one, or a `{` with no `}` after it is refused with the setting, the value, the file and the accepted form (AC24, AC25). `Template::tag` matches a commit's summary, its first line, splits the capture on commas, takes the first word of each piece, and returns the first that parses as a spec identifier (`parse_feature_dir` of the word with a placeholder slug, as the retired `scope_token_form` did, so `1234.1` names a branch-scoped spec). The caller keeps it only when the commit's own tree holds that spec's directory, read by `FeatureForm` from the tree's spec root, so a tag never names a spec through the disk; a summary that is not UTF-8 carries no tag. The default `{kind}({spec}){message}` reads what the retired `subject_scope_forms` read first (spec Resolved Questions).

`[review] commit-tag` joins `RuleReview` in `runtime/src/primitives/code_rule.rs` and the `[review]` keys of `runtime/src/schema/config_keys.rs`. The configuration a primitive ends at is read strictly: `CodeRule::strict` validates the template where it validates `[[review.exempt-paths]]`, so `compute-review-scope` (`CodeRule::working_tree`) and `check-unreviewed-code` (`CodeRule::at_tree` of the commit it ends at) halt on a malformed one, and `Attributor::new` validates the working tree's for the callers that build no `CodeRule` (`spec_ownership`, `diff-cross-spec`, fix rounds, `moved_scope`). `Attributor::at_tree` validates nothing, since `check-unreviewed-code` builds one for each commit a `--since` walk checks. Each walked commit's template is read leniently by a memo on `Attributor`, keyed by the blob id `code_rule::config_in` (made `pub(crate)`) finds, as `CommitRules::of` keys its rules: a tree holding no configuration, or one with no key, reads the default, and one that does not parse, is not UTF-8 or holds a malformed template reads no tag.

The tag is read only for a commit the tree leaves open: two or more claimants and no box checked, or no claimant. `CommitClaims` gains `tagged`, the spec the tag names for such a commit, `None` otherwise. `moved_scope` in `runtime/src/primitives/write_review/moved_scope.rs` still prints a commit's subject beside its sha in a refusal, to name the commit.

### The checked box

`CommitClaims` carries `marked`: the claimants in whose `tasks.md` the commit checks a box, computed only for a commit with two or more claimants, since one claimant takes every path whatever it marks. For each claimant, the `tasks.md` blob ids of the commit's tree and its parent's are compared, and only when they differ are both read and compared by line, outside fenced blocks and HTML comments, as `read_tasks::unchecked_lines` reads them for `adds_unchecked_box`: a box is marked when a box line's text, its marker aside, occurs unchecked fewer times and checked more times in the commit than in the parent. So a box counts under any heading, as what `tasks.md` owes is read (owner, 2026-11-06). A box added already checked, a root commit's boxes and a `tasks.md` that is no UTF-8 text mark nothing; a tree that cannot be read is an error, so a commit that could not be attributed never reads as one that marks nothing.

`SpecShare::split`: a marked spec takes every path outside the other claimants' directories, each marked spec alike when several are (AC20; the agent's recommendation, adopted by the operator, 2026-12-03), and a claimant it does not mark only its own directory's paths.

### A commit several directories claim and none marks

With no box checked and a tag, the tagged spec takes every path outside each other claimant's directory and each other claimant its own directory's paths, as a marked spec would (AC26), whether or not the tagged spec is a claimant and whatever its status. `SpecShare::split` and `CommitClaims::gives_to` read `tagged` beside `claimants`, so a tagged non-claimant's share reaches its scope.

With neither, `CommitClaims` carries `done_before`: the claimants `done` in the commit's parent, read from the parent's spec root by `FeatureForm`, so a slug renamed in the commit is the same spec. A claimant the parent does not hold is below `done`, and so is one whose status there cannot be read, which then takes its share rather than losing it to the others. While a claimant below `done` exists, a spec in `done_before` takes only its own directory's paths, and each claimant below `done` takes its directory's paths, the paths its `plan.md` lists as the commit's own tree holds it, and every path no such plan lists outside the other claimants' directories (AC21). When every claimant is `done`, each takes its directory's paths, its plan's paths and every path no claimant's plan lists. Status is read before the commit so the commit that sets a spec `done` keeps that spec's share (the agent's recommendation, adopted by the operator, 2026-12-03).

### Counting in the window walk

`attribute_window` in `runtime/src/primitives/compute_review_scope.rs` counts each commit its walk visits as examined, and one as unclaimed when `CommitClaims::is_unclaimed` holds, before its paths are placed: the commit leaves a path to no spec, a commit with a `tagged` spec leaving none. The paths it leaves to no spec go to `excluded`. A clean merge has no paths, since `Attributor::own_paths` keeps only what a merge changed itself, so it is examined and never unclaimed. The counts travel on `WindowClaims` into `ReviewScope` as an `Option`: `None` on the branch of `compute` that skips `attribute_window` because `diff_base` is empty, and `Some` with zeros for a window that walks no commit.

### A plan, then a tag, gives a path of a commit no directory claims

`Attributor::claims` fills `CommitClaims::planned`, path to spec, for a commit with no claimant: a path the Affected Files of exactly one spec below `done` the commit's own tree holds name (`PlanEntries::names`, by name or pattern) is that spec's (AC17). A `done` spec's plan gives none, nor does a spec whose status cannot be read (`Attributor::open_plan`). The specs, their statuses and their plans are read from the commit's own tree (AC19): `Attributor::open_plans_at` lists the commit's spec root and reads each spec directory's `spec.md` and `plan.md` once per version, kept by tree id. Each path outside `planned` is the tagged spec's, whatever its status (AC27), else the project's. `CommitClaims::is_unclaimed` holds when the commit has no claimant, no tag and a path outside `planned`; `project_share` gives the project the paths outside `planned` only with no tag; `SpecShare::split` gives a spec the paths `planned` maps to it, and every other path when it is the tagged one; `CommitClaims::gives_to` serves `spec_ownership` and `check-unreviewed-code`'s `done` spec walk, which keeps its `ClaimsMemo`. A merge commit claims nothing, and where a plan may give its own path, so may its tag. `diff-cross-spec` keeps `is_claimed_by` (`runtime/src/primitives/diff_cross_spec.rs`).

`Attributor::may_claim`, `may_give` and `belongs_to` answer without a diff, so they add the spec the commit's tag names, when the commit's tree holds it, to the specs whose directory entries differ: a one-spec walk then visits every commit `claims` could give that spec (`may_claim_names_every_claimant_without_a_diff`). The tag's spec is a candidate whether or not the tree turns out to leave the commit open, so the lists stay supersets.

A fold from below `done` brings the upstream spec, beside the commits its staging spec claimed by its directory, each path the staging plan alone gave a commit (AC18) and each path a tag naming the staging spec gave one (AC28): `FoldTest::brought` in `runtime/src/primitives/compute_review_scope.rs` reads, of each commit `Attributor::may_give` says may give a staging spec a path, the share that commit's own tree gives it through `planned` or `tagged`.

### The setting's documentation

`[review] commit-tag` gets a bullet in `docs/configuration.md`'s `## [review]`, a commented example with its prose comment in `framework/bootstrap/ductus.md` §Project Configuration, as `unreviewed-push` and `exempt-paths` have, and a row in `framework/commands/review.md`'s Inputs (AC29). The registry tests `the_configuration_doc_documents_the_registry` and `the_installer_documents_the_registry` in `runtime/src/schema/config_keys.rs` fail when either document omits a key the registry holds, and a third, added beside them, fails when `framework/commands/review.md`'s Inputs omits one of its `[review]` keys, all three of which Inputs names today (the agent's recommendation, adopted by the operator, 2026-12-04). 019 owns `docs/configuration.md` and 022 the registry, so each gets a signpost linking back to 083, the link `check-review-gate`'s cross-spec-impact check reads.

### One home for the rule

079's AC6 keeps what a review's scope holds and points at 083 for whose change a commit is. 081's AC9 and AC10 are deleted and its AC13 keeps only that a review record's `unread` credits no path (AC22; the agent's recommendation, adopted by the operator, 2026-12-03), the way of the deletion asked of the operator (task 14). 081's AC5, which points 079's attribution clauses at 081, and AC11, which has the description and `review.md` state the attribution rule, state it too, so each points at 083 instead. 079 is `in-progress` since `28c909bb4`, worked by another session whose task 44 edits other passages of the same `spec.md`, so the AC6 edit and the sweep's 079 edits are agreed with that session and made on the file as it then stands. Each reference to the deleted labels is rewritten: the doc comment in `runtime/src/primitives/compute_review_scope.rs` naming 081's AC10, 084's `spec.md` and `plan.md`, and 081's signpost and references section. `AGENTS.md` names 083 the owner of commit attribution, changed only in 083.

### The sweep

AC30's set is every file under `framework/`, `.ductus/docs/`, `docs/` and `runtime/src/`, `AGENTS.md`, and each spec stating current behavior, its Motivation, Cost and Resolved Questions excepted; `runtime/tests/` comments are swept with it, as live artifacts. Most of it still states the subject rule from before AC20, "the specs a subject names review its code", since 2026-12-03's sweep never ran: each such passage now states the tag rule or points at 083. Each of 079's, 081's, 084's and 086's `spec.md` and `plan.md` is read whole and swept by meaning (§drift-prevention); a grep for `subject names`, `no message`, `whatever its message`, `kind(scope)` and `naming it` follows, each kept hit stating the tag rule, a tie the tree decides, or a record. Known at planning: `framework/reference/implement.md` step 8; `framework/reference/review.md` §Window and coverage; 079's AC6, its two Behavior signposts, its Edge Cases *Unusual commits* and *A fold*, which also omits AC28's paths, and its plan's *One commit-attribution helper*, *The scope* and *Known limitations*; 081's Behavior, Edge Cases, signposts and plan's *Attribution* and *The change is breaking*; 084's signpost, Behavior and plan, its cross-spec line naming 081's AC10 and AC13 among them; 086's plan, its *One spec, cheaply* and its *Not impacted* bullet saying attribution is unchanged; the signposts of 020, 051 and 066; 066's data model on `commits-unclaimed`; and in `runtime/`, the comments the tag makes stale in `commit_attribution.rs`, `check_unreviewed_code.rs`, `compute_review_scope.rs`, `brief_re_read.rs`, `diff_cross_spec.rs`, `spec_ownership.rs`, `write_review.rs` and `runtime/tests/fix_rounds.rs`, and the "(spec 083, AC20)" comments saying a tick is needed "as its message does not". `.ductus/docs/agents/developing-ductus.md` §Keeping the runtime current already tells a chore's subject to name no spec, which under the tag keeps a chore with the project record, so it stays.

### Measured before the rule ships

The rule applies to every commit, whenever made (the agent's recommendation, adopted by the operator, 2026-12-03), so before release the release builds of the change and of the parent of task 11's commit run `compute-review-scope` for each spec below `done` and `check-unreviewed-code` at the change's commit, and the commit landing the measurement states, per spec, the paths that moved into or out of its scope and the paths newly owed. The emulation in the spec's Motivation gives the expected figures, and each figure names a pushed commit (`.ductus/docs/agents/developing-ductus.md` §Measuring a run's cost).

**Cost:** for each commit with two or more claimants, two tree lookups per claimant for the `tasks.md` blob ids and, when they differ, two blob reads and two parses; with no box checked, one configuration lookup in the commit's tree, one parse per configuration blob, and the summary's match, then with no tag one `spec.md` blob read per claimant in the parent's tree and one `plan.md` read per claimant below `done` in the commit's tree. A commit with no claimant adds the same configuration lookup and match. Measured at `399c0616e` over the single-parent code commits since 2026-10-01 (spec Resolved Questions), 170 had two or more claimants and no box checked and 333 no claimant, of 3,458 commits. The plan rule's reads are as before: a walk meeting a commit with no claimant lists each version of the spec root once and reads each version of a spec directory's `spec.md` and `plan.md` once, kept by tree id (AC19). Measured with `check-unreviewed-code --since` over 150 first-parent commits, one run of each release build in a scratch clone: to `5554ef0d`, 231 s and 29 commits reporting before AC19 against 228 s and 29 with it, and to `b6c43d6f`, 222 s and 29 against 218 s and 29. The `done` spec walk reads its claims from the memo it shares across a `--since` walk, diffing each commit in a `done` spec's window that names no spec on disk: one run at `c826dfd4`'s history, 82 subjects, took 2.90 s before that read and 3.37 to 3.38 s with it, three runs of each release build alternating in a clone (083's review, 2026-12-02). `spec_ownership` reads the diff of each commit no spec claimed by its subject or a directory: 548 more of the 5,407 commits at `2a715b4c` than before AC17 (counted by 083's review over every commit `git log --name-only --no-renames 2a715b4c` lists, a commit counted when neither a spec its subject's leading `kind(scope)` named nor a spec directory its paths touch had a directory under `specs/` at `2a715b4c`), about 0.86 s a walk at the 1.57 ms a diff 086's `spec.md` records under Cost, an estimate, not a timing. A walk's wall time with the tag is measured by task 16. A fold below `done` adds to `FoldTest::brought`'s walk a diff of each such commit, and a project with no fold pays nothing, as this repository has (`git log --format= --name-only --no-renames dd387df2 -- specs` found no branch-scoped directory in 5,430 commits).

**`BE-COMPAT-001`**, within major version zero, against 0.67.1, since the tree-only rule of tasks 11 to 13 never shipped: breaking. No field is added, removed or retyped, but for the same history a commit whose subject named a spec and whose tree decides otherwise now goes by its directory, box or plan, so an open spec's `scope`, `excluded`, `review-owed` and `commits-unclaimed`, and `check-unreviewed-code`'s report, change, as the `runtime/CHANGELOG.md` entry marks it. The `[review] commit-tag` key is additive: a project with none reads the default, which reads the spec the released rule read first. AC17, AC18 and AC19 were breaking the same way when they landed.

### Result fields

`ComputeReviewScopeResult` in `runtime/src/schema/primitives.rs` carries `commits-examined` and `commits-unclaimed`, both `Option<usize>`, omitted when `None` and inline in both forms like `scope-count`; they are counts, so the lists file is unchanged. **`BE-COMPAT-001`:** additive: two optional response fields, absent with no window, and one Summary line, so a consumer reading either as before reads it unchanged. **`BE-SCHEMA-002`:** the result's published schema is derived from `ComputeReviewScopeResult` (`#[derive(JsonSchema)]`, served through `runtime/src/mcp/mod.rs`), its single source.

### The Summary line

`write-review`'s `resolve_scope` in `runtime/src/primitives/write_review.rs` calls `compute_review_scope::compute` with the run's diff base and returns the counts beside the scope count and `excluded`. `report_summary` appends `{unclaimed} of {examined} commits in the window left a path to no spec.`, or `The scope had no window, so no commit was examined.` when the counts are `None`. The record's frontmatter gains no field, and the `WRITE_REVIEW` description states the line. 020's data model lists `## Summary` among the body sections without fixing its lines (its **Body sections (in order)** table's row reads only `Always`), so it needs no edit.

### Where the shape is documented

066's data model, section `compute-review-scope`, is the result's documented host contract, so the two fields are documented there, and its **Size** paragraph's file-form bytes, which grew with the two inline counts, were re-measured with the release binary by the method that paragraph states. A blockquoted signpost in each affected spec's `spec.md` links back to 083, the link `check-review-gate`'s cross-spec-impact check reads (`links_back` in `runtime/src/primitives/check_review_gate.rs`), and as a blockquote it induces no `dependencies:` edge (`DERIVE_DEPENDENCIES` in `runtime/src/schema/descriptions.rs`).

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `runtime/src/primitives/commit_tag.rs` | Create | `Template`: parse, the default, and the tag a summary carries (AC24) |
| `runtime/src/primitives/mod.rs` | Modify | The `commit_tag` module, and the error a malformed template halts with |
| `runtime/src/primitives/commit_attribution.rs` | Modify | `marked`, `done_before` and `tagged`; `SpecShare::split` by them; the per-commit template memo; `may_claim`, `may_give` and `belongs_to` name the tag's spec (AC20, AC21, AC25 to AC27) |
| `runtime/src/primitives/code_rule.rs` | Modify | `commit-tag` in `RuleReview`, validated by `CodeRule::strict`; `config_in` shared (AC25) |
| `runtime/src/schema/config_keys.rs` | Modify | `commit-tag` among the `[review]` keys, and its registry tests (AC29) |
| `runtime/src/primitives/compute_review_scope.rs` | Modify | Fixtures for AC20, AC21, AC26 to AC28 and the AC17 to AC19 directions; `FoldTest::brought` reads `tagged`; the doc comment naming 081's AC10 |
| `runtime/src/primitives/check_unreviewed_code.rs` | Modify | Fixtures: a swept `done` spec reports nothing, a tagged path is reported under its `done` spec (AC20, AC21, AC27) |
| `runtime/src/primitives/spec_ownership.rs` | Modify | Tests the tag flips |
| `runtime/src/primitives/diff_cross_spec.rs` | Modify | Tests and comments the tag flips |
| `runtime/src/primitives/brief_re_read.rs` | Modify | Comments stating a subject attributes nothing |
| `runtime/tests/fix_rounds.rs` | Modify | A mid-round fix tagged to the spec stays in its round |
| `runtime/src/primitives/read_tasks.rs` | Modify | Checked box lines counted by text, beside `unchecked_lines` |
| `runtime/src/primitives/write_review.rs` | Modify | The Summary line of the window's counts, and its tests |
| `runtime/src/primitives/write_review/project_record.rs` | Modify | Its test asserting the Summary line |
| `runtime/src/schema/primitives.rs` | Modify | `commits-examined` and `commits-unclaimed` on the result |
| `runtime/src/main.rs` | Modify | `HOW_A_COMMIT_IS_CLAIMED` states the tag's two ties |
| `runtime/src/schema/descriptions.rs` | Modify | `COMPUTE_REVIEW_SCOPE` and `CHECK_UNREVIEWED_CODE` (AC17, AC26, AC27) |
| `runtime/tests/mcp.rs` | Modify | The pin of what both descriptions state |
| `runtime/tests/config_unknown_keys.rs` | Modify | `commit-tag` read as a known key |
| `scripts/mutation/scope-attribution.py` | Modify | Mutants for AC20, AC21 and AC24 to AC28, anchors the change moved |
| `scripts/mutation/reviews-follow-what-changed.py` | Modify | Anchors the change moved |
| `scripts/mutation/unreviewed-code-084.py` | Modify | Mutants for `may_claim` naming the tag's spec, anchors the change moved |
| `scripts/mutation/commit-counts.py` | Modify | AC17's mutants, and anchors the change moved |
| `scripts/mutation/project-record-084.py` | Modify | Anchors the change moved |
| `scripts/mutation/spec-ownership-086.py` | Modify | Anchors the change moved |
| `runtime/CHANGELOG.md` | Modify | Unreleased entry against 0.67.1, breaking within 0.x |
| `docs/configuration.md` | Modify | `[review] commit-tag` (AC29) |
| `framework/bootstrap/ductus.md` | Modify | §Project Configuration's commented `commit-tag` (AC29) |
| `framework/commands/review.md` | Modify | Inputs names `[review] commit-tag` (AC29) |
| `framework/commands/implement.md` | Modify | The `--auto` bullet and step 7 point at the commit step |
| `framework/reference/implement.md` | Modify | Step 8 is the commit step; its box decides whatever the tag (AC30) |
| `framework/reference/review.md` | Modify | §Window and coverage states the tag rule (AC30) |
| `specs/079-review-and-analysis-work-converges/spec.md` | Modify | AC6 points at 083; Behavior, Edge Cases and signpost (AC22, AC30) |
| `specs/079-review-and-analysis-work-converges/plan.md` | Modify | Passages stating the subject rule (AC30) |
| `specs/081-reviews-and-checks-follow-what-changed/spec.md` | Modify | AC9 and AC10 deleted, AC13 trimmed; Behavior, Edge Cases, signposts (AC22, AC30) |
| `specs/081-reviews-and-checks-follow-what-changed/plan.md` | Modify | Passages stating the subject rule (AC30) |
| `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` | Modify | Signpost, Behavior; reference to 081's AC10 (AC30) |
| `specs/084-reopen-for-owed-code-review-every-code-change/plan.md` | Modify | Reference to 081's AC10; passages stating the subject rule |
| `specs/086-review-records-hold-only-what-their-scope-judged/plan.md` | Modify | `may_claim`'s reading (AC30) |
| `specs/020-code-review/spec.md` | Modify | Signposts (AC30) |
| `specs/019-config-decisions/spec.md` | Modify | Signpost linking back to 083 for `[review] commit-tag` |
| `specs/022-deterministic-runtime/spec.md` | Modify | Signpost linking back to 083 for the registry's key |
| `specs/066-audit-records-and-the-completion-gate/data-model.md` | Modify | The two fields and the re-measured Size figures; `commits-unclaimed` counted path by path, a tag claiming |
| `specs/066-audit-records-and-the-completion-gate/spec.md` | Modify | Signpost linking back to 083 |
| `specs/051-branch-scoped-spec-numbering/spec.md` | Modify | Signpost linking back to 083 for AC18 and AC28 |

## Trade-offs

- **A data model of 083's own** was rejected: 066's data model documents the result's host contract, and a second would put it in two specs.
- **A plan rule in `compute-review-scope` and `check-unreviewed-code` alone** was rejected: fix rounds (`SpecShare` in `runtime/src/primitives/fix_rounds.rs`), `spec_ownership` and `project_share` read the same answer, `Attributor::claims`, and two answers would let a path be one spec's in its scope and the project's in its record.
- **Matching a box within its task, through `parse_tasks`,** was rejected: what `tasks.md` owes is read by line under any heading (owner, 2026-11-06), and a box under a heading `parse_tasks` reads as no task would mark nothing.
- **Counting after credit** was rejected (Resolved Questions): the count would fall to zero after one crediting review.
- **Computing `marked`, `done_before` and `tagged` for every commit** was rejected: a commit one directory claims gives that spec every path whatever it marks or names, so only a commit the tree leaves open pays the reads.
- **The template on `CodeRule`, read through `CommitRules`,** was rejected: `CodeRule` says what is code, and four of `Attributor`'s callers build none, so `Attributor` keeps its own memo, keyed by the same configuration blob.
- **Validating the template in `Attributor::at_tree`** was rejected: `check-unreviewed-code` builds one for each commit a `--since` walk checks, so one malformed template committed once would halt every later walk, where 081's pins are strict only at the commit a primitive ends at.
- **Limitation:** a task's code committed without its checked box, by hand or before its tick, goes to its spec only for each path one open plan lists or, untagged by another spec, its tag gives; the count reports the rest, which owes the project record's review (spec 084).
- **Limitation:** a commit marking a box in one spec gives that spec every other claimant's code outside their directories, whatever its tag; the plans do not split it (Resolved Questions).
- **Limitation:** a commit one `done` spec's directory alone claims gives it every path, so a commit sweeping a lone `done` spec with no box checked gives it the code whatever its tag (spec Edge Cases): extending AC21 to one claimant would take 20 of the 32 such code commits since 2026-10-01 away from the spec whose own review or record they carried.
- **Limitation:** a review's fix committed mid-round that touches no spec directory stays in that round's re-read only when its tag names the spec or the spec's plan alone lists its paths; an untagged one leaves it for the project record's review. No path goes unread either way.
- **Limitation:** an adopter's commits from before it sets `[review] commit-tag` are read by the default, which matched none of its subjects (spec Motivation), so the tree alone attributes them.
- **Limitation:** staging only the task's paths cannot keep another session's hunks out of a file both sessions edited, since `git add -- <path>` stages the file's whole content (`git help add`). Isolating edits stays `git worktree`'s job (§concurrent-features).

## Cross-spec impact

- **079 — Review and analysis work converges** owns the scope composition its AC6 states; AC6 keeps that and points at 083, and its Behavior, Edge Cases and plan state the tag rule or point at 083. 079 is `in-progress` and worked by another session, so the edit is agreed with that session; its signpost links back to 083.
- **081 — Reviews and checks follow what changed** loses AC9 and AC10 and keeps AC13's `unread` rule, the way asked of the operator (task 14); its Behavior, Edge Cases and plan point at 083, and its signposts link back to 083.
- **084 — Reopen for owed code, review every code change** owns `check-unreviewed-code`, whose description and report change; its signpost, Behavior and references to 081's AC10 are corrected, and its signpost links back to 083.
- **086 — Review records hold only what their scope judged** keeps its first-review rule; its plan's account of `may_claim` states the tag, and its signpost links back to 083.
- **019 — Config decisions** and **022 — Deterministic runtime** own `docs/configuration.md` and the configuration-key registry, which gain `[review] commit-tag`; each gets a signpost linking back to 083.
- **020 — Code review** and **051 — Branch-scoped spec numbering** keep their signposts to 083, 020's restated with the tag rule and 051's naming AC28.
- **066 — Audit Records and the Completion Gate** documents `compute-review-scope`'s result, which keeps its fields, `commits-unclaimed` now counting a tagged path as claimed; its signpost links back to 083.

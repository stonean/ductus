# 066 — Audit Records and the Completion Gate Plan

Implements [066 — Audit Records and the Completion Gate](spec.md).

## Overview

The primitives this spec specifies were built under 022 before `08f0b199` split them out, whose message lists them; the work moves their contract here — the scenarios, the data-model sections for the seven primitives, and the acceptance criteria — gives two primitives the documented shapes they never had, and records the bounded-result and review-scope changes made since.

## Technical Decisions

### One subject per spec, and the dependency runs one way

066 holds the two audit records and the gate that reads them; `067-analyze-and-audit-checks` holds the checks whose findings feed the analyze record. 066 depends on 022 for the parser, the protocol, the severity tiers and the shared helpers, and 067 depends on both. 066 and 022 link 067 only in blockquote signposts, which make no `dependencies:` edge, and 022 names 066 only in prose, so `derive-dependencies` sees `067 → 066 → 022` and no cycle (`traverse-deps` over this spec reported `cycles: []` at `5fd60a9a`).

### Scenarios move with `git mv`

Each scenario is moved, not copied, so its history follows it and the rename is visible in the log. A scenario changing contracts in two specs moves with the one whose contract its Behavior mostly changes and is not split. Its `section:` is remapped to a heading of this spec, and its links into 022 become `../../022-deterministic-runtime/` paths.

### The data model states shapes and field meanings

The sections moved from 022 keep every argument and result shape and every field meaning, and drop the rationale their scenarios already state, pointing at the scenario instead. `compute-review-scope` and `process-waivers` gain their first documented shapes, taken from `runtime/src/schema/primitives.rs`.

### The routing gate keeps offering 022

`derive-routing-candidates` offers the lowest-numbered spec whose plan claims a `runtime/` path (`runtime_home` in `runtime/src/primitives/derive_routing_candidates.rs`), which stays 022, so work naming one of these primitives is offered there first. Which of 022, 066 or 067 owns a primitive is the routing decision, stated in `AGENTS.md`'s routing entry. Listing this spec's runtime files below is what scopes its review.

### Freshness paths go to a file past the read size

`RecordFreshness.paths` is the only list in a freshness answer that grows with the tree (`RecordFreshness` in `runtime/src/schema/primitives.rs`, whose `Stale` variant alone carries a list): `write-review`'s result otherwise carries only the three departure lists 073 added, bounded in the same call (073's `e6dc9fdc` and `4bbdeab9`), and `check-review-gate`'s message already shows three paths and a count (`render_paths`' `SHOWN` in `check_review_gate.rs`). Both results use `bounded_lists::place`, the mechanism `scope-results-have-a-bounded-size` settled, with their own list key `analyze-stale-paths` and its `analyze-stale-paths-count` inline in both forms.

- **Past the read size, a `stale` freshness carries no `paths` key.** A computed `stale` always holds a path, so the key is skipped when empty (`skip_serializing_if` on `RecordFreshness::Stale.paths` in `runtime/src/schema/primitives.rs`) and the file form never reads as a short complete list; `state` still says `stale`, and `form`, `lists-file` and the count say where the list is. Rejected: a fixed cap on the list, which hides paths, and a separate field beside an intact `paths`, which would leave the maximum unbounded.
- **`write-review` bounds its whole result** in one `bounded_lists::place` call (`bound_lists` in `write_review.rs`): its file holds `analyze-stale-paths` and, since 073's `e6dc9fdc` and `4bbdeab9`, `malformed-departures`, `superseded-deferrals` and `departure-notices`, each key present even when empty. It has written `review.md` by then, as `rewrite-spec-links` has written before it bounds (`runtime/src/primitives/rewrite_spec_links.rs`). A result with none of the four lists to move reads no setting, so a malformed `[artifacts] read-size-bytes` halts `write-review` only when a list is to be bounded, and its constitution resolution stays the unmeasured one it shares with `write-analysis` (055's `write_review_and_write_analysis_keep_the_unmeasured_resolution`, in `runtime/src/primitives/resolve_constitutions.rs`, sets the analysis record aside before its `write-review` call, since a stale one would otherwise make the call read the malformed size it uses as its lever).
- **`check-review-gate` carries the list beside its message** (`analyze-stale-paths`, absent when empty and in the file form) and holds it in the same file as `violations` and `cross-spec-impact`.

**`BE-COMPAT-001`:** breaking for a result past `[artifacts] read-size-bytes`, as 063's plan classified its own: a list that was inline at `ductus-v0.59.11` is absent inline there, held whole in the file `lists-file` names. That is `compute-review-scope`'s `scope`, `modified-since` and `plan-affected` and `diff-cross-spec`'s `cross-spec-paths` (`65ec2d7f`, scenario `scope-results-have-a-bounded-size`), `process-decisions`' `matched`, `expired`, `retained` and `notices` (`80b43a11`, `process-decisions-results-have-a-bounded-size`), whose `retained` it holds there in either form since `fdc6d3c1`, and a stale `analyze-freshness`'s `paths` in `write-review` (`8f9ab6d6`, `freshness-results-have-a-bounded-size`). Additive: `form`, `lists-file`, each list's count, and the lists added since that tag, `compute-review-scope`'s `deleted` and `excluded` and `check-review-gate`'s `analyze-stale-paths`. `check-review-gate`'s `violations` and `cross-spec-impact` were bounded by 080's `ece1ed5a`, and `process-waivers`' lists by 073's `8f07204b`. It ships with the pending minor bump.

### The gate contains each path it builds from a `cross-spec-impact:` slug

`classify_cross_spec_entry` (`runtime/src/primitives/check_review_gate.rs`) contains the affected spec's `spec.md`, its `scenarios/` directory and each scenario with `validate_contained` before it probes, lists or opens them (`BE-INPUT-004`; the *Paths drawn from committed text* bullet of `specs/022-deterministic-runtime/plan.md` §Path arguments: a lexical screen, then canonical containment), listing no scenario until every one is contained so the verdict never depends on directory order. `parse_feature_dir` (`runtime/src/primitives/mod.rs`) rules out an absolute name. It also admits a `..` inside a sequential slug since 051's task 40 reads a sequential slug holding a `.`, so `validate_no_traversal` screens the entry beside it, and an entry such as `050-x/../../elsewhere` stays `target-missing` and is never read. Neither rules out a `/` inside a sequential slug, which `validate_contained`'s per-component symlink check covers (its doc comment in `runtime/src/primitives/mod.rs`; the `classify_cross_spec_entry` doc comment says "Neither rules out a `/` inside the slug"; the test `a_traversing_entry_shaped_as_a_sequential_name_reads_nothing` in `runtime/src/primitives/check_review_gate.rs` drives `050-x/../../../elsewhere-dotted` through both screens). A path that leaves the project is a fifth per-entry state, `outside-project`, with the link in the entry's new optional `detail`: it holds `done` as `undischarged` does, since nothing proved a back-link, and it is a state of its own because the remedy is replacing the link, not adding a signpost. Rejected: reading it as `undischarged`, whose guidance (the `guidance` string in `check_review_gate.rs`, "Record the change in each affected spec with a signpost linking back to {feature}", asserted by the test that checks `guidance.contains("signpost linking back")`) says to add a signpost, and `target-missing`, a typo. `check-artifacts`' cross-spec-impact-drift family inherits the state and says so in its message (`runtime/src/primitives/check_artifacts.rs`).

**`BE-COMPAT-001`:** `check-review-gate`'s `cross-spec-impact[].state` gains `outside-project`, a new value of a response enum the schema does not document as open to new values, and the entry gains the optional `detail`, omitted when absent. The value is **breaking**; the field is additive. It ships with the pending minor bump (pre-1.0, the compatibility boundary).

### The two record writes are guarded (`BE-TXN-002`)

`write-review` and `write-analysis` each take a `ReadSnapshot` of their record before any helper reads its lists, and rename the regenerated record over it with `write_if_unchanged` (`runtime/src/primitives/mod.rs`; the lock and its bounds are `specs/022-deterministic-runtime/plan.md` §Compare before persist, the helper 041's `3e3707fa`). A record written in between is kept and the call fails with `changed-since-read`; `/ductus:review` and `/ductus:analyze` re-run the write from the run's argument files, which reads the record again (step 11 of `framework/commands/review.md`, step 21 of `framework/commands/analyze.md`). The owner closed the class by fixing each owner's primitives rather than waiving them (`b88a8404`, 2026-11-16). Rejected: plumbing the snapshot's text into each reader, since a change after the snapshot refuses whichever helper read it.

**`BE-COMPAT-001`:** a write that used to succeed over a record changed since its read now fails with the new operational error `changed-since-read`, **breaking** at the call's contract, shipping with the pending minor bump alongside 041's.

### A stripped line-number citation is a mechanical edit (AC6)

`line_citations` (`runtime/src/primitives/line_citations.rs`) holds the one definition of a line-number citation, which `067-analyze-and-audit-checks`' `line-number-citations` family reads as well. A citation is a `:N`, `:N-M` or `:N:C` suffix after a path token that is not a host, or a `#LN` or `#LN-LM` anchor after any path token. A host is a URL's authority, a token opening `//` after a scheme's colon with no `/` past it, or the host of a `user@host`, a token after `@` holding no `/` (`names_a_host`): its `:N` is a port, while a path past the authority or after a bare colon names a file, whose `:N` is a citation, since 067's AC5 exempts none (task 35). The token must end in an extension and, when it holds no `/`, in one from the module's closed list of source and text extensions, so a host and port such as `db.internal:5432` is not a citation (owner decision, 2026-11-17). A host whose last label is also a listed extension, such as `docs.rs` with a port, still reads as one, since `rs` is in `EXTENSIONS` and no list can tell the two apart. `find_set_apart` reads a third form, an inline code span holding only such a suffix, which only the check reports: removing one deletes a span, so it is no strip.

- **`mechanical_sweep`'s `pair_run` compares each removed line with its citations stripped against the added line.** A line whose only change strips one or more of its citations, each kept or stripped on its own (`strips_to`, which tries each citation both ways up to `MAX_ONE_BY_ONE` in a line or item and past that counts only a whole strip), adds no rewrite (owner decision, 2026-11-18). Beside another change on the line, a `:N`, `:N-M` or `:N:C` strip, which stays one token, is judged on that change alone; an anchor or an en-dash range splits into tokens and makes the line a rewrite, the conservative direction. Adding or renumbering a citation is still a rewrite, since only the removed side is stripped.
- **The one index is read in three places**, the analysis record's freshness (`analyze_subjects::freshness_of`) and the review record's digest (`analyze_subjects::review_freshness`, called from `compute_review_scope::contracts_against_digest`), both through `exempt_renames`, and since `135308b3` the review record's criterion verdicts, a text at a time through `SweepIndex::respells`, so the strip is exempt in each. `compute-review-scope` reads it only for the contracts the review record's digest says changed: a strip-only commit inside the window still lists its files, as a rename sweep's does (owner decision, 2026-11-18). The index describes committed trees, so freshness keeps a path whose working tree differs from its `HEAD` blob in what the digest covers, line endings and `spec.md`'s criterion ticks aside (`exempt_renames` in `runtime/src/primitives/analyze_subjects.rs`).
- **Stored rule verdicts (082) are not exempt.** They compare raw digests (`design_subjects_match` in `runtime/src/primitives/rule_verdicts.rs`), so a stripped spec's next analysis judges its rules again.

Rejected: an extension-free definition, which would make removing a port from a host in a requirement a mechanical edit and have the check flag every host and port; and matching only tokens with a `/`, which would leave every bare-filename citation.

**`BE-COMPAT-001`:** the change is to two verdicts for an input they already accepted: the analysis record's freshness and `compute-review-scope`'s digest route read a strip-only change as current. Task 35's narrowing is breaking within major version zero: `check-artifacts`' blocking `line-number-citations` family reports a citation in a URL's path or after a bare colon, which it read clean, and a strip of one becomes mechanical; no field or enum value changes. No field, type, default or enum value is added, removed or changed, so the schema does not change and none of the rule's breaking cases applies; it ships with the pending minor bump.

### The unexamined reasons are a closed set (AC2, `680e4739`)

`write-analysis` refuses an `unexamined-by-reason` reason outside the three classes of the data model's table, on every path, before it reads or writes the spec or its records (owner decision, 2026-11-18). A reason outside them falls in no class, so a reader could not tell a gap from an exclusion. The runtime holds the set once, as `UNEXAMINED_REASONS` in `write_analysis.rs`, and `the_reason_list_is_the_data_models_table` holds it equal to the table, which `runtime.yml` therefore triggers on. The two reasons the writer derives from the `[constitutions]` registry are refused from a caller, since they are never accepted.

**`BE-COMPAT-001`:** a call that recorded an unknown reason now fails, naming the argument `unexamined-by-reason`, **breaking** for such a caller; the reasons the exec walker and `/{project}:analyze`'s steps supply, read from each emitter at `680e4739` (`check-artifacts`, `resolve-anchor`, `check-rule-ids` and the walker's tally), are all in the set. It ships with the pending minor bump.

### Criteria are judged in review, and the gate judges nothing (`ef3e8751`, `66203361`, `c3ff0a51`, `e0de7982`)

Scenario `criteria-are-verified-in-review` moves the pipeline's only check of code against acceptance criteria from `/{project}:implement`'s completion gate into `/{project}:review` (owner approval, 2026-11-18).

- **A criteria step beside the five passes, not a sixth pass.** `/{project}:review` runs `verifyCriteria` after its passes, in the same subagent, over every criterion of the spec, reading the code a criterion's claim names wherever it lies; the scope and its window are unchanged. A dimension-restricting flag restricts the passes only. Rejected: a sixth pass, which would falsify the live claims of "five passes" or "five dimensions" outside the review records, 020's AC12 and AC16 among them, for no behavior the step lacks.
- **The verdict writes the tick.** Each verdict drives one `mark-criterion` call with `checked` set to `met`, so review ticks a met criterion and unticks a not-met one; the exec walker's `mark-criterion` binding applies every verdict of the `llm:verifyCriteria` response, one call each by the index its request listed, except a not-met verdict on a spec `read-spec` reported `done`, which it leaves (spec 084), and binds the same verdicts as `write-review`'s `criteria` (`mark_each_verdict` in `runtime/src/interpreter/mod.rs`). A call `mark-criterion` refuses, a `spec.md` changed under it among them, leaves its criterion as it was and is reported in `criteria-marked` beside its verdict, as its `index`, `met` and `refused` error, and the walk marks the next verdict rather than halting with the earlier ones ticked (task 35). `/{project}:review`'s Scope Boundaries add `spec.md`'s criterion checkboxes to what it writes.
- **`write-review` records the verdicts.** It takes `criteria`, one verdict per criterion addressed by label or index, reads the criteria from `spec.md` itself, and derives `criteria-judged`, `criteria-met`, `criteria-not-met` (each not-met criterion's label) and `criteria-verdicts` (each met criterion's label and the sha256 of its text, tick and label normalized). A not-met verdict sets `blocking`, so `holds_done_until_reviewed` (`check_review_gate.rs`) holds the record and the next window does not move; a verdict addressing a criterion `spec.md` lacks is refused.
- **`review-owed` reads the criteria.** `compute-review-scope` reads `review-owed: true` while `spec.md` holds an unticked criterion, or a ticked one whose digest is not among the record's `criteria-verdicts`, whatever the window holds, and names each in `criteria-owing`. A record without `criteria-verdicts` holds no verdict, so a spec's first reopening after this lands owes a review.
- **The gate checks ticks deterministically.** `check-review-gate` blocks `unticked-criterion` directly after `unchecked-task`, reading the criteria through the parser `read-spec` shares.
- **`/{project}:implement`'s completion gate loses its criteria steps** (`read-spec`, `verifyCriteria` and `mark-criterion`); `verifyCriteria`'s request and response shapes are unchanged and move with the step to review.

**`BE-COMPAT-001`:** breaking: `check-review-gate`'s `blocked-by` gains `unticked-criterion`; `ductus exec implement` no longer sends `verifyCriteria`, and `ductus exec review` does; `review-owed` reads true where it read false. Additive: `write-review`'s `criteria` argument and the record's four fields, and `compute-review-scope`'s `criteria-owing`. It ships with the pending minor bump.

### A commit after the scope was resolved refuses the write (`c6aa33df`)

Scenario `a-commit-after-the-scope-was-resolved-refuses-the-write` closes a false credit an adopter's report against 0.61.0 found, which its Context records: `write-review` re-derives the scope at write time, so a commit landing mid-review joined a scope no pass read, and a record whose `reviewed-against` was the write-time `HEAD` let another spec's window take that commit's paths as read (spec 081).

- **`reviewed-against` is the scope's head.** `compute-review-scope` returns `head`, the commit its committed part was resolved against, and `/{project}:review` passes it as `reviewed-against`, so the record's window, `diff-base` to `reviewed-against`, ends where what the passes saw ends. No new argument: the field already meant the commit the review ran against.
- **The guard sits in `resolve_scope`.** `write_review::moved_scope::refuse_a_moved_scope` runs where the write-time scope is derived, so it reads exactly the entries the record counts. It walks the commits after `reviewed-against` up to `HEAD` and takes each one's own paths through `commit_attribution::Attributor::claims`, the reading `compute-review-scope` uses, so a merge contributes only what it changed itself. It refuses while one of them changed a scope entry. The refusal's size is bounded whatever moved (`BE-PAYLOAD-001`; the agent's recommendation, adopted by the operator, 2026-11-22): it names how many scope paths moved, the first three, each with up to three of the commits that changed it as a short sha and a subject cut at 72 characters, then how many paths more, and `git log --relative --name-only --format= {reviewed-against}..HEAD`, the command that lists each path every later commit changed, project-relative, a superset of the moved paths the refusal counts, read against the scope (the agent's recommendation, adopted by the operator, 2026-11-22, over `git diff --name-only`, which prints repository-root paths in a project below the work tree's root and leaves out a path a later commit reverted, as both commands showed on a repository built in 066's second review (commit 4517dd74) and as AGENTS.md's Gotchas bullet "A command source parses paths only from git output whose shape no user setting changes" says of `git diff` without `--relative`). Its remedy reads each moved path as well as each path a re-run of `compute-review-scope` adds, since a moved path the scope already held is not added by the re-run. A commit changing no entry refuses nothing, since nothing the passes should have read moved.
- **An unresolvable `reviewed-against` is an argument error.** A sha naming no commit, or one `HEAD` does not descend from, is refused rather than read as an unmoved scope. A spec with an empty `diff-base` derives no scope and is not checked: no path in an empty scope can move, and a record whose `diff-base` names no commit states no window, so the scenario states the exemption rather than the code validating `reviewed-against` there too (the agent's recommendation, adopted by the operator, 2026-11-22).

**`BE-COMPAT-001`:** breaking: `write-review` refuses a `reviewed-against` naming no commit and a write whose scope a later commit moved, where it wrote before. Additive: `compute-review-scope`'s `head`. The test fixtures that passed a placeholder sha now pass the fixture's `HEAD`.

### A write result states what it wrote (`c6aa33df`)

Scenario `a-write-result-states-what-it-wrote`, from the same report: each record writer's result carries the counts its record holds, so a caller reconciles the record without reading it back.

- **`write-analysis` returns its tier counts as written.** `hard-fail` and `blocking-findings` are the outstanding counts the writer derives, net of the live findings a deferral releases; `advisory` is the count the run passed, which the record renders as given. Each is the value the record renders, so the two derived counts are never the arguments.
- **`write-review` returns `excluded`, `unread-count` and `decisions`.** `excluded` is the count its `excluded` field holds, `unread-count` the entries of its `unread`, absent when the run stated none, and `decisions` the entries of the `decisions:` list it wrote, so a stored decision this write dropped shows as a count below the one the caller expects.
- **Counts only.** No list joins either result, so neither result's bound under `[artifacts] read-size-bytes` changes.

**`BE-COMPAT-001`:** additive: six result fields.

### A mechanical sweep leaves a criterion's verdict standing (`135308b3`)

087's `2086cf6e` moved a procedure file and swept its path through 92 referrers (the files `git grep -l` found holding the old path, as `2086cf6e` records), 071's ticked AC17 among them, and `compute-review-scope` then read `review-owed: true` for 071, `done`, with `criteria-owing` AC17 at the head that task pushed, where at `1ffaf951`, before the sweep, it read `false` (as `b2e953c7`, which reopened 066 for the work `135308b3` delivered, records), though §drift-prevention reads a mechanical sweep as no change. A criterion's verdict is kept by the digest of its text, which the sweep moved.

- **A swept criterion keeps its verdict.** `criterion_verdicts::owing_in` leaves out of `criteria-owing` a ticked, labelled criterion whose text at the commit finishing the newest run that read its scope has its digest among the record's `criteria-verdicts`, whose text on disk is its text at `HEAD`, and which differs from that judged text only as the mechanical sweep of the window between the two commits respells it (`SweepIndex::respells`: the rule `changed_beyond_spelling` applies to a file's lines, applied to one text, its tokens paired one for one, a removed line-number citation no rewrite, and each rewrite repo-wide or following from one).
- **The base is the commit finishing the run, not `reviewed-against`** (the agent's recommendation, adopted by the operator, 2026-11-27). That commit, which `compute_review_scope::last_review_commit` finds, holds `spec.md` as the run's verdicts judged it, a criterion the run corrected included, which `reviewed-against`, the head of the scope the passes read, does not; and a rebase can leave `reviewed-against` naming no commit, as it does 071's, while the commit finishing the run is found from history. One index serves the whole window, as the analysis record's freshness and the review record's digest read theirs. Its cost: the pair stays repo-wide only while at least two files' changes over the window are that substitution alone, a count that only falls as `HEAD` moves (33 of the 71 files the sweep touched over 071's window were changed by it alone, as `135308b3` counted them on 2026-11-27), and below two the criterion owes a review again, the conservative direction. Rejected: an index per commit that changed the criterion, which does not decay, for its walk and a second shape of window beside the other two readers'; and `reviewed-against` as written, which leaves 071 owing.
- **Whatever cannot vouch owes.** A criterion with no label has no earlier text to find; no run, a held one, a history cut short, an unreadable tree, `spec.md` or diff, and an edit on disk the committed index never saw each leave the criterion owing, never owing nothing. A failed walk here owes a review rather than failing the call, since a `--since` call reads no history for its base.
- **Cost.** Only when a ticked criterion's digest is not among the verdicts: one more walk of `HEAD`'s history by `last_review_commit`, which `compute-review-scope`'s base already walks without `--since`, two `spec.md` blob reads and one markdown diff over the window. A criterion every verdict holds costs nothing new.

**`BE-COMPAT-001`:** a verdict changes for an input `compute-review-scope` already accepted: a ticked criterion a sweep alone changed no longer appears in `criteria-owing` or makes `review-owed` true. No field, type, default or enum value changes, so none of the rule's breaking cases applies.

### The gate reads the spec body's open questions (AC7, task 33)

`check-review-gate` held a spec-body open question only through `analysis.md`, as `check-artifacts`' `spec-integrity` finding, gating at every status but `draft` (`framework/reference/analyze.md` §Spec integrity (blocking): `clarified` or later must have none); a deferral of that finding to another spec's unfinished work clears the record's `blocking`, and the gate then passed with the question standing (`9aba6d1c`'s message holds the probe). The gate reads the body itself, as check 2 reads a scenario's (the agent's recommendation, adopted by the operator, 2026-11-30).

- **The first part of check 2, `spec-open-questions`.** `spec_question_block` (`check_review_gate.rs`) counts with `read_spec::parse_open_questions`, the parser `read-spec`'s count uses, over the body `run_with_lint` already splits, so the gate blocks on the questions `/{project}:target` shows (`framework/commands/target.md` step 9's open-question count, loaded by step 6 from `read-spec`'s `open-questions`) and a placeholder is none. It reads after the markdown lint and ahead of `scenario-open-questions`, since spec 046's Precedence paragraph names a question in the body the more upstream defect, and so ahead of every record check, where no record, deferral or waiver can release it. It takes no number of its own, since the data model's check numbers stay.
- **Cost, and nothing retired.** One parse of a body already in memory: no file read and no git call. `spec-integrity` stays, since `/{project}:analyze` reports the inconsistency at every status but `draft` on every run (its step 8's `check-artifacts`), where this check reads only at the gate.

**`BE-COMPAT-001`:** breaking: `check-review-gate`'s `blocked-by` gains `spec-open-questions`, and a spec whose body holds a question no longer passes. It ships with the pending minor bump.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `specs/066-audit-records-and-the-completion-gate/spec.md` | Create | The spec |
| `specs/066-audit-records-and-the-completion-gate/data-model.md` | Create | The seven primitives' shapes |
| `specs/066-audit-records-and-the-completion-gate/scenarios/*.md` | Move | The scenarios moved from 022 |
| `runtime/src/primitives/compute_review_scope.rs` | Specify | `compute-review-scope` |
| `runtime/src/primitives/process_waivers.rs` | Specify | `process-waivers` |
| `runtime/src/primitives/process_decisions.rs` | Specify | `process-decisions` |
| `runtime/src/primitives/decisions.rs` | Specify | The `decisions:` reader the classifier and both writers share |
| `runtime/src/primitives/write_review.rs` | Specify | `write-review` |
| `runtime/src/primitives/write_analysis.rs` | Specify | `write-analysis` |
| `runtime/src/primitives/check_review_gate.rs` | Specify | `check-review-gate` |
| `runtime/src/schema/primitives.rs` | Specify | The result fields `RecordFreshness.paths`' bound adds |
| `runtime/src/primitives/analyze_subjects.rs` | Specify | The digest and freshness computation both records and the gate share |
| `runtime/src/primitives/mechanical_sweep.rs` | Specify | The rename exemption freshness applies, and the citation-strip exemption (`f65ef759`) |
| `runtime/src/primitives/diff_cross_spec.rs` | Specify | `diff-cross-spec` |
| `runtime/src/primitives/bounded_lists.rs` | Specify | The read-size bound `compute-review-scope` and `diff-cross-spec` share (scenario `scope-results-have-a-bounded-size`) |
| `runtime/tests/mechanical_sweep_parity.rs` | Specify | Holds the sweep exemption to built fixtures (scenarios `review-staleness-on-done-specs`, `a-renamed-file-contributes-its-rewrites`) |
| `runtime/src/primitives/check_artifacts.rs` | Specify | The cross-spec-impact-drift message that names an affected spec read through a link out (`efc517e9`) |
| `runtime/src/schema/descriptions.rs` | Specify | `WRITE_REVIEW`'s and `WRITE_ANALYSIS`' statement of the guard (`91771eec`), and `WRITE_ANALYSIS`' of the closed reason set (`680e4739`) |
| `.github/workflows/runtime.yml` | Modify | Triggers on 066's data model, whose reason table a test holds the runtime's list to (`680e4739`) |
| `framework/commands/review.md` | Modify | Step 11 says what a `changed-since-read` refusal means and to re-run the write (`91771eec`); the criteria step, and the criterion ticks it writes (`e0de7982`) |
| `framework/commands/analyze.md` | Specify | Step 21 says the same for `write-analysis` (`91771eec`) |
| `runtime/tests/line_ending_discipline.rs` | Specify | The two writers' line-ending exemptions follow their write calls onto the guard (`91771eec`; 022's `7ba38698` widens the subject to guarded writes) |
| `scripts/mutation/compare-and-set-066.py` | Create | The mutation list proving each record write refuses a record changed since its read (`91771eec`) |
| `scripts/mutation/gate-cross-spec-containment.py` | Create | The mutation list proving the gate contains each path it builds from a cross-spec-impact slug (`efc517e9`) |
| `runtime/src/primitives/line_citations.rs` | Create | The one definition of a line-number citation, and its strip (`f65ef759`) |
| `framework/constitution.md` | Modify | §drift-prevention names the strip beside the deprecated-label substitution as a mechanical sweep (`f65ef759`); §implement-phase places criterion verification in review, and the review record table gains the criteria fields (`ef3e8751`, `9f5a0fcb`) |
| `scripts/mutation/line-citation-strip-066.py` | Create | The mutation list proving a strip is mechanical and nothing else becomes so (`f65ef759`) |
| `runtime/src/schema/extensions.rs` | Modify | `verifyCriteria`'s docs name `/{project}:review` as its sender (`e0de7982`) |
| `runtime/src/interpreter/mod.rs` | Modify | The `mark-criterion` binding applies each `verifyCriteria` verdict but a not-met one on a `done` spec (spec 084), and `write-review` binds them as `criteria` (`e0de7982`) |
| `AGENTS.md` | Modify | The pre-done verification ordering entry retired, since review now verifies (`9f5a0fcb`) |
| `framework/reference/review.md` | Modify | What the criteria step reads and how the subagent runs it (`e0de7982`) |
| `framework/commands/implement.md` | Modify | The completion gate without its criteria steps (`e0de7982`) |
| `framework/reference/implement.md` | Modify | §Completion gate (after all tasks) without criterion verification (`e0de7982`) |
| `runtime/src/interpreter/payload.rs` | Modify | The `verifyCriteria` request built for `/{project}:review` (`e0de7982`) |
| `runtime/tests/golden/*.jsonl` | Modify | The implement and review walks re-blessed (`e0de7982`) |
| `scripts/mutation/criteria-in-review-066.py` | Create | The mutation list proving each criteria behavior (`ef3e8751`) |
| `runtime/src/primitives/write_review/moved_scope.rs` | Create | The guard against a scope a later commit moved (`c6aa33df`) |
| `runtime/src/primitives/write_review.rs` | Modify | `resolve_scope` calls the guard (`c6aa33df`) |
| `runtime/src/primitives/compute_review_scope.rs` | Modify | The scope carries the `head` it was resolved against (`c6aa33df`) |
| `framework/commands/review.md` | Modify | Step 11 passes the scope's `head` as `reviewed-against` and says what the moved-scope refusal asks (`c6aa33df`) |
| `runtime/src/primitives/write_analysis.rs` | Modify | The result carries the tier counts the record holds (`c6aa33df`) |
| `runtime/src/primitives/criterion_verdicts.rs` | Modify | `owing_in` keeps a swept criterion's verdict (`135308b3`) |
| `runtime/src/primitives/mechanical_sweep.rs` | Modify | `SweepIndex::respells`, the rule applied to one text (`135308b3`) |
| `runtime/src/primitives/compute_review_scope.rs` | Modify | `owing_in` takes the feature's directory, to read its spec and walk its record's history (`135308b3`) |
| `runtime/src/schema/descriptions.rs` | Modify | `COMPUTE_REVIEW_SCOPE` states the swept criterion (`135308b3`) |
| `framework/constitution.md` | Modify | §drift-prevention says both audit records read a sweep as no change, the review record's criterion verdicts now among its readers (`135308b3`) |
| `scripts/mutation/criterion-sweep-066.py` | Create | The mutation list proving a swept criterion keeps its verdict and nothing else does (`135308b3`) |
| `scripts/mutation/criteria-in-review-066.py` | Modify | M13 re-anchored on `owing_in`'s read (`135308b3`) |
| `runtime/src/primitives/check_review_gate.rs` | Modify | `spec_question_block`, check 2's first part (task 33) |
| `runtime/src/schema/primitives.rs` | Modify | `ReviewGateBlock::SpecOpenQuestions` (task 33) |
| `runtime/src/schema/descriptions.rs` | Modify | `CHECK_REVIEW_GATE` names the check in its order (task 33) |
| `runtime/CHANGELOG.md` | Modify | The breaking entry (task 33) |
| `scripts/mutation/gate-body-questions-066.py` | Create | The mutation list proving the check and its place (task 33) |

## Data Model

[data-model.md](data-model.md) defines the argument and result shapes of `compute-review-scope`, `process-waivers`, `process-decisions`, `write-review`'s observations and denominator, `write-analysis`, `check-review-gate` with its cross-spec impact and record-freshness contracts, and `diff-cross-spec`.

## Trade-offs

- **One new spec for the records and the checks together** — rejected: they are two subjects, and the checks have readers the records do not. Size does not decide it, as the spec's Resolved Question *Why two new specs and not one?* measures.
- **Splitting each mixed scenario across specs** — rejected: it would rewrite each such requirement document to move part of its Behavior, when a pointer serves every reader.
- **Leaving the primitives' sections in 022 behind a pointer** — rejected: the pointer would not shrink the file a reader has to open.

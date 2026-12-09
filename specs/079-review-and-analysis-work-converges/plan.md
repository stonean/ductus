# 079 — Review and analysis work converges Plan

Implements [079 — Review and analysis work converges](spec.md).

## Overview

A shared commit-attribution helper gives the review window, scope, fix rounds and `diff-cross-spec` one answer to whose change a commit is. A new primitive decides from history what a person used to judge: `measure-reopenings` reports the outcome. The review and analyze commands stop asking about non-gating observations. Each primitive gets one compiled description, the constitution makes the binary the source of its rules, and the references shrink last, so the cuts cannot hold up the changes that end the cycle.

`specs/events.md` and `specs/errors.md` do not exist in this repository (`git ls-files specs/events.md specs/errors.md` lists neither), and `specs/system.md` states only the runtime's network facts, which this plan touches nowhere, so there is nothing to conflict with there. This spec declares no dependencies.

## Technical Decisions

### One commit-attribution helper

`runtime/src/primitives/commit_attribution.rs` answers `claims(commit)`: the specs whose directory the commit's diff against its first parent touches, and the paths the commit contributes, which `SpecShare::split` divides among specs by the rule spec 083 states (083's AC22). Directories resolve through `parse_feature_dir` (`runtime/src/primitives/mod.rs`), so a branch-scoped spec counts. A merge commit claims nothing, since its branch's commits are in the walk, and contributes only the paths differing from every parent, so a clean merge adds none and the branch's work does not return as work no spec claims. History is read through `ProjectRepository`, converting each path with `to_git` and `to_project` (`runtime/src/primitives/mod.rs`). Its fixture histories are unit tests, since `git_fixture` is `#[cfg(test)]` and `scripts/mutation/run.py` runs `cargo test --lib`.

### The window

`compute` in `runtime/src/primitives/compute_review_scope.rs` resolves today's base from `find_in_progress_commit` (`runtime/src/primitives/check_stuck.rs`), which finds where the reopening started: where the spec last left `done` or, never `done`, where it first entered `in-progress`, a trip through `draft` or a commit with no readable status staying in it. A new step walks the commits after that transition, newest first, for the one that finished a run: its record names a `last-run` its first parent's does not, or its parent's write of that run still had `fix-rounds-open`. A record with `skipped-passes`, `budget-stop: true`, or frontmatter that does not parse finishes nothing. One `holds_done_until_reviewed` (`runtime/src/primitives/check_review_gate.rs`) holds, `fix-rounds-open` among them, ends the window at its `reviewed-against`, no earlier than the reopen's base, when it states `unread` present and empty, and otherwise finishes nothing: the fixes an open loop or an unwaived round left unread lie after that sha, and its `open-findings` and changed contracts join the scope wherever the window starts (`hold_in_scope`), so a re-run reads what a finding names and derives it again (the agent's recommendation, adopted by the operator, 2026-11-23); carrying a record's findings forward without its passes deriving them again is rejected. That start reads `base-source: held-review`, and a window left at the reopen because a run since it did not read its scope reads `reopen-past-partial-review`. Neither does a commit moving a run's record out of `spec.md`'s frontmatter (`run_in_spec_block`, in the same file as `compute`) or a merge carrying a run in, judged against every parent, since neither is a review. When it finds one, that commit is the base, or a held record's `reviewed-against`. `--since`, an uncommitted transition and a spec with no transition keep today's behavior. The commit holding a record also holds that run's fixes, which its fix rounds already re-read, so excluding them is the point. Spec 084 changed where the walk stops: it covers all of history, and the reopen is the start only while no review that read its scope is recorded (084's plan, the review window's decision).

The lookup finds a spec's files by number when its name is absent from a commit (`feature_file_in_tree`, `runtime/src/primitives/check_stuck.rs`), so a rename keeps the window and moves no run. A commit restoring a stamp an older commit finished starts the window at that older commit, so what lay between has no standing, and one restoring the run the reopening carried in finished nothing here, so the window stays at the reopen. No record at `HEAD` also starts at the reopen, while `last-run: null`, which a fold's `invalidate-review` writes, keeps the start, since what the fold brought joins by its own rule. On a shallow clone, a walk reaching its cut below `done` with no later commit leaving `done` is `ShallowHistory`: an error from `compute-review-scope`, which `/{project}:review` stops on, and guidance from `diff-cross-spec` and `check-stuck`.

### The scope

`compute` replaces the union with AC6's rule, walking `base..HEAD` through the helper. Each commit contributes the paths spec 083's attribution gives the spec, and a path it gives no spec leaves the scope for the project record's review (spec 084). Uncommitted changes join whole, but for a path another open spec's plan holds (spec 084, AC23). A plan entry unchanged in the window stays only when the record at `HEAD` names no run, so a run's own uncommitted record does not change the answer between its two writes. Each path that record lists in `open-findings` joins too, wherever the window starts and out of `excluded`, so a re-run reads what a finding names (owner, 2026-11-06), and so does a contract that record's digest says changed, so one edited before the window is read before its digest refreshes. Each entry that record lists in `unread` joins as well, wherever the window starts and out of `excluded`, and so does each the record the window starts at lists there, which a later run passed over need not list again: an entry still on disk joins as the path it is and a plan entry that is a glob as the entry it is, and like a changed contract it owes no review of its own and only joins the scope of a review that runs (AC30; the agent's recommendations, adopted by the operator, 2026-11-23). A branch-scoped spec a commit in the window, or the working tree, removed below `done` with `folds-into` naming this spec brings the paths of every commit it claimed, outside any spec's directory and still on disk, from all of history, since a target reopened by the fold starts after them (owner, 2026-11-06), and each path the staging plan alone or a tag naming the staging spec gave a commit, as that commit's own tree held them (spec 083, AC18, AC19 and AC28). The status and target are read at the removing commit's parent, the window's walk finds it, and only then does `FoldTest` walk history, testing each commit's tree entries and, where they admit none, its tag before any diff (`Attributor::may_give`). A list in frontmatter, not the report's body, since structured data lives there (§text-first-artifacts). Globs match through the plan's existing `read_plan_affected` entries (`runtime/src/primitives/compute_review_scope.rs`). `modified-since` keeps its meaning, and what the scope leaves out becomes `excluded`, in the bounded lists (`runtime/src/primitives/bounded_lists.rs`). `write-review` derives its denominator from `compute`, so the record follows, and it names each excluded path.

`review-owed` reads as `COMPUTE_REVIEW_SCOPE` states, code being every path outside the project's artifacts (spec 081), so a path in another spec's directory or an edit to this spec's scenarios or data model owes an analysis and no review, and a criterion owes one (066's task 27). With no such record it is true, because `never_reviewed_block` (`runtime/src/primitives/check_review_gate.rs`) holds `done` on a spec's first pass and AC4 presumes an earlier review. It is true too while the record holds `done` until a review runs, through `holds_done_until_reviewed` (`runtime/src/primitives/check_review_gate.rs`): the gate blocks a gating count, no `dispositions:` map, the open mark or an unwaived round, and calling a review not owed would leave `/{project}:review` stopping on what the gate asks for. A record the gate does not hold passes a reopening that changed no code without a new run, since the gate never blocks on `reviewed-digest` (`ductus check-review-gate --help`); a contract its digest says changed joins the scope of a review that runs. The review command reports `review-owed: false` and stops unless asked to continue, and `/{project}:implement`'s closing guidance reads it.

### Fix rounds

`round_paths` (`runtime/src/primitives/fix_rounds.rs`) gains the filter. Each snapshot's parent is `HEAD` at its time, so the commits between two snapshots' parents are knowable with nothing reported by the agent. A path leaves the round when a commit that only other specs claim changed it, and its entry at both snapshots, blob and mode, equals its entry in the tree `HEAD` held then, a snapshot taken on an unborn branch having none, so no uncommitted edit sits on top (078's review, 2026-11-09). A commit this spec claims stays in the round; one no spec claims stayed too until spec 084 moved the rule both read into `commit_attribution.rs`. Another session's uncommitted edits cannot be told apart and stay.

`classify` (`runtime/src/primitives/brief_re_read.rs`) keeps its test per path, so an exempt path leaves the brief and `round.toml` even in a mixed round. A finding on one then counts as out of round through `demote_out_of_round` (`runtime/src/primitives/fix_rounds.rs`), which is right: `/{project}:analyze` reads that text again before `done` (`ductus brief-re-read --help`, its `exempt` list). The result returns `exempt` and `excluded`, and `write-review` records them per round.

### The open mark

`write-review` gains `loop-open`, passed by step 11 of `framework/commands/review.md`, which writes `fix-rounds-open: true`. Step 12's last write omits it. An argument, not a default, because under `ductus exec` the walker no-ops step 12, as that step's last sentence says, and a default would block every exec run. `fix_round_block` (`runtime/src/primitives/check_review_gate.rs`) blocks on it as a new `ReviewGateBlock` variant, named by `/{project}:review`. `passing_notices` keeps its notice for a record with no loop fields. The mark costs one 22-byte line, `fix-rounds-open: true`, on a record whose loop is open alone, and retires no field. `excluded: N` costs one line on every record (14 bytes at three digits), `contract-breaks: N` one (19 bytes at one digit), and `open-findings:` 15 bytes and a line per path, written only when it lists one; none retires a field. Each byte count is the line as `write-review` renders it, newline included.

### The gate reads what a review owes

`check-review-gate` blocks on `review-owed`, naming what changed (`ReviewScope::owed_by`), and every review check runs ahead of the analyze checks, so `review_half_block` (`runtime/src/primitives/check_review_gate.rs`) holds the map, the gating count, the fix-round check and the owed test, and `disposition_block` takes one record at a time. The order matters because `review.md` is one of an analysis's subjects, so an analysis run first is stale when the review writes. It clears once the record is committed, because the window moves only at that commit. A listed break blocks from the record itself, so it does not depend on the window. A window that cannot be read passes with a notice, as a gate blocking on its own inability to check is one people route around, and the fix for a shallow clone is that item of task 16.

### `diff-cross-spec`

`runtime/src/primitives/diff_cross_spec.rs` starts at the same reopening's parent the window uses, and walks commits through the helper, keeping sibling paths only from commits belonging to the spec, plus uncommitted sibling paths. A spec never `in-progress` keeps the first spec-directory commit, so a planned spec still gets an answer. The no-commit `guidance` stays. `derive-boundary` is unchanged, so its doc comment's claim about a shared window is corrected (`runtime/src/primitives/derive_boundary.rs`).

### Dispositions

Steps 10 of `framework/commands/review.md` and 19 of `framework/commands/analyze.md` change: an observation showing no bug follows the rule, with no `gate-confirm`, and only a gating finding's waiver or deferral, a real bug the run cannot fix mechanically, or an analysis's in-run design edit for a gating finding (067's AC6) reaches the operator (AC34, AC32). A stored decision by a person still wins (`process-decisions`). Under `ductus exec` nothing is written, since with no operator the walker no-ops steps 10 and 12 of `framework/commands/review.md`, so a real bug a pass reports is recorded undispositioned and holds `done` until a person decides it, as a broken contract does.

**A real bug is an observation's `real-bug` flag**, on `ReviewObservation` and `PassObservation`, as the constitution's §brownfield-inbox alone defines it (`runtime/tests/review_command.rs` holds the pointers). Its decision is stored marked `real-bug: true`, so a later run matching it keeps the mark (`mark_real_bugs` and `stored_as_a_real_bug` in `runtime/src/primitives/decisions.rs`). `write-review` refuses the rule's waiver of one, lists an open one's path in `open-findings` as it does a broken contract's, and releases either from that list on a deferral to another spec's work still to do, and a real bug, a broken contract marked one included, on one naming an external work item (`defers_to_a_work_item`). A MUST or SHOULD violation keeps `releases` alone (spec 076), since AC34 speaks of observations and `75d1e380`'s message names the broken contract as the gating finding its release includes. `check-review-gate` reads the list, so it gains no check, only wording. An analysis's findings carry no flag: its rule never waives one showing a real bug, and its hard-fail and blocking release rule is unchanged.

"Counts as gating" means a contract-breaking observation takes a gating finding's dispositions: it is fixed in the run or deferred to the spec's own task, its deferral reaches the operator, and the record counts it in `contract-breaks`. A stored decision on one is marked `contract-break: true`, so a later run matching it holds the same without a host marking it again. `check-review-gate` gains no tier, so the MUST, SHOULD, hard-fail and blocking definitions in the constitution, 058, 076 and 066 stay true: a break the run did not fix, a person did not waive and no deferral releases is listed in `open-findings`, and the gate blocks on the list as `review-owed` (owner, 2026-11-06). That holds `holds_done_until_reviewed` (`runtime/src/primitives/check_review_gate.rs`) true too, so its record does not move the window's start. `contract-breaks` still counts a waived break, which the measurement reads as a gating finding left by that run.

`process-waivers` and `process-decisions` resolve the run's scope once, through `RunScope` in `runtime/src/primitives/compute_review_scope.rs`, when a stored finding on a file did not fire. One on a file still on disk that the scope does not hold is retained, so a narrower window cannot expire a person's decision (AC24). The primitive reads the scope itself rather than taking a host's word for each anchor (§design-principles), and takes `since` only to match a run that took `--since`.

### A re-judged decision is rewritten in place

`rewrite-decision` (`runtime/src/primitives/rewrite_decision.rs`) writes each decision task 45 re-judges (AC33), where a review run per record would expire or keep entries unjudged (the spec's Resolved Question on AC31 to AC33). It names the decision by its key, compared by `same_key`, and by `from-decided-at`, the `decided-at` its judgment read, so a decision re-decided since is refused, not overwritten.

It rewrites the entry `process-decisions` applies for the key when that is a waiver, which holds nothing, or a person's deferral of a real bug that is no broken contract, which becomes a person's waiver alone, since a real bug counts in no tier (task 56; the agent's recommendation, adopted by the operator, 2026-12-09). Where that deferral left its file in `open-findings`, the waiver takes the file out, and the call is refused while a counted violation, an undispositioned finding or another stored decision may hold the file too. Any other deferral can hold `done` through a count or `open-findings`, which only the review that re-judges it re-derives. The new decision is a `Disposition`, held to `require_companion`, and a new deferral's work to `refuse_missing_work`. `fixed` removes every well-formed entry under the key, since a fixed finding stores none; a deferral or waiver replaces them with one entry where the first stood, stamped from the primitive's own clock and the caller's `decided-by`. The rule's waiver is refused, since the rule decides only in the run that observed the finding (AC32), and so is `rule` as `decided-by`.

The record gains what `write-review` would list for the new decision, and loses only the file a real bug's waiver takes out: a finding the new deferral leaves open, as `write-review` judges one (`open_findings`), puts the key's file in `open-findings` (the agent's recommendation, adopted by the operator, 2026-12-07). A violation's deferral that releases nothing would be counted, so it is refused, as is `real-bug` on a violation's key. The counts, `dispositions:` and the body still describe the run that wrote them, and the record's next review re-derives them from the stored decision. `last-run` stays, so `measure-reopenings` reads neither a run nor a person's decision at one (a probe of 066's, 079's and the project record, 2026-12-07). A record holding `fix-rounds-open` is refused, as `prune-review` refuses one.

The edit is `prune-review`'s line splice, over the list reader they share (`ListSpan`): the entry's lines become `decisions::render`'s rendering of it, a list emptied loses its key, and the record is read back through its readers, refused (`UnsplicableRecord`) when a field but `decisions:` and `open-findings` reads differently.

### What reopens

A `done` spec reopens by its state, never an edit's diff (spec 084): it is `in-progress` while its `tasks.md` holds an unchecked box or its `spec.md` an unticked criterion, by one test of what `tasks.md` owes, a line's text under any heading (`unchecked_lines` in `runtime/src/primitives/read_tasks.rs`, behind `runtime/src/primitives/owed_work.rs`), which `check-owed-work`, `prune-plan`'s `reopen-required`, `measure-reopenings`' `waiting`, the gate and `check-artifacts` share. `check_artifact_size.rs`'s `DONE_RULE` hint states the same rule.

The mechanical-sweep rule stays (`mechanical_sweep.rs`, §drift-prevention), read by the analysis record's freshness and the review record's digest, and decides no reopen. A `done` spec holding an unticked criterion or an unchecked box reports `review-state-drift` from `check-artifacts`, reusing that family so no closed set grows, `--fix` reverts it, and the gate blocks `done` over an unchecked box (owner, 2026-11-06).

### The measurement

`measure-reopenings` lives in `runtime/src/primitives/measure_reopenings.rs`, because AC8 needs it in an adopter's project and AC19 needs it in `dashboard`. One revwalk, newest first, reads each feature directory's `status:` by blob, memoized as `status_of_commit` does (`runtime/src/primitives/check_stuck.rs`), judges each commit against its own parents, and delimits reopenings, a trip through `draft` staying in one (`History::opened_earlier`): every commit is walked, so a closing on a merged branch counts, and every directory seen, so a closing survives its spec's retirement. It skips a commit past the window while no closing awaits its start. A run is a distinct `last-run` in the committed record inside a reopening. A second run is over the bound unless the previous record of the same kind in that reopening was `blocking`, or counted hard-fail, blocking, MUST, SHOULD or `contract-breaks`, or still carried `fix-rounds-open`, `budget-stop: true` or a skipped pass, each a run the gate has re-run, read from that run's last write. A review's two writes share step 11's `reviewed-at`, so they are one run. `decisions-by-person` and `run-decisions` count as `MEASURE_REOPENINGS` states. A decline with no reason stores nothing, so it counts as none (owner, 2026-11-06). A decision counts only in the record that first holds its key: `OpenPass::drop_carried` takes from a run each decision whose key and outcome another spec's `review.md` or `analysis.md` already held at the parents of the run's first write (`History::decisions_held`), since `write-review` stamps a decision a host carries from another spec's record as new, with the run's time and author (`ductus write-review --help`). The alternative, keeping the first record's stamp, was rejected: `write-review` is handed the carried decision as an ordinary disposition and has no argument naming its source (`DecisionRef` and `ReviewObservation` in `runtime/src/schema/primitives.rs` carry none), so it would read every other spec's records on each write to guess one, while the measure already walks the history and reads the parents' trees once per directory version. Only other specs' records are read, because `decisions::merge` (`runtime/src/primitives/decisions.rs`) keeps a stored decision's stamp in a spec's own record; a decision re-made with a changed outcome is counted, and two specs recording one decision in one commit count it twice (owner, 2026-11-12). The default window keeps `/{project}:status` fast and lets old misses age out; `--since` serves AC20.

An analysis record digests `tasks.md` less each checked task's prose but its `Done when` line and line-number citations, which blocking checks read (`without_checked_task_prose`), so a note added to a checked task forces no second analysis, AC1's miss on 011; a record digesting it whole stays current while its text is (task 57; the agent's recommendation, adopted by the operator, 2026-12-09).

A run of `measure-reopenings --since 2026-11-01` takes 1.56 s of wall time over 234 closings and 527 runs (one timed run of the release build in a `git clone --local` of `4a68a5ec`, 2026-12-08). It retires no primitive, since nothing else counts reopenings or runs from history.

The baseline check is a recorded command result at `d62e72f3`, not a test, because a test reading real history would need a full-depth checkout to run at all (§design-principles). A fixture repository proves each state in `runtime/tests/measure_reopenings.rs`.

A run whose last write still carries `fix-rounds-open` counts as leaving a gating finding, since the gate demands the re-run (owner, 2026-11-06). Only the mark is added, not the gate's whole predicate, whose no-map arm would count an older record as gating.

### A run waits for the work

`refuse_while_tasks_are_open` (`runtime/src/primitives/read_tasks.rs`) refuses a record while `tasks.md` holds a box by `describe_unchecked`, the gate's own test, but for a box under a task the run's own deferral names, which is the work the record holds, and `write-review` and `write-analysis` call it after resolving the feature, so a run made before implementation is complete cannot record, under `ductus exec` too. `/{project}:review` and `/{project}:analyze` say so at their first step, so a host stops this feature's run before the passes rather than at the write, except that `/{project}:analyze` goes on for a `done` spec holding a box, which has drifted, to report it and, with `--fix`, revert it. The tasks template and `/{project}:plan`'s reference schedule no run, and each task list that did now says in prose what its spec owes (owner, 2026-11-07).

### One description per primitive

`runtime/src/schema/descriptions.rs` holds one `pub const` per primitive. `#[tool(description = …)]` takes an expression (`rmcp-macros` 3.8.0's `tool.rs`), and clap takes `long_about` and `about` in `runtime/src/main.rs`, so a subcommand's `--help` prints the whole text and the `ductus --help` list its first sentence, or what precedes its first colon when that comes sooner, since some first sentences run to a thousand bytes listing what follows one (`check-artifacts`' runs to 1,498 bytes and `check-review-gate`'s to 1,271, split at the first full stop before a space, in `runtime/src/schema/descriptions.rs` at `4f50cd32`). The move is byte-identical for MCP but for what one text requires: `gate-confirm`, which behaves differently on each surface (`ductus gate-confirm --help`), says so, and `AC{n}`, which clap's help renderer turns into a newline (`AGENTS.md`'s clap gotcha), becomes `AC<n>`. The CLI-only primitive gets a constant too, and `--help` adopts them, replacing the separate doc comments. A test holds each served tool's description equal to its subcommand's `long_about`. Module docs lose only what restates the description; a sweep of them is not owed.

### The constitution

Five edits. The first four were net-negative together, since it held 49,936 of 50,000 bytes by `wc -c` at `7b49fc80` (the spec's Motivation):

- §runtime-boundary's host integration and eligibility criterion 3: the binary is the source of a primitive's rules, and the server is required, so a command stops without it (AC21; owner, 2026-11-06).
- §spec-lifecycle's third back-edge and its shared test: a `done` spec reopens by the owed-work state rule, and a correction reopens nothing (AC15).
- §brownfield-inbox's Finding dispositions: "each gating write is confirmed first", and "Scope decides the destination" narrowed to `/{project}:implement` (AC34, AC32); 067's AC6 later added an analysis's operator-confirmed design edit to what reaches the operator (2026-11-21).
- The audit-record field list gains the three fields, and §drift-prevention's table gains a row for a primitive's behavior (AC9, AC14).
- §brownfield-inbox defines a real bug (AC34), for which its ceiling rose to the 50,000-byte read size (the operator's decision, 2026-12-09).

The bytes come from the sentences these replace, the two-paths text, and sentences stating one primitive's behavior, which move to its compiled description. §cross-spec-impact also followed AC15: a signpost on a `done` spec reopens nothing, and `check-review-gate`'s guidance says so; under spec 084 it leaves the spec `done` because it owes no code.

`framework/bootstrap/ductus.md`'s shell text stays this bootstrap's own contract, since it runs before the binary exists: it carries the steps before acquisition and 029's per-step fallback when a primitive call errors, and everything else runs through the tool or `{pointer-path}` (owner, 2026-11-05). `framework/bootstrap/govern.md` was byte-identical to it until 049's AC14 made it a stub.

### Prose cuts come last

`research.md` holds the section-by-section estimate. Cuts follow AC21, so a reference drops a primitive's rules, and they drop text rather than move it. Neither `framework/reference/review.md` nor `framework/reference/analyze.md` needed a split. What stays beyond a step's result is what an author or operator acts on and no description states, which counts as policy (owner, 2026-11-05): `framework/reference/analyze.md`'s closed phrase lists, which Family 18 holds to the code, and `framework/reference/review.md`'s rule-file selection and waiver lifecycle. Every heading keeps its exact text. `framework/reference/status.md` loses what the pipeline view renders (`render-status`, from `dashboard`'s payload), and `derive-boundary`, `mark-task` and `check-stuck` state their rules in their descriptions (owner, 2026-11-06). `framework/reference/log.md` stays though it only restates its command's step 4, since 071's AC2 requires a reference for each of the thirteen commands in its Measured table, `log` among them, and `framework/reference/` holds thirteen files at `36669b3c1`. This took over `020-code-review`'s task 16, closed by a pointer to the result.

### `AGENTS.md`

AC10, AC11 and AC16 landed with their decisions. The window and `--since` entries that AC5 and AC6 retire are removed in the task that lands them, and the fix-round entries are re-read then.

### The workflow-step runner

`scripts/run-workflow-steps.py` is the declared command for running a workflow's steps locally. It runs each `run:` step from the repository root, or the working directory its job or step names, under `bash --noprofile --norc -eo pipefail`, and reads PASS or FAIL from the step's own exit status, going on past a failure. A step it cannot run as CI does reads SKIP with the reason: one carrying an `if:`, or whose script or `env:` holds a `${{ }}` expression, which only GitHub expands. The workflow's, the job's and the step's literal `env:` values are applied, the later winning, so a step whose environment carries a secret, such as `runtime-release.yml`'s `cargo publish`, is a SKIP and never runs with the operator's credentials. Each step runs under a bound (`BE-TIMEOUT-001`): its own `timeout-minutes`, else its job's, else `DEFAULT_TIMEOUT_MINUTES` (60) in `scripts/run-workflow-steps.py`, that script's own choice and not GitHub's; past it the step's process group is killed and the step reads FAIL. Each step's working directory, which a workflow's committed text names, is resolved with symbolic links followed (`os.path.realpath`) and must lie inside the repository root, compared by whole path components (`os.path.commonpath`); one outside it exits 2 before any step runs (`BE-INPUT-004`). A workflow yielding no step fails the run, so a parse that found nothing never reads as a pass.

### The writers this spec changes are guarded where they are owned

`write-review`, `write-analysis`, `prune-plan` and `invalidate-review` each read the file they rewrite, and this spec changes what each writes, not how it writes it (`BE-TXN-002`): each replaces its file only while it still holds the bytes it read, through 041's compare-and-set helper, `ReadSnapshot`, as 066's data model (*The write is guarded*), 041's plan (§An apply refuses a file that changed since it read it) and 051's data model (§The write guard) state, and `rewrite-decision`, which this spec adds, guards `review.md` alike. The other primitives this spec changes write no project file: `brief-re-read` writes a round's `brief.md` and `round.toml` under `.ductus/review-rounds/` (`runtime/src/primitives/brief_re_read.rs`), it and `check-prescriptions` write git objects no ref names, the snapshot commit `fix_rounds::snapshot` makes with `repository.commit(None, …)`, and the rest only read, or write a lists file under `.ductus/results/` past the read size.

### The change is breaking

`BE-COMPAT-001` asks a plan to classify a change to a primitive's interface or result. This spec's narrowings and removals are **breaking**, and what it only adds is additive:

- Breaking: `diff-cross-spec`'s `window-base` replaces `first-commit`, and its `cross-spec-paths` narrows to the spec's own commits; `compute-review-scope`'s `scope` narrows, another spec's paths moving to `excluded`; `brief-re-read`'s `paths` narrows to a round's non-exempt paths; `check-review-gate`'s `blocked-by` gains `fix-round-loop-open`, `review-owed` and `unchecked-task`, in a closed set (`ReviewGateBlock` in `runtime/src/schema/primitives.rs`); and `write-review` and `write-analysis` refuse while `tasks.md` holds an unchecked box; and `write-review` leaves out of `open-findings` a broken contract deferred to an external work item alone, which it listed (AC34); and for AC33's fixes, `compute-review-scope` reads a spec whose last run stopped early as awaiting its first review, so its `scope` and `ownership` change, `measure-reopenings` counts no `last-run` a rename carried in, `check-artifacts` records a `tasks.md` it cannot read as `artifact-unreadable` where it failed, `render-status` escapes a `|` in a table cell, a dangling link at a config or session tier, or a config path that is a directory, is an error naming it where an older tier or the defaults answered, a dangling per-process session record is too where the shared default answered, and `resolve-references` reads a spec file reached through a link leaving its checkout as broken.
- Additive: the result fields and arguments `data-model.md` adds, `real-bug` on `write-review`'s and `performReview`'s observations and on a stored review decision (AC34), and the new primitives, `measure-reopenings` and `rewrite-decision`.

The runtime is pre-1.0, so each ships in a minor bump with its consumers in the same release (§runtime-boundary), and `runtime/CHANGELOG.md` records each under the release that carries it, once that release is cut.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `runtime/src/primitives/commit_attribution.rs` | Create | Whose change a commit is, with its fixture histories |
| `runtime/src/primitives/invalidate_review.rs` | Modify | Doc comment: the next review's scope holds what a fold below `done` brought |
| `runtime/src/primitives/process_waivers.rs` | Modify | Retains a waiver on a file the run did not read |
| `runtime/src/primitives/process_decisions.rs` | Modify | Retains a decision on a file the run did not read |
| `runtime/src/primitives/check_stuck.rs` | Modify | Where a reopening starts, shared with the window and `diff-cross-spec` |
| `runtime/src/primitives/compute_review_scope.rs` | Modify | Window, scope, `excluded`, `open-findings`, `review-owed` |
| `runtime/src/primitives/fix_rounds.rs` | Modify | A round drops another spec's commits |
| `runtime/src/primitives/brief_re_read.rs` | Modify | Exempt paths leave a mixed round's brief |
| `runtime/src/primitives/write_review.rs` | Modify | Open mark, `excluded`, `contract-breaks`, `open-findings`, `decided-by: rule` |
| `runtime/src/primitives/write_analysis.rs` | Modify | `decided-by: rule`; refuses while a task is open |
| `framework/templates/spec/tasks.md` | Modify | Schedules no run |
| `framework/reference/plan.md` | Modify | No task schedules a run |
| `runtime/src/primitives/check_review_gate.rs` | Modify | Blocks on an open mark, a break left open and an owed review, review checks first |
| `runtime/src/primitives/check_prescriptions.rs` | Modify | Shares the round's filter |
| `runtime/src/primitives/check_artifacts.rs` | Modify | Review-state drift reports a broken contract left open |
| `runtime/src/primitives/decisions.rs` | Modify | `decided-by: rule`; a person's stored decision wins |
| `runtime/src/primitives/diff_cross_spec.rs` | Modify | Window and own commits |
| `runtime/src/primitives/derive_boundary.rs` | Modify | Doc comment no longer claims a shared window |
| `runtime/src/primitives/measure_reopenings.rs` | Create | The outcome, from history |
| `runtime/src/primitives/dashboard.rs` | Modify | The counts `/{project}:status` renders |
| `runtime/src/primitives/check_artifact_size.rs` | Modify | `OnDone` hints follow the reopen rule; removed by spec 084 |
| `runtime/src/primitives/prune_plan.rs` | Modify | Only a person's waiver keeps a plan section; `reopen-required` takes the shared test of an added box |
| `runtime/src/primitives/read_tasks.rs` | Modify | The one test of what `tasks.md` owes, and the refusal both writers share |
| `runtime/src/primitives/mod.rs` | Modify | Module declarations |
| `runtime/src/schema/descriptions.rs` | Create | One description per primitive |
| `runtime/src/schema/extensions.rs` | Modify | `performReview`'s observation carries `real-bug` (AC34) |
| `runtime/src/schema/primitives.rs` | Modify | Args and results |
| `runtime/src/schema/registry.rs` | Modify | `PRIMITIVE_REGISTRY` |
| `runtime/src/mcp/server.rs` | Modify | Handlers and description constants |
| `runtime/src/interpreter/mod.rs` | Modify | `dispatch_primitive` arms |
| `runtime/src/main.rs` | Modify | Subcommands and `about` constants |
| `runtime/tests/measure_reopenings.rs` | Create | Each measurement state |
| `runtime/tests/fix_rounds.rs` | Modify | Another spec's commit between rounds |
| `runtime/tests/review_command.rs` | Modify | Only a gating deferral reaches `gate-confirm`; one home defines a real bug |
| `runtime/tests/walker.rs` | Modify | A bounded-result fixture's commit names its spec |
| `runtime/tests/mcp.rs` | Modify | A description equals its subcommand's `about`, and holds the detail specs point at |
| `runtime/CHANGELOG.md` | Modify | Each change |
| `scripts/audit/marker-list-parity.sh` | Modify | A comment names the reference |
| `scripts/mutation/scope-attribution.py` | Create | Mutation list for attribution, window and scope |
| `scripts/mutation/reopen-measure.py` | Create | Mutation list for the measurement |
| `scripts/mutation/one-description.py` | Create | Mutation list for a description's summary |
| `scripts/mutation/run.py` | Modify | Ids that select no mutation fail |
| `scripts/mutation/fix-round-record.py` | Modify | An anchor follows `passing_notices` |
| `runtime/tests/cross_service.rs` | Modify | What its second assertion now proves |
| `scripts/mutation/plan-edit-takes-no-back-edge.py` | Modify | The hints' renamed test and value |
| `runtime/tests/common/mod.rs` | Modify | One path to the release binary, following its build |
| `runtime/tests/{parity,exec_subprocess,manifest_cli_args,concurrent_sessions}.rs` | Modify | Use it |
| `runtime/tests/golden/implement-basic.jsonl` | Modify | Its fixture's commit shas move with `implement.md` |
| `framework/runtime-tools.txt` | Modify | Two new tools, `measure-reopenings` and `rewrite-decision` |
| `runtime/src/primitives/rewrite_decision.rs` | Create | `rewrite-decision`, with its tests |
| `runtime/src/primitives/prune_review.rs` | Modify | Shares its list reader |
| `runtime/tests/{result_sizes,crlf_preservation}.rs` | Modify | `rewrite-decision`'s result and line endings |
| `scripts/mutation/{rewrite-decision,real-bug-definition,checked-task-prose}-079.py` | Create | Mutation lists |
| `runtime/src/primitives/analyze_subjects.rs` | Modify | A checked task's prose is not digested |
| `framework/bootstrap/configure/*.md` | Modify | Allow blocks regenerated for the new tool |
| `specs/058-findings-route-at-discovery/data-model.md` | Modify | A rewritten decision's `decided-at` |
| `framework/constitution.md` | Modify | The five edits |
| `scripts/lint-governing-size.sh`, `scripts/tests/test-lint-governing-size.sh` | Modify | The constitution's ceiling is the read size |
| `framework/commands/review.md` | Modify | Window, scope, rule-decided dispositions, open mark |
| `framework/commands/analyze.md` | Modify | Rule-decided dispositions |
| `framework/commands/implement.md` | Modify | `diff-cross-spec`, `review-owed` |
| `framework/commands/amend.md` | Modify | Reconcile reads `check-owed-work` |
| `framework/commands/status.md` | Modify | The counts |
| `framework/commands/help.md` | Modify | A corrected fact stays `done` |
| `framework/commands/*.md` | Modify | The host-integration pointer |
| `framework/migrations/{audit-record-relocate,criterion-label-backfill}.md` | Modify | A label's assignment reopens nothing |
| `framework/migrations/session-file-consolidate.md` | Modify | Runs through the CLI, with no hand-walk |
| `framework/bootstrap/{ductus,govern}.md` | Modify | The shell text is the bootstrap's own contract |
| `framework/bootstrap/configure/claude.md` | Modify | No hand-walk |
| `framework/reference/review.md` | Modify | The rules, then the cuts |
| `framework/reference/analyze.md` | Modify | The rules, then the cuts |
| `framework/reference/implement.md` | Modify | `diff-cross-spec`, the gate's fix-round and review-owed checks |
| `framework/reference/groom.md` | Modify | Dispositions |
| `framework/reference/status.md` | Modify | Drops what `dashboard` renders |
| `docs/analyze.md` | Modify | Dispositions |
| `.ductus/docs/agents/developing-ductus.md` | Create | Procedures moved out of `AGENTS.md` |
| `docs/slash-commands.md` | Modify | Dispositions, reopen |
| `README.md` | Modify | Confirmation claim |
| `AGENTS.md` | Modify | Retired window and fix-round entries |
| `scripts/run-workflow-steps.py` | Create | Runs each `run:` step of the workflows given and reads its own exit status |
| `scripts/tests/test-run-workflow-steps.sh` | Create | Each state the runner reports |
| `.github/workflows/framework-checks.yml` | Modify | Step (v) runs that test |
| `specs/020-code-review/tasks.md` | Modify | Task 16 closes through this spec |
| `specs/066-audit-records-and-the-completion-gate/data-model.md` | Modify | The largest set of corrected claims |
| `specs/058-findings-route-at-discovery/spec.md` | Modify | Dispositions, with a back-link |
| `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md` | Modify | Fix-round claims, with a back-link |
| `specs/{000,010,011,014,016,017,019,020,022,023,026,029,030,032,035,041,045,046,047,048,049,050,051,054,055,057,059,060,062,063,064,067,071,072,075,076,081,089}-*/` | Modify | Corrected claims and signposts; `research.md`'s count was a floor |
| `specs/021-runtime-boundary/spec.md` | Modify | The eligibility criterion it quotes |

## Data Model

`data-model.md` lists the new record fields, result fields, arguments and constants. A primitive's behavior is canonical in its compiled description (AC9), so the file holds shapes only.

## Trade-offs

- **Attribution by subject alone** was rejected: it depends on a convention nothing ships. **By directory alone** misses the 35 commits that name a spec without touching a spec directory (the spec's entry on a review's scope).
- **A marker in a local file** for a cut-off loop was rejected: the gate runs where the file may not exist, and `.ductus/review-rounds/` is gitignored (its own `.ductus/review-rounds/.gitignore` holds `*`) and cleared.
- **Measuring in `scripts/`** was rejected: it does not ship (AC8).
- **`dashboard` measuring all of history** was rejected for its cost on every `/{project}:status`: `measure-reopenings` took 1.65 s of wall time over all history (`--since=2000-01-01`) against 1.24 s over the default 30 days (one `/usr/bin/time -p` run each, release build, a `git clone --local` of `36669b3c1`, 5,740 commits, 2026-12-07); a rolling window means an old miss ages out of the count, and `--since` still reaches it.
- **An unclaimed commit not making a review owed** was rejected (owner, 2026-11-05), though it is why 12 of the 47 `in-progress` specs with no scenario or data-model edit read `review-owed: true` at `37ec7496`, by `compute-review-scope` on each from a clean tree. Counting only an unclaimed commit on the plan's Affected Files frees 1 of them (015), and counting none frees 3 (015, 059, 061), while an adopter whose commits name no spec could then change a spec's code and reach `done` unread, since the gate compares no code. By a commit-claims estimate over the 126 reopenings since 2026-10-01 at `d62e72f3`, 12 owed a review only for this, holding 3 of 261 runs.
- **A person's lasting keep of a plan section** was dropped (owner, 2026-11-05): `/{project}:analyze` asks nobody about an advisory finding and has no `--waive` (`framework/commands/analyze.md`: step 19 waives one by rule, and its Context takes only a feature and `--all`), so the keep is folding the section under a design-record heading, and a person's waiver stored earlier still holds. 2 of the 70 `specs/*/analysis.md` records at `6aef0472`, 027's and 050's, held a `plan-record` decision, by a search of each record's `decisions:` list. Having `/{project}:prune`'s decline store a waiver was rejected: rewriting the record through `write-analysis` stamps a new `last-run`, which `measure-reopenings` reads as a second analysis run, since a distinct `last-run` inside a reopening is a run (`OpenPass::observe` in `runtime/src/primitives/measure_reopenings.rs`), so it needs a new write path. Letting the rule's waiver keep a section was rejected: `/{project}:prune` would then almost never propose one once a spec is analyzed, against §plan-phase.
- **`/{project}:implement` halting on `review-owed` beside the gate** was rejected (owner, 2026-11-06), though it is one sentence: the gate would still say `passed: true` over an owed review, and only a host following the step would stop. The spec's entry holds the numbers.
- **A new gate tier for contract breaks** was rejected: it falsifies the gating definitions across four specs. A break left open reuses `review-owed` instead, which `/{project}:review` clears.
- **A gate notice for a contract break**, chosen on 2026-11-05, was replaced (owner, 2026-11-06): it let a known broken contract reach `done` with no decision recorded. The spec's entry holds the options and their numbers.
- **Sweeping restatements** was the 2026-11-12 sweep's (`6d45c66b`), as the spec resolves (owner, 2026-11-12): a false statement is corrected under AC12, including one that a data model is canonical, and a true copy of a primitive's behavior becomes a pointer to its compiled description, each `done` spec so edited taking its back-edge.
- **Known limitations.** `measure-reopenings` reads a slug changed mid-reopening as starting there, undercounting that reopening's earlier runs; 0 of the 5 spec renames in history at `c19f160c` fell inside one (`cfae8eb0`'s message), and it reports nothing as over the bound it was not. A consolidated spec's commits touching its directory, and the paths its tag gave a commit while its tree held it, stay its own, named by number, so a spec consolidated below `done` leaves that code unread, as `/{project}:consolidate` claims no review; a commit tagged a spec its own tree does not hold carries no tag (spec 083, AC24). Another session's uncommitted edits stay in scope and in a round, but for a path another open spec's plan holds or one under another spec's directory, which since spec 084 leave the scope (AC23). A change of meaning written only as prose does not reopen. A wrong correction waits for the next analysis. Code committed between a run and its record is read by nothing (spec's Resolved Questions). An agent's call that a fix is mechanical, or a waiver right, stands until someone reads the record. `research.md`'s claim counts are a floor, as its §Claims this work makes false (AC12) states.

## Open Questions Resolved

The spec resolves all of them. Its entry on a reference's rules is why AC9 reaches references at all, and its entry on landing is why every change is in this plan.

## Cross-spec impact

The spec's `cross-spec-impact:` lists what each owes, discharged by a blockquote signpost back-linking this spec, which induces no dependency edge:

| Spec | Surface this changes |
| --- | --- |
| `020-code-review` | The review command and reference; its task 16 |
| `022-deterministic-runtime` | `diff-cross-spec`, tool descriptions, the shared schema |
| `026-framework-self-audit` | Families 1c and 18, which pin the text this amends; neither script's logic changed |
| `030-cross-service-references` | `resolve-references` reads a spec file reached through a link leaving its checkout as broken |
| `041-task-pruning` | Only a person's waiver keeps a plan section from `/{project}:prune`, since the disposition rule waives every `plan-record` finding |
| `048-govern-acquired-runtime` | The bootstrap's command lines quote `{tempdir}`, reversing its plan's waiver, and the shipped hooks drop their `PATH` fallback |
| `049-rename-govern-to-ductus` | A dangling link at a config or session tier is the tier chosen, reported unreadable, never passed over for an older tier or the defaults |
| `050-constitution` | The constitution's five edits, under its size ceiling |
| `051-branch-scoped-spec-numbering` | What the review after a fold reads, which its AC24 requires |
| `055-shared-constitution` | `resolve-constitutions` fails naming a dangling config, never reading it as an empty registry |
| `058-findings-route-at-discovery` | Dispositions; its task 5 waits for this |
| `062-concurrent-session-targets` | A dangling own session record or shared default is reported unreadable, never replaced or adopted over unnamed |
| `063-oversized-artifacts-warn-with-a-fix` | Which trims `check-artifact-size`'s warning says reopen a `done` spec, read by the owed-work rule (spec 084's AC18) |
| `064-pi-host-support` | `configure/pi.md`'s bridge fetch quotes `{tempdir}`, as the bootstrap's command lines do |
| `067-analyze-and-audit-checks` | A condition added to review-state drift |
| `066-audit-records-and-the-completion-gate` | Records, gate, scope; its tasks 17–21 rebase on this |
| `072-governing-documents-stay-within-one-read` | The constitution's ceiling in `scripts/lint-governing-size.sh`, which its signpost records |
| `076-waived-and-deferred-findings-are-distinct-dispositions` | Dispositions; its data model held a false canonicality claim |
| `078-review-fix-rounds-are-re-read-within-a-bound` | The loop; its task 15 waits for this |
| `080-deterministic-runtime-efficiency` | `render-status` escapes a `\|` in its markdown table's cells |
| `084-reopen-for-owed-code-review-every-code-change` | `check-unreviewed-code` fails naming a dangling config, never reading it as `block` |
| `086-review-records-hold-only-what-their-scope-judged` | A first review is one whose record names no finished run, so one follows a run that stopped early |
| `089-the-pipeline-s-own-cost-is-stated-and-bounded` | The constitution's ceiling, its AC2 and Resolved Questions |

Correcting false claims also reopened, by `40b16f375` and `2f6be5089`, `010`, `014`, `019`, `023`, `030`, `032` and `035` (a scenario or data model), and `059` and `062` (a criterion), each with a task naming what its reopening owed. These owe no back-link; the correction names this spec in its commit.

---
spec: 041-task-pruning
last-run: 2026-12-05T00:40:56Z
reviewed-against: db5494d04f7ca71eb625d79e3b616ec45e590b74
diff-base: 782083e94e42608abab322d6e3dc218a8b8437c1
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 11
scope: 14
unread:
  - runtime/CHANGELOG.md
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
excluded: 612
contract-breaks: 0
open-findings:
  - specs/041-task-pruning/scenarios/a-pruned-task-number-is-never-reissued.md
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: d0e548b46947c0b1b1d0d47dca1afda37034c15324d3ac6b816a47e64043d8a8
  scenarios/a-plan-edit-does-not-reopen-a-done-spec.md: 24af928b2434d298b9d3b1e9fe389193e4488a61ce1af643ac3bfb4094e7ac72
  scenarios/a-pruned-task-number-is-never-reissued.md: 7d97f1b790d2b12d3b1630cc78f24eac2aff167c9ab932b436964f0f50205d06
  scenarios/a-suffixed-task-number-is-a-task.md: 1e9ba09f8f209040b965e43d0276f8037baa46c811c0ea60b811738f7a6b5181
  scenarios/an-open-fenced-block-or-comment-is-not-examined.md: 4f9252380ba21bb4bd80e3f0ca308a75cc3fe001b7f688ecae7d1a84f08a00c5
  scenarios/plan-records-the-design-as-it-stands.md: b3bfd54321552fcc9e32f91dfa5b24a21a923685937f661a38e78b8ed67d5658
  scenarios/prune-all-walks-every-spec.md: cf3a0fea6a054194b629cc0fa7e81251eeadddf73c39952608790444209f7712
  scenarios/prune-reduces-the-spec-directory.md: e2da5f52b4a77213a6e360919568f3603193942cec8179097e5b2cdc6c3e9c2d
  scenarios/prune-walks-the-project-files.md: 30bc1da9f4e64632b33648906f36c58ad07cd4e8773bc13d9d7efd5d8f88b1ef
criteria-judged: 21
criteria-met: 21
criteria-verdicts:
  - label: AC1
    digest: 9f050a47d6b52ba69ad98dca64013b58fcec10897a64db63cb5d081b007c4944
  - label: AC2
    digest: c80b5006d5e9027514b4398d238a32fdeea50bf46757e161c919607a7a78f524
  - label: AC3
    digest: 34c9290f480390def128cd8b87f020cfa5626b9f643e1d50ea4e21894b15aaa0
  - label: AC4
    digest: eec18ed499c9a988f5eb4c4bf3e640c19b197768b6dfef087a45e2a2092211e0
  - label: AC5
    digest: 6fd5f15fc8ec2788feb3b7184e7ca7ba376c148c5c4135ea3614ecf7e9c52865
  - label: AC6
    digest: 9705c5b6ee10f7cf1096fdd2dd4132a5c206ddbdaf74a12427e2eaf046c4082c
  - label: AC7
    digest: c80bf0600e0deb0dded57acb4c29cf8fb9f7fa74d88ba177bb62a2f4152833d5
  - label: AC8
    digest: bd4e3a8c6875707047e32acb7086f8af49ad631fb9af85417af8f83a2cdf1704
  - label: AC9
    digest: 8b4ba334d8626204c669601a8d7250bd0775c7828fff1e81cf3188b5a5b05173
  - label: AC10
    digest: e8b21b31ef579797acfecd644debbf3063aed9702a265a2fbb7ca91bc11f2835
  - label: AC11
    digest: 1b71ebf012ee04d7e147d25edde00e7fb35043c5857dca7e049e5a0c2cdd1b35
  - label: AC12
    digest: 7585d9d0936462194fbe2300536325059eb61a1e3f3e92b6a92fd578102d5082
  - label: AC13
    digest: 1a1f907788205a43f9f4b0953c19a8954ea2f0f567fbc3832a4f4271d76797a6
  - label: AC14
    digest: a61d9089be169aea9fee866b809d6adaf92a1070c8733aa13953285e4272082c
  - label: AC15
    digest: fc32216d371a64363fc012302974f73b671d335fa2689c5f5b68df476a05033e
  - label: AC16
    digest: f7919d0e9a33d3590016a4d662665b92f7fede79775f87baa21d4a118a98b398
  - label: AC17
    digest: e58fb58b1d607efc59e5ce0202f08c76dafe2c997cf45ce4b646b00ce5d9527b
  - label: AC18
    digest: d2032eb9382fc36598f77ef4907b1afc8281c807bf4215b1f7c0f135f0345642
  - label: AC19
    digest: cea81013cbe9b394b78745fc8c70b5ca5eb1dcb4202fee3c5d6c449178a3b2c2
  - label: AC20
    digest: de03f1ce630ff02e0501143c417418bde819d7a320b0520dc34456d737c529aa
  - label: AC21
    digest: 72c83d3baf107c61f90402e59a68b10ce4e27720284bfd284aba11cc5a488c35
blocking: false
dispositions:
  fixed: 1
  deferred: 0
  waived: 16
  undispositioned: 0
decisions:
  - key: "contract: the two flattened Option result halves allow neither or both; an untagged enum would keep exactly one — `runtime/src/schema/primitives.rs:2864`"
    outcome: waived
    reason: rmcp refuses a tool output schema that is not an object, and an untagged enum's root is anyOf; AGENTS.md records the flattened-halves design
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "efficiency: the prune-plan walk runs inline on the async worker and reads HEAD per done spec, even for specs it then drops — `runtime/src/mcp/server.rs:710`"
    outcome: waived
    reason: one HEAD read per done spec is not the unbounded revwalk the blocking pool is scoped to, and a spec it drops still needs the answer to know it can be dropped
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "simplicity: check_stuck converts the tasks path to a git path twice — `runtime/src/primitives/check_stuck.rs:91`"
    outcome: waived
    reason: the helper takes a project-relative path by design; the cost is one string build
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "reuse: three sha256-to-hex spellings across analyze_subjects, prune_plan and fetch_archive — `runtime/src/primitives/analyze_subjects.rs:202`"
    outcome: waived
    reason: consolidating them touches fetch-archive (048) for no change in behavior
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "edge: split_frontmatter takes a later bare-LF --- as the fence when the frontmatter closes with CRLF — `runtime/src/primitives/mod.rs:857`"
    outcome: waived
    reason: no such mixed-ending file exists here, and the fix reaches every frontmatter reader for a case not seen
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "reuse: the prune-tasks and prune-plan walk skeletons are near-copies — `runtime/src/primitives/prune_plan.rs:210`"
    outcome: waived
    reason: the walks differ in what they list and how; a shared skeleton would be generic over both results for one loop
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "contract: an applying prune-tasks walk that errors on a later spec returns no record of the reductions it already wrote — `runtime/src/primitives/prune_tasks.rs:176`"
    outcome: waived
    reason: each write is atomic and idempotent, so re-running the walk resumes; the data model and plan now say so
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "test: no prune-plan test that a preview on a done spec errors when HEAD cannot be read, or on a malformed decisions list — `runtime/src/primitives/prune_plan.rs:299`"
    outcome: waived
    reason: the preview and apply share one reopen computation, whose unreadable-HEAD error is tested through an apply, and the decisions reader's refusal is tested where it lives
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "reuse: AGENTS.md entries restate 061's rationale and the recommendations rule, and carry dated measurements of 022's record and the file's size — `AGENTS.md:46`"
    outcome: waived
    reason: each records what a rule cost here at a dated moment, which is what the file is for; classification to the constitution is 050's backlog
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "prose: prune.md's opening and step 5 are long, nested sentences — `framework/commands/prune.md:8`"
    outcome: waived
    reason: readability of correct procedure text; the content is accurate after this run's fixes
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "claim: AC11 names only the --reset divergence while the design-record heading set has one too — `specs/041-task-pruning/spec.md:56`"
    outcome: waived
    reason: AC11 is the tasks.md criterion; the plan's bounded divergence is stated in prune.md, analyze.md and the plan-records scenario
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "claim: plan.md narrates the change it makes (gains, is sharpened, is corrected) inside the design record — `specs/041-task-pruning/plan.md:178`"
    outcome: waived
    reason: a plan describes the change it makes; these sentences state the design, not a history of revisions to it
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "reuse: the design-record headings are listed in 041's plan, data model and plan-records scenario beside the template — `specs/041-task-pruning/data-model.md:231`"
    outcome: waived
    reason: the data model is the contract the drift test holds the runtime constant to, and the scenario records the decision that chose the set
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "stale: 058's spent tasks cite analyze step 16, and 058's plan keeps a now step 19 history sentence and line citations — `specs/058-findings-route-at-discovery/plan.md:351`"
    outcome: waived
    reason: spent tasks are not rewritten, the history sentence was discarded in 048's review (f7c14890), and path:line citations are provenance AGENTS.md says not to sweep
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "stale: 060's plan cites analyze.md line numbers that moved, and a 058 scenario's Context describes the pre-fix behavior — `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md:87`"
    outcome: waived
    reason: path:line provenance, and a Context section records what motivated its scenario
    decided-at: 2026-10-01T18:24:24Z
    decided-by: andy@stone.dev
  - key: "other: the plan.md and tasks.md filename literals are repeated with no shared constant (CFG-CONST-001 note) — `runtime/src/primitives/analyze_subjects.rs`"
    outcome: waived
    reason: a pre-existing pattern across 14 and 15 modules with no shared constant; introducing one is its own change
    decided-at: 2026-10-27T04:19:28Z
    decided-by: andy@stone.dev
  - key: "perf: analyze_freshness re-reads spec.md its callers already parsed — `runtime/src/primitives/analyze_subjects.rs`"
    outcome: waived
    reason: one small file read per call, negligible
    decided-at: 2026-10-27T04:19:28Z
    decided-by: andy@stone.dev
  - key: "edge: an unreadable plan.md or tasks.md on a done spec is dropped like an edit in place and reads current — `runtime/src/primitives/analyze_subjects.rs`"
    outcome: waived
    reason: "contrived: no command writes an unreadable plan or task list"
    decided-at: 2026-10-27T04:19:28Z
    decided-by: andy@stone.dev
  - key: "edge: an in-place plan or tasks edit that could produce a blocking analyze finding is still ignored on a done spec — `runtime/src/primitives/analyze_subjects.rs`"
    outcome: waived
    reason: "the chosen design: only a deletion is kept, and the one consumer is the advisory review row"
    decided-at: 2026-10-27T04:19:28Z
    decided-by: andy@stone.dev
  - key: "other — reuse: tasks_counter::frontmatter_end hand-rolls the opening and closing fence split that `split_frontmatter_with_offset` (mod.rs:1024) provides (`content.len() - body.len()` is the same end offset). Not replaced, because the two differ on a closing fence followed by trailing whitespace (tasks_counter accepts `--- `, the shared one does not) and on the error (MalformedTasks naming the counter's cause, against UnclosedFrontmatter), and the data-model's malformed-tasks row and the compiled descriptions pin the first. — `runtime/src/primitives/tasks_counter.rs:19`"
    outcome: waived
    reason: the shared splitter differs in the two ways named, both of which the data model's malformed-tasks row and the descriptions fix for tasks.md; delegating would move behavior a caller reads, and the helper is 15 lines with its own tests
    decided-at: 2026-11-15T19:22:01Z
    decided-by: rule
  - key: other — AC21 and the scenario bind `append-task`'s numbering, so after a `--reset` the counter is kept but `/plan`, which the spec's re-derivation contract has the operator run to repopulate, writes `## 1.` onward by hand and so assigns numbers the reset removed. The counter then sits above the new numbers (a gap, never a duplicate for a later append). The scenario's Behavior states `a task number in use before the prune is never assigned to a new task` generally, while its mechanism and AC21 bind only append-task. — `specs/041-task-pruning/scenarios/a-pruned-task-number-is-never-reissued.md:13`
    outcome: deferred
    target: specs/041-task-pruning/tasks.md
    task: "31"
    reason: "a real bug (AC31): the scenario's Behavior and its mechanism disagree; the agent's recommendation, applied under the operator's delegation, 2026-12-07"
    real-bug: true
    decided-at: 2026-12-07T23:29:03Z
    decided-by: andy@stone.dev
  - key: "other — a symbolic-link loop at a project file reads `outside-project` though it leaves nothing. `validate_contained` answers InvalidPath for a link it cannot resolve, and `read_subject` and `search` map every InvalidPath to the outside state. Run on a fixture where AGENTS.md is a link to itself, the built binary printed state `outside-project`. The descriptions, data model and prune.md say \"resolving outside the project\". — `runtime/src/primitives/prune_project.rs:243`"
    outcome: waived
    reason: the file is neither read nor written either way, and prune.md has the host report it as not examined with its path, so the safe direction holds; a link loop is no file the walk could examine
    decided-at: 2026-11-15T19:22:01Z
    decided-by: rule
  - key: perf — `search` calls `validate_contained` for every candidate, and each call re-resolves the project root (`canonical_base`) and lstats each path component. On a fixture repository with 20,002 tracked files the whole preview took 0.59 s wall (0.05 s user, 0.54 s system), so the per-file check is not the cost that matters beside the read it guards. — `runtime/src/primitives/prune_project.rs:600`
    outcome: waived
    reason: measured on the built binary at 20,002 tracked files; `rewrite_spec_links` already calls the same function per referrer, and hoisting the root's resolution needs `check_links_on`, which is private to primitives/mod.rs
    decided-at: 2026-11-15T19:22:01Z
    decided-by: rule
  - key: "reuse — three sites map `validate_contained`'s InvalidPath to an 'outside the project' outcome and decide the other errors differently: `read_subject` (other errors read `unreadable`), `search` (other errors fail the call) and `rewrite_spec_links` (other errors fail the call). — `runtime/src/primitives/prune_project.rs:243`"
    outcome: waived
    reason: each site pairs the test with a different outcome and different handling of the other errors, so a shared helper would take a closure per caller for a two-arm match
    decided-at: 2026-11-15T19:22:01Z
    decided-by: rule
  - key: "bug — a FIFO at one of the four project files hangs `prune-project`: `std::fs::read` blocks on it, with no check that the path is a regular file. Run on a fixture where AGENTS.md was a FIFO, the built binary did not return before a 4 s alarm (exit 142). `rewrite_spec_links` refuses a non-regular file before opening it for the same reason. task 25's containment does not reach it. — `runtime/src/primitives/prune_project.rs:250`"
    outcome: waived
    reason: contrived (an operator-placed FIFO at a project document in a local single-operator tool), pre-existing, and BE-TIMEOUT-001 leaves local file I/O alone
    decided-at: 2026-11-15T19:22:01Z
    decided-by: rule
  - key: "perf — prune-plan's stale-sections is a list the result returns and the bound does not reach: it echoes one heading per entry of the caller's own remove list, so the result grows with the request, never with the corpus or the plan. Listing every collection the call returns: sections is bounded by place; stale-sections is bounded by the request; size-before and size-after are fixed; a walk's features and skipped are bounded whole by bound_walk. Task 26's done-when and the plan's enumeration read as if every list were held, though the plan's parenthesis names only three. — `runtime/src/primitives/prune_plan.rs:311`"
    outcome: waived
    reason: stale-sections holds at most one heading per remove entry the caller sent, so its size is set by the request the host built from the sections it had read; nothing in the corpus or the plan grows it, and moving it to a file would hide the one list the host must see on a refused apply
    decided-at: 2026-11-15T21:49:49Z
    decided-by: rule
  - key: other — 041's AC7 and prune.md's Scope Boundaries say prune writes no backup file or gitignored sidecar. With prune-plan's single-feature result bounded, prune now writes a list file under the gitignored results directory past the read size, as prune-tasks has since spec 080 and prune-project since 075. The wording is literally false for those runs. — `specs/041-task-pruning/spec.md:54`
    outcome: waived
    reason: AC7 and the Scope Boundaries sentence bar a backup of pruned content; the list file holds each section's heading, size, digest and finding, never its text (PlanSection has no text field, checked in schema/primitives.rs), so pruned content stays recoverable only from git
    decided-at: 2026-11-15T21:49:49Z
    decided-by: rule
  - key: perf — the single-feature bounding builds an owned serde_json value of every section through json! on every call, including the common inline one, before place measures the summary; place takes any Serialize, so the copy is only needed when the file is written. prune_tasks does the same. — `runtime/src/primitives/prune_plan.rs:181`
    outcome: waived
    reason: one copy of a list bounded by the plan's section count, a few hundred bytes a section, on a local call made a handful of times per run
    decided-at: 2026-11-15T21:49:49Z
    decided-by: rule
  - key: perf — reduce copies tasks.md out of its snapshot (text().map(str::to_string)), so each feature in an all walk holds the file three times (snapshot bytes, content, new_content) until write_walk runs. — `runtime/src/primitives/prune_tasks.rs:406`
    outcome: waived
    reason: one copy of a task list of a few KB per spec, held for the length of one walk on a local call
    decided-at: 2026-11-16T01:54:12Z
    decided-by: rule
  - key: "test: `scripts/mutation/prune-open-region.py` has no mutant for the frontmatter line offset of `OpenRegion::tail` or for prune-plan's `.tail(0)` — `scripts/mutation/prune-open-region.py`"
    outcome: waived
    reason: the tests the_tail_line_counts_the_frontmatter and the plan tail test assert the figure, so a mutant would be redundant
    decided-at: 2026-11-20T00:43:45Z
    decided-by: rule
  - key: "pipeline-machinery: `/analyze` step 16's sentence about `unexamined-tail` has no record field to land in, since `UNEXAMINED_REASONS` in `runtime/src/primitives/write_analysis.rs` has no reason for a partly examined plan, in `framework/commands/analyze.md` — `framework/commands/analyze.md`"
    outcome: waived
    reason: the analysis record's closed reason set belongs to 066 and 067, and the step reports the partial examination in the run
    decided-at: 2026-11-20T00:43:45Z
    decided-by: rule
  - key: "quality: each prune apply leaves 0-byte gitignored lock files under `.ductus/locks/`, which AC7's no gitignored sidecar might be read to exclude, from the write guard in `runtime/src/primitives/mod.rs` — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: the lock files hold no pruned content, and AC7 bars a backup of it
    decided-at: 2026-11-20T00:43:45Z
    decided-by: rule
  - key: "quality: the last sentence of `PRUNE_PROJECT` in `runtime/src/schema/descriptions.rs` can be read as saying a later rewrite's re-check writes nothing, which only the home-to-create check guarantees — `runtime/src/schema/descriptions.rs`"
    outcome: waived
    reason: "low confidence: the sentence's nearest antecedent is the home to create, which it states correctly, and the wording predates this window"
    decided-at: 2026-11-20T00:43:45Z
    decided-by: rule
  - key: "reuse: `PruneReviewWalk` repeats the fields of `PruneWalk<T>` — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: its skipped entries are `ReviewSkipped` and it carries no unexamined count, so sharing `PruneWalk` would take a second type parameter for its one caller; the type is spec 086's `prune-review`'s
    decided-at: 2026-11-27T18:42:31Z
    decided-by: rule
  - key: test — the deleted-from-worktree case of `unreadable` that cd16d9c2's `PRUNE_PROJECT`, `ProjectSearch` doc and CHANGELOG entry state is not tested apart; only the directory-where-a-file-is case is — `runtime/src/primitives/prune_project.rs`
    outcome: waived
    reason: "no bug: a file deleted from the working tree reaches the same failed read in `search` and `moves::search` as the directory case the tests drive, so they fail when the naming is removed and QUAL-TEST-001 holds; a variant would test the operating system's error kind, not this code"
    decided-at: 2026-12-05T00:40:56Z
    decided-by: rule
  - key: reuse — `prune_project::search` and `moves::search` repeat the contain, read and name-unreadable loop over `tracked_project_paths`, differing only in the per-file match — `runtime/src/primitives/prune_project/moves.rs`
    outcome: waived
    reason: "a refactor that changes no behavior: each loop returns its own result shape, and both share `validate_contained` and one definition of the lists, so they cannot drift on what is contained or unread"
    decided-at: 2026-12-05T00:40:56Z
    decided-by: rule
  - key: perf — `bound` builds the whole `lists` value on every call, the common inline one included, before `bounded_lists::place` measures the result — `runtime/src/primitives/prune_project.rs`
    outcome: waived
    reason: one in-memory copy of a result bounded by the project files' entries, the pattern the stored prune-plan and prune-tasks decisions waived; no behavior is wrong
    decided-at: 2026-12-05T00:40:56Z
    decided-by: rule
  - key: other — the data model stood at 49,994 bytes against the 50,000-byte read size, so its next growth would be refused — `specs/041-task-pruning/data-model.md`
    outcome: waived
    reason: no limit is passed, and this run's fix took the file to 49,688 bytes; a split is owed only by an edit that would pass the limit, which the pre-commit hook refuses
    decided-at: 2026-12-05T00:40:56Z
    decided-by: rule
---

# Review — 041-task-pruning

## Summary

The window since `782083e9`, 041's last review, whose one code change is `cd16d9c2`, shared with 087. Read at the depth the operator chose on 2026-12-04: every scope entry whole but three, listed unread: `runtime/CHANGELOG.md`, `runtime/src/schema/primitives.rs` and `runtime/src/schema/descriptions.rs`, read only at `cd16d9c2`'s hunks with 8 lines of context. The prior `review.md`, which this run replaces, was read for its `decisions:` list. Two passes parts by behaviour, the code and the command with the spec's artifacts, each ran all five passes over the five loaded rule files read whole (232,248 bytes), `AGENTS.md` from its Gotchas on and `specs/system.md`, which has no parts: no MUST or SHOULD. A criteria part judged all 21 criteria met, AC9, AC11 and AC19 in their current text for the first time, running the prune tests and driving `prune-tasks` on a scratch project. Under 079's AC31 and AC32, which the operator applied on 2026-12-04: the data model's stale list of serialized types, a real bug, was fixed in the run; every other observation shows no bug and is waived by the rule or by its stored decision. Outside the scope: `tracked_project_paths` in `runtime/src/primitives/mod.rs` drops a non-UTF-8 index path in silence, a real bug the operator deferred to 022's task 77, which reopened 022; and `runtime/src/primitives/prune_tasks.rs`' test `a_reset_keeps_the_counter_and_a_file_without_one_gains_none` is misnamed, since the file it first resets has no counter and gains one; neither is recorded here.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

43 of 415 commits in the window left a path to no spec.

21 of 21 acceptance criteria judged met.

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

- AC1 — met: framework/commands/prune.md exists; steps 1-3 resolve the session target and call prune-tasks and prune-plan on it (prune-review too, per spec 086).
- AC2 — met: prune_tasks.rs reduce_keep_pending; test keep_pending_drops_spent_preserves_pending_and_prose passes; release-binary run on a scratch tasks.md went 213 to 147 bytes.
- AC3 — met: prune_tasks.rs Block::classification and reduce_keep_pending drop only Spent (>=1 box, all checked); tests keep_pending_keeps_a_phase_it_did_not_empty and keep_pending_phased_drops_spent_and_empty_phase pass; scratch run kept the section with one unchecked box.
- AC4 — met: join_blocks seams plus tests asserting no triple newline and one trailing newline; npx markdownlint-cli2 on a real release-binary output reported 0 issues; read-tasks parses it; no committed test lints output and no analyze task-consistency run was driven.
- AC5 — met: prune.md step 7 calls gate-confirm before any apply:true call and a declined gate leaves tasks.md unchanged; preview_does_not_write passes and the runtime writes only on apply.
- AC6 — met: prune_tasks.rs reduce_reset writes frontmatter + H1 + CANONICAL_EMPTY_TASKS_BODY; tests reset_produces_template_state_when_done, a_reset_keeps_the_frontmatter_block and a_reset_keeps_the_counter_and_a_file_without_one_gains_none pass.
- AC7 — met: the only write is ReadSnapshot::write_if_unchanged (tempfile + rename in the same dir, tests a_failed_write_leaves_the_tasks_unchanged_and_no_tempfile in append_task and mark_task); neither prune primitive writes a sidecar, prune.md Scope Boundaries says so.
- AC8 — met: prune_tasks.rs reduce gate (status==done or force); tests reset_blocked_on_non_done_without_force and reset_forced_on_non_done_writes pass; scratch in-progress run returned gate blocked-needs-force with applied:false and the file unchanged; step 6 names status and the keep-pending default.
- AC9 — met: tasks: nothing_to_prune and applied=false (keep_pending_no_op_when_nothing_spent, keep_pending_keeps_a_phase_it_did_not_empty; scratch second apply wrote nothing); plan: no proposed section gives no write; review: prune_review.rs applied = args.apply && edits.changes() (test a_record_with_nothing_to_drop_or_rewrite_is_not_written); the report is step 6's early exit, which rightly excludes unexamined-tail and ownership not-examined per the Edge Case, and that report is command prose with no executable test.
- AC10 — met: prune.md step 1 stops with no target and directs to /target; steps 2-3 stop with neither tasks.md (TasksFileMissing) nor plan.md (prune-plan missing, test a_missing_plan_is_reported_not_an_error) and direct to /plan.
- AC11 — met: reduce/Reduction::write build and write the file inside prune_tasks.rs and PruneTasksSummary carries no body; production code never reads specs/templates/tasks.md (only the test canonical_empty_body_matches_template reads the framework template), so a reset writes the compiled CANONICAL_EMPTY_TASKS_BODY; tests assert the exact bytes, but none sets up a customized project template, so that half holds by construction.
- AC12 — met: framework/constitution.md Tasks Phase: tasks.md is an ephemeral work-tracking artifact, distinct from the durable spec.md, data-model.md, scenarios and rules.
- AC13 — met: shared parsers skip comments via SkipScanner; test reset_output_parses_as_zero_tasks passes (read_tasks reports zero, append_task numbers from 1 once the counter is removed).
- AC14 — met: check_artifacts.rs scenario_mapped reads tasks history; tests a_task_pruned_by_keep_pending_satisfies_the_mapping and a_task_removed_by_a_reset_satisfies_the_mapping pass; framework/reference/analyze.md says an absent (pruned) scenario task is not incomplete.
- AC15 — met: prune.md step 9 requires moves and removal confirmed together via gate-confirm, routes project-only knowledge through the --project routing, names wider knowledge for the operator, puts owed work on a pending task, and leaves a declined section byte-for-byte; prune-plan removes only listed sections (test remove_and_apply_come_together); the confirmation is command procedure with no executable test.
- AC16 — met: prune_plan.rs DESIGN_RECORD, is_design_record (eq_ignore_ascii_case), segment via OpenRegion, PlanSection (no text), claim/stale_sections; tests design_record_matches_the_plan_template, headings_compare_case_insensitively, a_heading_inside_a_fence_or_a_comment_is_not_a_section and the changed-section test (apply writes nothing, not even the unchanged section's removal) pass.
- AC17 — met: prune_plan.rs outside_record decided = Waived and not by_rule and same_key; tests a_stored_waiver_sets_decided and a_waiver_the_rule_made_does_not_set_decided pass; prune.md step 5 keeps decided sections and lists them as kept.
- AC18 — met: framework/commands/analyze.md step 16 records every listed section on planned-or-later as Advisory under the result's own finding, built by prune_plan.rs plan_section_finding; analyze_tally.rs handles prune-plan decided or not.
- AC19 — met: prune.md step 11 flips with set-status from:done only when check-owed-work (owed_work.rs: unchecked box in tasks.md or unticked criterion) reports owes:true on the tree the run left, performs a reopen already named in the preview or confirmation, asks before an unnamed one, and keeps status of a spec it wrote nothing to; prune_plan.rs reopen_required is diff-based via adds_unchecked_box (tests a_removal_only_diff_does_not_reopen, a_changed_design_record_section_does_not_reopen, an_added_unchecked_task_reopens pass, as do check_owed_work and set_status from-guard tests); step 11 itself is host procedure with no executable test.
- AC20 — met: constitution.md Plan Phase states a plan records the design as it stands, its design record is the template's own ## sections, and where each other kind of content goes; framework/templates/spec/plan.md holds the seven sections /plan fills (commands/plan.md steps 4-6 name Technical Decisions, Affected Files, Trade-offs); templates/spec/tasks.md guidance comment carries the working-notes text.
- AC21 — met: tasks_counter.rs, prune_tasks.rs reduce (counter set past highest_present when removed>0, never lowered, reset keeps frontmatter), append_task.rs next_task_number = max(counter, highest+1) then advances; tests a_pruned_top_number_is_not_reissued_by_the_next_append, a_prune_never_lowers_an_existing_counter, a_counter_at_or_below_the_highest_number_never_duplicates and a_file_without_a_counter_gains_none pass.

## Observations

- other — a symbolic-link loop at a project file still reads `outside-project` though it leaves nothing — `runtime/src/primitives/prune_project.rs` — **waived**: the file is neither read nor written either way, and prune.md has the host report it as not examined with its path, so the safe direction holds; a link loop is no file the walk could examine (decided by the rule)
- perf — `search` still calls validate_contained for every candidate, re-resolving the project root each time — `runtime/src/primitives/prune_project.rs` — **waived**: measured on the built binary at 20,002 tracked files; `rewrite_spec_links` already calls the same function per referrer, and hoisting the root's resolution needs `check_links_on`, which is private to primitives/mod.rs (decided by the rule)
- reuse — the sites mapping validate_contained's InvalidPath to an outside-the-project outcome still decide the other errors each their own way (read_subject, search, moves::search, rewrite_spec_links) — `runtime/src/primitives/prune_project.rs` — **waived**: each site pairs the test with a different outcome and different handling of the other errors, so a shared helper would take a closure per caller for a two-arm match (decided by the rule)
- bug — a FIFO at a tracked path still hangs `prune-project`: std::fs::read in search and moves::search, and ReadSnapshot::read for a project file, block on it with no regular-file check — `runtime/src/primitives/prune_project.rs` — **waived**: contrived (an operator-placed FIFO at a project document in a local single-operator tool), pre-existing, and BE-TIMEOUT-001 leaves local file I/O alone (decided by the rule)
- quality — the last sentence of `PRUNE_PROJECT` can be read as saying a later rewrite's re-check writes nothing, which only the home-to-create check guarantees — `runtime/src/schema/descriptions.rs` — **waived**: low confidence: the sentence's nearest antecedent is the home to create, which it states correctly, and the wording predates this window (decided by the rule)
- other — stored decision stands: the prune result types flatten two Option halves, so a result may carry neither or both — `runtime/src/schema/primitives.rs` — **waived**: rmcp refuses a tool output schema that is not an object, and an untagged enum's root is anyOf; AGENTS.md records the flattened-halves design
- claim — AC11 names only the --reset divergence while the design-record heading set has the same bounded divergence — `specs/041-task-pruning/spec.md` — **waived**: AC11 is the tasks.md criterion; the plan's bounded divergence is stated in prune.md, analyze.md and the plan-records scenario
- claim — plan.md narrates changes (gains, sharpened, rewritten, Refresh, renumbered steps) inside Technical Decisions and Affected Files, against the plan-phase rule that a plan records the design as it stands — `specs/041-task-pruning/plan.md` — **waived**: a plan describes the change it makes; these sentences state the design, not a history of revisions to it
- reuse — the design-record headings are listed in the plan, the data model table and the plan-records scenario beside the template — `specs/041-task-pruning/data-model.md` — **waived**: the data model is the contract the drift test holds the runtime constant to, and the scenario records the decision that chose the set
- other — prune.md's opening paragraph and steps 5, 6 and 9 are long nested sentences — `framework/commands/prune.md` — **waived**: readability of correct procedure text; the content is accurate after this run's fixes
- other — AC7 and prune.md's Scope Boundaries say prune writes no backup file or gitignored sidecar, yet the prune primitives write a list file under gitignored .ductus/results past the read size and each apply leaves lock files — `specs/041-task-pruning/spec.md` — **waived**: AC7 and the Scope Boundaries sentence bar a backup of pruned content; the list file holds each section's heading, size, digest and finding, never its text (PlanSection has no text field, checked in schema/primitives.rs), so pruned content stays recoverable only from git (decided by the rule)
- reuse — PruneReviewWalk repeats the fields of PruneWalk<T> — `runtime/src/schema/primitives.rs` — **waived**: its skipped entries are `ReviewSkipped` and it carries no unexamined count, so sharing `PruneWalk` would take a second type parameter for its one caller; the type is spec 086's `prune-review`'s (decided by the rule)
- test — the deleted-from-worktree case of `unreadable` that cd16d9c2's `PRUNE_PROJECT`, `ProjectSearch` doc and CHANGELOG entry state is not tested apart; only the directory-where-a-file-is case is — `runtime/src/primitives/prune_project.rs` — **waived**: no bug: a file deleted from the working tree reaches the same failed read in `search` and `moves::search` as the directory case the tests drive, so they fail when the naming is removed and QUAL-TEST-001 holds; a variant would test the operating system's error kind, not this code (decided by the rule)
- reuse — `prune_project::search` and `moves::search` repeat the contain, read and name-unreadable loop over `tracked_project_paths`, differing only in the per-file match — `runtime/src/primitives/prune_project/moves.rs` — **waived**: a refactor that changes no behavior: each loop returns its own result shape, and both share `validate_contained` and one definition of the lists, so they cannot drift on what is contained or unread (decided by the rule)
- perf — `bound` builds the whole `lists` value on every call, the common inline one included, before `bounded_lists::place` measures the result — `runtime/src/primitives/prune_project.rs` — **waived**: one in-memory copy of a result bounded by the project files' entries, the pattern the stored prune-plan and prune-tasks decisions waived; no behavior is wrong (decided by the rule)
- other — the data model's opening listed only the serialized types of `prune-tasks` and `prune-plan`, a closed enumeration gone stale once `prune-review` and `prune-project` joined; it now points at `runtime/src/schema/primitives.rs` for all four — `specs/041-task-pruning/data-model.md` — **fixed** (decided by the rule)
- other — the data model stood at 49,994 bytes against the 50,000-byte read size, so its next growth would be refused — `specs/041-task-pruning/data-model.md` — **waived**: no limit is passed, and this run's fix took the file to 49,688 bytes; a split is owed only by an edit that would pass the limit, which the pre-commit hook refuses (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/log.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/review.md`
- `.gitattributes`
- `.githooks/pre-commit`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-log.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `AGENTS.md`
- `README.md`
- `docs/configuration.md`
- `docs/cross-service-references.md`
- `docs/rules.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/ductus.md`
- `framework/bootstrap/govern.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
- `framework/commands/clarify.md`
- `framework/commands/fold.md`
- `framework/commands/link.md`
- `framework/commands/log.md`
- `framework/commands/review.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/implement.md`
- `framework/reference/review.md`
- `framework/rules/observability-backend.md`
- `framework/rules/security-backend.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/README.md`
- `runtime/legacy-prose-commands.txt`
- `runtime/rust-toolchain.toml`
- `runtime/src/host.rs`
- `runtime/src/interpreter/mod.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/code_rule.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/commit_tag.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/installed_paths.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
- `runtime/src/primitives/mod.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/process_waivers.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/prune_review.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/registry.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/config_unknown_keys.rs`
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
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/mcp.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/walker.rs`
- `scripts/analyze/detect.py`
- `scripts/audit/README.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departures-bounded.py`
- `scripts/mutation/destination-checks.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-fold-write-spec-body-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/render-help.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-view-identity.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/tool-loading.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/unreviewed-code-084.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-mutation-run.py`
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
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/003-bootstrap-automation/plan.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/spec.md`
- `specs/007-govern-workflow/tasks.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/spec.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/scenarios/settings-template-bash-allowlist.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/012-multi-agent-govern/tasks.md`
- `specs/013-text-first-artifacts/plan.md`
- `specs/013-text-first-artifacts/scenarios/criterion-identifiers.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/analysis.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/016-cross-cutting-rules/plan.md`
- `specs/016-cross-cutting-rules/spec.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/data-model.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
- `specs/019-config-decisions/tasks.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/plan.md`
- `specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md`
- `specs/020-code-review/scenarios/waiver-expiry.md`
- `specs/020-code-review/spec.md`
- `specs/020-code-review/tasks.md`
- `specs/021-runtime-boundary/plan.md`
- `specs/021-runtime-boundary/review.md`
- `specs/021-runtime-boundary/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/append-primitive-marker-normalization.md`
- `specs/022-deterministic-runtime/scenarios/apply-manifest-substitution-contract.md`
- `specs/022-deterministic-runtime/scenarios/ask-consolidation.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/coverage-expansion-primitives.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
- `specs/022-deterministic-runtime/scenarios/parser-nested-list-continuation.md`
- `specs/022-deterministic-runtime/scenarios/parser-walker-conventions.md`
- `specs/022-deterministic-runtime/scenarios/resolve-references-cli-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/routing-ranks-by-claimed-path.md`
- `specs/022-deterministic-runtime/scenarios/runtime-review-019-hardening.md`
- `specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/scenarios/write-session-primitive.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-canonicalize-paths.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
- `specs/024-rule-loader/plan.md`
- `specs/024-rule-loader/spec.md`
- `specs/025-rule-opt-out/analysis.md`
- `specs/025-rule-opt-out/plan.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/025-rule-opt-out/spec.md`
- `specs/025-rule-opt-out/tasks.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/plan.md`
- `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/027-bootstrap-migration-registry/tasks.md`
- `specs/029-bootstrap-runtime-autowire/plan.md`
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
- `specs/033-rule-surface-setting/spec.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/tasks.md`
- `specs/039-reliability-backend-rules/plan.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/tasks.md`
- `specs/040-configurable-specs-dir/analysis.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/040-configurable-specs-dir/scenarios/command-prose-resolves-spec-root.md`
- `specs/040-configurable-specs-dir/spec.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
- `specs/043-workflows-sunset/analysis.md`
- `specs/043-workflows-sunset/plan.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/044-relocate-constitution-under-govern-directory/plan.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/046-scenario-open-question-visibility/tasks.md`
- `specs/047-analyze-findings-durability/plan.md`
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
- `specs/050-constitution/scenarios/a-retired-filename-leaves-a-decision-record.md`
- `specs/050-constitution/scenarios/adopter-practices-classified-for-promotion.md`
- `specs/050-constitution/scenarios/artifacts-are-as-short-as-their-required-content.md`
- `specs/050-constitution/scenarios/findings-route-by-scope.md`
- `specs/050-constitution/scenarios/knowledge-routes-by-population-not-by-kind.md`
- `specs/050-constitution/scenarios/reports-end-with-the-remaining-work.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/052-spec-supersession-and-consolidation/scenarios/stranded-session-after-removal.md`
- `specs/052-spec-supersession-and-consolidation/tasks.md`
- `specs/054-remove-supersession/plan.md`
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/spec.md`
- `specs/055-shared-constitution/tasks.md`
- `specs/056-bootstrap-archive-boundary-split/plan.md`
- `specs/056-bootstrap-archive-boundary-split/scenarios/the-walker-places-every-archive-half-section.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/056-bootstrap-archive-boundary-split/tasks.md`
- `specs/057-analyze-artifact-and-record-relocation/analysis.md`
- `specs/057-analyze-artifact-and-record-relocation/data-model.md`
- `specs/057-analyze-artifact-and-record-relocation/plan.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/review.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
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
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-base-includes-the-transition-commit.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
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
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/068-api-backend-rules/tasks.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/tasks.md`
- `specs/070-performance-frontend-rules/analysis.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/spec.md`
- `specs/071-command-reference-split/tasks.md`
- `specs/072-governing-documents-stay-within-one-read/plan.md`
- `specs/073-decided-rule-departures-are-recorded/plan.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/073-decided-rule-departures-are-recorded/spec.md`
- `specs/073-decided-rule-departures-are-recorded/tasks.md`
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/tasks.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/077-security-cross-rules/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/tasks.md`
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
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/tasks.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/088-rule-judgments-cost-only-what-changed/tasks.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/README.md`
- `specs/review.md`
- `version`
- `specs/022-deterministic-runtime/spec.md` — left out of fix round 1
- `specs/022-deterministic-runtime/tasks.md` — left out of fix round 1

## Unexamined governance

*None.*

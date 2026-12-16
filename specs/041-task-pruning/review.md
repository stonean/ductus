---
spec: 041-task-pruning
last-run: 2026-12-16T15:25:47Z
reviewed-against: 597cd7461601c785b17f982b6f1eaf7b7bf9acee
diff-base: 42bad5bf71bd2ab6e295fa1458e7db6aeb0fd441
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 21
scope: 22
unread:
  - runtime/CHANGELOG.md
excluded: 445
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 3a1219c98ed559ae187825923b8b89014c81b7510f14ae258c8432a3f1769d6f
  scenarios/a-plan-edit-does-not-reopen-a-done-spec.md: 24af928b2434d298b9d3b1e9fe389193e4488a61ce1af643ac3bfb4094e7ac72
  scenarios/a-pruned-task-number-is-never-reissued.md: c4f65d8a48b0157b89fa5d998ecd37e228ad684f07bf34b869c6af9274b7d7e8
  scenarios/a-suffixed-task-number-is-a-task.md: ffaec981a74fea1fea401b5abeae53d6c4f048269ff16d89447589dbff47df02
  scenarios/an-open-fenced-block-or-comment-is-not-examined.md: 4f9252380ba21bb4bd80e3f0ca308a75cc3fe001b7f688ecae7d1a84f08a00c5
  scenarios/plan-records-the-design-as-it-stands.md: ee5529204b2bf8ef81ef9887ceac47a0494d97ac06510e8c038484ea45f1d096
  scenarios/prune-all-walks-every-spec.md: cf3a0fea6a054194b629cc0fa7e81251eeadddf73c39952608790444209f7712
  scenarios/prune-reduces-the-spec-directory.md: 014a08c08d7859158a44ae47e5688f30694a4eecc38c27640aa0082981f925dc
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
  fixed: 11
  deferred: 0
  waived: 7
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

Reviewed 041's window 42bad5bf..597cd746 (base-source last-review) in four passes parts and one criteria part, each passes part reading the five loaded rule files whole (233,270 bytes): primitives.rs in two halves split at line 6189, descriptions.rs (read through fold) with mcp.rs, and the /plan and next-task counter files with 041's design artifacts. 21 of the 22 entries were read whole; runtime/CHANGELOG.md was read at its [Unreleased] section only (lines 5-624, 41,994 bytes), its released notes left unread by the operator's decision (2026-12-16), and is listed unread; review.md is this record. Every loaded rule file was applied; no performance rule file is loaded, so the efficiency pass applied none. The passes found one SHOULD, QUAL-TEST-001 (the byte-copy test could not tell a byte copy from a UTF-8 round trip), fixed in the run with a test and mutant M19. Eleven observations were fixed in the run: four create-plan-artifacts tests with mutants M20-M22 and compare-and-set M18, copy_bytes naming the template in its MalformedTasks, the refusal of a replaced tasks.md that is not UTF-8 documented, PRUNE_TASKS' byte-for-byte claim corrected to the dominant-ending rule (a broken contract), one removal-split helper with a test proven by hand, plan_command.rs' step-number join removed, and four claims in 041's plan. Seven matched stored waivers, and task 31's stored deferral expired, its issue fixed. The affected passes re-ran over the fix diff and found nothing new. All 21 criteria were judged met. Dropped, having no trigger: a doc comment's (022 task 79) citation, since 022's task 79 exists. Named here and recorded nowhere, being on files outside the scope: no test asserts AC2's smaller file or AC7's absent sidecar in runtime/src/primitives/prune_tasks.rs (both met by code and a driven run), and AC21's mechanism sentence in spec.md names prune-tasks, a reset and append-task but not create-plan-artifacts' replace, which its first clause covers.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

15 of 183 commits in the window left a path to no spec.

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

- AC1 — met: framework/commands/prune.md steps 1-3 (session target, prune-tasks + prune-plan previews; generated .claude/.pi copies exist); runtime-tools.txt lists the primitives; driven prune-tasks on a clone
- AC2 — met: runtime/src/primitives/prune_tasks.rs reduce_keep_pending drops spent sections; driven in a clone (169 to 139 bytes); prune_tasks::tests::keep_pending_drops_spent_preserves_pending_and_prose asserts the removal, but no test anywhere (prune_tasks.rs, prune_plan.rs, runtime/tests, scripts/mutation) asserts size-after below size-before for tasks.md (only prune_plan::tests::a_preview_reports_each_section_outside_the_record_and_writes_nothing does, for plan.md)
- AC3 — met: prune_tasks.rs reduce_keep_pending keeps any section with an unchecked box byte-for-byte; tests keep_pending_drops_spent_preserves_pending_and_prose, keep_pending_keeps_a_phase_it_did_not_empty; driven in a clone
- AC4 — met: prune_tasks.rs reduce output keeps heading below next-task block; tests a_pruned_top_number_is_not_reissued_by_the_next_append, keep_pending_phased_drops_spent_and_empty_phase; driven: npx markdownlint-cli2 on a pruned file 0 issues, check-artifacts raised no task-consistency finding
- AC5 — met: framework/commands/prune.md step 7 gate-confirm before prune-tasks apply:true; preview writes nothing (prune_tasks::tests::preview_does_not_write)
- AC6 — met: prune_tasks.rs reduce_reset keeps frontmatter and heading, writes CANONICAL_EMPTY_TASKS_BODY; tests reset_produces_template_state_when_done, a_reset_keeps_the_frontmatter_block, a_reset_keeps_the_counter_and_a_file_without_one_gains_none; driven
- AC7 — met: prune_tasks.rs and prune_plan.rs write only through the guarded atomic write; driven in a clone (no new file beside tasks.md after apply); no test in prune_tasks.rs, prune_plan.rs, runtime/tests or scripts/mutation asserts that no backup or sidecar appears for tasks.md or plan.md (prune_project::tests::tree, a read_dir over the whole tree, backs only the project-file move)
- AC8 — met: prune_tasks.rs gate blocked-needs-force; tests reset_blocked_on_non_done_without_force, reset_forced_on_non_done_writes; command step 6 names the status and points at keep-pending and --reset --force; driven
- AC9 — met: prune_tasks::tests::keep_pending_no_op_when_nothing_spent (applied false, file byte-identical), re-run in a clone gave nothing-to-prune true; command step 6 early exit requires tasks, plan and review.md all clean
- AC10 — met: framework/commands/prune.md step 1 (no target stops, directs to /target) and step 3 (missing plan and tasks directs to /plan); prune_plan::tests::a_missing_plan_is_reported_not_an_error, prune_tasks::tests::missing_tasks_file_errors
- AC11 — met: prune_tasks.rs apply writes inside the runtime and returns only the summary; CANONICAL_EMPTY_TASKS_BODY compiled in, held to the template by prune_tasks::tests::canonical_empty_body_matches_template
- AC12 — met: framework/constitution.md §tasks-phase: tasks.md is an ephemeral work-tracking artifact, distinct from the durable spec.md, data-model.md, scenarios and rules
- AC13 — met: runtime/src/primitives/read_tasks.rs and append_task.rs read outside comments; prune_tasks::tests::reset_output_parses_as_zero_tasks asserts read-tasks lists 0 tasks and append-task returns 1 on a reset file with no counter
- AC14 — met: runtime/src/primitives/check_artifacts.rs check_scenario_consistency flags a scenario only when no revision of tasks.md ever named it; tests a_task_pruned_by_keep_pending_satisfies_the_mapping, a_task_removed_by_a_reset_satisfies_the_mapping; framework/reference/analyze.md Scenario consistency
- AC15 — met: framework/commands/prune.md step 9 (moves written first, one gate-confirm for moves and removal, decline leaves the section byte-for-byte, routing to AGENTS.md or named for the operator, owed work to a pending task); prune_plan.rs apply removes by heading and digest only
- AC16 — met: runtime/src/primitives/prune_plan.rs DESIGN_RECORD, segment, claim, check_removals; tests design_record_matches_the_plan_template, a_heading_inside_a_fence_or_a_comment_is_not_a_section, headings_compare_case_insensitively, a_digest_mismatch_refuses_the_whole_apply, a_removal_naming_no_section_is_stale; the summary carries size and digest, never text
- AC17 — met: prune_plan.rs outside_record sets decided from a person's stored waiver only; tests a_stored_waiver_sets_decided, a_waiver_the_rule_made_does_not_set_decided; framework/commands/prune.md step 5 lists decided sections as kept
- AC18 — met: framework/commands/analyze.md step 16 records every prune-plan section at planned or later as Advisory under the result's finding, decided or not; prune_plan.rs plan_section_finding builds the message from the heading
- AC19 — met: framework/commands/prune.md step 11 (check-owed-work after the writes, set-status from done, names the reopen, asks before an unnamed one); prune_plan.rs reopen_required via read_tasks::adds_unchecked_box; tests a_removal_only_diff_does_not_reopen, a_changed_design_record_section_does_not_reopen, an_added_unchecked_task_reopens, a_preview_reports_the_reopen_the_tree_already_carries; owed_work.rs owes() covers boxes and criteria
- AC20 — met: framework/constitution.md §plan-phase (A plan records the design as it stands: design record is the plan template's own ## sections, other content homes named); framework/templates/spec/plan.md holds every section /plan fills (Technical Decisions, Affected Files, Trade-offs, plus Overview, Data Model, Open Questions Resolved, Cross-spec impact); framework/templates/spec/tasks.md comment allows working notes on the pending task, never as a checkbox
- AC21 — met: runtime/src/primitives/tasks_counter.rs and append_task.rs next_task_number (larger of counter and highest plus one, then advances); prune_tasks.rs writes it past the highest; tests a_pruned_top_number_is_not_reissued_by_the_next_append, a_counter_past_the_highest_number_is_assigned_and_advanced, a_counter_at_or_below_the_highest_number_never_duplicates, a_file_without_a_counter_gains_none, a_reset_keeps_the_counter_and_a_file_without_one_gains_none

## Observations

- convention: `parse_entry_removal`, prune-project's `--remove <digest>:<path>` value parser, is a field-for-field copy of `parse_plan_removal`, and no test covers it — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- other: `PRUNE_TASKS` says the frontmatter block's other lines are kept byte for byte when the counter is written, but a tasks.md whose line endings disagree comes back in its dominant ending, since `reduce` writes the whole file through `with_line_ending` — `runtime/src/schema/descriptions.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- other: no test asserts that a replaced tasks.md whose `next-task:` counter cannot be read refuses `create-plan-artifacts` before anything is written, which its description states — `runtime/src/primitives/create_plan_artifacts.rs` — **fixed** (decided by the rule)
- other: no test reads the order of `create-plan-artifacts`' `artifacts` on a call that replaces tasks.md, which `Prepared::write` restores after writing the guarded file first — `runtime/src/primitives/create_plan_artifacts.rs` — **fixed** (decided by the rule)
- bug: a tasks template whose frontmatter never closes is reported as a malformed tasks.md at the feature's intact tasks.md, since `copy_bytes` passes the destination to `tasks_counter::set` — `runtime/src/primitives/create_plan_artifacts.rs` — **fixed** (decided by the rule)
- other: a replaced tasks.md that is not UTF-8 refuses `create-plan-artifacts`, and neither `CREATE_PLAN_ARTIFACTS` nor the CHANGELOG lists that refusal — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- claim: 041's plan introduces four bullets with `Two choices the scenario left open:` — `specs/041-task-pruning/plan.md` — **fixed** (decided by the rule)
- claim: 041's plan §Error taxonomy says `MalformedTasks` serves `prune-tasks`, while `append-task` and `create-plan-artifacts`' replace raise it too — `specs/041-task-pruning/plan.md` — **fixed** (decided by the rule)
- other: 041's plan Affected Files omits `runtime/tests/mcp.rs`, `scripts/mutation/review-022-task-43.py` and `.ductus/reference/plan.md`, and its `descriptions.rs` row names only `PRUNE_PLAN` and `PRUNE_TASKS` — `specs/041-task-pruning/plan.md` — **fixed** (decided by the rule)
- convention: 041's plan's step-7 cost paragraph compares its run with 080's figure and reports 089's search, verification evidence the commit holds, not the design as it stands — `specs/041-task-pruning/plan.md` — **fixed** (decided by the rule)
- reuse: `plan_command.rs` adds a fourth copy of the line joining a `StepNumber`, beside three other test crates — `runtime/tests/plan_command.rs` — **fixed** (decided by the rule)
- contract: PruneTasksResult, PrunePlanResult and PruneReviewResult each flatten two Option halves, so the type admits neither or both — `runtime/src/schema/primitives.rs` — **waived**: rmcp refuses a tool output schema that is not an object, and an untagged enum's root is anyOf; AGENTS.md records the flattened-halves design
- reuse: `PruneReviewWalk` repeats the fields of `PruneWalk<T>` — `runtime/src/schema/primitives.rs` — **waived**: its skipped entries are `ReviewSkipped` and it carries no unexamined count, so sharing `PruneWalk` would take a second type parameter for its one caller; the type is spec 086's `prune-review`'s (decided by the rule)
- quality: the last sentence of `PRUNE_PROJECT` can be read as saying a later rewrite's re-check writes nothing — `runtime/src/schema/descriptions.rs` — **waived**: low confidence: the sentence's nearest antecedent is the home to create, which it states correctly, and the wording predates this window (decided by the rule)
- claim: plan.md narrates the change it makes inside the design record (the Constitution, templates and docs bullets) — `specs/041-task-pruning/plan.md` — **waived**: a plan describes the change it makes; these sentences state the design, not a history of revisions to it
- other: the data model stands at 49,933 bytes against the 50,000-byte read size — `specs/041-task-pruning/data-model.md` — **waived**: no limit is passed, and this run's fix took the file to 49,688 bytes; a split is owed only by an edit that would pass the limit, which the pre-commit hook refuses (decided by the rule)
- other — reuse: `tasks_counter::frontmatter_end` hand-rolls the fence split `split_frontmatter_with_offset` provides — `runtime/src/primitives/tasks_counter.rs` — **waived**: the shared splitter differs in the two ways named, both of which the data model's malformed-tasks row and the descriptions fix for tasks.md; delegating would move behavior a caller reads, and the helper is 15 lines with its own tests (decided by the rule)
- reuse: the design-record headings are listed in 041's plan, data model and plan-records scenario beside the template — `specs/041-task-pruning/data-model.md` — **waived**: the data model is the contract the drift test holds the runtime constant to, and the scenario records the decision that chose the set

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
- `.claude/commands/ductus/plan.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/specify.md`
- `.claude/commands/ductus/target.md`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/groom.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/review.md`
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
- `.pi/prompts/ductus-plan.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-specify.md`
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `docs/analyze.md`
- `docs/runtime.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/configure/pi.md`
- `framework/bootstrap/ductus.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/bootstrap/hooks/ductus-pre-push`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
- `framework/commands/clarify.md`
- `framework/commands/consolidate.md`
- `framework/commands/fold.md`
- `framework/commands/groom.md`
- `framework/commands/help.md`
- `framework/commands/implement.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/specify.md`
- `framework/commands/target.md`
- `framework/constitution.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/groom.md`
- `framework/reference/implement.md`
- `framework/reference/review.md`
- `framework/rules/performance-backend.md`
- `framework/rules/quality-cross.md`
- `framework/rules/security-backend.md`
- `framework/rules/security-frontend.md`
- `framework/runtime-tools.txt`
- `install.sh`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/src/interpreter/mod.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/primitives/analyze_subjects.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifact_size.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unfolded_specs.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/commit_tag.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/create_feature.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/derive_dependencies.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/derive_routing_candidates.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/gate_confirm.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/line_citations.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/mod.rs`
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
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_feature.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/rewrite_decision.rs`
- `runtime/src/primitives/rewrite_spec_links.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/shipped_rule_ids.txt`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/validate_frontmatter.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/commit_kinds_hook.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/consolidate_hook.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/groom_command.rs`
- `runtime/tests/index_file_env_startup.rs`
- `runtime/tests/mixed_corpus.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/size_hook.rs`
- `runtime/tests/specify_command.rs`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/command-flag-hint-parity.sh`
- `scripts/audit/lib.sh`
- `scripts/audit/migration-coverage.sh`
- `scripts/audit/permission-entry-shape.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/primitive-promotion-candidates.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/gen-claude-commands.sh`
- `scripts/gen-configure-mcp.sh`
- `scripts/gen-help-tables.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-rule-ids.sh`
- `scripts/measure-command-cost.py`
- `scripts/mutation/checked-task-prose-079.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/containment-and-bounds-067.py`
- `scripts/mutation/corpus-walk-visits-once-022.py`
- `scripts/mutation/criterion-ticks-outside-the-digest.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/dotted-sequential-names-051.py`
- `scripts/mutation/exec-requests-bounded.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/gitignore-layer-named-022.py`
- `scripts/mutation/line-citation-strip-066.py`
- `scripts/mutation/line-number-citations-067.py`
- `scripts/mutation/outward-link-reads-067.py`
- `scripts/mutation/owner-reviews-067-checks.py`
- `scripts/mutation/pending-commit-index-018.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/quoted-heading-forms-067.py`
- `scripts/mutation/real-bug-definition-079.py`
- `scripts/mutation/reopen-measure.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-022-task-46.py`
- `scripts/mutation/review-022-task-48.py`
- `scripts/mutation/rewrite-decision-079.py`
- `scripts/mutation/routing-status-and-slugs-022.py`
- `scripts/mutation/rule-headings-fences-008.py`
- `scripts/mutation/scenario-listing-drops-022.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/session-file-containment.py`
- `scripts/mutation/site-anchors-020.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-view-fit-022.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/stored-waiver-fixes-079-a.py`
- `scripts/mutation/stored-waiver-fixes-079-b.py`
- `scripts/mutation/stored-waiver-fixes-079-c.py`
- `scripts/mutation/suffixed-task-number.py`
- `scripts/mutation/undecodable-attribution-083.py`
- `scripts/mutation/undecodable-feature-dirs-022.py`
- `scripts/mutation/undecodable-tracked-paths-022.py`
- `scripts/mutation/undecodable-untracked-specs-022.py`
- `scripts/mutation/unlistable-spec-root-022.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/unreviewed-code-084.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/mutation/writecode-no-incomplete-task-022.py`
- `scripts/stale-literals.sh`
- `scripts/tests/test-anchor-and-label-families.sh`
- `scripts/tests/test-audit-family-cases.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-departure-attribution.sh`
- `scripts/tests/test-deprecation-removal.sh`
- `scripts/tests/test-gen-claude-commands.sh`
- `scripts/tests/test-gen-configure-mcp.sh`
- `scripts/tests/test-gen-help-tables.sh`
- `scripts/tests/test-install.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-lint-rule-ids.sh`
- `scripts/tests/test-migration-coverage.sh`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-stale-literals.sh`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/review.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/002-project-scaffolding/tasks.md`
- `specs/003-bootstrap-automation/review.md`
- `specs/003-bootstrap-automation/scenarios/a-language-with-no-template-of-its-name.md`
- `specs/007-govern-workflow/spec.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/data-model.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/independent-review-findings-await-the-owner.md`
- `specs/008-security-rules/scenarios/x-frame-options-carries-one-strength.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/010-agent-autonomy/review.md`
- `specs/011-brownfield-process/analysis.md`
- `specs/011-brownfield-process/plan.md`
- `specs/011-brownfield-process/review.md`
- `specs/011-brownfield-process/spec.md`
- `specs/011-brownfield-process/tasks.md`
- `specs/013-text-first-artifacts/plan.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/tasks.md`
- `specs/015-tarball-fetch/analysis.md`
- `specs/015-tarball-fetch/plan.md`
- `specs/015-tarball-fetch/review.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/016-cross-cutting-rules/spec.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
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
- `specs/020-code-review/analysis.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/constitution-excerpts-as-skill-resources.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/dashboard-primitive.md`
- `specs/022-deterministic-runtime/scenarios/extension-request-hygiene.md`
- `specs/022-deterministic-runtime/scenarios/mcp-arg-unknown-field-strictness.md`
- `specs/022-deterministic-runtime/scenarios/runtime-primitive-structural-bugs.md`
- `specs/022-deterministic-runtime/scenarios/unreadable-scenario-is-reported.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-bundling.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/analysis.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/review.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md`
- `specs/026-framework-self-audit/scenarios/family-23-sweep-target-manifest-parity.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/030-cross-service-references/spec.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/036-quality-cross-rules/spec.md`
- `specs/038-concurrency-backend-rules/review.md`
- `specs/048-govern-acquired-runtime/analysis.md`
- `specs/048-govern-acquired-runtime/plan.md`
- `specs/048-govern-acquired-runtime/review.md`
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/spec.md`
- `specs/051-branch-scoped-spec-numbering/analysis.md`
- `specs/051-branch-scoped-spec-numbering/data-model.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/review.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/055-shared-constitution/spec.md`
- `specs/058-findings-route-at-discovery/data-model.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/analysis.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/review.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/059-project-in-a-repository-subdirectory/tasks.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/analysis.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/review.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/061-updates-track-the-latest-release-tag/tasks.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/064-pi-host-support/spec.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-review-states-what-it-read.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-supplied-summary-carries-the-loops-account.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/process-decisions-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-reads-every-cell-path-and-sets-deleted-files-apart.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-union.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/scope-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/review.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/deprecation-labels-are-read-by-the-runtime.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
- `specs/067-analyze-and-audit-checks/scenarios/frontmatter-severity-tiers-on-both-sides.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-link-grammar-is-the-shared-one.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/071-command-reference-split/review.md`
- `specs/072-governing-documents-stay-within-one-read/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/079-review-and-analysis-work-converges/analysis.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/tasks.md`
- `specs/083-commit-attribution/analysis.md`
- `specs/083-commit-attribution/plan.md`
- `specs/083-commit-attribution/review.md`
- `specs/083-commit-attribution/spec.md`
- `specs/083-commit-attribution/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/data-model.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/review.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/analysis.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/inbox.md`
- `specs/review.md`

## Unexamined governance

*None.*

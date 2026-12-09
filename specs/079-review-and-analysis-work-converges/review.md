---
spec: 079-review-and-analysis-work-converges
last-run: 2026-12-09T13:58:49Z
reviewed-against: 0dd418d112f6b8b74812e6ec318f27e3ea8af5f2
diff-base: 36669b3c18a9a98a42fd8bc798d8db8a155b2433
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 32
scope: 52
unread:
  - runtime/src/main.rs
  - runtime/src/primitives/check_artifact_size.rs
  - runtime/src/primitives/check_artifacts.rs
  - runtime/src/primitives/check_review_gate.rs
  - runtime/src/primitives/check_unreviewed_code.rs
  - runtime/src/primitives/compute_review_scope.rs
  - runtime/src/primitives/dashboard.rs
  - runtime/src/primitives/discover_rule_files.rs
  - runtime/src/primitives/measure_reopenings.rs
  - runtime/src/primitives/mod.rs
  - runtime/src/session.rs
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/mod.rs
  - runtime/src/primitives/write_review.rs
  - runtime/src/schema/primitives.rs
  - scripts/mutation/scope-attribution.py
  - framework/bootstrap/ductus.md
  - .ductus/reference/analyze.md
  - .ductus/reference/implement.md
  - .ductus/reference/review.md
excluded: 92
contract-breaks: 0
skipped-passes: []
fix-rounds: 2
re-reads: 1
diff-checked: 1
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 7d51629a7a43ad29de14cd34b3851a6625703d0634242df41426d0fed088b4bb
  scenarios/the-excluded-section-lists-paths-only.md: 1763a8c3a9dd478a6f39d2813a73d4804c21dc8e9581c401af3fdaf35e6ea8b1
criteria-judged: 31
criteria-met: 31
criteria-verdicts:
  - label: AC1
    digest: fa48392c2dd9cb01f9d12a2a9878af58a556988d6c3a6b66d77add9a2f3672d2
  - label: AC4
    digest: 2ae681d3d8d5d353dda95252f6a287afebbd684bedfd4b21b6deab37a48e67be
  - label: AC3
    digest: 15809584b8010c1f223e1426ad8b8593f80239877302047f96df2093273462b2
  - label: AC5
    digest: 2b938c80e7fc4243b0b2806320ad0adff8fe969d0ad2da0983f8bcdc9cc1805b
  - label: AC6
    digest: 8c22f60e660a3647e8b7308eb69cb94fe6540e402a5463777cd5933e1a6981c1
  - label: AC7
    digest: 99dbce01a1c1467bc7fcb89ce108c53bcfe99f4611cd09e958c4bc4d4eb8a9e8
  - label: AC8
    digest: 7a2a570093e2d91c370f1988bcec2f7e5357d33ae6831be1cc995b91ee49cd9a
  - label: AC9
    digest: 5743829473ab0c3bd98da260a0d47fecddcf1899bf0c943925f348b6d388e076
  - label: AC10
    digest: e2d73c37114889600a8086d80a2350546b5a9d48477f2a375d7a822406aa5a99
  - label: AC11
    digest: c16e37158b6a250276e34690844ee2a1150108bd5a65473c02c68e3882217db8
  - label: AC12
    digest: f69f46602828802930ec3a162dcd5f2d7e88a75ce59df0b760ff00cff1372e63
  - label: AC13
    digest: 0c6f34f43ffccd9f94c92f11b19fa9e1fe88a75eeb3732d4f01859cf6170b903
  - label: AC14
    digest: 49a76c57e36802a1d3842ff1c6f51e333425af2014d303d0286ee98c6348612b
  - label: AC15
    digest: 0684ddc01acfe56f00cbd915f37cae41552080757b7ffde1e64b37f3f8c9078f
  - label: AC16
    digest: 06e5b44632a25e7b07398df3a78c4b9ba1be9abbbe4ddd6f8f4f38e36423dccd
  - label: AC18
    digest: abbe7c982010f4eb1691d8b5a89999ae3503b113e11bd6f2f463d75a665b24b3
  - label: AC19
    digest: 7259f8699b6deb617af832a9f9544ee0b6598416d752240b41ce845f2f26f052
  - label: AC20
    digest: 193de5ba3110c10af37c5a13c3f87b4ec4a7cd4e935d401b7a7d9bdeae229d5e
  - label: AC22
    digest: 6a66e3d6ca61d1975011b357008d686ae3835ca78c61effcadc6cdce2239dbd7
  - label: AC23
    digest: 5b8b6ebd9a75263371f3bc6b3e6cc97d13af422afd837c2b6aab39fdd1a17506
  - label: AC24
    digest: 5f307c7d73dd6b42dc69abdc6e8ff5d0df3a6cef59500a2991332243399242e2
  - label: AC25
    digest: 8778d2720c31cf23d3aa425734c3e6d4c8d3279d16e69a836baf3f0bd289f8e6
  - label: AC26
    digest: 4c51d973564be1b85f588e81f7ddf9604928c93f06bf37a21aa5f9eba2e4e0be
  - label: AC21
    digest: 1643ca3f8f61e02fc5fbe6a0fbc757d4866bd49ab8496eb412d936836a8f3c94
  - label: AC27
    digest: c7b469e31884793d62490e3a847d6951ca699d719c9a85df2d48ac55e7e28680
  - label: AC28
    digest: e674c242c1783ddb47adafcd834be2b9109ae81922de0507f05c2d47067c50c6
  - label: AC29
    digest: 3c3b93058c3baf2dac1a8265512f32cc4ffb6211caea3a4018cccc995e69cd5a
  - label: AC30
    digest: 74dff4756ec7941dad058dcb549f4b5cdf4cfdbe06bd9ef43735e4c2e5a8e3c9
  - label: AC32
    digest: 2eccede661d30f18308e043963d897d0d95a65d32c8142df5315c979c1944354
  - label: AC33
    digest: eb196c9060edec37152ace22e42c439c92f75200b24d8c1b558bf153bdb8758c
  - label: AC34
    digest: 3838fe980213b02615851c82334ea32db8923f17c2896eef57cfb767096f5541
blocking: false
dispositions:
  fixed: 16
  deferred: 0
  waived: 24
  undispositioned: 0
decisions:
  - key: "perf: check-prescriptions counts an exempt path as unprescribed, so a round that applied exactly the prescribed edits and also touched spec.md, plan.md or tasks.md differs and costs another re-read of paths the check had just matched. — `runtime/src/primitives/check_prescriptions.rs:82`"
    outcome: waived
    reason: "No criterion covers it: AC13 covers the brief, and this costs one re-read on a rare round that also edits the spec's own text."
    decided-at: 2026-11-05T21:43:57Z
    decided-by: rule
  - key: "other: cross_service.rs's second assertion and tests/parity/cross-service/expected.txt are now a copy of the golden whose only effect is requiring a re-bless in two places, as the file's own doc says. — `runtime/tests/cross_service.rs:60`"
    outcome: waived
    reason: plan.md's Affected Files keeps this assertion on purpose, and 030's plan and tasks name the capture, so removing it is a design choice no criterion here asks for.
    decided-at: 2026-11-05T21:43:57Z
    decided-by: rule
  - key: "bug: /amend's reopen check runs classify-spec-edit only on a delta that excludes a modified scenario and a data model, the two edits §spec-lifecycle says always reopen, and its line then says no scenario edit exists. — `framework/commands/amend.md:58`"
    outcome: waived
    reason: The delta predates this spec, AC15 governs what classify-spec-edit returns and not which edits reach it, and widening the delta changes what the reconcile pass offers, which is a requirement of its own.
    decided-at: 2026-11-05T21:43:57Z
    decided-by: rule
  - key: step 8 names no family — `framework/commands/analyze.md`
    outcome: waived
    reason: It points at the description, as AC9 asks.
    decided-at: 2026-11-06T21:57:41Z
    decided-by: rule
  - key: "`1. [ ]`, `> - [ ]`, `* [ ]` and `+ [ ]` are no boxes to `find_checkbox_line` — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: One documented grammar, `mark-task`'s too, every surface alike, and 0 such lines here.
    decided-at: 2026-11-06T21:57:41Z
    decided-by: rule
  - key: a claim carried only in a reference's label reads `mechanical` — `runtime/src/primitives/derive_references.rs`
    outcome: waived
    reason: The scrub removes label and target by its stated design, and `plan.md`'s known limitations say so.
    decided-at: 2026-11-06T21:57:41Z
    decided-by: rule
  - key: "`cross-spec-impact:` names neither 000 nor 035, though the round edited their scenarios and reopened 035 — `specs/079-review-and-analysis-work-converges/spec.md`"
    outcome: waived
    reason: Each is a correction of a claim, which owes no back-link and names this spec in its commit, as `plan.md`'s Cross-spec impact says; AC12's list is of specs whose surface this changes.
    decided-at: 2026-11-06T21:57:41Z
    decided-by: rule
  - key: "`an_open_break_names_its_file` refuses a blank-path break whose deferral releases it, though only a break no deferral releases must name its path — `runtime/src/primitives/write_review.rs`"
    outcome: waived
    reason: It fails closed, the host passes the path it has, and the condition predates this run's fixes.
    decided-at: 2026-11-06T21:57:41Z
    decided-by: rule
  - key: "bug: an empty diff-base records scope 0 without consulting compute-review-scope, so a spec never in-progress records a first review's examined beside scope 0 — `runtime/src/primitives/write_review.rs`"
    outcome: waived
    reason: The data model, write-review's description and the owner's task-20 choice (2026-11-07) define an empty diff-base as scope 0, and deriving it instead is a requirement of its own.
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "other: write-review reports every compute-review-scope error as an invalid diff-base, an unreadable plan included — `runtime/src/primitives/write_review.rs`"
    outcome: waived
    reason: The message carries the underlying error, and telling a base's errors from the scope's is a change to the error contract no criterion asks for.
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "other: process-decisions' expired notice does not mark the decisions naming a file the scope holds, which step 9 re-checks — `runtime/src/primitives/process_decisions.rs`"
    outcome: waived
    reason: The owner chose the host's re-check against the file (task 22, 2026-11-07), and marking those decisions in the notice is a requirement of its own.
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "bug: deferring an observation to an existing open task exempts that task's earlier boxes from the open-box refusal — `runtime/src/primitives/decisions.rs`"
    outcome: waived
    reason: "No command reaches it: step 1 stops before a run's deferral exists, and ductus exec writes no deferral, so only a hand-driven write does."
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "convention: owed-run prose on a task whose boxes are all ticked is dropped by prune-tasks while the runs are owed, and on a task with no box it is never dropped — `runtime/src/primitives/prune_tasks.rs`"
    outcome: waived
    reason: What a spec owes is derived by check-review-gate, which the prose only names, so pruning it loses no gate, and where owed runs live is a requirement of its own.
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "other: an analysis whose own chore fix appends a task cannot record, since only a deferral's task is exempt — `runtime/src/primitives/write_analysis.rs`"
    outcome: waived
    reason: AC28's exception covers a deferral alone, as written, and a fix that appends a task is no chore.
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "other: 041's prune scenario rests a plan section's removal on its changing no claim, the removed test — `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`"
    outcome: waived
    reason: It records a decision taken under the old rule, and its conclusion holds, since §spec-lifecycle gives a plan.md edit no back-edge.
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "other: Family 24's guidance says a repair in a scenario or data model reopens, while the same repair made across files reads as a sweep — `scripts/audit/rename-sweep-residue.sh`"
    outcome: waived
    reason: Family 24 reports each site on its own, and §spec-lifecycle says a typo fixed in one file reopens.
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "other: 063's split Resolved Question calls a split a meaningful edit because it moves a requirement, which holds only for a criterion or scenario — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`"
    outcome: waived
    reason: A split moves requirements, which are criteria or scenarios, so its conclusion holds.
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "other: 063's plan justifies 058's step-number sync as mechanical because it changes no claim — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`"
    outcome: waived
    reason: It records a decision, and its conclusion holds under §spec-lifecycle's case (a).
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "other: 050's plan says AC13 settles whether an edit that changes no claim is mechanical — `specs/050-constitution/plan.md`"
    outcome: waived
    reason: It states the question AC13 settled, which the plan's following sentences now answer with the default and classify-spec-edit's test.
    decided-at: 2026-11-09T14:57:37Z
    decided-by: rule
  - key: "other — drop_carried matches a carried decision on key and outcome only, so two cases read as carried that decisions::merge would call new or that were never counted as a person's: a deferral re-made with different work (merge treats changed work as a fresh decision), and a person's decision matching one a rule made in another spec's record (decisions_held takes decisions whoever made them, so the person's decision then counts in neither record). Both follow the owner's stated rule, same key and outcome already held (2026-11-12), and neither was observed. — `runtime/src/primitives/measure_reopenings.rs:719`"
    outcome: waived
    reason: The Resolved Question on what counts as a person's decision states the rule as same key and outcome already held, and comparing work or the author is a requirement of its own that no recorded case asks for.
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: other — the two new carried-decision tests build the same two-spec fixture (the decision closure, the 013-b writer, the status flip, the first spec's record) line for line and differ only in the outcome of the second decision. — `runtime/src/primitives/measure_reopenings.rs:1422`
    outcome: waived
    reason: Two uses of a short fixture inside a test module; a shared helper would hide which outcome each test varies, which is the one thing each test is named for.
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: "other — the Behavior bullet 'A behavior is stated once' now requires existing restatements in a data model or scenario to be swept to pointers (8596f472), but no acceptance criterion tests it: AC9 covers the description, commands and references only, AC12 corrects false claims. A criterion would be one nothing can check, since the spec's own Resolved Question records that nothing detects a new copy. — `specs/079-review-and-analysis-work-converges/spec.md:64`"
    outcome: waived
    reason: The Resolved Question on the canonical surface states that nothing detects a new copy (§drift-prevention) and that this part relies on review, so no testable criterion exists to add; the sweep was task 36's, and a criterion is a requirement of its own.
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: other — the eight descriptions_hold tests in mcp.rs assert that each description contains a sentence, so they pass when the code stops behaving as the sentence says; the truth-check of each claim was a one-time reading, and the test that pins the process-waivers plan claim pins a sentence the code does not bear out. — `runtime/tests/mcp.rs:337`
    outcome: waived
    reason: Each test fails when its sentence is removed, as the commits record, and AC9 makes the description the canonical text; a test tying each sentence to the code's behavior is a requirement no criterion of 079 states, and the specific false sentence is the first observation.
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: other — the eight descriptions_hold tests carry the same assertion loop in two shapes (assert per item in the first three, collect missing in the later five) and could share a helper. — `runtime/tests/mcp.rs:337`
    outcome: waived
    reason: Behavior-neutral test style with no criterion asking for a helper, and the file is shared with other sessions.
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: "perf — the seven commits add 8,176 characters to the compiled descriptions (sum over each changed constant's text between the quotes, before and after each commit: 2,718 + 830 + 1,103 + 1,023 + 742 + 989 + 771), which every schema fetch serves; WRITE_REVIEW alone is 7,169 characters and CHECK_REVIEW_GATE 4,262 at HEAD. — `runtime/src/schema/descriptions.rs`"
    outcome: waived
    reason: The owner chose moving restatements into the descriptions on 2026-11-12 (spec Resolved Questions), the byte limit of AC18 covers commands and references and not runtime code, and the growth is recorded here with its method.
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: "other — 18c24c78's check_artifact_size doc comment says an unreadable index makes each project file unreadable and exits 1, which staged_bytes and size_check_blocks bear out, but no test opens a corrupt index: the CLI test covers a conflicted entry (Staged::Unreadable by the conflict branch) and the unit test a file unreadable on disk. — `runtime/src/primitives/check_artifact_size.rs:96`"
    outcome: waived
    reason: The change is a doc comment, the claim is true by reading staged_bytes, and a test for a corrupt index is a requirement no criterion of 079 states.
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: other — python3 -I scripts/run-workflow-steps.py --help is read as a workflow path and exits 2 with 'cannot read --help'; only a bare run prints the usage line, so the docstring's usage text has no way to be asked for. — `scripts/run-workflow-steps.py:127`
    outcome: waived
    reason: Task 38 specifies no help flag and the bare invocation prints the usage line with exit 2; adding one is a new interface, which would need its own test, not a chore.
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: "other — twelve done specs still hold a task with no checkbox whose prose says a review, an analysis or the completion gate is owed: 010 task 18, 014 task 9, 019 task 2, 023 tasks 24 and 25, 030 task 14, 035 task 7, 045 task 17, 051 task 36, 054 task 13, 059 task 22, 062 task 29 and 076 task 15. Each spec is done, so the work is spent, and 023's task 25 also quotes in full a paragraph that its plan.md now holds. The prune keeps a task with no box as pending, and AC27 and AC28 make a box what a spec owes, so no gate reads these tasks; they cost a read and describe owed work in a done spec. — `specs/023-govern-refinement/tasks.md:11`"
    outcome: waived
    reason: tasks.md holds no durable requirement and no gate reads a task without a box, so a spent one costs a read, not a verdict; dropping one is a per-spec judgment and which tasks a prune keeps is 041's design, so the fix lands in other specs' directories.
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: "other — the runner now reads a step whose env: holds a ${{ }} expression as SKIP, so framework-checks.yml's and generators.yml's Build the runtime step, whose env: carries CACHE_HIT, no longer runs locally, and a local run checks the binary already built — `scripts/run-workflow-steps.py`"
    outcome: waived
    reason: ".ductus/docs/agents/developing-ductus.md step 2 runs cargo build --release --locked before the workflows' steps, and the SKIP is reported with its reason, never as a pass; running a step without a value CI gives its env: is what the fix removed."
    decided-at: 2026-11-16T16:32:26Z
    decided-by: rule
  - key: "security — BE-INPUT-004's Verification counts an operator-set value as user input, and the runner opens the workflow files and the --log-dir directory named on its own command line with no canonicalization or containment. The rule needs an expected base directory to compare against, and none exists for these arguments: the operator names the workflow whose commands run and where its logs go, and the runner executes that workflow's text by design. The path the rule reaches, a working directory the committed workflow text names, is the one now checked, and it is checked by realpath and commonpath (verified by importing parse and contained from the runner without running a step: all 68 run steps of the repository's own workflows resolve inside the root, and '../x' and '/etc' are refused). — `scripts/run-workflow-steps.py:262-279`"
    outcome: waived
    reason: No base directory exists for the workflow-file and log-directory arguments, since the operator's own invocation names what runs and where its logs land, so the containment test has nothing to bind; the committed-text working directory BE-INPUT-004 reaches is checked.
    decided-at: 2026-11-16T17:52:48Z
    decided-by: rule
  - key: other — a working-directory that stays inside the root but does not exist (a typo) passes contained() and then raises FileNotFoundError out of subprocess.Popen in run_bounded, so the run ends with a traceback and exit 1 after the earlier steps ran, with no summary line and the later steps unreported; reproduced on a fixture workflow of three steps. The run is loud, not silent, and the behavior is the same as before the window (the directory was used unresolved before). — `scripts/run-workflow-steps.py:233-246`
    outcome: waived
    reason: The failure is loud (traceback, non-zero exit) and unchanged by this fix; refusing a missing directory before any step runs is a new exit-2 rule that task 38's criteria do not state, while this fix was asked to bound where a step may run, not whether the directory exists.
    decided-at: 2026-11-16T17:52:48Z
    decided-by: rule
  - key: "convention: the list header says the next mutation takes the next free number while `M319` follows `M273` in `scripts/mutation/scope-attribution.py` — `scripts/mutation/scope-attribution.py`"
    outcome: waived
    reason: Mutation ids are allocated across every list under `scripts/mutation/`, where `M318` is the highest of another list, so `M319` was the next free id; renumbering it to `M274` would reuse a number range other lists hold and gain nothing.
    decided-at: 2026-11-20T00:32:48Z
    decided-by: rule
  - key: other — mark_breaks/mark_real_bugs, stored_as_a_break/stored_as_a_real_bug and the still_broken/still_real loops in settled are near-twin pairs differing only by the field read or set — `runtime/src/primitives/decisions.rs`
    outcome: waived
    reason: Each twin is about 8 lines and no defect follows from the duplication. Folding them into one helper takes a field selector, and a refactor that changes no behavior adds no requirement. The reuse pass applies no rule file, so no finding results.
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: other — the empty-scope Summary names a held real bug only when no broken contract is counted, so a break beside a held real bug hides the bug — `runtime/src/primitives/write_review.rs`
    outcome: waived
    reason: No defect. The wording is hedged ('unless fixed, waived by a person or released by a deferral') and the real hold is carried by the record's open-findings, which the gate reads. A combined message would be a new requirement.
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: "other — research.md's Mechanical list says invalidate-review keeps `excluded`, `contract-breaks` and `fix-rounds-open` beside `last-run: null`, but the code drops all three — `specs/079-review-and-analysis-work-converges/research.md`"
    outcome: waived
    reason: "I read the line as the defect as it was found, not a claim about current behavior. The shipped code removes the three fields and a test asserts it, so no claim about the tree is false. If the owner wants the tense fixed, the edit is to reword it to 'invalidate-review kept ... beside last-run: null; it now drops them, and open-findings stays'. My reading of the tense is uncertain."
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: "other — no test pins invalidate-review's handling of `unread`, which the record keeps beside `last-run: null` while it drops the other run outputs — `runtime/src/primitives/invalidate_review.rs`"
    outcome: waived
    reason: Keeping `unread` is consistent with spec 079 AC30, since compute_review_scope reads `unread` from the record at HEAD whatever its last-run. No criterion requires a test, and QUAL-TEST-001 governs tests that exist, not missing ones.
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: convention — seven config readers hand-roll contained_file + is_missing + read_text where read_text_if_present is the one shared helper with identical semantics — `runtime/src/primitives/resolve_constitutions.rs`
    outcome: waived
    reason: "Not mechanical: moving the seven readers onto read_text_if_present moves the anchors of mutants M7 to M13 in scripts/mutation/stored-waiver-fixes-079-a.py, and the semantics are already identical, so the refactor changes no behavior."
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: bug — ignore_everything leaves a permanently empty .gitignore if the process dies or the write fails between create_new and write_all — `runtime/src/primitives/fix_rounds.rs`
    outcome: waived
    reason: The window is one two-byte write on a file just created exclusively; the consequence is that .ductus/locks, .ductus/sessions or .ductus/review-rounds appear untracked until the empty file is deleted, and the exclusive create is what 079's task 51 chose over the rename that Windows refused. Low confidence that it can occur in practice (ENOSPC or a kill in that window).
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: convention — a malformed [review] re-reads-off halts at step 10, after the five passes and the waiver and decision steps have run, not at startup — `framework/commands/review.md`
    outcome: waived
    reason: "Deliberate and recorded from spec 078, outside 079's window: the command says the halt is 'at step 10, before any fix', start-fix-rounds is the only reader before the loop, and the passes are read-only, so nothing is written wrongly. Moving the check to step 1 needs a new primitive call or a runtime change, which is not mechanical."
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: convention — reference analyze.md ships to adopters but cites the maintainer-only /{project}:audit command's Family 37 and the CI template's record check — `framework/reference/analyze.md`
    outcome: waived
    reason: Pre-079 text (b772a6ac8, 071) in §Analyze state drift ('counted by /{project}:audit Family 37'). framework/bootstrap/ductus.md cites /ductus:audit Families 14, 29 and 32 the same way, so it is the framework's established pointer pattern, and dropping the clause would remove the only statement of where the bounded exemption is counted.
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: other — case B of test-audit-family-cases.sh can fail only on bash before 4.4, so CI's bash 5 passes it with the 079 task 50 fix reverted — `scripts/tests/test-audit-family-cases.sh`
    outcome: waived
    reason: "Not a QUAL-TEST-001 finding: the test header and framework-checks.yml step (ah) record when it can fail and the case prints which bash it ran under, and a local run under macOS /bin/bash 3.2 does fail without the fix. The CI gap is real but only a static assertion on the `${legacy_files[@]+...}` form could close it, and that is a design choice, not a mechanical fix."
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: other — the pre-push copies of the bounded probe and the too-old halt, and the repo's own .githooks/pre-push, are untested and duplicated verbatim from pre-commit — `framework/bootstrap/hooks/ductus-pre-push`
    outcome: waived
    reason: "No loaded rule or 084 criterion requires it. AC8 (084) is covered by Family 22's check_pre_push (block, warn, bad value, bad config, deleted ref, shallow clone, missing runtime, outer stub). The probe/watchdog and installed_version code are a second copy by design: hooks run before any runtime is resolvable and ship as single files. Cases 1b and 1c exercise only ductus-pre-commit's copy. .githooks/pre-push has no test; it is a 25-line variant of the shipped one."
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: other — plan.md Affected Files names none of the files tasks 47-51 changed in this window, though 079's commits changed them — `specs/079-review-and-analysis-work-converges/plan.md`
    outcome: waived
    reason: "No broken contract: AC12 asks that this spec's changes land in its own plan and tasks, and tasks 47 to 51 carry them; the fixes correct other specs' code, and a row in this open plan's Affected Files would attribute later untagged commits to 079 by spec 083's attribution."
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: other — AC1 and AC20 are ticked on 'a task on this spec disposing of the miss', but tasks.md at head holds no such task because spent tasks were pruned; the first 10 closings after e7fcde37 include two over the bound (032, 030) — `specs/079-review-and-analysis-work-converges/spec.md`
    outcome: waived
    reason: "No bug: the dispositions exist in git history (a07f6e919 'task 23 records 030's miss, waived'; e273f9383 'task 12 ticked, ten closings measured, each miss with a finished task'), and tasks.md is ephemeral by §tasks-phase, so a spent task leaving the file is expected. The prior review judged the criteria met."
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: other — spec.md is 111,135 bytes, about 2.2 times the 50,000-byte read size, and has grown from the 102,154 bytes the last analysis waived by the rule — `specs/079-review-and-analysis-work-converges/spec.md`
    outcome: waived
    reason: "No bug and no mechanical fix: a trim is a judgment of what each Resolved Question's required content is, and the criteria AC1 and AC20 measure together stay in one file. It is advisory and blocks nothing."
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: other — the --help summaries of CHECK_ARTIFACT_SIZE (430 chars), INVALIDATE_REVIEW (412), PRUNE_PROJECT (381), PRUNE_PLAN (346) and CHECK_ORPHANED_REFERENCES (332) are also long, but no bound is stated — `runtime/src/schema/descriptions.rs`
    outcome: waived
    reason: No requirement states a maximum summary length, so 'ran long' has no threshold to apply to these; the two fixed were 561 and 1,477.
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: convention — review-basic.jsonl's fixture shas depend on the content of framework/commands/review.md, so every edit to that file forces a re-bless — `runtime/tests/golden/review-basic.jsonl`
    outcome: waived
    reason: Existing golden design; the re-bless is the established procedure and no gate misreads it.
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: convention — plan.md's last Affected Files row lists `specs/{000,...}-*/` for 'Corrected claims and signposts' but omits 080, 084 and 086, which now carry 079's signposts — `specs/079-review-and-analysis-work-converges/plan.md`
    outcome: waived
    reason: "Not mechanical: the row is an open plan's Affected Files, and a spec directory added there attributes later untagged commits under it to 079 by spec 083's attribution; the six signposts are listed, each with its change, in the plan's Cross-spec impact table, which holds all 21 entries."
    decided-at: 2026-12-08T03:50:56Z
    decided-by: rule
  - key: "other: for an analysis, never waiving a real bug by the rule is the procedure's alone, step 19 and the reference's Finding dispositions, since `write-analysis` takes no `real-bug` mark and refuses nothing — `framework/commands/analyze.md`"
    outcome: waived
    reason: AC34 binds the run, which step 19 states, and no requirement asks `write-analysis` to take a mark or refuse one, so a runtime refusal is a feature request for `/ductus:amend`; no `analysis.md` in `specs/` holds a `real-bug` mark.
    decided-at: 2026-12-09T13:58:49Z
    decided-by: rule
---

# Review — 079-review-and-analysis-work-converges

## Summary

Five-pass review of 079's window, from diff-base `36669b3c1` (base-source `last-review`) to `0dd418d11`, over 31 commits. It ran in a clean worktree of `origin/main` through the CLI, since the session's MCP servers predate three runtime commits in the window. The scope was 52 entries, 5.76 MB if read whole. Of them, 15 were in scope only because the last record listed them `unread`, and this window changed none of them.

The passes read by the last review's sizing rule (the agent's recommendation, adopted by the operator, 2026-12-09): changed files of 95 KB or less whole; `spec.md` and `runtime/src/schema/descriptions.rs` whole; the four carried mutation lists whole; and five larger files at the hunks of 079's own commits, with 8 lines of context (`git show -U8`, deletions included). Six passes parts, sliced by behaviour at 157 to 244 KB, each read the five rule files whole (233,270 bytes) and ran all five passes. One criteria part judged every criterion, driving `measure-reopenings`, `dashboard`, `render-status`, `wc -c` and `scripts/lint-governing-size.sh` from the worktree. After the fixes, three parts re-ran the passes over the fix diff.

The passes found no MUST or SHOULD violation. Of 40 observations, 16 were fixed and 24 waived; 23 of the waived are stored rule waivers that still fire and show no real bug.

One real bug, with no mechanical fix, went to the operator. Task 57's digest of `tasks.md` dropped a checked task's `Done when` line and its line-number citations. `check-artifacts`' blocking `task-consistency` and `line-number-citations` families read both, so a cited note on a checked task left the analysis current, and the gate could pass `done` over a blocking finding. The operator chose to fix it in the run (the agent's recommendation, adopted by the operator, 2026-12-09). The digest now keeps a marker for each `Done when` line and each line `line_citations::flagged` flags, a function the citation family and the digest now share, and the premise is corrected in its doc comment, 079's plan, `docs/analyze.md`, `framework/reference/analyze.md`, and 066's spec and data model.

Two broken contracts were fixed: `check-review-gate`'s review-owed guidance, which task 55 had left saying a work item releases any broken contract, and the data model's `rewrite-decision` result table, which lacked `closed-finding`. The other fixes are stale or imprecise claims:

- two Edge Cases and two Resolved Questions in the spec;
- `REWRITE_DECISION` and `BRIEF_RE_READ`;
- two doc slips in `analyze_subjects.rs`;
- the review reference's exempt-path bullet;
- the stale docstring of `scripts/mutation/session-file-containment.py`, whose exec-seed mutation M13 is now listed and killed.

The re-anchored mutation lists are `checked-task-prose-079.py`, `line-number-citations-067.py`, `scope-attribution.py` and `session-file-containment.py`. In the worktree, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and the whole `cargo test --no-fail-fast` passed, as did each new or re-anchored mutant (9 of 9 killed).

The criteria step first judged AC12 not met. 072's signpost still said the constitution's ceiling was 49,000 after task 53 raised it to 50,000, and 078's spec held a claim task 57 had made false. The operator chose to list 072 in `cross-spec-impact:` (the agent's recommendation, adopted by the operator, 2026-12-09). 072's signpost now records the raise and links back, 078's bullet is corrected, and a re-judge found AC12 met. 31 of 31 criteria are judged met.

Fixes landed outside the scope too: 066's `spec.md` and `data-model.md`, 072's and 078's `spec.md`, and `runtime/src/primitives/line_citations.rs`. The specs lie under other specs' directories, and another open spec's plan holds `line_citations.rs` (084's AC23).

The fix round's re-read found one SHOULD: `runtime/src/primitives/line_citations.rs`'s module header named two readers of a citation, where the round added the digest as a third. The prescribed edit fixed it, and `check-prescriptions` matched it with nothing open. The re-read read the round's three small mutation lists, `line_citations.rs` and the first 44 KB of `analyze_subjects.rs`'s 87 KB whole. It read the other 13 paths at their changed passages, with searches by meaning over each file for any sentence the round made untrue, not every byte.

Coverage: `examined` counts the 32 in-scope entries the passes read whole. The 20 `unread` entries are:

- the 11 carried runtime files unchanged in this window, whose lines 079 changed the last review read;
- the five read at 079's hunks (`runtime/CHANGELOG.md`, `runtime/src/interpreter/mod.rs`, `runtime/src/primitives/write_review.rs`, `runtime/src/schema/primitives.rs`, `scripts/mutation/scope-attribution.py`);
- `framework/bootstrap/ductus.md`, which only 002's commits changed in the window;
- the three `.ductus/reference/` copies, each generated from its `framework/reference/` source, read in full; `scripts/gen-claude-commands.sh` was re-run in the worktree and left it in sync.

The parts read `AGENTS.md`'s Gotchas, Boundaries and Design Principles from the session's loaded copy, at the same clean `HEAD`. Not re-checked:

- the claim in `scripts/mutation/real-bug-definition-079.py` that its four markdown homes' mutants were run by hand and killed, since a `git clone --local` to re-run them was refused by the permission check;
- whether a stored deferral can carry `decided-by: rule`;
- the descriptions this window did not change.

2 fix round(s): 1 re-read, 1 diff-checked, 0 exempt, 0 not re-read.

2 of 31 commits in the window left a path to no spec.

31 of 31 acceptance criteria judged met.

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

- AC1 — met: measure-reopenings --since e7fcde37 (HEAD) lists the first 10 closings holding a run: 035,010,014,032,019,059,076,023,030,039, of which 032 and 030 are over the bound and each had a task disposing of it (task 21, task 23; both pruned from tasks.md, in git at 04064901b and a07f6e919); the method (measure_reopenings.rs over_bound, review_fields, analysis_fields) reports over-bound, not-counted and waiting
- AC4 — met: compute_review_scope.rs owes_a_review/paths_owing_a_review (is_project_artifact leaves the spec dir, scenarios and data-model out) with check_review_gate.rs holds_done_until_reviewed and criterion_verdicts::owing_in carrying each listed review-only hold; tests a_reopening_deleting_code_owes_a_review_and_deleting_a_contract_does_not, a_record_the_gate_holds_owes_a_review_whatever_the_window_holds
- AC3 — met: compute_review_scope.rs split_changes moves a path only another spec's commit changed into excluded and fix_rounds.rs changed_only_by_other_specs drops it from a round; write_review.rs render_excluded lists every excluded path; tests another_specs_commit_leaves_the_scope_and_is_listed_in_excluded and tests/fix_rounds.rs another_specs_commit_between_rounds_leaves_the_round
- AC5 — met: compute_review_scope.rs base_at/last_review_commit/unreviewed_base: a finished run's commit is the start (transition parent when it also reopens), stopped_early sets passed_over and does not move it, Held moves it to reviewed_against, --since is verbatim in resolve_base; tests a_run_that_stopped_early_or_does_not_parse_does_not_move_the_start, a_held_review_that_read_its_scope_starts_the_next_window_where_it_read_up_to
- AC6 — met: compute_review_scope.rs attribute_window/split_changes, window_and_uncommitted (held_elsewhere), records_hand_on (open-findings and changed contracts), first_review_reads (plan entries and each attributed file only on a first review) and divide (folded_in); attribute_window and the 083/084 attribution it calls were read by their callers and tests, not line by line
- AC7 — met: diff_cross_spec.rs compute: window_base is the transition parent (find_in_progress_commit/transition_parent) and cross_spec_paths keep only paths of commits claims.is_claimed_by(form) or uncommitted; tests a_reopen_leaves_an_earlier_windows_sibling_changes_out, another_specs_commit_is_absent
- AC8 — met: measure-reopenings, render-status and the owed-work helper live in runtime/src and framework/ (what a ductus-v tag ships); runtime/tests/measure_reopenings.rs drives the built binary in an adopter-shaped project (specs-root 'governance'); read for wiring, whole-corpus claim not exhaustively checked
- AC9 — met: tests/mcp.rs each_served_tools_description_is_its_subcommands_long_about asserts MCP description == --help long_about for every tool, no_tool_spells_its_description_as_a_literal; constitution canonical-source table row names the compiled description; that each command only cites a primitive was spot-read, not read across all 15 commands
- AC10 — met: AGENTS.md Workflow bullet 'Weigh what an option starts against what it delivers' states result, reopens and review runs started, and that rejecting one for that cost says which result is given up (read in the loaded AGENTS.md)
- AC11 — met: AGENTS.md 'Local checks follow what a change touches' (artifacts, framework, runtime tiers, every push workflow before a tag) and 'After pushing, read every workflow's run ... Never wait on it'
- AC12 — met: Re-judged on the uncommitted tree: cross-spec-impact now lists 072 and all 23 listed specs link back (checked by script: each spec.md or scenario carries a ../079 or ../../079 link, and links_back reads blockquote lines through spec_links::pointer_lines, as the other signposts do); 072's signpost now records the 50,000 raise with a link to 079; 078's Behavior bullet, 066 spec and data-model, docs/analyze.md and both references now match without_checked_task_prose; only the BRIEF_RE_READ description's 'a checked task's prose, outside the analysis digest' is looser than the kept Done-when and citation lines
- AC13 — met: brief_re_read.rs split_exempt/classify leave exempt paths out of the brief and round.toml of a mixed round; test an_exempt_path_leaves_a_mixed_rounds_brief_and_record
- AC14 — met: write_review.rs writes fix-rounds-open only when loop_open is passed (framework/commands/review.md step 11 passes it, step 12's last write omits it); check_review_gate.rs fix_round_block blocks on Some(true) and passes a record with no field; tests the_open_mark_follows_the_loop_open_argument, FixRoundLoopOpen gate tests
- AC15 — met: constitution §spec-lifecycle 'Backward via owed code' states it; owed_work.rs owes() reads only tasks.md boxes and spec.md unticked criteria and read by check-owed-work, gate, check-artifacts, prune_plan reopen_required (plan.md edit never reopens); tests in owed_work.rs
- AC16 — met: AGENTS.md bullet 'A change to a shared runtime surface lands in the spec that requires it, and cross-spec-impact: holds that spec's done until the surface's owner links back' (read in the loaded AGENTS.md)
- AC18 — met: wc -c over framework/commands and framework/reference is 491,345 against 567,705 at 93f63a1c (git ls-tree -r sizes both); AGENTS.md 38,999 of 39,000 and constitution 49,403 of 50,000; review.md 49,888 and analyze.md 49,994 under 50,000; scripts/lint-governing-size.sh exits 0; 46,394 and 49,777 at 9064b7be confirmed by git show
- AC19 — met: render-status and dashboard driven in the worktree: 'Reopenings since 2026-11-09: 217 closed, 43 over the review and analysis bound, 1 not counted · 10 in-progress spec(s) with no unchecked task'; pipeline_view.rs reopenings_line renders it in each state and test the_reopenings_line_says_each_state_in_its_own_words; dashboard.rs test renders it on every run
- AC20 — met: measure-reopenings --since 2026-10-01 --at d62e72f3 reproduces the baseline exactly (126 closed, 261 runs, 28 over); tasks.md holds 0 unchecked boxes; the first 10 closings after e7fcde37 hold 2 misses (032, 030) each with a task disposing of it in git history
- AC22 — met: check_review_gate.rs run_with_lint: review checks (record, MUST, disposition, fix-round, open findings, compute_review_scope review_owed) all precede analyze_half_block; paths in another spec's directory are artifacts and owe no review (paths_owing_a_review, elsewhere)
- AC23 — met: write_review.rs open_findings lists each counted violation's file and each unreleased broken contract's or real bug's; compute_review_scope.rs records_hand_on holds them in scope; check_review_gate.rs review_owed_block names them; refuse_an_empty_scope_over_a_finding refuses over an earlier counted finding; tests a_real_bug_left_open_holds_done_until_a_person_decides_it, an_empty_scope_over_*
- AC24 — met: process_decisions.rs classify: expire when the file is in scope or gone, retain NotRead on an unread on-disk file, drop_unowned on an unrestricted spec-record run, retain OwnershipNotExamined when ownership cannot be told, keyless keys expire, analysis untouched; process_waivers.rs uses the same why_unread/belongs calls but was read by grep, not whole
- AC25 — met: mechanical_sweep.rs (one implementation) read by analyze_subjects::exempt_renames for the analysis freshness and review_freshness and by criterion_verdicts via SweepIndex::respells; line-number-citation strip is in the module doc and rule; no classifier decides a reopen (classify-spec-edit only in a retired-tools list)
- AC26 — met: check_artifacts.rs check_unticked_criteria reports blocking review-state-drift for a done spec with an unticked criterion; check_review_gate.rs unticked_criterion_block ran against 079 itself (blocked-by unticked-criterion on AC34); 079 is in-progress while AC34 stays unticked
- AC21 — met: constitution Host integration (<!-- §runtime-host-integration -->) makes the binary the source of a primitive's rules and requires the server, stop and say to restart or re-run /ductus; all 16 'For agent runtimes' command pointers say the same
- AC27 — met: owed_work.rs/read_tasks.rs unchecked_lines is the one test: used by check_review_gate (describe_unchecked), check_artifacts check_unchecked_boxes (blocking review-state-drift on done), check_owed_work, prune_plan reopen_required via adds_unchecked_box (added/reworded/unticked reopens, moved or renamed does not), measure_reopenings waiting
- AC28 — met: read_tasks.rs refuse_while_tasks_are_open is called by write-review (write_review.rs) and write-analysis with deferred_here exempting a task the run's own deferral names; review.md step 1 and analyze.md step 1 stop naming the boxes (analyze not on a done spec, which reports drift); framework/reference/plan.md and the tasks template say no task schedules a run
- AC29 — met: framework/reference/review.md Observations: 'Two things a pass notices are no observation' (a no-claim edit is not reported, an unre-checkable claim goes to the Summary), and commands/review.md step 10 points at it; prose only, no runtime check or test exists
- AC30 — met: compute_review_scope.rs records_hand_on returns the HEAD record's unread plus carried (from the window-start record) and join_unread holds each in scope after owed_by is taken (so it owes no review), dropping a gone or project-leaving path; tests what_a_clean_record_left_unread_joins_the_next_scope_and_owes_no_review, what_the_start_record_left_unread_joins_past_a_later_partial_run
- AC32 — met: framework/constitution.md Finding dispositions limits the operator to a gating waiver/deferral, a real bug and an analysis design edit; tests/review_command.rs a_fix_and_route_step_asks_a_person_only_about_a_gating_deferral reads review step 10 and analyze step 19; measure_reopenings.rs by_person_at and drop_carried count a decision only in the record that first holds its key (tests a_decision_carried_from_another_specs_record_counts_where_it_began)
- AC33 — met: git show f8277b86 over the 84 records reproduces 1,606 outcome: waived entries in 71 records; tasks 45 to 54 are ticked (research.md 'Re-judged stored waivers' records 110 real-bug entries: 40 person waivers addressing it, 25 mechanical fixes, 35 decisions put to the operator, the 28 deferrals re-judged against AC34 in task 54); at HEAD 1,696 decisions hold 30 marked real-bug and none is waived by the rule; I did not re-judge the 1,606 entries
- AC34 — met: Constitution §brownfield-inbox alone defines a real bug (tests/review_command.rs a_real_bug_is_defined_once_* reads review step 10, analyze step 19, both references, the real-bug fields and WRITE_REVIEW: each points at §brownfield-inbox, none restates it); write_review.rs refuses a by-rule waiver of a real bug and open_findings releases only a real bug (broken contract too only when marked) deferred to a work item; rewrite_decision.rs and decisions.rs defers_to_a_work_item agree; review step 10 routes mechanical-fix/operator/no-bug/contract-break as AC34 states; the analysis side is prose in analyze step 19 with no runtime enforcement; re-judged on the changed tree: check-review-gate's review-owed guidance now says a work item clears only a real bug, a broken contract marked one included, matching open_findings; 079's two Edge Cases and the AC31 entries now agree with AC34; constitution and homes untouched, so the pointer test still holds

## Observations

- step 8 names no family — `framework/commands/analyze.md` — **waived**: It points at the description, as AC9 asks. (decided by the rule)
- `1. [ ]`, `> - [ ]`, `* [ ]` and `+ [ ]` are no boxes to `find_checkbox_line` — `runtime/src/primitives/mod.rs` — **waived**: One documented grammar, `mark-task`'s too, every surface alike, and 0 such lines here. (decided by the rule)
- `cross-spec-impact:` names neither 000 nor 035, though the round edited their scenarios and reopened 035 — `specs/079-review-and-analysis-work-converges/spec.md` — **waived**: Each is a correction of a claim, which owes no back-link and names this spec in its commit, as `plan.md`'s Cross-spec impact says; AC12's list is of specs whose surface this changes. (decided by the rule)
- `an_open_break_names_its_file` refuses a blank-path break whose deferral releases it, though only a break no deferral releases must name its path — `runtime/src/primitives/write_review.rs` — **waived**: It fails closed, the host passes the path it has, and the condition predates this run's fixes. (decided by the rule)
- bug: an empty diff-base records scope 0 without consulting compute-review-scope, so a spec never in-progress records a first review's examined beside scope 0 — `runtime/src/primitives/write_review.rs` — **waived**: The data model, write-review's description and the owner's task-20 choice (2026-11-07) define an empty diff-base as scope 0, and deriving it instead is a requirement of its own. (decided by the rule)
- other: write-review reports every compute-review-scope error as an invalid diff-base, an unreadable plan included — `runtime/src/primitives/write_review.rs` — **waived**: The message carries the underlying error, and telling a base's errors from the scope's is a change to the error contract no criterion asks for. (decided by the rule)
- bug: deferring an observation to an existing open task exempts that task's earlier boxes from the open-box refusal — `runtime/src/primitives/decisions.rs` — **waived**: No command reaches it: step 1 stops before a run's deferral exists, and ductus exec writes no deferral, so only a hand-driven write does. (decided by the rule)
- other — drop_carried matches a carried decision on key and outcome only, so two cases read as carried that decisions::merge would call new or that were never counted as a person's: a deferral re-made with different work (merge treats changed work as a fresh decision), and a person's decision matching one a rule made in another spec's record (decisions_held takes decisions whoever made them, so the person's decision then counts in neither record). Both follow the owner's stated rule, same key and outcome already held (2026-11-12), and neither was observed. — `runtime/src/primitives/measure_reopenings.rs:719` — **waived**: The Resolved Question on what counts as a person's decision states the rule as same key and outcome already held, and comparing work or the author is a requirement of its own that no recorded case asks for. (decided by the rule)
- other — the two new carried-decision tests build the same two-spec fixture (the decision closure, the 013-b writer, the status flip, the first spec's record) line for line and differ only in the outcome of the second decision. — `runtime/src/primitives/measure_reopenings.rs:1422` — **waived**: Two uses of a short fixture inside a test module; a shared helper would hide which outcome each test varies, which is the one thing each test is named for. (decided by the rule)
- other — the Behavior bullet 'A behavior is stated once' now requires existing restatements in a data model or scenario to be swept to pointers (8596f472), but no acceptance criterion tests it: AC9 covers the description, commands and references only, AC12 corrects false claims. A criterion would be one nothing can check, since the spec's own Resolved Question records that nothing detects a new copy. — `specs/079-review-and-analysis-work-converges/spec.md:64` — **waived**: The Resolved Question on the canonical surface states that nothing detects a new copy (§drift-prevention) and that this part relies on review, so no testable criterion exists to add; the sweep was task 36's, and a criterion is a requirement of its own. (decided by the rule)
- perf — the seven commits add 8,176 characters to the compiled descriptions (sum over each changed constant's text between the quotes, before and after each commit: 2,718 + 830 + 1,103 + 1,023 + 742 + 989 + 771), which every schema fetch serves; WRITE_REVIEW alone is 7,169 characters and CHECK_REVIEW_GATE 4,262 at HEAD. — `runtime/src/schema/descriptions.rs` — **waived**: The owner chose moving restatements into the descriptions on 2026-11-12 (spec Resolved Questions), the byte limit of AC18 covers commands and references and not runtime code, and the growth is recorded here with its method. (decided by the rule)
- other — 18c24c78's check_artifact_size doc comment says an unreadable index makes each project file unreadable and exits 1, which staged_bytes and size_check_blocks bear out, but no test opens a corrupt index: the CLI test covers a conflicted entry (Staged::Unreadable by the conflict branch) and the unit test a file unreadable on disk. — `runtime/src/primitives/check_artifact_size.rs:96` — **waived**: The change is a doc comment, the claim is true by reading staged_bytes, and a test for a corrupt index is a requirement no criterion of 079 states. (decided by the rule)
- convention: the list header says the next mutation takes the next free number while `M319` follows `M273` in `scripts/mutation/scope-attribution.py` — `scripts/mutation/scope-attribution.py` — **waived**: Mutation ids are allocated across every list under `scripts/mutation/`, where `M318` is the highest of another list, so `M319` was the next free id; renumbering it to `M274` would reuse a number range other lists hold and gain nothing. (decided by the rule)
- other — mark_breaks/mark_real_bugs, stored_as_a_break/stored_as_a_real_bug and the still_broken/still_real loops in settled are near-twin pairs differing only by the field read or set — `runtime/src/primitives/decisions.rs` — **waived**: Each twin is about 8 lines and no defect follows from the duplication. Folding them into one helper takes a field selector, and a refactor that changes no behavior adds no requirement. The reuse pass applies no rule file, so no finding results. (decided by the rule)
- other — the empty-scope Summary names a held real bug only when no broken contract is counted, so a break beside a held real bug hides the bug — `runtime/src/primitives/write_review.rs` — **waived**: No defect. The wording is hedged ('unless fixed, waived by a person or released by a deferral') and the real hold is carried by the record's open-findings, which the gate reads. A combined message would be a new requirement. (decided by the rule)
- convention — a malformed [review] re-reads-off halts at step 10, after the five passes and the waiver and decision steps have run, not at startup — `framework/commands/review.md` — **waived**: Deliberate and recorded from spec 078, outside 079's window: the command says the halt is 'at step 10, before any fix', start-fix-rounds is the only reader before the loop, and the passes are read-only, so nothing is written wrongly. Moving the check to step 1 needs a new primitive call or a runtime change, which is not mechanical. (decided by the rule)
- convention — reference analyze.md ships to adopters but cites the maintainer-only /{project}:audit command's Family 37 and the CI template's record check — `framework/reference/analyze.md` — **waived**: Pre-079 text (b772a6ac8, 071) in §Analyze state drift ('counted by /{project}:audit Family 37'). framework/bootstrap/ductus.md cites /ductus:audit Families 14, 29 and 32 the same way, so it is the framework's established pointer pattern, and dropping the clause would remove the only statement of where the bounded exemption is counted. (decided by the rule)
- other — plan.md Affected Files names none of the files tasks 47-51 changed in this window, though 079's commits changed them — `specs/079-review-and-analysis-work-converges/plan.md` — **waived**: No broken contract: AC12 asks that this spec's changes land in its own plan and tasks, and tasks 47 to 51 carry them; the fixes correct other specs' code, and a row in this open plan's Affected Files would attribute later untagged commits to 079 by spec 083's attribution. (decided by the rule)
- other — AC1 and AC20 are ticked on 'a task on this spec disposing of the miss', but tasks.md at head holds no such task because spent tasks were pruned; the first 10 closings after e7fcde37 include two over the bound (032, 030) — `specs/079-review-and-analysis-work-converges/spec.md` — **waived**: No bug: the dispositions exist in git history (a07f6e919 'task 23 records 030's miss, waived'; e273f9383 'task 12 ticked, ten closings measured, each miss with a finished task'), and tasks.md is ephemeral by §tasks-phase, so a spent task leaving the file is expected. The prior review judged the criteria met. (decided by the rule)
- other — spec.md is 111,135 bytes, about 2.2 times the 50,000-byte read size, and has grown from the 102,154 bytes the last analysis waived by the rule — `specs/079-review-and-analysis-work-converges/spec.md` — **waived**: No bug and no mechanical fix: a trim is a judgment of what each Resolved Question's required content is, and the criteria AC1 and AC20 measure together stay in one file. It is advisory and blocks nothing. (decided by the rule)
- other — the --help summaries of CHECK_ARTIFACT_SIZE (430 chars), INVALIDATE_REVIEW (412), PRUNE_PROJECT (381), PRUNE_PLAN (346) and CHECK_ORPHANED_REFERENCES (332) are also long, but no bound is stated — `runtime/src/schema/descriptions.rs` — **waived**: No requirement states a maximum summary length, so 'ran long' has no threshold to apply to these; the two fixed were 561 and 1,477. (decided by the rule)
- convention — review-basic.jsonl's fixture shas depend on the content of framework/commands/review.md, so every edit to that file forces a re-bless — `runtime/tests/golden/review-basic.jsonl` — **waived**: Existing golden design; the re-bless is the established procedure and no gate misreads it. (decided by the rule)
- convention — plan.md's last Affected Files row lists `specs/{000,...}-*/` for 'Corrected claims and signposts' but omits 080, 084 and 086, which now carry 079's signposts — `specs/079-review-and-analysis-work-converges/plan.md` — **waived**: Not mechanical: the row is an open plan's Affected Files, and a spec directory added there attributes later untagged commits under it to 079 by spec 083's attribution; the six signposts are listed, each with its change, in the plan's Cross-spec impact table, which holds all 21 entries. (decided by the rule)
- other: `check-review-gate`'s review-owed guidance said a deferral naming an external work item clears any broken contract a review left open, a home task 55 left uncorrected, where it clears only a real bug, a broken contract marked one included — `runtime/src/primitives/check_review_gate.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention: the Edge Case on a broken contract or a real bug said a deferral naming an external work item clears either, against the spec's Resolved Question and AC34 after task 55 — `specs/079-review-and-analysis-work-converges/spec.md` — **fixed** (decided by the rule)
- bug: task 57's digest of `tasks.md` dropped a checked task's `Done when` line and its line-number citations, which `check-artifacts`' blocking `task-consistency` and `line-number-citations` read, so a cited note on a checked task left the analysis current and the gate passed `done` over a blocking finding — `runtime/src/primitives/analyze_subjects.rs` (a real bug) — **fixed**
- convention: the doc comment on `subject_digest` said every subject but `spec.md` is digested whole, untrue since task 57 — `runtime/src/primitives/analyze_subjects.rs` — **fixed** (decided by the rule)
- convention: a test's doc paragraph sat on the helper `tasks_with`, leaving `a_tick_left_uncommitted_over_a_committed_strip_keeps_the_analysis_current` with none — `runtime/src/primitives/analyze_subjects.rs` — **fixed** (decided by the rule)
- convention: the list's docstring said the exec seed's mutation is absent because `run.py` runs only `--lib` tests, stale since `--bin` filters, and no mutation named the seed's shared-default guard — `scripts/mutation/session-file-containment.py` — **fixed** (decided by the rule)
- convention: the `analyzed-digest` bullet named only `spec.md`'s exclusion, not `tasks.md`'s checked-task one — `framework/reference/analyze.md` — **fixed** (decided by the rule)
- convention: the fix-round loop's exempt-path bullet said `/{project}:analyze` reads each such edit again before `done`, untrue for what the analysis digest leaves out — `framework/reference/review.md` — **fixed** (decided by the rule)
- other: `REWRITE_DECISION` read as though a deferral to another spec's work still to do held a real bug or broken contract open, where it releases one — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention: `REWRITE_DECISION` cited a bare `(task 55)` naming no spec, which an adopter reading `--help` cannot resolve — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention: `BRIEF_RE_READ` said a checked task's prose is outside the analysis digest, looser than the code once the digest keeps its `Done when` line and line-number citations — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention: the `rewrite-decision` result table omitted `closed-finding`, which `RewriteDecisionResult` carries since task 56 — `specs/079-review-and-analysis-work-converges/data-model.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention: the Edge Case on another session's uncommitted edits left out AC6's carve-out for a path under another spec's directory or held by another open spec's plan — `specs/079-review-and-analysis-work-converges/spec.md` — **fixed** (decided by the rule)
- other: two Resolved Questions read the retired AC31 as current, where AC34 replaced it — `specs/079-review-and-analysis-work-converges/spec.md` — **fixed** (decided by the rule)
- other: for an analysis, never waiving a real bug by the rule is the procedure's alone, step 19 and the reference's Finding dispositions, since `write-analysis` takes no `real-bug` mark and refuses nothing — `framework/commands/analyze.md` — **waived**: AC34 binds the run, which step 19 states, and no requirement asks `write-analysis` to take a mark or refuse one, so a runtime refusal is a feature request for `/ductus:amend`; no `analysis.md` in `specs/` holds a `real-bug` mark. (decided by the rule)
- other: the reworded `analyzed-digest` bullet named only a checked task's `Done when` and line citations as kept, where its heading, box markers and scenario pointers are kept too; it now says what a check reads — `framework/reference/analyze.md` — **fixed** (decided by the rule)
- convention: the reworded Edge Case on another session's edits cited AC6 for both carve-outs, where the directory one is 084's AC23 — `specs/079-review-and-analysis-work-converges/spec.md` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/groom.md`
- `.claude/commands/ductus/review.md`
- `.ductus/reference/groom.md`
- `.github/workflows/framework-checks.yml`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-configure.md`
- `.pi/prompts/ductus-groom.md`
- `.pi/prompts/ductus-review.md`
- `docs/runtime.md`
- `framework/bootstrap/configure/pi.md`
- `framework/commands/groom.md`
- `framework/reference/groom.md`
- `framework/rules/security-backend.md`
- `framework/rules/security-frontend.md`
- `install.sh`
- `runtime/Cargo.lock`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/line_citations.rs`
- `runtime/src/primitives/read_deprecation_labels.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/shipped_rule_ids.txt`
- `runtime/tests/groom_command.rs`
- `scripts/lint-rule-ids.sh`
- `scripts/mutation/line-number-citations-067.py`
- `scripts/mutation/rule-headings-fences-008.py`
- `scripts/tests/test-deprecation-removal.sh`
- `scripts/tests/test-install.sh`
- `scripts/tests/test-lint-rule-ids.sh`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/review.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/002-project-scaffolding/tasks.md`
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
- `specs/014-reclarify-backedge/tasks.md`
- `specs/015-tarball-fetch/review.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/tasks.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
- `specs/026-framework-self-audit/review.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/041-task-pruning/tasks.md`
- `specs/048-govern-acquired-runtime/review.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/050-constitution/plan.md`
- `specs/058-findings-route-at-discovery/data-model.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/tasks.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/tasks.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/scenarios/deprecation-labels-are-read-by-the-runtime.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/071-command-reference-split/review.md`
- `specs/072-governing-documents-stay-within-one-read/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/tasks.md`
- `specs/083-commit-attribution/tasks.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/review.md`

## Unexamined governance

*None.*

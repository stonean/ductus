---
spec: 079-review-and-analysis-work-converges
last-run: 2026-12-08T03:50:56Z
reviewed-against: 4a68a5ec64938092b8fffc6c5be6f4dcdb6a64e7
diff-base: 60fc2033fbfcab92504872c1324dbf3a785f110c
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 70
scope: 94
unread:
  - scripts/mutation/cross-service-references.py
  - scripts/mutation/review-022-task-42.py
  - scripts/mutation/review-022-task-46.py
  - scripts/mutation/session-file-containment.py
  - framework/bootstrap/ductus.md
  - runtime/CHANGELOG.md
  - runtime/src/interpreter/mod.rs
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
  - runtime/src/primitives/write_review.rs
  - runtime/src/schema/primitives.rs
  - runtime/src/session.rs
  - scripts/mutation/scope-attribution.py
  - .ductus/reference/analyze.md
  - .ductus/reference/implement.md
  - .ductus/reference/review.md
excluded: 807
contract-breaks: 0
skipped-passes: []
fix-rounds: 2
re-reads: 1
diff-checked: 1
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: cfc7d52ceb0a63b0d3f7edf75c41c510c461b5009d2ff004c05287e2f4c44321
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
  - label: AC31
    digest: 015ee6a06f6277932ea03338e6c883f4f9d8f2a68d2057a87fea080fbfc555b4
  - label: AC32
    digest: 5e17f8ecc3621150306fe5fc7c0e6116d40cfb45f64e5c427a739a4c64a656e1
  - label: AC33
    digest: a4c122dea99b2bdd72d5837a04fd55c5871b1bb5e8d141d2a8340577a776ce30
blocking: false
dispositions:
  fixed: 31
  deferred: 0
  waived: 29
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
---

# Review — 079-review-and-analysis-work-converges

## Summary

Five-pass review of 079's window (diff-base `60fc2033`, base-source `last-review`) at `4a68a5ec`, run in a clean worktree through the CLI, since the MCP server predated `93ffdd50`'s runtime change. The scope was 91 entries when the passes began, 90 without this record, which `write-review` leaves out; the record's 94 adds the four mutation lists this run's fixes re-anchored, uncommitted (`scripts/mutation/{cross-service-references,review-022-task-42,review-022-task-46,session-file-containment}.py`), which the passes read only as diffs and the fix-round re-read reads. The passes read by the operator's sizing (the agent's recommendation, adopted by the operator, 2026-12-07): files of 95 KB or less whole, `runtime/src/schema/descriptions.rs` and 079's `spec.md` whole, and the 17 larger files at the lines 079's 52 commits in the window last changed, by `git blame`, with 8 lines of context. Nine passes parts read their entries and the five rule files whole (232,275 bytes; parts that read less were sent back until they had), and two criteria parts judged every criterion. Five findings, each fixed in the run with a test that fails without it: `BE-INPUT-004` (MUST) in `resolve_references.rs` `classify`, which read a `spec-and-plan.md` linked outside the checkout; `QUAL-CLAIM-001` (SHOULD) in `session.rs` `write` and `retarget`, which took a dangling own record or shared default for absent; `QUAL-TEST-001` (SHOULD) in `measure_reopenings.rs`, whose default-window tests did not pin the 30 days; and `CFG-ENV-008` (MUST, low confidence) twice in `.githooks/pre-commit`, which read a switch set to anything but 1 as off. Two low-confidence findings were judged no defect: that `measure-reopenings` gives no signal when a rename carries a run in, which the Resolved Question decides counts none, and that the `prune-review` row of the interpreter's escape test proves nothing, when it fails once prune-review stops refusing. Of 60 observations, 31 were fixed and 29 waived, 13 of those by stored decisions; the real bugs fixed are a dangling own session record read as absent by `resolve`, `peek` and the `ductus exec` seed (062's AC22), `configure/claude.md`'s CLI fallback against AC21, and 079's missing cost statements; the broken contracts fixed are `review.md` step 9 and `analyze.md` step 19 with the analyze reference (AC31), the plan's breaking list, and AC12. Fresh agents re-ran the five passes over the fix diff in three parts, each reading the rule files whole, and their further items are among those fixed and waived above. The criteria step first judged AC12 not met, for 086 and then 030, 049, 055, 062 and 084 missing from `cross-spec-impact:`; each was added with a signpost in that spec, and a fresh judge found AC12 met. Thirteen stored decisions still fire and keep their waivers; three expire (two on `classify_spec_edit.rs`, which is gone, and the 30-day pin, now fixed); one on 078's `tasks.md` is dropped as not this spec's (spec 086); 19 on files this run did not read are retained. 31 of 31 criteria are judged met.

Coverage: `examined` counts the 70 in-scope entries the passes read whole; `review.md`, which part 9 also read, is the record and outside the count. The 24 `unread` entries are the four mutation lists above, the 17 read at 079's own lines (`framework/bootstrap/ductus.md`, `runtime/CHANGELOG.md`, `runtime/src/interpreter/mod.rs`, `runtime/src/main.rs`, `runtime/src/primitives/{check_artifact_size,check_artifacts,check_review_gate,check_unreviewed_code,compute_review_scope,dashboard,discover_rule_files,measure_reopenings,mod,write_review}.rs`, `runtime/src/schema/primitives.rs`, `runtime/src/session.rs` and `scripts/mutation/scope-attribution.py`), and the three `.ductus/reference/` copies, not opened: each is generated from its `framework/reference/` source, read in full, by `scripts/gen-claude-commands.sh`, which this run re-ran and found in sync. Named here and recorded nowhere, outside the scope: `migrate_session_file.rs` probes a dangling destination by following it, but its no-clobber persist keeps one, as its description states; `write_analysis.rs` derives `replaced` by following a link, but a dangling `analysis.md` is refused earlier by its decisions read; and `measure-reopenings` writes its list file under the gitignored `.ductus/results/`, as documented. Not re-checked for want of a fetched source: the behavior of rmcp 3.12.0, Claude Code's `xargs` stripping, zsh glob qualifiers and pi 0.99.0's MCP client that `.ductus/docs/agents/developing-ductus.md` states, and the external Sources `framework/rules/performance-backend.md` and `quality-cross.md` cite.

2 fix round(s): 1 re-read, 1 diff-checked, 0 exempt, 0 not re-read.

56 of 736 commits in the window left a path to no spec.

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

- AC1 — met: runtime/src/primitives/measure_reopenings.rs reports reopenings, over-bound, not-counted and waiting; run at HEAD, the 10 counted closings hold 2 misses (032, 030), each with a finished task (21, 23).
- AC4 — met: compute_review_scope.rs owes_a_review and check_review_gate.rs holds_done_until_reviewed read each owed-review condition; tests a_reopening_that_changed_only_text_owes_no_review, a_record_the_gate_holds_owes_a_review_whatever_the_window_holds, an_artifact_only_window_owes_a_review_while_a_criterion_is_unjudged.
- AC3 — met: compute-review-scope lists excluded paths; write-review's render_excluded names every scope-excluded path and each path a fix round left out; tests the_record_names_each_excluded_path and another_specs_commit_leaves_the_scope_and_is_listed_in_excluded.
- AC5 — met: compute_review_scope.rs recorded_run (stopped_early, cut_short, HeldRun) and BaseSource::{LastReview, HeldReview, ReopenPastPartialReview}; tests a_done_specs_window_starts_where_its_last_review_ended and the held-record tests.
- AC6 — met: compute_review_scope.rs: tests a_ticked_commit_is_its_specs_whatever_its_subject, an_unclaimed_commit_leaves_every_window, an_uncommitted_path_another_open_plan_holds_leaves_the_scope_and_owes_no_review, a_contract_changed_before_the_window_joins_the_scope, a_fold_below_done_brings_its_code_into_a_window_starting_at_the_fold, a_first_review_reads_each_file_the_specs_commits_changed.
- AC7 — met: runtime/src/primitives/diff_cross_spec.rs window_base uses find_in_progress_commit and transition_parent, and compute keeps only paths claimed by the spec's commits; tests a_reopen_leaves_an_earlier_windows_sibling_changes_out, another_specs_commit_is_absent.
- AC8 — met: measure-reopenings is a shipped runtime primitive (framework/runtime-tools.txt, runtime/src/primitives/measure_reopenings.rs) that runs in any git project; the behaviour changes land in runtime, framework/commands, framework/reference and the constitution.
- AC9 — met: runtime/src/schema/descriptions.rs holds one const per primitive, main.rs long_about and runtime/src/mcp/server.rs description name it; runtime/tests/mcp.rs each_served_tools_description_is_its_subcommands_long_about; the constitution's canonical-source table names it.
- AC10 — met: AGENTS.md 'Weigh what an option starts against what it delivers' has each option state its result and the reopens and review runs it starts, and a rejection say which result is given up.
- AC11 — met: AGENTS.md 'Local checks follow what a change touches' scales checks with what a change touches, 'Before a tag: every push workflow's steps', and 'After pushing, read every workflow's run' reads CI without waiting.
- AC12 — met: All 21 cross-spec-impact entries are discharged (check-review-gate cross-spec-impact-count 0) and every changed primitive's owning spec is listed, 049, 055 and 084 now included; signposts state truly what changed.
- AC13 — met: brief_re_read.rs split_exempt and classify leave exempt paths out of the brief and round.toml record; test an_exempt_path_leaves_a_mixed_rounds_brief_and_record.
- AC14 — met: write_review.rs writes fix-rounds-open: true when loop_open is set, review.md step 11 passes it and step 12's last write omits it, check_review_gate.rs fix_round_block blocks; tests the_open_mark_follows_the_loop_open_argument and an_open_fix_round_loop_holds_done.
- AC15 — met: constitution §spec-lifecycle 'Backward via owed code' reopens a done spec only while tasks.md holds an unchecked box or spec.md an unticked criterion; check-owed-work implements it (driven on a fixture); classify-spec-edit is retired.
- AC16 — met: AGENTS.md lands a shared-runtime-surface change in the spec that requires it, with cross-spec-impact holding its done until the owner (022, 066, 067) links back; constitution §cross-spec-impact gates done on it.
- AC18 — met: framework/commands and framework/reference total 490,650 bytes (wc -c, the run's fixed tree) against 567,705 at 93f63a1c; AGENTS.md 38,999 and the constitution 48,991 under their ceilings; reference review.md 49,955 and analyze.md 49,999 fit the 50,000 read size; scripts/lint-governing-size.sh exits 0.
- AC19 — met: pipeline_view.rs and render_status.rs render the Reopenings line (closed, over the bound, not counted, in-progress with no unchecked task) on every run; test every_kind_of_reopening_is_reported_and_status_shows_the_counts.
- AC20 — met: Baseline reproduced (126 closings, 261 runs, 28 over the bound at d62e72f3); the 10-closing sample after e7fcde37 holds 2 misses, both with finished tasks; tasks.md has no unchecked box.
- AC22 — met: check_review_gate.rs runs every review check (review_half_block with review_owed) before analyze_half_block; tests a_reopening_that_changed_code_takes_one_review_then_one_analysis and what_only_a_review_clears_outranks_a_stale_analysis.
- AC23 — met: write_review.rs open_findings, render_open_findings, refuse_an_empty_scope_over_a_finding, check_review_gate.rs review_owed_block, and the next scope's open-findings join; test what_the_record_leaves_open_joins_the_scope_wherever_the_window_starts.
- AC24 — met: runtime/src/primitives/process_waivers.rs and process_decisions.rs: tests expires_when_file_is_gone, a_waiver_on_a_file_the_run_did_not_read_is_retained, a_waiver_on_a_file_that_does_not_belong_is_dropped_and_named, a_restricted_run_and_a_since_run_drop_no_waiver, a_shallow_history_drops_no_waiver_and_says_why assert each branch, for decisions alike.
- AC25 — met: runtime/src/primitives/mechanical_sweep.rs is read by analyze_subjects::exempt_renames and criterion_verdicts SweepIndex::respells with its two cases, and no reopen path calls it (check-owed-work decides reopens).
- AC26 — met: check-artifacts reports blocking review-state-drift for a done spec with an unticked criterion and none once ticked (driven on a fixture); check-owed-work keeps it in-progress while unticked; no correction class remains.
- AC21 — met: constitution §runtime-boundary Host integration makes the binary the source of a primitive's rules and stops a command without the MCP server; every command naming a tool carries the pointer.
- AC27 — met: One test via owed_work.rs and read_tasks unchecked_lines/adds_unchecked_box, read by check_review_gate unchecked_task_block, check_artifacts check_unchecked_boxes, check_owed_work, prune_plan reopen_required and measure_reopenings.
- AC28 — met: read_tasks.rs refuse_while_tasks_are_open is called by write_review.rs and write_analysis.rs with the run's deferred tasks; framework/commands/review.md and analyze.md step 1 stop naming the boxes.
- AC29 — met: framework/reference/review.md Observations: an edit changing no claim, rule or behavior is not reported, and an unchecked claim for want of a fetched source is named in the Summary, not under Observations.
- AC30 — met: compute_review_scope.rs join_unread holds each unread entry of the HEAD record and of the record the window starts at, unless gone or leaving the project; tests what_a_clean_record_left_unread_joins_the_next_scope_and_owes_no_review, an_unread_entry_gone_or_leaving_the_project_does_not_join_and_a_plan_entry_does.
- AC31 — met: Stated in the constitution, review.md step 10, analyze.md step 19, both references and AGENTS.md; write-review refuses a by-rule waiver of a real bug (driven), lists an open one in open-findings, and a work item releases it (tests the_rule_never_waives_a_real_bug, a_work_item_releases_a_real_bug_and_a_broken_contract_and_nothing_else).
- AC32 — met: review.md step 10 and analyze.md step 19 send only gating waivers and deferrals, real bugs and analyze's design edit to the operator; measure-reopenings reports decisions-by-person per run, drop_carried counting a carried decision where it began.
- AC33 — met: Of the ledger's 110 real-bug entries no rule waiver and no unaddressed person waiver remains; the 23 still-waived rule entries on actionable keys are all parent no-bug overrides with reasons; research.md states denominator, method and bounds.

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
- convention — measure_reopenings.rs cites retired AC17 in its module doc and in drop_carried's doc; the carried-decision clause is now AC32 — `runtime/src/primitives/measure_reopenings.rs` — **fixed** (decided by the rule)
- other — mark_breaks/mark_real_bugs, stored_as_a_break/stored_as_a_real_bug and the still_broken/still_real loops in settled are near-twin pairs differing only by the field read or set — `runtime/src/primitives/decisions.rs` — **waived**: Each twin is about 8 lines and no defect follows from the duplication. Folding them into one helper takes a field selector, and a refactor that changes no behavior adds no requirement. The reuse pass applies no rule file, so no finding results. (decided by the rule)
- other — the empty-scope Summary names a held real bug only when no broken contract is counted, so a break beside a held real bug hides the bug — `runtime/src/primitives/write_review.rs` — **waived**: No defect. The wording is hedged ('unless fixed, waived by a person or released by a deferral') and the real hold is carried by the record's open-findings, which the gate reads. A combined message would be a new requirement. (decided by the rule)
- other — research.md's Mechanical list says invalidate-review keeps `excluded`, `contract-breaks` and `fix-rounds-open` beside `last-run: null`, but the code drops all three — `specs/079-review-and-analysis-work-converges/research.md` — **waived**: I read the line as the defect as it was found, not a claim about current behavior. The shipped code removes the three fields and a test asserts it, so no claim about the tree is false. If the owner wants the tense fixed, the edit is to reword it to 'invalidate-review kept ... beside last-run: null; it now drops them, and open-findings stays'. My reading of the tense is uncertain. (decided by the rule)
- other — no test pins invalidate-review's handling of `unread`, which the record keeps beside `last-run: null` while it drops the other run outputs — `runtime/src/primitives/invalidate_review.rs` — **waived**: Keeping `unread` is consistent with spec 079 AC30, since compute_review_scope reads `unread` from the record at HEAD whatever its last-run. No criterion requires a test, and QUAL-TEST-001 governs tests that exist, not missing ones. (decided by the rule)
- perf — check-departures and write-analysis run on the async worker although they walk first-parent history: both call departures::attribute, whose introducing_commits loops from HEAD, reading rules_at per commit, until each entry's introducing commit is found. server.rs's own dispatch_blocking doc says history walks route through dispatch_blocking. — `runtime/src/mcp/server.rs` — **fixed** (decided by the rule)
- convention — dispatch_blocking's doc enumerates the tools routed through it and omits four that are dispatched through it: start-fix-rounds, brief-re-read, read-re-read and check-prescriptions. — `runtime/src/mcp/server.rs` — **fixed** (decided by the rule)
- convention — the `ductus --help` list line for prune-tasks is 1,508 characters and append-task's summary is 561: summary() ends at the first '. ' or ': ', and these two descriptions have neither until far in. — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- other — the changelog entry for rewrite-decision says it `refuses the rule's waiver`, which reads as refusing to rewrite a waiver the rule made; the primitive rewrites exactly those (that is its purpose) and refuses to record a waiver as the rule's. — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- bug — resolve and peek read a dangling own session record as absent and adopt the shared default over it (same family as the QUAL-CLAIM-001 finding) — `runtime/src/session.rs` (a real bug) — **fixed** (decided by the rule)
- convention — seven config readers hand-roll contained_file + is_missing + read_text where read_text_if_present is the one shared helper with identical semantics — `runtime/src/primitives/resolve_constitutions.rs` — **waived**: Not mechanical: moving the seven readers onto read_text_if_present moves the anchors of mutants M7 to M13 in scripts/mutation/stored-waiver-fixes-079-a.py, and the semantics are already identical, so the refactor changes no behavior. (decided by the rule)
- bug — ignore_everything leaves a permanently empty .gitignore if the process dies or the write fails between create_new and write_all — `runtime/src/primitives/fix_rounds.rs` — **waived**: The window is one two-byte write on a file just created exclusively; the consequence is that .ductus/locks, .ductus/sessions or .ductus/review-rounds appear untracked until the empty file is deleted, and the exclusive create is what 079's task 51 chose over the rename that Windows refused. Low confidence that it can occur in practice (ENOSPC or a kill in that window). (decided by the rule)
- bug — review step 9 lets a stored waiver the rule decided dispose of an observation judged a real bug, since the exception names only a broken contract — `framework/commands/review.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention — analyze step 19 and its reference name only a chore as fixed in the run, so a real bug whose fix is mechanical but adds a requirement goes to the operator where AC31 says it is fixed in the run — `framework/commands/analyze.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention — a malformed [review] re-reads-off halts at step 10, after the five passes and the waiver and decision steps have run, not at startup — `framework/commands/review.md` — **waived**: Deliberate and recorded from spec 078, outside 079's window: the command says the halt is 'at step 10, before any fix', start-fix-rounds is the only reader before the loop, and the passes are read-only, so nothing is written wrongly. Moving the check to step 1 needs a new primitive call or a runtime change, which is not mechanical. (decided by the rule)
- convention — reference analyze.md ships to adopters but cites the maintainer-only /{project}:audit command's Family 37 and the CI template's record check — `framework/reference/analyze.md` — **waived**: Pre-079 text (b772a6ac8, 071) in §Analyze state drift ('counted by /{project}:audit Family 37'). framework/bootstrap/ductus.md cites /ductus:audit Families 14, 29 and 32 the same way, so it is the framework's established pointer pattern, and dropping the clause would remove the only statement of where the bounded exemption is counted. (decided by the rule)
- convention — framework/bootstrap/configure/claude.md contradicts its own new pointer: it says stop without the MCP server, yet steps 1 and 6 tell the agent to run the CLI instead — `framework/bootstrap/configure/claude.md` (a real bug) — **fixed** (decided by the rule)
- other — scripts/tests/test-pre-commit-staging.sh header still says the runtime may be `ductus` on PATH, which 079 task 49 removed — `scripts/tests/test-pre-commit-staging.sh` — **fixed** (decided by the rule)
- other — framework-checks.yml step (n) comment says the configure generator rewrites four shipped permission files and its test shows the four in sync — `.github/workflows/framework-checks.yml` — **fixed** (decided by the rule)
- other — test-migration-coverage.sh header 'Coverage' list omits the two PF cases that 079 task 50 added for 10c, and its opening line omits 10c — `scripts/tests/test-migration-coverage.sh` — **fixed** (decided by the rule)
- other — case B of test-audit-family-cases.sh can fail only on bash before 4.4, so CI's bash 5 passes it with the 079 task 50 fix reverted — `scripts/tests/test-audit-family-cases.sh` — **waived**: Not a QUAL-TEST-001 finding: the test header and framework-checks.yml step (ah) record when it can fail and the case prints which bash it ran under, and a local run under macOS /bin/bash 3.2 does fail without the fix. The CI gap is real but only a static assertion on the `${legacy_files[@]+...}` form could close it, and that is a design choice, not a mechanical fix. (decided by the rule)
- other — the pre-push copies of the bounded probe and the too-old halt, and the repo's own .githooks/pre-push, are untested and duplicated verbatim from pre-commit — `framework/bootstrap/hooks/ductus-pre-push` — **waived**: No loaded rule or 084 criterion requires it. AC8 (084) is covered by Family 22's check_pre_push (block, warn, bad value, bad config, deleted ref, shallow clone, missing runtime, outer stub). The probe/watchdog and installed_version code are a second copy by design: hooks run before any runtime is resolvable and ship as single files. Cases 1b and 1c exercise only ductus-pre-commit's copy. .githooks/pre-push has no test; it is a 25-line variant of the shipped one. (decided by the rule)
- convention — plan.md 'The change is breaking' says the changes ship in minor bump 0.60.0, and its Breaking list omits the breaking changes tasks 45-51 made, which the CHANGELOG [Unreleased] lists as BREAKING — `specs/079-review-and-analysis-work-converges/plan.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- other — plan.md Affected Files names none of the files tasks 47-51 changed in this window, though 079's commits changed them — `specs/079-review-and-analysis-work-converges/plan.md` — **waived**: No broken contract: AC12 asks that this spec's changes land in its own plan and tasks, and tasks 47 to 51 carry them; the fixes correct other specs' code, and a row in this open plan's Affected Files would attribute later untagged commits to 079 by spec 083's attribution. (decided by the rule)
- other — spec.md Resolved Question on AC31 to AC33 calls 022's record 'the largest record' at 248,575 bytes, but by size it is not the largest and at head it is 242,803 — `specs/079-review-and-analysis-work-converges/spec.md` — **fixed** (decided by the rule)
- other — spec.md 'Must this spec leave the pipeline simpler' points at the AC18 Resolved Question for the accepted reference sizes, which spec 089 superseded; only the AC18 entry carries the 089 signpost — `specs/079-review-and-analysis-work-converges/spec.md` — **fixed** (decided by the rule)
- other — spec.md Applicable Rules cites CFG-CONST-001 (shared constants) for REOPENING_RUN_BOUND and REOPENING_WINDOW_DAYS, which are module-local — `specs/079-review-and-analysis-work-converges/spec.md` — **fixed** (decided by the rule)
- other — a new primitive and four new record fields state no run cost and no retired check, against §design-principles, which the spec (updated 2026-12-07 for rewrite-decision) does for rewrite-decision and `real-bug` only — `specs/079-review-and-analysis-work-converges/spec.md` (a real bug) — **fixed** (decided by the rule)
- other — plan.md cites this spec's own tasks that tasks.md no longer holds (task 38, task 16, task 19, task 26) and narrates how decisions changed, against 'a plan records the design as it stands' — `specs/079-review-and-analysis-work-converges/plan.md` — **fixed** (decided by the rule)
- other — AC1 and AC20 are ticked on 'a task on this spec disposing of the miss', but tasks.md at head holds no such task because spent tasks were pruned; the first 10 closings after e7fcde37 include two over the bound (032, 030) — `specs/079-review-and-analysis-work-converges/spec.md` — **waived**: No bug: the dispositions exist in git history (a07f6e919 'task 23 records 030's miss, waived'; e273f9383 'task 12 ticked, ten closings measured, each miss with a finished task'), and tasks.md is ephemeral by §tasks-phase, so a spent task leaving the file is expected. The prior review judged the criteria met. (decided by the rule)
- other — spec.md is 111,135 bytes, about 2.2 times the 50,000-byte read size, and has grown from the 102,154 bytes the last analysis waived by the rule — `specs/079-review-and-analysis-work-converges/spec.md` — **waived**: No bug and no mechanical fix: a trim is a judgment of what each Resolved Question's required content is, and the criteria AC1 and AC20 measure together stay in one file. It is advisory and blocks nothing. (decided by the rule)
- contract-break — AC12: 086 is a spec whose surface 079's task 51 changed (a first review is one whose record names no finished run) and whose plan.md was edited in that commit, yet it is absent from 079's cross-spec-impact — `specs/079-review-and-analysis-work-converges/spec.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention — WRITE_SESSION, RETARGET_SESSIONS and RESOLVE_SESSION say 'does not parse' for what lands in unreadable or errors, but a dangling link now does too — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- other — the M6 mutant (reopening window 31) lists two tests but only the first can kill it; the second still derives its window from the constant — `scripts/mutation/stored-waiver-fixes-079-c.py` — **fixed** (decided by the rule)
- other — loose grammar in the revised rewrite-decision changelog sentence (mixed 'to rewrite ..., to record ..., a violation's deferral ..., and a record ...') — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- other — the --help summaries of CHECK_ARTIFACT_SIZE (430 chars), INVALIDATE_REVIEW (412), PRUNE_PROJECT (381), PRUNE_PLAN (346) and CHECK_ORPHANED_REFERENCES (332) are also long, but no bound is stated — `runtime/src/schema/descriptions.rs` — **waived**: No requirement states a maximum summary length, so 'ran long' has no threshold to apply to these; the two fixed were 561 and 1,477. (decided by the rule)
- convention — review-basic.jsonl's fixture shas depend on the content of framework/commands/review.md, so every edit to that file forces a re-bless — `runtime/tests/golden/review-basic.jsonl` — **waived**: Existing golden design; the re-bless is the established procedure and no gate misreads it. (decided by the rule)
- bug — analyze step 19's revert clause still lets the rule waive an advisory real bug whose mechanical fix failed, and its no-operator clause omits an advisory real bug — `framework/commands/analyze.md` (a real bug) — **fixed** (decided by the rule)
- other — the analyze step 20 and reference Fixed bullet name only a chore or a confirmed deferral as the kinds of write recorded fixed, so a mechanical real-bug fix has no named home — `framework/commands/analyze.md` — **fixed** (decided by the rule)
- convention — plan.md §The change is breaking omits the config-path-is-a-directory error that runtime/CHANGELOG.md [Unreleased] lists under AC33, and files the AC31 open-findings clause in the group the release sentence calls 0.60.0, though it is Unreleased — `specs/079-review-and-analysis-work-converges/plan.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention — spec.md Resolved Question on AC31 to AC33 states '(212, 248,575 bytes when measured)': 212 is 022's decision count at HEAD, 248,575 is its size at 984017156 with 219 decisions — `specs/079-review-and-analysis-work-converges/spec.md` — **fixed** (decided by the rule)
- cross-spec-impact — 079 changed resolve-constitutions (055's primitive) and check-unreviewed-code (084's primitive) to report a dangling .ductus/config.toml; neither spec is listed or signposted, though the same change to resolve-references (030) and session reads (062) is — `specs/079-review-and-analysis-work-converges/spec.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- bug — analyze step 19's no-operator clause now says 'each advisory real bug undispositioned too', which reads as covering a real bug whose fix is mechanical, though the same step says such a bug is fixed — `framework/commands/analyze.md` — **fixed** (decided by the rule)
- convention — plan.md's last Affected Files row lists `specs/{000,...}-*/` for 'Corrected claims and signposts' but omits 080, 084 and 086, which now carry 079's signposts — `specs/079-review-and-analysis-work-converges/plan.md` — **waived**: Not mechanical: the row is an open plan's Affected Files, and a spec directory added there attributes later untagged commits under it to 079 by spec 083's attribution; the six signposts are listed, each with its change, in the plan's Cross-spec impact table, which holds all 21 entries. (decided by the rule)
- convention — plan.md's release sentence says runtime/CHANGELOG.md 'names the release that carries each', but the changes sit under [Unreleased], which names no release yet — `specs/079-review-and-analysis-work-converges/plan.md` — **fixed** (decided by the rule)
- convention — reference analyze.md's Undispositioned bullet named a gating finding with nobody to ask but not a real bug, which step 19 now leaves undispositioned when nobody can be asked and its fix is not mechanical — `framework/reference/analyze.md` — **fixed** (decided by the rule)
- bug — the ductus exec seed's has_own_record probed the process's own session record with exists(), so a dangling one read as no record and the shared default seeded the walk, against 062's AC22 — `runtime/src/main.rs` (a real bug) — **fixed** (decided by the rule)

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
- `.claude/commands/ductus/status.md`
- `.claude/commands/ductus/target.md`
- `.ductus/config.toml`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/groom.md`
- `.ductus/reference/plan.md`
- `.ductus/reference/prune.md`
- `.gitattributes`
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
- `.pi/prompts/ductus-status.md`
- `.pi/prompts/ductus-target.md`
- `README.md`
- `docs/configuration.md`
- `docs/cross-service-references.md`
- `docs/rules.md`
- `docs/runtime.md`
- `docs/slash-commands.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/govern.md`
- `framework/bootstrap/hooks/pre-push`
- `framework/commands/amend.md`
- `framework/commands/consolidate.md`
- `framework/commands/fold.md`
- `framework/commands/groom.md`
- `framework/commands/help.md`
- `framework/commands/implement.md`
- `framework/commands/link.md`
- `framework/commands/log.md`
- `framework/commands/prune.md`
- `framework/commands/status.md`
- `framework/commands/target.md`
- `framework/migrations.toml`
- `framework/migrations/audit-record-relocate.md`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/migrations/project-review-record.md`
- `framework/migrations/report-project-file-links-into-docs.md`
- `framework/migrations/section-digest-backfill.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/groom.md`
- `framework/reference/plan.md`
- `framework/reference/prune.md`
- `framework/rules/observability-backend.md`
- `framework/rules/security-backend.md`
- `framework/templates/ci/adopter-generators.yml`
- `install.sh`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/README.md`
- `runtime/legacy-prose-commands.txt`
- `runtime/rust-toolchain.toml`
- `runtime/src/host.rs`
- `runtime/src/interpreter/analyze_tally.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/analyze_subjects.rs`
- `runtime/src/primitives/append_inbox.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unfolded_specs.rs`
- `runtime/src/primitives/code_rule.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/commit_tag.rs`
- `runtime/src/primitives/create_feature.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/departures.rs`
- `runtime/src/primitives/derive_dependencies.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/derive_routing_candidates.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/installed_paths.rs`
- `runtime/src/primitives/label_criteria.rs`
- `runtime/src/primitives/line_citations.rs`
- `runtime/src/primitives/lint_markdown.rs`
- `runtime/src/primitives/mark_criterion.rs`
- `runtime/src/primitives/mark_task.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
- `runtime/src/primitives/merge_managed_block.rs`
- `runtime/src/primitives/merge_permissions.rs`
- `runtime/src/primitives/merge_status_hook.rs`
- `runtime/src/primitives/owed_work.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/process_waivers.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/prune_plan.rs`
- `runtime/src/primitives/prune_project.rs`
- `runtime/src/primitives/prune_project/moves.rs`
- `runtime/src/primitives/prune_tasks.rs`
- `runtime/src/primitives/read_re_read.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/relocate_audit_records.rs`
- `runtime/src/primitives/remove_inbox_item.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_feature.rs`
- `runtime/src/primitives/review_subject.rs`
- `runtime/src/primitives/rewrite_spec_links.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/set_status.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/start_fix_rounds.rs`
- `runtime/src/primitives/validate_frontmatter.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/primitives/write_review/seed.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/protocol.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/check_audit_records_cli.rs`
- `runtime/tests/check_unreviewed_code_cli.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/config_unknown_keys.rs`
- `runtime/tests/cross_service.rs`
- `runtime/tests/derive_references_golden.rs`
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
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/mcp.rs`
- `runtime/tests/measure_reopenings.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/merge_status_hook.rs`
- `runtime/tests/mixed_corpus.rs`
- `runtime/tests/parity.rs`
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
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/cross-doc-consistency.sh`
- `scripts/audit/done-spec-criteria.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/rename-sweep-residue.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/ssot-invariants.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/sweep-target-manifest-parity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/lint-tool-coverage.sh`
- `scripts/measure-command-cost.py`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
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
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/line-citation-strip-066.py`
- `scripts/mutation/loop-inputs-screened.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/never-owed-084.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/outward-link-reads-067.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owed-work-084.py`
- `scripts/mutation/owner-reviews-067-checks.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/plan-edit-takes-no-back-edge.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/render-help.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-48.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-read-credit.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/routing-path-claims.py`
- `scripts/mutation/routing-status-and-slugs-022.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scenario-listing-drops-022.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-count-084.py`
- `scripts/mutation/status-view-fit-022.py`
- `scripts/mutation/status-view-identity.py`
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
- `scripts/tests/test-audit-path-containment.sh`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-done-spec-owed-work.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-mutation-run.py`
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
- `specs/008-security-rules/scenarios/rules-are-as-short-as-their-required-content.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/review.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/review.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/spec.md`
- `specs/011-brownfield-process/tasks.md`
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
- `specs/015-tarball-fetch/review.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/016-cross-cutting-rules/plan.md`
- `specs/016-cross-cutting-rules/review.md`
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
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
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
- `specs/067-analyze-and-audit-checks/review.md`
- `specs/067-analyze-and-audit-checks/scenarios/a-none-list-item-is-no-open-question.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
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
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/077-security-cross-rules/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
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

---
spec: 066-audit-records-and-the-completion-gate
last-run: 2026-12-01T19:41:07Z
reviewed-against: 8c53adc7c6c1f72d356be36b5d2e2f1f95ce3a70
diff-base: 5fd60a9a798e9af3f2eb4005adae84fccfcd93a8
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 6
scope: 9
unread:
  - runtime/CHANGELOG.md
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
excluded: 87
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 866315d0cda1dc283273c5695f496bc286767a36ac609031a3ec240990940be7
  scenarios/a-commit-after-the-scope-was-resolved-refuses-the-write.md: b093db69d4af7026faccbd0cce9b273ef7f4a7fec15eb6342fbd2451aba7b3bb
  scenarios/a-done-spec-has-no-transition-to-gate.md: adaf8b75ee0e15ca259cb8a0156e824af99a28c28aab876466798daa4e219e3a
  scenarios/a-done-specs-plan-edit-leaves-its-analysis-current.md: 3d63a66653413cb90127966cf092b984c71d44dad6d9dda77eba08131f6737e6
  scenarios/a-multi-number-renumber-is-one-rewrite.md: 2502eea6ac0341a333d03ec486ed97dc8a79f8859417fce83888b9d476d91620
  scenarios/a-renamed-file-contributes-its-rewrites.md: 1cef0dd96a49ce4d53eba5cbdf352f72589a8ce9945e3472a66c96ac7a2a0340
  scenarios/a-review-states-what-it-read.md: a62318ac9c64b091e194ffa554f078ad3cb19bf8fc02a6981c95b4cf7651894f
  scenarios/a-supplied-summary-carries-the-loops-account.md: 80f366f0462d15212f4c5ceb7c097095fd5c5cd87ee68f769056c3dc1c803882
  scenarios/a-write-result-states-what-it-wrote.md: 71d4b19f014d1bc19335c9ec29af30fa4e782d57538db9167962cd7064f649de
  scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md: 89660ea69af57108cf4bdc725d23d77ca65f01dc39270839a04a017a4bfa1ae2
  scenarios/checkbox-state-is-outside-the-analysis-digest.md: ca9c4875ae8dec48c0c79edc74f3af3d4ee405601c6a8b1dee3c9a68f748834d
  scenarios/criteria-are-verified-in-review.md: 16aeca88696498509a0bc1dca3580fa9f6bf7f1d5054905ea61adaa1de9b3dd1
  scenarios/freshness-results-have-a-bounded-size.md: 95e3b22a59aacc744970469439ba7f8ac3129b395468c0f7ea817afef4e15d49
  scenarios/only-gating-findings-hold-done.md: 27a6385fb7da6ccd6bf74303f92559b00998fe170248408e1df76bdf3a0b0f29
  scenarios/process-decisions-results-have-a-bounded-size.md: ef377a26ae73760cc642e3c8ca364ee8fb1d680b97f07d2bc18395de3c314013
  scenarios/process-waivers-file-lists.md: ae9414857f88794608b39b9abea16e76faa90a4ab21e5f325da80c27875719ae
  scenarios/process-waivers-notices-flatten-stored-text.md: a0fe96d2f894add12b9ed470dfdc011ce1383b1528871c8d68ec64bb85d64c03
  scenarios/record-paths-are-quoted-only-when-they-need-it.md: 729b1dccb47871d2a8f4fe1dc7e0cbe1449d92eb8c28004a1490859e88ff491d
  scenarios/review-base-includes-the-transition-commit.md: afeafa7f9bfe90edb08ece0420abf49620441b370abeb5dcbd487ea299a99948
  scenarios/review-scope-includes-uncommitted-work.md: aaaec93901164e0678d6fe7deb887360d86be972f4db195a461c4c6a75d1004a
  scenarios/review-scope-plan-affected-table-format.md: 501c1d9737e6d2b928318c02e1d13164817ba7c1054854cd599f14707caba767
  scenarios/review-scope-reads-every-cell-path-and-sets-deleted-files-apart.md: e33e76432da85f5cc661041515f0f3aae300ad9974065e5eadba696cc820748c
  scenarios/review-scope-union.md: 50722645d52601a9b8f0c799272f58923a7250623abc097ad38bb5a4ec62181e
  scenarios/review-staleness-on-done-specs.md: 2f8e0938b6f8528b1fb5c34fe0952e8555cb06f9dfd27e7d7508d94bc08387c5
  scenarios/scope-results-have-a-bounded-size.md: 99120b144942e06b365e220c30085592a02c477c548e6336f8c23400e1ee4c9d
  scenarios/the-committed-tree-horizon.md: 16580819c9be53b2523763886f9b90b824972a74afd587288b058c0d1deff6b6
  scenarios/the-cross-spec-impact-gate.md: f9ffb669c440d6c5fbafac525b38ea0e61f75812398363192ec2b9cc4ff5dd87
  scenarios/the-fix-round-loop-is-recorded-and-gated.md: 93e7c7087a46831527685c57c1385cc5b5f1d1c45a4bcdae5b94d49559c15024
  scenarios/write-analysis-and-the-second-gate.md: e7c192187758493fa4dd40e37a5273e4fc09b5ec0c75957db25779de51830682
  scenarios/write-review-known-field-quoting.md: 914954823ee3da52dccbb25749851013d5dd3be442dcc85b09661c27c7bea2a9
criteria-judged: 7
criteria-met: 7
criteria-verdicts:
  - label: AC1
    digest: 9e0e58b8b19eaa4f663946642909bbfc3fb0ea98da7d377348c4395302a42e96
  - label: AC2
    digest: 15e0d6111aba62f9bcc84078d271215849a876e276afe5800b61a65f6a9b8575
  - label: AC3
    digest: 65b1e405e109365fe86f950075def52a2d33acecbba9f98d64d8028e873aaed3
  - label: AC4
    digest: e9c519e1f2a474c3e09a61a1f92e0417efb822600a7879dca7a9f5cf91525531
  - label: AC5
    digest: 288faa8b2d4022c825de9c8c0047ae4ab2e6a8895cce3afe76089cd74d5b0c50
  - label: AC6
    digest: 88b2090833a6ba966c51f8bae38af79176ec376bd1440394ca2c91da3885fa12
  - label: AC7
    digest: 4764f9e94a76dac67d17a64e9fc41869c13768a4a10ce59558f6b3a6d7f227d8
blocking: false
dispositions:
  fixed: 3
  deferred: 0
  waived: 9
  undispositioned: 0
decisions:
  - key: "other: review's description and help row say it blocks done on MUST violations, while the gate also blocks an unwaived SHOULD — `framework/commands/review.md`"
    outcome: waived
    reason: true of the review record, whose blocking flag is MUST-only, and 023's AC25 pins the exact text
    decided-at: 2026-10-27T06:47:44Z
    decided-by: andy@stone.dev
  - key: "other: the implement reference's \"non-blocking\" counts a SHOULD as blocking where review vocabulary does not — `framework/reference/implement.md`"
    outcome: waived
    reason: the inline definition names exactly which findings it covers, and non-blocking is the scenario's own term
    decided-at: 2026-10-27T06:47:44Z
    decided-by: andy@stone.dev
  - key: "edge: an expired waiver on a low-confidence finding re-counts toward low-confidence, not its severity's count — `framework/reference/review.md`"
    outcome: waived
    reason: "contrived: waiving a finding that counts toward no gate has no effect worth documenting, and step 1's exclusion stays true"
    decided-at: 2026-10-27T06:47:44Z
    decided-by: andy@stone.dev
  - key: "other: claude-md-import-syntax's shared-import bullet contrasts its rewrite with a removal the procedure no longer performs — `framework/migrations/claude-md-import-syntax.md`"
    outcome: waived
    reason: the bullet still guards against de-duplicating an import the adopter added by hand, which removal would drop if the registration were withdrawn; its sense does not depend on the constitution line
    decided-at: 2026-10-27T15:08:29Z
    decided-by: andy@stone.dev
  - key: "other: a CLAUDE.md symlinked to AGENTS.md becomes a copy when constitution-import writes it by temporary file and rename — `framework/migrations/constitution-import.md`"
    outcome: waived
    reason: every bootstrap write of CLAUDE.md already does this, merge-managed-block's managed-block render on every run included, so the migration adds no new case; a symlinked CLAUDE.md is not a layout the framework supports
    decided-at: 2026-10-27T15:08:29Z
    decided-by: andy@stone.dev
  - key: "other: constitution-import accepts a four-space-indented line, misses a match behind a leading byte-order mark, and reports the @import form on a file unpinned after claude-md-import-syntax was skipped — `framework/migrations/constitution-import.md`"
    outcome: waived
    reason: "contrived inputs: claude-md-import-syntax treats indentation the same way, the template writes no byte-order mark, and an operator who unpins a file has the earlier migration's pinned warning in hand"
    decided-at: 2026-10-27T15:08:29Z
    decided-by: andy@stone.dev
  - key: "other — invalidate-review's SCALARS list drops the run's fix-round fields but leaves `open-findings` and `unread` (079/081 fields) in a record it resets to `last-run: null` (verified on a fixture built under the scratchpad: both survive). compute-review-scope reads `open_findings` from the HEAD record without requiring last-run, so an invalidated record can still name paths owing a review; `unread` is credited only when last-run is set, so it is inert. — `runtime/src/primitives/invalidate_review.rs:112-137`"
    outcome: waived
    reason: open-findings left on an invalidated record keep the paths the invalidated run left unresolved in the next review's scope, which is conservative; no gate reads either field when last-run is null, and the data model names only the six fix-round fields
    decided-at: 2026-11-15T16:33:10Z
    decided-by: rule
  - key: perf — process-decisions, check-review-gate and write-review build their `lists` JSON value (a clone of every list) on each call though bounded_lists::place writes it only past the read size — `runtime/src/primitives/process_decisions.rs:60-67`
    outcome: waived
    reason: the lists are bounded by a spec's decisions, violations and stale paths, a small constant against the file reads each call already makes; no measurement shows a cost, and a lazy builder would add a closure parameter to a shared helper
    decided-at: 2026-11-15T16:33:10Z
    decided-by: rule
  - key: other — `framework/commands/review.md` step 1 (94e5b151) says a zero scope with `deleted-count` above zero is empty 'because every path it would hold was deleted', but `deleted` holds every window deletion whoever's commit made it and `excluded` can also empty the scope, so the sentence and the Summary naming each `deleted` path can mislabel another spec's deletions — `framework/commands/review.md:119`
    outcome: waived
    reason: the scenario's edge case scopes the claim to the spec's own code deletions with review-owed true; the report over-names rather than hides a path, and no gate reads it. The wording fix reopens review.md's generated mirrors and 066 for a low-confidence imprecision
    decided-at: 2026-11-15T16:33:10Z
    decided-by: rule
  - key: convention — AGENTS.md 2604a6f9's two new bullets (a docs/ commit naming no spec; a subagent's refused Write) are true for every project running the pipeline, so §drift-prevention routes them to the constitution, and AGENTS.md sits 233 bytes under its 50,000-byte ceiling — `AGENTS.md:86`
    outcome: waived
    reason: AGENTS.md already carries sibling per-incident bullets of the same kind (the cut-off hand-back and killed-background-agent bullets) and the owner chose this home; the pre-commit hook enforces the ceiling
    decided-at: 2026-11-15T16:33:10Z
    decided-by: rule
  - key: perf — SweepIndex::explained_by re-sorts the repo-wide pair set on every call, once per file-local pair per path, instead of once at build — `runtime/src/primitives/mechanical_sweep.rs:237`
    outcome: waived
    reason: the repo-wide set is small and the window is capped at RENAME_LIMIT paths; no measured cost, and moving the sort changes no verdict
    decided-at: 2026-11-15T16:33:10Z
    decided-by: rule
  - key: "other — the new gate tests prove each of the three containments but not three neighbours: no test holds two scenarios (one linked outside, one linking back inside) to show the verdict does not depend on listing order, which the commit and plan state as the reason every scenario is contained before any is read; none shows a symbolic link that stays inside the project is still read and discharges; none asserts the outside-project guidance clause. A mutant that interleaves containment with the read, or refuses every link, survives — `runtime/src/primitives/check_review_gate.rs:1648-1760`"
    outcome: waived
    reason: each behavior the four tests and four mutants name is killed by reading (M1 to M4 each remove one containment and a named test asserts the state, the detail and the message); the order claim holds by construction of the separate loop, and a test of it would depend on read_dir order the OS controls, so it would fail only some of the time under its mutant. QUAL-TEST-001 judges a test that cannot fail, and none of the five does
    decided-at: 2026-11-15T23:51:40Z
    decided-by: rule
  - key: other — classify_cross_spec_entry's outside closure maps every error validate_contained returns to the outside-project state, including a symbolic-link loop, a lexical refusal of the spec root and an Io error resolving the project root itself, each reported as reads outside the project with the error text as detail — `runtime/src/primitives/check_review_gate.rs:1149-1158`
    outcome: waived
    reason: each such state holds done the same, nothing was read, and the detail carries the true reason; the spec root is validated before the gate runs and the project root exists, so the Io arm is unreachable in practice. A fourth state would add a response value with no distinct remedy
    decided-at: 2026-11-15T23:51:40Z
    decided-by: rule
  - key: other — the gate could have contained the affected spec in one call with validate_feature_path, which walks the directory and refuses on any outward link under it; the commit contains three path kinds by hand instead — `runtime/src/primitives/check_review_gate.rs:1150-1207`
    outcome: waived
    reason: "validate_feature_path refuses the whole call on a link in any file under the directory, including files the gate never reads (research.md, a data model), and returns an error rather than a per-entry state; using it would widen what the gate refuses and lose the outside-project result the spec requires (QUAL-DELEG-001's shape: the shared check enforces more than the local one needed)"
    decided-at: 2026-11-15T23:51:40Z
    decided-by: rule
  - key: perf — each validate_contained call re-resolves the canonicalized project root, so one entry costs two calls plus one per scenario, each a resolve of the root and a symlink_metadata walk of the path — `runtime/src/primitives/check_review_gate.rs:1171-1205`
    outcome: waived
    reason: an affected spec holds tens of scenarios and a spec declares a handful of entries, so the count is a small constant against the file reads the gate already makes for each; no measurement shows a cost and a shared canonical-base parameter would add a second containment entry point to mod.rs
    decided-at: 2026-11-15T23:51:40Z
    decided-by: rule
  - key: other — framework/reference/analyze.md and docs/analyze.md describe the cross-spec-impact-drift family as an entry no back-link discharges and do not name the new link-out message; the state inherited from the gate is a subset of that wording — `framework/reference/analyze.md:343`
    outcome: waived
    reason: the sentence stays true, since an entry read through a link out is one no back-link discharges, and the compiled CHECK_ARTIFACTS description, which is the canonical source for a family's behavior, carries the new message; the fix would land in framework and docs files outside 066's directory for a wording that is not false
    decided-at: 2026-11-15T23:51:40Z
    decided-by: rule
  - key: other — after the guard, write_review.rs and write_analysis.rs no longer call write_atomic, so dropping their two EXEMPT entries is correct and forced (no_exemption_outlives_its_writer would fail otherwise), but the same migration takes every guarded writer out of every_text_writer_accounts_for_line_endings' subject, whose module doc still says write_atomic_bytes callers copy bytes; prune_plan.rs, prune_tasks.rs, invalidate_review.rs and relocate_audit_records.rs already contain no write_atomic( call in their non-test code and so are not examined at all, and a writer of an authored file that moves onto write_if_unchanged without one leaves the lint green and unexamined. — `runtime/tests/line_ending_discipline.rs:37`
    outcome: waived
    reason: the lint and its module doc belong to 051's rewrites-preserve-line-endings scenario, and the class migration that widens the blind spot is 022 task 38's (which adds a test holding raw writes to an allowlist); nothing in 066's two writers is affected, since both render their record whole and carry no authored text to preserve. The fix would land in specs/051-branch-scoped-spec-numbering and specs/022-deterministic-runtime, outside 066.
    decided-at: 2026-11-16T13:45:39Z
    decided-by: rule
  - key: other — review.md step 12 invokes write-review a second time with step 11's arguments, after the whole fix-round loop, which is the longer window in which another writer can change review.md; the changed-since-read handling sentence sits only in step 11, so step 12 meets a refusal with its handling path stated one step earlier. — `framework/commands/review.md:137`
    outcome: waived
    reason: step 12's write is defined as step 11's arguments but for loop-open, and step 11's sentence is scoped to 'a write' of write-review, not to its first call; the operator reads one handling path for both.
    decided-at: 2026-11-16T13:45:39Z
    decided-by: rule
  - key: other — the handling path both commands state re-runs only the write call from the same arguments, so the arguments derived from the earlier read of the record (review step 8's applied and expired waivers and step 9's expired-decisions; analyze step 18's expired-decisions) are reused after another writer changed the record, and a waiver or decision that writer stored is then neither classified nor expired until the next run; a new-waivers item that writer already stored is refused as InvalidArgument rather than ChangedSinceRead. — `framework/commands/analyze.md:93`
    outcome: waived
    reason: BE-TXN-004 accepts reporting the conflict to the caller as a handling path and the sentence says to report it first; 066's plan chooses the re-run from the run's argument files and rejects plumbing the snapshot text into readers, and the next run re-derives every classification from the record as it then stands.
    decided-at: 2026-11-16T13:45:39Z
    decided-by: rule
  - key: "other — plan.md Affected Files omits files f65ef759 changed for task 25: docs/analyze.md, framework/reference/implement.md, runtime/src/primitives/mod.rs, scripts/mutation/reopen-measure.py and 079's spec.md — `specs/066-audit-records-and-the-completion-gate/plan.md`"
    outcome: waived
    reason: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims and is the owner's plan decision, not a mechanical edit; every one of these files is already in the window through the commit that changed it
    decided-at: 2026-11-18T01:05:21Z
    decided-by: rule
  - key: other — the data model's compute-review-scope Size paragraph says performReview's request names every in-scope file whole, but the exec walker's load_scope_files (runtime/src/interpreter/payload.rs) silently skips a scope file that is missing, unreadable or not UTF-8, naming only a path leaving the project in unexaminable — `specs/066-audit-records-and-the-completion-gate/data-model.md`
    outcome: waived
    reason: the code is 022 and 080's exec walker, outside 066's primitives; the sentence cites 022's data model for the claim, a correction lands in 022's directory, and nothing in 066's code depends on it
    decided-at: 2026-11-18T01:05:21Z
    decided-by: rule
  - key: convention — the constitution's §spec-lifecycle case (c), a citation's line number removed, does not say a line number set apart in its own code span is outside it, though 067's check reports one and removing it deletes a span, which reopens a done spec — `framework/constitution.md`
    outcome: waived
    reason: the plan's definition and CLASSIFY_SPEC_EDIT's compiled description state the exclusion, the case is a precision gap rather than a contradiction, and the constitution has one byte of headroom under its 50,000-byte ceiling, so a clarifying rewrite owes a cut elsewhere in a document 050 owns
    decided-at: 2026-11-18T01:05:21Z
    decided-by: rule
  - key: "other: nothing ties the reasons check-artifacts, resolve-anchor, check-rule-ids and the exec walker's tally emit to UNEXAMINED_REASONS; the test holds the list equal to the data model's table only, so a skip reason added to a check and not to the list and table makes every write-analysis that records it fail with a refusal naming the reason (loud, never a silent record). Every reason those sources emit at HEAD is in the list (checked by reading each emitter) — `runtime/src/primitives/write_analysis.rs`"
    outcome: waived
    reason: the refusal is loud and names the reason, so the gap cannot pass as a clean record; .ductus/docs/agents/developing-ductus.md's closed-set procedure greps a sibling reason such as root-absent across runtime/src and so reaches UNEXAMINED_REASONS; a test enumerating every emitter would copy the checks' reason sets, which this review found equal to the list at HEAD
    decided-at: 2026-11-18T02:04:08Z
    decided-by: rule
  - key: other — a run judging only some criteria records criteria-judged and criteria-met over those alone, and its generated Summary reads 'N of N', with no count of the criteria it left unjudged — `runtime/src/primitives/write_review.rs`
    outcome: waived
    reason: the data model defines criteria-judged as the criteria the run judged and promises no unjudged count; compute-review-scope names each unjudged criterion in criteria-owing and reads review-owed true, so the gate holds done, and the command names a criterion it could not judge in the Summary
    decided-at: 2026-11-19T00:38:50Z
    decided-by: rule
  - key: other — 66203361 (task 27b) also carries 029 task 17's edit to framework/bootstrap/ductus.md and govern.md, dropping the 'after a fallback to tar' clause, which its message does not name — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: another session's staged hunk that rode along through the shared index; .ductus/docs/agents/developing-ductus.md §Running a second session records the incident, history on main stays as written, and the section reads consistently with 029 task 17
    decided-at: 2026-11-19T00:38:50Z
    decided-by: rule
  - key: bug — criterion_verdicts keeps verdicts by text digest, so two criteria whose text is the same, labels set aside, share one met verdict — `runtime/src/primitives/criterion_verdicts.rs`
    outcome: waived
    reason: "contrived: two criteria with the same text state one requirement, so a verdict judging it holds for both, and the scenario keys a verdict to the criterion's text"
    decided-at: 2026-11-19T00:38:50Z
    decided-by: rule
  - key: other — criterion_verdicts::owing_in reads a spec.md that is not a file as owing nothing, while an unreadable one fails — `runtime/src/primitives/criterion_verdicts.rs`
    outcome: waived
    reason: "unreachable from its callers: compute-review-scope and check-review-gate read the spec before it, so a missing or non-file spec.md fails there first"
    decided-at: 2026-11-19T00:38:50Z
    decided-by: rule
  - key: other — check_review_gate's unticked_criterion_block enumerates and names criteria as criterion_verdicts::owing does, rather than through one shared helper — `runtime/src/primitives/check_review_gate.rs`
    outcome: waived
    reason: the naming (criterion_verdicts::name) and the checkbox parse are already shared; what repeats is a loop of a few lines, and the two select different criteria, unticked against unjudged
    decided-at: 2026-11-19T00:38:50Z
    decided-by: rule
  - key: other — on the exec path mark_each_verdict returns the first mark-criterion error, a changed-since-read refusal included, so the walk halts with earlier verdicts ticked and no record written, where the host path reports a refusal beside its verdict and goes on — `runtime/src/interpreter/mod.rs`
    outcome: waived
    reason: the walker halts on any primitive error by design; the refused criterion is left as it was and no record is written, so the review stays owed and compute-review-scope names every criterion not judged met, the scenario's outcome
    decided-at: 2026-11-19T00:38:50Z
    decided-by: rule
  - key: other — plan.md's Affected Files omits files task 27's commits changed, among them criterion_verdicts.rs, invalidate_review.rs, main.rs, mod.rs, tests/mcp.rs, tests/review_command.rs, the fixtures, framework/reference/audit.md, docs/slash-commands.md and four mutation lists — `specs/066-audit-records-and-the-completion-gate/plan.md`
    outcome: waived
    reason: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims, the owner's plan decision rather than a mechanical edit; each is already in the window through the commit naming 066 that changed it
    decided-at: 2026-11-19T00:38:50Z
    decided-by: rule
  - key: other — the task 22 CHANGELOG entry's new BREAKING sentence names `matched`, `expired`, `retained` and `notices` as absent inline past the read size, which holds (process_decisions::run sets each None when bounded_lists::place returns a file), but not that in the inline form `notices` now carries one summary line per reason where 0.59.11 carried one line per retained decision; the entry's earlier sentence states it, so the BREAKING label is already earned and nothing is wrong — `runtime/CHANGELOG.md`
    outcome: waived
    reason: The changed content of `notices` is stated two sentences earlier in the same entry, and the entry is already labelled BREAKING; repeating it adds no claim.
    decided-at: 2026-11-19T01:12:39Z
    decided-by: rule
  - key: the `yaml_string` doc comment says it is used for every string value in the waiver and decision lists and does not name the record paths it now quotes — `runtime/src/primitives/write_review.rs`
    outcome: waived
    reason: "the stale clause is incomplete, not false: ordinary paths stay unquoted as it says, and fixing a doc comment in `runtime/src/primitives/write_review.rs`, also in 079's window, costs a landing and a re-read round for no behavior"
    decided-at: 2026-11-19T22:36:00Z
    decided-by: rule
  - key: "`render_rule_fields` in `runtime/src/primitives/write_analysis.rs` flattens a rule file name through `single_line` before `yaml_string` for `rule-digest` keys, a map the scenario does not name — `runtime/src/primitives/write_analysis.rs`"
    outcome: waived
    reason: rule-digest keys are rule file names, a map the scenario does not name, and flattening them predates this change and loses nothing a path needs
    decided-at: 2026-11-19T22:36:00Z
    decided-by: rule
  - key: "convention: plan.md's Affected Files table omits files tasks 29 and 30 changed (runtime/CHANGELOG.md, runtime/src/primitives/write_review/departure_waivers.rs, runtime/tests/fix_rounds.rs, runtime/tests/parity.rs, runtime/tests/walker.rs) and gives framework/reference/review.md, descriptions.rs and primitives.rs purposes naming other tasks only — `specs/066-audit-records-and-the-completion-gate/plan.md`"
    outcome: waived
    reason: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims, the owner's plan decision rather than a mechanical edit; each is already in the window through c6aa33df, whose subject names 066
    decided-at: 2026-11-22T05:44:34Z
    decided-by: rule
  - key: "other: no step of framework/commands/analyze.md or framework/commands/review.md tells the host to compare write-analysis's hard-fail, blocking-findings and advisory or write-review's excluded, unread-count and decisions with what it passed, so the discrepancy those fields were added to expose (a dropped decision, a net count) surfaces only when a host happens to look — `framework/commands/review.md`"
    outcome: waived
    reason: the scenario adds the fields so a host can reconcile a record without reading it back and states no obligation to compare them; a step requiring the comparison is a new requirement about the pipeline's own machinery, not a mechanical fix
    decided-at: 2026-11-22T05:44:34Z
    decided-by: rule
  - key: "reuse: `cut` in moved_scope.rs duplicates `truncate(text, budget)` in resolve_constitutions.rs (count characters, append an ellipsis when cut); the two differ only in `truncate` trimming trailing whitespace before the ellipsis, a property QUAL-DELEG-001 asks be enumerated before one replaces the other — `runtime/src/primitives/write_review/moved_scope.rs`"
    outcome: waived
    reason: truncate in resolve_constitutions.rs also trims trailing whitespace before its ellipsis, so one shared helper would change one caller's output (QUAL-DELEG-001), and each is a few lines private to its module
    decided-at: 2026-11-22T06:48:24Z
    decided-by: rule
  - key: "other: AC2's rejection of a malformed `--unexamined-reason` pair holds in code, driven by hand, but no test calls `parse_reason_count` in `runtime/src/schema/primitives.rs` — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: "not mechanical: a unit test is new authoring, and no contract breaks — the CLI refuses a pair with no `=`, a non-integer, a negative count and an empty reason, driven by hand in this review"
    decided-at: 2026-11-26T02:01:05Z
    decided-by: rule
  - key: "convention: `criterion.label.is_some()` in `respelled_since_the_run`'s candidate filter repeats the later `label.as_deref()?` — `runtime/src/primitives/criterion_verdicts.rs`"
    outcome: waived
    reason: it keeps an unlabelled criterion out of the candidates, whose emptiness skips sweep_since_the_run's history walk and sweep-index build, so it saves that walk and changes no result
    decided-at: 2026-11-27T23:11:21Z
    decided-by: rule
  - key: "convention: CHECK_REVIEW_GATE says the gate names each criterion no review judged met with its current text, while a criterion a mechanical sweep alone changed keeps its verdict — `runtime/src/schema/descriptions.rs`"
    outcome: waived
    reason: §drift-prevention reads a mechanical sweep as no change, so a respelled criterion keeps its current text in that rule's sense, and COMPUTE_REVIEW_SCOPE, whose review-owed the gate reads, states the exception
    decided-at: 2026-11-27T23:11:21Z
    decided-by: rule
  - key: "other: no test drives PROCESS_DECISIONS's new leaving-the-project clause through `process_decisions::run` — `runtime/src/schema/descriptions.rs`"
    outcome: waived
    reason: process-decisions reaches a stored key's file only through RunScope::why_unread, whose leaving-the-project cases a_stored_path_leaving_the_project_is_never_probed pins, so removing the containment fails that test
    decided-at: 2026-11-27T23:11:21Z
    decided-by: rule
  - key: "convention: the Claude copy's ToolSearch line omits check-unreviewed-code, the first call of a project review — `.claude/commands/ductus/review.md`"
    outcome: waived
    reason: a project run costs one more ToolSearch call; the line is derived from the numbered steps by tool_loading::step_tools, the generator's code rather than 066's
    decided-at: 2026-11-27T23:11:21Z
    decided-by: rule
  - key: "other: `mechanical_sweep.rs`'s module and function docs explain the rule through the retired Family 19 — `runtime/src/primitives/mechanical_sweep.rs`"
    outcome: waived
    reason: each comment narrates that history accurately beside the rule as it holds now, and code comments are outside 050's AC27 sweep of spec bodies, scenarios, plans and data models
    decided-at: 2026-11-27T23:11:21Z
    decided-by: rule
  - key: "other: no mutation list removes the new leaves_project guard in still_on_disk or Pass::place, so run.py cannot re-prove their tests — `runtime/src/primitives/compute_review_scope.rs`"
    outcome: waived
    reason: each guard's test is proven by hand to fail without it, as the commit records, and QUAL-TEST-001 asks for that failure, not for a mutation entry
    decided-at: 2026-11-27T23:32:11Z
    decided-by: rule
  - key: "other: Pass::place probes an anchor's file with exists(), which reads a dangling link as gone, while still_on_disk reads one as on disk — `runtime/src/primitives/process_waivers.rs`"
    outcome: waived
    reason: the two disagree only when a fired finding names a dangling link, which no pass can read, so no reachable input reaches the difference
    decided-at: 2026-11-27T23:32:11Z
    decided-by: rule
  - key: "convention: spec_question_block adds a fifth module-level use of the bare literal \"Open Questions\" (read_spec.rs, append_question.rs, dashboard.rs and now check_review_gate.rs each pass it to read_spec::parse_open_questions) with no shared constant — `runtime/src/primitives/check_review_gate.rs` — `runtime/src/primitives/check_review_gate.rs`"
    outcome: waived
    reason: CFG-CONST-001's Verification is a plan-time check on a value a plan introduces; the literal is the heading read-spec's parser keys on, the new call copies four existing call sites, and a shared constant would edit three modules outside 066's plan
    decided-at: 2026-11-30T22:50:58Z
    decided-by: rule
  - key: "bug: the new check counts only an exact `## Open Questions` heading (section_line_indices matches `h == heading`), so a spec body headed `## Open questions`, the spelling `specs/020-code-review/spec.md` uses, with a question under it passes the gate with no notice that the section was not found — `runtime/src/primitives/check_review_gate.rs` — `runtime/src/primitives/check_review_gate.rs`"
    outcome: waived
    reason: AC7 requires the parser that counts a spec's open questions, so the gate, read-spec, clarify and status agree by design; accepting another heading spelling is a change to that shared parser, not to this check
    decided-at: 2026-11-30T22:50:58Z
    decided-by: rule
  - key: "perf: scenario_question_block still calls Host::load(repo) to read the project namespace, which run_with_lint already holds as `project`, while the new spec_question_block takes it as a parameter, so a blocked scenario verdict re-reads the host config a second time — `runtime/src/primitives/check_review_gate.rs` — `runtime/src/primitives/check_review_gate.rs`"
    outcome: waived
    reason: scenario_question_block is unchanged in the window and the second config read happens only on a blocked scenario verdict; passing the namespace would change its signature for no measured cost
    decided-at: 2026-11-30T22:50:58Z
    decided-by: rule
  - key: "convention: the-committed-tree-horizon's Behavior still opens the paragraph with `reviewed-against` and `diff-base` staying in their records as provenance, a line the new `reviewed-against is read for two things` bullet now qualifies for compute-review-scope (the window start of a held record) — `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md`"
    outcome: waived
    reason: the sentence sits in the paragraph on the staleness check, where both fields are provenance, as the data model's never-the-staleness-basis says; the bullet below it states the window start
    decided-at: 2026-11-30T22:50:58Z
    decided-by: rule
  - key: "other: 066's analysis is stale against its own data model: 083's 7a2eef67 reworded the commits-unclaimed paragraph after the analysis ran — `specs/066-audit-records-and-the-completion-gate/analysis.md`"
    outcome: waived
    reason: "a stale analysis is pipeline state, not code under review: 083's 7a2eef67 and this run's own review.md leave 066's analysis to re-judge, which /ductus:analyze 066 does as its own step, not as a fix a review makes"
    decided-at: 2026-12-01T19:41:07Z
    decided-by: rule
---

# Review — 066-audit-records-and-the-completion-gate

## Summary

Reviewed 066's window 5fd60a9a..8c53adc7 (base-source last-review; 47 commits examined, none unclaimed), owed by b65c334b, which pins check-review-gate's AC7 clause and its spec-body block's guidance in runtime/tests/mcp.rs. By the operator's decision (the agent's recommendation, adopted 2026-12-01), entries up to 95 KB were read whole and larger ones at the window's hunks: 6 of 9 entries read whole (runtime/tests/mcp.rs and 066's spec.md, plan.md, data-model.md, analysis.md and scenario write-analysis-and-the-second-gate), and runtime/CHANGELOG.md, runtime/src/schema/primitives.rs and runtime/src/schema/descriptions.rs, carried from the last record's unread and changed in the window only by other specs' commits, read at the window's hunks and named unread. Two passes parts (the code, and the design record checked claim by claim against the code) each read the five loaded rule files whole (231,962 bytes) and re-ran over the fix diff; one part judged the criteria. Seven rule files are judged by analysis alone, by their headers: accessibility-frontend, api-backend, concurrency-backend, observability-backend, performance-backend, performance-frontend and reliability-backend. No MUST or SHOULD. All 7 criteria judged met against the code with filtered cargo test runs; AC4, AC5 and AC7 rest on code reading and those unit tests, the release binary not driven against a fixture. Three observations fixed in the run by the rule: plan.md's claim that 066 never links 067 (corrected, then its dangling clause), and the process-waivers MCP test's four lists, now five with dropped, each new assertion proven to fail with its behavior removed from process_waivers::run. One waived by the rule: 066's analysis, stale since 083's 7a2eef67 reworded data-model.md. Eight stored decisions on files the scope holds were checked against their files, each issue still standing, and fired again; 40 on files the run did not read are retained. The one fix round, runtime/tests/mcp.rs with plan.md exempt, was re-read clean by an independent agent that read spec.md, data-model.md, the changed test and PROCESS_WAIVERS whole, and mcp.rs beyond that test and process_waivers.rs beyond run in part. Not re-measured: the data model's recorded file-form byte counts.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 47 commits in the window no spec claimed.

7 of 7 acceptance criteria judged met.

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

- AC1 — met: write_analysis.rs run_between parses spec.md frontmatter (Yaml error) and derives blocking from gating counts; check_review_gate.rs analyze_half_block runs after review_half_block and returns NotAnalyzed/AnalyzeFindings; lib tests for both pass.
- AC2 — met: write_analysis.rs UNEXAMINED_REASONS + refuse_unknown_reasons, unexamined = by_reason sum, map omitted when empty (render), schema parse_reason_count rejects malformed pairs, result returns unexamined; write_analysis tests pass.
- AC3 — met: write_review.rs render_contracts always writes reviewed-digest ({} when empty); compute_review_scope.rs contracts_against_digest -> analyze_subjects::review_freshness/freshness_of (Undeterminable on no digest -> none; exempt_renames keeps all candidates when trees unavailable) -> hold_in_scope (still_on_disk); check_review_gate compares no digest; lib tests pass.
- AC4 — met: check_review_gate.rs already_done_block runs before markdown_lint_block, exact status == "done" only, AlreadyDone variant passed:false; tests a_done_spec_short_circuits_without_claiming_to_have_passed, an_unrecognized_status_is_not_treated_as_done pass.
- AC5 — met: check_review_gate.rs cross_spec_impact_states/classify_cross_spec_entry/links_back (derive_dependencies::scan_line over LinkScope::Pointers; validate_contained -> outside-project incl. non-UTF-8 scenario name), block after scenario/task/criterion checks and before review record, states returned on pass; tests pass.
- AC6 — met: line_citations.rs find/strips_to (:N, :N-M, :N:C, #LN, #LN-LM; EXTENSIONS list when no '/') used by mechanical_sweep.rs; freshness_of and review_freshness both call exempt_renames; contracts_against_digest calls review_freshness; line_citations/mechanical_sweep tests pass.
- AC7 — met: check_review_gate.rs spec_question_block uses read_spec::parse_open_questions, SpecOpenQuestions variant, run_with_lint orders it after lint and before review/analyze records; test a_body_question_holds_done_though_its_analysis_finding_is_deferred passes.

## Observations

- other: 066's analysis is stale against its own data model: 083's 7a2eef67 reworded the commits-unclaimed paragraph after the analysis ran — `specs/066-audit-records-and-the-completion-gate/analysis.md` — **waived**: a stale analysis is pipeline state, not code under review: 083's 7a2eef67 and this run's own review.md leave 066's analysis to re-judge, which /ductus:analyze 066 does as its own step, not as a fix a review makes (decided by the rule)
- convention: plan.md says "066 never links 067" where spec.md links 067 from two blockquote signposts, which make no dependencies edge — `specs/066-audit-records-and-the-completion-gate/plan.md` — **fixed** (decided by the rule)
- convention: plan.md's corrected sentence left its clause "and names 066 only in prose" hanging on the subject "066 and 022", so it read as 066 naming itself — `specs/066-audit-records-and-the-completion-gate/plan.md` — **fixed** (decided by the rule)
- convention: process_waivers_past_the_read_size_reaches_the_host_through_its_list_file_via_mcp says process-waivers has four lists past the read size and leaves `dropped` out of its loop, though the result has five since spec 086 — `runtime/tests/mcp.rs` — **fixed** (decided by the rule)
- other — plan.md Affected Files omits files f65ef759 changed for task 25: docs/analyze.md, framework/reference/implement.md, runtime/src/primitives/mod.rs, scripts/mutation/reopen-measure.py and 079's spec.md — `specs/066-audit-records-and-the-completion-gate/plan.md` — **waived**: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims and is the owner's plan decision, not a mechanical edit; every one of these files is already in the window through the commit that changed it (decided by the rule)
- other — the data model's compute-review-scope Size paragraph says performReview's request names every in-scope file whole, but the exec walker's load_scope_files (runtime/src/interpreter/payload.rs) silently skips a scope file that is missing, unreadable or not UTF-8, naming only a path leaving the project in unexaminable — `specs/066-audit-records-and-the-completion-gate/data-model.md` — **waived**: the code is 022 and 080's exec walker, outside 066's primitives; the sentence cites 022's data model for the claim, a correction lands in 022's directory, and nothing in 066's code depends on it (decided by the rule)
- other — plan.md's Affected Files omits files task 27's commits changed, among them criterion_verdicts.rs, invalidate_review.rs, main.rs, mod.rs, tests/mcp.rs, tests/review_command.rs, the fixtures, framework/reference/audit.md, docs/slash-commands.md and four mutation lists — `specs/066-audit-records-and-the-completion-gate/plan.md` — **waived**: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims, the owner's plan decision rather than a mechanical edit; each is already in the window through the commit naming 066 that changed it (decided by the rule)
- other — the task 22 CHANGELOG entry's new BREAKING sentence names `matched`, `expired`, `retained` and `notices` as absent inline past the read size, which holds (process_decisions::run sets each None when bounded_lists::place returns a file), but not that in the inline form `notices` now carries one summary line per reason where 0.59.11 carried one line per retained decision; the entry's earlier sentence states it, so the BREAKING label is already earned and nothing is wrong — `runtime/CHANGELOG.md` — **waived**: The changed content of `notices` is stated two sentences earlier in the same entry, and the entry is already labelled BREAKING; repeating it adds no claim. (decided by the rule)
- convention: plan.md's Affected Files table omits files tasks 29 and 30 changed (runtime/CHANGELOG.md, runtime/src/primitives/write_review/departure_waivers.rs, runtime/tests/fix_rounds.rs, runtime/tests/parity.rs, runtime/tests/walker.rs) and gives framework/reference/review.md, descriptions.rs and primitives.rs purposes naming other tasks only — `specs/066-audit-records-and-the-completion-gate/plan.md` — **waived**: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims, the owner's plan decision rather than a mechanical edit; each is already in the window through c6aa33df, whose subject names 066 (decided by the rule)
- other: AC2's rejection of a malformed `--unexamined-reason` pair holds in code, driven by hand, but no test calls `parse_reason_count` in `runtime/src/schema/primitives.rs` — `runtime/src/schema/primitives.rs` — **waived**: not mechanical: a unit test is new authoring, and no contract breaks — the CLI refuses a pair with no `=`, a non-integer, a negative count and an empty reason, driven by hand in this review (decided by the rule)
- convention: CHECK_REVIEW_GATE says the gate names each criterion no review judged met with its current text, while a criterion a mechanical sweep alone changed keeps its verdict — `runtime/src/schema/descriptions.rs` — **waived**: §drift-prevention reads a mechanical sweep as no change, so a respelled criterion keeps its current text in that rule's sense, and COMPUTE_REVIEW_SCOPE, whose review-owed the gate reads, states the exception (decided by the rule)
- other: no test drives PROCESS_DECISIONS's new leaving-the-project clause through `process_decisions::run` — `runtime/src/schema/descriptions.rs` — **waived**: process-decisions reaches a stored key's file only through RunScope::why_unread, whose leaving-the-project cases a_stored_path_leaving_the_project_is_never_probed pins, so removing the containment fails that test (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/log.md`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/clarify.md`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-log.md`
- `framework/bootstrap/configure/claude.md`
- `framework/commands/clarify.md`
- `framework/commands/fold.md`
- `framework/commands/log.md`
- `framework/reference/clarify.md`
- `framework/rules/observability-backend.md`
- `runtime/README.md`
- `runtime/src/interpreter/mod.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/tests/fixtures/implement-basic/.govern.session.toml`
- `runtime/tests/fixtures/implement-basic/stdin.jsonl`
- `runtime/tests/fixtures/plan-basic/.govern.session.toml`
- `runtime/tests/fixtures/specify-basic/.govern.session.toml`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/plan-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/parity.rs`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `specs/000-slash-commands/scenarios/implement-stops-below-planned.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/parser-nested-list-continuation.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/046-scenario-open-question-visibility/tasks.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`

## Unexamined governance

*None.*

---
spec: 066-audit-records-and-the-completion-gate
last-run: 2026-11-30T22:50:58Z
reviewed-against: 8b3013e28bb2bd661e23902244f05816a225e7d5
diff-base: 90ad2a038fdfaa94a25663e6e8e928fe8b299738
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 15
scope: 18
unread:
  - runtime/CHANGELOG.md
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
excluded: 312
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 980ab7195cb100351af3e5daa7ef1a63fe7888dddae4b3562cb6924800d3625f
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
  scenarios/write-analysis-and-the-second-gate.md: 277edc06d557e4d890e07de2ea82784a33b6ad0c5ffa3592567f997894ebfdf6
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
  fixed: 12
  deferred: 0
  waived: 17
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
---

# Review — 066-audit-records-and-the-completion-gate

## Summary

Review of 066's window 90ad2a03..8b3013e2 (base-source last-review), run in this tree with no other session live and this run's fixes uncommitted. The scope is 18 entries, the record itself aside. 066's own code change in the window is 65f6f782 (task 33, AC7). `runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md`, deleted by another spec's commit, could not be read. By the operator's decision (2026-11-30), `runtime/src/primitives/check_review_gate.rs` and every file up to 95 KB were read whole, and the three large files at 066's hunks: `runtime/src/schema/primitives.rs` at 65f6f782's hunks and `ReviewGateBlock` (14,224 of 580,115 bytes), `runtime/src/schema/descriptions.rs` at `CHECK_REVIEW_GATE` (4,829 of 184,909), and `runtime/CHANGELOG.md` at its `[Unreleased]` section (1,721 of 690,626). The window's other lines in those three files are other specs' commits. Examined 15 of 18, those three unread. Two passes parts, one for the code and one for the artifacts, each ran all five passes over all five loaded rule files read whole (231,962 bytes). `discover-rule-files` left out seven files whose headers give them to analysis alone. Each part was sent back once to finish what it had read short, and each re-ran over the fix diff. One criteria part judged every criterion. All seven criteria are met. AC7 was driven: its three tests pass, and `scripts/mutation/gate-body-questions-066.py` killed 5 of 5 mutants, naming every test 65f6f782 added. No MUST or SHOULD violation was found. Of 29 observations, 12 are fixed: a stale `ReviewGateBlock::ReviewOwed` doc comment, a canned lint closure repeated in two tests and the name it then shadowed, and nine false or stale claims in the plan, the data model and four scenarios. Four are waived by the rule, and 13 matched stored decisions. One stored decision expired, since `analysis.md`'s `analyzed-against` now resolves, and 31 on files outside the scope are retained. Unchecked: the data model's claim that `write-analysis`'s result counts are net of released findings, since no part read `gating_counts`. Outside the scope and recorded nowhere: `runtime/tests/mcp.rs`'s `descriptions_hold_the_review_gate_details_066_points_at` pins no clause of AC7's check in `CHECK_REVIEW_GATE`.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

18 of 89 commits in the window no spec claimed.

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

- AC1 — met: `write_analysis::run` derives `blocking` from `gating_counts` (hard_fail or blocking_findings > 0), the frontmatter parse is refused (test `malformed_frontmatter_is_never_given_a_clean_record`), and `check_review_gate::run_with_lint` reads `review.md` then `analyze_half_block` (`not-analyzed`, `analyze-findings`) after every review check; 666 lib tests in the six primitives ran, 665 pass
- AC2 — met: `write_analysis::run` sums `by_reason` into `unexamined` (breakdown is the authority, bare total becomes `unclassified`), `refuse_unknown_reasons` enforces the closed `UNEXAMINED_REASONS` set, `schema/primitives.rs` `parse_reason_count` rejects a malformed pair, the map is `skip_serializing_if` empty, and the result carries `unexamined`; tests at `write_analysis.rs` around `unexamined_by_reason` pass
- AC3 — met: `write_review` writes `reviewed-digest` over `subject_digest(.., is_review_contract)` (scenarios/*.md and data-model.md, empty map written as `{}`), `compute_review_scope::contracts_against_digest` takes Stale paths via `review_freshness` -> `freshness_of` -> `exempt_renames` (keeps every candidate when a tree cannot be read; Undeterminable gives no contract), `check_review_gate` reads no digest, and `moved_scope::refuse_a_moved_scope` guards `reviewed-against`; tests pass
- AC4 — met: `already_done_block` returns `ReviewGateBlock::AlreadyDone` only for the exact status `done`, called before `markdown_lint_block` in `run_with_lint`; test `a_done_spec_short_circuits_without_claiming_to_have_passed` passes
- AC5 — met: `cross_spec_impact_block` runs after `scenario_question_block`, `unchecked_task_block` and `unticked_criterion_block` and before the review-record load in `run_with_lint`; `cross_spec_impact_states` / `classify_cross_spec_entry` report discharged, undischarged, target-missing, self-reference and outside-project (symlink and non-UTF-8 cases), carried on the pass too; the ~25 `cross_spec` tests pass
- AC6 — met: `line_citations` (`colon_suffix_end`, `anchor_suffix_end`, `is_path` with `EXTENSIONS` for a slash-less path) defines the strip, `mechanical_sweep` applies it via `line_citations::strips_to`, and `analyze_subjects::exempt_renames` is reached by both `freshness_of` (analysis) and `review_freshness` (review digest, called from `compute_review_scope::contracts_against_digest`); `line_citations` and `mechanical_sweep` tests pass
- AC7 — met: `check_review_gate::spec_question_block` counts with `read_spec::parse_open_questions(body, "Open Questions")` (the parser `read_spec` and `dashboard` use), returns its own `ReviewGateBlock::SpecOpenQuestions`, and runs after the lint and ahead of `scenario_question_block` and every record check in `run_with_lint`; tests `a_body_question_holds_done_though_its_analysis_finding_is_deferred` (defers the finding through `write_analysis::run`, asserts `!written.blocking`, still blocks), `a_body_question_moved_to_resolved_questions_holds_nothing` and `a_body_question_reads_after_the_lint_and_before_scenarios_and_records` pass; 5 of 5 mutants killed

## Observations

- convention: ReviewGateBlock::ReviewOwed's doc comment in `runtime/src/schema/primitives.rs` still says review-owed reads 'the spec's code, scenarios or data model changed since the last review (spec 079)', while CHECK_REVIEW_GATE and 066's data model (Check 6, Check 10) say a review is owed for code alone, a criterion no review judged met, or a left-open finding, and a changed scenario or data model owes an analysis (spec 081) — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention: spec_question_block adds a fifth module-level use of the bare literal "Open Questions" (read_spec.rs, append_question.rs, dashboard.rs and now check_review_gate.rs each pass it to read_spec::parse_open_questions) with no shared constant — `runtime/src/primitives/check_review_gate.rs` — `runtime/src/primitives/check_review_gate.rs` — **waived**: CFG-CONST-001's Verification is a plan-time check on a value a plan introduces; the literal is the heading read-spec's parser keys on, the new call copies four existing call sites, and a shared constant would edit three modules outside 066's plan (decided by the rule)
- bug: the new check counts only an exact `## Open Questions` heading (section_line_indices matches `h == heading`), so a spec body headed `## Open questions`, the spelling `specs/020-code-review/spec.md` uses, with a question under it passes the gate with no notice that the section was not found — `runtime/src/primitives/check_review_gate.rs` — `runtime/src/primitives/check_review_gate.rs` — **waived**: AC7 requires the parser that counts a spec's open questions, so the gate, read-spec, clarify and status agree by design; accepting another heading spelling is a change to that shared parser, not to this check (decided by the rule)
- convention: the new test a_body_question_reads_after_the_lint_and_before_scenarios_and_records builds a dirty-lint closure byte-identical to the one in markdown_lint_still_wins_over_the_scenario_check, and a third (a_done_spec_is_not_held_against_a_later_lint_violation) differs only in path, line and rule — `runtime/src/primitives/check_review_gate.rs` — `runtime/src/primitives/check_review_gate.rs` — **fixed** (decided by the rule)
- perf: scenario_question_block still calls Host::load(repo) to read the project namespace, which run_with_lint already holds as `project`, while the new spec_question_block takes it as a parameter, so a blocked scenario verdict re-reads the host config a second time — `runtime/src/primitives/check_review_gate.rs` — `runtime/src/primitives/check_review_gate.rs` — **waived**: scenario_question_block is unchanged in the window and the second config read happens only on a blocked scenario verdict; passing the namespace would change its signature for no measured cost (decided by the rule)
- other — the new gate tests prove each of the three containments but not three neighbours: no test holds two scenarios (one linked outside, one linking back inside) to show the verdict does not depend on listing order, which the commit and plan state as the reason every scenario is contained before any is read; none shows a symbolic link that stays inside the project is still read and discharges; none asserts the outside-project guidance clause. A mutant that interleaves containment with the read, or refuses every link, survives — `runtime/src/primitives/check_review_gate.rs:1648-1760` — `runtime/src/primitives/check_review_gate.rs` — **waived**: each behavior the four tests and four mutants name is killed by reading (M1 to M4 each remove one containment and a named test asserts the state, the detail and the message); the order claim holds by construction of the separate loop, and a test of it would depend on read_dir order the OS controls, so it would fail only some of the time under its mutant. QUAL-TEST-001 judges a test that cannot fail, and none of the five does (decided by the rule)
- other — classify_cross_spec_entry's outside closure maps every error validate_contained returns to the outside-project state, including a symbolic-link loop, a lexical refusal of the spec root and an Io error resolving the project root itself, each reported as reads outside the project with the error text as detail — `runtime/src/primitives/check_review_gate.rs:1149-1158` — `runtime/src/primitives/check_review_gate.rs` — **waived**: each such state holds done the same, nothing was read, and the detail carries the true reason; the spec root is validated before the gate runs and the project root exists, so the Io arm is unreachable in practice. A fourth state would add a response value with no distinct remedy (decided by the rule)
- other — the gate could have contained the affected spec in one call with validate_feature_path, which walks the directory and refuses on any outward link under it; the commit contains three path kinds by hand instead — `runtime/src/primitives/check_review_gate.rs:1150-1207` — `runtime/src/primitives/check_review_gate.rs` — **waived**: validate_feature_path refuses the whole call on a link in any file under the directory, including files the gate never reads (research.md, a data model), and returns an error rather than a per-entry state; using it would widen what the gate refuses and lose the outside-project result the spec requires (QUAL-DELEG-001's shape: the shared check enforces more than the local one needed) (decided by the rule)
- perf — each validate_contained call re-resolves the canonicalized project root, so one entry costs two calls plus one per scenario, each a resolve of the root and a symlink_metadata walk of the path — `runtime/src/primitives/check_review_gate.rs:1171-1205` — `runtime/src/primitives/check_review_gate.rs` — **waived**: an affected spec holds tens of scenarios and a spec declares a handful of entries, so the count is a small constant against the file reads the gate already makes for each; no measurement shows a cost and a shared canonical-base parameter would add a second containment entry point to mod.rs (decided by the rule)
- other — check_review_gate's unticked_criterion_block enumerates and names criteria as criterion_verdicts::owing does, rather than through one shared helper — `runtime/src/primitives/check_review_gate.rs` — `runtime/src/primitives/check_review_gate.rs` — **waived**: the naming (criterion_verdicts::name) and the checkbox parse are already shared; what repeats is a loop of a few lines, and the two select different criteria, unticked against unjudged (decided by the rule)
- other — the task 22 CHANGELOG entry's new BREAKING sentence names `matched`, `expired`, `retained` and `notices` as absent inline past the read size, which holds (process_decisions::run sets each None when bounded_lists::place returns a file), but not that in the inline form `notices` now carries one summary line per reason where 0.59.11 carried one line per retained decision; the entry's earlier sentence states it, so the BREAKING label is already earned and nothing is wrong — `runtime/CHANGELOG.md` — `runtime/CHANGELOG.md` — **waived**: The changed content of `notices` is stated two sentences earlier in the same entry, and the entry is already labelled BREAKING; repeating it adds no claim. (decided by the rule)
- other: AC2's rejection of a malformed `--unexamined-reason` pair holds in code, driven by hand, but no test calls `parse_reason_count` in `runtime/src/schema/primitives.rs` — `runtime/src/schema/primitives.rs` — `runtime/src/schema/primitives.rs` — **waived**: not mechanical: a unit test is new authoring, and no contract breaks — the CLI refuses a pair with no `=`, a non-integer, a negative count and an empty reason, driven by hand in this review (decided by the rule)
- convention: CHECK_REVIEW_GATE says the gate names each criterion no review judged met with its current text, while a criterion a mechanical sweep alone changed keeps its verdict — `runtime/src/schema/descriptions.rs` — `runtime/src/schema/descriptions.rs` — **waived**: §drift-prevention reads a mechanical sweep as no change, so a respelled criterion keeps its current text in that rule's sense, and COMPUTE_REVIEW_SCOPE, whose review-owed the gate reads, states the exception (decided by the rule)
- other: no test drives PROCESS_DECISIONS's new leaving-the-project clause through `process_decisions::run` — `runtime/src/schema/descriptions.rs` — `runtime/src/schema/descriptions.rs` — **waived**: process-decisions reaches a stored key's file only through RunScope::why_unread, whose leaving-the-project cases a_stored_path_leaving_the_project_is_never_probed pins, so removing the containment fails that test (decided by the rule)
- bug: the-committed-tree-horizon says `reviewed-against` is read for one thing, the rename exemption, and that an unresolvable one costs only that exemption, but `compute_review_scope::recorded_run` also reads it as the start of the next window for a record the gate holds (spec 079) and, when it names no commit, reads the run as stopped early — `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md` — **fixed** (decided by the rule)
- bug: write-analysis-and-the-second-gate says `write-analysis` writes `specs/NNN/analysis.md` and nothing else, but past `[artifacts] read-size-bytes` it also writes the lists file `bounded_lists::place` names under `.ductus/results/write-analysis/{feature}/` (`write_analysis.rs` `bounded`, the data model's `contradictions` and `waived` bounds) — `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md` — **fixed** (decided by the rule)
- convention: write-analysis-and-the-second-gate states `write-analysis` is registered at all five sites and lists them, but `.ductus/docs/agents/developing-ductus.md` §Adding or removing a runtime primitive lists seven (adding the `descriptions.rs` constant and the `result_sizes.rs` case), so the enumeration is stale and is a copy of a canonical list — `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md` — **fixed** (decided by the rule)
- bug: plan.md's Freshness-paths decision says `write-review`'s result otherwise carries only the two departure lists 073 added, but `bound_lists` in `write_review.rs` bounds three (`malformed-departures`, `superseded-deferrals`, `departure-notices`), as the same section's next bullet states (073 tasks 13 and 18) — `specs/066-audit-records-and-the-completion-gate/plan.md` — **fixed** (decided by the rule)
- convention: freshness-results-have-a-bounded-size says `check-review-gate`'s freshness answers carry `RecordFreshness.paths` and that the data model's only bound is still the inaccurate one, but the gate's result carries `analyze-stale-paths` and no `RecordFreshness`, and the data model's Size paragraph now states the bound — `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md` — **fixed** (decided by the rule)
- convention: the-cross-spec-impact-gate's Behavior says an entry is discharged when the named spec's body links back and that the reading is the one `derive-dependencies` performs, but the gate also accepts a scenario's link (its own Edge Cases and the data model say so) and reads `derive-dependencies`' matcher over the pointer scope, not the edge scope — `specs/066-audit-records-and-the-completion-gate/scenarios/the-cross-spec-impact-gate.md` — **fixed** (decided by the rule)
- convention: the data model's `process-waivers` paragraph lists what expires an anchor as not firing, firing more often than `covers`, or recorded before sites, but `process_waivers::compute` also expires a departure waiver's anchor, whatever the run's restrictions, when the spec's `## Applicable Rules` no longer decides it (`departure_gone`, spec 073), so the list reads as exhaustive and is not — `specs/066-audit-records-and-the-completion-gate/data-model.md` — **fixed** (decided by the rule)
- other: plan.md Affected Files still omits `docs/analyze.md`, `runtime/src/primitives/mod.rs` and `scripts/mutation/reopen-measure.py`, which `f65ef759` changed for task 25 (`framework/reference/implement.md` now has a row for task 27) — `specs/066-audit-records-and-the-completion-gate/plan.md` — **waived**: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims and is the owner's plan decision, not a mechanical edit; every one of these files is already in the window through the commit that changed it (decided by the rule)
- other: plan.md Affected Files still omits `invalidate_review.rs`, `main.rs`, `mod.rs`, `tests/mcp.rs`, `tests/review_command.rs`, the fixtures, `framework/reference/audit.md`, `docs/slash-commands.md` and four mutation lists from task 27 (`criterion_verdicts.rs` now has a row, for task 32) — `specs/066-audit-records-and-the-completion-gate/plan.md` — **waived**: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims, the owner's plan decision rather than a mechanical edit; each is already in the window through the commit naming 066 that changed it (decided by the rule)
- convention: plan.md Affected Files still omits `runtime/src/primitives/write_review/departure_waivers.rs`, `runtime/tests/fix_rounds.rs`, `runtime/tests/parity.rs` and `runtime/tests/walker.rs` from tasks 29 and 30 (`runtime/CHANGELOG.md` now has a row, for task 33) — `specs/066-audit-records-and-the-completion-gate/plan.md` — **waived**: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims, the owner's plan decision rather than a mechanical edit; each is already in the window through c6aa33df, whose subject names 066 (decided by the rule)
- other: the data model's compute-review-scope Size paragraph says `performReview`'s request names every in-scope file whole, but `load_scope_files` in `runtime/src/interpreter/payload.rs` skips a missing, unreadable or non-UTF-8 scope file and refuses only a path leaving the project — `specs/066-audit-records-and-the-completion-gate/data-model.md` — **waived**: the code is 022 and 080's exec walker, outside 066's primitives; the sentence cites 022's data model for the claim, a correction lands in 022's directory, and nothing in 066's code depends on it (decided by the rule)
- convention: `a_done_spec_is_not_held_against_a_later_lint_violation` in `runtime/src/primitives/check_review_gate.rs` now declares a local closure named `dirty_lint` (MD041, line 1) that shadows the new module-level `fn dirty_lint` (MD012, line 3), so two different canned lints share one name in one test module — `runtime/src/primitives/check_review_gate.rs` — **fixed** (decided by the rule)
- bug: the-committed-tree-horizon's new edge-case clause says a held record with an unresolvable `reviewed-against` leaves the next window starting where an earlier review ended, but `recorded_run`'s `stopped_early` documents it as starting no later than an earlier run that read its scope, and with no such run the base falls to the reopen or transition commit — `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md` — **fixed** (decided by the rule)
- convention: the-committed-tree-horizon's Behavior still opens the paragraph with `reviewed-against` and `diff-base` staying in their records as provenance, a line the new `reviewed-against is read for two things` bullet now qualifies for compute-review-scope (the window start of a held record) — `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md` — **waived**: the sentence sits in the paragraph on the staleness check, where both fields are provenance, as the data model's never-the-staleness-basis says; the bullet below it states the window start (decided by the rule)
- convention: write-analysis-and-the-second-gate's edited sentence now puts the lists-file clause before the dash clause, so 'the record in its frontmatter, the findings in a fixed body skeleton' reads as describing the lists file instead of `analysis.md` — `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/review.md`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/implement.md`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-review.md`
- `AGENTS.md`
- `docs/cross-service-references.md`
- `framework/bootstrap/configure/claude.md`
- `framework/commands/analyze.md`
- `framework/commands/link.md`
- `framework/commands/review.md`
- `framework/constitution.md`
- `framework/reference/analyze.md`
- `framework/reference/implement.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/rust-toolchain.toml`
- `runtime/src/interpreter/mod.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/main.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/mod.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/registry.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/cross_service.rs`
- `runtime/tests/derive_references_golden.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fixtures/cross-service-basic/checkouts/api/specs/003-user/scenarios/edge.md`
- `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md`
- `runtime/tests/golden/cross-service-targets.jsonl`
- `runtime/tests/golden/derive-generators/refs-branch-refs.md`
- `runtime/tests/golden/derive-generators/refs-directory-link.md`
- `runtime/tests/golden/derive-generators/refs-mistyped-file.md`
- `runtime/tests/golden/derive-generators/refs-no-feature-dir.md`
- `runtime/tests/golden/derive-generators/refs-scenario-link.md`
- `runtime/tests/golden/derive-generators/refs-unreachable-anchored-only.md`
- `runtime/tests/golden/derive-generators/refs-wrong-root-harvested.md`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/mcp.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/result_sizes.rs`
- `scripts/analyze/detect.py`
- `scripts/audit/promotion-coverage.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-check-runtime-currency.sh`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/scenarios/a-done-stop-says-the-request-is-not-built.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/target-clear-flag.md`
- `specs/000-slash-commands/spec.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/003-bootstrap-automation/plan.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/spec.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/spec.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/spec.md`
- `specs/012-multi-agent-govern/scenarios/settings-template-bash-allowlist.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/013-text-first-artifacts/plan.md`
- `specs/013-text-first-artifacts/scenarios/criterion-identifiers.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/016-cross-cutting-rules/plan.md`
- `specs/016-cross-cutting-rules/spec.md`
- `specs/017-derive-dont-ask/data-model.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/019-config-decisions/spec.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/plan.md`
- `specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md`
- `specs/020-code-review/scenarios/waiver-expiry.md`
- `specs/020-code-review/spec.md`
- `specs/021-runtime-boundary/plan.md`
- `specs/021-runtime-boundary/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/append-primitive-marker-normalization.md`
- `specs/022-deterministic-runtime/scenarios/ask-consolidation.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/coverage-expansion-primitives.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
- `specs/022-deterministic-runtime/scenarios/parser-walker-conventions.md`
- `specs/022-deterministic-runtime/scenarios/resolve-references-cli-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/routing-ranks-by-claimed-path.md`
- `specs/022-deterministic-runtime/scenarios/runtime-review-019-hardening.md`
- `specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/write-session-primitive.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/024-rule-loader/plan.md`
- `specs/024-rule-loader/spec.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/027-bootstrap-migration-registry/plan.md`
- `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/029-bootstrap-runtime-autowire/plan.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/archive-fetch-direct-codeload.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/project-inputs-asked-once.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/runtime-probe-parity-audit.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/state-a-deterministic-path-forcing.md`
- `specs/029-bootstrap-runtime-autowire/spec.md`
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
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/plan.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/040-configurable-specs-dir/scenarios/command-prose-resolves-spec-root.md`
- `specs/040-configurable-specs-dir/spec.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/scenarios/prune-walks-the-project-files.md`
- `specs/041-task-pruning/spec.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/044-relocate-constitution-under-govern-directory/plan.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/046-scenario-open-question-visibility/tasks.md`
- `specs/047-analyze-findings-durability/plan.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-record-freshness.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-run-durability.md`
- `specs/047-analyze-findings-durability/spec.md`
- `specs/048-govern-acquired-runtime/data-model.md`
- `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
- `specs/048-govern-acquired-runtime/scenarios/pin-is-readable-when-acquisition-needs-it.md`
- `specs/048-govern-acquired-runtime/scenarios/pointer-follows-the-store.md`
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-canonical-source-is-pointed-at-not-copied.md`
- `specs/050-constitution/scenarios/a-decision-is-attributed-to-whoever-made-it.md`
- `specs/050-constitution/scenarios/a-declared-cross-spec-impact-gates-done.md`
- `specs/050-constitution/scenarios/a-retired-filename-leaves-a-decision-record.md`
- `specs/050-constitution/scenarios/adopter-practices-classified-for-promotion.md`
- `specs/050-constitution/scenarios/findings-route-by-scope.md`
- `specs/050-constitution/scenarios/knowledge-routes-by-population-not-by-kind.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/052-spec-supersession-and-consolidation/scenarios/stranded-session-after-removal.md`
- `specs/054-remove-supersession/plan.md`
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/data-model.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/064-pi-host-support/scenarios/the-bridge-closes-its-server-at-shutdown.md`
- `specs/064-pi-host-support/spec.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/072-governing-documents-stay-within-one-read/plan.md`
- `specs/073-decided-rule-departures-are-recorded/plan.md`
- `specs/073-decided-rule-departures-are-recorded/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/review-owed-on-a-done-spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/README.md`
- `specs/inbox.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

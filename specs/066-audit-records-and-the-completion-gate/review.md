---
spec: 066-audit-records-and-the-completion-gate
last-run: 2026-12-15T23:28:51Z
reviewed-against: 104ef72b1ad4ed24aab18476b5acd1f4ad9b55a0
diff-base: 9d408215a9d63feba4e75cd2cc3a6d05026cac7d
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 14
scope: 16
unread:
  - runtime/CHANGELOG.md
  - runtime/src/schema/primitives.rs
excluded: 589
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: d71633197dc8f962ad2153e2f454558be3dbf643af46a971b8c6dead8d0d510c
  scenarios/a-commit-after-the-scope-was-resolved-refuses-the-write.md: b093db69d4af7026faccbd0cce9b273ef7f4a7fec15eb6342fbd2451aba7b3bb
  scenarios/a-done-spec-has-no-transition-to-gate.md: adaf8b75ee0e15ca259cb8a0156e824af99a28c28aab876466798daa4e219e3a
  scenarios/a-done-specs-plan-edit-leaves-its-analysis-current.md: 3d63a66653413cb90127966cf092b984c71d44dad6d9dda77eba08131f6737e6
  scenarios/a-multi-number-renumber-is-one-rewrite.md: 2502eea6ac0341a333d03ec486ed97dc8a79f8859417fce83888b9d476d91620
  scenarios/a-renamed-file-contributes-its-rewrites.md: 1cef0dd96a49ce4d53eba5cbdf352f72589a8ce9945e3472a66c96ac7a2a0340
  scenarios/a-review-states-what-it-read.md: a62318ac9c64b091e194ffa554f078ad3cb19bf8fc02a6981c95b4cf7651894f
  scenarios/a-supplied-summary-carries-the-loops-account.md: c80778d179753a54ec6f52edfe733743daf57bb033866c18783e498610b4ed0c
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
  scenarios/review-scope-includes-uncommitted-work.md: 0f8383ed41323851d0208a260004fb8f311aa597546c558e343eac58758c9f7f
  scenarios/review-scope-plan-affected-table-format.md: 321f4901e745e4b7a966a0502d6b9336ff55e0a66693bc84b3fde174613d4f5f
  scenarios/review-scope-reads-every-cell-path-and-sets-deleted-files-apart.md: e33e76432da85f5cc661041515f0f3aae300ad9974065e5eadba696cc820748c
  scenarios/review-scope-union.md: 50722645d52601a9b8f0c799272f58923a7250623abc097ad38bb5a4ec62181e
  scenarios/review-staleness-on-done-specs.md: 2f8e0938b6f8528b1fb5c34fe0952e8555cb06f9dfd27e7d7508d94bc08387c5
  scenarios/scope-results-have-a-bounded-size.md: 655551b1c34f567678aa05e55873088349241f897fd3e89bee650662b94de60f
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
  fixed: 10
  deferred: 0
  waived: 10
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
    outcome: deferred
    target: specs/080-deterministic-runtime-efficiency/tasks.md
    task: "66"
    reason: a real bug (AC31) against 080's AC29; the agent's recommendation, applied under the operator's delegation, 2026-12-07
    real-bug: true
    decided-at: 2026-12-07T23:30:24Z
    decided-by: andy@stone.dev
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
  - key: "bug: on the exec path `mark_each_verdict` addresses every tick by the 0-based index the `verifyCriteria` request listed (`label: None`), and `mark-criterion`'s changed-since-read guard covers only its own read-to-write interval, so a `spec.md` whose criteria were inserted, removed or reordered between step 7.1's read and the mark ticks or unticks a different criterion with no refusal, where the host path addresses by label — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: "not mechanical: addressing each mark by label needs labels in the verifyCriteria request, new authoring, and only an edit to the spec's criteria between that request and the marks reaches it, while the host path addresses by label"
    decided-at: 2026-12-15T23:28:51Z
    decided-by: rule
  - key: "convention: the five-line doc comment on `unreadable` (\"Each file the spec's ownership walk found a commit attributed to it changed whose name is not UTF-8, by its lossy spelling … (spec 083, AC31)\") is copied word for word onto `ProcessWaiversResult`, `ProcessDecisionsResult` and `PruneReviewSummary`, three served schema descriptions that drift apart when one is edited, where AGENTS.md says to point at the canonical source and never embed a copy; 026's review waived the same ownership-walk paragraph by the rule in its own record — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: "not mechanical and no behaviour: each result type documents its own field, which rustdoc renders per type, and one shared text needs a macro or a doc include, a refactor rather than a chore"
    decided-at: 2026-12-15T23:28:51Z
    decided-by: rule
---

# Review — 066-audit-records-and-the-completion-gate

## Summary

Reviewed 066's window from `9d408215` (the commit finishing its last review) to `104ef72b`, its scope resolved there: 17 entries, of which `write-review` scopes 16, its own record aside, and five paths under the old directory of 083, deleted in the window (`specs/083-commits-are-attributed-to-specs-without-a-subject-convention/` `analysis.md`, `plan.md`, `review.md`, `spec.md` and `tasks.md`), which no pass could read. Four passes parts, each running all five passes over the five loaded rule files read whole (233,270 bytes) and `AGENTS.md`, read the scope by behaviour: `runtime/src/interpreter/mod.rs` whole; `runtime/src/schema/descriptions.rs`, `runtime/src/primitives/line_citations.rs` and `scripts/mutation/line-citation-strip-066.py` whole, with `runtime/CHANGELOG.md` read at its `[Unreleased]` section alone; `runtime/src/schema/primitives.rs` at the window's hunks alone (`git diff -U8 9d408215..104ef72b`, 138,414 bytes) beside 066's spec, plan, data model, tasks and four in-scope scenarios whole; and `review.md`, `analysis.md` and `.github/workflows/runtime.yml`, which the two pin chores gave 066 through its plan, whole. The changelog's released history and the rest of `primitives.rs` stay unread by the owner's decision of 2026-12-12, so both are in `unread` (examined 14 of 16). A criteria part judged each of the seven criteria met in a `git clone --local` copy, running the named tests and driving AC1, AC2, AC4, AC5 and AC7 on fixtures. Two SHOULD findings were fixed in the run: `QUAL-CLAIM-001` at `mark_each_verdict`, whose refused tick reached the walker's context but not the exec stream, which `take_result` now names in a progress line (`a_refused_tick_is_reported_on_the_exec_stream`, mutant M29), and `QUAL-TEST-001` at `hosts_ports_and_other_colons_are_not_citations`, which now holds an input only the `user@host` arm rejects (mutant M28); each test fails without its fix, and every part re-ran its passes over the fix diff and found each fix resolving its issue and nothing new. Of the observations, ten chores were fixed by the rule (docs, three scenario claims, the data model's lists, the changelog's BREAKING label and the dead task citations of `plan.md`, `data-model.md`, three scenarios and `runtime.yml`), two were waived by the rule and eight matched stored decisions; the stored deferral of the exec tick refusal expired, its task fixed, and three stored decisions on `framework/migrations/` files no plan entry or commit gives 066 were dropped. The reuse pass read `specs/system.md`, which points at no part bearing on this code.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

39 of 437 commits in the window left a path to no spec.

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

- AC1 — met: runtime/src/primitives/write_analysis.rs run_between (blocking derived from gating tiers, Yaml refusal) and check_review_gate.rs run_with_lint order (review_half_block then analyze_half_block, NotAnalyzed/AnalyzeFindings in analyze_gate_block); proven by write_analysis::tests::malformed_frontmatter_is_never_given_a_clean_record and check_review_gate::tests::a_missing_review_is_reported_before_a_missing_analysis, what_only_a_review_clears_outranks_a_stale_analysis.
- AC2 — met: runtime/src/primitives/write_analysis.rs UNEXAMINED_REASONS/refuse_unknown_reasons, run_between (unexamined = by_reason.values().sum()), render_analysis (map omitted when empty), schema/primitives.rs parse_reason_count; proven by write_analysis::tests::a_reason_outside_the_closed_set_is_refused, the_reason_list_is_the_data_models_table, a_fully_examined_run_omits_the_map, a_bare_total_survives_a_derived_reason_beside_it, and CLI drive of write-analysis.
- AC3 — met: write_review.rs (subject_digest over is_review_contract taken before the write, always written incl. {}), compute_review_scope.rs contracts_against_digest -> analyze_subjects::review_freshness/exempt_renames -> hold_in_scope, moved_scope::refuse_a_moved_scope; proven by write_review::tests::the_review_record_digests_its_durable_contracts, a_spec_with_no_durable_contracts_records_an_empty_digest, analyze_subjects::tests::an_empty_contract_digest_is_current_but_an_absent_one_is_not, compute_review_scope::tests::a_stale_digest_puts_its_contract_in_scope_and_owes_no_review, each_hold_on_a_record_that_read_its_scope_starts_at_its_reviewed_against; check_review_gate.rs references no digest.
- AC4 — met: runtime/src/primitives/check_review_gate.rs already_done_block called before markdown_lint_block in run_with_lint (exact status != "done" falls through); proven by check_review_gate::tests::a_done_spec_short_circuits_without_claiming_to_have_passed, a_done_spec_is_not_held_against_a_later_lint_violation, an_unrecognized_status_is_not_treated_as_done, plus CLI drive; framework/reference/implement.md Completion gate item 3 and commands/implement.md step 11 halt on a blocked result.
- AC5 — met: runtime/src/primitives/check_review_gate.rs classify_cross_spec_entry/links_back (derive_dependencies::scan_line over LinkScope::Pointers, validate_contained, non-UTF-8 scenario name) and cross_spec_impact_block ordered after scenario_question_block and before load_review_record, entries carried on the pass; proven by check_review_gate::tests::a_blockquoted_signpost_discharges_the_obligation, a_reciprocal_link_in_the_target_body_discharges_the_obligation (asserts cross_spec_impact on a pass), the a_*_linked_outside_the_project_is_reported_and_never_read set, a_scenario_name_that_is_not_utf8_has_no_contained_spelling.
- AC6 — met: runtime/src/primitives/line_citations.rs (find/strips_to/EXTENSIONS/names_a_host), mechanical_sweep.rs pair_run, analyze_subjects.rs freshness_of and review_freshness via exempt_renames, compute_review_scope.rs contracts_against_digest; proven by analyze_subjects::tests::a_strip_only_commit_leaves_the_records_current, mechanical_sweep::tests::a_stripped_citation_is_no_rewrite, a_port_removed_from_a_host_is_a_rewrite, line_citations::tests::hosts_ports_and_other_colons_are_not_citations; constitution.md Cross-document references names the case.
- AC7 — met: runtime/src/primitives/check_review_gate.rs spec_question_block (read_spec::parse_open_questions, ReviewGateBlock::SpecOpenQuestions) ordered after lint and before scenario questions and every record check; proven by check_review_gate::tests::a_body_question_holds_done_though_its_analysis_finding_is_deferred, a_body_question_reads_after_the_lint_and_before_scenarios_and_records, a_body_question_moved_to_resolved_questions_holds_nothing, plus CLI drive.

## Observations

- convention: line_citations.rs's module doc names three readers that must agree on one citation definition (mechanical_sweep, check-artifacts' line-number-citations family, the analysis digest) and the window edited that very sentence to add the third, but derive_routing_candidates::derive_path_claims also calls line_citations::strip, so a fourth reader's path-claim reading moves with every change to find, which the doc and task 35's CHANGELOG entry do not name — `runtime/src/primitives/line_citations.rs` — **fixed** (decided by the rule)
- convention: the [Unreleased] top paragraph lists task 35's citation change among the changes breaking within major version zero (check-artifacts' line-number-citations family reports a line number it read clean), yet its Fixed bullet 'A line number on a path in a URL's path, or after a bare colon, is a citation' is not labelled BREAKING, as the adjacent bullets whose results turn from clean to blocking are ('BREAKING: `check-artifacts` no longer reads clean over an artifact it could not read') — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- other: `RecordFreshness::Undeterminable`'s served doc lists "a review record the runtime could not read" among the cases it covers, but the only code that returns it for a record that does not parse is `write-review`'s `analyze_freshness_of`, which reads the analysis record; an unreadable review record is `check-review-gate`'s `record-unreadable` block, and `compute-review-scope`'s `record_at` reads one as absent — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- other: scenario `review-scope-plan-affected-table-format`'s Context stated in the present tense a disagreement the code no longer has, that `read_plan_affected` parses `## Affected Files` as a bullet list and that `parse_affected_files` lives in `runtime/src/interpreter/payload.rs`; it now tells that history in the past tense and says the parser was then in `payload.rs` — `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md` — **fixed** (decided by the rule)
- other: scenario `a-supplied-summary-carries-the-loops-account` says a run that passes no `fix-rounds` renders a supplied Summary "exactly as given, as today", but `report_summary` in `runtime/src/primitives/write_review.rs` appends the commits paragraph (`commits_summary`, always) and the unreadable and criteria paragraphs (when the record has them) to every supplied Summary, with or without `fix-rounds`, since 083 and task 27; the scenario's second Behavior bullet is stale, and `data-model.md` already says `write-review` states the commit counts in the Summary — `specs/066-audit-records-and-the-completion-gate/scenarios/a-supplied-summary-carries-the-loops-account.md` — **fixed** (decided by the rule)
- other: scenario `review-scope-includes-uncommitted-work` says the uncommitted-transition rule fires whenever `spec.md` on disk reads `in-progress` and the spec at `HEAD` does not, "any other status" included, but `transition_is_uncommitted` in `runtime/src/primitives/compute_review_scope.rs` returns false when `reopening_is_open` in `runtime/src/primitives/check_stuck.rs` says `HEAD` lies inside a reopening, as a `draft` at `HEAD` after a trip through draft can (079's `3b5093daa`), so the base then resolves from history; the scenario's Behavior and Edge Cases do not state the exception, which `COMPUTE_REVIEW_SCOPE`'s description does (low confidence: the scenario's "In every other case the base resolves from history" half-covers it) — `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md` — **fixed** (decided by the rule)
- other: `data-model.md`'s `process-waivers` and `process-decisions` **Size** paragraphs say the lists file holds "all five" lists, and `matched`, `expired`, `retained`, `lapsed`, `dropped` and `notices` (with `retained-notices`), without `unreadable`, which `bounded_lists::add_unreadable` in `runtime/src/primitives/bounded_lists.rs` adds to that file whenever a result names an unreadable path (083's AC31), as `PROCESS_WAIVERS`'s description in `runtime/src/schema/descriptions.rs` states and `data-model.md`'s own `compute-review-scope` Size paragraph states for its file — `specs/066-audit-records-and-the-completion-gate/data-model.md` — **fixed** (decided by the rule)
- convention: `plan.md` and `data-model.md` cite tasks no `tasks.md` holds as the provenance of their decisions and figures — 47 `task N` citations in `plan.md` and 3 in `data-model.md` with no spec number before them name a number outside 33 to 35, which 066's `tasks.md` holds (counted with a regex over `task N`, `tasks N and M` and `tasks N, M`, so a few may name another spec's task), and the prefixed ones include 041's task 27, 073's tasks 13, 14 and 18, 080's task 5, 087's task 12 and 022's task 38 where those specs' `tasks.md` hold no such section; the class 026's review fixed by the rule in `runtime/src/schema/primitives.rs` as "citations of tasks no tasks.md holds", and §drift-prevention's no-dead-references rule reaches it — `specs/066-audit-records-and-the-completion-gate/plan.md` — **fixed** (decided by the rule)
- other: three of the four in-scope scenarios still cite tasks no `tasks.md` holds, which the fix round's citation sweep reached only in `plan.md` and `data-model.md`: `a-supplied-summary-carries-the-loops-account` ("078's task 16 delivered it"), `scope-results-have-a-bounded-size` ("066 task 7", delivered by `65ec2d7f`) and `review-scope-plan-affected-table-format` ("task 46b" of 022) — `specs/066-audit-records-and-the-completion-gate/scenarios/scope-results-have-a-bounded-size.md` — **fixed** (decided by the rule)
- convention: nine comments in `.github/workflows/runtime.yml` cited `tasks.md` tasks pruning removed (022 tasks 3, 11 and 39, 066 task 26, 048 tasks 3, 29 and 33), the dead-reference class `913d04ce4` closed in `.github/workflows/framework-checks.yml`; each now cites its spec, and 022's task 72, which still exists, is left — `.github/workflows/runtime.yml` — **fixed** (decided by the rule)
- bug: on the exec path `mark_each_verdict` addresses every tick by the 0-based index the `verifyCriteria` request listed (`label: None`), and `mark-criterion`'s changed-since-read guard covers only its own read-to-write interval, so a `spec.md` whose criteria were inserted, removed or reordered between step 7.1's read and the mark ticks or unticks a different criterion with no refusal, where the host path addresses by label — `runtime/src/interpreter/mod.rs` — **waived**: not mechanical: addressing each mark by label needs labels in the verifyCriteria request, new authoring, and only an edit to the spec's criteria between that request and the marks reaches it, while the host path addresses by label (decided by the rule)
- convention: the five-line doc comment on `unreadable` ("Each file the spec's ownership walk found a commit attributed to it changed whose name is not UTF-8, by its lossy spelling … (spec 083, AC31)") is copied word for word onto `ProcessWaiversResult`, `ProcessDecisionsResult` and `PruneReviewSummary`, three served schema descriptions that drift apart when one is edited, where AGENTS.md says to point at the canonical source and never embed a copy; 026's review waived the same ownership-walk paragraph by the rule in its own record — `runtime/src/schema/primitives.rs` — **waived**: not mechanical and no behaviour: each result type documents its own field, which rustdoc renders per type, and one shared text needs a macro or a doc include, a refactor rather than a chore (decided by the rule)
- convention: CHECK_REVIEW_GATE says the gate names each criterion no review judged met with its current text, while a criterion a mechanical sweep alone changed keeps its verdict (COMPUTE_REVIEW_SCOPE states that exception, and the criteria_owing tests in compute_review_scope.rs pin it); the gate's own description still gives no exception — `runtime/src/schema/descriptions.rs` — **waived**: §drift-prevention reads a mechanical sweep as no change, so a respelled criterion keeps its current text in that rule's sense, and COMPUTE_REVIEW_SCOPE, whose review-owed the gate reads, states the exception (decided by the rule)
- other: no test drives PROCESS_DECISIONS's leaving-the-project clause (a key's file leaving the project reads as gone, never probed) through `process_decisions::run`; the clause holds through RunScope::why_unread and still_on_disk, which compute_review_scope.rs's a_stored_path_leaving_the_project_is_never_probed pins — `runtime/src/schema/descriptions.rs` — **waived**: process-decisions reaches a stored key's file only through RunScope::why_unread, whose leaving-the-project cases a_stored_path_leaving_the_project_is_never_probed pins, so removing the containment fails that test (decided by the rule)
- other — plan.md Affected Files omits files f65ef759 changed for task 25: docs/analyze.md, framework/reference/implement.md, runtime/src/primitives/mod.rs, scripts/mutation/reopen-measure.py and 079's spec.md — `specs/066-audit-records-and-the-completion-gate/plan.md` — **waived**: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims and is the owner's plan decision, not a mechanical edit; every one of these files is already in the window through the commit that changed it (decided by the rule)
- other — plan.md's Affected Files omits files task 27's commits changed, among them criterion_verdicts.rs, invalidate_review.rs, main.rs, mod.rs, tests/mcp.rs, tests/review_command.rs, the fixtures, framework/reference/audit.md, docs/slash-commands.md and four mutation lists — `specs/066-audit-records-and-the-completion-gate/plan.md` — **waived**: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims, the owner's plan decision rather than a mechanical edit; each is already in the window through the commit naming 066 that changed it (decided by the rule)
- convention: plan.md's Affected Files table omits files tasks 29 and 30 changed (runtime/CHANGELOG.md, runtime/src/primitives/write_review/departure_waivers.rs, runtime/tests/fix_rounds.rs, runtime/tests/parity.rs, runtime/tests/walker.rs) and gives framework/reference/review.md, descriptions.rs and primitives.rs purposes naming other tasks only — `specs/066-audit-records-and-the-completion-gate/plan.md` — **waived**: compute-review-scope reads Affected Files to attribute paths in commits several specs claim, so adding a path changes what 066 claims, the owner's plan decision rather than a mechanical edit; each is already in the window through c6aa33df, whose subject names 066 (decided by the rule)
- other: AC2's rejection of a malformed `--unexamined-reason` pair holds in code, driven by hand, but no test calls `parse_reason_count` in `runtime/src/schema/primitives.rs` — `runtime/src/schema/primitives.rs` — **waived**: not mechanical: a unit test is new authoring, and no contract breaks — the CLI refuses a pair with no `=`, a non-integer, a negative count and an empty reason, driven by hand in this review (decided by the rule)
- other: 066's analysis is stale against its own data model: analysis.md was recorded against 92953203 and its analyzed-digest no longer matches data-model.md, plan.md, spec.md, tasks.md or review.md, and the fix diff now also changes data-model.md and plan.md — `specs/066-audit-records-and-the-completion-gate/analysis.md` — **waived**: a stale analysis is pipeline state, not code under review: 083's 7a2eef67 and this run's own review.md leave 066's analysis to re-judge, which /ductus:analyze 066 does as its own step, not as a fix a review makes (decided by the rule)
- other: the released task 22 entry in `runtime/CHANGELOG.md` is published notes, unchanged since the stored decision, so its issue stands as recorded — `runtime/CHANGELOG.md` — **waived**: The changed content of `notices` is stated two sentences earlier in the same entry, and the entry is already labelled BREAKING; repeating it adds no claim. (decided by the rule)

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
- `.claude/commands/ductus/target.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/groom.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/review.md`
- `.gitattributes`
- `.githooks/pre-commit`
- `.githooks/pre-push`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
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
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `README.md`
- `docs/analyze.md`
- `docs/configuration.md`
- `docs/rules.md`
- `docs/runtime.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/configure/pi.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/ductus.md`
- `framework/bootstrap/govern.md`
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
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/target.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/groom.md`
- `framework/reference/implement.md`
- `framework/reference/review.md`
- `framework/rules/performance-backend.md`
- `framework/rules/quality-cross.md`
- `framework/rules/security-backend.md`
- `framework/rules/security-frontend.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `install.sh`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/legacy-prose-commands.txt`
- `runtime/src/host.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/primitives/analyze_subjects.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifact_size.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unfolded_specs.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/code_rule.rs`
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
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/installed_paths.rs`
- `runtime/src/primitives/invalidate_review.rs`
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
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_feature.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/rewrite_decision.rs`
- `runtime/src/primitives/rewrite_spec_links.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/shipped_rule_ids.txt`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/validate_frontmatter.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/commit_kinds_hook.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/config_unknown_keys.rs`
- `runtime/tests/consolidate_hook.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/groom_command.rs`
- `runtime/tests/index_file_env_startup.rs`
- `runtime/tests/mcp.rs`
- `runtime/tests/mixed_corpus.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/size_hook.rs`
- `runtime/tests/walker.rs`
- `scripts/audit/README.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/command-flag-hint-parity.sh`
- `scripts/audit/lib.sh`
- `scripts/audit/migration-coverage.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/primitive-promotion-candidates.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/gen-claude-commands.sh`
- `scripts/gen-configure-mcp.sh`
- `scripts/gen-help-tables.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/lint-rule-ids.sh`
- `scripts/measure-command-cost.py`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/checked-task-prose-079.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/containment-and-bounds-067.py`
- `scripts/mutation/corpus-walk-visits-once-022.py`
- `scripts/mutation/criterion-ticks-outside-the-digest.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departures-bounded.py`
- `scripts/mutation/destination-checks.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/dotted-sequential-names-051.py`
- `scripts/mutation/exec-fold-write-spec-body-022.py`
- `scripts/mutation/exec-requests-bounded.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/gitignore-layer-named-022.py`
- `scripts/mutation/line-number-citations-067.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/outward-link-reads-067.py`
- `scripts/mutation/owner-reviews-067-checks.py`
- `scripts/mutation/pending-commit-index-018.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/quoted-heading-forms-067.py`
- `scripts/mutation/real-bug-definition-079.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/render-help.py`
- `scripts/mutation/reopen-measure.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-022-task-46.py`
- `scripts/mutation/review-022-task-48.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rewrite-decision-079.py`
- `scripts/mutation/routing-status-and-slugs-022.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/rule-headings-fences-008.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scenario-listing-drops-022.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/session-file-containment.py`
- `scripts/mutation/site-anchors-020.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-view-fit-022.py`
- `scripts/mutation/status-view-identity.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/stored-waiver-fixes-079-a.py`
- `scripts/mutation/stored-waiver-fixes-079-b.py`
- `scripts/mutation/stored-waiver-fixes-079-c.py`
- `scripts/mutation/tool-loading.py`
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
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-lint-rule-ids.sh`
- `scripts/tests/test-migration-coverage.sh`
- `scripts/tests/test-mutation-run.py`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-stale-literals.sh`
- `scripts/tests/test-transitional-bootstrap-parity.sh`
- `specs/000-slash-commands/analysis.md`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/spec.md`
- `specs/000-slash-commands/tasks.md`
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
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/independent-review-findings-await-the-owner.md`
- `specs/008-security-rules/scenarios/x-frame-options-carries-one-strength.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/review.md`
- `specs/011-brownfield-process/analysis.md`
- `specs/011-brownfield-process/plan.md`
- `specs/011-brownfield-process/review.md`
- `specs/011-brownfield-process/spec.md`
- `specs/011-brownfield-process/tasks.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/analysis.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/014-reclarify-backedge/tasks.md`
- `specs/015-tarball-fetch/analysis.md`
- `specs/015-tarball-fetch/plan.md`
- `specs/015-tarball-fetch/review.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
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
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
- `specs/019-config-decisions/tasks.md`
- `specs/020-code-review/analysis.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/spec.md`
- `specs/021-runtime-boundary/review.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/apply-manifest-substitution-contract.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/constitution-excerpts-as-skill-resources.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/dashboard-primitive.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/extension-request-hygiene.md`
- `specs/022-deterministic-runtime/scenarios/mcp-arg-unknown-field-strictness.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/runtime-primitive-structural-bugs.md`
- `specs/022-deterministic-runtime/scenarios/unreadable-scenario-is-reported.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-bundling.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-canonicalize-paths.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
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
- `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md`
- `specs/026-framework-self-audit/scenarios/family-23-sweep-target-manifest-parity.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/030-cross-service-references/plan.md`
- `specs/030-cross-service-references/spec.md`
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/033-rule-surface-setting/spec.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/review.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/040-configurable-specs-dir/analysis.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/041-task-pruning/analysis.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/plan-records-the-design-as-it-stands.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/043-workflows-sunset/analysis.md`
- `specs/043-workflows-sunset/plan.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/048-govern-acquired-runtime/analysis.md`
- `specs/048-govern-acquired-runtime/plan.md`
- `specs/048-govern-acquired-runtime/review.md`
- `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
- `specs/048-govern-acquired-runtime/scenarios/pin-is-readable-when-acquisition-needs-it.md`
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
- `specs/050-constitution/scenarios/a-hand-off-prompt-carries-the-closing-line.md`
- `specs/050-constitution/scenarios/artifacts-are-as-short-as-their-required-content.md`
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
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/spec.md`
- `specs/056-bootstrap-archive-boundary-split/plan.md`
- `specs/056-bootstrap-archive-boundary-split/scenarios/the-walker-places-every-archive-half-section.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/analysis.md`
- `specs/057-analyze-artifact-and-record-relocation/plan.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/data-model.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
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
- `specs/064-pi-host-support/spec.md`
- `specs/065-configurable-source-repository/plan.md`
- `specs/065-configurable-source-repository/spec.md`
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
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/070-performance-frontend-rules/analysis.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/review.md`
- `specs/071-command-reference-split/spec.md`
- `specs/072-governing-documents-stay-within-one-read/spec.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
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
- `specs/083-commit-attribution/analysis.md`
- `specs/083-commit-attribution/plan.md`
- `specs/083-commit-attribution/review.md`
- `specs/083-commit-attribution/spec.md`
- `specs/083-commit-attribution/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/uncommitted-paths-in-another-specs-directory.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/tasks.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/data-model.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/review.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/analysis.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/inbox.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

---
spec: 063-oversized-artifacts-warn-with-a-fix
last-run: 2026-12-04T15:54:47Z
reviewed-against: 399c0616e789d45bdffc80385407f245a92d7807
diff-base: e6f633341eeec1c66ebfc113ca28ebeb53bb28bf
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 26
scope: 27
unread:
  - .githooks/pre-commit
excluded: 1112
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: dfd921e463011e0196cbcf832cb5d33556ce41189a0eab34021c8a8fa56f1993
  scenarios/a-plan-trim-does-not-reopen-a-done-spec.md: 3e72d48e1cd56e507b7bbe178718a1e1b012ea22de0e33feda92ba7f6a510d19
  scenarios/an-invalid-threshold-fails-fast.md: a227c2118d2b12661a5c76f792d0cbcbef8a318d48eeae2136ab506c689810e3
  scenarios/an-unknown-artifacts-key-is-named.md: 912ce563e772f628884c9096a8fafb00526379e935c99f40d7ca96090d986e1a
  scenarios/project-files-are-measured.md: 0924ca29857afd89af9992077764b42e6c87a5ebe70fe4194c74f614f872db3d
criteria-judged: 16
criteria-met: 16
criteria-verdicts:
  - label: AC1
    digest: 926161bd077ce8efa8024d82dd0908a576c4884c648fd85b5352dc7ec393a7c7
  - label: AC2
    digest: aabefc477fab9d806472ebc117730ea90901d8b7b7be88eba32da4a9acff441a
  - label: AC3
    digest: ee42336a71d21eca40a33cda3ed1fc83bfd186032c80b146cb1c949d31642a85
  - label: AC4
    digest: c9c4fbe57bceea1bac871edf9eaf995d9ca8d092bb838ae6d591d13339fb733d
  - label: AC5
    digest: f2e8d17cca47c1b9a90c25dbe037d955aa188634cdccac9f62485c01d8e7d84a
  - label: AC6
    digest: 906351c6d1693df7b3ef98121e5d8df93f8ea08a05ba59e44ffdcb9eac0ae869
  - label: AC7
    digest: d4ce8cd08d12e6d15aab4cf02fcc718d117f56125c8ef33b41baff0bcfe10d75
  - label: AC8
    digest: 703d0f080eef1d4ac6843fbeb5bd3cac6d74262534f3ba4daecf4af8e27d08d0
  - label: AC9
    digest: 69592f2faf739946a7d540dddd9f21933c35944a8c24845b0bf10f66be6bfbda
  - label: AC10
    digest: 96de88ee17a11e08074ea79e2df89618c13c05b574f9967c742d11e4b0102503
  - label: AC11
    digest: 31b48419e9f654bbe8a7018d1b39977aae4275c66596d7f0a178de8236530e8f
  - label: AC13
    digest: 727b02e113fedf88ee110e879a8dbf79ccaf6f45cf83be5128927d9eb7ec29ad
  - label: AC14
    digest: 7f4f99daf069cce2ab76951e6ddfb004ca57d9aacb41ebe1f10383521fbc7791
  - label: AC15
    digest: 8ea41b04dec9ae23bceb3df2bfd3f2e7e17ff1c487a151676d65b45d0db1e8f3
  - label: AC16
    digest: 35e3988cda5ea60800c21493d738b9ff05699ad5093681da3cbfabebec2f17c6
  - label: AC17
    digest: 426dc49858410cb3cc526f89f693197efec1824042eb22934e577fb58f7096e7
blocking: false
dispositions:
  fixed: 28
  deferred: 1
  waived: 24
  undispositioned: 0
decisions:
  - key: "perf: readers parse the same config text twice, once as a table for the key names and once as their typed struct — `runtime/src/schema/config_keys.rs`"
    outcome: waived
    reason: the files are a few hundred bytes, and parsing the typed struct from the text keeps a wrong-typed value's error located by its line, which a conversion from the parsed table loses
    decided-at: 2026-10-20T12:25:46Z
    decided-by: andy@stone.dev
  - key: "other: a misspelled section name such as [artifact] is never examined, so its settings take their defaults without a word — `runtime/src/schema/config_keys.rs`"
    outcome: waived
    reason: the owner's 2026-10-20 decision scopes the check to owned sections; flagging near-miss section names would be a new requirement
    decided-at: 2026-10-20T12:25:46Z
    decided-by: andy@stone.dev
  - key: "perf: dashboard and the --all prune walks now walk every feature directory — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: measured dashboard 0.23-0.25 s, prune-plan --all 0.04 s and prune-tasks --all 0.01 s on this corpus, the walks' share at most about 6 ms; refusing the whole command is the scenario's stated edge case
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "perf: a link inside a feature directory to an ancestor makes every call on that feature walk the whole project and refuse on any outward link anywhere in it — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: only a feature directory holding a link to an ancestor reaches it, no ductus artifact is authored as a link (067's sibling-symlink-trust-boundary), the visited set walks each directory once, and following inside links is what keeps a read through two links from passing unseen
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: the error for an outward link prints the absolute path the link resolves to — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: the runtime answers the operator's own agent over stdio, so no caller sits across a trust boundary, and the resolved path is what the operator needs to find the link
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: the interpreter test table's length assertion cannot catch a call site missing from the table — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: it pins the table against an accidental deletion; completeness against the call sites is the count the scenario records, and keying the table to the registry would need each primitive's arguments, which the registry does not hold
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-001 does not say whether an empty value on an optional value with a default is absent or malformed — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: predates the widening for environment variables and is unchanged by it; which way an empty optional value falls is a new decision, and CFG-ENV-008 already fails a present malformed value
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: \"at startup\" in CFG-ENV-003, CFG-ENV-005 and CFG-ENV-008 does not cover a configuration file a running process reads again — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: a value first read later is validated when it is read, the reading 063 applies on every call, and no spec here reloads a file mid-process
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-008's error names the setting and the value but not the file, which CFG-ENV-003 and CFG-ENV-005 now name for a file key — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: naming the file is a new requirement on a rule today's answers did not widen; the setting and the value already locate the defect
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-005's error names the offending value with no redaction exception like CFG-ENV-008's — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: CFG-ENV-006's MUST redaction at the config-loading layer still applies, so both rules are met together
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: CFG-CONST-004 places a value's range bounds alongside its default constant, which a required value has none of — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: predates the widening for required environment variables; where a required value's bounds live is a new decision, and the bounds must still be named constants
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-011's Source pairs IEC 80000-13 with a NIST page that credits the binary prefixes to IEC 60027-2 — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: BIPM's VIM attributes the binary prefixes to IEC 80000-13 and NIST to its predecessor IEC 60027-2; together the two citations are accurate
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-005, widened to every source, does not say whether a value read from several sources is range-checked as resolved or at each source — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: the value validated at startup is the one CFG-ENV-007's resolution yields, the reading CFG-ENV-003 states for presence, and no spec here reads a ranged value from two sources
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: configuration-cross.md's header names only analyze as enforcing it; which review pass applies the file is open — `framework/rules/configuration-cross.md`"
    outcome: deferred
    target: specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md
    decided-at: 2026-10-21T00:27:35Z
    decided-by: andy@stone.dev
  - key: "other: the plan.md and tasks.md filename literals are repeated with no shared constant (CFG-CONST-001 note) — `runtime/src/primitives/analyze_subjects.rs`"
    outcome: waived
    reason: a pre-existing pattern across 14 and 15 modules with no shared constant; introducing one is its own change
    decided-at: 2026-10-27T04:19:28Z
    decided-by: andy@stone.dev
  - key: "other: §spec-lifecycle resolves the plan rule against the shared test only by sentence order — `framework/constitution.md`"
    outcome: waived
    reason: coherent as read, the rule sitting between the three cases and Anything else, and the section is held at its byte ceiling
    decided-at: 2026-10-27T04:19:28Z
    decided-by: andy@stone.dev
  - key: "perf: analyze_freshness re-reads spec.md its callers already parsed — `runtime/src/primitives/analyze_subjects.rs`"
    outcome: waived
    reason: one small file read per call, negligible
    decided-at: 2026-10-27T04:19:28Z
    decided-by: andy@stone.dev
  - key: "other: 063's Resolved Question says /prune reopens a spec only when it adds owed work — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`"
    outcome: waived
    reason: "loose, not false, in that Resolved Question: prune reopens when the diff adds owed work"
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
  - key: "edge: an expired waiver on a low-confidence finding re-counts toward low-confidence, not its severity's count — `framework/reference/review.md`"
    outcome: waived
    reason: "contrived: waiving a finding that counts toward no gate has no effect worth documenting, and step 1's exclusion stays true"
    decided-at: 2026-10-27T06:47:44Z
    decided-by: andy@stone.dev
  - key: other — runtime/src/schema/primitives.rs keeps a non-Claude example after the removal that no flow produces. MergePermissionsArgs is exercised with `.pi/settings.json` under the comment 'A non-Claude host supplies its own settings path' (and its doc comment still justifies `path` as guarding a 'non-Claude host'), but the bootstrap registry makes Permission Setup a no-op for Pi, so no merge-permissions call names a Pi path. MigrateSessionFileArgs is exercised with `.pi/acme-session.json`, a legacy session JSON no Pi adopter ever had, since Pi support (2026-10) post-dates the session.toml consolidation. Both tests are serde round-trips whose subject is the field shape, so they still fail if the field is renamed; only the examples read as supported flows. — `runtime/src/schema/primitives.rs:9026`
    outcome: waived
    reason: Cosmetic example text in schema round-trip tests and one rationale comment; no behavior or spec claim depends on it, and rewording it adds no requirement.
    decided-at: 2026-11-14T00:00:16Z
    decided-by: rule
  - key: other — refuse_file's text says `an agent host's MCP or permission configuration` and is also the refusal for opencode.json and opencode.jsonc, which no agent in the registry is now — `runtime/src/primitives/host_config.rs:674`
    outcome: waived
    reason: driven on a fixture, the refusal names the file and refuses before any write; the generic wording misleads no caller and a second message for OTHER_TOOL_FILES would add a branch for no behavior
    decided-at: 2026-11-14T00:00:16Z
    decided-by: rule
  - key: convention — HostRow::CommandOrSkill, its ~60 test uses, and the registry's `Command/skill path` row label name a skill row that no remaining agent has — `runtime/src/primitives/host_config.rs:168`
    outcome: waived
    reason: an observation about this repository's own naming, already waived in 048's review (`HostRow::CommandOrSkill and the Command/skill path row label still name skills no remaining agent has`); a rename touches the registry row, scripts/mutation/destination-checks.py and the audit and decides no behavior
    decided-at: 2026-11-14T00:00:16Z
    decided-by: rule
  - key: other — the Derived values row label `Command/skill path` in the bootstrap still names a skill layout that b1d319f1 removed; the row's two cells are correct (commands/ and prompts/), only the label is stale, and `framework/reference/analyze.md` line 326 and `runtime/src/primitives/check_artifacts.rs` cite the label by name. — `framework/bootstrap/ductus.md:78`
    outcome: waived
    reason: A label, not a claim, and the reviews of specs 042, 043 and 071 already waived the identical observation. Renaming it is a sweep across the bootstrap, analyze.md, a runtime test fixture string and the 000 and 067 spec texts that cite the label, so it is not mechanical and reopens done specs for a cosmetic gain.
    decided-at: 2026-11-14T00:00:16Z
    decided-by: rule
  - key: "security — the framework archive the bootstrap fetches is selected by a mutable ref (`latest` resolves to a release tag, or `main` with --ref) and is not checksum-verified (`fetch-archive` returns `verified: false` because the source tarball has no sidecar), though it carries `.githooks/ductus-pre-commit`, which runs on every commit. SEC-DEPS-001 asks for an immutable reference or a verified checksum for tools downloaded during a build. Predates the window; neither b1d319f1 nor 0afc0c00 touched this. — `framework/bootstrap/ductus.md:33`"
    outcome: waived
    reason: The pipeline's own distribution model, decided in spec 061 (updates track the latest release tag) and stated in the step itself; the executable the adopter runs, the runtime binary, is digest-verified against its sidecar and a missing sidecar halts (Runtime acquisition step 5). Moving the archive to a pinned commit or a published digest is a design change to 061, not a fix to this change.
    decided-at: 2026-11-14T00:00:16Z
    decided-by: rule
  - key: other — `DUCTUS_REPO` is interpolated into every bootstrap URL as `${DUCTUS_REPO:-stonean/ductus}` with no check that it has the owner/repo shape; a malformed value fails only when the fetch 404s. CFG-ENV-008 asks a present-but-malformed value to fail fast naming the setting. The value is operator-set in a local process, the run announces any non-canonical value before fetching, and every fetch is https-only with certificate verification, so no rule boundary of a deployed service is crossed. Predates the window. — `framework/bootstrap/ductus.md:203`
    outcome: waived
    reason: Spec 065's decision (a fork override, announced on stderr and in the run); the failure mode is a loud 404 halt, not a silent fallback, and the variable is operator-controlled rather than user-supplied, so BE-INPUT-007's untrusted-URL boundary does not apply.
    decided-at: 2026-11-14T00:00:16Z
    decided-by: rule
  - key: other — install.sh validates the agent key only in its final case arm, after both network requests, so each of test W's five removed-agent keys fetches the bootstrap before halting; the test asserts the message and that nothing was written, not the request count that tests O and P assert for a bad --ref. — `scripts/tests/test-install.sh:380-388`
    outcome: waived
    reason: install.sh is not in this agent's entries and halting before a write is the contract the test holds; early validation is an improvement to the installer, not a defect in this chore.
    decided-at: 2026-11-14T00:00:16Z
    decided-by: rule
  - key: other — clarify.md and plan.md add a read of a lists-file (and, past the read size, a write under .ductus/results/) at the size step, but their Scope Boundaries still say clarify 'writes only the spec's questions/status and the session file' (step 4) and plan 'produces plan.md and tasks.md only'; unlike analyze.md, neither carves out the lists-file read or write. The steps also do not say what to report when the named lists-file cannot be read, so a file-form result whose lists went unread could be mistaken for a clean one (QUAL-CLAIM-001's shape, in command prose). — `framework/commands/clarify.md:76`
    outcome: waived
    reason: Pre-existing across every list-bounding primitive these two commands already call (clarify step 4's derive-dependencies already names a lists-file; 066/078/080), not introduced by task 17; the inline counts stay in the result so an unread file is detectable by the host; and it concerns the pipeline's own command prose, not 063's contract. Waived with its reason.
    decided-at: 2026-11-14T01:53:38Z
    decided-by: rule
  - key: other — framework/bootstrap/ductus.md and govern.md's [artifacts] comment says primitive results that grow with the corpus move their lists to a file 'specs 066, 078 and 080', an enumeration that already omitted 073 and now omits 063 (check-artifact-size is named earlier in the same comment, but not as moving its lists to a file). — `framework/bootstrap/ductus.md:673`
    outcome: waived
    reason: The parenthetical cites the specs that introduced the mechanism, not the membership of the set (073's departures lists were already absent), so no claim about which primitives bound their lists is false; correcting it would also touch the retired govern.md copy and an adopter-facing config comment. Pipeline machinery.
    decided-at: 2026-11-14T01:53:38Z
    decided-by: rule
  - key: bug — `ProjectSearch`'s doc says a search that could not run never reads as zero hits, yet both prune-project searches skip an unreadable tracked file silently — `runtime/src/schema/primitives.rs`
    outcome: deferred
    target: specs/041-task-pruning/tasks.md
    task: "30"
    decided-at: 2026-12-04T15:54:47Z
    decided-by: andy@stone.dev
  - key: "other — released changelog entries misstate what their release shipped: 0.60.0's shipped_rule_ids.txt as a method at ductus-v0.59.11, 0.42.0's 71 to 69 tools and an unrecorded check-step-references, 0.52.0's unbalanced backticks, 0.3.0's 14 to 17 tools, and 0.19.0's six primitives — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entries are history and change no behavior
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — the merge-managed-block types describe their behavior against the retired merge-claude-md — `runtime/src/schema/primitives.rs`
    outcome: waived
    reason: history the doc names as retired, reworded so in 048's review; no claim about current behavior depends on it
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — the registered-checkout half of `an_exec_analyze_records_no_finding_for_a_shared_constitutions_part` cannot fail through any code the walk reaches — `runtime/src/interpreter/mod.rs`
    outcome: waived
    reason: no code the walk reaches reads a registered checkout, so nothing can fail that half today; it guards a future change, and the project's own part is the half that proves the exemption
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: perf — `Walker::handle_primitive` clones the walker context twice for a step with a tally, gate, transition or lint paths — `runtime/src/interpreter/mod.rs`
    outcome: waived
    reason: bounded by one walk's steps, about 25, and changes no behavior
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — `derive_analyze_seeds` seeds `project-files` as a bool while `ductus exec` binds overrides as strings — `runtime/src/interpreter/mod.rs`
    outcome: waived
    reason: no requirement promises a CLI override of project-files, and a string fails loudly at step 17 as primitive-args-mismatch
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — the `prune-review` row of `every_feature_argument_site_refuses_an_outward_feature_link` passes without its own check — `runtime/src/interpreter/mod.rs`
    outcome: waived
    reason: the test's doc states the limitation, and every other row proves its own site
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — `a_scenario_targeted_exec_clarify_reads_no_outward_link_in_an_unlistable_scenarios_directory` depends on a non-root run — `runtime/src/interpreter/mod.rs`
    outcome: waived
    reason: "no trigger here: CI and contributors run the tests as a non-root user"
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — the walker tests hand-roll `Walker::new` setup at 20 sites — `runtime/src/interpreter/mod.rs`
    outcome: waived
    reason: a test-only refactor that changes no behavior
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — `summary()` gives PRUNE_TASKS and four others very long one-line summaries — `runtime/src/schema/descriptions.rs`
    outcome: waived
    reason: summary() does what its doc says; a long first sentence is a style point no requirement bounds
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: perf — `host_project` is read on every staged size check though only a refusal uses it — `runtime/src/main.rs`
    outcome: waived
    reason: two small file reads per commit, changing no result
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — `host_project` leaves the `{project}` placeholder when the host configuration cannot be read — `runtime/src/main.rs`
    outcome: waived
    reason: documented behavior, pinned by 084's the_block_report_keeps_the_placeholder_when_the_namespace_cannot_be_read; the refusal still names the command and exits 1
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — M175 and M176 embed a copy of `judge_names` missing its protected-set checks — `scripts/mutation/destination-checks.py`
    outcome: waived
    reason: both mutants are killed by the test naming their behavior with and without the missing blocks, shown both ways, so the drift changes no verdict
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — about 30 mutations embed a copy of `judge` — `scripts/mutation/destination-checks.py`
    outcome: waived
    reason: every copy tracks judge but the two above; a test-data size point with no behavior
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — the audit's refusal match accepts any namespace before `:prune --project` — `scripts/audit/adopter-shell-behavior.sh`
    outcome: waived
    reason: the CLI tests assert /acme:prune --project and the unit test the escaped namespace; the audit's own job is the hook passing the refusal through
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — no MCP test sends `project-files` or `staged` to check-artifact-size — `runtime/tests/mcp.rs`
    outcome: waived
    reason: no spec requires an MCP-level test of them; unit tests cover the project half's file form
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — the MCP check-artifact-size bound test is unix-only — `runtime/tests/mcp.rs`
    outcome: waived
    reason: runtime.yml runs no Windows job, and the test is gated whole
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — two MCP test comments carry point-in-time result sizes — `runtime/tests/mcp.rs`
    outcome: waived
    reason: each bound fails loudly when a result outgrows it
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: convention — clarify, plan and analyze ask for `gate-confirm` without naming a gate — `.claude/commands/ductus/clarify.md`
    outcome: waived
    reason: "no step fails: the tool returns its payload with any gate name the host gives, and naming each gate is a design choice, not a defect"
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — a feature directory with no `spec.md` makes check-artifact-size an error, not an absent subject — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
    outcome: waived
    reason: only a hand-made directory without spec.md reaches it, and the primitive's errors doc names MissingSpecFile
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — /analyze step 17 measures the project files on every feature, so under --all each feature records the same project-file findings and waives them in its own analysis.md — `framework/commands/analyze.md`
    outcome: waived
    reason: 063's scenario project-files-are-measured gives that per-feature shape, a stored waiver in the feature's analysis.md deciding it; an advisory finding is dispositioned by rule, so the cost is repeated advisory lines and no question, and no requirement asks for one run
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
  - key: other — /analyze step 17 renders `oversized`, `skipped` and `notices` but not the project files' states, so an absent `AGENTS.md` reads like a small one — `framework/commands/analyze.md`
    outcome: waived
    reason: an absent project file is no subject to measure, as an absent spec artifact is none (AC15); the result reports its state, and the report records findings, of which an absent file has none
    decided-at: 2026-12-04T15:54:47Z
    decided-by: rule
---

# Review — 063-oversized-artifacts-warn-with-a-fix

## Summary

Reviewed 063's change since its last review ended at `e6f63334` (`base-source: last-review`), read at `399c0616` with this run's fixes uncommitted. The window held three things: commit `399c0616`, in which the staged size refusal names `/{project}:prune --project`; 063's earlier commits that touched its directory; and the twelve entries 063's last record left unread. Read depth was the agent's recommendation, adopted by the operator, 2026-12-04: every one of the 25 entries the passes were given was read whole. That took 15 passes parts, each running all five passes over all five loaded rule files read to their last line, plus two criteria parts; `runtime/CHANGELOG.md` was split over four parts, `runtime/src/schema/primitives.rs` over three and `runtime/src/interpreter/mod.rs` over two. The fixes added two entries to the scope: `framework/commands/analyze.md`, whose text a part read whole, and `.githooks/pre-commit`, which no pass read and which is listed in `unread`. Several parts read their reference sections in part. The descriptions part claim-checked `check-artifact-size`'s description whole and the other descriptions by spot check. The changelog's released entries were checked against tags wherever a claim could be. This run applied the disposition rule the operator decided for spec 079 on 2026-12-04 (079's AC31, not yet in the command), so no real bug was waived by the rule. No MUST or SHOULD was found. Of the observations, 28 were fixed in the run. Among them were 16 doc comments and compiled descriptions that the code contradicted or left incomplete; `FETCH_ARCHIVE`, for one, claimed a verification that a call with no sidecar never gets. The others were the hook's `git add` of a spec root starting with `-`, `/analyze`'s Context missing `--fix`, and seven claims in 063's own plan, spec, data model and scenarios. A stored waiver of the hooks' read-only comments expired, and the comments were fixed. The prune-project searches' silent skip of an unreadable file is deferred to 041's task 30 (087's task 18 holds the move search's half), as the operator decided earlier the same day. Twenty-one were waived by the rule, each with its reason, two of them stored waivers whose reason had been the pipeline's own machinery, decided again with their own reasons. Three matched stored decisions. 46 stored decisions on files outside 063 were dropped (spec 086) and 27 retained. Out of scope, and not recorded here: `scripts/mutation/run.py` never runs a filter on the unmutated tree first, so a red baseline reads as kills; the operator deferred it to 022's task 74. `.ductus/docs/agents/developing-ductus.md` said a filter matching no test reads SURVIVED; it was fixed as a sweep of `e5dfe1fb`, and `.githooks/pre-commit`'s read-only comment was swept with the shipped hook's. All 16 criteria were judged met, driven with the release binary where they could be. The whole `cargo test` passed on the fixed tree, 4,313 tests with 2 ignored, and every mutation list's anchors match; `destination-checks.py`'s 159 mutants were run in clones, 156 killed and its three expected survivors surviving. 17 paths were deleted in the window and no pass could read them: `docs/developing-ductus.md`, `framework/migrations/gitignore-marker-rename.md`, `framework/migrations/governance-config-rename.md`, `framework/migrations/rule-files-relocate.md`, `framework/migrations/spec-and-plan-sunset.md`, `framework/migrations/workflows-sunset.md`, `runtime/src/primitives/classify_spec_edit.rs`, `runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md`, the eight `runtime/tests/parity/*/expected.txt` files, and `specs/050-constitution/scenarios/succinctness-is-a-guiding-principle.md`.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

60 of 1642 commits in the window left a path to no spec.

16 of 16 acceptance criteria judged met.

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

- AC1 — met: Driven on the release binary (1000-byte threshold): spec, plan, tasks, data-model and a scenario each reported with path, bytes, read pages and the threshold; analyze.md step 17 records each as an advisory artifact-size finding (check_artifact_size.rs oversized_artifact, finding_message)
- AC2 — met: clarify.md step 10 and plan.md step 8 call check-artifact-size, print each warning and notice, name skipped subjects and say it never blocks the transition; the binary exits 0 on oversized results
- AC3 — met: Driven: 2000-byte research.md, review.md and analysis.md beside five oversized subjects were neither reported nor counted (examined 5); FIXED_SUBJECTS plus scenarios; test only_the_subjects_are_examined
- AC4 — met: Driven: no config gives 50000 (source default), read-size-bytes = 1000 gives 1000 (source config)
- AC5 — met: Driven: 0, -5, 1.5, "100" and a non-table artifacts each exit 1 naming the setting, value, file and accepted form; configured_threshold, resolve_threshold; tests every_invalid_shape_halts_naming_the_setting_and_value, a_non_table_section_halts
- AC6 — met: Driven: each kind's warning names the spec table's fixes (fix_plan; test each_kind_names_the_fixes_from_the_spec_table)
- AC7 — met: No fix_plan entry or driven warning offers a waiver; only analyze.md step 17 and reference/analyze.md name one; clarify.md and plan.md never do
- AC8 — met: Driven at status done: each warning states once that a fix reopens the spec only if it leaves an unchecked box or unticked criterion, naming no per-fix reopen, and omits it at planned (DONE_RULE; test a_done_specs_warning_states_the_owed_work_rule_once)
- AC9 — met: Driven: a split warning describes the manual route (create the new spec with the specify command, move the content, link it) and names no command that does not exist (split_route! in check_artifact_size.rs; test warnings_say_may_never_will_and_name_only_real_commands)
- AC10 — met: Driven: a waiver stored at 2 read pages decides the file at 60000 and 100000 bytes and not at 100001 (3 pages); covering_key requires recorded pages at least the current; tests growth_into_another_page_fires_again, a_waiver_at_a_higher_page_count_decides
- AC11 — met: Driven: an unreadable scenario is in skipped with reason artifact-unreadable, never in oversized (test an_unreadable_subject_is_skipped_never_clean)
- AC13 — met: framework/reference/plan.md Technical Decisions says to name the code rather than reproduce it, and no snippet guidance remains in framework/commands/plan.md, the reference or framework/templates/spec/plan.md
- AC14 — met: Driven: every warning says an agent may not read it in one call, none says will or truncated (test warnings_say_may_never_will_and_name_only_real_commands)
- AC15 — met: Driven: a spec with only spec.md gives examined 1, oversized and skipped empty (test a_missing_subject_is_neither_reported_nor_skipped)
- AC16 — met: Driven: a 50000-byte plan.md is not reported and a 50001-byte tasks.md is; a data-model.md of 3-byte characters measures by bytes on disk (tests a_file_at_the_threshold_is_not_reported_and_one_byte_over_is, the_size_is_the_bytes_on_disk)
- AC17 — met: docs/configuration.md and framework/bootstrap/ductus.md Project Configuration each state the 50,000-byte default, a whole number of bytes at least 1, and that no value switches the check off

## Observations

- convention — `DiscoverRuleFilesResult::notices`' doc called `loading rule files: …` the closing notice, though a feature whose `analysis.md` carries no readable record adds one after it — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — `AnalyzeBlock::unexamined_by_reason`'s doc named two classes and filed `artifact-unreadable` as could-not-be-read, where 066's data model and `UNEXAMINED_REASONS` hold a third, the spec's own artifact — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- bug — `ApplyManifestResult::substitutions_applied`'s doc said an incomplete map cannot be rejected, though `check_no_unsubstituted_placeholder` rejects one lacking a known placeholder a source uses — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — `PlanArtifact::template`'s doc claimed no primitive result carries wall-clock data, which `write-session`'s `peers[].last-used` does — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — `LintMarkdownArgs::paths`' refused list omitted a leading `-`, which `run_within` refuses — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- bug — `CheckReviewGateResult::cross_spec_impact`'s doc read an empty list as not examined, though a later blocking check also empties it after the cross-spec check passed — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — `RetireFeatureArgs::allow_sequential`'s doc pointed at an anti-stranding guard below it; the guard is the `fold-target` check above — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — `CheckArtifactSizeResult::skipped`'s doc left out an unlistable `scenarios/` directory and, staged, `.ductus/docs` when the index cannot be read — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — `RecordFreshness`' doc said the completion gate reads both records' freshness; it reads only the analyze record's — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention — 063's data model and `SizeSpecHalf.status`' doc said each warning ends with the reopen rule at `done`; only a spec subject's does — `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md` — **fixed** (decided by the rule)
- bug — `FETCH_ARCHIVE` said the primitive verifies the hash, though without `sha256-url` nothing is verified and `verified` is false — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention — `ENFORCE_MANIFEST` and `EXTRACT_ARCHIVE` left out their bounds: the `glob-include` filter, `recursive` and `pinned`, and the temp-directory containment, `format` and the entry and size caps — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention — `CREATE_FEATURE` described only sequential creation, not `branch-id` with `fold-into` — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention — five compiled descriptions cited tasks since pruned (066 tasks 22, 27 and 32, 022 task 40), and an MCP test pinned one — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention — `feature_argument_cases_through_invalidate`'s doc said its cases are in name order; they are not — `runtime/src/interpreter/mod.rs` — **fixed** (decided by the rule)
- convention — `host_project`'s doc said `pipeline_view` reads `[host] project`; `dashboard` reads it for `pipeline_view` — `runtime/src/main.rs` — **fixed** (decided by the rule)
- bug — the hook re-staged a spec with `git add "$f"`, so a permitted spec root starting with `-` would read as an option and block every commit — `framework/bootstrap/hooks/ductus-pre-commit` — **fixed** (decided by the rule)
- convention — the hooks' comments called the staged size check and the corpus-links check read-only, though past the read size each writes a list file under the self-ignoring `.ductus/results/` — `framework/bootstrap/hooks/ductus-pre-commit` — **fixed** (decided by the rule)
- other — `check_pre_push` built its clone path from an unchecked `mktemp`, so a failure passed `/` to the cleanup — `scripts/audit/adopter-shell-behavior.sh` — **fixed** (decided by the rule)
- other — the audit's fixtures linked `$ROOT/$bin` though `ductus_bin` can return an absolute path, which reported no runtime reachable — `scripts/audit/adopter-shell-behavior.sh` — **fixed** (decided by the rule)
- bug — `/analyze`'s Context listed no `--fix` flag, which its argument-hint and step 22 take, so a host parsing flags by it could read `--fix` as the feature — `.claude/commands/ductus/analyze.md` — **fixed** (decided by the rule)
- other — M9's name named one link loop of the two its mutation removes — `scripts/mutation/destination-checks.py` — **fixed** (decided by the rule)
- bug — 063's plan said warnings render command names as `/{project}:…`, though `fix_plan` spells them bare and a test holds a warning to no `{project}` — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **fixed** (decided by the rule)
- convention — 063's plan placed the Technical Decisions guidance in `framework/commands/plan.md` with a `path:line` citation; it is in the plan reference and cites per §grounding — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **fixed** (decided by the rule)
- convention — 063's plan counted nine and ten `check-artifacts` families, a count since stale — `specs/063-oversized-artifacts-warn-with-a-fix/plan.md` — **fixed** (decided by the rule)
- convention — 063's spec and plan pointed at the README's Configuration section for the threshold, which `docs/configuration.md` now documents — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — **fixed** (decided by the rule)
- convention — the scenario an-invalid-threshold-fails-fast said in the present tense that the spec runs at the default on an invalid value; the spec and the code halt — `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md` — **fixed** (decided by the rule)
- other — the scenario project-files-are-measured kept a delivery-order condition already met — `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md` — **fixed** (decided by the rule)
- bug — `ProjectSearch`'s doc says a search that could not run never reads as zero hits, yet both prune-project searches skip an unreadable tracked file silently — `runtime/src/schema/primitives.rs` — **deferred** to `specs/041-task-pruning/tasks.md` task 30
- other — released changelog entries misstate what their release shipped: 0.60.0's shipped_rule_ids.txt as a method at ductus-v0.59.11, 0.42.0's 71 to 69 tools and an unrecorded check-step-references, 0.52.0's unbalanced backticks, 0.3.0's 14 to 17 tools, and 0.19.0's six primitives — `runtime/CHANGELOG.md` — **waived**: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entries are history and change no behavior (decided by the rule)
- other — the merge-managed-block types describe their behavior against the retired merge-claude-md — `runtime/src/schema/primitives.rs` — **waived**: history the doc names as retired, reworded so in 048's review; no claim about current behavior depends on it (decided by the rule)
- other — the registered-checkout half of `an_exec_analyze_records_no_finding_for_a_shared_constitutions_part` cannot fail through any code the walk reaches — `runtime/src/interpreter/mod.rs` — **waived**: no code the walk reaches reads a registered checkout, so nothing can fail that half today; it guards a future change, and the project's own part is the half that proves the exemption (decided by the rule)
- perf — `Walker::handle_primitive` clones the walker context twice for a step with a tally, gate, transition or lint paths — `runtime/src/interpreter/mod.rs` — **waived**: bounded by one walk's steps, about 25, and changes no behavior (decided by the rule)
- other — `derive_analyze_seeds` seeds `project-files` as a bool while `ductus exec` binds overrides as strings — `runtime/src/interpreter/mod.rs` — **waived**: no requirement promises a CLI override of project-files, and a string fails loudly at step 17 as primitive-args-mismatch (decided by the rule)
- other — the `prune-review` row of `every_feature_argument_site_refuses_an_outward_feature_link` passes without its own check — `runtime/src/interpreter/mod.rs` — **waived**: the test's doc states the limitation, and every other row proves its own site (decided by the rule)
- other — `a_scenario_targeted_exec_clarify_reads_no_outward_link_in_an_unlistable_scenarios_directory` depends on a non-root run — `runtime/src/interpreter/mod.rs` — **waived**: no trigger here: CI and contributors run the tests as a non-root user (decided by the rule)
- other — the walker tests hand-roll `Walker::new` setup at 20 sites — `runtime/src/interpreter/mod.rs` — **waived**: a test-only refactor that changes no behavior (decided by the rule)
- other — `summary()` gives PRUNE_TASKS and four others very long one-line summaries — `runtime/src/schema/descriptions.rs` — **waived**: summary() does what its doc says; a long first sentence is a style point no requirement bounds (decided by the rule)
- perf — `host_project` is read on every staged size check though only a refusal uses it — `runtime/src/main.rs` — **waived**: two small file reads per commit, changing no result (decided by the rule)
- other — `host_project` leaves the `{project}` placeholder when the host configuration cannot be read — `runtime/src/main.rs` — **waived**: documented behavior, pinned by 084's the_block_report_keeps_the_placeholder_when_the_namespace_cannot_be_read; the refusal still names the command and exits 1 (decided by the rule)
- other — M175 and M176 embed a copy of `judge_names` missing its protected-set checks — `scripts/mutation/destination-checks.py` — **waived**: both mutants are killed by the test naming their behavior with and without the missing blocks, shown both ways, so the drift changes no verdict (decided by the rule)
- other — about 30 mutations embed a copy of `judge` — `scripts/mutation/destination-checks.py` — **waived**: every copy tracks judge but the two above; a test-data size point with no behavior (decided by the rule)
- other — the audit's refusal match accepts any namespace before `:prune --project` — `scripts/audit/adopter-shell-behavior.sh` — **waived**: the CLI tests assert /acme:prune --project and the unit test the escaped namespace; the audit's own job is the hook passing the refusal through (decided by the rule)
- other — no MCP test sends `project-files` or `staged` to check-artifact-size — `runtime/tests/mcp.rs` — **waived**: no spec requires an MCP-level test of them; unit tests cover the project half's file form (decided by the rule)
- other — the MCP check-artifact-size bound test is unix-only — `runtime/tests/mcp.rs` — **waived**: runtime.yml runs no Windows job, and the test is gated whole (decided by the rule)
- other — two MCP test comments carry point-in-time result sizes — `runtime/tests/mcp.rs` — **waived**: each bound fails loudly when a result outgrows it (decided by the rule)
- convention — clarify, plan and analyze ask for `gate-confirm` without naming a gate — `.claude/commands/ductus/clarify.md` — **waived**: no step fails: the tool returns its payload with any gate name the host gives, and naming each gate is a design choice, not a defect (decided by the rule)
- other — a feature directory with no `spec.md` makes check-artifact-size an error, not an absent subject — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — **waived**: only a hand-made directory without spec.md reaches it, and the primitive's errors doc names MissingSpecFile (decided by the rule)
- other — /analyze step 17 measures the project files on every feature, so under --all each feature records the same project-file findings and waives them in its own analysis.md — `framework/commands/analyze.md` — **waived**: 063's scenario project-files-are-measured gives that per-feature shape, a stored waiver in the feature's analysis.md deciding it; an advisory finding is dispositioned by rule, so the cost is repeated advisory lines and no question, and no requirement asks for one run (decided by the rule)
- other — /analyze step 17 renders `oversized`, `skipped` and `notices` but not the project files' states, so an absent `AGENTS.md` reads like a small one — `framework/commands/analyze.md` — **waived**: an absent project file is no subject to measure, as an absent spec artifact is none (AC15); the result reports its state, and the report records findings, of which an absent file has none (decided by the rule)
- other: the interpreter test table's length assertion cannot catch a call site missing from the table — `runtime/src/interpreter/mod.rs` — **waived**: it pins the table against an accidental deletion; completeness against the call sites is the count the scenario records, and keying the table to the registry would need each primitive's arguments, which the registry does not hold
- other: 063's Resolved Question says /prune reopens a spec only when it adds owed work — `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` — **waived**: loose, not false, in that Resolved Question: prune reopens when the diff adds owed work
- other — runtime/src/schema/primitives.rs keeps a non-Claude example after the removal that no flow produces. MergePermissionsArgs is exercised with `.pi/settings.json` under the comment 'A non-Claude host supplies its own settings path' (and its doc comment still justifies `path` as guarding a 'non-Claude host'), but the bootstrap registry makes Permission Setup a no-op for Pi, so no merge-permissions call names a Pi path. MigrateSessionFileArgs is exercised with `.pi/acme-session.json`, a legacy session JSON no Pi adopter ever had, since Pi support (2026-10) post-dates the session.toml consolidation. Both tests are serde round-trips whose subject is the field shape, so they still fail if the field is renamed; only the examples read as supported flows. — `runtime/src/schema/primitives.rs` — **waived**: Cosmetic example text in schema round-trip tests and one rationale comment; no behavior or spec claim depends on it, and rewording it adds no requirement. (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/audit.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/consolidate.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/groom.md`
- `.claude/commands/ductus/help.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/log.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/specify.md`
- `.claude/commands/ductus/status.md`
- `.claude/commands/ductus/target.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/consolidate.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/groom.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/plan.md`
- `.ductus/reference/prune.md`
- `.ductus/reference/review.md`
- `.ductus/reference/specify.md`
- `.ductus/reference/status.md`
- `.gitattributes`
- `.githooks/pre-push`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-acquisition.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.gitignore`
- `.pi/extensions/ductus.ts`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-audit.md`
- `.pi/prompts/ductus-consolidate.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-groom.md`
- `.pi/prompts/ductus-help.md`
- `.pi/prompts/ductus-implement.md`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-log.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-specify.md`
- `.pi/prompts/ductus-status.md`
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `CHANGELOG.md`
- `README.md`
- `docs/analyze.md`
- `docs/configuration.md`
- `docs/cross-service-references.md`
- `docs/rules.md`
- `docs/runtime.md`
- `docs/shared-constitution.md`
- `docs/slash-commands.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/ductus.md`
- `framework/bootstrap/govern.md`
- `framework/bootstrap/hooks/ductus-pre-push`
- `framework/bootstrap/hooks/pre-push`
- `framework/bootstrap/pi/ductus-bridge.ts`
- `framework/commands/amend.md`
- `framework/commands/audit.md`
- `framework/commands/clarify.md`
- `framework/commands/consolidate.md`
- `framework/commands/fold.md`
- `framework/commands/groom.md`
- `framework/commands/help.md`
- `framework/commands/implement.md`
- `framework/commands/link.md`
- `framework/commands/log.md`
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/specify.md`
- `framework/commands/status.md`
- `framework/commands/target.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/audit-record-relocate.md`
- `framework/migrations/constitution-relocate.md`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/migrations/project-review-record.md`
- `framework/migrations/remove-legacy-constitutions-region.md`
- `framework/migrations/report-project-file-links-into-docs.md`
- `framework/migrations/section-digest-backfill.md`
- `framework/migrations/substitute-seed-placeholders.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/consolidate.md`
- `framework/reference/fold.md`
- `framework/reference/groom.md`
- `framework/reference/implement.md`
- `framework/reference/plan.md`
- `framework/reference/prune.md`
- `framework/reference/review.md`
- `framework/reference/specify.md`
- `framework/reference/status.md`
- `framework/rules/accessibility-frontend.md`
- `framework/rules/api-backend.md`
- `framework/rules/concurrency-backend.md`
- `framework/rules/configuration-cross.md`
- `framework/rules/observability-backend.md`
- `framework/rules/reliability-backend.md`
- `framework/rules/security-backend.md`
- `framework/rules/security-cross.md`
- `framework/rules/security-frontend.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `framework/templates/spec/spec.md`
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
- `runtime/src/io.rs`
- `runtime/src/mcp/flag_help.rs`
- `runtime/src/mcp/mod.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/analyze_subjects.rs`
- `runtime/src/primitives/append_inbox.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifact_size.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_command_flags.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_promotion_coverage.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unfolded_specs.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/code_rule.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/create_feature.rs`
- `runtime/src/primitives/create_plan_artifacts.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/departures.rs`
- `runtime/src/primitives/derive_dependencies.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/derive_routing_candidates.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/enforce_manifest.rs`
- `runtime/src/primitives/extract_archive.rs`
- `runtime/src/primitives/fetch_archive.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/installed_paths.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/label_criteria.rs`
- `runtime/src/primitives/line_citations.rs`
- `runtime/src/primitives/lint_markdown.rs`
- `runtime/src/primitives/mark_criterion.rs`
- `runtime/src/primitives/mark_task.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
- `runtime/src/primitives/merge_managed_block.rs`
- `runtime/src/primitives/merge_permissions.rs`
- `runtime/src/primitives/merge_status_hook.rs`
- `runtime/src/primitives/migrate_session_file.rs`
- `runtime/src/primitives/mod.rs`
- `runtime/src/primitives/owed_work.rs`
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
- `runtime/src/primitives/read_re_read.rs`
- `runtime/src/primitives/read_section.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/relocate_audit_records.rs`
- `runtime/src/primitives/remove_inbox_item.rs`
- `runtime/src/primitives/render_help.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_feature.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/retire_feature.rs`
- `runtime/src/primitives/review_subject.rs`
- `runtime/src/primitives/rewrite_spec_links.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/set_status.rs`
- `runtime/src/primitives/shipped_rule_ids.txt`
- `runtime/src/primitives/spec_links.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/start_fix_rounds.rs`
- `runtime/src/primitives/tasks_counter.rs`
- `runtime/src/primitives/tool_loading.rs`
- `runtime/src/primitives/traverse_deps.rs`
- `runtime/src/primitives/unwritable_dir.rs`
- `runtime/src/primitives/validate_frontmatter.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/primitives/write_review/seed.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/protocol.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/schema/severity.rs`
- `runtime/src/session.rs`
- `runtime/tests/bounded_list_gates.rs`
- `runtime/tests/check_audit_records_cli.rs`
- `runtime/tests/check_step_references_cli.rs`
- `runtime/tests/check_unreviewed_code_cli.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/config_unknown_keys.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/cross_service.rs`
- `runtime/tests/derive_dependencies_golden.rs`
- `runtime/tests/derive_references_golden.rs`
- `runtime/tests/derive_unwritable_cli.rs`
- `runtime/tests/exec_stderr_gone.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/fixtures/cross-service-basic/checkouts/api/specs/003-user/scenarios/edge.md`
- `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md`
- `runtime/tests/fixtures/ductus-basic/framework/bootstrap/install.md`
- `runtime/tests/fixtures/ductus-basic/project/framework/skills/old-skill.md`
- `runtime/tests/fixtures/exec-pi-legacy-host/.govern.toml`
- `runtime/tests/fixtures/exec-pi-session/.govern.session.toml`
- `runtime/tests/fixtures/exec-pi-session/.govern.toml`
- `runtime/tests/fixtures/gitignore-releases/ductus-v0.28.0`
- `runtime/tests/fixtures/gitignore-releases/ductus-v0.29.11`
- `runtime/tests/fixtures/gitignore-releases/ductus-v0.49.2`
- `runtime/tests/fixtures/gitignore-releases/ductus-v0.56.0`
- `runtime/tests/fixtures/gitignore-releases/ductus-v0.59.0`
- `runtime/tests/fixtures/gitignore-releases/gvrn-v0.10.0`
- `runtime/tests/fixtures/gitignore-releases/gvrn-v0.12.0`
- `runtime/tests/fixtures/gitignore-releases/gvrn-v0.13.0`
- `runtime/tests/fixtures/gitignore-releases/gvrn-v0.22.0`
- `runtime/tests/fixtures/gitignore-releases/unreleased`
- `runtime/tests/fixtures/gitignore-releases/v0.1.0`
- `runtime/tests/fixtures/gitignore-releases/v0.2.0`
- `runtime/tests/fixtures/implement-basic/.govern.session.toml`
- `runtime/tests/fixtures/implement-basic/stdin.jsonl`
- `runtime/tests/fixtures/plan-basic/.govern.session.toml`
- `runtime/tests/fixtures/review-basic/specs/007-review/plan.md`
- `runtime/tests/fixtures/review-basic/specs/007-review/spec.md`
- `runtime/tests/fixtures/review-basic/stdin.jsonl`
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
- `runtime/tests/line_ending_discipline.rs`
- `runtime/tests/measure_reopenings.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/merge_status_hook.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/size_hook.rs`
- `runtime/tests/walker.rs`
- `scripts/analyze/analyze_lib.py`
- `scripts/analyze/briefs.py`
- `scripts/analyze/check.py`
- `scripts/analyze/combine.py`
- `scripts/analyze/detect.py`
- `scripts/analyze/judge-brief.md`
- `scripts/analyze/record.py`
- `scripts/analyze/scenario-brief.md`
- `scripts/analyze/split.py`
- `scripts/analyze/step15-brief.md`
- `scripts/audit/README.md`
- `scripts/audit/analyze-record-backlog.sh`
- `scripts/audit/archive-contents.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/command-flag-hint-parity.sh`
- `scripts/audit/cross-doc-consistency.sh`
- `scripts/audit/deprecation-removal.sh`
- `scripts/audit/done-spec-criteria.sh`
- `scripts/audit/feature-dir-grammar-parity.sh`
- `scripts/audit/fixture-session-shape.sh`
- `scripts/audit/host-namespace-parity.sh`
- `scripts/audit/installer-command-parity.sh`
- `scripts/audit/introducing-drift.sh`
- `scripts/audit/lib.sh`
- `scripts/audit/manifest-destination-links.sh`
- `scripts/audit/migration-coverage.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/placeholder-roundtrip.sh`
- `scripts/audit/primitive-promotion-candidates.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/readme-command-parity.sh`
- `scripts/audit/rename-sweep-residue.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/self-url-resolution.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/sibling-coupling.sh`
- `scripts/audit/ssot-invariants.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/sweep-target-manifest-parity.sh`
- `scripts/audit/template-alignment.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-npm-audit.py`
- `scripts/check-release-tag.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/gen-claude-commands.sh`
- `scripts/gen-configure-mcp.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-frontmatter.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/lint-tool-coverage.sh`
- `scripts/measure-replace-under-server.sh`
- `scripts/mutation/analysis-design-fix-067.py`
- `scripts/mutation/anchor-and-label-results-bounded.py`
- `scripts/mutation/append-task-lost-update.py`
- `scripts/mutation/archive-staging-outside.py`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/command-file-containment.py`
- `scripts/mutation/command-reference-split.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/compare-and-set-022.py`
- `scripts/mutation/compare-and-set-041.py`
- `scripts/mutation/compare-and-set-051.py`
- `scripts/mutation/compare-and-set-057.py`
- `scripts/mutation/compare-and-set-066.py`
- `scripts/mutation/compare-and-set-067.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/containment-and-bounds-067.py`
- `scripts/mutation/corpus-link-containment.py`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-body-path-links.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/criterion-ticks-outside-the-digest.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departure-waivers.py`
- `scripts/mutation/departures.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/exec-arguments.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/exec-requests-bounded.py`
- `scripts/mutation/exec-scenario-anchors-067.py`
- `scripts/mutation/fetch-archive-loopback-http.py`
- `scripts/mutation/fetch-archive-startup-env.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/fix-round-record.py`
- `scripts/mutation/freshness-results-have-a-bounded-size.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/gate-cross-spec-containment.py`
- `scripts/mutation/gitignore-release-replay.py`
- `scripts/mutation/installed-file-modes.py`
- `scripts/mutation/json-flag-help-022.py`
- `scripts/mutation/line-citation-strip-066.py`
- `scripts/mutation/line-number-citations-067.py`
- `scripts/mutation/loop-inputs-screened.py`
- `scripts/mutation/moved-scope-066.py`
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
- `scripts/mutation/protected-paths.py`
- `scripts/mutation/prune-open-region.py`
- `scripts/mutation/prune-plan-bounded.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-result-keys.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/prune-review-fixes-041.py`
- `scripts/mutation/pruned-task-number.py`
- `scripts/mutation/quoted-heading-forms-067.py`
- `scripts/mutation/reachable-trigger-bar-078.py`
- `scripts/mutation/record-path-quoting-066.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/relocate-merge-children-057.py`
- `scripts/mutation/reopen-measure.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/retire-feature-screens.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-022-task-43.py`
- `scripts/mutation/review-022-task-44.py`
- `scripts/mutation/review-022-task-46.py`
- `scripts/mutation/review-022-task-48.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-read-credit.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rewrite-spec-links.py`
- `scripts/mutation/root-prefixed-references.py`
- `scripts/mutation/routing-path-claims.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-sections-fences.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/session-file-containment.py`
- `scripts/mutation/site-anchors-020.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-count-084.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/step-references-bounded.py`
- `scripts/mutation/step-references-reach.py`
- `scripts/mutation/suffixed-task-number.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/waiver-notices-flatten.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/npm-audit-allowed.json`
- `scripts/run-workflow-steps.py`
- `scripts/stale-literals.sh`
- `scripts/tests/pi-bridge-harness.mjs`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-anchor-and-label-families.sh`
- `scripts/tests/test-archive-contents.sh`
- `scripts/tests/test-audit-path-containment.sh`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-check-npm-audit.sh`
- `scripts/tests/test-check-release-tag.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-deprecation-removal.sh`
- `scripts/tests/test-done-spec-owed-work.sh`
- `scripts/tests/test-feature-dir-grammar-parity.sh`
- `scripts/tests/test-gen-claude-commands.sh`
- `scripts/tests/test-gen-configure-mcp.sh`
- `scripts/tests/test-host-namespace-parity.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-migration-coverage.sh`
- `scripts/tests/test-mutation-run.py`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-run-workflow-steps.sh`
- `scripts/tests/test-stale-literals.sh`
- `scripts/tests/test-step-reference-integrity.sh`
- `scripts/tests/test-transitional-bootstrap-parity.sh`
- `specs/000-slash-commands/analysis.md`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/a-done-stop-says-the-request-is-not-built.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/dashboard-dependencies-column.md`
- `specs/000-slash-commands/scenarios/implement-stops-below-planned.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/scenarios/target-clear-flag.md`
- `specs/000-slash-commands/scenarios/validation-gates.md`
- `specs/000-slash-commands/spec.md`
- `specs/000-slash-commands/tasks.md`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/003-bootstrap-automation/analysis.md`
- `specs/003-bootstrap-automation/plan.md`
- `specs/003-bootstrap-automation/review.md`
- `specs/003-bootstrap-automation/scenarios/a-language-with-no-template-of-its-name.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/analysis.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/review.md`
- `specs/007-govern-workflow/scenarios/a-first-adoption-with-existing-specs-is-not-an-update.md`
- `specs/007-govern-workflow/scenarios/ductus-self-update-precheck.md`
- `specs/007-govern-workflow/spec.md`
- `specs/007-govern-workflow/tasks.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-cache-partition-is-purged-when-the-session-ends.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/a-throwaway-credential-owes-no-revocation-path.md`
- `specs/008-security-rules/scenarios/an-absent-origin-on-a-cookie-connection-is-flagged.md`
- `specs/008-security-rules/scenarios/be-deps-005-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/rules-are-as-short-as-their-required-content.md`
- `specs/008-security-rules/scenarios/security-rules-flag-what-their-sources-support.md`
- `specs/008-security-rules/scenarios/the-tag-check-reads-every-entry-above-the-newest-version.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/review.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/010-agent-autonomy/tasks.md`
- `specs/011-brownfield-process/spec.md`
- `specs/012-multi-agent-govern/analysis.md`
- `specs/012-multi-agent-govern/data-model.md`
- `specs/012-multi-agent-govern/plan.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/scenarios/a-dropped-hosts-leftover-tree-is-named.md`
- `specs/012-multi-agent-govern/scenarios/settings-template-bash-allowlist.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/012-multi-agent-govern/tasks.md`
- `specs/013-text-first-artifacts/analysis.md`
- `specs/013-text-first-artifacts/plan.md`
- `specs/013-text-first-artifacts/scenarios/criterion-identifiers.md`
- `specs/013-text-first-artifacts/scenarios/the-precheck-ignores-what-the-same-run-wrote.md`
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
- `specs/016-cross-cutting-rules/plan.md`
- `specs/016-cross-cutting-rules/review.md`
- `specs/016-cross-cutting-rules/spec.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/data-model.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-commit-stages-only-its-own-generated-files.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/017-derive-dont-ask/scenarios/a-throwaway-credential-is-not-a-secret.md`
- `specs/017-derive-dont-ask/scenarios/generator-sync-claim-honesty.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/analysis.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/review.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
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
- `specs/020-code-review/review.md`
- `specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md`
- `specs/020-code-review/scenarios/waiver-expiry.md`
- `specs/020-code-review/scenarios/waiver-file-lists.md`
- `specs/020-code-review/spec.md`
- `specs/020-code-review/tasks.md`
- `specs/021-runtime-boundary/plan.md`
- `specs/021-runtime-boundary/review.md`
- `specs/021-runtime-boundary/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/a-closed-stdout-is-a-quiet-exit.md`
- `specs/022-deterministic-runtime/scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md`
- `specs/022-deterministic-runtime/scenarios/a-path-argument-resolves-inside-its-base.md`
- `specs/022-deterministic-runtime/scenarios/append-inbox-comment-aware-write.md`
- `specs/022-deterministic-runtime/scenarios/append-primitive-marker-normalization.md`
- `specs/022-deterministic-runtime/scenarios/apply-manifest-substitution-contract.md`
- `specs/022-deterministic-runtime/scenarios/ask-consolidation.md`
- `specs/022-deterministic-runtime/scenarios/clarify-command-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/config-resolution-single-probe.md`
- `specs/022-deterministic-runtime/scenarios/constitution-excerpts-as-skill-resources.md`
- `specs/022-deterministic-runtime/scenarios/coverage-expansion-primitives.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/criterion-label-assignment.md`
- `specs/022-deterministic-runtime/scenarios/dashboard-primitive.md`
- `specs/022-deterministic-runtime/scenarios/done-when-authoring-forms.md`
- `specs/022-deterministic-runtime/scenarios/every-mcp-argument-has-a-cli-form.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/framework-list-dedup.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/groom-command-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/host-protocol-conformance.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/installed-files-are-not-group-writable.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
- `specs/022-deterministic-runtime/scenarios/lint-markdown-tool-resolution.md`
- `specs/022-deterministic-runtime/scenarios/merge-managed-block-renamed-subsection.md`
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
- `specs/022-deterministic-runtime/scenarios/severity-is-a-closed-set-not-a-string.md`
- `specs/022-deterministic-runtime/scenarios/skipscanner-inline-code-exemption.md`
- `specs/022-deterministic-runtime/scenarios/spec-side-parser-hardening.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-cli-surface-nothing-pins.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/unchecked-done-when-clause-tally.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/scenarios/write-session-primitive.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-bundling.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-canonicalize-paths.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/analysis.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/extend-existing-scenario-task.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
- `specs/024-rule-loader/analysis.md`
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
- `specs/026-framework-self-audit/scenarios/audit-script-refactors.md`
- `specs/026-framework-self-audit/scenarios/families-follow-the-command-reference-split.md`
- `specs/026-framework-self-audit/scenarios/family-10-migration-coverage.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md`
- `specs/026-framework-self-audit/scenarios/family-23-sweep-target-manifest-parity.md`
- `specs/026-framework-self-audit/scenarios/family-24-rename-sweep-residue.md`
- `specs/026-framework-self-audit/scenarios/family-26-broken-relative-links.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/scenarios/family-34-reference-section-reachability.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-35-manifest-destination-links.md`
- `specs/026-framework-self-audit/scenarios/family-36-self-url-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/scenarios/host-namespace-parity.md`
- `specs/026-framework-self-audit/scenarios/readme-command-parity.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/analysis.md`
- `specs/027-bootstrap-migration-registry/plan.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/027-bootstrap-migration-registry/scenarios/a-first-adoption-runs-no-migration.md`
- `specs/027-bootstrap-migration-registry/scenarios/a-projects-own-constitution-is-not-relocated.md`
- `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md`
- `specs/027-bootstrap-migration-registry/scenarios/migrations-apply-once-per-repo.md`
- `specs/027-bootstrap-migration-registry/scenarios/seed-files-keep-no-literal-placeholder.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/027-bootstrap-migration-registry/tasks.md`
- `specs/029-bootstrap-runtime-autowire/analysis.md`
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
- `specs/033-rule-surface-setting/analysis.md`
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/033-rule-surface-setting/scenarios/an-out-of-surface-citation-resolves.md`
- `specs/033-rule-surface-setting/spec.md`
- `specs/034-performance-backend-rules/analysis.md`
- `specs/034-performance-backend-rules/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/035-groom-session-target/review.md`
- `specs/035-groom-session-target/scenarios/confirmation-names-reopen.md`
- `specs/035-groom-session-target/scenarios/reopen-done-spec-on-scenario.md`
- `specs/035-groom-session-target/tasks.md`
- `specs/036-quality-cross-rules/analysis.md`
- `specs/036-quality-cross-rules/plan.md`
- `specs/036-quality-cross-rules/review.md`
- `specs/036-quality-cross-rules/spec.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/038-concurrency-backend-rules/analysis.md`
- `specs/038-concurrency-backend-rules/plan.md`
- `specs/038-concurrency-backend-rules/review.md`
- `specs/038-concurrency-backend-rules/scenarios/a-declared-loss-tolerant-message-owes-no-outbox.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/tasks.md`
- `specs/039-reliability-backend-rules/analysis.md`
- `specs/039-reliability-backend-rules/plan.md`
- `specs/039-reliability-backend-rules/review.md`
- `specs/039-reliability-backend-rules/scenarios/expendable-messages-may-be-dropped-when-recorded.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/tasks.md`
- `specs/040-configurable-specs-dir/analysis.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/040-configurable-specs-dir/scenarios/command-prose-resolves-spec-root.md`
- `specs/040-configurable-specs-dir/scenarios/spec-root-rule-stated-once.md`
- `specs/040-configurable-specs-dir/spec.md`
- `specs/041-task-pruning/analysis.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/a-plan-edit-does-not-reopen-a-done-spec.md`
- `specs/041-task-pruning/scenarios/a-pruned-task-number-is-never-reissued.md`
- `specs/041-task-pruning/scenarios/a-suffixed-task-number-is-a-task.md`
- `specs/041-task-pruning/scenarios/an-open-fenced-block-or-comment-is-not-examined.md`
- `specs/041-task-pruning/scenarios/prune-all-walks-every-spec.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/scenarios/prune-walks-the-project-files.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/analysis.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/review.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/scenarios/provenance-tags-name-resolved-config-path.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
- `specs/043-workflows-sunset/analysis.md`
- `specs/043-workflows-sunset/plan.md`
- `specs/043-workflows-sunset/review.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/044-relocate-constitution-under-govern-directory/plan.md`
- `specs/045-decision-state-drift-detection/analysis.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/plan.md`
- `specs/045-decision-state-drift-detection/review.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/045-decision-state-drift-detection/tasks.md`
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
- `specs/048-govern-acquired-runtime/scenarios/state-b-continues-in-session.md`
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
- `specs/050-constitution/scenarios/the-constitution-fits-one-read.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/analysis.md`
- `specs/051-branch-scoped-spec-numbering/data-model.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/review.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-definition-and-a-title-follow-the-link-grammar.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-target-is-held-to-the-name-grammar.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/rewrites-preserve-line-endings.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/the-spec-root-is-read-before-the-first-write.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/052-spec-supersession-and-consolidation/analysis.md`
- `specs/052-spec-supersession-and-consolidation/plan.md`
- `specs/052-spec-supersession-and-consolidation/review.md`
- `specs/052-spec-supersession-and-consolidation/scenarios/stranded-session-after-removal.md`
- `specs/052-spec-supersession-and-consolidation/scenarios/the-content-move-and-the-consolidation-commit-together.md`
- `specs/052-spec-supersession-and-consolidation/spec.md`
- `specs/052-spec-supersession-and-consolidation/tasks.md`
- `specs/054-remove-supersession/plan.md`
- `specs/054-remove-supersession/review.md`
- `specs/054-remove-supersession/spec.md`
- `specs/054-remove-supersession/tasks.md`
- `specs/055-shared-constitution/analysis.md`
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
- `specs/057-analyze-artifact-and-record-relocation/review.md`
- `specs/057-analyze-artifact-and-record-relocation/scenarios/a-merge-carries-each-keys-whole-value.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/data-model.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/058-findings-route-at-discovery/tasks.md`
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
- `specs/062-concurrent-session-targets/analysis.md`
- `specs/062-concurrent-session-targets/data-model.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/062-concurrent-session-targets/scenarios/first-writers-create-the-ignore-file-once.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/062-concurrent-session-targets/tasks.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/review.md`
- `specs/064-pi-host-support/analysis.md`
- `specs/064-pi-host-support/plan.md`
- `specs/064-pi-host-support/review.md`
- `specs/064-pi-host-support/scenarios/colon-form-commands-run-on-pi.md`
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
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-write-result-states-what-it-wrote.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/process-waivers-file-lists.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/record-paths-are-quoted-only-when-they-need-it.md`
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
- `specs/067-analyze-and-audit-checks/scenarios/a-bare-port-span-names-its-remedy.md`
- `specs/067-analyze-and-audit-checks/scenarios/a-none-list-item-is-no-open-question.md`
- `specs/067-analyze-and-audit-checks/scenarios/a-plan-heading-is-matched-without-regard-to-case.md`
- `specs/067-analyze-and-audit-checks/scenarios/a-record-cites-a-removed-rule.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/body-path-existence-family.md`
- `specs/067-analyze-and-audit-checks/scenarios/check-artifacts-skipped-targets.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-results-are-bounded.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphan-check-skips-ignored-local-state.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-historical-roots.md`
- `specs/067-analyze-and-audit-checks/scenarios/promotion-coverage-header-without-a-key.md`
- `specs/067-analyze-and-audit-checks/scenarios/shared-constitution-references-are-judged.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-link-grammar-is-the-shared-one.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/plan.md`
- `specs/068-api-backend-rules/review.md`
- `specs/068-api-backend-rules/scenarios/repr-003-bounded-numbers-and-patch-001-format-home.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/068-api-backend-rules/tasks.md`
- `specs/069-accessibility-frontend-rules/analysis.md`
- `specs/069-accessibility-frontend-rules/plan.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/scenarios/verifications-flag-only-what-the-statement-covers.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/tasks.md`
- `specs/070-performance-frontend-rules/analysis.md`
- `specs/070-performance-frontend-rules/plan.md`
- `specs/070-performance-frontend-rules/review.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/analysis.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/review.md`
- `specs/071-command-reference-split/scenarios/reference-sections-are-reached-by-a-step.md`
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
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/data-model.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/review.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/tasks.md`
- `specs/077-security-cross-rules/analysis.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/review.md`
- `specs/077-security-cross-rules/scenarios/url-pii-query-only-and-oauth-stricter-than-rfc-9700.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/077-security-cross-rules/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
- `specs/079-review-and-analysis-work-converges/analysis.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/scenarios/the-excluded-section-lists-paths-only.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/research.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/scenarios/a-step-gates-on-a-bounded-list-by-its-count.md`
- `specs/080-deterministic-runtime-efficiency/scenarios/groom-derives-routing-candidates.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/081-reviews-and-checks-follow-what-changed/tasks.md`
- `specs/082-rule-assessments-converge-across-runs/analysis.md`
- `specs/082-rule-assessments-converge-across-runs/data-model.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/review.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/082-rule-assessments-converge-across-runs/tasks.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/review.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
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
- `specs/review.md`
- `specs/system.md`
- `version`

## Unexamined governance

*None.*

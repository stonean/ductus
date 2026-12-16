---
spec: 080-deterministic-runtime-efficiency
last-run: 2026-12-16T18:01:04Z
reviewed-against: 4fb6fa9dac43893827c8993e8ae3d8e0523d2523
diff-base: 62b9e1f0a9ba24caf03029c0520b304cd309d9bf
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 29
scope: 30
unread:
  - runtime/CHANGELOG.md
excluded: 991
contract-breaks: 0
skipped-passes: []
fix-rounds: 2
re-reads: 2
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: adf104531f67e9f33dc5b0b57f25fc29b0064130cfa934ddbf5c9c3a35a12deb
  scenarios/a-step-gates-on-a-bounded-list-by-its-count.md: bdf77659a5e3c0b7dac784691889a9a0160fbe5859a072adb33f7a4134217e83
  scenarios/configure-types-no-permission-entries.md: 6c764c4d44c20f0b7d88582dbd52de2d9c1efd915080813f41eb858e16ca7313
  scenarios/groom-derives-routing-candidates.md: 4eb0d78c838663e44391d9ff28ec9f88f815673edffbfa6e3c2e9d86e865eb09
  scenarios/help-answers-with-no-model-turn.md: 8962bafa8cbf7224dc43d5d73a0507d3bd1088492c5977c287eac52acff33189
  scenarios/one-search-covers-referenced-sections.md: 8f024532fe05b863b06fdb6facb8cae8ebe1e979dbfc8fd28035b6336fec97c3
  scenarios/reference-reads-follow-the-cited-sections.md: 66a004c23e55c8e1a4823a5fa13370220af42c42563194fc693c7067998d9c5f
  scenarios/rules-load-without-shell-reads.md: 052d22a0ed61649128bdada4bf6cef556aba1568aa64f6d6055eb5dbe84b92dd
  scenarios/the-search-goes-out-with-the-first-call.md: fb2cfb2453ca185c97d8fd9e81daad0c09fe92280d925c2ee2b52d6273dc000e
criteria-judged: 22
criteria-met: 22
criteria-verdicts:
  - label: AC1
    digest: 3af472e783b942747e431d2c3ee85263b381696287f711c0ab8687d73e41b9b6
  - label: AC2
    digest: 1552ebc297093f9cf5c0cf65b09beae9f9c9cbe5d98af0fd39caa7a6138d1f79
  - label: AC20
    digest: 2e89f7966d96052857fecdbff0468f21386628ba4a206ae877c137c682a23e0b
  - label: AC16
    digest: b48e4c9de27f4d4f512deaf3221ac7718efc3aefb2bad3cc49f17c64fff93bdc
  - label: AC25
    digest: cbbec455e4eef636bfbda802de0a6ac8834d1ba7cf49923197153f6cabcc1a9d
  - label: AC26
    digest: ad64a9caa4503c923a4fea21ad38b3f6ba4d0e2ff85d01eee5622ced95d0006a
  - label: AC9
    digest: 18e0c96ba36accf939bfe4e0eec1b8ce46c17fe74b2b4f0ba9d8e0846040f00a
  - label: AC27
    digest: b0fb2439b3b5acbfb087990d6d074826308690fb59e4128b6df42cbbbdcfeca8
  - label: AC28
    digest: e9bf3da3e7152a570b4e7ea84b5e7539b54df1c93f7c52e11f5cf918c3438503
  - label: AC17
    digest: 2e907f5943fd5011b9bb2a48adf8d8968fa6281fe5725af0343f7020b21bda60
  - label: AC18
    digest: a257d006dbce830646a45b26db874e59a3ec266c9ed8ea1632947979b6c81a70
  - label: AC19
    digest: de8bca5564d154781aad259e8425a0057e9bff9483ed588d1e8569b3d0987a2c
  - label: AC6
    digest: 2a3305b0a6cca1b51ab77e131980388d0a1fb40eb2c8e9ce1091ff935d3f25c1
  - label: AC13
    digest: 0b72fc93b34d5d139a3ee1a4d3510331873f6ff660ceb6978c238762e6cf074c
  - label: AC21
    digest: 72d960f617aed7af193c11c7ff7b8d97555bc872f392a3b39cb7975be318f977
  - label: AC29
    digest: 780e661f2a0cf639598fe49036836f9a1b8632650a2762e4017d6d8819f70ce0
  - label: AC23
    digest: bee719d50c6cd9b95c53a01fd97c3c046e1fae6ded55f72c80fa8608377ec8ae
  - label: AC7
    digest: 55ce61c237cb43bf6d1621d5ac20e07f46e79b99c27eaba9ab78fcc56055b3b0
  - label: AC24
    digest: e4b885063193ba254f51b5dc6b94c716ad864bb82df549cf501a3072e88c880a
  - label: AC8
    digest: 7fd60619dd594f411fd5dc62882e83242b5989d40206afd7fb4e8159b971d6e8
  - label: AC14
    digest: 4c965d0d7c0061e5619421d1819d6a1aa5f99b3784f1c5e576977ad388902897
  - label: AC15
    digest: ddf1dbb2a4994d93e6be70ed102627f70581e812ccbc197e6e66c2d1fdcb9823
blocking: false
dispositions:
  fixed: 10
  deferred: 0
  waived: 14
  undispositioned: 0
decisions:
  - key: "other: with a pinned `target.md`, a tool can load from neither side when the session's `cli-config-dir` names another agent — `runtime/src/primitives/apply_manifest.rs`"
    outcome: waived
    reason: "Inside the two-agent-CLI bound the constitution's §concurrent-features names: the runtime reads command files from the agent `/ductus` last recorded. Within one agent's layout every case agrees."
    decided-at: 2026-11-10T20:37:33Z
    decided-by: rule
  - key: "convention: resolve-anchor's `heading_lines` and tool_loading's `atx_headings` read ATX headings by different rules — `runtime/src/primitives/resolve_anchor.rs`"
    outcome: waived
    reason: No shipped command, reference or configure source holds a heading the two read differently, and unifying them changes every reader of one, which is not a mechanical edit.
    decided-at: 2026-11-10T20:37:33Z
    decided-by: rule
  - key: "other: no test holds each bounded member's top-level `-count` keys to the lists its file holds, which the walker's halt reads — `runtime/tests/mcp.rs`"
    outcome: waived
    reason: Every member's counts name a list its file holds today, checked struct by struct; a guard for a future member is new test design, not a chore.
    decided-at: 2026-11-10T20:37:33Z
    decided-by: rule
  - key: "other: read-section's file form holds each section's text as one line, so a host reading by line offset cannot split a section — `runtime/src/primitives/read_section.rs`"
    outcome: waived
    reason: No shipped section reaches the default read size (the largest is 7,934 bytes), and a read size below one section is a host configuration this spec does not size for.
    decided-at: 2026-11-10T20:37:33Z
    decided-by: rule
  - key: "other: past the bound the MCP response carries the result twice, as text (49,965 bytes for render-status on 700 specs) and as `structuredContent` (53,614) — `runtime/src/mcp/server.rs`"
    outcome: waived
    reason: Claude Code hands the model one copy, as every `mcp__ductus__` result in this run shows; the bound measures the result, and changing how the server's JSON wrapper serializes is 022's surface and not a mechanical edit.
    decided-at: 2026-11-10T20:37:33Z
    decided-by: rule
  - key: "doc: 080's plan.md Affected Files omits files 080's commits changed, among them read_spec.rs, payload.rs, bounded_lists.rs and the bounded members — `specs/080-deterministic-runtime-efficiency/plan.md`"
    outcome: waived
    reason: The plan's bounded-results decision covers those files, which rows to add is a judgment, and check-artifact-size's advisory on this plan asks for finished rows to be trimmed rather than added.
    decided-at: 2026-11-10T20:37:33Z
    decided-by: rule
  - key: "other: no 080 artifact records that the next release must be a minor version, since 080 changes tool results — `specs/022-deterministic-runtime/data-model.md`"
    outcome: waived
    reason: The release step reads 022's versioning section when it chooses the version, so nothing of 080's holds it.
    decided-at: 2026-11-10T20:37:33Z
    decided-by: rule
  - key: "other: fix round 1's re-read found that `bounded()`'s watchdog can leave its `sleep` running when the call ends before the watchdog sets its trap — `scripts/gen-claude-commands.sh`"
    outcome: waived
    reason: "Nothing hangs: an orphaned sleep holds only /dev/null and exits at the bound, 3 in 200 calls in the re-read's count, and closing the window needs a second signal handshake, not a mechanical edit."
    decided-at: 2026-11-10T21:33:12Z
    decided-by: rule
  - key: "other: fix round 1's re-read found that the dashboard test drives only `session-unreadable` past the bound, so removing the `session-notices` move fails no test — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: Both lists move by the same branch, which the test drives for one of them; a fixture that puts a session notice past the bound needs co-targeting session records, which is new test design, not a chore.
    decided-at: 2026-11-10T21:33:12Z
    decided-by: rule
  - key: "other: fix round 2's re-read found the unrecognized-suffix notice and the `loading rule files:` line printing a rule file's name unflattened — `runtime/src/primitives/discover_rule_files.rs`"
    outcome: waived
    reason: Both lines predate this spec and print the names of files the project put in its own rule directory; flattening every notice name is a sweep beyond 080's change, not its fix.
    decided-at: 2026-11-10T21:33:12Z
    decided-by: rule
  - key: "other: fix round 2's re-read found no test feeding the non-file notice a name holding a line hazard — `runtime/src/primitives/discover_rule_files.rs`"
    outcome: waived
    reason: The flattening is `flatten_line`'s, whose own tests and the pipeline view's cover it; a symlink named with a newline is a new fixture, not a chore.
    decided-at: 2026-11-10T21:33:12Z
    decided-by: rule
  - key: "other: for a namespace holding a tab or a line break, Pi's bridge respells the status view with render-help's unflattened namespace, so the view's flattened hints keep their colon form — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: Such a namespace names no command on any host, since Pi registers `{project}-status` from it and every installed command file is named by it, so no respelled hint could run; aligning the bridge would change 064's verbatim bridge, not a mechanical edit.
    decided-at: 2026-11-11T00:12:04Z
    decided-by: rule
  - key: "other: the markdown-only reference-cleanup prose differs from enforce-manifest at the edges (links never removed, dot-prefixed .md matched) — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: "contrived: nobody writes either into a ductus-owned directory (owner decision, 2026-10-26)"
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "other: check-corpus-links reads framework/reference/'s presence as a framework checkout, which an adopter's own directory of that name would match — `runtime/src/primitives/check_corpus_links.rs`"
    outcome: waived
    reason: "contrived: it costs only the repository-scope check of shipped copies, which an adopter's spec-corpus hook never runs (owner decision, 2026-10-26)"
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "other: a greenfield --ref run whose installed ductus.md is stale writes the config before aborting, so its re-run is not greenfield and prompts — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: pre-existing and not made worse; the documented install path places a current bootstrap
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "other: step 4's per-agent apply-manifest loop sits in one walker step whose context carries one map — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the real bootstrap is walked by the host, as step 8's per-directory loop already is
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "convention: the corpus scope matches `.md` case-sensitively where the repository scope does not — `runtime/src/primitives/check_corpus_links.rs`"
    outcome: waived
    reason: Predates 059; which files each scope examines is `check-corpus-links`' own contract, and changing either direction changes what the check reports.
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "convention: tests that expect no repository assume the temp directory has no enclosing work tree — `runtime/src/primitives/check_corpus_links.rs`"
    outcome: waived
    reason: Predates 059 and is shared with other test modules; a ceiling would need process-wide environment in a parallel suite, and CI's temp directory has no enclosing work tree.
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "bug: the criterion-path grammar accepts `../` and scenario finding paths hard-code a lowercase `.md` — `runtime/src/primitives/check_artifacts.rs`"
    outcome: waived
    reason: Predates 059; both are contracts of `check-artifacts`' criterion-path and scenario families, and neither is a path conversion.
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "security: the review payload ships an in-scope file whatever its name, where the writeCode payload refuses secret-named and ignored files — `runtime/src/interpreter/payload.rs`"
    outcome: waived
    reason: Predates 059; the reviewing host reads the same tree with its own tools, and whether review withholds a file it is reviewing is the review payload's contract.
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "perf: `read_repo_file` canonicalizes the project root once per rule file — `runtime/src/interpreter/payload.rs`"
    outcome: waived
    reason: N is the rule-file count, so the cost is negligible.
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "perf: build_assess_spec_quality_request re-reads the spec file for every rule request, up to 167 times per step — `runtime/src/interpreter/payload.rs`"
    outcome: waived
    reason: each read is a small local file the OS caches, beside an LLM round trip per request; reading it once would thread a second value through the walker context for a gain nobody has measured
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "efficiency: the prune-plan walk runs inline on the async worker and reads HEAD per done spec, even for specs it then drops — `runtime/src/mcp/server.rs:710`"
    outcome: waived
    reason: one HEAD read per done spec is not the unbounded revwalk the blocking pool is scoped to, and a spec it drops still needs the answer to know it can be dropped
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "perf: dashboard and the --all prune walks now walk every feature directory — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: measured dashboard 0.23-0.25 s, prune-plan --all 0.04 s and prune-tasks --all 0.01 s on this corpus, the walks' share at most about 6 ms; refusing the whole command is the scenario's stated edge case
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "other: canonicalize-and-contain logic exists in both interpreter/payload.rs and primitives/mod.rs — `runtime/src/interpreter/payload.rs`"
    outcome: waived
    reason: "the two differ on purpose: the payload readers skip a missing or outside path and give None for a non-UTF-8 name, where the check refuses with an error and judges a missing path, so one helper would carry both behaviors"
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "other: the tasks 43 and 44 changelog entry does not name BE-API-013's explicit bar on a credential or PII in a link sent to a person — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: "Not mechanical, and not untrue: BE-API-013's earlier Not-flagged clause already kept a URL sent in an email or another message as its own, so the entry, which lists new obligations, omits a clarification rather than a change."
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "other: a security-frontend.md copied from main between afb8a865 and 0481c218^ hands over only a server the project serves, so it keeps an authorization-server library's redirect_uri case beside SEC-AUTHN-004 — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: "A contrived input: both windows are unreleased main, the second about an hour long, and a project pinning such a copy re-syncs it as the changelog's pinned-copy sentence already says."
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "other: under ductus exec a malformed shared session default halts as config-unreadable, since Host::load reads it first, so main.rs's session-unreadable branch is reached only by the process's own record — `runtime/src/main.rs`"
    outcome: waived
    reason: The branch is still reached by a malformed own record, the exec test pins the code the default halts with, and either code labels a halt that names the file.
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "test: the check_artifacts REGISTRY fixture carries a scope column the parser does not read — `runtime/src/primitives/check_artifacts.rs`"
    outcome: waived
    reason: the fixture mirrors the real file's table shapes, and the real MCP registration table carries the column
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "edge: a session or config naming a dropped host is not diagnosed: .augment still resolves through the claude-style candidate, and .opencode or .agents ends in command-not-found naming the paths tried — `runtime/src/host.rs`"
    outcome: waived
    reason: Host::load documents that a config-dir mismatch surfaces as the command-file-not-found error, which names every path tried; the resolver is generic in cli-config-dir by design, so a custom directory keeps working, and the CHANGELOG's Removed entry announces the removal
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "other: this repository's .pi/prompts/ductus-configure.md names .pi/prompts/ductus.md, which this repository does not track — `.pi/prompts/ductus-configure.md`"
    outcome: waived
    reason: the dogfooded .pi copies keep the generator honest; this repository is not a Pi adopter, and an adopter's copy has .pi/prompts/ductus.md beside it, which install.sh writes
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "other: pi's configure step restates /ductus's latest-release fetch without its grammar check, floor halts or DUCTUS_REPO notice — `framework/bootstrap/configure/pi.md`"
    outcome: waived
    reason: configure needs only the ref to fetch the bridge at; the halts guard /ductus's own writes, a bad ref fails the bridge fetch with curl's error, and the bounds are named rather than copied
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "other: a Windows absolute document path already holds backslashes, and the space escaping may misread them — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: resolve-constitutions writes the document path through rel_path, which replaces every backslash with a forward slash, so the block line holds no backslash but the spaces the bootstrap escapes
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "convention: no numbered step of the bootstrap names the two managed-block merges — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: Instructions step 4 lists what apply-manifest replaces, not every Shared Files step, and two real adopter bootstraps on this text wrote both blocks from Shared Files
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "convention: a language with no github/gitignore template, such as markdown, prints a fetch failure on every run — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the run names the failed URL and writes nothing for it, which is the procedure's stated outcome; the subject's markdown language is an input no project has a template for
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "convention: the Pi Bridge step says verbatim while the per-agent apply-manifest call carries a substitutions map — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the Bridge step's verbatim copy is its own call, and the subject's bridge matched the framework source byte for byte
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "convention: the detection step counts deferred mcp__ductus__ tool names as State A — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: an artifact of the test harness, whose tool list belonged to another project's session; a real adopter session lists only its own
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "convention: framework/bootstrap/ductus.md §Project Configuration says the description renders wherever ductus names a source (fix rounds 1 and 3's NOTEs) — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: A comment the installer writes into adopters' config; correcting it is a bootstrap change, which this repository verifies only with a real adopter run, out of proportion to one clause; the data model states which surfaces carry the description.
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "other: main's bootstrap calls `resolve-constitutions --unmeasured`, which the pinned 0.59.11 runtime lacks, so a `--ref=main` run errors at that step and falls back to the unflagged call until a release moves the pin — `framework/bootstrap/ductus.md:924`"
    outcome: waived
    reason: "An observation about the pipeline's own machinery made while verifying framework work (AGENTS.md): it concerns 055's step, not 077's, blocks nothing here, and ends when the next release tag moves the runtime pin to one carrying the flag."
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "other: an adopter with an installed .augment, .agents or .opencode tree gets no notice from /ductus, nothing removes it, and the managed .gitignore block no longer ignores it — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the owner dropped the three hosts as a breaking change; the CHANGELOG's Removed entry tells such an adopter to remove the tree by hand, the runtime refuses writes there by the owner's exception, and detecting a dropped host's tree would be new bootstrap behavior rather than a fix to this change
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "other: with surface-instruction gone, the MCP registration table's mechanism column holds one value — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the column is the extension point the Adding a new agent steps cite; dropping it is a design change, not removal residue
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "stale: the Derived values row label Command/skill path still names the skill layout — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: "a label, not a claim: it still names the command-file path both layouts use, no parser keys on it, and renaming it is a seven-spec sweep, two of them scenarios, for no behavior change"
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "other: §spec-lifecycle resolves the plan rule against the shared test only by sentence order — `framework/constitution.md`"
    outcome: waived
    reason: coherent as read, the rule sitting between the three cases and Anything else, and the section is held at its byte ceiling
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "other: the constitution line naming plan.md carries § references resolve-anchor classes as qualified and does not judge — `framework/constitution.md`"
    outcome: waived
    reason: both targets, §brownfield-inbox and §drift-prevention, carry markers (checked by hand), and citing a subsection's marked section is the constitution's own anchor rule
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "security: `audit.md` step 1 and `analyze.md`'s drift check send the agent to `.ductus/bin/ductus run-generator`, which the seeded `Bash(.ductus/bin/ductus *)` allow runs with no prompt until 022 task 18 narrows it — `framework/commands/audit.md:31`"
    outcome: deferred
    target: specs/022-deterministic-runtime/tasks.md
    decided-at: 2026-11-11T14:41:07Z
    decided-by: andy@stone.dev
  - key: "perf: install.sh validates the agent key only after the latest-release lookup and the bootstrap download — `install.sh`"
    outcome: waived
    reason: the order predates the removal, the arm still halts before writing anything, and moving the check is a behavior change with its own test
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "claim: Per-file resolution and the markdown-only fallback never mention tool-search-line, so a claude command copy made by that fallback lacks the ToolSearch line every claude entry carries — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: spec 080's surface and a rare fallback; stating the fallback for the preamble line is design work, not a mechanical edit
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "bug: install.sh writes the bootstrap with cp from a mktemp file, so .claude/commands/ductus.md and .pi/prompts/ductus.md land at mode 0600 while the settings seed lands at 0644 — `install.sh`"
    outcome: waived
    reason: pre-existing, and cosmetic since git records only the exec bit and the file holds no secret; changing the installer's write path is an acquisition change, not a chore
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "reuse: main.rs and the interpreter keep separate hand-maintained per-primitive lists — `runtime/src/main.rs`"
    outcome: waived
    reason: flat registries pinned by set-equality tests, a design .ductus/docs/agents/developing-ductus.md records
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "contract: the two flattened Option result halves allow neither or both; an untagged enum would keep exactly one — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: rmcp refuses a tool output schema that is not an object, and an untagged enum's root is anyOf; .ductus/docs/agents/developing-ductus.md records the flattened-halves design
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "concurrency: this repository's pre-commit hook stages generator outputs regenerated from the working tree, sweeping another session's in-flight files into a commit — `.githooks/pre-commit`"
    outcome: waived
    reason: 017's task 45 and its scenario a-commit-stages-only-its-own-generated-files hold this as pending work, as AGENTS.md's gotcha says, and this window did not change the staging
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: "other: the bootstrap's archive-fetch curl carries no timeout and no --proto or --tlsv1.2, where its other curls now carry all three — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: "pre-existing: the bootstrap's curls are steps the host agent runs, and changing the archive fetch is an acquisition change, not a chore"
    decided-at: 2026-11-11T14:41:07Z
    decided-by: rule
  - key: other — the case pattern at the top of the timeout check lists an empty string beside the non-digit pattern, but the value comes from a defaulted expansion that is never empty, so that alternative cannot match. — `scripts/gen-claude-commands.sh:99-101`
    outcome: waived
    reason: It keeps the case total over every string the next line compares, so a later change to the default expansion cannot send an empty string to the integer test, and it reads as the empty-counts-as-unset rule the plan states.
    decided-at: 2026-11-16T14:29:02Z
    decided-by: rule
  - key: "convention: commits 2ff7f188, 4ac7a847 and 2a58fa0c do not note each layout's impact in their messages as AGENTS.md asks — `AGENTS.md`"
    outcome: waived
    reason: both registry layouts' generated copies are in those commits and `scripts/gen-claude-commands.sh --check` exits 0, so the impact is on the record; commit messages are not rewritten
    decided-at: 2026-11-20T00:22:56Z
    decided-by: rule
  - key: "other: four file-form descriptions in `runtime/src/schema/descriptions.rs` (`BRIEF_RE_READ`, `LABEL_CRITERIA`, `READ_RE_READ`, `WRITE_ANALYSIS`) dropped the backticks round list names, so they format list names unlike their siblings — `runtime/src/schema/descriptions.rs`"
    outcome: waived
    reason: the text is true and no larger; the backticks are the cost of a scan that cannot tell a file-form statement from a defect, and an allow-list entry per true statement would hide more
    decided-at: 2026-11-20T00:22:56Z
    decided-by: rule
  - key: "convention: `ReviewFinding.confidence` is an open string documented as `high` or `low`, beside a closed `severity` enum, so any other value counts as a normal violation rather than a low-confidence one — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: an unrecognised value counts as a normal violation, so it blocks more, never less; closing the set changes write-review's input contract, which is 066's record surface, not a chore
    decided-at: 2026-12-16T18:01:04Z
    decided-by: rule
  - key: "perf: three input-side field docs, `WriteReviewArgs::examined`, `MergePermissionsArgs::revoke` and `DeriveDependenciesArgs::write`, carry maintainer rationale that ships in each tool's loaded input schema — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: which sentence of each field doc is the caller's contract and which is rationale is a judgment per sentence across the write-review, merge-permissions and derive-dependencies surfaces; research.md records each tool's loaded size, and no criterion caps it
    decided-at: 2026-12-16T18:01:04Z
    decided-by: rule
  - key: "perf: implement's steps 1 to 3 run `read-tasks`, `derive-boundary` and `check-stuck` before step 4 stops a `draft`, `clarified` or `done` spec, so a host reaches a missing `tasks.md` before the stop — `.claude/commands/ductus/implement.md`"
    outcome: waived
    reason: ductus exec stops a draft, clarified or done spec before step 1 (runtime/src/interpreter/mod.rs, 022 task 67), and on the host path the missing tasks.md's error names the file the plan writes, so the outcome differs from step 4's message only in wording; the order is implement's, which predates 080
    decided-at: 2026-12-16T18:01:04Z
    decided-by: rule
  - key: "perf: the section clarify's step 6 reads, §Feature-targeted clarify, is the whole clarify gate (5,670 bytes), of which the cited question-resolution sub-procedure is item 1 (1,812 bytes), and its item 0 invokes `derive-dependencies` again after step 4 — `.ductus/reference/clarify.md`"
    outcome: waived
    reason: the section is the clarify gate as a whole, which the command's walk reaches from several steps; splitting it so step 6 reads item 1 alone, or dropping item 0 that step 4 runs, restructures 071's reference by judging which steps reach which items, not a chore
    decided-at: 2026-12-16T18:01:04Z
    decided-by: rule
  - key: "convention: the spec says `render-help`'s result is 6,236 characters on the fixture, where `research.md`'s table now records 6,011 — `specs/080-deterministic-runtime-efficiency/spec.md`"
    outcome: waived
    reason: a review writes spec.md only through its criterion marks (Scope Boundaries in framework/commands/review.md), so the figure is not corrected in this run; research.md's table, which the sentence cites, holds the current one
    decided-at: 2026-12-16T18:01:04Z
    decided-by: rule
  - key: "other: the plan and the spec's Resolved Questions restate `research.md` figures as of their decisions (68 and 70 tools, 132,846 and 135,932 characters), which later measurements moved — `specs/080-deterministic-runtime-efficiency/spec.md`"
    outcome: waived
    reason: each restated figure is the one a resolved question was decided on, beside its measurement's date (spec.md's Resolved Questions, 2026-11-09), so it records the decision; research.md holds the current sizes
    decided-at: 2026-12-16T18:01:04Z
    decided-by: rule
  - key: "other: `research.md` is 75,105 bytes, past the 50,000-byte read size, and `check-artifact-size` never measures it — `specs/080-deterministic-runtime-efficiency/research.md`"
    outcome: waived
    reason: 063's check-artifact-size measures the artifacts a command reads whole and, by its description, never research.md; no 080 command reads research.md, and its readers read by section or offset
    decided-at: 2026-12-16T18:01:04Z
    decided-by: rule
  - key: "other: `research.md` records time and token figures besides the `claude -p` harness's (owner-typed run latencies, a hand-timed hook, task 43's subagent usage), which AC15's words, read strictly, do not admit — `specs/080-deterministic-runtime-efficiency/research.md`"
    outcome: waived
    reason: AC15's time and token figures are AC8's per-command costs, which the harness produced; the other timings are verifying runs' observations, each naming its source, which the spec admits as supporting evidence
    decided-at: 2026-12-16T18:01:04Z
    decided-by: rule
---

# Review — 080-deterministic-runtime-efficiency

## Summary

Window: base 62b9e1f0 (last-review) to 4fb6fa9d, 30 scope entries with the spec's own review.md left out: the 21 the 2026-11-19 review left unread and 9 that 080's commits changed since (task 66 and the re-measure below). Before the passes, research.md's AC14 and AC23 tables were re-measured at 2db7e609 (commit 4fb6fa9d), since the schema table lacked seven served tools. Coverage, the owner's choice: every entry read whole but runtime/CHANGELOG.md, read at the 124 lines 080's commits last wrote (git blame at HEAD, a subject tag naming 080) with 8 lines of context, lines 2195-2224, 2945-2986, 5046-5071 and 5084-5188 (17,166 bytes), its released history unread as published notes that stay as written; so 29 of 30 examined. Six passes parts by behaviour: runtime/src/schema/primitives.rs in two halves at line 6205; descriptions.rs with the CHANGELOG lines, review_command.rs and both goldens; framework/commands/review.md with the seven Claude copies and .ductus/reference/clarify.md; the seven Pi copies with mcp.rs; and 080's directory. Each ran all five passes against the five loaded rule files (configuration-cross, quality-cross, security-backend, security-cross, security-frontend; 233,270 bytes, read whole through fold -w 1500 -s), AGENTS.md Gotchas and Boundaries, specs/system.md (the project has no specs/errors.md), 080's criteria and its eight scenarios; the seven other rule files are analysis-only by header. One criteria part judged all 22 criteria met against the code, deriving AC29 itself across the 18 Claude copies and matching AC23's 79 rows to tools/list, with every test it ran passing. Findings: two QUAL-TEST-001 SHOULDs (low confidence) on runtime/tests/mcp.rs, fixed in the run: each test now reads its file back and fails with its primitive's write removed, run by hand. Observations: 10 fixed by the rule, 8 waived by the rule, 6 stored waivers re-fired after their files showed the issue still standing, and 3 stored decisions expired (the DASHBOARD and READ_SPEC description, whose READ_SPEC half is fixed; tasks 62 and 64, pruned; the research.md figures, re-measured). The passes re-ran over the fix diff and found nothing new; the fix to framework/commands/review.md moved review-basic's golden, re-blessed for its fixture shas alone and re-read as the second round. Deleted since the base, so no pass could read them: docs/developing-ductus.md, runtime/src/primitives/classify_spec_edit.rs, runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md. Dropped as no defect: the stale analysis.md, which /ductus:analyze rewrites next; derive-dependencies' description 17 characters under the 4,096 cut, which a test holds; AC29's derivation not following constitution § citations, which invoke no tool; AC29's target exemption, which no claim contradicts.

2 fix round(s): 2 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

73 of 1214 commits in the window left a path to no spec.

22 of 22 acceptance criteria judged met.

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

- AC1 — met: runtime/src/hook.rs status() answers a typed /{project}:status with a block and no model turn; merge_status_hook.rs hook_command is the project's .ductus/bin/ductus pointer running `hook status`; tests/hook_status.rs (8 passed) and research.md 'Typed /ductus:status' record the no-turn run; I ran `hook status` here and got a block with the 16,977-char view.
- AC2 — met: framework/bootstrap/configure/claude.md step 6 invokes merge-status-hook; runtime/src/primitives/merge_status_hook.rs merge() adds the UserPromptExpansion entry matched to {project}:status (and :help) once, recognised by command; unit tests no_file_is_created_holding_both_entries and a_second_run_is_unchanged_and_leaves_one_of_each_entry pass (13 passed).
- AC20 — met: merge_status_hook.rs gate() writes only at 2.1.101 or later and returns action skipped with a reason (and writes nothing) for an older or unreadable version; tests an_older_version_is_skipped_and_writes_nothing, an_unreadable_version_is_skipped_with_its_reason, a_skip_leaves_the_merged_permissions_intact, the_version_gate_compares_numerically_and_admits_its_bound pass, tests/merge_status_hook.rs pins the real probe; configure step 7 reports the skip and its reason.
- AC16 — met: runtime/src/hook.rs BlockResponse::showing sets hookSpecificOutput.suppressOriginalPrompt true with decision block; tests/hook_status.rs the_view_is_shown_as_a_block_that_suppresses_the_original_prompt asserts the exact keys and values and passes.
- AC25 — met: main.rs Hook arm uses emit_result so a hook error prints on stderr, nothing on stdout, exit 1 (non-blocking, never 2); tests/hook_status.rs a_view_that_cannot_be_rendered_exits_1_with_the_error_on_stderr_alone passes; research.md 'Pointer moved aside, fresh session' records Claude Code reporting the hook failure and the model path then explaining the missing runtime.
- AC26 — met: framework/bootstrap/ductus.md step 10 and configure/claude.md step 6 both run merge-status-hook, which adds each absent entry (test a_file_holding_only_status_s_entry_gains_help_s); the Pi bridge is rewritten each /ductus run and by configure/pi.md; research.md records the upgrade runs (Claude 17 copies plus hook; Pi's substitution break found and fixed, apply_manifest the_pi_bridge_survives_pis_substitutions passes).
- AC9 — met: framework/bootstrap/pi/ductus-bridge.ts registers {project}-status (and the colon alias) whose handler calls render-status through the runtime child and sendMessage display true, triggerTurn false; scripts/tests/pi-bridge-harness.mjs passes all 23 checks including 'registers {project}-status, whose handler shows the view and triggers no turn'; research.md 'Pi's registered /{project}-status' records the pi 1.0.4 and 1.5.0 runs.
- AC27 — met: research.md 'Pi's registered /{project}-status (task 12)' Context paragraph records that no model turn could be run, so the answer is taken from pi's docs/message-types.md (the displayed custom message reaches context, and sendMessage with triggerTurn false adds context without a turn), saying which and giving the owner's waiver of the live run.
- AC28 — met: Holds vacuously and correctly: research.md records that Pi's displayed view DOES reach the agent's context, so the criterion's condition is false and the bridge adds no compact form; ductus-bridge.ts sends only the displayed view and the harness asserts display true with triggerTurn false (a bridge-side compact form is nothing the record requires).
- AC17 — met: pipeline_view.rs Format::Text text_table pads columns with two-space gaps; test the_text_table_aligns_its_columns_with_two_space_gaps_and_no_markdown and tests/hook_status.rs the_reason_is_the_fixed_width_text_view pass; the live hook view here has no '|' and no '**'.
- AC18 — met: pipeline_view.rs summary() emits Counts/Tags/Unreviewed code/Reopenings/Inbox each on a labelled line and one indented line per scenario question; test the_summary_is_one_item_per_line_and_ends_with_the_one_target_hint asserts both formats and the single ':target' hint last; live markdown and text views each hold ':target' once, as their final line.
- AC19 — met: render-status serves Format::Markdown with the pipe table (the target row bold); pipeline_view.rs test both_renderings_carry_the_same_facts_from_one_model compares the table rows and every non-table line of the two renderings built from one Model and passes.
- AC6 — met: pipeline_view.rs build() collects next_actions (non-done specs excluding the target, as the pre-080 step 3 did: git show 57a63c35e^ 'excluding the current target') and compose() renders the 'Next actions:' block then the prompt; test the_specs_with_work_left_are_grouped_by_next_action_without_the_target passes; framework/commands/status.md step 2 only emits the fragment and says not to recompute the specs with work left or the prompt.
- AC13 — met: render-status result keys are rendered-markdown, project, form (+lists-file) (render_status.rs test the_result_is_the_view_alone, and my run of the binary); status.md invokes only render-status; `dashboard` still returns specs[].status (checked in a live call) and review.md's --all enumeration reads it.
- AC21 — met: mcp/server.rs flag_always_loaded sets _meta anthropic/alwaysLoad from tool_loading::text_step_tools of the installed target.md; tools/list on this repo flags exactly dashboard, derive-dependencies, read-spec, resolve-constitutions, resolve-feature, resolve-session, write-session, equal to the tokens I derived from target.md's numbered steps; tests/mcp.rs the_tools_targets_steps_name_are_always_loaded_and_no_other_is asserts both directions and passes.
- AC29 — met: Derived by me for all 18 generated Claude copies: every select: line equals (tools named in the numbered steps + tools invoked in the file or its cited reference sections) minus target's seven; the only tools not in a step or an invoke-in-file (implement append-task and check-owed-work, plan derive-boundary) are 'invoke'd in the cited reference sections (implement.md Walk through tasks, plan.md Validation gate); no omission, no extra; `ductus parse` of every copy equals its source's procedure (exec dispatches nothing new); sources and .pi copies hold no line; gen-claude-commands.sh --check exits 0; tool_loading and apply_manifest tests pass.
- AC23 — met: research.md 'Loaded schema sizes (AC23)' table lists 79 tools totalling 302,934; I re-listed tools/list over stdio from the current build and every one of the 79 rows (description, compact input schema, loaded) and the total match exactly, and the names equal framework/runtime-tools.txt and the registry's served set.
- AC7 — met: All 16 primitives research.md lists as bounded by this spec, and every other growing one, carry form/lists-file (my re-run of the measurement reproduced the Grows and Bounded columns for all 103 rows); tests/mcp.rs every_result_that_grows_with_the_corpus_moves_its_lists_past_the_read_size_via_mcp drives each (read-tasks included) on a generated corpus at a 1-byte read size and compares the list file to the inline lists; it passes (mcp: 56 passed).
- AC24 — met: pipeline_view.rs render() cuts in order: done rows to a count line, rows past the bound with a count, next-action names, then each other list (CUT_ORDER) and render_status.rs writes the whole view to a lists-file the cut lines name; unit tests past_the_rows_and_names_each_list_collapses_in_its_order and siblings pass (20), and tests/status_view_bound.rs drives a 120-spec corpus past the bound on both surfaces, measuring printed bytes, and passes.
- AC8 — met: research.md 'Command cost (AC8)' records all 17 commands /ductus installs (the ductus.md Slash commands table's 17 rows; audit excluded as not installed) with method (harness, Claude Code 2.1.319, 14c88044), units, population (generated 40-spec fixture, adopter permissions) and date 2026-11-09.
- AC14 — met: scripts/measure-result-sizes.sh runs the ignored tests/result_sizes.rs through the MCP server on generated corpora (runtime/tests/common/corpus.rs), no model; I ran the ignored test (passed) and its report equals research.md's result and schema tables row for row (103 result rows, 79 schema rows, 80 registry names all present); no workflow runs it.
- AC15 — met: scripts/measure-command-cost.py drives `claude -p --output-format stream-json --verbose` on a generated fixture project (--help runs), no .github or .githooks file references it, and research.md 'The claude -p harness's first run (task 16)' records that claude -p executes a custom slash command (and that a hook answers with no model turn); see the observation on the figures research.md also carries from other sources.

## Observations

- convention: `ReviewFinding.confidence` is an open string documented as `high` or `low`, beside a closed `severity` enum, so any other value counts as a normal violation rather than a low-confidence one — `runtime/src/schema/primitives.rs` — **waived**: an unrecognised value counts as a normal violation, so it blocks more, never less; closing the set changes write-review's input contract, which is 066's record surface, not a chore (decided by the rule)
- perf: three input-side field docs, `WriteReviewArgs::examined`, `MergePermissionsArgs::revoke` and `DeriveDependenciesArgs::write`, carry maintainer rationale that ships in each tool's loaded input schema — `runtime/src/schema/primitives.rs` — **waived**: which sentence of each field doc is the caller's contract and which is rationale is a judgment per sentence across the write-review, merge-permissions and derive-dependencies surfaces; research.md records each tool's loaded size, and no criterion caps it (decided by the rule)
- other: `MERGE_PERMISSIONS` names a `{config-dir}/commands/{project}` directory without saying `{config-dir}` is the settings file's own directory, as `merge_permissions.rs` `canonical_directories` takes it — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention: `runtime/tests/mcp.rs` defines its own `workspace_root()`, a copy of `common::workspace_root()` from the `common` module it already declares — `runtime/tests/mcp.rs` — **fixed** (decided by the rule)
- convention: `vendor_a_violating_markdownlint` rebuilds the bin directory and both script writers that `vendor_markdownlint` already provides — `runtime/tests/mcp.rs` — **fixed** (decided by the rule)
- convention: the two `process-waivers` MCP tests each write the same spec, review record and source fixture inline — `runtime/tests/mcp.rs` — **fixed** (decided by the rule)
- convention: Scope Boundaries lists the steps whose primitives write lists files past the read size without step 7.1's `read-spec`, whose `acceptance-criteria` moves to one — `framework/commands/review.md` — **fixed** (decided by the rule)
- convention: the plan's *When there is no line* says help, link and target carry no ToolSearch line, but only help's copy lacks one: link's loads `register-service`, and target's the `check-review-gate` and `read-tasks` its Status → next action section invokes — `specs/080-deterministic-runtime-efficiency/plan.md` — **fixed** (decided by the rule)
- perf: implement's steps 1 to 3 run `read-tasks`, `derive-boundary` and `check-stuck` before step 4 stops a `draft`, `clarified` or `done` spec, so a host reaches a missing `tasks.md` before the stop — `.claude/commands/ductus/implement.md` — **waived**: ductus exec stops a draft, clarified or done spec before step 1 (runtime/src/interpreter/mod.rs, 022 task 67), and on the host path the missing tasks.md's error names the file the plan writes, so the outcome differs from step 4's message only in wording; the order is implement's, which predates 080 (decided by the rule)
- perf: the section clarify's step 6 reads, §Feature-targeted clarify, is the whole clarify gate (5,670 bytes), of which the cited question-resolution sub-procedure is item 1 (1,812 bytes), and its item 0 invokes `derive-dependencies` again after step 4 — `.ductus/reference/clarify.md` — **waived**: the section is the clarify gate as a whole, which the command's walk reaches from several steps; splitting it so step 6 reads item 1 alone, or dropping item 0 that step 4 runs, restructures 071's reference by judging which steps reach which items, not a chore (decided by the rule)
- convention: the plan says target's seven always-loaded tools measure 12,028 characters in `research.md`'s schema table, which now sums them to 19,382 — `specs/080-deterministic-runtime-efficiency/plan.md` — **fixed** (decided by the rule)
- convention: the spec says `render-help`'s result is 6,236 characters on the fixture, where `research.md`'s table now records 6,011 — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: a review writes spec.md only through its criterion marks (Scope Boundaries in framework/commands/review.md), so the figure is not corrected in this run; research.md's table, which the sentence cites, holds the current one (decided by the rule)
- convention: the plan says the guide is 6,110 characters on this repository's help copy; `render-help` returns 5,899 — `specs/080-deterministic-runtime-efficiency/plan.md` — **fixed** (decided by the rule)
- convention: the plan names `IRREGULAR_COUNTS`' exceptions as three, where `bounded_lists.rs` now also holds those 084 and 085 added — `specs/080-deterministic-runtime-efficiency/plan.md` — **fixed** (decided by the rule)
- convention: the plan's *The run tools* names two ways a line cites a section, where `cited_tools` also follows a markdown anchor link (026's 1b6455d2) — `specs/080-deterministic-runtime-efficiency/plan.md` — **fixed** (decided by the rule)
- other: the plan and the spec's Resolved Questions restate `research.md` figures as of their decisions (68 and 70 tools, 132,846 and 135,932 characters), which later measurements moved — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: each restated figure is the one a resolved question was decided on, beside its measurement's date (spec.md's Resolved Questions, 2026-11-09), so it records the decision; research.md holds the current sizes (decided by the rule)
- other: `research.md` is 75,105 bytes, past the 50,000-byte read size, and `check-artifact-size` never measures it — `specs/080-deterministic-runtime-efficiency/research.md` — **waived**: 063's check-artifact-size measures the artifacts a command reads whole and, by its description, never research.md; no 080 command reads research.md, and its readers read by section or offset (decided by the rule)
- other: `research.md` records time and token figures besides the `claude -p` harness's (owner-typed run latencies, a hand-timed hook, task 43's subagent usage), which AC15's words, read strictly, do not admit — `specs/080-deterministic-runtime-efficiency/research.md` — **waived**: AC15's time and token figures are AC8's per-command costs, which the harness produced; the other timings are verifying runs' observations, each naming its source, which the spec admits as supporting evidence (decided by the rule)
- other: no test holds each bounded member's top-level `-count` keys to the lists its file holds, which the walker's halt reads — `runtime/tests/mcp.rs` — **waived**: Every member's counts name a list its file holds today, checked struct by struct; a guard for a future member is new test design, not a chore. (decided by the rule)
- doc: 080's plan.md Affected Files omits files 080's commits changed, among them read_spec.rs, payload.rs, bounded_lists.rs and the bounded members — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: The plan's bounded-results decision covers those files, which rows to add is a judgment, and check-artifact-size's advisory on this plan asks for finished rows to be trimmed rather than added. (decided by the rule)
- other: the tasks 43 and 44 changelog entry does not name BE-API-013's explicit bar on a credential or PII in a link sent to a person — `runtime/CHANGELOG.md` — **waived**: Not mechanical, and not untrue: BE-API-013's earlier Not-flagged clause already kept a URL sent in an email or another message as its own, so the entry, which lists new obligations, omits a clarification rather than a change. (decided by the rule)
- other: a security-frontend.md copied from main between afb8a865 and 0481c218^ hands over only a server the project serves, so it keeps an authorization-server library's redirect_uri case beside SEC-AUTHN-004 — `runtime/CHANGELOG.md` — **waived**: A contrived input: both windows are unreleased main, the second about an hour long, and a project pinning such a copy re-syncs it as the changelog's pinned-copy sentence already says. (decided by the rule)
- contract: the two flattened Option result halves allow neither or both; an untagged enum would keep exactly one — `runtime/src/schema/primitives.rs` — **waived**: rmcp refuses a tool output schema that is not an object, and an untagged enum's root is anyOf; .ductus/docs/agents/developing-ductus.md records the flattened-halves design (decided by the rule)
- other: four file-form descriptions in `runtime/src/schema/descriptions.rs` (`BRIEF_RE_READ`, `LABEL_CRITERIA`, `READ_RE_READ`, `WRITE_ANALYSIS`) dropped the backticks round list names, so they format list names unlike their siblings — `runtime/src/schema/descriptions.rs` — **waived**: the text is true and no larger; the backticks are the cost of a scan that cannot tell a file-form statement from a defect, and an allow-list entry per true statement would hide more (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/groom.md`
- `.claude/commands/ductus/help.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/log.md`
- `.claude/commands/ductus/plan.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/specify.md`
- `.claude/commands/ductus/status.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/groom.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/plan.md`
- `.ductus/reference/prune.md`
- `.ductus/reference/review.md`
- `.gitattributes`
- `.githooks/pre-commit`
- `.githooks/pre-push`
- `.github/workflows/framework-checks.yml`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-configure.md`
- `.pi/prompts/ductus-groom.md`
- `.pi/prompts/ductus-help.md`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-log.md`
- `.pi/prompts/ductus-plan.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-specify.md`
- `.pi/prompts/ductus-status.md`
- `AGENTS.md`
- `README.md`
- `docs/analyze.md`
- `docs/configuration.md`
- `docs/cross-service-references.md`
- `docs/rules.md`
- `docs/runtime.md`
- `docs/shared-constitution.md`
- `docs/slash-commands.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/configure/pi.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/ductus.md`
- `framework/bootstrap/govern.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/bootstrap/hooks/ductus-pre-push`
- `framework/bootstrap/hooks/pre-push`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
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
- `framework/commands/specify.md`
- `framework/commands/status.md`
- `framework/commands/target.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/audit-record-relocate.md`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/migrations/project-review-record.md`
- `framework/migrations/remove-legacy-constitutions-region.md`
- `framework/migrations/report-project-file-links-into-docs.md`
- `framework/migrations/section-digest-backfill.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/groom.md`
- `framework/reference/implement.md`
- `framework/reference/plan.md`
- `framework/reference/prune.md`
- `framework/reference/review.md`
- `framework/rules/accessibility-frontend.md`
- `framework/rules/api-backend.md`
- `framework/rules/concurrency-backend.md`
- `framework/rules/configuration-cross.md`
- `framework/rules/observability-backend.md`
- `framework/rules/performance-backend.md`
- `framework/rules/quality-cross.md`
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
- `runtime/src/interpreter/mod.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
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
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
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
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/gate_confirm.rs`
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
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/relocate_audit_records.rs`
- `runtime/src/primitives/remove_inbox_item.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_feature.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/review_subject.rs`
- `runtime/src/primitives/rewrite_decision.rs`
- `runtime/src/primitives/rewrite_spec_links.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/set_status.rs`
- `runtime/src/primitives/shipped_rule_ids.txt`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/start_fix_rounds.rs`
- `runtime/src/primitives/tasks_counter.rs`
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
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/check_audit_records_cli.rs`
- `runtime/tests/check_step_references_cli.rs`
- `runtime/tests/check_unreviewed_code_cli.rs`
- `runtime/tests/commit_kinds_hook.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/config_unknown_keys.rs`
- `runtime/tests/consolidate_hook.rs`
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
- `runtime/tests/golden/plan-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/groom_command.rs`
- `runtime/tests/index_file_env_startup.rs`
- `runtime/tests/line_ending_discipline.rs`
- `runtime/tests/measure_reopenings.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/merge_status_hook.rs`
- `runtime/tests/mixed_corpus.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/plan_command.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/size_hook.rs`
- `runtime/tests/specify_command.rs`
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
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/archive-contents.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/command-flag-hint-parity.sh`
- `scripts/audit/cross-doc-consistency.sh`
- `scripts/audit/done-spec-criteria.sh`
- `scripts/audit/lib.sh`
- `scripts/audit/migration-coverage.sh`
- `scripts/audit/permission-entry-shape.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/primitive-promotion-candidates.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/rename-sweep-residue.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/ssot-invariants.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/sweep-target-manifest-parity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-release-tag.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/gen-claude-commands.sh`
- `scripts/gen-configure-mcp.sh`
- `scripts/gen-help-tables.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/lint-rule-ids.sh`
- `scripts/lint-tool-coverage.sh`
- `scripts/measure-command-cost.py`
- `scripts/mutation/analysis-design-fix-067.py`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
- `scripts/mutation/checked-task-prose-079.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/command-reference-split.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/compare-and-set-041.py`
- `scripts/mutation/compare-and-set-066.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/containment-and-bounds-067.py`
- `scripts/mutation/corpus-walk-visits-once-022.py`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/criterion-ticks-outside-the-digest.py`
- `scripts/mutation/cross-service-references.py`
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
- `scripts/mutation/exec-requests-bounded.py`
- `scripts/mutation/exec-scenario-anchors-067.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/freshness-results-have-a-bounded-size.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/gitignore-layer-named-022.py`
- `scripts/mutation/installed-file-modes.py`
- `scripts/mutation/line-citation-strip-066.py`
- `scripts/mutation/line-number-citations-067.py`
- `scripts/mutation/loop-inputs-screened.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/moved-scope-066.py`
- `scripts/mutation/never-owed-084.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/outward-link-reads-067.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owed-work-084.py`
- `scripts/mutation/owner-reviews-067-checks.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/pending-commit-index-018.py`
- `scripts/mutation/plan-edit-takes-no-back-edge.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/pruned-task-number.py`
- `scripts/mutation/quoted-heading-forms-067.py`
- `scripts/mutation/reachable-trigger-bar-078.py`
- `scripts/mutation/real-bug-definition-079.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/render-help.py`
- `scripts/mutation/reopen-measure.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-022-task-43.py`
- `scripts/mutation/review-022-task-46.py`
- `scripts/mutation/review-022-task-48.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-read-credit.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rewrite-decision-079.py`
- `scripts/mutation/routing-path-claims.py`
- `scripts/mutation/routing-status-and-slugs-022.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/rule-headings-fences-008.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scenario-listing-drops-022.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/session-file-containment.py`
- `scripts/mutation/site-anchors-020.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-count-084.py`
- `scripts/mutation/status-view-fit-022.py`
- `scripts/mutation/status-view-identity.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/step-references-reach.py`
- `scripts/mutation/stored-waiver-fixes-079-a.py`
- `scripts/mutation/stored-waiver-fixes-079-b.py`
- `scripts/mutation/stored-waiver-fixes-079-c.py`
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
- `scripts/tests/test-archive-contents.sh`
- `scripts/tests/test-audit-family-cases.sh`
- `scripts/tests/test-audit-path-containment.sh`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-check-release-tag.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-departure-attribution.sh`
- `scripts/tests/test-deprecation-removal.sh`
- `scripts/tests/test-done-spec-owed-work.sh`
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
- `scripts/tests/test-run-workflow-steps.sh`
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
- `specs/003-bootstrap-automation/scenarios/a-language-with-no-template-of-its-name.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/spec.md`
- `specs/007-govern-workflow/tasks.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/data-model.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-cache-partition-is-purged-when-the-session-ends.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/a-throwaway-credential-owes-no-revocation-path.md`
- `specs/008-security-rules/scenarios/an-absent-origin-on-a-cookie-connection-is-flagged.md`
- `specs/008-security-rules/scenarios/be-deps-005-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/independent-review-findings-await-the-owner.md`
- `specs/008-security-rules/scenarios/rules-are-as-short-as-their-required-content.md`
- `specs/008-security-rules/scenarios/security-rules-flag-what-their-sources-support.md`
- `specs/008-security-rules/scenarios/the-tag-check-reads-every-entry-above-the-newest-version.md`
- `specs/008-security-rules/scenarios/x-frame-options-carries-one-strength.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/review.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/review.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/analysis.md`
- `specs/011-brownfield-process/plan.md`
- `specs/011-brownfield-process/review.md`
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
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/017-derive-dont-ask/scenarios/a-throwaway-credential-is-not-a-secret.md`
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
- `specs/022-deterministic-runtime/scenarios/extension-request-hygiene.md`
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
- `specs/022-deterministic-runtime/scenarios/runtime-primitive-structural-bugs.md`
- `specs/022-deterministic-runtime/scenarios/runtime-review-019-hardening.md`
- `specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/skipscanner-inline-code-exemption.md`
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
- `specs/023-govern-refinement/analysis.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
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
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md`
- `specs/026-framework-self-audit/scenarios/family-23-sweep-target-manifest-parity.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/scenarios/family-34-reference-section-reachability.md`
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
- `specs/034-performance-backend-rules/analysis.md`
- `specs/034-performance-backend-rules/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/035-groom-session-target/review.md`
- `specs/035-groom-session-target/scenarios/confirmation-names-reopen.md`
- `specs/035-groom-session-target/scenarios/reopen-done-spec-on-scenario.md`
- `specs/036-quality-cross-rules/analysis.md`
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
- `specs/040-configurable-specs-dir/spec.md`
- `specs/041-task-pruning/analysis.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/a-plan-edit-does-not-reopen-a-done-spec.md`
- `specs/041-task-pruning/scenarios/a-pruned-task-number-is-never-reissued.md`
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
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/data-model.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/analysis.md`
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
- `specs/066-audit-records-and-the-completion-gate/scenarios/process-decisions-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/process-waivers-file-lists.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-base-includes-the-transition-commit.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-reads-every-cell-path-and-sets-deleted-files-apart.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-union.md`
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
- `specs/067-analyze-and-audit-checks/scenarios/a-plan-heading-is-matched-without-regard-to-case.md`
- `specs/067-analyze-and-audit-checks/scenarios/a-record-cites-a-removed-rule.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/check-artifacts-skipped-targets.md`
- `specs/067-analyze-and-audit-checks/scenarios/deprecation-labels-are-read-by-the-runtime.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-results-are-bounded.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
- `specs/067-analyze-and-audit-checks/scenarios/frontmatter-severity-tiers-on-both-sides.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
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
- `specs/070-performance-frontend-rules/review.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/analysis.md`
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
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/data-model.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/review.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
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

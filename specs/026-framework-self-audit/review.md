---
spec: 026-framework-self-audit
last-run: 2026-12-09T22:21:14Z
reviewed-against: af8526e7454f076d50c61f886ef15712eda3d168
diff-base: f2926462442f3216dd2b20da3600f2a6680d2cb3
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 16
scope: 17
unread:
  - runtime/CHANGELOG.md
excluded: 976
contract-breaks: 0
skipped-passes: []
fix-rounds: 2
re-reads: 2
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  scenarios/audit-ci-hard-gate.md: 8329ffba17c640b603ede2b1edcbe57c311df81bb41f0d25f429a0973e0c3f7b
  scenarios/audit-script-refactors.md: 4d4a93fd968898006fa4780beb8088e48616ed1ceae54574ac38a3a02ad9583b
  scenarios/families-follow-the-command-reference-split.md: 0d900d455decf8f126bdf8ef6da61284ca98641cfbfe89ac334e80f22df7e63c
  scenarios/family-10-migration-coverage.md: a535ac8c1e4dce26084c03066fc88978f0668f05e15f3600d87dbb6bf85ecf9a
  scenarios/family-17-contract-binding.md: 1ab3dfbc5c53ca5ab082b587a299b1951c8dd3c3e29148db5ed3a5df50903faf
  scenarios/family-18-marker-list-parity.md: bf5df40bc85e642ad68e419e45844077d10b86bda39e0619ea30a305092b950f
  scenarios/family-22-adopter-shell-behavior.md: 05f8082326c305494dd8c592cf821039eb66025eff4acc54001c190fbbeb3f95
  scenarios/family-23-sweep-target-manifest-parity.md: 228c1c0b2b58085112acc7c88037bc7aad74b0933253cc1f3d6ae632f3288ed5
  scenarios/family-24-rename-sweep-residue.md: 3b70ff8b57ef5bbd117ce0bd29752dd15a481d07e28a3fc3505671a2e6507cea
  scenarios/family-25-unbalanced-inline-markup.md: bddc8f9f37f21e3404f24bf77f732d2adc591faa76038983b3b44a41e640e1c6
  scenarios/family-26-broken-relative-links.md: 9e03cfe250dbffe6128229b1bb064c8b574b61ead93ed1ce5fd2fe12ec8e615d
  scenarios/family-27-done-spec-unchecked-criteria.md: 251cc4c2713d15d3c30f62e52d6f9434821906c12ce03a1b9f3aa59109a9fe22
  scenarios/family-28-audit-family-registry-parity.md: 8d676f9918c4ea0efb0310217827dad1544d6bfc49ae584117e685c821475099
  scenarios/family-34-reference-section-reachability.md: 2e27857310f2c77e7e87dd8028c537978b0cdbce8f0eec87a6287538b7b98e29
  scenarios/family-34-step-reference-integrity.md: e1f685d29573931d5c1d08fab8686cc2442d1c8dfed2f19c5548ca355ed9d40c
  scenarios/family-35-manifest-destination-links.md: 28297923f8f5f4ec6833696028c4076e247cfadb3d945b0a2446acc18237cc11
  scenarios/family-36-self-url-resolution.md: e4c14882f66a90cee309b539ffe60ecfeef564eb7ad024ab39a537314c0e051f
  scenarios/family-39-shipped-anchor-resolution.md: 1be796138c1ae44d8950577a285215a7c31d6bea4b38cfe29fac83c6f7aa038a
  scenarios/family-40-deprecated-rules-are-removed-on-time.md: 331fb9f85cb355d2c950d87384988010b212ea7aad4acc6e1d884560d0cade61
  scenarios/host-namespace-parity.md: e8a67c95e2e596cf9a231bbfa26545c4beee96af1a043fd83608899e16087790
  scenarios/link-check-consolidation.md: edaa15335c49241c5565a0b4063a3f59a5233b5b4a0c6362cbe9f4356b82812f
  scenarios/readme-command-parity.md: 899fdc8ebb306541496892772ec4540b4be968aed55ee366c87185cdcc5304b6
criteria-judged: 23
criteria-met: 23
criteria-verdicts:
  - label: AC1
    digest: 23a70438cc888f9419c64cb161b525b850a3763738b717de3b69ae2e86c4901a
  - label: AC2
    digest: 72014a4b14be3a8b0cdda97a87ad7f6421a3a1b75d70e9400d9898235c2ef7b2
  - label: AC3
    digest: 592fb7b7d3a4a8dbd86be3e94e056fef6377c8573eb6d009b2d522d30e50204a
  - label: AC4
    digest: ff624ee18cbc43a43551a3cff5b551eb365477eb184b483c18438ac9cfd151eb
  - label: AC6
    digest: 935396562e7cd2b13d16b9af7c3ebc4a70daadf612524275ed8047cf8741704b
  - label: AC7
    digest: 826ac1eca5da6b2d6e30afeef74b628252e79dc4cb2a5175a34633fea0cf770e
  - label: AC8
    digest: b095645cb7e10127874b03e8343e0e86213550a3879ef9fa30681745d3a89eed
  - label: AC9
    digest: ee333e2c4000bd6acde70f8b67f9c9a43452c6cdaaed01fde8b1c0ed63817fb3
  - label: AC10
    digest: 4c39845ed6ee519368ce880451a78d378b8d3dfb2ee1b51085392f8f68dfd977
  - label: AC11
    digest: a2077d3070e58ea853efabbc00ba2e514e3f87e7b6b4fa734ec7a05d721942ff
  - label: AC12
    digest: 97222287dedd4b94f0a0a54a644ebe2a773011381f78e2b2ec052728bdeef518
  - label: AC13
    digest: 16939c62541a43ddf987645b5ac99bc78c102197fd71811fb8d0363c043ddf0e
  - label: AC14
    digest: 07341bd8d9c3ca90ead816b7b021b03553a11a143cc26dd8c9c8406a95be05d3
  - label: AC15
    digest: 014ff1e0fa93c674dd6d8992b34570ee7391b4c9cc139fdace9d2e357280e6f9
  - label: AC16
    digest: 8a53ed82a33f4a2b122185d941a00fe2d3fb42efd2d60104675c91915c7e75a5
  - label: AC17
    digest: 4f70def5b34b1b32e583107abf28834f72f66c574fee0aab3c6ac0e17e59baf2
  - label: AC18
    digest: 3fa7b999f4ed147a8297a1817fd2a0cad9d2dd6e3313197a4b9e825762946a13
  - label: AC19
    digest: 1f6a8af802e79ef7599ba13e961737637aa8798c6c63a06f40404a4f312e30d8
  - label: AC20
    digest: 6cb20ba49b4fa2473bcef878d4fcf6635e42002d4ac3a850fc621ea813e0d38b
  - label: AC21
    digest: c5dd76b3a932dbd1c76a03932a1199e3a58b4c723435ba231a1bae8e53ebe174
  - label: AC23
    digest: 6ff370c560786a715104db58e38f1f3caadab9215cf0c51ed7fb5d963895e8d2
  - label: AC24
    digest: 9c227418a4f54100f44ec7f2420c1fdc2af7e00dfcfeff26b60e9966b366357a
  - label: AC26
    digest: 498b109b19cb6821ebf2cbb3896eadcc1a2344f3d39d288b7616ddc214833648
blocking: false
dispositions:
  fixed: 13
  deferred: 0
  waived: 8
  undispositioned: 0
decisions:
  - key: "other: BE-ERR-002's Verification reaches a request-response protocol a process serves over its stdio, while AGENTS.md's gotcha says BE-ERR-002's correlation ID never fires against the runtime and an MCP tool error carries no code — `AGENTS.md`"
    outcome: waived
    reason: "Not mechanical, and 077's review waived the same tension by the rule: AGENTS.md's gotcha is this repository's reading of the rule against its own local runtime, naming the parts that assume a deployed service, while the rule states what an adopter's API owes, and the two meet at the gotcha's 'Name the boundary first'."
    decided-at: 2026-11-10T14:03:43Z
    decided-by: andy@stone.dev
  - key: "other: framework-checks step (m) tests the pins check on fixtures only, so a pull request adding a tag-pinned uses: merges green until the weekly run reports it — `.github/workflows/framework-checks.yml`"
    outcome: waived
    reason: The owner chose the weekly currency check as the pins' update process (022 task 3, option c); a per-pull-request pin lint is not part of it and would be its own decision.
    decided-at: 2026-11-10T14:03:43Z
    decided-by: andy@stone.dev
  - key: "other: runs-on: ubuntu-latest is mutable and now supplies framework-checks' Node too — `.github/workflows/framework-checks.yml`"
    outcome: waived
    reason: The owner chose the runner image's Node (022 task 3, option a), and a GitHub-hosted image has no immutable reference to pin.
    decided-at: 2026-11-10T14:03:43Z
    decided-by: andy@stone.dev
  - key: "other: verify-installer ignores a Retry-After of 2^63 or more and reads a redirect hop's Retry-After when the final hop sends none — `.github/workflows/runtime-release.yml`"
    outcome: waived
    reason: an out-of-range value falls back to the jittered wait, and GitHub's release-asset redirect sends no Retry-After, so neither changes a run
    decided-at: 2026-11-10T14:03:43Z
    decided-by: andy@stone.dev
  - key: "security: `audit.md` step 1 and `analyze.md`'s drift check send the agent to `.ductus/bin/ductus run-generator`, which the seeded `Bash(.ductus/bin/ductus *)` allow runs with no prompt until 022 task 18 narrows it — `framework/commands/audit.md:31`"
    outcome: deferred
    target: specs/022-deterministic-runtime/tasks.md
    decided-at: 2026-11-10T14:03:43Z
    decided-by: andy@stone.dev
  - key: "convention: Family 16's reference arm is not section-scoped and duplicates Family 35's row parser — `scripts/audit/installer-command-parity.sh`"
    outcome: waived
    reason: "contrived: no framework/reference row exists outside Shared Files (owner decision, 2026-10-26)"
    decided-at: 2026-11-10T14:03:43Z
    decided-by: andy@stone.dev
  - key: "note: the check-artifacts skipped-worklist entry's pointer is approximate; no constitution section states its lead — `AGENTS.md`"
    outcome: waived
    reason: §spec-requirements is the nearest statement and the verbatim lead carries the rule; Family 38 matches by lead, not target
    decided-at: 2026-11-10T14:03:43Z
    decided-by: andy@stone.dev
  - key: other — the family-22 scenario says the fixture is built twice (default and configured root) and lists four assertions; adopter-shell-behavior.sh also runs cases for a too-old runtime (1b), a hung runtime (1c), a staged spec deletion (3), a project in a repository subdirectory through the outer hook (4) and the size-limit refusal (5). The scenario understates the family; nothing it says is false, and AC15 states the same subset. — `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md:59`
    outcome: waived
    reason: "an understatement, not a false claim: every behavior the scenario states holds, the extra cases are documented in the script's own case headers, and listing them in the scenario would add requirements rather than correct one. It is also a claim about the pipeline's own machinery under review."
    decided-at: 2026-11-14T01:00:10Z
    decided-by: rule
  - key: other — done-spec-criteria.sh counts a done spec as examined when its Acceptance Criteria heading is absent or spelled differently (the match is exact and case-sensitive), so the stderr line says N specs examined while one may have contributed no criterion. The header states this is deliberate (section completeness is /ductus:analyze's), and all 40 done specs at HEAD carry the exact heading (checked with grep over the tracked spec.md files). — `scripts/audit/done-spec-criteria.sh:113`
    outcome: waived
    reason: the header documents the boundary with /ductus:analyze, framework/templates/spec/spec.md scaffolds the exact heading, and no done spec at HEAD lacks it; the stderr message quantifies specs examined rather than asserting every criterion was seen, which QUAL-CLAIM-001's Not flagged clause covers. It is also an observation about the pipeline's own audit machinery.
    decided-at: 2026-11-14T01:00:10Z
    decided-by: rule
  - key: other — the audit-script-refactors scenario's Context says flush_step 'reads and mutates seven caller-scope variables' and then lists five names plus `drift`, which is six. — `specs/026-framework-self-audit/scenarios/audit-script-refactors.md:12`
    outcome: waived
    reason: Context quoting a 2026-05-18 review finding about code that no longer exists (flush_step is gone, report_step is pure, which the Behavior records and the script confirms); the count cannot be re-derived against the pre-refactor source the finding read, and correcting it changes no requirement.
    decided-at: 2026-11-15T18:19:24Z
    decided-by: rule
  - key: other — the family-22 scenario's reworded sentence says the orchestration cases' stub 'records its invocation', while install_stub also simulates the dependency derivation (it rewrites the seeded spec on `derive-dependencies --write`), which assertions 3 and 4 depend on. The script's header states both. — `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md:66-69`
    outcome: waived
    reason: The sentence is accurate as far as it goes and its purpose is the contrast with the project-file cases, which drive the real runtime; the simulation is stated in adopter-shell-behavior.sh's header, and adding it to the scenario edits a requirement sentence for no behavioral difference.
    decided-at: 2026-11-15T18:19:24Z
    decided-by: rule
  - key: other — the family-36 scenario's 'Three findings, because three repairs differ' and AC24's enumeration list unresolved, blob-names-dir and tree-names-file, while the family now also reports `outside`, `file-outside` and `unreadable`; the two new kinds are stated in the next paragraph, not in that list. — `specs/026-framework-self-audit/scenarios/family-36-self-url-resolution.md:27-34; specs/026-framework-self-audit/spec.md:148`
    outcome: waived
    reason: The three-finding list is the repairs for a path inside the repository and still holds as written; the new kinds are specified in the Behavior paragraph that follows, and AC24 says those three are distinct, not that they are the only kinds.
    decided-at: 2026-11-15T18:19:24Z
    decided-by: rule
  - key: "other — in scripts/audit/adopter-shell-behavior.sh (outside 026's review scope, read as a check of the Family 22 claim) project_file_fixture links `\"$ROOT/$bin\"`, and `ductus_bin`'s third tier returns an absolute PATH result, giving `$ROOT//abs/path`, a broken link that surfaces as the 'no runtime reachable' finding. The claim edited by 55a96825 (a runtime they cannot reach is a finding) holds: the failure is loud, only its message is misleading. — `scripts/audit/adopter-shell-behavior.sh:503`"
    outcome: waived
    reason: Not an entry in 026's review scope, and the pipeline's own machinery observed while reviewing framework work, which AGENTS.md waives; the case needs a runtime found only on PATH, which this repository never has (the release build is tier 2).
    decided-at: 2026-11-15T18:19:24Z
    decided-by: rule
  - key: "other — reuse: the file-form read of a `lists-file` is now carried by four embedded-python copies (`scripts/audit/lib.sh` spec_corpus, `broken-relative-links.sh`, `manifest-destination-links.sh`, and `step-reference-integrity.sh`), each with its own key set and precondition wording. — `scripts/audit/step-reference-integrity.sh:116`"
    outcome: waived
    reason: Pipeline machinery. Each family's python is embedded in its own script by the README contract (families keep their own renderer, and an apostrophe-free `python3 -c` string cannot import a shared module); the copies differ in the keys they require and the message they name, and a shared helper would be a new feature, not a defect in 026's change. The four copies read the lists the same way (missing list halts, never reads as none), which is the property that matters.
    decided-at: 2026-11-15T19:09:11Z
    decided-by: rule
  - key: other — the lists file sits under `.ductus/results/check-step-references/all-specs/`; `all-specs` is the key 080's data model gives a corpus-wide spec result, while this primitive's subject is command sources and two bootstrap files, not the spec corpus. Mutant M10 and the unit test pin the segment. — `runtime/src/primitives/check_step_references.rs:145`
    outcome: waived
    reason: "a naming choice with no behavioral effect: the key only separates one primitive's list files, a caller reads the path from lists-file, and the whole-corpus key is how the other corpus-wide primitives key theirs"
    decided-at: 2026-11-15T19:09:11Z
    decided-by: rule
  - key: other — the family-34 scenario's Context says 'the 33 existing `/audit` families'; the framework has more families now. — `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md:19`
    outcome: waived
    reason: the sentence is the account of the 054 incident at the time Family 34 was introduced, when 33 families existed and Family 34 was the next; it is a dated historical account, not a claim about the present, as the scenario's other counts carry their dates
    decided-at: 2026-11-15T19:09:11Z
    decided-by: rule
  - key: other — specs_root in lib.sh reads only .ductus/config.toml and takes the first double-quoted specs-root line in the file whatever its table, while the runtime's Paths::load resolves the key from the newest existing tier of the three-tier CONFIG_CHAIN and parses TOML (a single-quoted literal string or a key outside [paths] would differ). Families 7, 8, 27 and 37 would then name a directory other than the runtime's; containment still holds because the built path is contained, but the comparison reads the wrong tree. — `scripts/audit/lib.sh:123`
    outcome: waived
    reason: "no real bug under AC34: only a hand-written config with a single-quoted or misplaced specs-root reaches it, and this repository sets none; the agent's recommendation, applied under the operator's delegation, 2026-12-09"
    real-bug: true
    decided-at: 2026-12-09T02:39:27Z
    decided-by: andy@stone.dev
  - key: "other — a glob is expanded before its matches are contained when the symbolic link sits inside the pattern: Family 10b with target_paths framework/*/x.md and framework/link pointing at an outside directory holding x.md reports 'matched framework/link/x.md, which resolves outside the repository and was not probed', yet the shell's expansion had already tested that outside path for existence; Family 17's '*/' glob over .claude/commands likewise tests an outward link for being a directory before admit reports it. Both reported the link and neither read or opened anything outside, as fixtures showed; the plan's wording is 'the pattern is contained before it is expanded and each match after', which both meet. — `scripts/audit/migration-coverage.sh:145`"
    outcome: waived
    reason: the plan decision contains the pattern before expansion and each match after, as both families do, and the expansion's existence test opens and reads nothing; the finding is reported either way. Closing it would replace the shell glob with a readdir walk, a new design the plan does not ask for.
    decided-at: 2026-11-15T21:14:46Z
    decided-by: rule
  - key: "other — reuse: the 'contained; case $? in 1) report and continue; 2) containment_unchecked and exit' block is written out nine times across the six scripts of this half (Family 10 four times, one each in 7, 8, 12 and 35a) and wrapped once as admit in Family 17, so a change to the three-way contract is nine edits plus admit; the simplicity pass found nothing else (no dead branch, no unneeded constant). — `scripts/audit/migration-coverage.sh:74`"
    outcome: waived
    reason: each site reports a different location, message and fix and continues a different loop, so a shared helper would take five arguments and exit the caller from inside a function, which admit does for one family; the plan decision does not require it, and the S case in scripts/tests/test-audit-path-containment.sh checks every site by itself.
    decided-at: 2026-11-15T21:14:46Z
    decided-by: rule
  - key: "other — Family 26 delegates to check-corpus-links, which tests a lexically inside link target with exists() on the unresolved path (check_corpus_links.rs, comment at 476: never canonicalized), so a link target that is a symbolic link out of the repository is probed by following it. The family hands the primitive no path, which the plan decision's primitive clause covers, and the lexical rule is deliberate so a corpus answers the same in two checkouts. Read in part (lines 470 to 500 only); not in this half's table. — `runtime/src/primitives/check_corpus_links.rs:484`"
    outcome: waived
    reason: the primitive is the runtime surface 067 owns, its lexical resolution is a stated design choice, and the plan decision scopes the rule to paths a family hands a primitive or receives from one
    decided-at: 2026-11-15T21:14:46Z
    decided-by: rule
  - key: "other - reuse: three ATX heading scanners (`parse_atx_heading`, `heading_lines`, `atx_headings`) serve this primitive's two halves and disagree on a closing-hash heading — `runtime/src/primitives/tool_loading.rs` — `runtime/src/primitives/tool_loading.rs`"
    outcome: waived
    reason: "no real bug under AC34: no written requirement makes headings follow CommonMark, and where it fires the effect is a task title's wording; the agent's recommendation, adopted by the operator, 2026-12-09"
    real-bug: true
    decided-at: 2026-12-09T02:41:17Z
    decided-by: andy@stone.dev
  - key: bug - sections are reached by heading text, so two `##` sections with the same text in one reference are judged as one — `runtime/src/primitives/check_step_references.rs` — `runtime/src/primitives/check_step_references.rs`
    outcome: waived
    reason: A citation names a section by its heading text, so two same-text sections cannot be cited apart by any step; no shipped reference holds a duplicate `##` heading (checked over `framework/reference/*.md`), so it is a latent false negative with no instance.
    decided-at: 2026-11-20T00:35:00Z
    decided-by: rule
  - key: "other: the ownership-walk paragraph on a name that is not UTF-8 is copied onto three result fields (`ProcessWaiversResult`, `ProcessDecisionsResult`, `PruneReviewSummary`) — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: each copy is a field's own served description in the tool schema and --help, three separate tool contracts; a pointer would remove what the field means from its schema
    decided-at: 2026-12-09T22:21:14Z
    decided-by: rule
  - key: "other: the audit-ci-hard-gate scenario's Gate flip line is imperative though the flip has shipped — `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`"
    outcome: waived
    reason: the line states the scenario's requirement and the Shipped paragraph directly after it records the flip done; no claim is false
    decided-at: 2026-12-09T22:21:14Z
    decided-by: rule
  - key: "other: the family-27 scenario describes the family's own parse and omits the `tasks.md` box and unjudged-spec reports it now makes through `check-owed-work` — `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`"
    outcome: waived
    reason: every behavior it states holds through the primitive, and 026's 084 signpost records the move; listing the further reports would add requirements rather than correct one
    decided-at: 2026-12-09T22:21:14Z
    decided-by: rule
  - key: "other: the family-22 scenario gives the hook's staged-spec shape as `NNN-slug/spec.md`, narrower than the directory forms the hook accepts — `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md`"
    outcome: waived
    reason: "an understatement, not a false claim: the sentence's point, that no configured spec root is interpolated, holds, and parse_feature_dir's grammar owns the directory forms"
    decided-at: 2026-12-09T22:21:14Z
    decided-by: rule
---

# Review — 026-framework-self-audit

## Summary

Window `f2926462` to `af8526e7` (base-source `last-review`), run in a clean worktree of `origin/main` with the HEAD binary. The scope resolves 18 entries; the record's `scope` leaves out this record itself.

By the operator's decision (the agent's recommendation, adopted by the operator, 2026-12-09), the passes read these whole, and they are the 16 examined:

- `runtime/src/schema/primitives.rs`, split at `PruneProjectArgs` across two parts;
- `runtime/src/schema/descriptions.rs`, every long line folded;
- `runtime/src/main.rs`;
- 026's `spec.md`, `plan.md`, `analysis.md` and `tasks.md`, and its nine in-scope scenarios.

They read `runtime/CHANGELOG.md` at `## [Unreleased]` alone (35,193 of 752,026 bytes): its released history is published notes, which stay as written, so it is the one unread entry.

Four passes parts each ran all five passes over the five loaded rule files (233,270 bytes, read whole) and `AGENTS.md`'s Gotchas to Design Principles, beside one slice:

- `primitives.rs` lines 1-6097;
- `primitives.rs` lines 6098 to the end;
- `descriptions.rs` and the CHANGELOG's `[Unreleased]`;
- `main.rs` and the artifacts.

The two `primitives.rs` parts checked the doc comments' enumerations, orderings and promised refusals against the code. They did not check each primitive's behavior behind every doc comment.

Two criteria parts judged AC1 to AC12 and AC13 to AC26, reading each family script a criterion names and driving it in a `git clone --local` copy, with each failure mode the criterion claims broken on purpose. Both checked that no criterion, and no scenario a claim rests on, still asserts the rule-file fence parse from before 008's task 52. `framework/reference/audit.md` and `scripts/audit/README.md` were read at the entry lines the criteria name, and the entry format was driven by mutation.

Fixed in the run by the rule, and re-judged by the parts over each fix diff:

- stale task citations: 22 in `primitives.rs`' doc comments, 7 in `main.rs`, and the spec's, the plan's and two scenarios';
- finished edits stated in the present tense;
- method-less and dated counts;
- the plan's Family 4 design;
- the family-23 coverage example.

The doc-comment fixes changed no code: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and the whole `cargo test --no-fail-fast` pass on the fixed tree.

The fix rounds' re-readers read each changed file whole but `primitives.rs`, read at each changed item with a whole-file search for what the round fixed.

Four stored decisions on in-scope scenarios still stand, each re-fired under its key with its stored outcome. Seven are dropped as other specs', and eighteen on files outside the scope are retained.

Dropped as false positives, recorded nowhere: a QUAL-GROUND-001 finding on the descriptions' literal 50,000. The rule's Not flagged clause gives a configuration value to `CFG-ENV-003` and `CFG-ENV-008`.

Outside the scope, named and recorded nowhere:

- `scripts/audit/rename-sweep-residue.sh` exits 0 over a worktree missing every tracked markdown file. Normal use cannot reach this, so AC17 is judged met.
- Family 9 halts loudly when `framework/runtime-tools.txt` yields no name.
- The same stale task citations stand in runtime files outside this scope, such as `runtime/src/host.rs`, `interpreter/mod.rs`, `payload.rs`, `dashboard.rs` and `merge_managed_block.rs`, whose module docs also name the retired shim.

Seven rule files are judged by analysis alone and were not loaded.

2 fix round(s): 2 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

65 of 1150 commits in the window left a path to no spec.

23 of 23 acceptance criteria judged met.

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

- AC1 — met: framework/commands/audit.md exists (Instructions step 1 runs scripts/audit/run-all.sh, no session target) and .claude/commands/ductus/audit.md is tracked, differing only by the generator's ToolSearch hint line.
- AC2 — met: Families 1,2,4-9 each have a script run by scripts/audit/run-all.sh; lib.sh emit prints 'FAMILY | LOCATION | MESSAGE | SUGGESTED-FIX' with no severity column (driven: every family finding I provoked rendered 4 columns); ssot-invariants.sh never calls emit.
- AC3 — met: scripts/audit/cross-doc-consistency.sh guard_1b/sub_1b/guard_1c/sub_1c; driven in a clone: a sixth diagram state, a missing section marker, a README reorder, a dropped back-edge in the constitution and an amend.md stripped of both back-edge phrasings each gave a finding and exit 1, clean exit 0.
- AC4 — met: scripts/audit/manifest-parity.sh; driven: duplicated end marker, swapped markers, stray mcp__ductus__ bullet, emptied extraction and missing file each exit 1 with a finding; clean run exit 0 with 'examined 79 MCP entr(ies)' on stderr; pi.md holds no mcp__ductus entry.
- AC6 — met: scripts/audit/placeholder-roundtrip.sh; driven: .claude/, /ductus: and `ductus:` in a command, {cli-config-dir}, $ARGUMENTS and .pi/ in a reference, and a broken Agent Registry column header (empty derivation) each a finding, exit 1; clean exit 0.
- AC7 — met: scripts/audit/template-alignment.sh holds judged_blocking_sections hardcoded and guard_judged_set; driven: a new '(blocking)' or '(hard fail)' heading, a renamed judged heading and no extractable headings each a finding, a heading inside a fence ignored, and a template missing Open Questions or Done when a finding.
- AC8 — met: scripts/audit/ssot-invariants.sh writes the exact skip line to stderr and exits 0 (run-all.sh passes it through, seen in a full run); scripts/audit/README.md and framework/reference/audit.md list Family 6 as detecting nothing; plan.md has the 'Known limitation: SSOT curated list grows by author discipline' heading.
- AC9 — met: scripts/audit/sibling-coupling.sh; driven with fixture specs 901 (in-progress) and 902 (draft): mutual links plus a shared plan.md Affected Files row emit a finding naming both specs and the row; a one-way link, no overlap, a done spec and a 'Why split from alpha:' entry each exit 0.
- AC10 — met: scripts/audit/introducing-drift.sh carries the literal RENAMED_TOKENS list; driven with a done fixture: backticked `/capture` and `govern` flagged with a suggested rewrite, the blockquote line and plain /ask not flagged, the file-scope marker skips it, a non-done spec skipped; no tense logic present.
- AC11 — met: scripts/audit/primitive-promotion-candidates.sh; driven: an added prose-only numbered step in plan.md is flagged, a step with `read-section`, an <!-- llm: --> marker or the ignore-promotion line above is not; a prose step added to legacy-listed amend.md is skipped, and flagged once the entry is removed from runtime/legacy-prose-commands.txt.
- AC12 — met: scripts/audit/run-all.sh drift handling; a full run in a clone exited 0 with empty stdout; in a scratch tree of stub families a finding gave exit 1 under a family header, a failing check-zero exit 1, and a non-executable script exit 1.
- AC13 — met: scripts/audit/lib.sh emit prints 'FAMILY | LOC | MSG | FIX' (4 columns, no severity) and run-all.sh run_check prints '=== label ===' only on a failing family; driven in a trimmed clone: families 23 and 24 broken gave headers and 4-column rows, clean families printed none, no audit.md written (git status).
- AC14 — met: framework/commands/audit.md has '## Boundary with `/ductus:analyze`' (feature-spec-scoped vs framework-scoped, never duplicate a check, maintainer-only); git history of that path (63 commits, --follow) never held a '## Notes' heading; audit is in scripts/maintainer-only-commands.txt.
- AC15 — met: scripts/audit/adopter-shell-behavior.sh: scaffold/install_stub build the .ductus/bin-only fixture, build_and_run runs at specs and features roots, asserts resolution/derivations/stale dep/unstaged; fixture failures go through fixture_failed; real-runtime project-file cases; clean run exit 0, hook hardcoding specs/ gave the 'features' unstaged finding (exit 1).
- AC16 — met: scripts/audit/sweep-target-manifest-parity.sh: clean run '14 entries, 40 manifest paths, manifest -> list' on stderr; driven: missing end marker, empty enumeration, empty Shared Files extraction and a list lacking framework/ are each findings, exit 1.
- AC17 — met: scripts/audit/rename-sweep-residue.sh: three classes flagged (modal+name, name+follower, name+possessive), 'ductus my-project', 'the ductus', quoted/code-span text not flagged; zero tracked md is a finding and the count is on stderr; but when md files are tracked yet all absent from the worktree it exits 0 with '0 markdown files examined' (see observations).
- AC18 — met: scripts/audit/unbalanced-inline-markup.sh: driven on AGENTS.md: odd backtick, odd ** and a wrapped bullet each reported with file:line, fenced odd backtick not reported, missing template is a finding, scope line on stderr.
- AC19 — met: scripts/audit/broken-relative-links.sh delegating to check-corpus-links --scope repository (runtime/src/primitives/check_corpus_links.rs checked_lines/link_targets/classify): depth error gave 'write ../../022-...', missing target gave 'name it in prose', fenced and code-span links skipped with correct line numbers, non-git tree gives a guidance finding, counts on stderr.
- AC20 — met: scripts/audit/done-spec-criteria.sh over check-owed-work --all: driven in a fixture: done spec with fenced unchecked box passes, in-progress spec with 'status: done' in body ignored, untracked done spec skipped and counted, AC7 and (unlabelled) criteria named with both repairs, zero done specs is a finding; scripts/tests/test-done-spec-owed-work.sh passes (13 cases).
- AC21 — met: scripts/audit/audit-family-parity.sh: all three sets derived; driven: dropped reference entry, de-registered run_check (both docs flagged separately), README ghost entry for spent Family 3, dropped README line with name still in Contract, no Scripts heading and unparseable reference entries are each findings; clean run 39/39/39.
- AC23 — met: scripts/audit/manifest-destination-links.sh: driven: dangling ../../specs link in a shipped rule is reported at its destination path specs/rules/quality-cross.md, ../constitution.md in a command source is reported while sibling/code-span/fenced are not, empty Shared Files table, empty command table, missing runtime and unparseable runtime output are each findings; both counts on stderr.
- AC24 — met: scripts/audit/self-url-resolution.sh: slug derived from codeload URL in framework/bootstrap/ductus.md (breaking it is a finding); driven: unresolved, blob-names-dir and tree-names-file reported separately, tag/sha pinned counted (2 pinned), {placeholder}, ellipsis and other-repo URLs not resolved; commit 96823ec0 cites the 32-URL count.
- AC26 — met: scripts/audit/shipped-anchor-resolution.sh: enumerates git ls-files framework/*.md plus spec/plan/scenarios from the runtime corpus and calls resolve-anchor; driven: unresolved marker, qualified and explicit-pair refs reported at file:line, spec plan.md covered, missing runtime, garbage runtime output, unreadable named doc, missing constitution and empty subject are findings, counts on stderr.

## Observations

- convention: doc comments cited tasks no `tasks.md` holds, 22 sites (022's 11, 32 and 42, 066's 22 and 27, 067's 32, 35 and 36, 080's 57), now each naming its spec — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention: doc comments narrated finished edits (`AppendTaskArgs.slug`, `ApplyManifestResult`, `CheckRuleIdsResult.examined`, `ReviewBlock`, `ReviewGateBlock::NotReviewed`, `RemoveInboxItemArgs` with a stale groom step number) — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention: `PruneTasksLine` carried a measurement with no method (842 task sections, 161,841 bytes, 60 specs), a copy of 041's data model — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- convention: `MergeManagedBlockArgs` and `MergeManagedBlockResult` described current behavior by the retired `merge-claude-md` shim — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- other: the ownership-walk paragraph on a name that is not UTF-8 is copied onto three result fields (`ProcessWaiversResult`, `ProcessDecisionsResult`, `PruneReviewSummary`) — `runtime/src/schema/primitives.rs` — **waived**: each copy is a field's own served description in the tool schema and --help, three separate tool contracts; a pointer would remove what the field means from its schema (decided by the rule)
- convention: comments cited tasks no `tasks.md` holds (022's 40, 44, 46 and 47, 067's 32 and 36), now each naming its spec — `runtime/src/main.rs` — **fixed** (decided by the rule)
- convention: a Resolved Question cited 026's task 2 for the flag `gen-claude-commands.sh --check`, now the commit that added it — `specs/026-framework-self-audit/spec.md` — **fixed** (decided by the rule)
- convention: the plan cited 022's tasks 42 and 45, described Family 4 by a `gov:` token and `grep -rn` the script does not use, and narrated the spec's status transitions — `specs/026-framework-self-audit/plan.md` — **fixed** (decided by the rule)
- convention: the audit-ci-hard-gate scenario stated the soft-launch mode and its edge case in the present tense, and a verification at HEAD as already confirmed — `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md` — **fixed** (decided by the rule)
- other: the audit-ci-hard-gate scenario's Gate flip line is imperative though the flip has shipped — `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md` — **waived**: the line states the scenario's requirement and the Shipped paragraph directly after it records the flip done; no claim is false (decided by the rule)
- convention: the family-23 scenario's Context was in the present tense, its prefix-coverage example named a `specs/` entry the list lacks, and 215 firings had no denominator — `specs/026-framework-self-audit/scenarios/family-23-sweep-target-manifest-parity.md` — **fixed** (decided by the rule)
- convention: the family-27 scenario counted 51 `done` specs with no date — `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md` — **fixed** (decided by the rule)
- other: the family-27 scenario describes the family's own parse and omits the `tasks.md` box and unjudged-spec reports it now makes through `check-owed-work` — `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md` — **waived**: every behavior it states holds through the primitive, and 026's 084 signpost records the move; listing the further reports would add requirements rather than correct one (decided by the rule)
- other: the family-22 scenario gives the hook's staged-spec shape as `NNN-slug/spec.md`, narrower than the directory forms the hook accepts — `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md` — **waived**: an understatement, not a false claim: the sentence's point, that no configured spec root is interpolated, holds, and parse_feature_dir's grammar owns the directory forms (decided by the rule)
- convention: the family-34 scenario's 15-of-19 count had no date, and it cited 026's task 6 — `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md` — **fixed** (decided by the rule)
- convention: the family-39 scenario stated 64 files and 515 references in the present tense with no commit — `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md` — **fixed** (decided by the rule)
- convention: the family-40 scenario stated a finished milestone in the present tense and cited 077's task 8 and 067's task 21 — `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md` — **fixed** (decided by the rule)
- other: the family-22 scenario lists the fixture's two roots and four assertions, fewer than the script's cases — `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md` — **waived**: an understatement, not a false claim: every behavior the scenario states holds, the extra cases are documented in the script's own case headers, and listing them in the scenario would add requirements rather than correct one. It is also a claim about the pipeline's own machinery under review. (decided by the rule)
- other: the family-22 scenario says the orchestration stub records its invocation, while it also simulates the dependency derivation — `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md` — **waived**: The sentence is accurate as far as it goes and its purpose is the contrast with the project-file cases, which drive the real runtime; the simulation is stated in adopter-shell-behavior.sh's header, and adding it to the scenario edits a requirement sentence for no behavioral difference. (decided by the rule)
- other: AC24 and the family-36 scenario list three self-URL findings, while the family also reports outside, file-outside and unreadable — `specs/026-framework-self-audit/spec.md` — **waived**: The three-finding list is the repairs for a path inside the repository and still holds as written; the new kinds are specified in the Behavior paragraph that follows, and AC24 says those three are distinct, not that they are the only kinds. (decided by the rule)
- other: the family-34 scenario's Context counts 33 existing audit families, a dated account of the 054 incident — `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md` — **waived**: the sentence is the account of the 054 incident at the time Family 34 was introduced, when 33 families existed and Family 34 was the next; it is a dated historical account, not a claim about the present, as the scenario's other counts carry their dates (decided by the rule)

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
- `.claude/commands/ductus/specify.md`
- `.claude/commands/ductus/status.md`
- `.claude/commands/ductus/target.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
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
- `.pi/prompts/ductus-specify.md`
- `.pi/prompts/ductus-status.md`
- `.pi/prompts/ductus-target.md`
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
- `framework/commands/review.md`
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
- `runtime/tests/check_unreviewed_code_cli.rs`
- `runtime/tests/common/mod.rs`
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
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/groom_command.rs`
- `runtime/tests/line_ending_discipline.rs`
- `runtime/tests/mcp.rs`
- `runtime/tests/measure_reopenings.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/merge_status_hook.rs`
- `runtime/tests/mixed_corpus.rs`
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
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/archive-contents.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/command-flag-hint-parity.sh`
- `scripts/audit/cross-doc-consistency.sh`
- `scripts/audit/done-spec-criteria.sh`
- `scripts/audit/lib.sh`
- `scripts/audit/migration-coverage.sh`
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
- `scripts/mutation/exec-scenario-anchors-067.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/freshness-results-have-a-bounded-size.py`
- `scripts/mutation/gate-body-questions-066.py`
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
- `scripts/mutation/plan-edit-takes-no-back-edge.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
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
- `specs/066-audit-records-and-the-completion-gate/scenarios/process-waivers-file-lists.md`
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
- `specs/067-analyze-and-audit-checks/scenarios/a-record-cites-a-removed-rule.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/deprecation-labels-are-read-by-the-runtime.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
- `specs/067-analyze-and-audit-checks/scenarios/frontmatter-severity-tiers-on-both-sides.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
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

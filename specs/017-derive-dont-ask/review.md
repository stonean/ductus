---
spec: 017-derive-dont-ask
last-run: 2026-12-09T16:57:15Z
reviewed-against: bec94ec363da93808e9fb9a87089ffe3f2dace06
diff-base: 49a075e0f1fb558bfa56a8249d1b05bcc729c92b
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 8
scope: 8
unread: []
excluded: 853
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 30770ede9012e6b91da2cc1517f40d9f6bd0543417b205130ea31c9fc51397a6
  scenarios/a-commit-stages-only-its-own-generated-files.md: 8626b701ad07371d0907c6a1a3a1ad4ee682c4d0d1622b3f503a76ae2bc189dc
  scenarios/a-path-list-commit-leaves-the-shared-index-current.md: 1a59a1d0bed2f9398efbdfbf00b6b6fa5ba01b071bfefe5711a2398d8a80ff75
  scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md: a131c3d5bf9bc771cbcb6a815028a9b73daae63f89eb9ba5addf79de5771c34a
  scenarios/a-throwaway-credential-is-not-a-secret.md: e2167e26e43b1d9f1d6d0a6fb47928594a4c9b41d25d3b55bea4988c1a1e8fa5
  scenarios/detect-dependency-cycles.md: 799b70962ea172c7d17b580e8b90ba0f9b19ed89139dac4353fb8afd8c2c91a8
  scenarios/generator-sync-claim-honesty.md: 5be65fb004623287403f9f61b9d13fe8a7b8079d623ff9cd70c85aebf6d0ee65
  scenarios/ranged-and-inventoried-config-values-from-any-source.md: 8a6671d9417b0183141f771c438c8a7d985b69b82b23e476e3bd2ec602a0e963
  scenarios/required-config-values-from-any-source.md: a42163d6d945a1387ee92b834ece04f4430c4adb2bbd996cc44a16644b4dc463
  scenarios/skip-prose-cross-references.md: 7b080b9a2cfad2635b704f7418143cae520a151601b6d2a66368b0811e4a3c43
  scenarios/the-adopter-ci-template-can-run.md: f294181444f3bd340d48df644da28f5181e8301531d6ec87276a8894a0961cf5
  scenarios/tracked-specs-not-worktree.md: 8963dd889477ab2eb887668b3535bf405b1eee1f80e01bfea57ae7d573f392e1
criteria-judged: 27
criteria-met: 27
criteria-verdicts:
  - label: AC1
    digest: a24272bc17701aa7bd5c2a9ef5da5cf70770c340c6019466752fde814b534738
  - label: AC2
    digest: d6d348e0abc85140834f3dfcfbc5cb964b35456b14cf4f627dcba34b0f4d2772
  - label: AC3
    digest: 60d4e6eb963333a0ba6eeb37a54e196ce7f0a771bd47da8eefad696ab907e919
  - label: AC4
    digest: 2a6b00f61da06aa492291e8778976fcabd420025dc691ba11857108f8f2fad02
  - label: AC5
    digest: adf809daf6d8bb4ccc9252015cd3265c7fd22ba7905803cbd1339a5591ddf874
  - label: AC6
    digest: 702830c76d20d55f5943bf83d01828e77c63f5b69b14e89e1026f4dfbac9d208
  - label: AC7
    digest: bd35452999e43168d713bdd099f15653c90452dc18111d10bcc1f4c1036c140b
  - label: AC8
    digest: 03071302cf3d5f3ba17784884ffbc694532679553e4df759f1a4f9a7238cc08e
  - label: AC9
    digest: 6a1df64fe900bd02bad0b1724e7f858a5bd0501621c2e98c64bdd56bb08ab2d0
  - label: AC11
    digest: 132a9273fb36fe225b77474a217036f412138c5a36ea2f038af75f86dd391751
  - label: AC12
    digest: bad51ca5788c7a4b5b52ea8f0b845417a35e4b4df4ff49c2e374e37be1ab0923
  - label: AC13
    digest: 9667cb5cd8be73ced7c6e8c3e9ef3e90c62e17d03cb22bc27ab5beb57a20d46a
  - label: AC14
    digest: e2d976dcc7418973998f92b1883c6947d93d7452c6671ec6c4e05a54ed76705c
  - label: AC15
    digest: a05e6ca94106c638ced9c61266756f02aa3ed93073ac8abe6ef7bcc2124bf28d
  - label: AC16
    digest: 7148ef0c96bac309cbe5e920a1d4f89771e263c1b77aab23ca5d139d2068d50f
  - label: AC17
    digest: 31defa821110ce9d89f67ddaef8e44d0ab6632ea44f5888d61168d98a9ef102b
  - label: AC18
    digest: 60c8f379b41308154c7faf03b185a4a66085a3528ad5a22a315bf3457a33062a
  - label: AC19
    digest: 2ed0b7df6e94b00dae0a21375f84dc639bbe12d855ef78281b63d29df2c6915e
  - label: AC20
    digest: b09362cae55fa36454dc0b4d647b5077962a810ca5ea7344decd3bf1f7a391f7
  - label: AC21
    digest: c39290254991757e658a2781451b17c604ac5838ffd69c5d3c11aa47d2e374fd
  - label: AC22
    digest: d758e86d87661fc5a763a4812ef6902f20dddbe7e72eb74c5770a75bf0516031
  - label: AC23
    digest: 36404ae48374f2288416b7329af55fec96f099cfb7cb9f825966e17595dd9eb7
  - label: AC24
    digest: 4fbcf2d9cdc11c4b3988e3378f856baf388f41220813f61083f20c01fb789349
  - label: AC25
    digest: f60c209681fe86333f3d8ac9fd57db337c69c42ae78955c9f26e92792caeafe1
  - label: AC26
    digest: 55351d67c4ca5dfe0cf480b31268c38c03c99bd9a39ef0f8bd79462e19f4745a
  - label: AC27
    digest: 4fde8fabf21c606ab327e8861fa28bda669a9a8923cc522e58a77f230d25a259
  - label: AC28
    digest: 256e50c06ce582db3ad9ea074332c075a5634071b090c6715a96766a5fc3fe3b
blocking: false
dispositions:
  fixed: 10
  deferred: 0
  waived: 2
  undispositioned: 0
decisions:
  - key: "other: CFG-ENV-001 does not say whether an empty value on an optional value with a default is absent or malformed — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: predates the widening for environment variables and is unchanged by it; which way an empty optional value falls is a new decision, and CFG-ENV-008 already fails a present malformed value
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: \"at startup\" in CFG-ENV-003, CFG-ENV-005 and CFG-ENV-008 does not cover a configuration file a running process reads again — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: a value first read later is validated when it is read, the reading 063 applies on every call, and no spec here reloads a file mid-process
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-008's error names the setting and the value but not the file, which CFG-ENV-003 and CFG-ENV-005 now name for a file key — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: naming the file is a new requirement on a rule today's answers did not widen; the setting and the value already locate the defect
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: CFG-CONST-004 places a value's range bounds alongside its default constant, which a required value has none of — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: predates the widening for required environment variables; where a required value's bounds live is a new decision, and the bounds must still be named constants
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: QUAL-GROUND-001 names CFG-ENV-003 and CFG-ENV-008 as owning configuration, not CFG-ENV-005 — `framework/rules/quality-cross.md`"
    outcome: waived
    reason: QUAL-GROUND-001 cedes all configuration to the CFG rules, so the omission changes no finding; the two it names are the presence and type rules its scope decision cited
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-011's Source pairs IEC 80000-13 with a NIST page that credits the binary prefixes to IEC 60027-2 — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: BIPM's VIM attributes the binary prefixes to IEC 80000-13 and NIST to its predecessor IEC 60027-2; together the two citations are accurate
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-005, widened to every source, does not say whether a value read from several sources is range-checked as resolved or at each source — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: the value validated at startup is the one CFG-ENV-007's resolution yields, the reading CFG-ENV-003 states for presence, and no spec here reads a ranged value from two sources
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: FE-SEMHTML-001 and FE-ARIA-001 both forbid a div with role=button — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: consistent overlap of two MUSTs with no contradiction; consolidating them changes rule ownership, which 069's clarify owns
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: FE-KBD-002 and FE-CONTRAST-001 both require 3:1 for focus indicators — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: the owner decided FE-KBD-002's MUST carries the 3:1 ratio (069 Resolved Questions, 2026-10-19); the overlap is consistent
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: accessibility-frontend.md's first header paragraph is long — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: style only; the content is accurate, and 069's first open question owns what the header claims about conformance
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: BE-REPR-001's Verification names specs/system.md for the API-wide representation — `framework/rules/api-backend.md`"
    outcome: waived
    reason: the Statement's one representation across the API needs a declared one to be checkable; the Verification names where it is declared
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: BE-SCHEMA-001's SDL-versus-introspection split and BE-ERRENV-001's overlap with BE-ERR-002 — `framework/rules/api-backend.md`"
    outcome: waived
    reason: both splits are recorded as intended in 068; low
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: 008's first resolved question reasons from CI gating — `specs/008-security-rules/spec.md`"
    outcome: waived
    reason: a resolved question records the reasoning at the time; rewriting it records a fiction
    decided-at: 2026-10-20T16:20:20Z
    decided-by: andy@stone.dev
  - key: "other: framework-checks step (m) tests the pins check on fixtures only, so a pull request adding a tag-pinned uses: merges green until the weekly run reports it — `.github/workflows/framework-checks.yml`"
    outcome: waived
    reason: The owner chose the weekly currency check as the pins' update process (022 task 3, option c); a per-pull-request pin lint is not part of it and would be its own decision.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "bug: a pinned pre-release would read as current once its stable release ships, since sort -V orders 1.0.0 before 1.0.0-rc.1 — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: No pin in this tree is a pre-release, and the values it is compared with are crates.io's newest stable version and published release tags, so no input reaches the misordering.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: DUCTUS_SHA256 pairs with a DUCTUS_VERSION by file rather than by step, a tab split collapses an empty version field, and cargo install's --version=X, --vers and name@X forms are not parsed — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: Each fails loud, as a hash mismatch or an unpinned report, and the tree has one install step and only the `--version X` form.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: an unknown check name exits 2, the code that also means a check could not run — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: A misspelt argument is a run that examined nothing, which is what exit 2 states, and the message names the cause.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: the first weekly pins run will exit 1 on three action pins a major release behind, the template's checkout, upload-artifact and download-artifact — `.github/workflows/runtime-currency.yml`"
    outcome: waived
    reason: Expected and recorded in 022's task 3 measurement; moving those majors is outside task 3 and goes to the owner as its own question.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: the template's version check is close to redundant, since the sha256 pin already fixes the bytes — `framework/templates/ci/adopter-generators.yml`"
    outcome: waived
    reason: Scenario the-adopter-ci-template-can-run requires it, and it catches a mispackaged release the hash cannot.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: the pins check's .yaml globs match no tracked file — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: A guard, so a workflow added as .yaml is not skipped silently.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: pass() and fail() are copied across the four scripts/tests/*.sh — `scripts/tests/test-check-runtime-currency.sh`"
    outcome: waived
    reason: There is no shared test library to reuse, and adding one for two lines is not this change's work.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: runs-on: ubuntu-latest is mutable and now supplies framework-checks' Node too — `.github/workflows/framework-checks.yml`"
    outcome: waived
    reason: The owner chose the runner image's Node (022 task 3, option a), and a GitHub-hosted image has no immutable reference to pin.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: \"shipped\" still describes the CI template in 017's AC24, plan.md's Affected Files row and 022's task 3 text — `specs/017-derive-dont-ask/spec.md`"
    outcome: waived
    reason: AC24 calls it a shipped example, the Affected Files row says adopters copy it, and 022's task 3 text is a spent task; none claims it is installed.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: cargo's own requests in checks 1, 2 and 4 keep cargo's defaults rather than a timeout the script names — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: Pre-existing checks, unchanged in this window; runtime-currency.yml's timeout-minutes bounds the whole CI run.
    decided-at: 2026-10-20T19:37:31Z
    decided-by: andy@stone.dev
  - key: "other: 017's plan and 072's Affected Files still name the old import form — `specs/017-derive-dont-ask/plan.md`"
    outcome: waived
    reason: each records that spec's own edit at the time, a decision record, not a claim about the tree today
    decided-at: 2026-10-27T15:08:29Z
    decided-by: andy@stone.dev
  - key: "other: the constitution line naming plan.md carries § references resolve-anchor classes as qualified and does not judge — `framework/constitution.md`"
    outcome: waived
    reason: both targets, §brownfield-inbox and §drift-prevention, carry markers (checked by hand), and citing a subsection's marked section is the constitution's own anchor rule
    decided-at: 2026-10-27T15:08:29Z
    decided-by: andy@stone.dev
  - key: "convention: a language with no github/gitignore template, such as markdown, prints a fetch failure on every run — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the run names the failed URL and writes nothing for it, which is the procedure's stated outcome; the subject's markdown language is an input no project has a template for
    decided-at: 2026-10-28T20:13:41Z
    decided-by: andy@stone.dev
  - key: "convention: generator-primitives and audit-record-relocate state no report line for their no-op cases — `framework/migrations/generator-primitives.md`"
    outcome: waived
    reason: an observation about the migration machinery outside this window; the host's own wording reported each outcome truthfully
    decided-at: 2026-10-28T20:13:41Z
    decided-by: andy@stone.dev
  - key: "convention: the Closing restart gives no single form for Pi wired in the run beside Claude already registered — `framework/bootstrap/ductus-procedure.md`"
    outcome: waived
    reason: the per-agent forms compose into an accurate notice, as the subject's run shows, so no host reads it wrong
    decided-at: 2026-10-28T20:13:41Z
    decided-by: andy@stone.dev
  - key: "convention: the Pi Bridge step says verbatim while the per-agent apply-manifest call carries a substitutions map — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the Bridge step's verbatim copy is its own call, and the subject's bridge matched the framework source byte for byte
    decided-at: 2026-10-28T20:13:41Z
    decided-by: andy@stone.dev
  - key: "convention: the detection step counts deferred mcp__ductus__ tool names as State A — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: an artifact of the test harness, whose tool list belonged to another project's session; a real adopter session lists only its own
    decided-at: 2026-10-28T20:13:41Z
    decided-by: andy@stone.dev
  - key: "convention: the Frontmatter Migration's specs/**/spec.md walk reports specs/templates/spec.md as already frontmatter on every run — `framework/bootstrap/ductus-procedure.md`"
    outcome: waived
    reason: the template has frontmatter, so the walk skips it with a report line and writes nothing
    decided-at: 2026-10-28T20:13:41Z
    decided-by: andy@stone.dev
  - key: other — staged_names, staged_md and the changed-path loop parse `git diff --name-only` output, which core.quotepath quotes for non-ASCII or control characters, while the raw -z list is unquoted; a staged path so quoted would never match, so its scratch-run change would be dropped rather than carried — `.githooks/pre-commit:139`
    outcome: waived
    reason: "no real bug under AC34: only a staged path git quotes, one holding a non-ASCII or control character, reaches it, and no tracked path here holds one; the agent's recommendation, adopted by the operator, 2026-12-09"
    real-bug: true
    decided-at: 2026-12-09T02:41:17Z
    decided-by: andy@stone.dev
  - key: other — the test holds no case for the hook's stated swallow branches (the npx fallback exiting 1, a local linter exit other than 1); the fixture installs a local stub, so removing the `mdlint_local` condition would break no test — `scripts/tests/test-pre-commit-staging.sh:318`
    outcome: waived
    reason: QUAL-TEST-001 judges a test that exists against the behavior it names, and no test names this behavior; a new case is new work the owner has not asked for, and the branch's blast radius is a lint CI runs again; an observation about the pipeline's own machinery
    decided-at: 2026-11-14T03:58:06Z
    decided-by: rule
  - key: "other — runtime/CHANGELOG.md's [Unreleased] prose says `/review` \"applies Statements and no routing until spec 020's lands\" (introduced by 0481c218, ~lines 962-969; the same future-tense claim also stands at ~787 and ~806, outside the window). Spec 020 task 15 (efe81579, 2026-11-11) landed the routing in framework/reference/review.md §Security pass (\"Report a defect under its owner\"), so the sentence is false at HEAD. It was true when 0481c218 wrote it; 020's commit did not sweep the changelog. — `runtime/CHANGELOG.md:962`"
    outcome: waived
    reason: The claim became stale by 020's later commit, not by 017's hunk; the entry is the Unreleased section whose own preamble says the release commit rewrites it, and a correct rewrite must first decide which pairs the landed routing now moves (configuration-cross.md is applied by no review pass), a judgement for 020's owner rather than a mechanical edit.
    decided-at: 2026-11-14T03:58:06Z
    decided-by: rule
  - key: "other — every_short_help_prints_on_one_line (the window's test) checks a subcommand's `about` and an argument's short help, but not `long_about` or an argument's long help, so a brace-wrapped n in a descriptions.rs constant (which is both `about`'s source and `long_about`) or in the later paragraph of a clap::Args doc comment would still split `--help` with every test green; descriptions.rs's module doc states the ban and nothing enforces it for the long form. No current violation: `{n}` occurs in runtime/src only in that module doc, this test, and three non-clap result-struct doc comments in schema/primitives.rs. — `runtime/src/main.rs:1400-1425`"
    outcome: waived
    reason: An enforcement gap in the pipeline's own runtime machinery, not a defect in 017's code, and no violation exists today (grep of runtime/src); the test's doc comment claims only the short forms and is accurate. Deferring it would reopen a done spec for a hardening nobody has asked 017 to carry.
    decided-at: 2026-11-14T03:58:06Z
    decided-by: rule
  - key: other — hydration of the 21 `--{name}-json` flags is wired by hand in main.rs, and `every_mcp_argument_has_a_cli_form` only proves a flag exists. Only fired-json (process-waivers) and fix-rounds-json/absent (write-review) are driven through a hydrator by a test; no test or script in runtime/tests, runtime/src or scripts/ drives the other write-review fields (findings, observations, applied/expired/new waivers, expired-decisions, decided-by, unread), write-analysis's four, or prune-project's replace through their hydrator, so deleting one hydrate_field line leaves the suite green and a CLI write-review silently drops that argument. — `runtime/src/main.rs:339-415`
    outcome: waived
    reason: "Pre-window code in the pipeline's own machinery; the shared hydrate_field mechanism is tested and each call is one line read in this review (all 21 fields hydrated: 9 write-review, 4 write-analysis, 2 process-waivers/decisions, 3+2 manifests, 1 prune-project). A per-flag test is new work for spec 022's task 24 surface, not a contract break of 017."
    decided-at: 2026-11-14T03:58:06Z
    decided-by: rule
  - key: quality — Frontmatter Migration walks the literal `specs/` and tests `specs/` existence rather than the configured `[paths] specs-root`, so a project with a renamed spec root and bold-prefix specs is skipped silently — `framework/bootstrap/ductus-procedure.md`
    outcome: waived
    reason: The Frontmatter Migration serves pre-017 projects, which predate `[paths] specs-root` (040), so the literal `specs/` is their spec root; 029's review waived the same by this reason.
    decided-at: 2026-11-19T13:39:22Z
    decided-by: rule
  - key: convention — the new Frontmatter Migration containment screen has the agent run `realpath` by hand, a shell step where a runtime primitive would be the sanctioned form, though `/bin/realpath` exists on macOS and no primitive covers it — `framework/bootstrap/ductus-procedure.md`
    outcome: waived
    reason: No runtime primitive resolves a canonical path today, and the step is one comparison the agent makes with `realpath`; a primitive would be a new feature, not a fix to this change.
    decided-at: 2026-11-19T13:39:22Z
    decided-by: rule
  - key: "other: the throwaway-credential carve-out is scoped to `CFG-ENV-013` only, so `CFG-ENV-001` (an application default), `CFG-ENV-010` (a client artifact) and `BE-DATA-003`, `BE-DATA-008` and `BE-DATA-012` in `framework/rules/security-backend.md` keep the unqualified word secret, and `CFG-ENV-009`'s Not-flagged routes a compiled-in credential to `CFG-ENV-013`; whether the decision reaches those siblings is a new owner decision, and no analysis result flips to a finding. — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: the owner's decision of 2026-11-19 is scoped to CFG-ENV-013 and the siblings flag different placements; extending the carve-out is a separate decision owned by 017 for the CFG-ENV rules and 008 for the BE-DATA rules, so it goes to the owner through the parent, not through this review
    decided-at: 2026-11-20T04:19:48Z
    decided-by: rule
  - key: "other: the fix-round re-read noted that the scenario `a-throwaway-credential-is-not-a-secret` says `CFG-ENV-011` stays a MUST, where `CFG-ENV-013` is evidently meant. — `specs/017-derive-dont-ask/scenarios/a-throwaway-credential-is-not-a-secret.md`"
    outcome: waived
    reason: "the sentence is right: task 47's third item records that CFG-ENV-011 stays a MUST, an owner decision of 2026-11-19, and the scenario's second bullet says so beside the encrypted-copy permission"
    decided-at: 2026-11-20T04:19:48Z
    decided-by: rule
---

# Review — 017-derive-dont-ask

## Summary

Window `49a075e0f`..`bec94ec36`, from 017's last review (`base-source: last-review`), owed for 13 criteria no review judged met with their current text. Four subagents read in a clean worktree of `origin/main`. A ran the security pass over the three `security-*.md` files (194,251 bytes, read whole). B ran the reuse, quality, efficiency and simplicity passes over `quality-cross.md` and `configuration-cross.md` (39,019 bytes), `AGENTS.md` and `specs/system.md`, each read whole; this repository has no `specs/errors.md`. A and B each read the 8 scope entries whole, the data model and three scenarios checked claim by claim, and the record this run replaces, outside its own denominator, was not read; both re-ran their passes over the run's fixes, reading the 24,374-byte first fix diff whole and the second round's edits at their passages. C1 judged AC1 to AC20 and C2 AC12 and AC18 to AC28, each sent back once to read whole the command steps its notes cited; C1 ran `scripts/gen-help-tables.sh` in a clone (no diff) and `derive-dependencies` (no drift), and C2 ran `scripts/tests/test-pre-commit-staging.sh` and six other hook and generator tests, all exiting 0. AC9's text, which said the scaffold writes a filename-derived field none writes, was corrected by the owner's decision and judged met with its new text. The window's seven deletions, `docs/developing-ductus.md`, `runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md` and five files of a retired `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/`, could not be read. No rule fired. Ten stale claims in the spec, plan and two scenarios were fixed as chores, and two observations kept their stored waivers. Of the 100 stored decisions, 39 name files outside this scope that belong to 017 and were retained, and 59 name files 017 neither plans nor changed and were dropped (spec 086).

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

54 of 633 commits in the window left a path to no spec.

27 of 27 acceptance criteria judged met.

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

- AC1 — met: `framework/templates/spec/*.md` (6 files, 12644 B, read whole): grep for `^title:` returns no hit (exit 1).
- AC2 — met: `framework/templates/spec/*.md`: grep for `track` finds nothing in the six templates; only `framework/bootstrap/ductus-procedure.md` §migration prose names it, outside the criterion.
- AC3 — met: `framework/templates/spec/scenario.md` frontmatter holds only `section:`; no `spec-ref` under `framework/templates/`.
- AC4 — met: `framework/templates/`, `framework/commands/`, `framework/reference/` hold no `tags`; `framework/constitution.md` §Open-schema rule names it only as stale; runtime reads it (`runtime/src/primitives/dashboard.rs` tags-union, `pipeline_view.rs` Tags line); grep proves.
- AC5 — met: grep for `[simple]` and task-tier phrases over `framework/`, `AGENTS.md`, `CLAUDE.md` finds nothing; `framework/constitution.md` Cost levers holds no tier bullet.
- AC6 — met: `framework/commands/groom.md` steps 1-10 (whole file read, 12386 B) never mention a prefix or marker and step 9 removes only migrated or resolved items; `framework/reference/groom.md` §Groom decision tree Step 1 says an unmigrated item stays and 'every subsequent groom pass walks every unmigrated item'; grep for `promote-to-rule` finds none.
- AC7 — met: `framework/templates/spec/plan.md`: `## Open Questions Resolved` carries an Optional comment and the design-record header says plan records the design as it stands.
- AC8 — met: `AGENTS.md` Gotchas: one instruction to run `scripts/gen-claude-commands.sh` before invoking an edited command; grep for mirror and commit-time run finds none.
- AC9 — met: `framework/commands/specify.md` step 5: `create-feature` derives the slug from the description; `framework/commands/plan.md` step 3: `create-plan-artifacts` copies the templates; `framework/reference/amend.md` derives a scenario slug, asking only on a conflict; no template under `framework/templates/spec/` carries `title:` (AC1's grep, exit 1)
- AC11 — met: `framework/commands/help.md` carries `generated:commands-*:start/end` markers; `scripts/gen-help-tables.sh` in a `git clone --local` copy exited 0, 'No changes (16 command(s) in sync)', `git status --porcelain` empty.
- AC12 — met: .githooks/pre-commit runs gen-configure-mcp, gen-claude-commands, gen-help-tables and both derive primitives in the scratch block, halts when runtime/target/release/ductus is absent; scripts/install-hooks.sh sets core.hooksPath; no root-constitution script (ls scripts); bash scripts/tests/test-pre-commit-staging.sh exit 0
- AC13 — met: `framework/commands/clarify.md` step 4 and `plan.md` sub-step 1.1 invoke `derive-dependencies` report-only; `ductus derive-dependencies` run in the worktree exited 0: drift false, cycles 0, examined 83, unwritable and unparseable 0.
- AC14 — met: `framework/commands/implement.md` step 2 (`derive-boundary`) and Scope Boundaries bullet; `ductus derive-boundary --help`: boundary from the spec directory's first commit to HEAD as parent-dir globs, unioned with any session write-boundary; `framework/templates/spec/plan.md` Affected Files is 'Planning aid only'.
- AC15 — met: `framework/commands/analyze.md` §Context flags list (a bullet list, not a table) defines `--fix` only as the `done` to `in-progress` revert 'never edits content'; no Fix Mode heading in either file (headings listed), and `framework/reference/analyze.md` `--fix` sections (Review state drift, Scenario open questions, Analyze state drift, Disposition drift) list no checkbox change.
- AC16 — met: `constitution.md` at root is absent (ls exit 2); `CLAUDE.md` holds `@framework/constitution.md`; no `gen-root-constitution` script exists (grep hits only 017's own spec and plan).
- AC17 — met: `framework/commands/implement.md` sub-step 1.1 and `plan.md` sub-step 1.1 run `derive-dependencies`, which in a clone with an unlinked body link added exited 1, drift true, naming the drifted spec path (not the slug); `clarify.md` step 8 lists every linked sibling; `implement.md` step 10 (`diff-cross-spec --help`) surfaces paths under the spec root outside the feature directory in the window, not files outside the spec root. Met on that reading, which is narrower than the wording.
- AC18 — met: framework/rules/configuration-cross.md: 19 ### CFG- rules, 19 Verification paragraphs (grep -c); CFG-CONST-001..004 and CFG-ENV-001..004 cover the named topics; framework/constitution.md Constants and configuration and Environment variables are one-line pointers
- AC19 — met: `specs/000-*` to `016-*` each `analysis.md`: hard-fail 0, blocking-findings 0, blocking false (004 and 005 do not exist in `specs/`); 017's own `analysis.md` likewise; `framework/constitution.md` §Open-schema rule says stale fields yield no findings. Records are of varying dates, not a fresh post-migration run.
- AC20 — met: `specs/017-derive-dont-ask/spec.md` frontmatter holds only status, dependencies, next-criterion, retired-rules; no `title:` or `tags:`.
- AC21 — met: framework/bootstrap/hooks/pre-commit stub calls ductus-pre-commit beside it; ductus-pre-commit calls derive-dependencies, derive-references, label-criteria, check-corpus-links, check-artifact-size; ls framework/bootstrap/hooks shows four hook files, no install script; framework/bootstrap/ductus-procedure.md Hook Installation holds the install actions
- AC22 — met: framework/bootstrap/ductus-procedure.md Hook Installation: ladder case 3 (other core.hooksPath), case 4 (.husky, .pre-commit-config.yaml, lefthook.yml), the precondition naming non-comment line with ductus-pre-commit, snippet, create outer / update inner / Pinning; manifest rows in framework/bootstrap/ductus.md
- AC23 — met: derive-dependencies and derive-references --help read; ductus-pre-commit calls them from .ductus/bin/ductus; grep for gen-spec-deps in framework, scripts, .github, docs, README finds only migrations and runtime test fixtures; no .ductus/scripts scaffold in the manifest
- AC24 — met: .github/workflows/generators.yml runs the three generators and both derivations, then fails on non-empty git status --porcelain (untracked included); framework/templates/ci/adopter-generators.yml runs both derivations and the same porcelain check
- AC25 — met: framework/commands/review.md step 10 and framework/reference/review.md Observations: every observation takes a disposition before write; undispositioned counted by runtime/src/primitives/write_review.rs and holds done only as broken contract or real bug
- AC26 — met: framework/commands/specify.md steps 1-3 (derive-routing-candidates, then the same Groom decision tree, then gate-confirm before create-feature), framework/commands/amend.md Refine the input (scenario route) step 1 (spec-exists, spec-ambiguous, chore, then scenario; no rule-promotion step, since amend is already targeted at a spec), framework/commands/implement.md Scope Boundaries and step 5 into framework/reference/implement.md Walk through tasks disposition-task defers by the Groom decision tree; framework/reference/groom.md Groom decision tree (steps 1-4 rule, spec, spec edit, scenario or chore) is the canonical tree; framework/constitution.md Bug Decision Tree
- AC27 — met: configuration-cross.md header declares FLAG; data-model.md ID-prefix, Category-name bullets and abbreviation table list FLAG; CFG-FLAG-001 MUST, CFG-FLAG-002 SHOULD, CFG-ENV-008 MUST, 009 SHOULD, 010 MUST, 011 MUST, 012 SHOULD each with Statement, Verification, Source; data-model Rule set lists all 19; ductus check-rule-ids on spec.md and the file exit 0, all found
- AC28 — met: configuration-cross.md CFG-ENV-013 MUST with Statement, Verification, Source; CFG-ENV-009 and CFG-ENV-010 Verification defer to it; security-backend.md BE-DATA-003, BE-DATA-008, BE-DATA-012 each name CFG-ENV-013 (python scan); data-model Rule set lists it (MUST)

## Observations

- stale: the secret-at-rest scenario's Edge Cases called which review pass checks `CFG-ENV-013` 020's open question, but 020's every-loaded-rule-file-has-a-pass settled it, giving `configuration-cross.md` to the quality pass — `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md` — **fixed** (decided by the rule)
- stale: the tracked-specs scenario's Behavior said the golden fixtures in `runtime/tests/derive_dependencies_golden.rs` exercise the non-git walk from plain temp dirs, but each builds a git repository, and the walk's test is in `runtime/src/primitives/mod.rs` — `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md` — **fixed** (decided by the rule)
- stale: the tracked-specs scenario's first Edge Case said the derivation rewrites an unstaged tracked spec in the worktree, but the shipped hook passes `--staged` and the repository's derives in a scratch copy of the index — `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md` — **fixed** (decided by the rule)
- stale: Violation Inventory row 10 still described a generated README feature table and its hook-wired generator, which `9847647bc` dropped and no criterion traces to — `specs/017-derive-dont-ask/spec.md` — **fixed** (decided by the rule)
- stale: Violation Inventory row 12 and the plan named the help table Elaborate, whose heading and marker are Refine — `specs/017-derive-dont-ask/spec.md` — **fixed** (decided by the rule)
- stale: Q10 located the removal wording under `[Unreleased]` in `runtime/CHANGELOG.md`, which now sits under `[0.60.0]` — `specs/017-derive-dont-ask/spec.md` — **fixed** (decided by the rule)
- stale: the plan named `/validate` as the live command in two headings and its prose, and said `--fix` was deleted entirely, while `/analyze --fix` survives to revert a drifted `done` spec — `specs/017-derive-dont-ask/plan.md` — **fixed** (decided by the rule)
- stale: three Affected Files rows claimed changes the tree does not hold: hook Bash permissions in `framework/bootstrap/configure/claude.md`, a Hook Installation section in `framework/bootstrap/ductus.md`, and removing the plan template's Open Questions Resolved — `specs/017-derive-dont-ask/plan.md` — **fixed** (decided by the rule)
- stale: the plan's Overview, its `/analyze` check-changes lead-in and its `--fix` bullet still said `--fix` was removed entirely or named Validate, while `/analyze --fix` survives to revert a drifted `done` spec — `specs/017-derive-dont-ask/plan.md` — **fixed** (decided by the rule)
- stale: Q1 said to remove `--fix` entirely and that the whole flag goes away from `/analyze`, and Violation Inventory row 15 named `/validate --fix`, while `/analyze --fix` survives to revert a drifted `done` spec — `specs/017-derive-dont-ask/spec.md` — **fixed** (decided by the rule)
- other: `shipped` still describes the CI template in AC24 and the plan's Affected Files row, though no manifest row writes `framework/templates/ci/adopter-generators.yml` — `specs/017-derive-dont-ask/spec.md` — **waived**: AC24 calls it a shipped example, the Affected Files row says adopters copy it, and 022's task 3 text is a spent task; none claims it is installed.
- other: the plan's Technical Decisions and Project root files row still write the old `@import` form of the constitution import — `specs/017-derive-dont-ask/plan.md` — **waived**: each records that spec's own edit at the time, a decision record, not a claim about the tree today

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
- `.claude/commands/ductus/target.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/groom.md`
- `.ductus/reference/implement.md`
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
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `README.md`
- `docs/analyze.md`
- `docs/configuration.md`
- `docs/cross-service-references.md`
- `docs/rules.md`
- `docs/runtime.md`
- `docs/slash-commands.md`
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
- `framework/commands/link.md`
- `framework/commands/log.md`
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/target.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/migrations/report-project-file-links-into-docs.md`
- `framework/migrations/section-digest-backfill.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/groom.md`
- `framework/reference/implement.md`
- `framework/reference/prune.md`
- `framework/reference/review.md`
- `framework/rules/observability-backend.md`
- `framework/rules/performance-backend.md`
- `framework/rules/quality-cross.md`
- `framework/rules/security-backend.md`
- `framework/rules/security-frontend.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `install.sh`
- `runtime/CHANGELOG.md`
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
- `runtime/src/primitives/line_citations.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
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
- `runtime/src/primitives/register_service.rs`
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
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/descriptions.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/primitives.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/check_audit_records_cli.rs`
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
- `runtime/tests/mcp.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/mixed_corpus.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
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
- `scripts/install-hooks.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/lint-rule-ids.sh`
- `scripts/measure-command-cost.py`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
- `scripts/mutation/checked-task-prose-079.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/compare-and-set-041.py`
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
- `scripts/mutation/destination-checks.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/dotted-sequential-names-051.py`
- `scripts/mutation/exec-arguments.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-fold-write-spec-body-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/line-citation-strip-066.py`
- `scripts/mutation/line-number-citations-067.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/outward-link-reads-067.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owner-reviews-067-checks.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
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
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rewrite-decision-079.py`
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
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-anchor-and-label-families.sh`
- `scripts/tests/test-audit-family-cases.sh`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-departure-attribution.sh`
- `scripts/tests/test-deprecation-removal.sh`
- `scripts/tests/test-gen-claude-commands.sh`
- `scripts/tests/test-gen-configure-mcp.sh`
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
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/independent-review-findings-await-the-owner.md`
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
- `specs/041-task-pruning/scenarios/plan-records-the-design-as-it-stands.md`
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
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/deprecation-labels-are-read-by-the-runtime.md`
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
- `specs/080-deterministic-runtime-efficiency/research.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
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

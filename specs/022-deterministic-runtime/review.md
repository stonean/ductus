---
spec: 022-deterministic-runtime
last-run: 2026-12-05T18:16:36Z
reviewed-against: 9c25f924ce23a0c9445163e31124f9c6bc9f1ac3
diff-base: d1e42ce365e17d68f72a562309d8cb323a89d359
must-violations: 0
should-violations: 0
low-confidence: 3
examined: 64
scope: 64
unread: []
excluded: 84
contract-breaks: 0
skipped-passes: []
fix-rounds: 2
re-reads: 2
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 2ae6e9b50a0acd897c3b9e8505b8edb6ff6f85b743c610f62e85a6c719bfa67e
  scenarios/a-closed-stdout-is-a-quiet-exit.md: bdbf9b74de48542168e7cac7bc0f5890eed478fde5957c1bd08738b569354957
  scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md: 00cb6c412c88bdb50b23684ae40437eef930fe0954d902ac8892deb5952bcd0e
  scenarios/a-done-when-clause-reads-to-its-end.md: b2d6b2ab8cbd208eec3ac811edc662c296792d51ec7ab1e0c49ec2c8acb045e9
  scenarios/a-path-argument-resolves-inside-its-base.md: 503e9dd4b66563bb317c4deaf4e9cee88275c3c5e3a71a50628704f208a4ac3d
  scenarios/an-unsubstituted-placeholder-is-not-a-clean-run.md: 5fec39041378aa1786a94cf59eb1676dd33b7f15b5371815ac92d1e8382c4c72
  scenarios/append-inbox-comment-aware-write.md: 5df79036e979479b03037efd26f74d513c2ef128e579e33e198e4cf8b885366a
  scenarios/append-primitive-marker-normalization.md: aa922dff3db4f31a446feb60070b0e1ca512716bfc873f1a0643a1825c7c7090
  scenarios/append-task-honours-slug-with-explicit-body.md: 4e52f43a5f6463d13e9509b34ff017ffb72eec230e8636beb2bc39dace87bc86
  scenarios/apply-manifest-substitution-contract.md: 36b52b2baf6b132a893ac49dac69b65d76d350fc1901fb4b2236c6b4b709cbd6
  scenarios/apply-manifest.md: 60f4987e9a73e25827e88e90078295dff5ed59863de94af820f1b510b4a24a61
  scenarios/archive-network-hardening.md: 127616981fb074c9e21ef54b4f58d74413f1fdc31af349529601b8dbc096a512
  scenarios/ask-consolidation.md: f38151340837ed512437efa70d5daeda136bc1f7ac5028873f59b2144127bf3f
  scenarios/check-stuck-tasks-md-advancement.md: aaabecc62d10bbdde0c532dadc61cde5fa6b88e3792680389b26eb8b4b95d5b7
  scenarios/clarify-command-acceleration.md: 5f2a753c0a3aeffc1883225f19d7a352053bd8ef6968adb2c381312cec907a31
  scenarios/cli-config-dir-per-contributor.md: adc1a63bfb7c786e70a81a303b64cc19c974a91035fcb288a59ef149dda1e268
  scenarios/commands-dir-parameterization.md: 9f77756828c739e38d002b6b67cbfd60f3378c717d2358c6215979f8fa53ab04
  scenarios/config-readers-name-unknown-keys.md: 569aec4b2acbb964f737bb9499a4fecc7dfc1807aad5a4db0ad360d4da6e5fff
  scenarios/config-resolution-single-probe.md: a487eec0a7cce706acd911511115140073284ca5b35409ec24cf4f2546b38724
  scenarios/config-sourced-paths-and-the-traversal-boundary.md: 3ed48e5af4e6a0ca019f9f7ae961771a01e94e595c02ae7c614258b42d777873
  scenarios/constitution-excerpts-as-skill-resources.md: 5a6ae02f06a19969028216a89f7855ca020cbdc983fac62ccbedf95fd7400e2f
  scenarios/coverage-expansion-primitives.md: e7e8d84c235adbae463b4abed4042649ac898da6c0be568f6b58b72ba059fd61
  scenarios/coverage-residue-cleanup.md: 6a6e3707fd595c0cbf21c2af43c2ad4a36940d037e5edf158e60c99739dd4333
  scenarios/criterion-label-assignment.md: 57e455a91d0b76c6a3a5bdea80288300c246d00d53425730be88896e89c25305
  scenarios/dashboard-primitive.md: 9a4a7253516981bbf2fd0ba4c63d702a5c0dc2c93f831aaacca0ab581973f1ab
  scenarios/derive-boundary-uncommitted-spec-dir.md: 64edf042d36ea149576e46e44ddf9bd4bce4e6eea12c59a092a31781baec5c6b
  scenarios/done-when-authoring-forms.md: 8cf2c40315fc62905b424b74ae21f5396a3201af5f4e2427e8ec11a36092a695
  scenarios/every-mcp-argument-has-a-cli-form.md: 942f7dac34955cf0f4714e53045b295e2aa9d47667ec56fb0d174ae2ae1f8191
  scenarios/exec-analyze-derives-its-list-seeds.md: c08b033e53d166c18ac72f1e0b93ca52b8d03c8c0546abf8be62ed0c060328bf
  scenarios/exec-clarify-asks-each-open-question.md: 0a82d6ae0d3e0b86e4b23181066935524addb47e732a913044993fd82f99ac5e
  scenarios/extension-request-hygiene.md: 1b0c77335af3a2caf82e01896207d60261cd0071a8bc8da3162b9785f7c16e48
  scenarios/fetch-archive-bounds-the-whole-download.md: cb908fbcee4bdcb1f8701c2a678fd472716b4e8e2e61172200324af7abb05379
  scenarios/fetch-archive-dns-rebinding.md: e876d9e0d27d6757b024b9f9ff885f8cb0baa56d5886939cae487a591d362af8
  scenarios/fetch-archive-names-its-timeout.md: d45c28473624ee40fb8f6bdf93961bf28947f8d0e05413c7e713f2b307d911a2
  scenarios/framework-list-dedup.md: e01884c811f286768f80cf0a616088c569bb1961ab07db670b47e843f39d91fd
  scenarios/govern-bootstrap.md: 14e0f52d3a8b71adb7d2b85b0bda38a33f849088feb6503d03d4fd9acae85ca4
  scenarios/groom-command-acceleration.md: 77b77c0cbd40f49e0a203834693b3b06b479d50aa438f503a9425f3fe2c04ed0
  scenarios/host-protocol-conformance.md: 6e17ebe8c14b713320a249729de266c2126161ba61ba21416b558628bb13bf0d
  scenarios/implement-completion-gate.md: 426e520df42224929b0988b9dbee323783c4c1ecb181da33b513c10f6ec7c2b0
  scenarios/installed-files-are-not-group-writable.md: ca14be0b2cca81724fdb32c2757e67374c375b542eacf7d86baf175da2c30cbc
  scenarios/link-registration-is-an-extension-point.md: 8bf9e32de9dc6553d1472229fecf9b0a87fd681aed43fe30205624dbf3e8de18
  scenarios/lint-markdown-lints-only-what-it-is-given.md: 92efe81c7326ae4daa08f1f40596afe6221a30433a45ccc7998ab5fadff28ddf
  scenarios/lint-markdown-tool-resolution.md: 79a8b063c83b9de05358a3aa25eab94c9ce930737b73d29638c57f9b6ab8f6af
  scenarios/mark-task-backtick-headings.md: a405d3e4b08ef15de8037541c05a93f70a5553f4a72407b917aed4e50ba20507
  scenarios/mark-task-untick-symmetry.md: 0b04c0e1f2091244701f75c435884cb0857a2be728eac41f84fbe41c8df92fb0
  scenarios/mcp-arg-unknown-field-strictness.md: 57c17fb05d72b8f47f64140fc0d8ba6df0c0b8f757282e41d1036aa222309a1b
  scenarios/merge-managed-block-multi-subsection-end.md: b8808a23e83bff0c0b9f4bf2428eb1143a4b2e5e3667b068637d96f05b20824d
  scenarios/merge-managed-block-renamed-subsection.md: dc7fda75fa01616e225d4eb4589d650382cd373933247bc52b91d2eafe06aca0
  scenarios/merge-managed-block-subsection-insertion.md: 65dd7ccd8f3defeae5223c6d944fae823ed440dee241b090c41e31e4bfe7f457
  scenarios/merge-managed-block-trailing-append.md: 6f18642416470c96b6f582a0305d62137a9ae2ec6f1ec054eccac421d8e68a4f
  scenarios/numbered-heading-grammar-single-source.md: 359d35403e9b3f853e4a7cbcca71f3fc032ad556406bae6a584272c6bcd97862
  scenarios/open-questions-are-any-list-item.md: e91d7466be00bcd396959c274dfce64c1d94d0e913b761b7e991da0bf611d6d7
  scenarios/parser-nested-list-continuation.md: 8187513bc22c23c27bb15fe1cbe2bf9c72b153c0ee31305ed6579da577513d46
  scenarios/parser-walker-conventions.md: 9585e6bdfc470bd13b9ee644a73a04c51a48fcb5a407f70bf8cdc3d6b4f38414
  scenarios/primitive-robustness-hardening.md: 7cdf3dcf99c06332244540b196c97b13783184f7b9fba989108dd98f84524ae5
  scenarios/project-directory-resolution-chain.md: d43223e3f037960a24f5660a9944aae0fe02df5f1da10257477926a63cfb5a82
  scenarios/resolve-references-cli-exec-wiring.md: 3684cf9f6da7b3cd90643582ddd6470c752eedff28157f0bb7cf74304978a48b
  scenarios/review-exec-wiring.md: dca75e66ea8ef8777f3e660f26d6037caead1025b5016c387b250080051efff8
  scenarios/review-runtime-acceleration.md: 1239d9960d46b1d5967f6b7c4d75348d7622dfb3f9af54b8f079701686b31984
  scenarios/review-scope-parse-fidelity.md: 436bf0e78af38b854c8cd24e7f76fbe500798b3862f62a1e0f5a50f344d7409c
  scenarios/routing-ranks-by-claimed-path.md: 2e07048d970bc9b42b73539965204aa5c629ddd9d26421871338ee4f54ecd13d
  scenarios/runtime-primitive-structural-bugs.md: 7fb973b4c5ef5c0268df24996c585f9bf70465f4f7e36ad237d129894f5fd366
  scenarios/runtime-review-019-hardening.md: b05ed1a9dc79172077bff4c692d93e53d3d9b0b9d432521ae94a7d2ddc6a3df5
  scenarios/scaffolding-primitives.md: 83f1b49366c4605cb08f89fd30d162b2920e4b1033368d12da158b5bb4d8a1cb
  scenarios/scenario-open-question-signal.md: e8fff00ed6ef7ceacf41a35ff8311bc788ba9a46dd6e3af3814898ed6a540195
  scenarios/scenario-question-parser-fix.md: bdcaf5f9bb7d0ff795d6e3a6a5045a79afc63b55d8ce4b3331f807c337bf2ada
  scenarios/severity-is-a-closed-set-not-a-string.md: d4ea4d23382e2968d72df879d89c7617ffe0b1a8f4049430a25cf70d5f1bd25f
  scenarios/skipscanner-inline-code-exemption.md: 20cf003798a71e271115f0425b78f4d61c52cd2e56e42311d52ccf3660133348
  scenarios/spec-side-parser-hardening.md: 668ff16a2ef33a9833a7d4c6d42713e67e3fb6e976e9fc300fcef9cf3f97c69d
  scenarios/specify-routes-before-scaffolding.md: 9f37f7640d2ae26e3a6b2e95999d40583605bb2dbfd5e8916d1b1ace2c164ad2
  scenarios/the-cli-surface-nothing-pins.md: 634128f508bb6cc3d94913216ce5aefa3571a93bae2e2d45ecb8a0accf22dcc6
  scenarios/the-constitutions-registry-validates-its-values.md: 161cf85126b357e1c7fe6e63be2de5d80e96842a26acb3ed299af55f4bd92acc
  scenarios/the-pi-command-candidate.md: f07b64cb92bfd93f572374ff9f7f173cbca8b727559e3b7d633209957236136e
  scenarios/unchecked-done-when-clause-tally.md: a599283d598b98880175f236aa7f42455e88669e9b01f818d22d45fad7f5767a
  scenarios/unreadable-scenario-is-reported.md: 5221cee5e9c0006339a18c53ecd958a95304a0dd6bf22e9047673b817406eb02
  scenarios/waiver-processing-order.md: 0adb750e651d94ac8bcf06dd0dfbba84cd937c09817035e913ec08b77687f8e8
  scenarios/write-boundary-path-normalization.md: a514777e21ff4f0c294d815e7ad96bbeac582a34a5a0314ea52156a2a7662d01
  scenarios/write-session-primitive.md: 14b4018aef76a67eaccfb3cb9436a2a0420c9543bbe7392cb728ae4c382a8b22
  scenarios/writecode-boundary-derivation.md: 44bbce7e22a35dd58048811c3441f633e2e14f37e48dcdeac089c42276a639cd
  scenarios/writecode-payload-bundling.md: fd89e24b19c8b9b69d6315c0fb20d692acc36a3e8ffa2e7ca409934c486941dd
  scenarios/writecode-payload-canonicalize-paths.md: 8a1514da3f0f52837348ecfc7122d423025bd76b67499cf93660ba2d17eadff2
criteria-judged: 22
criteria-met: 22
criteria-verdicts:
  - label: AC1
    digest: 1ee3232ad9c69c65b5edc183cf2fcf7eb7fd5eeecb9bd26f8acedd15dd9e455b
  - label: AC2
    digest: 44ab3d435e70e18cc2f694be7ff1169c11e5a4d9a83ad46447f6cf7e26ef8f26
  - label: AC3
    digest: 858f966a227944e88e0fb9b4f08054451f30b36bf90e8008901d0126307dc767
  - label: AC4
    digest: 76db9598cdb563dff7783041edf377328bb05b85d120ea49ed08e6b603967777
  - label: AC5
    digest: 2a1f7dfbc67a5a57b2586ab5e43c98b9e0930ce091fd82d7fd2a18fbf709ba41
  - label: AC6
    digest: cfd8a10e476e064855caec5de5f83f196042ba34ec4b1aeec92f2cf6de924e8e
  - label: AC7
    digest: c965889cae419a54960626110ea33dbb274fae000a48709d0cd199cb8a665c67
  - label: AC8
    digest: 60c17c84076fa16092f1f8091d763df48e23455ea1ad3f92792cce5518283fd4
  - label: AC10
    digest: 9471e857f5c1d5249e1e7c78777a041347a83d27b1f30b65dcca394cab8ceb6f
  - label: AC11
    digest: 35a39b0dbb7be8cf95cbf730dc92164e015e8e30523194f89a68b97e986457cc
  - label: AC13
    digest: 5791f1a5a83f19ec43f7268a29bfadfaa96c4ac73c76e9d91a21795f4dc3f1d5
  - label: AC14
    digest: 9f99a327bbb0e1f519bede2c94089b90134a3d7478c0e2223cd2004168932826
  - label: AC15
    digest: e35e70b9c7e6cfe596471bf18019006d27de7b1c93c70ad1ae748ac833400d36
  - label: AC16
    digest: bebe9b75762e7b61e7054d6af166678bf7534341ca8b248f51a1d62e093a6f1d
  - label: AC17
    digest: b5acb2290f8524c572d8584288d58f7516a41a7e913e0a8437dd5f6aa3c70fdc
  - label: AC18
    digest: 4970f490e6241db026ec90a7e0f3bd237204b4ea89f6cd8fbb8a9c3dfbaeb18a
  - label: AC19
    digest: 6833ce49340db8e7f894886fd61c068b19cf35c4c555d669b283b316802ad4bd
  - label: AC20
    digest: 6b4def3ee454042d4cc5823ee4f586a8f707eab0ce4f20601a6f10efe1409298
  - label: AC21
    digest: 69975f796123d6092d40ce65b4487539fad780d92954a5ebf4cbb05177b9267f
  - label: AC28
    digest: 52a1993c428c268c396213450071d0e0d80b4a36fd2f16e4950e0e7f72b1b9da
  - label: AC29
    digest: 3d2883cffe1d765b59fe77173a3131a877cb18b537a11b3340d6ff2f0c36df06
  - label: AC31
    digest: 0be735b38d4da9a57fb5e26cc0e413ab9f8205df60f8a956bc614eff1187107d
blocking: false
dispositions:
  fixed: 41
  deferred: 1
  waived: 80
  undispositioned: 0
decisions:
  - key: "reliability: dropping a timed-out client joins its runtime thread, so a slow connect-time lookup can hold a fetch past FETCH_TIMEOUT — `runtime/src/primitives/fetch_archive.rs`"
    outcome: waived
    reason: the GaiResolver it replaced behaves the same way, and in production the lookup is getaddrinfo, which the operating system resolver's own timeouts bound
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "reliability: the initial and redirect-screen lookups run outside the client's timeout — `runtime/src/primitives/fetch_archive.rs`"
    outcome: waived
    reason: unchanged by this fix and bounded the same way, by the operating system resolver's timeouts; FETCH_DEADLINE bounds the download itself
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "security: a redirect hop is looked up twice rather than connected to the address its screen resolved — `runtime/src/primitives/fetch_archive.rs`"
    outcome: waived
    reason: 022's scenario allows an equivalent connect-time re-check, both lookups are screened, and the owner prescribed this resolver and its staged-rebind test
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: two proxy tests each define the same four-line internal-address lookup — `runtime/src/primitives/fetch_archive.rs`"
    outcome: waived
    reason: test fixtures local to each test; sharing one would couple the tests for no gain
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: [rules] surfaces is validated only when a rule directory exists, while disabled entries are validated always — `runtime/src/primitives/discover_rule_files.rs`"
    outcome: waived
    reason: with no rule directory nothing is selected, so the unread surfaces value changes no result; when it is validated is 033's degenerate-surfaces contract, not this change
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: FE-SEMHTML-001 and FE-ARIA-001 both forbid a div with role=button — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: consistent overlap of two MUSTs with no contradiction; consolidating them changes rule ownership, which 069's clarify owns
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: FE-KBD-002 and FE-CONTRAST-001 both require 3:1 for focus indicators — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: the owner decided FE-KBD-002's MUST carries the 3:1 ratio (069 Resolved Questions, 2026-10-19); the overlap is consistent
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: accessibility-frontend.md's first header paragraph is long — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: style only; the content is accurate, and 069's first open question owns what the header claims about conformance
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: BE-REPR-001's Verification names specs/system.md for the API-wide representation — `framework/rules/api-backend.md`"
    outcome: waived
    reason: the Statement's one representation across the API needs a declared one to be checkable; the Verification names where it is declared
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: BE-SCHEMA-001's SDL-versus-introspection split and BE-ERRENV-001's overlap with BE-ERR-002 — `framework/rules/api-backend.md`"
    outcome: waived
    reason: both splits are recorded as intended in 068; low
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "perf: readers parse the same config text twice, once as a table for the key names and once as their typed struct — `runtime/src/schema/config_keys.rs`"
    outcome: waived
    reason: the files are a few hundred bytes, and parsing the typed struct from the text keeps a wrong-typed value's error located by its line, which a conversion from the parsed table loses
    decided-at: 2026-10-20T13:09:28Z
    decided-by: andy@stone.dev
  - key: "other: a misspelled section name such as [artifact] is never examined, so its settings take their defaults without a word — `runtime/src/schema/config_keys.rs`"
    outcome: waived
    reason: the owner's 2026-10-20 decision scopes the check to owned sections; flagging near-miss section names would be a new requirement
    decided-at: 2026-10-20T13:09:28Z
    decided-by: andy@stone.dev
  - key: "other: the analyze walker's seed derivation leaves paths unbound for a refused feature rather than raising InvalidPath — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: it opens nothing, and the walk's first step, read-spec on the same feature, raises the InvalidPath before any step reads paths
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "bug: a writeCode delete of a link inside the boundary is judged by where the link points, so deleting a runtime/ link into framework/ is refused — `runtime/src/schema/extensions.rs`"
    outcome: waived
    reason: "it errs safe: the boundary refuses an edit it could admit and never admits one it should refuse, and this repository tracks no symlinks"
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: retire-feature runs the lexical screen twice — `runtime/src/primitives/retire_feature.rs`"
    outcome: waived
    reason: "deliberate: the first screen runs ahead of refusal 1, so a traversing name is refused before the sequential-directory check, and the repeat is one scan of a short string"
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: this repository's .pi/prompts/ductus-configure.md names .pi/prompts/ductus.md, which this repository does not track — `.pi/prompts/ductus-configure.md`"
    outcome: waived
    reason: the dogfooded .pi copies keep the generator honest; this repository is not a Pi adopter, and an adopter's copy has .pi/prompts/ductus.md beside it, which install.sh writes
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: pi's configure step restates /ductus's latest-release fetch without its grammar check, floor halts or DUCTUS_REPO notice — `framework/bootstrap/configure/pi.md`"
    outcome: waived
    reason: configure needs only the ref to fetch the bridge at; the halts guard /ductus's own writes, a bad ref fails the bridge fetch with curl's error, and the bounds are named rather than copied
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "perf: a glob with an empty literal prefix, or a path naming the project root, walks the whole tree, honouring no ignore file — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: no shipped caller passes one, and the walk errs toward refusal, naming the link it met
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: validate_in_staging repeats enforce_manifest::resolve_contained_dir's absolute-under-base shape — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: "the two contracts differ: enforce-manifest accepts a relative path and judges an absolute one against the project root as spelled, while a staging path must be absolute and may be spelled canonically, so one helper would change one of them"
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "scope: the staging check accepts any existing subdirectory of a shared /tmp — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: the owner's answer (a) bounds staging writes to the system temp directory, which this does, and /ductus passes a directory mktemp has just made
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "tests: the macOS integration test leaks its mktemp directory if building the archive or spawning the binary panics — `runtime/tests/exec_subprocess.rs`"
    outcome: waived
    reason: it leaks only on a panic before its assertions, one empty directory under the per-user temp directory, which macOS clears
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "tests: a darwin_user_temp_dir that followed TMPDIR would still pass the macOS unit test where it runs — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: the integration test, which runs the binary with TMPDIR pointed outside the per-user directory, fails under that mutation
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "tests: no test pins that staging_roots calls staging_roots_for — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: a one-line delegation read once per process, which no test can re-run with another TMPDIR in-process; the macOS integration test drives the real roots end to end through the binary
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "defect: the runtime's symlink resolver recurses once per component of a missing path, so a very long writeCode edit path can exhaust the stack — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: pre-existing in task 4's writeCode resolution, and this run took the staging check off that resolver; the caller is the agent that spawned the runtime, so a crash ends its own session and crosses no trust boundary (AGENTS.md's backend-rule entry)
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "edge: on macOS a root spelled through more than PATH_MAX bytes of links to . is accepted as a path inside it — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: the OS cannot open such a path either, so nothing is reached through it
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "compat: on Linux an MCP server whose TMPDIR differs from the /ductus shell's refuses the shell's {tempdir} — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: the refusal names the path and the directories it was held to, and on the host measured the two environments agree
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "behavior: a root not created yet and listed after a root that holds it, or a dangling link inside a root that would resolve to it, is accepted as a path inside the outer root — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: each needs a staging root that does not exist or a link planted in one, which /ductus's own arguments never produce, and a path accepted that way is still contained by its root; the comment and plan now say exactly what is refused
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "tests: no test pins that a staging path is matched by text before it is resolved — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: on Unix the order changes only one message, and on Windows its effect is a network contact that does not happen, which a test could observe only by contacting a host
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "perf: write-review checks its feature and compute-review-scope checks it again inside it, and the writeCode payload walks the feature directory once per request — `runtime/src/primitives/write_review.rs`"
    outcome: waived
    reason: measured under 2 ms per walk on this corpus's largest feature directory (read-spec on 022, 81 entries, 5.63 ms best of 30 against 3.44 ms for --version), so the repeat costs nothing a caller sees
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "perf: write-review loads [paths] three times per call, once itself and once each through compute-review-scope and its analyze-freshness read — `runtime/src/primitives/write_review.rs`"
    outcome: waived
    reason: "pre-existing composition this window did not add to: each composed reader loaded the config before the change too, and a malformed config prints one line per reader"
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "perf: dashboard and the --all prune walks now walk every feature directory — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: measured dashboard 0.23-0.25 s, prune-plan --all 0.04 s and prune-tasks --all 0.01 s on this corpus, the walks' share at most about 6 ms; refusing the whole command is the scenario's stated edge case
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "perf: a link inside a feature directory to an ancestor makes every call on that feature walk the whole project and refuse on any outward link anywhere in it — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: only a feature directory holding a link to an ancestor reaches it, no ductus artifact is authored as a link (067's sibling-symlink-trust-boundary), the visited set walks each directory once, and following inside links is what keeps a read through two links from passing unseen
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: the error for an outward link prints the absolute path the link resolves to — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: the runtime answers the operator's own agent over stdio, so no caller sits across a trust boundary, and the resolved path is what the operator needs to find the link
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: canonicalize-and-contain logic exists in both interpreter/payload.rs and primitives/mod.rs — `runtime/src/interpreter/payload.rs`"
    outcome: waived
    reason: "the two differ on purpose: the payload readers skip a missing or outside path and give None for a non-UTF-8 name, where the check refuses with an error and judges a missing path, so one helper would carry both behaviors"
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: the interpreter test table's length assertion cannot catch a call site missing from the table — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: it pins the table against an accidental deletion; completeness against the call sites is the count the scenario records, and keying the table to the registry would need each primitive's arguments, which the registry does not hold
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: validate_write_code_resolution takes its resolver as a closure with one caller — `runtime/src/schema/extensions.rs`"
    outcome: waived
    reason: the closure keeps filesystem access out of the schema module, which otherwise holds shapes and their checks
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: verify-published fetches the just-uploaded assets with no retry, unlike verify-installer — `.github/workflows/runtime-acquisition.yml`"
    outcome: waived
    reason: "all 40 of the most recent runtime-release runs concluded success, so the 404 window has not failed it, and it gates nothing: both halves of the release are out when it runs"
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: verify-installer ignores a Retry-After of 2^63 or more and reads a redirect hop's Retry-After when the final hop sends none — `.github/workflows/runtime-release.yml`"
    outcome: waived
    reason: an out-of-range value falls back to the jittered wait, and GitHub's release-asset redirect sends no Retry-After, so neither changes a run
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-001 does not say whether an empty value on an optional value with a default is absent or malformed — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: predates the widening for environment variables and is unchanged by it; which way an empty optional value falls is a new decision, and CFG-ENV-008 already fails a present malformed value
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: \"at startup\" in CFG-ENV-003, CFG-ENV-005 and CFG-ENV-008 does not cover a configuration file a running process reads again — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: a value first read later is validated when it is read, the reading 063 applies on every call, and no spec here reloads a file mid-process
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-008's error names the setting and the value but not the file, which CFG-ENV-003 and CFG-ENV-005 now name for a file key — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: naming the file is a new requirement on a rule today's answers did not widen; the setting and the value already locate the defect
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: CFG-CONST-004 places a value's range bounds alongside its default constant, which a required value has none of — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: predates the widening for required environment variables; where a required value's bounds live is a new decision, and the bounds must still be named constants
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: QUAL-GROUND-001 names CFG-ENV-003 and CFG-ENV-008 as owning configuration, not CFG-ENV-005 — `framework/rules/quality-cross.md`"
    outcome: waived
    reason: QUAL-GROUND-001 cedes all configuration to the CFG rules, so the omission changes no finding; the two it names are the presence and type rules its scope decision cited
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-011's Source pairs IEC 80000-13 with a NIST page that credits the binary prefixes to IEC 60027-2 — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: BIPM's VIM attributes the binary prefixes to IEC 80000-13 and NIST to its predecessor IEC 60027-2; together the two citations are accurate
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-005, widened to every source, does not say whether a value read from several sources is range-checked as resolved or at each source — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: the value validated at startup is the one CFG-ENV-007's resolution yields, the reading CFG-ENV-003 states for presence, and no spec here reads a ranged value from two sources
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: framework-checks step (m) tests the pins check on fixtures only, so a pull request adding a tag-pinned uses: merges green until the weekly run reports it — `.github/workflows/framework-checks.yml`"
    outcome: waived
    reason: The owner chose the weekly currency check as the pins' update process (022 task 3, option c); a per-pull-request pin lint is not part of it and would be its own decision.
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "bug: a pinned pre-release would read as current once its stable release ships, since sort -V orders 1.0.0 before 1.0.0-rc.1 — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: No pin in this tree is a pre-release, and the values it is compared with are crates.io's newest stable version and published release tags, so no input reaches the misordering.
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: DUCTUS_SHA256 pairs with a DUCTUS_VERSION by file rather than by step, a tab split collapses an empty version field, and cargo install's --version=X, --vers and name@X forms are not parsed — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: Each fails loud, as a hash mismatch or an unpinned report, and the tree has one install step and only the `--version X` form.
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: an unknown check name exits 2, the code that also means a check could not run — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: A misspelt argument is a run that examined nothing, which is what exit 2 states, and the message names the cause.
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: the template's version check is close to redundant, since the sha256 pin already fixes the bytes — `framework/templates/ci/adopter-generators.yml`"
    outcome: waived
    reason: Scenario the-adopter-ci-template-can-run requires it, and it catches a mispackaged release the hash cannot.
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: the pins check's .yaml globs match no tracked file — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: A guard, so a workflow added as .yaml is not skipped silently.
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: pass() and fail() are copied across the four scripts/tests/*.sh — `scripts/tests/test-check-runtime-currency.sh`"
    outcome: waived
    reason: There is no shared test library to reuse, and adding one for two lines is not this change's work.
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: cargo's own requests in checks 1, 2 and 4 keep cargo's defaults rather than a timeout the script names — `scripts/check-runtime-currency.sh`"
    outcome: waived
    reason: Pre-existing checks, unchanged in this window; runtime-currency.yml's timeout-minutes bounds the whole CI run.
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: convention — check_no_protected decides which refusal to swallow by matching the refusal's message text (the words configuration directory followed by a backtick), so rewording refuse() would change what merge-permissions may write; a_config_dir_settings_file_stays_allowed and a_protected_path_is_refused hold both directions, so such a drift fails a test rather than passing. — `runtime/src/primitives/host_config.rs:375-390`
    outcome: waived
    reason: Both directions are pinned by tests that fail on a reworded refusal, and the coupling is stated in the function's comment; a typed refusal variant would be a design change to a shared surface rather than a mechanical chore.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — create-feature, given two different names under one branch-scoped identifier at the same moment, lets both create their directory with the same n, which the code comment states; the number allocation is a check-then-act that claim_feature_dir covers only for one name. The design and its record belong to spec 051, so a fix lands in specs/051-branch-scoped-spec-numbering. — `runtime/src/primitives/create_feature.rs:58-82`
    outcome: waived
    reason: The behavior is stated in the code and in 051's own plan, and it changes 051's contract, not 022's; it is another spec's to decide.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: convention — create-scenario writes through write_new_atomic, which leaves a new file at the tempfile's 0600 mode and re-applies none, where create-feature mirrors the template's mode; write_atomic gave the same mode before task 33, so the window did not change it, but a scenario lands more private than its siblings in a shared checkout. — `runtime/src/primitives/create_scenario.rs:47-52`
    outcome: waived
    reason: Unchanged by the window (the previous write_atomic gave the same mode), git records only the executable bit, and no 022 criterion states a mode for a scenario file.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — reapply_source_mode returns true both when it chmodded and when it left a symbolic-link destination alone, so a link destination whose mode was never re-applied is not named in modes-kept while its entry reads unchanged; the doc comment states the link is deliberately left alone because the bytes compared were its target's. — `runtime/src/primitives/apply_manifest.rs:484-509`
    outcome: waived
    reason: "The doc comment and the test an_unchanged_destination_that_is_a_link_is_not_chmodded_through state it as the design: the mode is a property of the file the link names, which the destination check did not judge."
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — raw_writes_allowlist counts only calls spelled write_atomic or write_atomic_bytes before the trailing test module, so a rewrite through std::fs::write, File::create, an aliased import or code after a test module is not seen; its doc comment names the first three limits, and line_ending_discipline counts guarded writers from the other side. — `runtime/src/primitives/guarded.rs:100-180`
    outcome: waived
    reason: The limits are stated in the module doc, a grep of non-test code found no std::fs::write or File::create rewriting a project file read first, and the check is a review aid, not a claim of proof.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — the CLI flag hydration is a table of 21 hydrate_field calls and tests prove only the shared helper and two primitives, so a call dropped or pointed at the wrong argument (applied against expired waivers, say) fails no test; every_mcp_argument_has_a_cli_form pins clap presence only — `runtime/src/main.rs:339`
    outcome: waived
    reason: d3192610 records the hydration helper proved red with its assignment removed, and each of the 21 calls pairs a flag with its same-named field, so a swap shows in review as a name mismatch
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: perf — each assessSpecQuality request reads and canonicalizes the spec once and runs the read-size check twice (fits in the builder, then again in bound_lists), each of which reads and parses the project config, so a 192-rule walk does about 400 config parses — `runtime/src/interpreter/payload.rs:1329`
    outcome: waived
    reason: each parse is a sub-millisecond read of one small file and the walk is bounded at 192 requests, each of which waits on a host round trip that costs seconds
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — session-file tier resolution (newest_existing) probes with exists(), which follows links, so a dangling link at the newest tier reads as absent and the next older tier is chosen — `runtime/src/schema/paths.rs:158`
    outcome: waived
    reason: a link leaving the project is refused by session::contained before any open, and a dangling link at the newest tier is the contributor's own repair to make; no rule or contract of 022 names the case
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — scripts/mutation/session-file-containment.py records mutation M13 (the ductus exec seed in runtime/src/main.rs) as 'proved by hand with cargo test --bin ductus' because run.py runs only --lib and --test filters. The killing test exists (main.rs an_exec_seed_refuses_a_shared_default_linked_outside_the_project, line 1820) and the call it guards is at main.rs:775, but the proof cannot be re-run, so a later edit that drops that contained() call is caught by the test alone, with nothing showing the test fails without it. — `scripts/mutation/session-file-containment.py:1-12`
    outcome: waived
    reason: The gap is stated in the list's own header and the killing test is in the tree; extending run.py to bin tests is new harness work, an observation about the pipeline's own machinery made while reviewing framework work, which AGENTS.md Workflow waives with its reason.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — scripts/mutation/command-file-containment.py (M6-M10 are unix-only) and scripts/mutation/installed-file-modes.py (M7 and M8 macOS-only, M5 a 50 ms ctime wait) leave EXPECTED_SURVIVORS empty, so run.py exits non-zero on a platform where those link or chflags tests do not run; EXPECTED_SURVIVORS is defined as the survivors no portable test can kill, and these are platform-bound. Each list's docstring states the bound. — `scripts/mutation/command-file-containment.py:22-27`
    outcome: waived
    reason: The bound is stated in each docstring and the lists run on the maintainer's macOS tree, where all mutants are killed (10 of 10 per the commit); the harness's platform handling is the pipeline's own machinery.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — session-lock-backoff.py filters every mutant with the substring 'session::' and session-file-containment.py with 'session::tests::', which also match write_session and migrate_session_file tests, so a mutant counts as killed when any matching test fails, not necessarily the named killing tests the docstring lists. — `scripts/mutation/session-lock-backoff.py:30-90`
    outcome: waived
    reason: Every mutant here edits runtime/src/session.rs, whose own tests are the ones the docstring names; the broader substring only widens the net, and the list's purpose, proving some test fails, holds. Harness machinery.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — runtime/tests/line_ending_discipline.rs without_test_module cuts a file at its first '#[cfg(test)]' of any kind, so a '#[cfg(test)]' helper placed mid-file (bounded_lists.rs line 225, rule_verdicts.rs line 41 today) hides every writer call after it from the scan; no scanned file has a writer after such a helper now, and the corpus-size guards would not notice one. — `runtime/tests/line_ending_discipline.rs:126-131`
    outcome: waived
    reason: "Latent: checked 2026-11-16, no primitives file holds a text-writer call after a non-module '#[cfg(test)]' item. The file's header already states the lint is per file and not per function."
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: convention — a1683fd8 (task 21), 74f6361c and fbb62dfe, bca9a2fd and b1d319f1 edit migration procedures or registry entries an adopter may already have run (constitution-relocate, ductus-rename, govern-dir-consolidate, criterion-label-backfill, inbox-guidance-refresh, runtime-store-path), where AGENTS.md says to add a later entry instead; each commit states the already-run adopter is converged (task 21) or that a later entry (strip-inbox-guidance) covers it, and the edits serve adopters who have not yet run them — `framework/migrations.toml:1`
    outcome: waived
    reason: Observation about the pipeline's own machinery made reviewing framework work; the commits record why no new entry is needed (already-run adopters converge; strip-inbox-guidance covers inboxes that ran the old one), and none of the edits changes what an already-run adopter's tree holds.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — the bootstrap's curl downloads write to an unquoted -o {tempdir}/... operand; a TMPDIR containing a space would split it, though mktemp -d -t directories on macOS and Linux carry none — `framework/bootstrap/ductus.md:410`
    outcome: waived
    reason: Observation about the pipeline's own machinery; the URLs are quoted, the tempdir is a fresh mktemp directory the step creates, and the runtime path does not use these commands.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — AGENTS.md is 49,987 bytes against the 50,000 read size, so the pre-commit hook refuses any commit that grows it by more than 13 bytes. Not a violation; the gate already exists. — `AGENTS.md`
    outcome: waived
    reason: AGENTS.md is under its limit, and the hook's refusal of a commit that grows it past the limit is the mechanical gate; nothing is violated.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: perf — apply-manifest reads each update or create source twice (the placeholder pre-pass, then the walk or the host-destination check) when the substitutions map is non-empty — `runtime/src/primitives/apply_manifest.rs:158-162`
    outcome: waived
    reason: the an-unsubstituted-placeholder-is-not-a-clean-run scenario states the cost (one extra read per entry, a pre-write pass over every entry) and the owner chose it on 2026-11-12; sources are small local files
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — the REWRITE_SPEC_LINKS description in descriptions.rs states every behavior a listed commit changed except the project-root prefixes (a leading ./ or / in a root markdown file, ./ in the hook, ../ or / in system.md, kept as written) that 38fc39f6 and 54715126 added; it says only spec-root paths named in the referrers. Every claim it does make was checked against the code and holds, including the five lists, counts and refused semantics; the parenthetical that a spec root that is itself a link is followed holds only inside the project, where a root resolving outside is refused as an invalid path (driven on a fixture) — `runtime/src/schema/descriptions.rs:94`
    outcome: waived
    reason: "an omission, not a false claim: the prefix forms are spec-root paths the description already names, 067's data model states the boundary, and the outside-the-project refusal is the primitive's documented InvalidPath error"
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: perf — the sweep reads every markdown file under the spec root into memory before the first write and runs the per-line rewrite and the mention scan over all of them, though only files containing the retiring name can change; a contains check on the name would skip the per-line allocation for the rest — `runtime/src/primitives/rewrite_spec_links.rs:805-866`
    outcome: waived
    reason: the whole-corpus read before the first write is 051's scenario the-spec-root-is-read-before-the-first-write, and the per-file scan is linear in a corpus of hundreds of files run once per fold; no figure or spec states a time bound this misses
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — 92120f45's one-line change at this site (Paths::load now propagates a malformed config) has no test in this file; the halt was verified by driving the built binary on a fixture whose config.toml does not parse (exit 1, error naming the file), and the shared reader's halt is tested by a_document_that_does_not_parse_halts_naming_the_file in schema/paths.rs — `runtime/src/primitives/rewrite_spec_links.rs:684`
    outcome: waived
    reason: Paths::load returns a Result, so the call cannot use the layout without handling the error, and a fallback here would be a visible edit; the commit records its own tests and the M224 mutant for the shared change
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: "other — append-inbox strips a caller-supplied leading marker from its text, but remove-inbox-item compares its item trimmed and unstripped, so text appended with a marker cannot be removed with the same argument (removed: false, no error); the round-trip test uses marker-free text. — `runtime/src/primitives/remove_inbox_item.rs:32`"
    outcome: waived
    reason: remove-inbox-item takes the bullet text as groom reads it from the inbox, which carries no marker; the scenario's normalization applies to the append primitives only, and a no-match is a stated clean outcome.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: bug — label-criteria computes max_label + 1 and counter += 1 on u32 values parsed from a spec, and the release profile sets no overflow-checks, so a hand-written label of 4294967295 wraps to 0 in release (and panics in debug). — `runtime/src/primitives/label_criteria.rs:94`
    outcome: waived
    reason: a criterion label near the u32 limit is hand-written nonsense in a committed spec, not a count any spec reaches; the wrap would assign label 0 rather than corrupt another label.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: "other — check-artifacts' agent_scaffold_destinations lost its project-scope filter and its home-relative filter in b1d319f1 (PROJECT_SCOPES and the starts_with tilde test): every registered agent's MCP target now counts as a path shipped to adopters. With Claude and Pi, both project-scoped, the result is unchanged, but a future host with a user-global target would make a criterion naming a home path skip as shipped instead of being examined. — `runtime/src/primitives/check_artifacts.rs:1620`"
    outcome: waived
    reason: the guard served hosts that are no longer registered; the two that remain are project-scoped, so the filter checked nothing the registry can now hold, and the test the_registry_arm_derives_each_agents_scaffold_paths pins the current set
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — pipeline_view::config_items reads config.unknown_keys with unwrap_or_default, so a DashboardConfig in the dashboard file form (keys moved to the lists file, field None) would render no Unknown config keys line and nothing would say so; the code relies on the comment that the model is built only from the always-Some load_config result. — `runtime/src/primitives/pipeline_view.rs:586`
    outcome: waived
    reason: the only constructors are load_config (always Some) and tests; dashboard's file form clears the field on the result after the model is built, and the view renders from the model, so no reachable path passes None
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: perf — render_help::run loads the host twice, once inside guide and once for the project name, so the config and session files are each read and parsed twice per call. — `runtime/src/primitives/render_help.rs:36`
    outcome: waived
    reason: two reads of two small files per help call, unmeasured; guide is also called directly by the help hook (hook.rs), so passing a loaded host into it would change that call
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — load_scope_files and load_rule_files skip a path that is missing, outside the project or not UTF-8 text, so performReview's scope-files can hold fewer files than the scope the pass was asked to cover with nothing on the request naming the omission — `runtime/src/interpreter/payload.rs:566`
    outcome: waived
    reason: the omission is the documented posture of the builder ('the pass reviews what it can read') and review-runtime-acceleration states the request carries the in-scope files; the walker context's scope and selected lists travel in the legacy tail (or the lists file past the bound), so the host can compare them with scope-files, and compute-review-scope sets deleted files apart before the request is built
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: security — the .gitignore layer of the writeCode secret guard answers 'not ignored' when libgit2 errors (is_gitignored unwrap_or(false)) and is skipped when the project sits in no readable work tree, so a check that could not run looks like one that passed; secret_pattern on the file's basename and its canonical target stays the floor — `runtime/src/interpreter/payload.rs:1964`
    outcome: waived
    reason: the degradation is stated on is_gitignored and on load_plan_relevant_files (gitignore is an opt-in second layer, the secret-pattern check the floor) and writecode-payload-bundling requires no failure mode for the layer; the guard only refuses, so a skipped layer sends no more than the plan's own listed files inside the project
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — routeFold's load_fold_source_scenarios gives a scenario whose section frontmatter cannot be read an empty section (read_scenario_section unwrap_or_default), the same unreadable-looks-empty shape unreadable-scenario-is-reported names for read-spec — `runtime/src/interpreter/payload.rs:1136`
    outcome: waived
    reason: the scenario is still listed by slug, so the fold's host sees it exists, and the section is context the route decision does not key on (the scenario crosses over unchanged, as the builder's doc states); unreadable-scenario-is-reported governs the open-question collector, which this reader is not
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: perf — build_perform_review_request runs load_scope_files and load_rule_files in each of the five passes, so the whole scope and all loaded rule files are read from disk five times per review although the loaded-rule-files list needs only names and rule-files only the pass's own files' contents — `runtime/src/interpreter/payload.rs:463`
    outcome: waived
    reason: local file reads once per human-timescale review pass, against an LLM call that dominates; the performance-backend rules are design-time commitments for a deployed service and do not fire against a local stdio runtime
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — MARK_CRITERION, SET_STATUS (and MARK_TASK) say the call is refused with changed-since-read when the file changed between the read and the write, but a flip or status change that changes nothing writes nothing (mark_criterion.rs and set_status.rs guard the write with previous != checked and to != from), so such a call succeeds whatever another writer did; only MARK_TASK states the no-op writes nothing. — `runtime/src/schema/descriptions.rs:70`
    outcome: waived
    reason: a call that writes nothing has no write for the clause to refuse and leaves no lost update, since the file already holds the requested state when read; the clause is stated for the calls that write
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: convention — about thirty descriptions repeat the same past-the-read-size sentence (form is file, lists-file names the JSON file under .ductus/results/ holding the moved lists whole) and ten repeat the changed-since-read sentence in near-identical wording; the copies already differ (DASHBOARD's variant above), and a macro or shared fragment would hold one. — `runtime/src/schema/descriptions.rs:26`
    outcome: waived
    reason: each description is the one text an MCP host and the --help output show for its primitive (the file's own header), so it must stand alone; a concat-style fragment would change how every constant is built and none of the copies is wrong except the one named above
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: "other — a stdout reader that has gone is a quiet exit 141 for every result written through write_stdout_line, but ductus exec (protocol envelopes written by the interpreter and emit_exec_error) and gate-confirm still report it as exit 1 or 74 with a stderr message. Driven on a fixture: resolve-session exits 141 with empty stderr; exec of an unknown command exits 1 and prints 'failed to emit error envelope: Broken pipe'. No panic in either, and the scenario a-closed-stdout-is-a-quiet-exit scopes the fix to the result emitters in main.rs. — `runtime/src/main.rs:733-748`"
    outcome: waived
    reason: the scenario's Context names the result emitters in main.rs as the sites and its test covers three of them; exec's stdout is the walk's protocol channel, where a closed reader ends the walk with an error status distinct from a panic, which the scenario's second behavior requires, and nothing is written twice
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: "other — the 21 --{name}-json flags are each hydrated by one hydrate_field call in main.rs (checked: 21 flags in schema/primitives.rs, 21 calls, every flag paired with its own field), but only process-waivers' fired-json and write-review's fix-rounds-json are driven by a test; every_mcp_argument_has_a_cli_form checks that a flag exists, not that main.rs reads it, so dropping a hydrate_field call for any of the other 19 passes the suite and silently sends an empty list. The commit message records one mutation proof only. — `runtime/src/main.rs:1719-1814`"
    outcome: waived
    reason: scenario every-mcp-argument-has-a-cli-form requires one test that every MCP argument has a CLI form, which every_mcp_argument_has_a_cli_form meets, and the hydration test the commit adds proves its behavior for two flags; the other pairings were read and are correct today, and no loaded rule's Statement is violated by the gap
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: bug — ignore_everything writes the self-ignoring .gitignore of a lock directory under whichever lock the caller holds, and .ductus/locks now holds two lock files (append-task.lock and compare-and-set.lock) that do not exclude each other, so two first-use callers (append-task, and a mark-task or other guarded writer) can both find the file absent and rename onto it at once; the function's own comment says Windows refuses that rename with os error 5, so the loser fails. Unix lets the last rename win. Not run on Windows; read from lock_file_waiting and its two callers. — `runtime/src/session.rs:339-345`
    outcome: waived
    reason: needs a fresh tree, two different writers inside one instant and Windows; both writers write identical bytes and the failed writer's operation fails with an Io error naming the file and succeeds on the re-run the error calls for; no run has observed it
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: security — ductus parse FILE reads any path it is given with no containment and prints the parsed procedure (the whole AST, content included) when the file is Procedure-shaped markdown; every primitive path argument goes through validate_contained. The subcommand is CLI-only (excluded from the MCP registry by NON_PRIMITIVE_SUBCOMMANDS) and is driven by scripts/lint-procedure-parseability.sh over framework/commands. — `runtime/src/main.rs:635-681`
    outcome: waived
    reason: a local CLI debug and CI surface the MCP server does not expose, supplied by the operator or a script, and an agent that can run it can already read the same file with its shell; no host-to-runtime trust boundary lies between the path's supplier and its reader, and the plan's path-argument section scopes the check to primitives
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — host.rs, paths.rs, session.rs, check_artifact_size.rs, discover_rule_files.rs, fix_rounds.rs, check_orphaned_references.rs and dashboard.rs each hand-roll the parse-then-PrimitiveError::Toml-naming-the-file step, with no shared helper — `runtime/src/host.rs:131`
    outcome: waived
    reason: each site names a different typed target and a different absent-file rule, so a shared helper would take the target type and the absence policy and save one map_err per site; a refactor across eight files that adds no requirement
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: perf — a performReview or writeCode request is serialized and measured twice per build, once by the body step and once by bound_lists, and each measure re-reads the config for the read size — `runtime/src/interpreter/payload.rs:507`
    outcome: waived
    reason: one request per host round trip, each measured twice at the size of the request itself, against a model call that takes seconds
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — the two CLI json-flag tests drive 2 of the 14 hydration arms task 24 added (fired-json and fix-rounds-json), so deleting or mis-wiring another arm leaves both green while the flag is ignored; the commit records a mutant for each test, not for each arm — `runtime/src/main.rs:1774`
    outcome: waived
    reason: each omitted arm is one hydrate_field call whose flag and field names were read pairwise here and agree, and the commit records how each test was shown to fail
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — M7 to M18 (askClarifyQuestion and verifyCriteria mutants) list a_request_exactly_at_the_read_size among their killing tests, but that test builds only assessSpecQuality, so it cannot kill them; M1 to M37 also list a_malformed_read_size_halts_* tests that kill only the swallow mutants. The over-listed filters only add test runs and name no behavior that does not exist; the killing tests of each mutant are named too. — `scripts/mutation/exec-requests-bounded.py:30`
    outcome: waived
    reason: Harmless over-listing in a framework mutation list, the pipeline's own machinery; every mutant checked also lists a test that kills it, and removing a filter changes no verdict.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — c01b86e0 (rmcp 3.5.1 to 3.7.0, tokio 1.54.1, typed-path 0.12.3 to 0.13.0, 23 packages) records only that cargo build --release --locked is clean; the other lockfile commits in the window each record clippy and the test suite. The pre-commit hook runs both when runtime/ is staged, and every later bump in the window records them. — `runtime/Cargo.lock`
    outcome: waived
    reason: A commit-message evidence gap on a lockfile-only change the hook gated; the lockfile at HEAD is exercised by every later gated commit, and no dependency pin policy (BE-DEPS-002) is broken.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — runtime-release.yml installs cargo-zigbuild and cargo-cyclonedx by exact version with cargo install --locked, not by commit or hash, while ziglang carries a sha256; the comment above the zig step says both are pinned under SEC-DEPS-001 — `.github/workflows/runtime-release.yml:187`
    outcome: waived
    reason: cargo checks a crate against the checksum in the registry index and a crates.io version cannot be overwritten, as 022's plan Release workflow section states; the pins change only through scripts/check-runtime-currency.sh.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — install.sh copies the mktemp file to the installed bootstrap, which therefore lands at mode 0600 (verified on a fixture), while the settings seed beside it is written at 0644 — `install.sh:203`
    outcome: waived
    reason: git tracks only the executable bit and the file is read by its owner's agent; no behavior or contract depends on the mode.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: tests — after b1d319f1 ported the Auggie fixture to a Pi-shaped one, no exec subprocess test reaches the claude-style commands/<project>/ candidate through ductus exec; the candidate order is asserted in host.rs (command_file_candidates_cover_claude_style_then_pi) and the installed claude-style path through the MCP server in tests/mcp.rs — `runtime/tests/exec_subprocess.rs:446-500`
    outcome: waived
    reason: locate_exec_command walks a candidate list and is agnostic to which layout produced a candidate, and that list is asserted at the unit level, so the end-to-end exec path loses no distinct branch.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — scripts/audit/permission-entry-shape.sh counts the extracted entries of the allow and deny sections together (entry_count), so a deny section whose bullets stopped parsing leaves a clean result while allow still yields entries; its closing line reports the combined count, a count of what was examined, so the result is not a bare zero — `scripts/audit/permission-entry-shape.sh:205-208`
    outcome: waived
    reason: Observation about the pipeline's own audit machinery, made while reviewing framework work; the script reports the combined count it examined and locates both section headings, failing when either is absent, and the deny section's bullets are the same grammar as the allow section's.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — runtime.yml's build-and-test job runs npm ci on three images with no npm audit signatures step, where framework-checks.yml runs one after its npm ci; the installed markdownlint tree is a test input, shipped in no artifact — `.github/workflows/runtime.yml:173-175`
    outcome: waived
    reason: BE-DEPS-004 asks for the verification before a dependency is built into or shipped with an artifact; the tree installed here is a test tool, ships in none, and framework-checks.yml verifies the same lockfile's signatures on every push and pull request.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: "convention — line_ending_discipline.rs without_test_module cuts each primitive file at its first #[cfg(test)] marker, as the known raw-write allowlist test does for guarded.rs; a writer placed after a mid-file test item would go unexamined. Measured over runtime/src/primitives: no file has a write call only after its first cfg(test) marker, so nothing is hidden today (rule_verdicts.rs, bounded_lists.rs, guarded.rs, mod.rs and write_review.rs carry a marker before non-test code). — `runtime/tests/line_ending_discipline.rs:126-132`"
    outcome: waived
    reason: "latent only: no primitives file has a text write after its first test marker today, measured by scanning every file; same class as the known allowlist-test finding, which its owner is already disposing"
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: convention — FE-TIMING-001's Verification yields a session lacking an idle or absolute timeout to BE-AUTHN-005 (security-backend.md) with no 'where security-backend.md is also loaded' condition, which the 008 data-model's Verification phrasing item 6 asks of a frontend rule yielding to a backend owner. The case it names is one FE-TIMING-001 never flags (it flags a spec that introduces a limit and commits to none of turn-off, adjust or warn-and-extend), so no case is lost when security-backend.md is absent. — `framework/rules/accessibility-frontend.md:319`
    outcome: waived
    reason: "A rule-text edit on a rule surface 008 owns, in a rule file whose change the owner decides, and the clause routes nothing: the yielded case is not one this rule flags. Observation about the pipeline's own rule machinery made while reviewing framework work."
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — FE-LOAD-007's closing sentence names BE-PAYLOAD-003 and BE-CACHE-004, owners in performance-backend.md, with no 'where performance-backend.md is also loaded' condition, which 008 data-model Verification phrasing item 6 asks of a yield from a frontend rule to a backend owner — `framework/rules/performance-frontend.md:129`
    outcome: waived
    reason: "the sentence marks scope, not a yield: FE-LOAD-007's flag set is the cache policy of build-emitted assets and the HTML that references them, which never includes an uncompressed asset or another server response, so with performance-backend.md unloaded no case goes unflagged; the Not-flagged exceptions that do yield (BE-API-001) carry the condition. The pipeline's own rule-file machinery, not 022's contract."
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — QUAL-STUB-001's Verification yields a published API schema that can diverge from its implementation to api-backend.md BE-SCHEMA-002 with no load condition, though quality-cross.md is a cross file and the owner a backend file; item 6 of 008's data-model Verification phrasing (added in 74f6361c) asks such a yield to read where api-backend.md is also loaded, so a project without that file keeps the case. 74f6361c conditioned only BE-CACHE-004's yield and CFG-ENV-006's; QUAL-STUB-001's predates the item and was not swept. — `framework/rules/quality-cross.md:11`
    outcome: waived
    reason: A rule-file wording gap in a rule owned by spec 036 and the rule-format owned by 008, found while reviewing 022's window of rule-file edits; it is pipeline machinery, not 022's runtime, and 022's code does not break its contract. Waived per AGENTS.md Workflow (pipeline machinery observations are waived with reason). The fix would land in 036's rule text, another spec's directory.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — Instructions step 5 and 6 call merge-managed-block, whose description now says a changed-since-read refusal is cured by running it again, while the State A rule (line 340) says a primitive refusal halts the run and never falls back; a changed-since-read error names the file, so by line 340's own test it halts the run rather than re-running the one step. No window commit of this file introduced the tension (the guard is 022 task 38) — `framework/bootstrap/ductus.md:340`
    outcome: waived
    reason: Halting names the file and leaves the run restartable; /ductus is idempotent, so the operator's re-run is the description's run it again one level up, and nothing proceeds on unwritten state.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: "security — the seeded Bash(.ductus/bin/ductus enforce-manifest *) deletes any file matching its glob inside the project with no prompt (checked on a fixture: a directory under the project lost its markdown file; a directory outside the project was refused for its parent-directory component); plan section Agent reach decides only run-another-command, write-outside-project and host-settings routes — `framework/bootstrap/ductus.md:64`"
    outcome: waived
    reason: Step 8 runs it, it is bounded to the project by the traversal check and the protected-destination screens, and a deletion inside a git work tree is recoverable; the plan's three categories do not include project-internal writes.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: security — Pointer materialization steps 3 and 4 put the Branch 1 [runtime] path into the ln -sf and cp command strings with no quoting or character rule, where {pin} and the ref get an explicit grammar for the same reason (later steps interpolate them); Branch 1 step 3 already executes that path with --version, and the seed grants neither command, so each prompts on Claude — `framework/bootstrap/ductus.md:461`
    outcome: waived
    reason: The committed path already names a binary this run executes (048's stated escape hatch for a project-supplied runtime), so a quoting rule adds no boundary the executing step does not already cross.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: security — the framework archive, whose files include .githooks/pre-commit that runs on every commit, is fetched with no digest check (fetch-archive returns verified false without a sidecar, and --ref=main names a moving ref), where the runtime binary is held to a missing-sidecar-is-a-failure rule — `framework/bootstrap/ductus.md:32`
    outcome: waived
    reason: "Recorded design of 015, 048 and 061: GitHub's source tarballs carry no sidecar, the ref is chosen by the operator, and the fetch is HTTPS-only with TLS 1.2 or later; no commit in this window changed it."
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: perf — framework/bootstrap/ductus.md is 159,893 bytes read into context on every /ductus invocation (line 845 says so), and the Permission Setup paragraph at line 163 alone is about 4.6K characters restating plan section Agent reach (the xargs disclosure, the curl and tar rule, the pointer-link prompt); the commits in this window grew that paragraph while removing three hosts' text elsewhere — `framework/bootstrap/ductus.md:163`
    outcome: waived
    reason: Plan section Agent reach places each disclosure in this section, so the paragraph is required content; the archive half already moves nine sections out of the file (spec 056) and the line-163 restatement is the disclosure a gate reads.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — analyze.md step 11 (4cc321b9) says a request carrying no loaded-rule-files list makes a load condition false, but a later bounded-request change (task 36/37) moves that list to the file named by request-lists-file once the request is past the read size, leaving only loaded-rule-files-count inline; the step text and data-model line 649 do not say to read it from there. Reachable only when the request is still past the read size after the spec body is dropped, since the list is a handful of basenames, so a default configuration never meets it. — `framework/commands/analyze.md:66`
    outcome: waived
    reason: An observation about the pipeline's own machinery made while reviewing framework work. The list is a few rule-file basenames and moves only when the whole request stays past the read size after its bodies are dropped, which the default 50,000-byte bound does not reach; the data model already tells a host that request-lists-file marks the moved-list form.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: "bug — ductus-procedure.md migration step 2 (a1683fd8) replaced the atomic git mv with mv followed by git add -A for a tracked file, but the recovery branches cover only a failed rename. If mv succeeds and the staging command fails (index lock held, say), the branch text that says the destination does not exist and the adopter ends with both files is false: the inner file exists, the outer path is empty, and only the index is behind. — `framework/bootstrap/ductus-procedure.md:277`"
    outcome: waived
    reason: An observation about the pipeline's own machinery made while reviewing framework work. The worktree ends correct and complete (inner file in place, outer stub written by the create strategy) and git status shows the move as a delete plus an untracked file that the adopter's next add records; the missing line is a new message, not a mechanical edit.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: security — ductus-procedure.md Hook Installation case 5 and the manual snippet interpolate H and P (from git rev-parse --show-prefix, the project's directory path) into git config core.hooksPath {H} and ./{P}.githooks/ductus-pre-commit without quoting; a subdirectory project whose path holds a space or shell metacharacter would split or alter the command the agent runs (BE-INPUT-003's vector-argument requirement, applied as in 064's quoting fix for the release URL). At the work tree root H is the constant .githooks. — `framework/bootstrap/ductus-procedure.md:254`
    outcome: waived
    reason: BE-INPUT-003 does not fire against a markdown step an agent renders, and the path is the operator's own project directory, not caller input. Quoting only the non-empty-P case is a design choice, since the seed's exact rule for git config core.hooksPath .githooks matches the unquoted constant and a blanket quote would make every root project prompt; it is not a mechanical edit.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: reuse — amend.md step 3 of Confirm target and analyze.md step 6 each restate near-verbatim the derive-dependencies handling of unwritable-count and unparseable-count (name each spec from the list or the lists file, edit the key by hand, never read as in sync). — `framework/commands/amend.md:44`
    outcome: waived
    reason: An observation about the pipeline's own machinery made while reviewing framework work. Each command source is read alone as its own instruction set, so a shared reference section would add a lookup step to a safety-net step; the two copies are one primitive's contract and are checked against its description.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: convention — framework/migrations/ductus-rename.md (b1d319f1) no longer converts the auggie, antigravity and opencode registrations and permission entries, so an adopter on one of those hosts who has not yet run the migration gets no conversion. The owner dropped those hosts on 2026-11-11, and an adopter who already ran the entry is unaffected, so no new registry entry is owed. — `framework/migrations/ductus-rename.md:44-62`
    outcome: waived
    reason: host support was dropped by the owner's recorded decision (commit b1d319f1); the migration serves the supported hosts, and an adopter who ran it is already converged
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — fold.md steps 7 to 11 and consolidate.md step 4 and their resumption tables restate rewrite-spec-links, create-scenario and retire-feature behavior (refused-count protocol, kept-tails, the target-is-a-home refusal) that the primitives' descriptions already carry. The copy is accurate against the descriptions read today; it is a drift surface the constitution's pointer-not-copy rule discourages. — `framework/commands/fold.md:73`
    outcome: waived
    reason: an observation about the pipeline's own command text made while reviewing framework work; the restated claims were checked against the compiled descriptions and hold, and no contract of 022 is broken
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — a-closed-stdout-is-a-quiet-exit Context says in the present tense that the result emitters in main.rs write with println! and nothing handles a broken pipe; task 27 replaced them with write_stdout_line (exit 141) and closed_stdout.rs proves it, so Context now describes the defect as reproduced on 2026-10-26, not the tree — `specs/022-deterministic-runtime/scenarios/a-closed-stdout-is-a-quiet-exit.md:8`
    outcome: waived
    reason: The Context narrates the defect as reproduced and dated, and the Behavior section, which is the requirement, holds against write_stdout_line and runtime/tests/closed_stdout.rs; rewriting the narration adds no requirement.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: "other — the scenario's process-waivers summary (expire when the file is gone or the rule no longer fires in a file the run's scope holds) and the review reference's Per-run waiver processing items 2 and 3 omit two carve-outs the primitive's description states: a plan Affected Files entry the scope holds counts as reading a file, and a scope that cannot be read retains a waiver even for a deleted file. — `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md:23`"
    outcome: waived
    reason: Both are summaries of a rule the primitive's compiled description states whole and canonically (PROCESS_WAIVERS); the omissions narrow neither the scenario's tests nor the reference's steps, and a restatement of the carve-outs would be a second copy of a canonical source.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — AGENTS.md is 49,987 bytes against the 50,000-byte read size, 13 bytes of headroom, so the next growth of the file is refused by the pre-commit hook. — `AGENTS.md`
    outcome: waived
    reason: "Inside the limit: check-artifact-size reports no oversized file, and the hook is the existing mechanism that stops growth past it; nothing in the file is wrong."
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — ask-consolidation's Behavior lines for create-scenario and append-task still say 'Atomic via tempfile-in-parent + persist rename'. create-scenario now persists with no-clobber (write_new_atomic) and append-task writes through the compare-before-persist guard; the Edge Cases bullets for both state the exact mechanism. — `specs/022-deterministic-runtime/scenarios/ask-consolidation.md:24`
    outcome: waived
    reason: The line is true at the level it states (a tempfile in the parent, persisted by rename), and the two Edge Cases bullets the commits for tasks 33 and 35 rewrote carry the mechanism, so no reader acts on a wrong claim; a second statement of the mechanism would be a copy that can rot.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — constitution-excerpts-as-skill-resources' Resolved Questions measurement names five anchors totalling 20,657 bytes for /ductus:implement's Reference line, while the line in framework/commands/implement.md now names six anchors plus the rule-file directory. — `specs/022-deterministic-runtime/scenarios/constitution-excerpts-as-skill-resources.md:52`
    outcome: waived
    reason: The figure is a dated measurement (2026-08-30) recorded as the evidence for a decision, with its method (the five anchors and their byte total) stated beside it; a record of what was measured then is not a live claim, and the decision it supports does not turn on the count.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — AGENTS.md is 49,987 bytes against the 50,000-byte default read size (no [artifacts] read-size-bytes is set), 13 bytes of headroom, so the next addition to it must be offset by a cut or the pre-commit hook refuses the commit. All 77 links and every backticked repo path in it resolve, and its anchor references resolve (rules-1 is the second Rules heading). — `AGENTS.md`
    outcome: waived
    reason: AGENTS.md is within its read size and has no dead reference; the hook's refusal of a commit that grows it past the limit is the control, and the limit is the constitution's own bound, not a defect of this window's change.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: "other — the scenario slug ductus-bootstrap is cited as a spec 022 scenario in seven live places, but the scenario file is govern-bootstrap.md (title Ductus bootstrap); no file named ductus-bootstrap ever existed in git history. 022's plan.md line 338 links it correctly with the label ductus-bootstrap and the path govern-bootstrap.md. Citations outside this part's table: runtime/src/main.rs:866, runtime/src/primitives/fetch_archive.rs:5, scripts/lint-procedure-parseability.sh:78, specs/022-deterministic-runtime/plan.md:338, scenarios/apply-manifest.md:9, scenarios/runtime-primitive-structural-bugs.md:13, runtime/tests/fixtures/ductus-basic/framework/bootstrap/install.md:28. — `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md:1`"
    outcome: waived
    reason: "Not mechanical: the repair is a choice between renaming the scenario file to ductus-bootstrap.md (one rename and one plan.md link; the digest key in analysis.md regenerates) and re-pointing seven prose citations in four directories, including a runtime/ comment batch. The scenario is reachable by its link in plan.md and its title, so no reader is sent to a missing file by a link; it holds no requirement."
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — two Resolved Questions in this part say a real adopter bootstrap verifies or is needed for a change (an-unsubstituted-placeholder-is-not-a-clean-run line 32, every-mcp-argument-has-a-cli-form line 31), while AGENTS.md Workflow now says no real adopter run exists and the scratch-adopter bootstrap stands in (owner, 2026-11-16); 6464d1a9, in the window and naming 022, made that edit in 022's tasks.md and left the two scenarios. — `specs/022-deterministic-runtime/scenarios/an-unsubstituted-placeholder-is-not-a-clean-run.md:32`
    outcome: waived
    reason: Each is a decision record in the owner's 2026-11-12 words, and a sweep keeps the record of the decision it sweeps (AGENTS.md Gotchas); the decision itself, to verify through a bootstrap, still holds, and the 2026-11-16 stand-in is recorded in AGENTS.md Workflow and 022's tasks.md.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: convention — the Exec arguments paragraph sits between the inbound messages' JSON-shape sentence and the gate-response paragraph that continues the same topic — `specs/022-deterministic-runtime/data-model.md:124`
    outcome: waived
    reason: the move would change no claim, rule or behavior, which the Observations rules in framework/reference/review.md say is no observation
    decided-at: 2026-11-17T19:31:01Z
    decided-by: rule
  - key: other — no list under scripts/mutation/ records task 51's checker mutants — `scripts/check-npm-audit.py`
    outcome: waived
    reason: scripts/mutation/run.py applies Rust anchors and runs cargo test; the checker's mutants run through the test's CHECKER override, as e254a3f8 and this round's commit record
    decided-at: 2026-11-17T19:31:01Z
    decided-by: rule
  - key: other — --package-lock-only judges the lockfile alone and passes against a package.json out of step with it, and runtime-currency.yml runs no npm ci — `.github/workflows/runtime-currency.yml`
    outcome: waived
    reason: framework-checks.yml runs npm ci, which fails on a lockfile out of step with package.json, on every push and pull request, so such drift cannot reach main without failing that run
    decided-at: 2026-11-17T19:31:01Z
    decided-by: rule
  - key: convention — scripts/npm-audit-allowed.json's listed field is read by nothing — `scripts/npm-audit-allowed.json`
    outcome: waived
    reason: a note for the list's reader of when and under what decision the entry was listed, as a decision's decided-at is; the checker reads the four fields its contract names
    decided-at: 2026-11-17T19:31:01Z
    decided-by: rule
  - key: convention — parse_args is hand-rolled where argparse would do — `scripts/check-npm-audit.py:95`
    outcome: waived
    reason: the four-flag parser keeps the step's exit-2 nothing-was-judged message for an unknown argument, which argparse's own usage error would replace
    decided-at: 2026-11-17T19:31:01Z
    decided-by: rule
  - key: security — `is_internal_v6` in `runtime/src/primitives/fetch_archive.rs` folds IPv4-mapped and NAT64 addresses back to the IPv4 they carry but not IPv4-compatible, 6to4 or Teredo forms — `runtime/src/primitives/fetch_archive.rs`
    outcome: waived
    reason: No loaded rule names IPv4-compatible, 6to4 or Teredo forms, and every range BE-INPUT-007 and BE-INPUT-016 enumerate is screened, so widening the screen to them is a new requirement, not a chore.
    decided-at: 2026-11-19T15:52:41Z
    decided-by: rule
  - key: security — `load_scope_files` in `runtime/src/interpreter/payload.rs` sends each scope file's content in the `performReview` request with a containment check only; the secret guard runs only for `writeCode`'s plan-relevant files — `runtime/src/interpreter/payload.rs`
    outcome: waived
    reason: "No loaded rule or 022 contract states a secret guard on performReview's scope: the data model and scenario writecode-payload-canonicalize-paths scope the guard to writeCode, so adding one is a new requirement, not a chore."
    decided-at: 2026-11-19T15:52:41Z
    decided-by: rule
  - key: other — `read_envelope` in `runtime/src/io.rs` reads each `ductus exec` stdin line with no length cap — `runtime/src/io.rs`
    outcome: waived
    reason: AGENTS.md names BE-INPUT-006 among the rules that never fire against the runtime, a local stdio process whose only peer is the host that spawned it.
    decided-at: 2026-11-19T15:52:41Z
    decided-by: rule
  - key: other — `every_json_flag_help_states_its_arguments_shape` in `runtime/src/main.rs` compares field names only, and `scripts/mutation/json-flag-help-022.py` has no mutant for type labels or three developer-note regex arms — `runtime/src/main.rs`
    outcome: waived
    reason: QUAL-TEST-001's Not flagged clause covers a test whose mutation list records how it was shown to fail, as M1 to M4 do for the named behaviors; mutants for the type labels are hardening no criterion asks for.
    decided-at: 2026-11-19T15:52:41Z
    decided-by: rule
  - key: other — `every_mcp_argument_has_a_cli_form` in `runtime/src/main.rs` starts an in-memory MCP server to read schemas that `tool_input_schemas` now returns directly — `runtime/src/main.rs`
    outcome: waived
    reason: The test proves the served tools/list response, which tool_input_schemas does not build (no reject_unknown_fields or flag_always_loaded), so replacing it would change which surface the test proves.
    decided-at: 2026-11-19T15:52:41Z
    decided-by: rule
  - key: other — the command-file lookup ladder is built twice, by `exec_candidates` in `runtime/src/main.rs` and `locate_command_file` in `runtime/src/interpreter/payload.rs` — `runtime/src/main.rs`
    outcome: waived
    reason: Both take their installed candidates from Host::command_file_candidates, so the layout set lives in one place; merging the two ladders is a refactor of two callsites, not a chore.
    decided-at: 2026-11-19T15:52:41Z
    decided-by: rule
  - key: other — scenario `the-pi-command-candidate` names `main::locate_exec_command` as a callsite, though `main::exec_candidates` is the function that calls `Host::command_file_candidates` — `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
    outcome: waived
    reason: locate_exec_command is the callsite that walks the list and takes the first path that exists, as the sentence says, building it through exec_candidates; the data model and plan name the same function.
    decided-at: 2026-11-19T15:52:41Z
    decided-by: rule
  - key: other — the `plan-basic` fixture's stand-in spec mentions a strict-fields parity check — `runtime/tests/fixtures/plan-basic/specs/005-plan/spec.md`
    outcome: waived
    reason: It is fixture data, the body of a stand-in spec, and describes no live artifact or behavior.
    decided-at: 2026-11-19T15:52:41Z
    decided-by: rule
  - key: other — `warn` in `runtime/src/io.rs` repeats the inline `let _ = writeln!` pattern of `runtime/src/main.rs` and `runtime/src/schema/config_keys.rs` — `runtime/src/io.rs`
    outcome: waived
    reason: Those sites lock stderr once across a loop of lines, which a one-line warn would not do.
    decided-at: 2026-11-19T15:52:41Z
    decided-by: rule
  - key: security — `await_llm_response` and `await_gate_response` in `runtime/src/interpreter/mod.rs` write a host-supplied request-id raw into a stderr warning — `runtime/src/interpreter/mod.rs`
    outcome: waived
    reason: the id comes from the operator's own agent host over a local stdio protocol and the line is a diagnostic, not a log store; the same class as the low-confidence finding recorded for `report_broken_links`
    decided-at: 2026-11-20T01:29:41Z
    decided-by: rule
  - key: other — `merge-managed-block` sets 0644 by path after the rename, so a same-user process swapping the path for a symlink in that window would have the chmod follow it — `runtime/src/primitives/merge_managed_block.rs`
    outcome: waived
    reason: not exploitable beyond the operator's own account on a local tool, and `merge-managed-block` replacing an in-project symlink is a recorded owner decision
    decided-at: 2026-11-20T01:29:41Z
    decided-by: rule
  - key: convention — the `CHECK_STEP_REFERENCES` description omits that a command source or reference that is, or runs through, a symbolic link leaving the project is a skip, and that the subject includes two bootstrap files — `runtime/src/schema/descriptions.rs`
    outcome: waived
    reason: no loaded rule requires a description to carry them and the code is correct; its exit clause, which was wrong, is fixed
    decided-at: 2026-11-20T01:29:41Z
    decided-by: rule
  - key: other — the `DERIVE_DEPENDENCIES` and `DERIVE_REFERENCES` descriptions say a zero `updated-count` means examined-and-clean when `unwritable-count` and `refused-count` are also zero, and those two are absent at zero — `runtime/src/schema/descriptions.rs`
    outcome: waived
    reason: the same descriptions say absent at zero earlier, so a reader resolves it, and no check is made to pass that should not
    decided-at: 2026-11-20T01:29:41Z
    decided-by: rule
  - key: design — `load_scope_files` in `runtime/src/interpreter/payload.rs` drops an in-project file it cannot read from `scope-files` without naming it in `unexaminable` — `runtime/src/interpreter/payload.rs`
    outcome: waived
    reason: the data model documents that an unreadable path is skipped; naming it is a design choice with its own request field and test, not a defect of this window
    decided-at: 2026-11-20T01:29:41Z
    decided-by: rule
  - key: convention — `AGENTS.md`'s `eprintln!` gotcha still names `warn_unknown_keys` and not `ductus::io::warn` and the `print_stderr` lint — `AGENTS.md`
    outcome: waived
    reason: "`AGENTS.md` is 49,793 of 50,000 bytes and the owner's decision of 2026-11-19 is that it takes no edit"
    decided-at: 2026-11-20T01:29:41Z
    decided-by: rule
  - key: other — AC17's no-install-nag claim holds, but every command carries a stop-and-restart halt message for a missing server — `framework/commands/status.md`
    outcome: waived
    reason: "a statement of fact: there is no install instruction and no runtime detection, and the criterion says the no-nag half holds"
    decided-at: 2026-11-20T01:29:41Z
    decided-by: rule
  - key: other — AC8 says `ductus exec` completes the six commands in seconds, and no test asserts a time bound — `runtime/tests/parity.rs`
    outcome: waived
    reason: the criterion's second sentence leaves the extension points' own time to the host, and `parity.rs` states that no per-command bound is applied; measured here at 12 ms to 1.1 s
    decided-at: 2026-11-20T01:29:41Z
    decided-by: rule
  - key: "other: the Resolved Questions split at `97412348` (34 modules in one plan, 42 in two or more, 18 in none) states no counting method, and a re-derivation from first-column spans gives 31, 47 and 16, while agreeing on 94 modules, 77 plans and `commit_attribution.rs` claimed by exactly 079 and 081 — `specs/022-deterministic-runtime/scenarios/routing-ranks-by-claimed-path.md`"
    outcome: waived
    reason: "Not mechanical: the split is the evidence recorded with the operator's 2026-11-23 decision, the method that produced it is not recorded, so correcting it needs the constraint behind the gap found first (§grounding), and the decision turns on the claimants of `commit_attribution.rs`, which both derivations agree on."
    decided-at: 2026-11-24T01:24:19Z
    decided-by: rule
  - key: "convention: only `/ductus:specify` and `/ductus:groom` call `derive-routing-candidates`, so for `/ductus:review`, `/ductus:analyze` and `/ductus:implement`, which route deferred findings, Step 2's rule that a name is no evidence of ownership is prose they walk, with no path claim derived for them — `framework/reference/groom.md`"
    outcome: waived
    reason: "Not this spec's contract: the scenario states the rule in the decision tree because those commands walk it, and giving them the primitive is new scope that no 022 requirement asks for."
    decided-at: 2026-11-24T01:24:19Z
    decided-by: rule
  - key: "other: `claim_rank` trims `/` from both sides, so a directory named without its slash (`src/api`) matches a plan's `src/api/` entry as an exact claim and ranks ahead of a glob, where `compute-review-scope` would not match the pair — `runtime/src/primitives/derive_routing_candidates.rs`"
    outcome: waived
    reason: "Not mechanical: whether a directory named exactly as a plan's directory entry is an exact or a directory claim is a ranking choice the scenario does not make, and either reading ranks it above every word match."
    decided-at: 2026-11-24T01:24:19Z
    decided-by: rule
  - key: "perf: `claim_rank` compiles an `entry_pattern` regex once per plan entry and named path, and `runtime_home` re-reads plans `derive_path_claims` already read when a runtime signal fires — `runtime/src/primitives/derive_routing_candidates.rs`"
    outcome: waived
    reason: "Not measured, and no performance rule file is loaded for review: the work is plans times the paths one description names, a small product, and nothing shows it costs a run."
    decided-at: 2026-11-24T01:24:19Z
    decided-by: rule
  - key: "convention: `section_label_lines` and `check-rule-ids`' heading-ID scan read fenced lines while `parse_rule_sections` and `other_headings` skip them, so a project's rule file with a fenced example heading would be read two ways — `runtime/src/primitives/rule_sections.rs`"
    outcome: waived
    reason: "Not mechanical: skipping a fenced ID changes which IDs a rule file defines to `check-rule-ids`, which the rule-ID grammar in 008's data model does not decide, and no rule file in this project holds a fenced heading."
    decided-at: 2026-11-24T01:24:19Z
    decided-by: rule
  - key: "perf: the `ReviewGateBlock` variant doc comments are 8,210 bytes of the 16,087-byte `check-review-gate` output schema `ductus mcp` advertises, and carry incident narrative and dates (`2026-09-05` crates.io release) that specs 047 and 066 already hold — `runtime/src/schema/primitives.rs` — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: Observation about the pipeline's own machinery, made while reviewing framework work (AGENTS.md); no loaded rule governs doc-comment length, the schema is fetched lazily per tool, and the claims are accurate. Trimming is a design choice with its own spec, not a defect of the window.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "other: `ProjectFileSize` and `PartSize` repeat the same state/bytes/head-bytes/refused field group with the same doc text, and 19 result types repeat the `form` / `lists-file` / `*-count` triple with near-identical docs — `runtime/src/schema/primitives.rs` — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: Reuse observation on the pipeline's own machinery with no loaded rule; the bounded-list shapes sit under flattened halves that must share no key (the tests `prune_tasks_unexamined_keys_survive_a_round_trip_in_each_shape` and `check_artifact_size_round_trip_in_the_file_form` pin that), so a shared embedded struct would change the wire shape or the round trips; a refactor is its own change.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "other: `write_new_atomic` repeats `write_atomic_bytes`'s create-parent, tempfile, write, sync_all sequence; only the final `persist` vs `persist_noclobber` differs — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: Pre-existing since task 33, no behavioural divergence found, and a shared helper would put a change inside the atomic-write core both guarantees (AC13, BE-RACE-003) rest on for a saving of about fifteen lines.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "security: `validate_no_traversal`'s documented config-sourced path boundary and `resolve_path` (accepts absolute and `..` paths) leave a path read from committed config (`[constitutions.*]`, `[services]`) with no canonicalization or containment, which `BE-INPUT-004`'s Verification counts as user input ('an operator-set environment variable or configuration value, and text committed to the repository that the code turns into a path') — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: "A deliberate, owner-decided exemption stated in the code (AC29, `validate_no_traversal`'s 'The config-sourced path boundary') and in 022's plan §Path arguments ('a path a project's committed config names is the converse'): a sibling checkout such as `../governance` is the layout the manual prescribes, and the runtime is a local process whose operator wrote the config. The offending reads are in `resolve_constitutions::classify` and `resolve_references::classify`, other parts' files; mod.rs only holds the helper and the statement. No `departure` entry records the waiver of the rule, so the host may want one."
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "perf: `compute` re-reads and re-parses the same inputs per call: the 167,462-byte `framework/bootstrap/ductus.md` is read and table-parsed twice (`check_criterion_path_existence` and `check_body_path_existence` each call `adopter_destinations`), each scenario file is read about five times (`read_spec`'s scan, `check_link_adjacent_drift`'s readability pass and scan, `check_body_path_existence`, `check_line_number_citations`), and `paths_in_history` walks every commit once per call with a `get_path` per candidate that never existed. — `runtime/src/primitives/check_artifacts.rs`"
    outcome: waived
    reason: "measured, not a defect at this scale: `ductus check-artifacts` on a local clone of this repo at this review's head, `chore(022): taiki-e/install-action pinned at v2.90.11` (5,271 commits) takes 0.67 s wall (0.43 s user) for 022-deterministic-runtime, the spec with the most scenarios, and 0.18 s for 084; the history walks already stop once every wanted path is found and dedupe blobs; sharing the reads would add a cache type for a saving under a second"
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "perf: `compute` runs `diff_since` twice per call (base to working tree, then HEAD to working tree), each walking untracked directories, and `Attributor::new` is built in `attribute_window` and again in `held_elsewhere`. — `runtime/src/primitives/compute_review_scope.rs`"
    outcome: waived
    reason: Bounded by project size and dwarfed by the history walk last_review_commit and attribute_window already do; no measurement shows the second diff matters, and held_elsewhere returns before building its Attributor when no uncommitted path is a candidate.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "convention: two resolvers answer \"which file is the spec\" for extension requests: `resolve_spec_path` in `runtime/src/interpreter/payload.rs` (askClarifyQuestion, routeFold, verifyCriteria: .md path as given, else feature under the spec root, else path/spec.md) and `spec_file` in `runtime/src/interpreter/mod.rs` (assessSpecQuality: directory path gets /spec.md, no feature fallback) — `runtime/src/interpreter/payload.rs`"
    outcome: waived
    reason: The walker context carries a `feature` and a `path` that name the same spec in every walk (target and read-spec set both), so the two resolvers return the same file; unifying them would change assessSpecQuality's precedence and needs its own scenario, not a chore.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "perf: each request builder serializes its whole payload twice (`fits` in the builder, then again in `bound_lists`) and `typed_with_legacy_context` clones every file body through `serde_json::to_value`; `assessSpecQuality` repeats this, with a fresh read of the spec, once per loaded rule — `runtime/src/interpreter/payload.rs`"
    outcome: waived
    reason: Cost is bounded by one spec (tens of KB) times the loaded rules (a few hundred), a few tens of MB of in-memory serialization per analyze walk, which is small against the LLM round trips each request waits on; caching the measured size would add state across two functions for no measurable gain.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "convention: the exec walker's `error` envelope codes `unknown-primitive`, `primitive-args-mismatch` and `invalid-edit` (and `io-error` from `main.rs`) appear in no spec, data model, scenario or doc, while the other walker codes (`primitive-failure`, `unknown-extension`, `schema-mismatch`, `out-of-boundary-edit`, `lists-file-unreadable`) are named in the data model — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: The data model gives `code` as an open machine-readable string ('e.g. parse-error') and no criterion asks for a closed list of codes, so listing them is a new requirement, not a chore. `unknown-primitive` is unreachable from a parsed command file, since the parser rejects unrecognized primitive names and `dispatch_handles_every_registry_primitive` pins the dispatch arms.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "convention: `mod.rs` extracts a string list from a context key by hand in `write_boundary`, in the `derive-boundary` union in `merge_primitive_result`, and in `note_restored_lists`, while `payload.rs` has `string_array` and `merge_legacy_context` does the same for `RESTORED_LISTS` — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: Reuse pass, with no loaded rule behind it. Each site is a three-line `get/as_array/filter_map(as_str)` chain and the shared helper is private to `payload.rs`, so sharing it widens a module boundary for no behaviour change.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "perf: `Walker::run` clones the whole step list although `self.procedure` is a shared reference, and every primitive dispatch clones the full walker context twice (`dispatch_primitive` clones it, and `handle_primitive` clones it again after a confirmed gate or for `write-analysis`), including lists restored from list files — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: Efficiency pass, no loaded rule file. The copies are per step of one local walk (about 20 to 30 steps), the context holds only what bounded results restore, and the cost is milliseconds against the host's model turns (AC8 names the extension points as what the wall clock is made of). Removing them changes borrow structure with no behaviour change.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "convention: the test `the_review_walk_judges_every_criterion_and_writes_its_tick` builds the same procedure and the same context as the helper `criteria_walk`, in a local closure, rather than calling it — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: Test-only duplication of about 40 lines with no behaviour or claim at stake, and no loaded rule requires one helper; the first test also reads the stream (`verifyCriteria` request) that `criteria_walk` discards, so a merge needs the helper to return it.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "convention: `summary` cuts `COMPUTE_REVIEW_SCOPE` after `(spec 084, AC7)` and `CHECK_AUDIT_RECORDS` after its long first clause, so `ductus --help` lists an unclosed-parenthesis fragment for the first and a roughly 270-character line for the second — `runtime/src/schema/descriptions.rs`"
    outcome: waived
    reason: Display only; the full text is what the MCP tool and `<primitive> --help` carry. The cut is the module's documented first-sentence-or-colon rule, and the old COMPUTE_REVIEW_SCOPE was cut the same way (after `ended`, inside an open parenthesis). The pipeline's own machinery, per AGENTS.md.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "security: `runtime/rust-toolchain.toml` pins the toolchain by version number (1.100.1) rather than by digest or checksum the build verifies; rustup checks each component against the sha256 its channel manifest records but not a publisher signature — `runtime/rust-toolchain.toml`"
    outcome: waived
    reason: "A recorded, documented exception: 022's plan.md, section 'Dependency pinning, provenance, and upgrades' (BE-DEPS-004, 'cargo-audit and the Rust toolchain: an installer gap, documented') and its 'Pinned inputs' paragraph (SEC-DEPS-001) state the pin, rustup's manifest hash check and its limit, with a remediation. The file's own comment names the documented update process."
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "convention: framework-checks.yml and generators.yml carry the same cache-key, mtime-reset and build steps and comment text, and the `toolchain: 1.100.1` input is repeated in 11 steps across five workflows (the 0d35d9be bump edited all 11) — `.github/workflows/generators.yml`"
    outcome: waived
    reason: Pipeline machinery; `scripts/check-runtime-currency.sh` toolchain check holds the 11 copies equal to runtime/rust-toolchain.toml, and a composite action would add a new local action to pin and review.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "security: every job's actions/checkout keeps the default persist-credentials: true, so the job's GITHUB_TOKEN stays in .git/config for the later steps (npm ci, cargo build, scripts); in release-assets that token carries contents: write — `.github/workflows/runtime-release.yml`"
    outcome: waived
    reason: "No loaded rule governs it. Every token but release-assets' is contents: read on a public repository, and release-assets' later steps run only the repo's own cp and bash steps and SHA-pinned actions, one of which (softprops/action-gh-release) uses that token by design; setting persist-credentials: false on 15 checkouts would not remove a reachable exposure here."
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: AC11 says the workflow 'exercises every primitive against fixture inputs', but `.github/workflows/runtime.yml` has no step that does; the claim rests on every primitive module carrying unit tests under `cargo test` and on no test that asserts that every primitive is exercised. — `.github/workflows/runtime.yml`
    outcome: waived
    reason: Every primitive module has tests today (script-checked), so the claim holds; a guard test would be new work on the pipeline's own machinery.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "other: the predicate 'symlink_metadata answers NotFound or NotADirectory' now stands in three places: the new private `is_missing` in mod.rs, `deleted_paths` in `compute_review_scope.rs`, and the `symlink_metadata` match in `rewrite_spec_links.rs` — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: "Reuse, advisory. Sharing `is_missing` (as `pub(crate)`) is not mechanical here: `scripts/mutation/review-scope-cells-and-deletions.py` M4 and M10 quote `deleted_paths`' literal text and would need rewriting, and `rewrite_spec_links` returns an `Io` error for any other kind inside the same match. Three small copies of a two-kind predicate carry no divergence today."
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "tests: the CHANGELOG and `read_recorded_list`'s doc say a directory standing where a record belongs is an error, not an empty list, but `a_dangling_record_is_unreadable_not_absent` pins only the dangling link; the directory case rests on the same `is_missing` line — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: The dangling-link assertions kill a revert of `is_missing` in both functions, and a directory takes the same non-missing branch (`symlink_metadata` succeeds, `read_to_string` errors), so a second test would add no separating input.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "convention: `Walker::new` defaults `command_file` to `framework/commands/{command}.md` for every caller, which is a path the walk never read for any caller that does not call `with_command_file`: the 30 in-module tests, `tests/walker.rs` and `tests/specify_command.rs` (commands such as `test`, which have no such file), and a command `ductus exec` found under the installed config directory or `framework/bootstrap/` — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: The only caller whose envelopes a host reads is `run_exec`, and it always sets the real file. The doc comment on `with_command_file` states the default as a default ('the first place `ductus exec` looks'), not as the file read. Making the argument required would change the `Walker::new` signature at about 40 call sites for no host-visible effect.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "other: spec.md's 'Subprocess interpreter' bullets now carry `request-id` on the four request and response messages, but its `complete` and `error` bullets still omit `runtime-version` (and `error`'s `location`), which `ProtocolMessage` always emits — `specs/022-deterministic-runtime/spec.md`"
    outcome: waived
    reason: Outbound fields are ones a host reads and does not have to send, and a host that ignores them still works, unlike the `request-id` an inbound message must carry. The data model is the protocol's documentation and gives all of them.
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "bug: `invalidated_record` drops a `SCALARS` key's block by column-0 key lines alone, so a record whose list sits at the key's own indent (`skipped-passes:` then `- quality` at column 0, as PyYAML and other YAML emitters write it) keeps the items as orphan lines and `invalidate-review` reports `invalidated: true` over an unparseable `review.md`. — `runtime/src/primitives/invalidate_review.rs`"
    outcome: waived
    reason: only a hand edit or an outside YAML tool writes a list at its key's own indent, since `write-review`'s renderers indent lists, and the next call fails loudly with the parse error naming the file, never a silent wrong result; refusing such a record is a new requirement, not a chore
    decided-at: 2026-11-29T20:10:33Z
    decided-by: rule
  - key: "bug: `parse_atx_heading` strips every trailing `#` from a heading with `trim_end_matches('#')`, so a heading ending in an unspaced `#` such as `### 3. Port to C#` reads as `3. Port to C`, where `CommonMark` closes a heading only on a `#` run after a space. — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: no heading in this repository ends in an unspaced `#`, and `append_task.rs` `pending_task_matching` and its test `dedup_title_matches_a_title_ending_in_a_hash` rely on the trim; adopting CommonMark's closing-sequence rule is a requirement change across both, not a chore
    decided-at: 2026-11-29T20:10:33Z
    decided-by: rule
  - key: "other: `parse_entry_removal` repeats `parse_plan_removal`'s split-on-first-colon grammar for the CLI `--remove <digest>:<...>` form, and only the latter has a test (`a_cli_removal_splits_at_the_first_colon`), so `prune-project`'s `--remove` form is pinned by no test — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: the two parse different forms, a CLI flag value and a list entry, so sharing them is a refactor, and a test of the CLI `--remove` form is new coverage, not a chore
    decided-at: 2026-11-29T20:10:33Z
    decided-by: rule
  - key: "convention: `normalize_rel` re-implements the lexical join that resolves `.` and `..` and returns none on climbing out of the root, as `lexical_in_project` in `runtime/src/primitives/check_artifacts.rs` does, beside `lexical_join` in `check_corpus_links.rs` and `lexical_names` in `host_config.rs` — `runtime/src/primitives/resolve_anchor.rs`"
    outcome: waived
    reason: "`resolve_anchor.rs` and `check_artifacts.rs` normalize different inputs, an anchor's target and a criterion's path, so one shared helper is a refactor across two primitives, not a chore"
    decided-at: 2026-11-29T20:10:33Z
    decided-by: rule
  - key: "reuse: `is_done` is the third copy in compute_review_scope.rs of 'read spec.md from disk, take its frontmatter status' (`transition_is_uncommitted` and the plan-reading loop in `held_elsewhere` spell it too), and resolve_feature.rs holds a private read_status of the same shape — `runtime/src/primitives/compute_review_scope.rs`"
    outcome: waived
    reason: the three reads agree today, read in place by the passes; folding them into one helper refactors 084's primitive, which is not a chore
    decided-at: 2026-11-30T04:18:31Z
    decided-by: rule
  - key: "perf: a walk step 4 stops loads the host config again (`Host::load` in `stop_before_any_step`) although `run_exec` loaded it before the walk — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: one small read of the config and session files on a walk that ends there, which the plan's Cost bullet states; the walker's own load also serves a library `Walker` caller and a config changed after `run_exec` read it, which a namespace passed in would not
    decided-at: 2026-12-01T01:52:25Z
    decided-by: rule
  - key: "convention: the error code `config-unreadable` is a literal in `mod.rs`, `payload.rs` and `main.rs`, not one named constant — `runtime/src/interpreter/mod.rs`"
    outcome: waived
    reason: the runtime's error codes are open machine-readable strings written inline where each is raised, as the stored decision on the exec walker's `error` envelope codes records; `config-unreadable` was already spelled in `payload.rs` and `main.rs` before task 67, and naming one code alone would split the set
    decided-at: 2026-12-01T02:17:56Z
    decided-by: rule
  - key: "convention: targeted_scenario_questions in payload.rs and derive_analyze_seeds in mod.rs keep their own feature lookup beside targeted_feature — `runtime/src/interpreter/payload.rs`"
    outcome: waived
    reason: "each needs the refusal itself, which targeted_feature's Option discards: the first maps it to its own error codes and the second propagates a config error"
    decided-at: 2026-12-01T16:54:12Z
    decided-by: rule
  - key: "convention: runtime.yml's new framework/bootstrap/*.md and configure/*.md globs make its ductus.md and configure/claude.md entries redundant — `.github/workflows/runtime.yml`"
    outcome: waived
    reason: each named entry sits beside the comment saying which test reads that file, and a duplicated path changes no trigger
    decided-at: 2026-12-01T16:54:12Z
    decided-by: rule
  - key: "other: write-boundary-path-normalization's Behavior names absolute and `.`/`..` paths but not the drive prefix, the backslash separator and the empty segment boundary_rejection_reason also rejects — `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`"
    outcome: waived
    reason: "the Behavior's claim holds as far as it goes: an absolute or `.`/`..` path is rejected; the further rejections, a drive prefix, a backslash separator and an empty segment, are stated at boundary_rejection_reason's doc in runtime/src/schema/extensions.rs, and naming them here adds requirements, not a mechanical fix"
    decided-at: 2026-12-01T20:24:11Z
    decided-by: rule
  - key: "other — released changelog entries misstate what their release shipped: 0.60.0's 310 rules (308 at the tag), 0.19.0's unreleased claim and six primitives, 0.3.0's tool counts, 0.42.0's 71 to 69, 0.46.0's write-analysis, 0.23.0's comment-only, 0.29.10's moved scenario path, and five unit-test counts — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entries are history and change no behavior
    decided-at: 2026-12-04T13:13:31Z
    decided-by: rule
  - key: other — `a_brace_that_opens_no_known_token_is_kept` passes against the old function, a scanner guard rather than the fix's proof, and neither the no-closing-brace path nor a multi-line `test result:` sum has a case — `runtime/src/primitives/apply_manifest.rs`
    outcome: waived
    reason: the fix's proof is `a_value_naming_a_placeholder_is_not_substituted_again`, shown failing on the old function; the guard is named as one in e5dfe1fb, and cargo prints one summary line under each of the harness's three invocations, so a multi-line sum is not reachable
    decided-at: 2026-12-04T13:13:31Z
    decided-by: rule
  - key: other — `emit_exec_parse_error` repeats `emit_exec_error`'s envelope-and-warn body — `runtime/src/main.rs`
    outcome: waived
    reason: a refactor of 022's exec error path that adds no behavior
    decided-at: 2026-12-04T13:13:31Z
    decided-by: rule
  - key: convention — compute_review_scope.rs's tests build the Affected Files table three times and a merge commit four times — `runtime/src/primitives/compute_review_scope.rs`
    outcome: waived
    reason: a test-only refactor across 079's, 081's, 083's and 084's tests that adds no behavior
    decided-at: 2026-12-04T13:13:31Z
    decided-by: rule
  - key: other — `blob_text` returns None both for a path absent from the tree and for a non-UTF-8 blob — `runtime/src/primitives/mod.rs`
    outcome: waived
    reason: reachable only through a markdown file committed in a non-UTF-8 encoding, which no project here holds; the doc states the collapse
    decided-at: 2026-12-04T13:13:31Z
    decided-by: rule
  - key: other — `output_within` kills only the direct child on timeout, so npx's node grandchild outlives a timed-out lint — `runtime/src/primitives/mod.rs`
    outcome: waived
    reason: it needs a hung linter under the npx fallback, and the primitive still returns, so no run hangs
    decided-at: 2026-12-04T13:13:31Z
    decided-by: rule
  - key: other — run.py's `--check` validates anchors only, never that a filter names a test, and joins a list's file field under runtime/ with no containment — `scripts/mutation/run.py`
    outcome: waived
    reason: a filter naming no test now errors at a run through `verdict_of`, and the lists are the repository's own, none holding an absolute or `..` path
    decided-at: 2026-12-04T13:13:31Z
    decided-by: rule
  - key: bug — `parse_feature_dir` reads a name holding a `.` as branch-scoped, so `042-support-node-1.5` is dropped and `043-oauth2.1-support` misread, against 051's data-model grammar — `runtime/src/primitives/mod.rs`
    outcome: deferred
    target: specs/051-branch-scoped-spec-numbering/tasks.md
    task: "40"
    decided-at: 2026-12-04T13:13:31Z
    decided-by: andy@stone.dev
  - key: AC17 was written for an optional runtime; commands now detect the absent MCP server and stop with a restart or re-run /ductus message (the constitution's host-integration rule). Judged not an install nag, but the criterion's wording no longer states what is checked — `specs/022-deterministic-runtime/spec.md`
    outcome: waived
    reason: "AC17 still states a property the commands keep: none prints an install nag, and the stop the host-integration rule gives when the MCP server is absent is a halt naming the fix, not a nag; AC16's note records that the runtime became required"
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: "other — under `ductus exec fold` nothing writes the body edit: the walker forwards step 6's writeSpecBody response into the context and dispatches no write (steps 7 to 13 are the host's), and fold.md step 6 says only that the host 'returns the section's new body', not that the host writes it into the upstream spec, while step 9 reads 'once steps 6 to 8 have written' and step 12 retires the only copy. — `framework/commands/fold.md`"
    outcome: waived
    reason: under ductus exec the walker writes no writeSpecBody response for /plan or /specify either, forwarding each through the context for the host, and since task 75 it dispatches nothing at fold.md steps 7 to 13, so no exec walk retires the directory; the markdown host writes the section at step 6 as that step says
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: "bug — `ReviewFinding.confidence` is a free `String` (default empty) with no closed-set binding: write_review.rs buckets with `eq_ignore_ascii_case(\"low\")`, so any other value (a typo, \"Low \", \"medium\") is filed as high confidence and counts toward blocking; the schema advertises no `high`/`low` set, unlike `severity`, which scenario `severity-is-a-closed-set-not-a-string` binds as an enum. — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: "it fails closed: write-review counts any value but low as high, so a mistyped confidence can only over-block, never hide a finding; making confidence a closed set changes the MCP schema, which is no chore"
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: other — `FiredFinding` and `FiredViolation` repeat the same rule/file/site/line-range field group with the same docs; `FiredViolation` only adds `decision-key`, so `process-waivers` and `process-decisions` could share one embedded or base type. — `runtime/src/schema/primitives.rs`
    outcome: waived
    reason: "a refactor that changes no behavior: the two types are the arguments of two primitives, process-waivers and process-decisions, and FiredViolation adds decision-key; sharing a base type would couple their schemas"
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: "other — closed value sets are carried as bare `String`s that the runtime refuses or fixes elsewhere, so the advertised schema hides the legal values: `ManifestEntry.strategy`, `ManifestEntryResult.action`, `MergeManagedBlockArgs.marker_style`, `MergeManagedBlockResult.action`, `MergePermissionsResult.action`, `MergeStatusHookResult.action`, `ExtractArchiveArgs.format`, `SetStatusArgs.from`/`to`, `AnchorReference.kind`, `RuleContradiction.earlier`, `DepartureUnexamined.reason`, `RejudgedFile.reason`, `RuleVerdictsBlock.reason`; the values appear only in doc prose. — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: the runtime refuses an unknown value for each of these where it reads it, and typing the sets as enums changes the advertised MCP schema across primitives, which is no chore
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: "perf — dashboard's load() runs measure_reopenings::counts and check_unreviewed_code::counts back to back, each walking the git history, so every dashboard, render-status and `hook status` call costs about 4.1 s here: measure-reopenings 1.35 s + check-unreviewed-code 2.79 s of 4.1 s — runtime/src/primitives/dashboard.rs fn load — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: AC8 bounds a walk in seconds and no figure states a bound for the status view; the two history walks feed two lines the view prints on every run, Reopenings and Unreviewed code, which read different measures
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: "other — the claim that a substitution key holding a brace 'matches nothing' / is 'incapable of matching' is false for a key holding only `{`: apply_substitutions takes a token's inside as the text between a `{` and the NEXT `}`, which may itself contain `{` (text `{a{b}` has the inside `a{b`), so a key `a{b` could match; the rejection is harmless but the 'exact' justification (AC20, the scenario, the schema doc comment, the module doc) overstates it — runtime/src/primitives/apply_manifest.rs — `runtime/src/primitives/apply_manifest.rs`"
    outcome: waived
    reason: "a placeholder is one framework/bootstrap/ductus.md Placeholder Substitution declares (KNOWN_PLACEHOLDERS), and none holds a brace, so a key holding one matches no placeholder a source holds: AC20's exactness holds against the declared set"
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: other — scripts/mutation/run.py's run_filter calls subprocess.run with no timeout, so a mutant that removes a loop's termination makes the filtered test hang and the harness wait forever, with that mutant applied until someone interrupts it (the finally restores on Ctrl-C or SIGTERM) — `scripts/mutation/run.py`
    outcome: waived
    reason: no list holds a mutant that removes a loop's termination, and a run is started and watched by hand, where Ctrl-C or SIGTERM restores the file; a timeout needs a per-filter figure nothing states
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: other — framework/bootstrap/ductus.md still carries a Windows store path (`~/.ductus/bin/ductus.exe --version` probes, the seed's `chmod +x ~/.ductus/bin/ductus.exe` and `~/.ductus/bin/ductus.exe --version` grants, the {store-path} row), though 048's AC25 says a Windows host halts at the triple table and never acquires into the store, so nothing can create that file; the pointer-side .exe forms stay reachable through Branch 1's [runtime] path — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: the store-side .exe forms are unreachable since 048's AC25 dropped Windows, and harmless, while the pointer-side forms stay live through [runtime] path; removing the store-side grants needs a retired-seed entry and a migration in 048's acquisition surface, which is no chore
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: other — .ductus/docs/agents/developing-ductus.md is 49,998 bytes, 2 under the 50,000-byte read size, so the pre-commit hook refuses any commit that grows it; the next lesson added there must retire text — `.ductus/docs/agents/developing-ductus.md`
    outcome: waived
    reason: "a size near the limit is no defect: the pre-commit hook refuses a commit that grows the part past it, and the next addition cuts restatement as task 74's did"
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: other — artifact-size-bounded.py leaves two main.rs behaviors (`size_check_blocks` reading `skipped_count`, `report_refused_sizes` using the whole result) held only by integration tests run by hand, and says 'main.rs is the binary, which no unit test run here compiles'. run.py now takes `--test NAME` and `--bin NAME` filters (unreviewed-code-084.py M34-M52 mutate src/main.rs that way), so the two are mutable by `--test check_artifact_size_cli unmeasurable`; as written the claim that the harness cannot is stale and the proof is a recorded caveat rather than a measured result. Adding the two mutants needs test-name and anchor choices, so no mechanical edit is offered; not run. — `scripts/mutation/artifact-size-bounded.py`
    outcome: waived
    reason: the docstring's claim is about this list, whose filters run unit tests, and holds; holding main.rs's two behaviors through --bin mutants is new test work, not a chore
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: "other — scope-attribution.py M246 hard-codes the killing test's fixture name (`!= Some(\"1234.1-foo\")`) in its replacement, so it proves the test names that fixture, not that a renamed spec's old slug reading as another spec's is caught; it is killed, but would stay killed under a fixture change only by luck of the literal (low value, advisory). — `scripts/mutation/scope-attribution.py`"
    outcome: waived
    reason: M246 is killed, and its killing test names that fixture, so the replacement fails the behavior as written; a fixture-free replacement would hold no further behavior
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: other — merge-status-hook.py's docstring says M5, M6 and M7's killing tests are Unix-only (`#[cfg(unix)]`), yet EXPECTED_SURVIVORS is empty, whose run.py contract is 'no portable test can kill it'; on a non-Unix machine those three would read as unexpected survivors. Mutation runs are local and by hand (CI runs `--check` only, framework-checks.yml step u), so no run reaches that state today. — `scripts/mutation/merge-status-hook.py`
    outcome: waived
    reason: mutation runs are by hand on a supported platform, macOS or Linux since 048's AC25 dropped Windows, where the Unix-only killing tests always run
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: other — the Unreleased AC15 entry and the 'Each commit is judged by its own tree's configuration' entry narrow what compute-review-scope and check-unreviewed-code report as code, yet carry no BREAKING mark, where 0.66.0 marks every comparable scope-narrowing entry (the 084 AC23 and 083 AC17-AC19 entries) BREAKING, so the release-time count of entries marked BREAKING will leave them out — `runtime/CHANGELOG.md`
    outcome: waived
    reason: 081's plan section 'AC15 and AC16 are additive' classifies these entries additive by BE-COMPAT-001, a classification of 081's that marking them would re-decide; the Unreleased intro now states 083's attribution change as the breaking one, and this run marks 083's own entry BREAKING
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: convention — reopened_under appends a checked box to specs/001-x/tasks.md with the same three lines change_with_tick uses — `runtime/src/primitives/compute_review_scope.rs`
    outcome: waived
    reason: "the two write different file content, box text and subject, so sharing the lines needs a helper over the tick append alone: a test-only refactor that adds no behavior, as the stored decision on this file's repeated test tables decides"
    decided-at: 2026-12-04T20:21:11Z
    decided-by: rule
  - key: "convention: analysis.md's waiver of the 'about 6 s per mutant' grounding advisory says the method for the figure 'is recorded nowhere this repository holds', but .ductus/docs/agents/developing-ductus.md §Proving a test fails records per-mutant times of 3 to 9 s in a worktree after one fresh build (from `run.py`'s per-mutant times, spec 079's tasks 1 and 5); and the job-timeout waiver says the figure 'states ... that it is an estimate' where plan.md's Release workflow paragraph says 'Measured 2026-10-21 by a query not restated here', giving its date and its 15-run population but not an estimate status. So two of the three borderline-grounding waivers still misstate what the plan or the repository holds. plan.md's 'about 6 s' can cite the recorded range instead. — `specs/022-deterministic-runtime/plan.md`"
    outcome: waived
    reason: "analysis.md's decision reasons are the analysis record's, which `/ductus:analyze` writes: this run made plan.md cite the recorded per-mutant range (3 to 9 s), so that advisory's ground changed, and 022's analysis owed after this review judges the job-timeout waiver again against plan.md's 'Measured 2026-10-21'"
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "other: M19 ('the rule load reads a malformed config as no feature') is gone from review-022-task-41.py and nothing in the list says why; this list's docstring states no rule for removing a mutation (the 086 and 087 lists do), and `feature_dir`'s `Paths::load(repo)?` can no longer fail on its only path, because `load_rules` calls `disabled_for_analysis(repo)?` first, which reaches `resolve_rules_dir` and `Paths::load` — `scripts/mutation/review-022-task-41.py`"
    outcome: waived
    reason: M19 is equivalent since 58770da5, when load_rules began resolving the config through disabled_for_analysis before feature_dir, so no test can kill it; this record states why it was removed
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "0.47.0's Note says the clap subcommand enum in main.rs 'is pinned by nothing' and to check it by hand with cargo run -- <name> --help until something pins it. The tree now pins it: spec 022 AC28 asserts set-equality between PRIMITIVE_REGISTRY and the clap subcommands in main.rs and records the manual step as discharged. A reader of the current tree who reads only the released note could believe the surface is unpinned. — `runtime/CHANGELOG.md`"
    outcome: waived
    reason: "a released note stays as written: it was true for 0.47.0, and AC28 records the pin since"
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "other: `OwedWorkSkipReason`, `AuditRecordSkipReason` and prune's `SkipReason` each restate `Untracked` / `NoSpecFile`-style variants with their own docs, and `OwedWorkOfSpec`/`OwedSpec` repeat the unchecked-boxes/unticked-criteria pair. — `runtime/src/schema/primitives.rs`"
    outcome: waived
    reason: "A refactor that changes no behavior: each enum is one primitive's closed wire set, and merging them would couple three primitives' schemas (same reason as the stored shared-struct waivers)."
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "`Attributor::open_plan` re-reads a spec directory's `spec.md` status and `plan.md` through its own `blob_text` calls, while `status_of` and `plan_in` already read the same two blobs with caches keyed by the same tree id; `open_plans_at` could compose them and drop the third cache (`OpenPlans::directories`). A refactor changing no behavior. — `runtime/src/primitives/commit_attribution.rs`"
    outcome: waived
    reason: A refactor that changes no behavior; the two shapes read each blob once per tree id either way, so nothing measurable is gained.
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "other: reuse: prune_project::search and prune_project/moves.rs::search each hold the same loop (validate_contained, InvalidPath to outside-project, fs::read failure to unreadable, files_searched count, then an extend of the undecodable list); a shared reader returning (bytes, outside, unreadable) would state the three-way outcome once. — `runtime/src/primitives/prune_project/moves.rs`"
    outcome: waived
    reason: "A refactor changing no behavior: the two searches differ in candidate set (catalog excludes the spec root and every subject, move includes them), in what a hit is (identifier substring vs boundary-checked occurrence) and in return shape, and both are held by per-search mutation-listed tests (M23-M25, M114-M115, undecodable-tracked-paths-022 M-list); extracting a helper now would touch both for no behavior change."
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "perf: a prune-project preview naming a move runs prune_project::search and then moves::search, each reading every tracked file whole into memory, so the tracked tree is read twice per call. — `runtime/src/primitives/prune_project.rs`"
    outcome: waived
    reason: Operator-triggered local preview on a tracked tree; the two searches have different candidate sets and match rules, so sharing the reads changes the code's structure for a bounded constant factor, and no spec or rule states a read budget for this primitive.
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "convention: `derive_dependencies::compute_between` and `derive_references::compute_between` carry the same per-spec loop (leaves_project screen, is_file, ReadSnapshot, unterminated-frontmatter check, frontmatter_parses guard, staged filter, write_if_unchanged with refused) in two copies kept in step by comments and twin tests, and the two `splice_*` functions repeat the skip/continuation bookkeeping — `runtime/src/primitives/derive_dependencies.rs`"
    outcome: waived
    reason: A refactor that changes no behavior; each copy cites the other and the twin tests (a_refused_spec_..., a_tracked_spec_path_that_is_not_utf8_..., the unwritable and subdirectory tests) pin both, and the two primitives deliberately differ in what they match and write, so extracting a shared walk is a design choice for the owning spec, not a mechanical edit.
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "other: the Linux-container recipe in the mutation list's docstring names `rust:1.99.1` while runtime/rust-toolchain.toml pins channel 1.100.1 (bumped in 0d35d9be, before this list was written in 02d1e627); the recipe says rustup installs the pinned toolchain, so it works, but the image tag is a stale pin — `scripts/mutation/undecodable-feature-dirs-022.py`"
    outcome: waived
    reason: "The tag is only a base image: the docstring's own claim is that the image's rustup installs the toolchain the file pins, and the recipe cannot be run on this macOS review (APFS), so a replacement tag's existence and behavior are unverified here; bumping the tag with the toolchain is the owner's call on a Linux run."
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "corpus-walk-visits-once-022 M3 ('the entries are visited in reverse name order') is killed by a_link_to_an_unwalked_directory_in_the_base_is_still_followed, a test named for following a link, not for the sorted visit order the mutant removes. It does pin the order (the assertion broken[0].path == \"specs/a-link/note.md\" and the comment 'a-link sorts before z-real') and the mutant is killed, but the test's name states a different behavior than the mutant anchors on. — `scripts/mutation/corpus-walk-visits-once-022.py`"
    outcome: waived
    reason: "The behavior is pinned: the test's assertion fails under the reverse order and its comment names the route that sorts first; only the test name does not say so, and renaming a runtime test is not worth the churn."
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "convention: the new check_review_record_readable records the review.md failure with the message 'unreadable artifact: ... could not be read, so this check never examined it'. For a review.md that was read and failed to parse (the scenario of the new test), 'could not be read' is not what happened; the description says 'whose record does not parse'. Wording only; the family, severity and path are right (driven: scratch-P19/c1 and c4 return one blocking review-state-drift finding at specs/001-demo/review.md). — `runtime/src/primitives/check_artifacts.rs`"
    outcome: waived
    reason: One shared message serves every unreadable-artifact family and states the consequence (the check never examined it); a parse failure is an unreadable record in 057's and 085's vocabulary (record-unreadable), so no reader is misled about what to do.
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "convention: M12 and M13 in scenario-listing-drops-022.py apply the identical source mutation (is_file in place of symlink_metadata().is_ok()) and differ only in the killing test, so the list's labels ('drop a fixed-name artifact that is a dangling link' and 'the same families drop it below done as well') name two mutations where there is one. Both anchors occur exactly once (checked), and each id is killed by a distinct test per F's account. — `scripts/mutation/scenario-listing-drops-022.py`"
    outcome: waived
    reason: "The duplicate is deliberate: it pins in-progress and done separately by one test each, and the file's own rule (an id is never reused) is kept; merging them would drop one killing test from the run."
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "other: `dashboard` still reports `scenarios-count` and `scenario-open-question-count` as 0 for a scenarios/ directory it cannot list (it takes `.files.len()` and drops `ListedScenarios::unreadable`), the output my first-run finding drove; read-spec, validate-frontmatter and check-artifacts now name the unreadable directory or entry. — `runtime/src/primitives/dashboard.rs`"
    outcome: waived
    reason: "a recorded decision: scenario unreadable-scenario-is-reported, 'The dashboard deliberately discards it', and `count_scenario_files`' doc names the discard; the distinction belongs to read-spec and the analyze skipped list. (File is outside this part's slice, reported for the record.)"
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "bug — derive-routing-candidates' runtime-work source swallows the new list_feature_dirs error: runtime_home returns (None, []) on any Err, and derive_runtime_work (which only pre-checks specs_dir.is_dir()) then records the skip 'no spec's plan lists a `runtime/` path under Affected Files, so the owning spec cannot be derived', a claim about the corpus's plans when the root could not be listed at all; path-claim and spec-corpus do record 'spec root is missing or unreadable' for the same root, so the unreadable root is still named in the result — `runtime/src/primitives/derive_routing_candidates.rs`"
    outcome: waived
    reason: "the root is not silently dropped: the same run's path-claim and spec-corpus sources each record a skip naming the unreadable spec root, and the runtime-work skip is a skip, not an examined-clean result, so QUAL-CLAIM-001's distinction is kept; only the runtime-work reason text is imprecise, advice-only (the module's routing candidates are advice)"
    decided-at: 2026-12-05T15:47:34Z
    decided-by: rule
  - key: "convention: `resolve_sibling` and `lexical_in_project` in this file are two copies of the same lexical `.`/`..` walk, and `check_corpus_links::lexical_join` and `resolve_anchor::normalize_rel` are two more elsewhere. — `runtime/src/primitives/check_artifacts.rs`"
    outcome: waived
    reason: "a refactor that changes no behavior, with no reachable defect: resolve_sibling and lexical_in_project share their walk but differ in the containment test and return type, and one walker would change neither family's trust boundary; none of the copies changed in the window"
    decided-at: 2026-12-05T16:16:22Z
    decided-by: rule
  - key: "other: plan.md's design-record bullet on payload.rs' reads (022 task 41) lists what build_route_fold_request halts on (`path-outside-project` for the contained scenarios directory) and does not name the new halt, `scenarios-unlistable`, which data-model.md's routeFold paragraph, the scenario's edge case and Resolved Question, and the CHANGELOG now state. The plan states the design as it stands, so the new halt belongs beside the existing one. — `specs/022-deterministic-runtime/plan.md`"
    outcome: waived
    reason: Nothing in plan.md says an unlistable directory reads as empty, so no claim is false; the halt is stated in the data model (the canonical shape of the request) and the scenario, and a plan edit would add design text, not a chore.
    decided-at: 2026-12-05T17:50:11Z
    decided-by: rule
  - key: "other: the new guard in scenario_artifact_paths requires scenarios_dir.is_dir(), where read_spec's guard (which the change says it mirrors) does not: a regular file named `scenarios` makes read_dir fail with NotADirectory, which read_spec names unread (scenario-open-questions) while the three scanning families, reading no directory, record nothing for it. So the two do not agree on that input. scenario-open-questions still records it (blocking at done), so the gate is not slipped; only the per-family records differ. — `runtime/src/primitives/check_artifacts.rs`"
    outcome: waived
    reason: "a regular file named scenarios is no directory of scenarios: scenario-open-questions already names it unread and blocks done, and handing it to the scanning families would have them scan it as an artifact, since its read succeeds"
    decided-at: 2026-12-05T17:50:11Z
    decided-by: rule
  - key: A regular file named `scenarios` is dropped from scenario_artifact_paths (per its comment) but check_scenario_consistency records it artifact-unreadable via listing.refusal, and a fold halts on it; unlikely layout, behavior inconsistent with the comment. — `runtime/src/primitives/check_artifacts.rs`
    outcome: waived
    reason: "deliberate per use: a regular file named scenarios is no directory of scenarios, so the families that read each entry as an artifact leave it out, since its read would succeed and scan it, while scenario-consistency and a fold, which read no file, name it or halt, as read-spec names it; no layout this project produces makes one"
    decided-at: 2026-12-05T18:16:36Z
    decided-by: rule
---

# Review — 022-deterministic-runtime

## Summary

Reviewed 022's change since its last review before this run ended, at `d1e42ce3`. This record replaces `2c19aa5d`, the first record this run wrote. After it, the operator chose to fix an observation that record's waiver had left open (P18's, on a `scenarios/` that refuses a listing) and to implement 083's deferred task 81 in this run, so the run went on. Since `2c19aa5d` now ends 022's last review, the window is passed as `--diff-base d1e42ce3` (`base-source: since`) to keep this run's window.

The passes read the scope at `171dd374`, 43 entries. This run's fixes are `3dc1a311`, `477fc367`, `0d952b61`, `640c6016` and `9c25f924` (task 81). Together with `2c19aa5d` and task 81's own entry in `tasks.md` (`31785228`), they brought the scope to 64 entries, and the record is written against `9c25f924`. `compute-review-scope` also lists `2c19aa5d`'s `review.md`, the record this one replaces, which `write-review` leaves out of a run's scope. 083's commits `8be2cf58`, `92953203` and `47a6d947` landed inside the window and changed 10 of those entries.

Read depth was the agent's recommendation, adopted by the operator, 2026-12-05: every entry read whole.

- Sixteen passes parts, P01 to P16, read the 43 entries (4,066,270 bytes) whole. Each ran all five passes with the five loaded rule files read whole (232,248 bytes).
- A criteria part judged the 22 criteria.
- Thirteen re-runs (P01, P04 to P09, P11 to P16) read their parts' fix diffs.
- P17 read whole 17 of the entries the fixes added, and P18 read `runtime/src/primitives/check_artifacts.rs` whole.
- P19 ran the five passes, with every rule file read whole, over:
  - worker F's later fix, with the code around each hunk (38,695 bytes of `check_artifacts.rs` and 30,404 of `runtime/src/primitives/read_spec.rs`, both read whole by P18 and P15 before it);
  - the edits P17 and the re-runs prescribed after their diffs were cut;
  - each later fix's diff, task 81's included;
  - whole, the two mutation lists task 81 brought into scope.
- P20 ran the five passes over 083's hunks in the 10 entries (the agent's recommendation, adopted by the operator, 2026-12-05), and then over its own six edits.

A coverage audit matched every line the fixes changed in a scope entry to a part that read it. So `examined` counts all 64 entries and `unread` is empty.

All 22 criteria are judged met:

- The host re-checked at `3dc1a311` each criterion whose evidence that fix commit touched (AC4, AC5, AC7, AC8, AC10, AC11, AC19 and AC31). The later fixes touched none.
- AC2's text was corrected to name `dashboard`, as the code does, on the operator's decision (the agent's recommendation, adopted by the operator, 2026-12-05).

Findings, all fixed in the run:

- six high-confidence SHOULD: three `QUAL-CLAIM-001` from the passes (an unlistable spec root read as no features, G1, on the operator's decision; a scenario entry the shared listing could not offer, dropped unseen, G2 and G3, a contract break of 022's scenario `unreadable-scenario-is-reported`); one `QUAL-TEST-001`, a report-only test that proved nothing (G4); and P18's two on this run's own fix, a `QUAL-TEST-001` and a `QUAL-CLAIM-001`;
- three low-confidence `QUAL-TEST-001`: two from P19e on this run's mode-000 tests and one from P15 on read-spec's, all of which passed unrun where permissions do not bind.

`Attributor::new`'s finding was deferred to 083's task 27 (the operator, 2026-12-04). That task fixed it in `8be2cf58`, whose hunks P20 read, so it and its deferral are dropped.

Three low-confidence `QUAL-CLAIM-001` findings stay recorded. The one on `list_feature_dirs` comes from a fix worker's note, which the host checked against the code.

Real bugs and contract breaks among the observations were fixed by the rule where the fix was mechanical. Otherwise they were fixed on the operator's decisions of 2026-12-05, each the agent's recommendation, adopted by the operator:

- the commands that resolve a feature surface `resolve-feature`'s `unread`;
- `render-status` tries every open row before cutting one;
- `check-corpus-links` walks each directory once;
- `check-artifacts`:
  - names a `review.md` that does not parse;
  - under link-adjacent-drift, names a dangling `plan.md` or `tasks.md` link;
  - in every family that reads scenarios, names a `scenarios/` that refuses a listing;
- task 81: the shared scenario listing names such a directory, its callers report it, and `ductus exec fold` halts on it with `scenarios-unlistable` rather than retire scenarios it never read.

Of the 122 observations, 78 carry a stored decision, and the other 44 took the rule's dispositions or the operator's. One of those 44 is round 2's NOTE, waived by the rule. The three decisions dropped are of two kinds:

- 2 waivers whose issues this run then fixed;
- `Attributor::new`'s deferral.

Not examined:

- The cases that need a name that is not UTF-8 cannot be built here, since APFS refuses one. They were judged from the code and the Linux-only tests, whose mutants were killed in a Linux container (`scenario-listing-drops-022` M2, `undecodable-feature-dirs-022` M1 to M20).
- No driven trigger confirmed or refuted the three low-confidence findings below.

Recorded nowhere, being on files outside the scope:

- `framework/commands/fold.md` has no `unread` clause (P17). None is needed, since a name that is not UTF-8 parses only as sequential (P13).
- `runtime/src/primitives/resolve_anchor.rs` repeats a bootstrap path literal (P18).
- `framework/commands/status.md` does not state the Inbox line's states (the criteria part). Those states are AC31's and the runtime's to state.
- `framework/reference/analyze.md` §Review state drift does not say that `check-artifacts` now names a `review.md` that does not parse (P19). Worker F's edit there was reverted to keep the file under its 50,000-byte limit.
- 067's `plan.md` still says `scanned_artifacts` and `body_artifacts` test `covers` "before `is_file`", which stopped being true with `3dc1a311` (the host's sweep).

Cost, by the Agent tool's per-subagent count: each passes part used about 270,000 to 430,000 tokens, P19's eight runs 387,623 in all, P20's two 356,515, and the two rounds' re-reads 165,875 and 102,850.

Verified:

- On `9c25f924`'s code, `cargo fmt --check` and clippy were clean and `cargo test` passed 4,398 with 2 ignored, with its new dashboard test run alone.
- M18 to M26 and every re-anchored mutant were killed, and all 146 lists' anchors check.
- framework-checks' and generators' steps passed locally, and `scripts/audit/run-all.sh` passed after each commit.
- CI's runtime, framework-checks and generators runs passed on `3dc1a311`, `477fc367`, `0d952b61`, `640c6016` and `9c25f924`. On `9c25f924` that includes the whole suite on ubuntu and macOS.

The fix-round loop re-read two rounds, both clean:

- from `9b81192e`, the base taken before any fix, to `9e68d7a7`: `3dc1a311`'s and `477fc367`'s 50 paths;
- from `9e68d7a7`: `0d952b61`, `640c6016` and task 81's 16 paths, with one NOTE.

`spec.md`, `plan.md` and `tasks.md` were exempt, since 022's analysis reads them again, and 083's commits were excluded as 083's. The round after them was empty.

2 fix round(s): 2 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

0 of 42 commits in the window left a path to no spec.

22 of 22 acceptance criteria judged met.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

*None.*

## Low-confidence findings

### LOW-CONFIDENCE: QUAL-CLAIM-001 — a plan-listed file the runtime could not read (non-UTF-8 content or name, or an unreadable plan.md) is dropped from plan-relevant-files with nothing naming it

- **File**: `runtime/src/interpreter/payload.rs:2025-2025`
- **Site**: load_plan_relevant_files
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so
- **Finding**: load_plan_relevant_files returns an empty list when plan.md cannot be read, `continue`s past an in-project entry whose canonical name is not UTF-8 (project_relative None) and past one whose content is not valid UTF-8 or cannot be read (read_to_string Err). Only a file absent from disk (a planned-new file) is documented as omitted (writecode-payload-bundling, 'Listed file absent from disk'). The request carries constitution-excerpts-unexaminable and task-unexaminable for the other two of its three loads but no field for this one, so a host cannot tell 'the plan lists no readable file' from 'a listed file was not examined'.
- **Auto-fixable**: no
- **Suggested fix**: Give WriteCodeRequest a plan-relevant-files-unexaminable list (omitted when empty, as constitution-excerpts-unexaminable is) naming each path skipped for a reason other than 'absent from disk', with a test per reason; state it in the writecode-payload-bundling scenario and the data model.

### LOW-CONFIDENCE: QUAL-CLAIM-001 — a directory entry whose read fails is dropped with no skip, so examined omits it unannounced

- **File**: `runtime/src/primitives/check_corpus_links.rs:375-375`
- **Site**: collect_markdown
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so
- **Finding**: `collect_markdown` iterates `entries.filter_map(std::result::Result::ok)`, so an entry the directory stream fails to yield (an I/O error mid-iteration) contributes nothing: no `skipped` record, no `guidance`, and the files it would have held are absent from `examined`. The function's own doc says a subdirectory that cannot be listed or is too deep must each record a skip because 'no caller can notice a list that is one shorter than it should be'; a failed entry is the same state without the record, and a caller cannot tell it from an examined-clean directory.
- **Auto-fixable**: no
- **Suggested fix**: Iterate the entries with a match: on `Err`, push a `CorpusLinkSkip { path: rel_path(dir, repo), reason: "directory-entry-unreadable" }` (one per failing directory) and continue, instead of dropping the error in `filter_map`; add a test through an injected failing entry stream or a Linux-only fixture.

### LOW-CONFIDENCE: QUAL-CLAIM-001 — a spec-root entry whose read fails is dropped with no record, so a feature directory can vanish from every corpus reader unannounced

- **File**: `runtime/src/primitives/mod.rs:4750-4750`
- **Site**: list_feature_dirs
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so
- **Finding**: `list_feature_dirs` iterates `entries.filter_map(std::result::Result::ok)`, so an entry the directory stream fails to yield (an I/O error mid-iteration) is neither listed nor named among `undecodable`, though its own doc says a root that cannot be listed is an error, never an empty list, so no caller reads an unexamined root as one with no features; the same failure one entry down reads as a corpus without that feature.
- **Auto-fixable**: no
- **Suggested fix**: Match each entry: on `Err`, return `PrimitiveError::Io` naming the root, as a root that cannot be listed does, or name the root unread; add a test through an injected failing entry stream.

## Waived findings

*None.*

## Deferred findings

*None.*

## Acceptance criteria

- AC1 — met: runtime/Cargo.toml has one [[bin]] ductus; `ductus --help` lists mcp and exec, and a driven `ductus mcp` answered initialize and tools/list over stdio.
- AC2 — met: runtime/src/schema/registry.rs served_primitives() = PRIMITIVE_REGISTRY less run-generator; driven `ductus mcp` listed 78 tools, framework/runtime-tools.txt's 78 names each a bare <verb>-<noun> but dashboard, which AC2's text now names (operator, 2026-12-05); tests/mcp.rs lists_every_manifest_tool_and_canonical_set
- AC3 — met: runtime/README.md section JSON-over-stdio protocol lists the 7 envelope types, which match the ProtocolMessage variants in runtime/src/schema/protocol.rs, and points at specs/022-deterministic-runtime/data-model.md for the shapes.
- AC4 — met: `ductus parse --check` exits 0 for status, target, analyze, implement, plan, specify and for clarify, review, groom; scripts/lint-procedure-parseability.sh exits 0; amend and help are the only transitional legacy entries in runtime/legacy-prose-commands.txt.; re-checked at 3dc1a311, which edited target.md, implement.md, consolidate.md and review.md: `ductus parse --check` exits 0 for all ten commands and scripts/lint-procedure-parseability.sh exits 0
- AC5 — met: runtime/src/schema/extensions.rs holds AssessSpecQuality/WriteCode/WriteSpecBody Request and Response types with round-trip tests, and validate dispatch for the three; markers `<!-- llm:assessSpecQuality -->` (analyze.md), writeCode (implement.md), writeSpecBody (plan.md, specify.md) are in the commands' Instructions steps.; the markers re-checked at 3dc1a311 (analyze.md, implement.md, plan.md, specify.md, fold.md), and the six request and response types are in extensions.rs
- AC6 — met: .github/workflows/framework-checks.yml step (f) runs scripts/lint-procedure-parseability.sh, which I ran: exit 0, every command and bootstrap file parses or is allowlisted legacy prose; markdown-only-pipeline.yml no longer exists, as the criterion text says.
- AC7 — met: runtime/tests/parity.rs run_parity_case runs `ductus exec` per command and assert_eq!s the stream to runtime/tests/golden/*.jsonl; status, target, analyze, implement, plan and specify cases all pass in the full cargo test.; on the fix commit's code the 13 parity tests pass, implement-basic and review-basic re-blessed for their fixture shas alone
- AC8 — met: the 13 runtime/tests/parity.rs exec walks (the six commands plus review, ductus and others, extension points answered from fixture stdin.jsonl) finished together in 1.32s in the full cargo test.; on the fix commit's code the 13 parity walks finished in 1.40s
- AC10 — met: tests/mcp.rs lists_every_manifest_tool_and_canonical_set asserts framework/runtime-tools.txt set-equal to the served tools and passes; `bash scripts/lint-tool-coverage.sh` exits 0 (17 files examined, 16 naming a tool, 16 with the pointer).; re-run at 3dc1a311: 17 command files examined, 16 naming a runtime tool, 16 with the pointer
- AC11 — met: .github/workflows/runtime.yml build-and-test runs `cargo build --release --locked` and `cargo test --release --locked`; every registry primitive has its own module tests (run-generator's are cfg(all(test, unix))) plus interpreter dispatch_handles_every_registry_primitive; full cargo test passed 4359, 0 failed.; on 9c25f924's code 4,398 passed, 0 failed, 2 ignored, its new dashboard test run alone, and CI's runtime workflow passed on 3dc1a311, 477fc367, 0d952b61 and 640c6016
- AC13 — met: mark_task, mark_criterion and set_status write through guarded::write_guarded -> ReadSnapshot::write_if_unchanged -> write_atomic_bytes (NamedTempFile + persist); tests/atomic_writes.rs has a parallel-read rename test for each of the three and the a_failed_write_leaves_the_*_unchanged_and_no_tempfile tests pass.
- AC14 — met: `ductus --version` printed `ductus 0.67.1`; driven `ductus exec` on an unparseable command file emitted the error envelope with runtime-version 0.67.1 and the text 'a framework/runtime version mismatch is a possible cause' (runtime/src/main.rs emit_exec_parse_error), exit 2.
- AC15 — met: .github/workflows/runtime-release.yml builds exactly aarch64-apple-darwin, x86_64-apple-darwin, x86_64-unknown-linux-gnu and aarch64-unknown-linux-gnu, each a .tar.gz with a .sha256 sidecar, no Windows target; README.md has a '## The runtime' section with the acquisition and install instructions (and docs/runtime.md).
- AC16 — met: framework/bootstrap/ductus-procedure.md Post-Scaffolding Output ends with a Tip line pointing at '[The runtime](https://github.com/stonean/ductus#the-runtime)', which matches README.md's '## The runtime' heading; the optionality is gone, as the criterion says.
- AC17 — met: grep of framework/commands/*.md finds no install instruction or nag; the only missing-runtime text is the 'without the server, stop and say to restart or re-run /ductus' agent-runtimes note, which names no install step.
- AC18 — met: specs/022-deterministic-runtime/analysis.md last-run 2026-12-05T00:29:14Z records hard-fail 0 and blocking-findings 0; `ductus check-artifacts --feature 022-deterministic-runtime` returns advisory findings only (2 scenarios without tasks); analyze was not re-run here, and the record is against 219973aa, five commits behind HEAD.
- AC19 — met: `npx markdownlint-cli2 "framework/commands/*.md" "specs/022-deterministic-runtime/**/*.md"` ran the repo-wide config over 954 files: 0 issues in 0 files.; re-run at 3dc1a311 over 954 files: 0 issues
- AC20 — met: runtime/src/primitives/apply_manifest.rs run() validates every key via validate_substitution_key (empty or brace-bearing) before any root or filesystem work; tests placeholder_shaped_substitution_key_is_rejected_with_zero_writes, empty_substitution_key_is_rejected and bare_keys_with_punctuation_and_spaces_are_accepted pass; runtime/CHANGELOG.md [0.43.0] records the breaking minor bump, and data-model.md 'Versioning of these schemas' states the pre-1.0 minor boundary.
- AC21 — met: ManifestEntryResult.substitutions_applied is Option<u32> with skip_serializing_if, ApplyManifestResult carries substitutions_applied and entries_substituted; test substitution_counts_separate_examined_from_unexamined passes; bare-key contract is in apply_manifest.rs module docs, the primitives.rs substitutions doc comment and framework/bootstrap/ductus.md line 1098; ductus-procedure.md Post-Scaffolding Output line 343 prints both counts.
- AC28 — met: runtime/src/main.rs test every_registry_primitive_has_a_clap_subcommand compares BTreeSets for equality in both directions, excluding mcp, exec, parse, hook, help via NON_PRIMITIVE_SUBCOMMANDS with each reason in its doc comment; passes; registry.rs module docs say every surface is tested; AGENTS.md and developing-ductus.md hold no 'unpinned' claim or manual --help discharge step.
- AC29 — met: runtime/src/primitives/mod.rs validate_no_traversal carries 'The config-sourced path boundary' (human-chosen writers, originating writers move the table to the validated tier, 'Nothing enforces this'); resolve_constitutions::classify and resolve_references::classify cite it and each state their own table's obligation.
- AC31 — met: dashboard.rs Loaded.inbox_standing from inbox_standing::standing; pipeline_view.rs inbox_line renders the four states, pushed last in the summary items; driven `ductus render-status` shows 'Inbox: ✓ clean' as the last summary line, then 'Next actions:' and the target hint; dashboard tests (NoFile, age undeterminable) and inbox_standing tests pass; the undecodable-directory field renders as an 'Unread specs:' summary item and does not change the Inbox row.; re-driven at 3dc1a311 after pipeline_view's fit fix: 'Inbox: ✓ clean' is still the last summary line, then Next actions and the target hint

## Observations

- security: `refuse_outward_link` prints the link's name (`shown`) and the resolved path raw into the `InvalidPath` reason, so a repository symlink whose name holds a newline forges a second line in the refusal the operator's agent reads; the siblings for committed-config values flatten or escape theirs (`InvalidConstitutionEntry` `escape_debug`, `read_json_file_in` `flatten_line`). — `runtime/src/primitives/mod.rs` — **fixed** (decided by the rule)
- security: `validate_no_traversal`'s documented config-sourced path boundary and `resolve_path` leave a path read from committed config (`[constitutions.*]`, `[services]`) with no canonicalization or containment, which `BE-INPUT-004`'s Verification counts as user input. — `runtime/src/primitives/mod.rs` — **waived**: A deliberate, owner-decided exemption stated in the code (AC29, `validate_no_traversal`'s 'The config-sourced path boundary') and in 022's plan §Path arguments ('a path a project's committed config names is the converse'): a sibling checkout such as `../governance` is the layout the manual prescribes, and the runtime is a local process whose operator wrote the config. The offending reads are in `resolve_constitutions::classify` and `resolve_references::classify`, other parts' files; mod.rs only holds the helper and the statement. No `departure` entry records the waiver of the rule, so the host may want one. (decided by the rule)
- load_current_task falls back to the first task (result.tasks.first()) when no task is incomplete and the walk seeds no task-number, and reports it as found, with no task-unexaminable. implement.md step 5 says 'Implement the first incomplete task', and step 4 lets an in-progress spec through, a spec whose every box is ticked and which awaits review included, so the writeCode request then names an already-complete task (task 1) as the one to implement, and step 6's mark-task has no incomplete subtask to flip. — `runtime/src/interpreter/payload.rs` — **fixed** (decided by the rule)
- convention: spec 022 AC2 and the Resolved Questions' 'MCP tool naming convention' state that every MCP tool is a bare `<verb>-<noun>` name, but `dashboard`, one of the 78 names in `framework/runtime-tools.txt`, is a single noun, so 022's own acceptance criterion is literally false for it; correct AC2 and the Resolved Question to name the exception, or rename the primitive. — `specs/022-deterministic-runtime/spec.md` (breaks the spec's contract) — **fixed**
- perf: `collect_markdown`'s `MAX_WALK_DEPTH` bounds depth, not work, and `is_dir()` follows a symbolic link inside the base, so a link to an ancestor repeats each file in `examined` up to the depth cap — `runtime/src/primitives/check_corpus_links.rs`. Driven at HEAD's release binary: a spec root holding one file and one `up -> ../` link inside the base reports examined-count 16 and the one broken link 16 times; with two such links (`up`, `up2`) the SpecCorpus scan did not finish in 60 s (work is about 2^(cap/2) in the number of links), so the module doc's claim that the cap 'turns that into a recorded skip ... rather than die' holds for the stack overflow but not for the work. Only a policy fix (refuse to follow directory links, or track visited directories) closes it. — `runtime/src/primitives/check_corpus_links.rs` — **fixed**
- other: `compute`'s `# Errors` doc in read_spec.rs lists no `InvalidPath` (from `validate_feature_argument`), `InvalidSpecsRoot` or `Toml` (from `Paths::load`), all of which it returns; `run` points at it as "every error `compute` returns" — `runtime/src/primitives/read_spec.rs` — **fixed** (decided by the rule)
- other: a `done` spec whose `review.md` exists but does not parse yields `clean: true` with no finding and no `skipped` entry from `check-artifacts`, because `read_spec` collapses `RecordLoad::Unreadable` into `None` and `check_review_drift` then applies the no-record grandfather exemption. — `runtime/src/primitives/check_artifacts.rs` — **fixed**
- convention: analysis.md's waiver of the 'about 6 s per mutant' grounding advisory says the method for the figure 'is recorded nowhere this repository holds', but .ductus/docs/agents/developing-ductus.md §Proving a test fails records per-mutant times of 3 to 9 s in a worktree after one fresh build (from `run.py`'s per-mutant times, spec 079's tasks 1 and 5); and the job-timeout waiver says the figure 'states ... that it is an estimate' where plan.md's Release workflow paragraph says 'Measured 2026-10-21 by a query not restated here', giving its date and its 15-run population but not an estimate status. So two of the three borderline-grounding waivers still misstate what the plan or the repository holds. plan.md's 'about 6 s' can cite the recorded range instead. — `specs/022-deterministic-runtime/plan.md` — **waived**: analysis.md's decision reasons are the analysis record's, which `/ductus:analyze` writes: this run made plan.md cite the recorded per-mutant range (3 to 9 s), so that advisory's ground changed, and 022's analysis owed after this review judges the job-timeout waiver again against plan.md's 'Measured 2026-10-21' (decided by the rule)
- convention: `resolve_sibling` and `lexical_in_project` in this file are two copies of the same lexical `.`/`..` walk, and `check_corpus_links::lexical_join` and `resolve_anchor::normalize_rel` are two more elsewhere. — `runtime/src/primitives/check_artifacts.rs` — **waived**: a refactor that changes no behavior, with no reachable defect: resolve_sibling and lexical_in_project share their walk but differ in the containment test and return type, and one walker would change neither family's trust boundary; none of the copies changed in the window (decided by the rule)
- other: M19 ('the rule load reads a malformed config as no feature') is gone from review-022-task-41.py and nothing in the list says why; this list's docstring states no rule for removing a mutation (the 086 and 087 lists do), and `feature_dir`'s `Paths::load(repo)?` can no longer fail on its only path, because `load_rules` calls `disabled_for_analysis(repo)?` first, which reaches `resolve_rules_dir` and `Paths::load` — `scripts/mutation/review-022-task-41.py` — **waived**: M19 is equivalent since 58770da5, when load_rules began resolving the config through disabled_for_analysis before feature_dir, so no test can kill it; this record states why it was removed (decided by the rule)
- convention — two Unreleased Fixed entries call themselves breaking (or are listed as breaking in the Unreleased intro) yet carry no BREAKING mark: 'A path git lists that is not UTF-8 is named unread, never dropped (spec 022)' says in its own text that the new `path-not-utf8` reason 'is a new value of a closed set, breaking within major version zero', and 'A feature directory whose name is not UTF-8 is named, never dropped (spec 022)' adds the new `name-not-utf8` reason the intro lists in the same closed-set sentence; 0.65.0 and 0.60.0 mark every comparable closed-set enum addition BREAKING (e.g. 'BREAKING: `check-artifact-size` reports a part's kind', 'a new value of `skipped`'s response enum'), and each release intro counts 'N of M entries marked BREAKING' at the cut, so these two would be left out of the count — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- bug: `DashboardResult.form`'s doc says the file form holds `specs`, `tags-union` and the session lists, but since 022 task 79 `dashboard.rs` `run_as` also moves a non-empty `specs-unread` to the lists file (leaving `specs-unread-count`), so the advertised schema's `form` claim omits it; the compiled DASHBOARD description and the field docs beside it state it. — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- bug: task 79's walk changes left the prune walk docs false: `PruneWalk.examined` says it counts "every one skipped" and `PruneReviewWalk.examined` "skipped ones", but a feature directory whose name is not UTF-8 is skipped (`name-not-utf8`, or `record-unreadable` for prune-review) and "never counted in `examined`" (prune_plan.rs `name_not_utf8`, prune_review.rs walk, tests asserting `examined == 0`); `SkippedFeature.reason` and `ReviewSkipReason::RecordUnreadable` also omit the non-UTF-8 name case that the new `SkipReason::NameNotUtf8` doc states. — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- bug: task 77 and 78 changed derive-dependencies and derive-references to report a tracked spec whose path is not UTF-8 in `unparseable` and an untracked one, named lossily, in `untracked-skipped` (derive_dependencies.rs `unparseable.extend(tracked.undecodable)` and the `[untracked.decoded, untracked.undecodable]` concat; derive_references.rs likewise), and the compiled DERIVE_DEPENDENCIES and DERIVE_REFERENCES descriptions say so, but the four result field docs here (`unparseable`, `untracked-skipped` of each result) still enumerate only the older cases, so the schema's field claims under-state what the fields hold. — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- bug: `ProjectSearch.unreadable`'s doc comment (the advertised `prune-project` schema) names three causes (a permission denied, a directory where the index has a file, a file deleted from the working tree) and says "Project-relative paths in search order", but both searches also fill it with each tracked path that is not UTF-8, named lossily after the files read (`prune_project.rs` `search`, `prune_project/moves.rs` `search`, the `unreadable.extend(tracked.undecodable...)` lines, pinned by `the_search_names_a_tracked_path_that_is_not_utf8_unread`); task 77 (1c0d4f3a) added that to the code and its function docs and left this field's doc as cd16d9c2 wrote it, a stale doc comment AGENTS.md's no-dead-code rule names. — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- bug: task 79 (02d1e627) made `check-audit-records` file a `spec-unreadable` finding, and `backfill-section-digest` an `unreadable` entry, for a feature directory whose name is not UTF-8, but `AuditRecordFindingKind::SpecUnreadable` still reads "A `spec.md` that cannot be read, or whose frontmatter does not parse or names no `status`" and `BackfillSectionDigestResult.unreadable` "Each record that could not be read or parsed"; neither says a directory name is a cause, and the backfill entry names a directory, not a record. Stale doc comments in the advertised schema (`OwedWorkSkipReason::StatusUnreadable` was updated by the same commit and is the model). — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- other: the doc on `ListedPaths::undecodable` says the lossy names are 'in byte order', which holds only for the index listing; `list_feature_dirs` fills it in corpus order (`feature_dir_cmp`), `list_untracked_specs` in lossy-name order, and the worktree walk of `list_tracked_specs` in corpus order. — `runtime/src/primitives/mod.rs` — **fixed** (decided by the rule)
- other: plan.md's 'Dependency selection' calls `rmcp` 'Anthropic's reference MCP SDK' and spec.md's Resolved Question 'Implementation language' calls it 'Anthropic's `rmcp` crate ... the reference implementation'; the locked crate's own metadata (rmcp 3.x Cargo.toml: description 'Rust SDK for Model Context Protocol', homepage and repository github.com/modelcontextprotocol/rust-sdk) names the Model Context Protocol project, not Anthropic, so the attribution is unsupported by the source the plan relies on. — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- convention: prune-tasks' PlannedWalk.skipped field doc and walk's doc comment still say a walk skips only a feature with no tasks.md (and, in walk's doc, changed-since-read), but plan_walk now also pushes a name-not-utf8 skip for each undecodable feature directory (022 task 79); AGENTS.md 'No dead code' names a stale doc comment. — `runtime/src/primitives/prune_tasks.rs` — **fixed** (decided by the rule)
- convention: prune-plan's walk doc comment lists what a walk skips as a feature with no plan.md only, but walk now also skips each non-UTF-8 feature directory as name-not-utf8 (022 task 79); stale doc comment. — `runtime/src/primitives/prune_plan.rs` — **fixed** (decided by the rule)
- bug: `read_status` hand-rolls a frontmatter `status` reader (`line.strip_prefix("status:")` then `trim`) instead of the shared `frontmatter_status`, so a YAML-valid `status: "done"` or `status: done # note` yields a status of `"done"` / `done # note` and `reopens: false` for a done spec, losing the back-edge naming the scenario requires — `runtime/src/primitives/derive_routing_candidates.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- bug: `slug_words` drops the first four bytes of a feature directory name on the assumption of an `NNN-` prefix, so for a branch-scoped `{identifier}.{n}-{slug}` directory it cuts the identifier mid-word and a description sharing the identifier word never matches the spec — `runtime/src/primitives/derive_routing_candidates.rs` — **fixed** (decided by the rule)
- bug: pipeline_view::render over-cuts on the model path. `largest` assumes a view only lengthens as more rows (or next-action names) are kept, but the `N spec(s) not shown — … the whole view is in {file}` line (about 125 bytes with a list file) disappears once every open row is shown, and a row is about 71 bytes, so the view with every open row is shorter than the view with one fewer. `largest(open, …)` bisects, never tests `open` once `open - 1` fails, and returns a smaller count: rows the bound would hold are cut and counted. The same shape holds for the `Next actions:` names (`largest(names, …)`), and render's loop never tries rows = open when rows = 0 fails, so with one open row a list collapses that need not. The code comment 'Keeping more only lengthens the view' and render's doc 'the most of it for which `fits` holds' are false at that edge. AC24 of spec 080 has the bound cut 'the rows past the bound', so the view says less than it could, still fitting and still counted, never reading as complete. — `runtime/src/primitives/pipeline_view.rs` — **fixed**
- convention: the test dashboard_reads_session_from_same_path_regardless_of_project_name states the dashboard reads `.govern.session.toml` at the repo root, a claim the module doc and paths::SESSION_CHAIN contradict (the legacy root file is the ladder's last tier, after `.ductus/session.toml` and `.govern/session.toml`); the sibling test comment 'only `.govern.session.toml`' says the same. — `runtime/src/primitives/dashboard.rs` — **fixed** (decided by the rule)
- other: `run`'s `# Errors` doc in prune_review.rs gives `Toml` only for a malformed `read-size-bytes` and omits `InvalidSpecsRoot`, though `paths::Paths::load(repo)?` is its first call and returns both for a bad `[paths]` config — `runtime/src/primitives/prune_review.rs` — **fixed** (decided by the rule)
- other — scenario dashboard-primitive's "Fields added since" list, which the data model's dashboard addendum names as the canonical payload shape, omits `unreviewed-code`, the counts behind the view's `Unreviewed code:` line (spec 084), although `DashboardResult` carries and serializes it; the same list names `reopenings` (spec 079) beside it — `specs/022-deterministic-runtime/scenarios/dashboard-primitive.md` — **fixed** (decided by the rule)
- writecode-payload-bundling's Context paragraph states as present fact that the interpreter emits each llm-request with `request: Value::Object(self.context.clone())`, leaves plan-relevant-files, constitution-excerpts and existing-content empty, and 'has not caught up to the design intent'. The tree contradicts it: Behavior 1-6 of the same scenario are implemented (payload.rs load_plan_relevant_files, the constitution-excerpt load, existing-content, secret_pattern guard, WriteCodeRequest field order), and interpreter/mod.rs emit_llm_request takes a request built by the caller (payload.rs build_extension_request), never self.context. A stale point-in-time claim in the scenario the fix under review edits. — `specs/022-deterministic-runtime/scenarios/writecode-payload-bundling.md` — **fixed** (decided by the rule)
- validate-frontmatter's new finding for an entry list_scenario_files could not offer says '{field} is not a regular file that can be read', but the listing also names a regular, readable file whose name is not UTF-8 (the name has no spelling a result can carry). On Linux that case gets a message naming the wrong cause; the finding itself is still raised, keyed by the lossy name. No test drives the non-UTF-8 or the directory-entry-error arm of the loop (the new test covers a dangling link only), and APFS cannot build the former. — `runtime/src/primitives/validate_frontmatter.rs` — **fixed** (decided by the rule)
- routing-status-and-slugs-022 M2 is labelled 'a branch-scoped directory loses the identifier and counter', but the mutant replaces the arm with `name.get(4..)`, which keeps the identifier and counter and drops the first four bytes, the sequential `NNN-` assumption the fix removed. The label describes the correct code, not the mutant, unlike M3's and M4's. — `scripts/mutation/routing-status-and-slugs-022.py` — **fixed** (decided by the rule)
- bug: check-artifacts' description says a `.md` scenario entry whose name is not UTF-8 is `artifact-unreadable` in `skipped` below done, under scenario-open-questions and the families that scan scenarios, and blocking at done; scenario_artifact_paths hands the entry's own path to link-adjacent-drift, body-path-existence and line-number-citations, whose read_text (fs::read_to_string on the OsStr path) succeeds on a readable file with valid UTF-8 content, so only scenario-open-questions (via read_spec) records it and the other three scan its body and report at a lossy path — `runtime/src/primitives/check_artifacts.rs` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention: three comments say less than the code now does. check_scenario_open_questions says each unreadable scenario is recorded at 'the listed file or the `scenarios/` directory', but an entry the listing could not offer (a dangling link) is now recorded at its own path; feature_artifacts says it lists 'each scenario in the shared scenario order', but an entry the listing could not offer follows the listed ones in lossy-name order — `runtime/src/primitives/check_artifacts.rs` — **fixed** (decided by the rule)
- bug: a `scenarios/` directory that refuses a listing (mode 000) is recorded as unreadable by scenario-open-questions only (read_spec's read_dir guard); link-adjacent-drift, body-path-existence and line-number-citations list it as empty through list_scenario_files and record nothing, though the same files in it, once listed and unreadable, are recorded under all four — `runtime/src/primitives/check_artifacts.rs` — **fixed**
- bug: six doc comments in runtime/src/schema/primitives.rs misstate what the commit-attribution lists file holds once `unreadable` exists. `add_unreadable` (runtime/src/primitives/bounded_lists.rs) writes the `unreadable` key only when the list is non-empty, so a result naming none writes the file it wrote before. DiffCrossSpecResult.lists_file says the file is 'a JSON object with those two keys' (cross-spec-paths and unreadable) and ComputeReviewScopeResult.lists_file lists `unreadable` among the keys as if always present, both false when nothing is unreadable (driven: diff-cross-spec on a fixture with [artifacts] read-size-bytes = 1 and no unreadable path wrote a file whose only key is cross-spec-paths; compute-review-scope's file held diff-base, scope, modified-since, plan-affected, deleted, excluded, criteria-owing and exempt-paths and no unreadable). ProcessWaiversResult, ProcessDecisionsResult, BriefReReadResult and CheckPrescriptionsResult each enumerate their file's keys and omit `unreadable`, which process_waivers.rs, process_decisions.rs, brief_re_read.rs and check_prescriptions.rs now write into it when non-empty. The enumerations are claims of their own (constitution section drift-prevention, 'a document declaring itself the authoritative shape of something the tooling writes drifts silently'); the 083 hunk updated two of the six sites and left four stale. — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- other: task 81's Done-when asks that every caller of list_scenario_files name an unlistable `scenarios/` unread or halt, 'and a test per caller proves it fails with the behaviour removed'. Six callers are covered with tests (read_spec, validate_frontmatter, check-artifacts' families and scenario-consistency, the fold payload, the listing itself), but dashboard, the seventh caller (dashboard.rs `list_scenario_files(scenarios_dir).files.len()`), neither names nor halts and has no test pinning its discard: the diff changes only its doc comment, and no dashboard test lists a refused directory. The task's Fix text keeps the discard 'a decision', so the Done-when sentence and that decision disagree for this caller, and nothing proves the discard is the behavior. — `runtime/src/primitives/dashboard.rs` — **fixed** (decided by the rule)
- other: check-artifacts' description and CHANGELOG entry name only 'a dangling data-model.md or research.md link' as newly recorded, but feature_artifacts' filter change (is_file -> symlink_metadata().is_ok()) applies to every fixed name the families pass, so a dangling tasks.md link is now also recorded (line-number-citations, artifact-unreadable; blocking at done). Driven: in-progress fixture with tasks.md a dangling link gives skipped line-number-citations/artifact-unreadable/specs/001-demo/tasks.md beside the existing artifact-completeness finding. The enumeration undercounts what the code does and no test pins the tasks.md case (the new tests cover data-model.md and research.md only). — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- other: the CHANGELOG entry 'BREAKING: a scenario the shared listing cannot offer is named unread, never dropped (spec 022)' names three check-artifacts families that record such an entry (`scenario-open-questions`, `link-adjacent-drift`, `line-number-citations`) and omits `body-path-existence`, which reads the same entries through scenario_artifact_paths and records each as artifact-unreadable (a skip below done, blocking at done). Worker F's tests assert it (a_dangling_scenario_link_is_recorded_as_unreadable and a_dangling_scenario_link_blocks_a_done_spec loop over body-path-existence and line-number-citations), and CHECK_ARTIFACTS says 'the families that scan scenarios'. The entry's family list is an enumeration that undercounts what the code does. — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- bug: link-adjacent-drift still drops a dangling plan.md or tasks.md link unrecorded. scanned_artifacts filters spec.md, plan.md and tasks.md with is_file(), where feature_artifacts (body-path and line-number families) now keeps any existing entry so the read fails and is recorded, and scenario_artifact_paths hands link-adjacent-drift the unoffered scenario entries so it records those. So after the chore the enumeration 'a dangling plan.md, tasks.md, data-model.md or research.md link ... under each family whose read of it fails' is true (link-adjacent-drift never reads it), but the family that is meant to scan plan.md and tasks.md reports nothing about them: it neither scans nor names them, a QUAL-CLAIM-001 gap of the kind F closed for scenarios. The other families do name the artifact (plan-consistency, body-path-existence and line-number-citations for plan.md; line-number-citations and artifact-completeness for tasks.md), which is why the loss is a missing record under one family, not an unflagged artifact. Driven: an in-progress fixture whose tasks.md is a dangling link returns skipped line-number-citations/artifact-unreadable only, no link-adjacent-drift entry. — `runtime/src/primitives/check_artifacts.rs` — **fixed**
- build_route_fold_request's doc still says the scenarios are 'sorted by slug', but load_fold_source_scenarios now chains the detail-less entries the listing could not offer after the listed ones, so a dangling-link or non-UTF-8 scenario trails out of slug order. The helper's own doc states the trailing order; the caller's does not. — `runtime/src/interpreter/payload.rs` — **fixed** (decided by the rule)
- The fix made list_scenario_files name each .md entry it cannot offer as a scenario (a dangling link, a name that is not UTF-8), and validate-frontmatter now turns each into a hard-fail finding keyed by its scenarios/<file> path (validate_scenarios_beside, test a_dangling_scenario_link_is_a_hard_fail). The fix updated the CHECK_ARTIFACTS and READ_SPEC descriptions for this but not VALIDATE_FRONTMATTER, whose text still names only a scenarios/ that cannot be listed and a link leaving the project as hard fails. A caller reading the description cannot learn that an unreadable scenarios/ entry fails the call. It is an omission, not a false claim. — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- convention — two of the seven new Unreleased Fixed entries describe a call that used to succeed now erroring or a spec that used to pass now blocking, yet carry no BREAKING mark, and the Unreleased intro still says 'Otherwise additive' without naming either: 'A spec root that exists but cannot be listed is an error, not an empty corpus' (list_feature_dirs now returns PrimitiveError::Io where it returned an empty list, so check-owed-work --all, dashboard, create-feature, check-unfolded-specs, prune-plan/prune-tasks/prune-review, resolve-feature and the routeInboxItem request fail where they succeeded), and 'A scenario the shared listing cannot offer is named unread' (a dangling or non-UTF-8 .md under scenarios/ is now a hard-fail finding of validate-frontmatter and an artifact-unreadable skip that is blocking at done under check-artifacts); 0.65.0 and 0.60.0 mark every comparable entry BREAKING ('BREAKING: `append-task` refuses a task with no text', 'BREAKING: an audit record that is a dangling link reads as unreadable… a new error, and a new unreadable finding, where a call used to succeed'), and the release intro counts the mark — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- reuse: `list_scenario_files` returns an empty listing when the directory itself cannot be opened, so each reporting caller (read_spec.rs, validate_frontmatter.rs) re-probes `std::fs::read_dir` on its own to name it, where the listing could carry that state beside `unreadable`. — `runtime/src/primitives/mod.rs` — **fixed**
- target.md step 3 (and step 7, which calls resolve-feature again with a scenario) renders neither `unread` nor its absence: on `not-found` it reports 'the feature does not exist', which is false when a directory whose name is not UTF-8 matched the identifier, and on a unique `resolved` it targets the feature while an unreadable directory that would have made the match ambiguous goes unsaid. Must render `unread` (name each lossy name as unread, never as a candidate) before the session is written. — `framework/commands/target.md` — **fixed**
- implement.md Context step (`$ARGUMENTS` resolved through `resolve-feature`, 'ambiguous and not-found are domain outcomes to surface') acts on the resolved feature and does not say to surface `unread`: a not-found over an unreadable match reads as no such feature, and a resolved one hides the match an all-decodable corpus would have reported ambiguous. Must render `unread`. — `framework/commands/implement.md` — **fixed**
- consolidate.md Context step resolves both the source (the spec removed) and the `--into` target through `resolve-feature`, and lists only `ambiguous` and `not-found` as outcomes to surface. A deletion's source resolved while an unreadable directory also matches, or a target reported not found over an unreadable match, is a result that cannot reach part of its subject and does not say so. Must render `unread` for both resolutions before step 3's confirmation. — `framework/commands/consolidate.md` — **fixed**
- review.md resolves a `[feature]` argument through `resolve-feature` at its Context step and again at the per-feature loop ('Resolve a `[feature]` argument through `resolve-feature`'), and names only `ambiguous` and `not-found`. A review of a feature chosen by identifier while an unreadable directory also matches is a review whose subject was partly unreachable; it must render `unread`, and a not-found over one must not read as no such feature. — `framework/commands/review.md` — **fixed**
- 0.47.0's Note says the clap subcommand enum in main.rs 'is pinned by nothing' and to check it by hand with cargo run -- <name> --help until something pins it. The tree now pins it: spec 022 AC28 asserts set-equality between PRIMITIVE_REGISTRY and the clap subcommands in main.rs and records the manual step as discharged. A reader of the current tree who reads only the released note could believe the surface is unpinned. — `runtime/CHANGELOG.md` — **waived**: a released note stays as written: it was true for 0.47.0, and AC28 records the pin since (decided by the rule)
- other: `OwedWorkSkipReason`, `AuditRecordSkipReason` and prune's `SkipReason` each restate `Untracked` / `NoSpecFile`-style variants with their own docs, and `OwedWorkOfSpec`/`OwedSpec` repeat the unchecked-boxes/unticked-criteria pair. — `runtime/src/schema/primitives.rs` — **waived**: A refactor that changes no behavior: each enum is one primitive's closed wire set, and merging them would couple three primitives' schemas (same reason as the stored shared-struct waivers). (decided by the rule)
- `Attributor::open_plan` re-reads a spec directory's `spec.md` status and `plan.md` through its own `blob_text` calls, while `status_of` and `plan_in` already read the same two blobs with caches keyed by the same tree id; `open_plans_at` could compose them and drop the third cache (`OpenPlans::directories`). A refactor changing no behavior. — `runtime/src/primitives/commit_attribution.rs` — **waived**: A refactor that changes no behavior; the two shapes read each blob once per tree id either way, so nothing measurable is gained. (decided by the rule)
- other: reuse: prune_project::search and prune_project/moves.rs::search each hold the same loop (validate_contained, InvalidPath to outside-project, fs::read failure to unreadable, files_searched count, then an extend of the undecodable list); a shared reader returning (bytes, outside, unreadable) would state the three-way outcome once. — `runtime/src/primitives/prune_project/moves.rs` — **waived**: A refactor changing no behavior: the two searches differ in candidate set (catalog excludes the spec root and every subject, move includes them), in what a hit is (identifier substring vs boundary-checked occurrence) and in return shape, and both are held by per-search mutation-listed tests (M23-M25, M114-M115, undecodable-tracked-paths-022 M-list); extracting a helper now would touch both for no behavior change. (decided by the rule)
- perf: a prune-project preview naming a move runs prune_project::search and then moves::search, each reading every tracked file whole into memory, so the tracked tree is read twice per call. — `runtime/src/primitives/prune_project.rs` — **waived**: Operator-triggered local preview on a tracked tree; the two searches have different candidate sets and match rules, so sharing the reads changes the code's structure for a bounded constant factor, and no spec or rule states a read budget for this primitive. (decided by the rule)
- convention: `derive_dependencies::compute_between` and `derive_references::compute_between` carry the same per-spec loop (leaves_project screen, is_file, ReadSnapshot, unterminated-frontmatter check, frontmatter_parses guard, staged filter, write_if_unchanged with refused) in two copies kept in step by comments and twin tests, and the two `splice_*` functions repeat the skip/continuation bookkeeping — `runtime/src/primitives/derive_dependencies.rs` — **waived**: A refactor that changes no behavior; each copy cites the other and the twin tests (a_refused_spec_..., a_tracked_spec_path_that_is_not_utf8_..., the unwritable and subdirectory tests) pin both, and the two primitives deliberately differ in what they match and write, so extracting a shared walk is a design choice for the owning spec, not a mechanical edit. (decided by the rule)
- other: the Linux-container recipe in the mutation list's docstring names `rust:1.99.1` while runtime/rust-toolchain.toml pins channel 1.100.1 (bumped in 0d35d9be, before this list was written in 02d1e627); the recipe says rustup installs the pinned toolchain, so it works, but the image tag is a stale pin — `scripts/mutation/undecodable-feature-dirs-022.py` — **waived**: The tag is only a base image: the docstring's own claim is that the image's rustup installs the toolchain the file pins, and the recipe cannot be run on this macOS review (APFS), so a replacement tag's existence and behavior are unverified here; bumping the tag with the toolchain is the owner's call on a Linux run. (decided by the rule)
- corpus-walk-visits-once-022 M3 ('the entries are visited in reverse name order') is killed by a_link_to_an_unwalked_directory_in_the_base_is_still_followed, a test named for following a link, not for the sorted visit order the mutant removes. It does pin the order (the assertion broken[0].path == "specs/a-link/note.md" and the comment 'a-link sorts before z-real') and the mutant is killed, but the test's name states a different behavior than the mutant anchors on. — `scripts/mutation/corpus-walk-visits-once-022.py` — **waived**: The behavior is pinned: the test's assertion fails under the reverse order and its comment names the route that sorts first; only the test name does not say so, and renaming a runtime test is not worth the churn. (decided by the rule)
- other: plan.md's design-record bullet on payload.rs' reads (022 task 41) lists what build_route_fold_request halts on (`path-outside-project` for the contained scenarios directory) and does not name the new halt, `scenarios-unlistable`, which data-model.md's routeFold paragraph, the scenario's edge case and Resolved Question, and the CHANGELOG now state. The plan states the design as it stands, so the new halt belongs beside the existing one. — `specs/022-deterministic-runtime/plan.md` — **waived**: Nothing in plan.md says an unlistable directory reads as empty, so no claim is false; the halt is stated in the data model (the canonical shape of the request) and the scenario, and a plan edit would add design text, not a chore. (decided by the rule)
- other: the new guard in scenario_artifact_paths requires scenarios_dir.is_dir(), where read_spec's guard (which the change says it mirrors) does not: a regular file named `scenarios` makes read_dir fail with NotADirectory, which read_spec names unread (scenario-open-questions) while the three scanning families, reading no directory, record nothing for it. So the two do not agree on that input. scenario-open-questions still records it (blocking at done), so the gate is not slipped; only the per-family records differ. — `runtime/src/primitives/check_artifacts.rs` — **waived**: a regular file named scenarios is no directory of scenarios: scenario-open-questions already names it unread and blocks done, and handing it to the scanning families would have them scan it as an artifact, since its read succeeds (decided by the rule)
- convention: the new check_review_record_readable records the review.md failure with the message 'unreadable artifact: ... could not be read, so this check never examined it'. For a review.md that was read and failed to parse (the scenario of the new test), 'could not be read' is not what happened; the description says 'whose record does not parse'. Wording only; the family, severity and path are right (driven: scratch-P19/c1 and c4 return one blocking review-state-drift finding at specs/001-demo/review.md). — `runtime/src/primitives/check_artifacts.rs` — **waived**: One shared message serves every unreadable-artifact family and states the consequence (the check never examined it); a parse failure is an unreadable record in 057's and 085's vocabulary (record-unreadable), so no reader is misled about what to do. (decided by the rule)
- convention: M12 and M13 in scenario-listing-drops-022.py apply the identical source mutation (is_file in place of symlink_metadata().is_ok()) and differ only in the killing test, so the list's labels ('drop a fixed-name artifact that is a dangling link' and 'the same families drop it below done as well') name two mutations where there is one. Both anchors occur exactly once (checked), and each id is killed by a distinct test per F's account. — `scripts/mutation/scenario-listing-drops-022.py` — **waived**: The duplicate is deliberate: it pins in-progress and done separately by one test each, and the file's own rule (an id is never reused) is kept; merging them would drop one killing test from the run. (decided by the rule)
- other: `dashboard` still reports `scenarios-count` and `scenario-open-question-count` as 0 for a scenarios/ directory it cannot list (it takes `.files.len()` and drops `ListedScenarios::unreadable`), the output my first-run finding drove; read-spec, validate-frontmatter and check-artifacts now name the unreadable directory or entry. — `runtime/src/primitives/dashboard.rs` — **waived**: a recorded decision: scenario unreadable-scenario-is-reported, 'The dashboard deliberately discards it', and `count_scenario_files`' doc names the discard; the distinction belongs to read-spec and the analyze skipped list. (File is outside this part's slice, reported for the record.) (decided by the rule)
- bug — derive-routing-candidates' runtime-work source swallows the new list_feature_dirs error: runtime_home returns (None, []) on any Err, and derive_runtime_work (which only pre-checks specs_dir.is_dir()) then records the skip 'no spec's plan lists a `runtime/` path under Affected Files, so the owning spec cannot be derived', a claim about the corpus's plans when the root could not be listed at all; path-claim and spec-corpus do record 'spec root is missing or unreadable' for the same root, so the unreadable root is still named in the result — `runtime/src/primitives/derive_routing_candidates.rs` — **waived**: the root is not silently dropped: the same run's path-claim and spec-corpus sources each record a skip naming the unreadable spec root, and the runtime-work skip is a skip, not an examined-clean result, so QUAL-CLAIM-001's distinction is kept; only the runtime-work reason text is imprecise, advice-only (the module's routing candidates are advice) (decided by the rule)
- A regular file named `scenarios` is dropped from scenario_artifact_paths (per its comment) but check_scenario_consistency records it artifact-unreadable via listing.refusal, and a fold halts on it; unlikely layout, behavior inconsistent with the comment. — `runtime/src/primitives/check_artifacts.rs` — **waived**: deliberate per use: a regular file named scenarios is no directory of scenarios, so the families that read each entry as an artifact leave it out, since its read would succeed and scan it, while scenario-consistency and a fold, which read no file, name it or halt, as read-spec names it; no layout this project produces makes one (decided by the rule)
- convention — the Unreleased AC15 entry ('What `/ductus` overwrites is no code while unpinned') and the 'Each commit is judged by its own tree's configuration' entry still narrow what compute-review-scope and check-unreviewed-code report as code and still carry no BREAKING mark, where 0.66.0 marks every comparable scope-narrowing entry BREAKING — `runtime/CHANGELOG.md` — **waived**: 081's plan section 'AC15 and AC16 are additive' classifies these entries additive by BE-COMPAT-001, a classification of 081's that marking them would re-decide; the Unreleased intro now states 083's attribution change as the breaking one, and this run marks 083's own entry BREAKING (decided by the rule)
- other — the [0.60.0] entry 'The eleven shipped rule files are re-reviewed against their sources' says 'the release ships 310 across twelve files at `79cd59a3`', while the tag ductus-v0.60.0 holds 308 `### {ID}` headings across twelve files; the 208 across eleven at ductus-v0.59.11 and the 310 at 79cd59a3 both re-derive. The 0.19.0, 0.3.0, 0.42.0, 0.46.0, 0.23.0 and 0.29.10 entries and the five unit-test counts the stored decision also names lie outside this span (P02 read lines 3482-7084 only) and were not judged here. — `runtime/CHANGELOG.md` — **waived**: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entries are history and change no behavior (decided by the rule)
- bug: `ReviewFinding.confidence` is a free `String` (default empty) compared case-insensitively to `low` in write_review.rs, so any other value (a typo, "Low ", "medium") files as high confidence and counts toward blocking; the schema advertises no closed set, unlike `severity`. Stored decision still stands in the file as written. — `runtime/src/schema/primitives.rs` — **waived**: it fails closed: write-review counts any value but low as high, so a mistyped confidence can only over-block, never hide a finding; making confidence a closed set changes the MCP schema, which is no chore (decided by the rule)
- other: `FiredFinding` and `FiredViolation` still repeat the same rule/file/site/line-range field group and docs, FiredViolation adding only `decision-key`. — `runtime/src/schema/primitives.rs` — **waived**: a refactor that changes no behavior: the two types are the arguments of two primitives, process-waivers and process-decisions, and FiredViolation adds decision-key; sharing a base type would couple their schemas (decided by the rule)
- other: closed value sets are still bare `String`s whose legal values appear only in doc prose (`ManifestEntry.strategy`, `ManifestEntryResult.action`, `MergeManagedBlockArgs.marker_style`, `MergeManagedBlockResult.action`, `MergePermissionsResult.action`, `MergeStatusHookResult.action`, `ExtractArchiveArgs.format`, `SetStatusArgs.from`/`to`, `AnchorReference.kind`, `RuleContradiction.earlier`, `DepartureUnexamined.reason`, `RejudgedFile.reason`, `RuleVerdictsBlock.reason`). I re-checked the enumerations the docs state for `RuleVerdictsBlock.reason`, `RejudgedFile.reason` and `RuleContradiction.earlier` against rule_verdicts.rs and write_analysis.rs: they match. — `runtime/src/schema/primitives.rs` — **waived**: the runtime refuses an unknown value for each of these where it reads it, and typing the sets as enums changes the advertised MCP schema across primitives, which is no chore (decided by the rule)
- other: `parse_entry_removal` still repeats `parse_plan_removal`'s split-on-first-colon grammar, and no test exercises `parse_entry_removal` (grep of runtime/src and runtime/tests finds only `a_cli_removal_splits_at_the_first_colon`, which calls `parse_plan_removal`). — `runtime/src/schema/primitives.rs` — **waived**: the two parse different forms, a CLI flag value and a list entry, so sharing them is a refactor, and a test of the CLI `--remove` form is new coverage, not a chore (decided by the rule)
- perf: the `ReviewGateBlock` variant doc comments are 8,210 bytes of the 16,087-byte `check-review-gate` output schema `ductus mcp` advertises, and carry incident narrative and dates (`2026-09-05` crates.io release) that specs 047 and 066 already hold — `runtime/src/schema/primitives.rs` — `runtime/src/schema/primitives.rs` — **waived**: Observation about the pipeline's own machinery, made while reviewing framework work (AGENTS.md); no loaded rule governs doc-comment length, the schema is fetched lazily per tool, and the claims are accurate. Trimming is a design choice with its own spec, not a defect of the window. (decided by the rule)
- other: `ProjectFileSize` and `PartSize` repeat the same state/bytes/head-bytes/refused field group with the same doc text, and 19 result types repeat the `form` / `lists-file` / `*-count` triple with near-identical docs — `runtime/src/schema/primitives.rs` — `runtime/src/schema/primitives.rs` — **waived**: Reuse observation on the pipeline's own machinery with no loaded rule; the bounded-list shapes sit under flattened halves that must share no key (the tests `prune_tasks_unexamined_keys_survive_a_round_trip_in_each_shape` and `check_artifact_size_round_trip_in_the_file_form` pin that), so a shared embedded struct would change the wire shape or the round trips; a refactor is its own change. (decided by the rule)
- bug: `parse_feature_dir` splits any name on its first `.`, so a sequential name holding a dot (`042-support-node-1.5`) is read as branch-scoped, fails the grammar and is dropped from every corpus walk, and `043-oauth2.1-support` is misread, against 051's data-model grammar. — `runtime/src/primitives/mod.rs` — **deferred** to `specs/051-branch-scoped-spec-numbering/tasks.md` task 40
- perf: a glob with an empty literal prefix, or a path naming the project root, walks the whole tree, honouring no ignore file. — `runtime/src/primitives/mod.rs` — **waived**: no shipped caller passes one, and the walk errs toward refusal, naming the link it met
- other: validate_in_staging repeats enforce_manifest::resolve_contained_dir's absolute-under-base shape. — `runtime/src/primitives/mod.rs` — **waived**: the two contracts differ: enforce-manifest accepts a relative path and judges an absolute one against the project root as spelled, while a staging path must be absolute and may be spelled canonically, so one helper would change one of them
- scope: the staging check accepts any existing subdirectory of a shared /tmp. — `runtime/src/primitives/mod.rs` — **waived**: the owner's answer (a) bounds staging writes to the system temp directory, which this does, and /ductus passes a directory mktemp has just made
- tests: a darwin_user_temp_dir that followed TMPDIR would still pass the macOS unit test where it runs. — `runtime/src/primitives/mod.rs` — **waived**: the integration test, which runs the binary with TMPDIR pointed outside the per-user directory, fails under that mutation
- tests: no test pins that staging_roots calls staging_roots_for. — `runtime/src/primitives/mod.rs` — **waived**: a one-line delegation read once per process, which no test can re-run with another TMPDIR in-process; the macOS integration test drives the real roots end to end through the binary
- defect: the runtime's symlink resolver recurses once per component of a missing path, so a very long writeCode edit path can exhaust the stack. — `runtime/src/primitives/mod.rs` — **waived**: pre-existing in task 4's writeCode resolution, and this run took the staging check off that resolver; the caller is the agent that spawned the runtime, so a crash ends its own session and crosses no trust boundary (AGENTS.md's backend-rule entry)
- edge: on macOS a root spelled through more than PATH_MAX bytes of links to . is accepted as a path inside it. — `runtime/src/primitives/mod.rs` — **waived**: the OS cannot open such a path either, so nothing is reached through it
- compat: on Linux an MCP server whose TMPDIR differs from the /ductus shell's refuses the shell's {tempdir}. — `runtime/src/primitives/mod.rs` — **waived**: the refusal names the path and the directories it was held to, and on the host measured the two environments agree
- behavior: a root not created yet and listed after a root that holds it, or a dangling link inside a root that would resolve to it, is accepted as a path inside the outer root. — `runtime/src/primitives/mod.rs` — **waived**: each needs a staging root that does not exist or a link planted in one, which /ductus's own arguments never produce, and a path accepted that way is still contained by its root; the comment and plan now say exactly what is refused
- tests: no test pins that a staging path is matched by text before it is resolved. — `runtime/src/primitives/mod.rs` — **waived**: on Unix the order changes only one message, and on Windows its effect is a network contact that does not happen, which a test could observe only by contacting a host
- perf: a link inside a feature directory to an ancestor makes every call on that feature walk the whole project and refuse on any outward link anywhere in it. — `runtime/src/primitives/mod.rs` — **waived**: only a feature directory holding a link to an ancestor reaches it, no ductus artifact is authored as a link (067's sibling-symlink-trust-boundary), the visited set walks each directory once, and following inside links is what keeps a read through two links from passing unseen
- other: the error for an outward link prints the absolute path the link resolves to. — `runtime/src/primitives/mod.rs` — **waived**: the runtime answers the operator's own agent over stdio, so no caller sits across a trust boundary, and the resolved path is what the operator needs to find the link
- other: `write_new_atomic` repeats `write_atomic_bytes`'s create-parent, tempfile, write, sync_all sequence; only the final `persist` vs `persist_noclobber` differs. — `runtime/src/primitives/mod.rs` — **waived**: Pre-existing since task 33, no behavioural divergence found, and a shared helper would put a change inside the atomic-write core both guarantees (AC13, BE-RACE-003) rest on for a saving of about fifteen lines. (decided by the rule)
- other: the predicate 'symlink_metadata answers NotFound or NotADirectory' stands in three places: `is_missing` in mod.rs, `deleted_paths` in compute_review_scope.rs, and the `symlink_metadata` match in rewrite_spec_links.rs. — `runtime/src/primitives/mod.rs` — **waived**: Reuse, advisory. Sharing `is_missing` (as `pub(crate)`) is not mechanical here: `scripts/mutation/review-scope-cells-and-deletions.py` M4 and M10 quote `deleted_paths`' literal text and would need rewriting, and `rewrite_spec_links` returns an `Io` error for any other kind inside the same match. Three small copies of a two-kind predicate carry no divergence today. (decided by the rule)
- tests: the CHANGELOG and `read_recorded_list`'s doc say a directory standing where a record belongs is an error, not an empty list, but `a_dangling_record_is_unreadable_not_absent` pins only the dangling link. — `runtime/src/primitives/mod.rs` — **waived**: The dangling-link assertions kill a revert of `is_missing` in both functions, and a directory takes the same non-missing branch (`symlink_metadata` succeeds, `read_to_string` errors), so a second test would add no separating input. (decided by the rule)
- bug: `parse_atx_heading` strips every trailing `#` from a heading with `trim_end_matches('#')`, so `### 3. Port to C#` reads as `3. Port to C`, where CommonMark closes a heading only on a `#` run after a space. — `runtime/src/primitives/mod.rs` — **waived**: no heading in this repository ends in an unspaced `#`, and `append_task.rs` `pending_task_matching` and its test `dedup_title_matches_a_title_ending_in_a_hash` rely on the trim; adopting CommonMark's closing-sequence rule is a requirement change across both, not a chore (decided by the rule)
- other: `blob_text` returns None both for a path absent from the tree and for a non-UTF-8 blob. — `runtime/src/primitives/mod.rs` — **waived**: reachable only through a markdown file committed in a non-UTF-8 encoding, which no project here holds; the doc states the collapse (decided by the rule)
- other: `output_within` kills only the direct child on timeout, so npx's node grandchild outlives a timed-out lint. — `runtime/src/primitives/mod.rs` — **waived**: it needs a hung linter under the npx fallback, and the primitive still returns, so no run hangs (decided by the rule)
- payload.rs holds its own canonicalize-and-contain helper (classify_contained) beside the one in primitives/mod.rs. — `runtime/src/interpreter/payload.rs` — **waived**: the two differ on purpose: the payload readers skip a missing or outside path and give None for a non-UTF-8 name, where the check refuses with an error and judges a missing path, so one helper would carry both behaviors
- Each assessSpecQuality request re-reads and canonicalizes the spec and measures its size twice (fits in the builder, again in bound_lists), each time reading the config. — `runtime/src/interpreter/payload.rs` — **waived**: each parse is a sub-millisecond read of one small file and the walk is bounded at 192 requests, each of which waits on a host round trip that costs seconds (decided by the rule)
- load_scope_files and load_rule_files skip a missing path, one outside the project (named in unexaminable) and an unreadable or non-UTF-8 in-project file (not named), so scope-files can hold fewer files than the scope. — `runtime/src/interpreter/payload.rs` — **waived**: the omission is the documented posture of the builder ('the pass reviews what it can read') and review-runtime-acceleration states the request carries the in-scope files; the walker context's scope and selected lists travel in the legacy tail (or the lists file past the bound), so the host can compare them with scope-files, and compute-review-scope sets deleted files apart before the request is built (decided by the rule)
- is_gitignored answers false (not ignored) when libgit2 errors, and the layer is skipped when no work tree contains the project, so the writeCode guard's gitignore layer can be a check that did not run; secret_pattern on the entry and its canonical target stays the floor. — `runtime/src/interpreter/payload.rs` — **waived**: the degradation is stated on is_gitignored and on load_plan_relevant_files (gitignore is an opt-in second layer, the secret-pattern check the floor) and writecode-payload-bundling requires no failure mode for the layer; the guard only refuses, so a skipped layer sends no more than the plan's own listed files inside the project (decided by the rule)
- load_fold_source_scenarios reads a scenario whose section frontmatter cannot be read as an empty section (read_scenario_section ... unwrap_or_default). — `runtime/src/interpreter/payload.rs` — **waived**: the scenario is still listed by slug, so the fold's host sees it exists, and the section is context the route decision does not key on (the scenario crosses over unchanged, as the builder's doc states); unreadable-scenario-is-reported governs the open-question collector, which this reader is not (decided by the rule)
- build_perform_review_request runs load_scope_files and load_rule_files in each of the five passes, reading the scope and rule files from disk five times per review. — `runtime/src/interpreter/payload.rs` — **waived**: local file reads once per human-timescale review pass, against an LLM call that dominates; the performance-backend rules are design-time commitments for a deployed service and do not fire against a local stdio runtime (decided by the rule)
- A performReview or writeCode request is serialized and measured twice per build (the builder's fits, then bound_lists' fits), each re-reading the config for the read size. — `runtime/src/interpreter/payload.rs` — **waived**: one request per host round trip, each measured twice at the size of the request itself, against a model call that takes seconds (decided by the rule)
- load_scope_files sends each scope file's content in performReview with a containment check only; the secret-name guard exists only for writeCode's plan-relevant files. — `runtime/src/interpreter/payload.rs` — **waived**: No loaded rule or 022 contract states a secret guard on performReview's scope: the data model and scenario writecode-payload-canonicalize-paths scope the guard to writeCode, so adding one is a new requirement, not a chore. (decided by the rule)
- load_scope_files drops an in-project file it cannot read from scope-files without naming it in unexaminable. — `runtime/src/interpreter/payload.rs` — **waived**: the data model documents that an unreadable path is skipped; naming it is a design choice with its own request field and test, not a defect of this window (decided by the rule)
- Two resolvers answer which file is the spec for extension requests: resolve_spec_path (payload.rs) and spec_file (interpreter/mod.rs, used by assessSpecQuality). — `runtime/src/interpreter/payload.rs` — **waived**: The walker context carries a `feature` and a `path` that name the same spec in every walk (target and read-spec set both), so the two resolvers return the same file; unifying them would change assessSpecQuality's precedence and needs its own scenario, not a chore. (decided by the rule)
- Each request builder serializes its payload twice and typed_with_legacy_context clones every file body through serde_json::to_value; assessSpecQuality repeats this, with a fresh spec read, once per loaded rule. — `runtime/src/interpreter/payload.rs` — **waived**: Cost is bounded by one spec (tens of KB) times the loaded rules (a few hundred), a few tens of MB of in-memory serialization per analyze walk, which is small against the LLM round trips each request waits on; caching the measured size would add state across two functions for no measurable gain. (decided by the rule)
- targeted_scenario_questions (payload.rs) keeps its own feature lookup (Paths::load + validate_feature_argument) beside stops.rs targeted_feature. — `runtime/src/interpreter/payload.rs` — **waived**: each needs the refusal itself, which targeted_feature's Option discards: the first maps it to its own error codes and the second propagates a config error (decided by the rule)
- validate_write_code_resolution still judges a writeCode delete of a link that sits inside the boundary by where the link points, so deleting runtime/<link> into framework/ is refused although the delete removes only the in-boundary link. It errs safe: it refuses an edit it could admit and never admits one it should refuse. No 022 criterion or scenario requires a link delete to be admitted (the scenario a-path-argument-resolves-inside-its-base only requires that a symlink never lets an edit out of its base). — `runtime/src/schema/extensions.rs` — **waived**: it errs safe: the boundary refuses an edit it could admit and never admits one it should refuse, and this repository tracks no symlinks
- validate_write_code_resolution still takes its resolver as an impl Fn closure that has exactly one caller (runtime/src/interpreter/mod.rs); the closure keeps filesystem access out of the schema module. — `runtime/src/schema/extensions.rs` — **waived**: the closure keeps filesystem access out of the schema module, which otherwise holds shapes and their checks
- The REWRITE_SPEC_LINKS description still says only that spec-root paths are re-pointed in the root referrers, and does not mention the project-root prefix forms (a leading ./ or / in a root markdown file, ./ in the hook, ../ or / in system.md) that rewrite_path_tokens keeps as written. The omission is unchanged in this window (REWRITE_SPEC_LINKS is not among the changed constants). It is an omission, not a false claim. — `runtime/src/schema/descriptions.rs` — **waived**: an omission, not a false claim: the prefix forms are spec-root paths the description already names, 067's data model states the boundary, and the outside-the-project refusal is the primitive's documented InvalidPath error (decided by the rule)
- MARK_CRITERION and SET_STATUS still say the call is refused with changed-since-read when the file changed between the read and the write, though a call that changes nothing writes nothing and so cannot be refused. MARK_TASK states the no-op writes nothing; the other two do not. Unchanged in this window. — `runtime/src/schema/descriptions.rs` — **waived**: a call that writes nothing has no write for the clause to refuse and leaves no lost update, since the file already holds the requested state when read; the clause is stated for the calls that write (decided by the rule)
- The past-the-read-size sentence (form is file, lists-file names the JSON file under .ductus/results/ holding the moved lists whole) is still repeated in the descriptions, and the changed-since-read sentence in near-identical wording. Current counts by grep over descriptions.rs: 46 lines say `lists-file names`, 48 mention read-size-bytes, 17 say changed-since-read, so the stored decision's figures (about thirty and ten) are stale though its point stands. The copies still differ in wording, each description still reads standalone. — `runtime/src/schema/descriptions.rs` — **waived**: each description is the one text an MCP host and the --help output show for its primitive (the file's own header), so it must stand alone; a concat-style fragment would change how every constant is built and none of the copies is wrong except the one named above (decided by the rule)
- The CHECK_STEP_REFERENCES description still omits that a command source or reference that is, or runs through, a symbolic link leaving the project is a skip, and that the subject includes a bootstrap file. The bootstrap subject is now one file, framework/bootstrap/ductus.md (BOOTSTRAP_FILES is a one-element array), not two as the stored key says. The code skips such links (leaves_project at several sites, test a_source_linked_outside_the_project_is_skipped_not_read). The description does say an unreadable reference or command is a skip and that the CLI exits non-zero on a skip. — `runtime/src/schema/descriptions.rs` — **waived**: no loaded rule requires a description to carry them and the code is correct; its exit clause, which was wrong, is fixed (decided by the rule)
- The DERIVE_DEPENDENCIES and DERIVE_REFERENCES descriptions still say a zero updated-count means examined-and-clean only when unparseable-count, unwritable-count and refused-count are also zero, while unwritable-count and refused-count are absent at zero. The same descriptions state the absent-at-zero rule earlier, so a reader resolves it. The window added the non-UTF-8 tracked-path case to unparseable in both, which the text now states and the code does (unparseable.extend(tracked.undecodable)). — `runtime/src/schema/descriptions.rs` — **waived**: the same descriptions say absent at zero earlier, so a reader resolves it, and no check is made to pass that should not (decided by the rule)
- summary() still cuts COMPUTE_REVIEW_SCOPE after '(spec 084, AC7)', leaving an unclosed outer parenthesis in the ductus --help list, and CHECK_AUDIT_RECORDS after its long first clause, a line of roughly 270 characters. The summary function and both constants' openings are unchanged in the window. Display only; the full text is what the MCP tool and <primitive> --help carry. — `runtime/src/schema/descriptions.rs` — **waived**: Display only; the full text is what the MCP tool and `<primitive> --help` carry. The cut is the module's documented first-sentence-or-colon rule, and the old COMPUTE_REVIEW_SCOPE was cut the same way (after `ended`, inside an open parenthesis). The pipeline's own machinery, per AGENTS.md. (decided by the rule)
- other: spec.md's 'Subprocess interpreter' `complete` and `error` bullets still omit `runtime-version` (and `error`'s optional `location`) that `ProtocolMessage::Complete` and `::Error` always carry, though AC14 says the error message includes the runtime version; `progress` likewise omits its optional `step` and `primitive`. The data model gives the full shapes. — `specs/022-deterministic-runtime/spec.md` — **waived**: Outbound fields are ones a host reads and does not have to send, and a host that ignores them still works, unlike the `request-id` an inbound message must carry. The data model is the protocol's documentation and gives all of them. (decided by the rule)
- other: AC17 reads 'No slash command ... detects the missing runtime and prints an install nag', while commands do detect an absent MCP server and stop with a restart-or-re-run message (16 command sources carry the §runtime-host-integration pointer); the criterion still states a true property (no install nag), and AC16's note records that the runtime became required. — `specs/022-deterministic-runtime/spec.md` — **waived**: AC17 still states a property the commands keep: none prints an install nag, and the stop the host-integration rule gives when the MCP server is absent is a halt naming the fix, not a nag; AC16's note records that the runtime became required (decided by the rule)
- other: framework-checks step (m) tests the pins check on fixtures only, so a pull request adding a tag-pinned uses: still merges green until the weekly runtime-currency run reports it. Still stands: the file's three uses: lines are SHA-pinned today, and no per-PR step lints a new one. — `.github/workflows/framework-checks.yml` — **waived**: The owner chose the weekly currency check as the pins' update process (022 task 3, option c); a per-pull-request pin lint is not part of it and would be its own decision.
- other — scope-attribution.py M246 hard-codes the killing test's fixture name (`!= Some("1234.1-foo")`) in its replacement, so it proves the test names that fixture, not that a renamed spec's old slug reading as another spec's is caught. Still stands unchanged; the killing test `a_staging_spec_renamed_before_its_fold_brings_its_commits` still builds `specs/1234.1-foo`. — `scripts/mutation/scope-attribution.py` — **waived**: M246 is killed, and its killing test names that fixture, so the replacement fails the behavior as written; a fixture-free replacement would hold no further behavior (decided by the rule)
- other: `claim_rank` trims `/` from both sides, so a directory named without its slash (`src/api`) matches a plan's `src/api/` entry as an exact claim and ranks ahead of a glob, where `compute-review-scope` would not match the pair — `runtime/src/primitives/derive_routing_candidates.rs` — **waived**: Not mechanical: whether a directory named exactly as a plan's directory entry is an exact or a directory claim is a ranking choice the scenario does not make, and either reading ranks it above every word match. (decided by the rule)
- perf: `claim_rank` compiles an `entry_pattern` regex once per plan entry and named path, and `runtime_home` re-reads plans `derive_path_claims` already read when a runtime signal fires — `runtime/src/primitives/derive_routing_candidates.rs` — **waived**: Not measured, and no performance rule file is loaded for review: the work is plans times the paths one description names, a small product, and nothing shows it costs a run. (decided by the rule)
- perf: dashboard and the --all prune walks now walk every feature directory — `runtime/src/primitives/dashboard.rs` (load_specs calls validate_feature_argument for each decoded slug before load_one_spec). The walk is still there; refusing the whole call over one outward link is the dashboard-primitive scenario's stated edge case. The stored figures (dashboard 0.23-0.25 s) predate the two history walks in load(), so they no longer describe the whole call (about 5.0 to 6.3 s wall here); the walks' own share was not re-measured, so the stored claim about it is neither confirmed nor contradicted. — `runtime/src/primitives/dashboard.rs` — **waived**: measured dashboard 0.23-0.25 s, prune-plan --all 0.04 s and prune-tasks --all 0.01 s on this corpus, the walks' share at most about 6 ms; refusing the whole command is the scenario's stated edge case
- other — create-feature, given two different names under one branch-scoped identifier at the same moment, lets both create their directory with the same n, which the code comment states; the number allocation is a check-then-act that claim_feature_dir covers only for one name. The design and its record belong to spec 051, so a fix lands in specs/051-branch-scoped-spec-numbering. The sequential counter (next_feature_number) has the same shape: two different titles created at that moment both take max + 1, which the comment does not say and 051's plan line on concurrent creation does not cover. The issue still stands in the file as it is now. — `runtime/src/primitives/create_feature.rs` — **waived**: The behavior is stated in the code and in 051's own plan, and it changes 051's contract, not 022's; it is another spec's to decide. (decided by the rule)
- other — pipeline_view::config_items reads config.unknown_keys with unwrap_or_default (and config.disabled_rule_files likewise), so a DashboardConfig in the dashboard file form (keys moved to the lists file, field None) would render no line and say nothing; the code relies on its comment that the model is built only from load_config's always-Some result. Still stands unchanged in the file. — `runtime/src/primitives/pipeline_view.rs` — **waived**: the only constructors are load_config (always Some) and tests; dashboard's file form clears the field on the result after the model is built, and the view renders from the model, so no reachable path passes None (decided by the rule)
- perf — dashboard's load() runs measure_reopenings::counts and check_unreviewed_code::counts back to back, each walking git history, so every dashboard, render-status and `hook status` call costs seconds. Still stands: the same two calls are in `load`. Measured here at 5.04 s and 6.29 s wall for `dashboard` in a --local clone (the stored figure, 4.1 s, is on this machine's earlier state), so the call is still within AC8's 'seconds'. — `runtime/src/primitives/dashboard.rs` — **waived**: AC8 bounds a walk in seconds and no figure states a bound for the status view; the two history walks feed two lines the view prints on every run, Reopenings and Unreviewed code, which read different measures (decided by the rule)
- convention — the Exec arguments paragraph sits between the inbound messages' JSON-shape sentence and the gate-response paragraph that continues the same topic — `specs/022-deterministic-runtime/data-model.md:124` — `specs/022-deterministic-runtime/data-model.md` — **waived**: the move would change no claim, rule or behavior, which the Observations rules in framework/reference/review.md say is no observation (decided by the rule)
- constitution-excerpts-as-skill-resources' Resolved Questions measurement still names five anchors totalling 20,657 bytes for /ductus:implement's Reference line, while the line in framework/commands/implement.md names six anchors (implement-phase, pipeline-boundaries, text-first-artifacts, bug-handling, brownfield-inbox, spec-phase) plus the rule-file directory's configuration-cross.md. The issue stands in the files as they are (the fix under review did not touch that line). — `framework/commands/implement.md` — **waived**: The figure is a dated measurement (2026-08-30) recorded as the evidence for a decision, with its method (the five anchors and their byte total) stated beside it; a record of what was measured then is not a live claim, and the decision it supports does not turn on the count. (decided by the rule)
- other — check-artifacts' agent_scaffold_destinations lost its project-scope filter and its home-relative filter in b1d319f1 (PROJECT_SCOPES and the starts_with tilde test): every registered agent's MCP target now counts as a path shipped to adopters. With Claude and Pi, both project-scoped, the result is unchanged, but a future host with a user-global target would make a criterion naming a home path skip as shipped instead of being examined. — `runtime/src/primitives/check_artifacts.rs` — **waived**: the guard served hosts that are no longer registered; the two that remain are project-scoped, so the filter checked nothing the registry can now hold, and the test the_registry_arm_derives_each_agents_scaffold_paths pins the current set (decided by the rule)
- perf: `compute` re-reads and re-parses the same inputs per call: the 167,462-byte `framework/bootstrap/ductus.md` is read and table-parsed twice (`check_criterion_path_existence` and `check_body_path_existence` each call `adopter_destinations`), each scenario file is read about five times (`read_spec`'s scan, `check_link_adjacent_drift`'s readability pass and scan, `check_body_path_existence`, `check_line_number_citations`), and `paths_in_history` walks every commit once per call with a `get_path` per candidate that never existed. — `runtime/src/primitives/check_artifacts.rs` — **waived**: measured, not a defect at this scale: `ductus check-artifacts` on a local clone of this repo at this review's head, `chore(022): taiki-e/install-action pinned at v2.90.11` (5,271 commits) takes 0.67 s wall (0.43 s user) for 022-deterministic-runtime, the spec with the most scenarios, and 0.18 s for 084; the history walks already stop once every wanted path is found and dedupe blobs; sharing the reads would add a cache type for a saving under a second (decided by the rule)
- convention: `normalize_rel` re-implements the lexical join that resolves `.` and `..` and returns none on climbing out of the root, as `lexical_in_project` in `runtime/src/primitives/check_artifacts.rs` does, beside `lexical_join` in `check_corpus_links.rs` and `lexical_names` in `host_config.rs` — `runtime/src/primitives/check_artifacts.rs` — **waived**: `resolve_anchor.rs` and `check_artifacts.rs` normalize different inputs, an anchor's target and a criterion's path, so one shared helper is a refactor across two primitives, not a chore (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/consolidate.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/target.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/review.md`
- `.pi/prompts/ductus-consolidate.md`
- `.pi/prompts/ductus-implement.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-target.md`
- `framework/bootstrap/ductus.md`
- `framework/commands/prune.md`
- `framework/reference/implement.md`
- `framework/reference/review.md`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/commit_tag.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/process_waivers.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/result_sizes.rs`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/undecodable-attribution-083.py`
- `scripts/mutation/unreviewed-code-084.py`
- `scripts/mutation/waivers-bounded.py`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/spec.md`
- `specs/020-code-review/analysis.md`
- `specs/020-code-review/spec.md`
- `specs/041-task-pruning/analysis.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/plan-records-the-design-as-it-stands.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/083-commit-attribution/plan.md`
- `specs/083-commit-attribution/review.md`
- `specs/083-commit-attribution/spec.md`
- `specs/083-commit-attribution/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/data-model.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `.claude/commands/ductus/implement.md` — left out of fix round 2
- `.claude/commands/ductus/prune.md` — left out of fix round 2
- `.ductus/reference/review.md` — left out of fix round 2
- `.pi/prompts/ductus-implement.md` — left out of fix round 2
- `.pi/prompts/ductus-prune.md` — left out of fix round 2
- `framework/commands/implement.md` — left out of fix round 2
- `framework/commands/prune.md` — left out of fix round 2
- `framework/reference/review.md` — left out of fix round 2
- `runtime/src/primitives/bounded_lists.rs` — left out of fix round 2
- `runtime/src/primitives/brief_re_read.rs` — left out of fix round 2
- `runtime/src/primitives/check_prescriptions.rs` — left out of fix round 2
- `runtime/src/primitives/check_unreviewed_code.rs` — left out of fix round 2
- `runtime/src/primitives/commit_attribution.rs` — left out of fix round 2
- `runtime/src/primitives/compute_review_scope.rs` — left out of fix round 2
- `runtime/src/primitives/diff_cross_spec.rs` — left out of fix round 2
- `runtime/src/primitives/fix_rounds.rs` — left out of fix round 2
- `runtime/src/primitives/process_decisions.rs` — left out of fix round 2
- `runtime/src/primitives/process_waivers.rs` — left out of fix round 2
- `runtime/src/primitives/prune_review.rs` — left out of fix round 2
- `runtime/src/primitives/spec_ownership.rs` — left out of fix round 2
- `runtime/src/primitives/write_review.rs` — left out of fix round 2
- `runtime/tests/golden/implement-basic.jsonl` — left out of fix round 2
- `scripts/mutation/commit-counts.py` — left out of fix round 2
- `scripts/mutation/first-review-scope-086.py` — left out of fix round 2
- `scripts/mutation/project-record-084.py` — left out of fix round 2
- `scripts/mutation/prune-review-086.py` — left out of fix round 2
- `scripts/mutation/scope-attribution.py` — left out of fix round 2
- `scripts/mutation/spec-ownership-086.py` — left out of fix round 2
- `scripts/mutation/undecodable-attribution-083.py` — left out of fix round 2
- `scripts/mutation/unreviewed-code-084.py` — left out of fix round 2
- `scripts/mutation/waivers-bounded.py` — left out of fix round 2
- `specs/019-config-decisions/analysis.md` — left out of fix round 2
- `specs/020-code-review/analysis.md` — left out of fix round 2
- `specs/041-task-pruning/analysis.md` — left out of fix round 2
- `specs/041-task-pruning/data-model.md` — left out of fix round 2
- `specs/066-audit-records-and-the-completion-gate/analysis.md` — left out of fix round 2
- `specs/066-audit-records-and-the-completion-gate/data-model.md` — left out of fix round 2
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md` — left out of fix round 2
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md` — left out of fix round 2
- `specs/081-reviews-and-checks-follow-what-changed/analysis.md` — left out of fix round 2
- `specs/083-commit-attribution/plan.md` — left out of fix round 2
- `specs/083-commit-attribution/spec.md` — left out of fix round 2
- `specs/083-commit-attribution/tasks.md` — left out of fix round 2
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md` — left out of fix round 2
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md` — left out of fix round 2
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md` — left out of fix round 2
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md` — left out of fix round 2

## Unexamined governance

*None.*

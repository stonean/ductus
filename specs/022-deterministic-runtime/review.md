---
spec: 022-deterministic-runtime
last-run: 2026-12-04T20:21:11Z
reviewed-against: 5ef8a01828a0188798c1dffa39e20c1f9eeeb950
diff-base: 15b4af74198ff95975fea2ee506f03679b132aa2
must-violations: 0
should-violations: 0
low-confidence: 3
examined: 42
scope: 43
unread:
  - runtime/src/primitives/read_spec.rs
excluded: 296
contract-breaks: 0
skipped-passes: []
fix-rounds: 2
re-reads: 2
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 5840917c2db7e6f2bf5bd95e17fde7c8284f7d8891c5dfd460c8435d54ee430f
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
  scenarios/dashboard-primitive.md: df9303f3a1872924761448ba4dc99eed173e01f2f7b8d7a6f1dca4c2b6e85bb5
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
  scenarios/unreadable-scenario-is-reported.md: 28c763fee22e177c50586f69989911128438c23964e1fa4831f628ae366792ae
  scenarios/waiver-processing-order.md: 0adb750e651d94ac8bcf06dd0dfbba84cd937c09817035e913ec08b77687f8e8
  scenarios/write-boundary-path-normalization.md: a514777e21ff4f0c294d815e7ad96bbeac582a34a5a0314ea52156a2a7662d01
  scenarios/write-session-primitive.md: 14b4018aef76a67eaccfb3cb9436a2a0420c9543bbe7392cb728ae4c382a8b22
  scenarios/writecode-boundary-derivation.md: 44bbce7e22a35dd58048811c3441f633e2e14f37e48dcdeac089c42276a639cd
  scenarios/writecode-payload-bundling.md: f7d9803245a4ce80944bce99df469356646005d213816a1cf9dda26a64537b41
  scenarios/writecode-payload-canonicalize-paths.md: 635d30397102d2ab90aed011a4499395c13b469d281126fc944b9930fc16522f
criteria-judged: 22
criteria-met: 22
criteria-verdicts:
  - label: AC1
    digest: 1ee3232ad9c69c65b5edc183cf2fcf7eb7fd5eeecb9bd26f8acedd15dd9e455b
  - label: AC2
    digest: 89a640c1aa5ec447d57c14d12d70c038523d78122ac97451e845d5bdc766c3ac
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
  fixed: 34
  deferred: 1
  waived: 102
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
  - key: "other: FE-STORAGE-006 confines its Cache API MUST to service-worker code — `framework/rules/security-frontend.md`"
    outcome: waived
    reason: the rule is accurate as scoped; widening a MUST to page scripts is a new requirement for the owner, not an accuracy defect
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
  - key: "other: BE-AUTHN-010's factor list reads as closed — `framework/rules/security-backend.md`"
    outcome: waived
    reason: the sentence carries no obligation keyword and the Verification enforces MFA presence, the SMS-sole ban and no skip path, consistent with BE-AUTHN-021; whether push is acceptable is a substantive owner change
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: security-backend.md's header lists its categories in a different order from its sections — `framework/rules/security-backend.md`"
    outcome: waived
    reason: the category set matches; no artifact specifies the order, and the header matches 008's data-model table order
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: BE-COORD-001's Verification asks a plan to say whether a lock guards correctness or efficiency — `framework/rules/concurrency-backend.md`"
    outcome: waived
    reason: the Statement's MAY turns on that classification; the Verification asks for exactly the fact it needs
    decided-at: 2026-10-20T04:21:02Z
    decided-by: andy@stone.dev
  - key: "other: concurrency, observability, reliability, quality and configuration section titles are sentence case — `framework/rules/concurrency-backend.md`"
    outcome: waived
    reason: 017's and 036's data models record their files' category names in sentence case (017 task 38, an owner decision); 008's title-case bullet describes the security files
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
  - key: "other: 61ec6512's message counts eleven mutations for twelve new check sites — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: commit history; the review record states what was mutated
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
  - key: "other: fifteen primitives that can return InvalidPath list none in their docs — `runtime/src/primitives/read_spec.rs`"
    outcome: waived
    reason: "pre-existing: none listed it for the lexical screen they already ran, and the change gives them a new cause of that error, not a new error"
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
  - key: "security: BE-API-015's handshake-URL MUST NOT also bars a CSRF token there, which the OWASP WebSocket Security Cheat Sheet suggests sending in the handshake — `framework/rules/security-backend.md`"
    outcome: waived
    reason: the owner's 2026-10-20 answer keeps every token out of the handshake URL, following the same cheat sheet's advice against tokens in URL query strings; (a)'s Origin allowlist is the handshake's cross-site defense, and a CSRF token can still be checked in the first message
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: the pre-signed-URL MAY covers object storage only, so another signed-URL scheme, a CDN's or an application's own HMAC-signed link, falls under BE-API-013 and FE-STORAGE-003 — `framework/rules/security-backend.md`"
    outcome: waived
    reason: the owner's 2026-10-20 answer scoped the MAY to a pre-signed URL for one object and one method; whether other signed-URL schemes fit that scope is a new decision
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: BE-AUTHN-007's Verification asks for legitimate-recovery paths during lockout, which its Statement does not name — `framework/rules/security-backend.md`"
    outcome: waived
    reason: no flag condition fires on its absence; adding it to the MUST or removing it changes scope, and no accuracy defect requires either
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "other: BE-API-001's Statement requires frame protection on all HTTP responses while its Verification table sets frame-ancestors on HTML responses only — `framework/rules/security-backend.md`"
    outcome: waived
    reason: predates this window; OWASP's HTTP Headers Cheat Sheet, which BE-API-001 cites, says X-Frame-Options gives no security on a redirect or a JSON API response, while its REST Security Cheat Sheet recommends frame-ancestors 'none' on API responses, so aligning the two decides what the rule requires
    decided-at: 2026-10-21T17:25:03Z
    decided-by: andy@stone.dev
  - key: "security: BE-AUTHN-018's newer-token invalidation would cancel a code issued by one method when a code by another is issued in the same recovery — `framework/rules/security-backend.md`"
    outcome: waived
    reason: a recovery that verifies the first code before issuing the second complies, since the first is already used; NIST SP 800-63B-4 sets no invalidation across codes and nothing in BE-AUTHN-018 forbids that order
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
  - key: "other: runs-on: ubuntu-latest is mutable and now supplies framework-checks' Node too — `.github/workflows/framework-checks.yml`"
    outcome: waived
    reason: The owner chose the runner image's Node (022 task 3, option a), and a GitHub-hosted image has no immutable reference to pin.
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
  - key: "other — the mutation lists root-prefixed-references.py and rewrite-spec-links.py filter by module path (check_orphaned_references:: and rewrite_spec_links::), so a kill shows that some test of the module fails, not that the test each list's docstring names does; their anchors all match exactly once (run.py --check: 46 and 54 mutations, 0 invalid), but the kills themselves were not re-run here (no cargo) — `scripts/mutation/root-prefixed-references.py:1-43`"
    outcome: waived
    reason: The lists' own docstrings say the named tests are among the killers and the module filter is the harness's documented form (run.py usage); each mutation's replacement was read against the code it anchors on and removes the behavior its name states.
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
  - key: "other — FE-CSRF-002 and FE-STORAGE-002 yield a wrong or unjustified SameSite value to BE-AUTHN-014 where security-backend.md is loaded, but BE-AUTHN-014's Verification flags 'SameSite=None without Secure and a justification', which can be read as flagging only when both are missing, so SameSite=None with Secure and no justification may be reported by neither rule when both files load. Low confidence: its trigger sentence also says MUST justify any SameSite=None. — `framework/rules/security-backend.md:119`"
    outcome: waived
    reason: The wording sits in security-backend.md, outside this part's listed commits, and its fix is an 008 rule-surface edit the owner decides; the trigger sentence of the same Verification already requires the justification, so the reading that leaves a gap is the less likely one.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — FE-STORAGE-003's Statement and Verification restate the OpenID hint, front-channel logout and public-key MAYs and the carve-out routing that BE-API-013 and SEC-DATA-001 also state, three copies of one set of carve-outs that can drift apart. The text arrived in commits after the two this part lists (the listed 74f6361c changed two Verification lines of FE-CSRF-002 and FE-STORAGE-002 only). — `framework/rules/security-frontend.md:141`
    outcome: waived
    reason: Owner's decisions of 008 tasks 30 and 31 placed each carve-out in the rule that owns the case, with the frontend and backend copies kept so a project loading one file keeps it; the commits that grew it are 008's, not 022's.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — FE-LOAD-007's closing sentence names BE-PAYLOAD-003 and BE-CACHE-004, owners in performance-backend.md, with no 'where performance-backend.md is also loaded' condition, which 008 data-model Verification phrasing item 6 asks of a yield from a frontend rule to a backend owner — `framework/rules/performance-frontend.md:129`
    outcome: waived
    reason: "the sentence marks scope, not a yield: FE-LOAD-007's flag set is the cache policy of build-emitted assets and the HTML that references them, which never includes an uncompressed asset or another server response, so with performance-backend.md unloaded no case goes unflagged; the Not-flagged exceptions that do yield (BE-API-001) carry the condition. The pipeline's own rule-file machinery, not 022's contract."
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — BE-API-001's Not-flagged clause says a missing Permissions-Policy or Cross-Origin-Opener-Policy on an HTML response is one this rule does not cover and security-frontend.md's FE-CSP-007 and FE-CSP-009 do, without a load condition, though item 6 of 008 data-model Verification phrasing asks one of a backend rule naming a frontend owner — `framework/rules/security-backend.md:497`
    outcome: waived
    reason: the clause states what BE-API-001 does not cover, so no case is yielded and none is lost when security-frontend.md is unloaded; the yields in the same clause (CSP, frame-ancestors, Referrer-Policy) carry the 'where security-frontend.md is also loaded' condition. The pipeline's own rule-file machinery, not 022's contract.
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
  - key: other — migrations constitution-relocate, govern-dir-consolidate, criterion-label-backfill and inbox-guidance-refresh were edited in place (a1683fd8, fbb62dfe, 74f6361c, bca9a2fd), which AGENTS Gotchas say reaches no adopter who already ran them; the first three change only how a move is spelled or how the label rule is worded, and an adopter who ran them is converged, and bca9a2fd's population is reached by the later strip-inbox-guidance entry (migrations.toml), as the gotcha asks — `framework/migrations/inbox-guidance-refresh.md`
    outcome: waived
    reason: Each edit changes text a re-run migration reads, not an outcome a finished run produced; the one outcome that differed, a comment left in an inbox that had run inbox-guidance-refresh, has its own entry ordered after it (strip-inbox-guidance), so the gotcha's remedy is in place.
    decided-at: 2026-11-17T16:58:33Z
    decided-by: rule
  - key: other — inbox-guidance-refresh step 4 and strip-inbox-guidance step 5 carry the same blank-line removal algorithm in prose, so a later fix to one can miss the other — `framework/migrations/inbox-guidance-refresh.md:28`
    outcome: waived
    reason: A migration is read alone by the host on an adopter whose last_applied sits anywhere in the registry, so each procedure must state its own steps; a shared section would make one migration depend on another's file, which the registry's per-entry procedure_file model does not allow.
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
  - key: other — scenario `writecode-payload-canonicalize-paths` Done-when names the retired `gvrn` crate at a `0.7.3` patch bump — `specs/022-deterministic-runtime/scenarios/writecode-payload-canonicalize-paths.md`
    outcome: waived
    reason: The sentence records which release shipped the change, under the crate's name then; rewriting it edits history, and the scenario's Behavior and tests state no version.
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
  - key: "perf: `collect_markdown`'s `MAX_WALK_DEPTH` bounds depth, not work, and `is_dir()` follows a symbolic link inside the base, so a link to an ancestor repeats each file in `examined` up to the depth cap — `runtime/src/primitives/check_corpus_links.rs`"
    outcome: waived
    reason: "Not mechanical: following or refusing a directory link inside the base is a traversal policy `check-corpus-links`' description does not state, and no spec root in this project holds a directory link."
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
  - key: "security: `refuse_outward_link` prints the link's name (`shown`) and the resolved path raw into an `InvalidPath` reason, and `InvalidPath`/`InvalidSlug` print the caller's value raw, so a repository file or directory name holding a newline forges a second line in an operator-facing refusal; the sibling errors for committed-config values flatten or escape theirs (`InvalidConstitutionEntry` uses `escape_debug`, `read_json_file_in` uses `flatten_line`) — `runtime/src/primitives/mod.rs`"
    outcome: waived
    reason: "Same trust boundary D17 waived: the runtime answers the operator's own agent over stdio, and a file name that reaches the message needs a link planted under a feature directory, which no ductus artifact is authored as. Fixing it (flatten `shown` and the echoed values) is cheap if the owner prefers consistency with `BE-INPUT-011`'s use elsewhere in this file."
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
  - key: "other: a `done` spec whose `review.md` exists but does not parse yields `clean: true` with no finding and no `skipped` entry from `check-artifacts`, because `read_spec` collapses `RecordLoad::Unreadable` into `None` and `check_review_drift` then applies the no-record grandfather exemption. — `runtime/src/primitives/check_artifacts.rs`"
    outcome: waived
    reason: deliberate and documented at `compute` (the comment above `let review_record`) and in `framework/reference/analyze.md` §Review state drift, which makes an unparseable record a hard fail owned by `validate-frontmatter`, which `/{project}:analyze` step 2 runs on every audit record; the same file is not silently clean in the analysis, only in this one primitive's result
    decided-at: 2026-11-28T04:19:12Z
    decided-by: rule
  - key: "convention: `resolve_sibling` and `lexical_in_project` in this file are two copies of the same lexical `.`/`..` walk, and `check_corpus_links::lexical_join` and `resolve_anchor::normalize_rel` are two more elsewhere. — `runtime/src/primitives/check_artifacts.rs`"
    outcome: waived
    reason: the copies differ in what they must refuse (this file returns `None` for a rooted path and for a climb out of the project, `lexical_join` drops a root and clamps), so one helper would change one family's trust boundary; none was touched in the window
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
  - key: "`framework/constitution.md` §runtime-host-integration and spec 022 AC2 call every tool a bare `<verb>-<noun>` name, but `dashboard` (an MCP tool and primitive) is a single noun; the convention is stated as universal. — `specs/022-deterministic-runtime/spec.md`"
    outcome: waived
    reason: The substance (a bare name that each host prefixes) holds for all 77 tools; `dashboard` is shipped and renaming it is a breaking change out of proportion. It is the pipeline's own machinery, so waived per AGENTS.md.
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
  - key: "other: analysis.md's two artifact-size decision keys name 109,611 and 63,645 bytes, where the findings now measure 131,196 and 75,236 — `specs/022-deterministic-runtime/analysis.md`"
    outcome: waived
    reason: "a stored decision's key is a stable identifier: record.py keys each measured artifact-size finding to its stored decision through decision-key and regenerates analysis.md, so the key's figure is the measurement at the decision, not a claim about the file now, and analysis.md is never hand-edited"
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
  - key: other — `load_current_task` falls back to the first task when none is incomplete and no task-number is seeded — `runtime/src/interpreter/payload.rs`
    outcome: waived
    reason: "read from code only and not driven: whether `ductus exec implement` reaches step 5 with every box checked is the walker's own order, which no run here exercised"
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
  - key: bug — analysis.md's waivers of three borderline grounding advisories say the plan states each figure's population, date and estimate status, which it does not for any of the three — `specs/022-deterministic-runtime/analysis.md`
    outcome: waived
    reason: /ductus:analyze rewrites the record and judges each waiver again; 022 is in progress now and owes that analysis before done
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
  - key: removed mutant hides an unkilled behavior — M19 ('the rule load reads a malformed config as no feature', feature_dir) was deleted from review-022-task-41.py, but running it from HEAD's list in a clone SURVIVED (no test kills it) and EXPECTED_SURVIVORS is {} ; the surviving mutant is evidence that feature_dir's `Paths::load(repo)?` halt (documented as CFG-ENV-008 behavior in feature_dir's doc comment) is either untested or redundant with the earlier config loads of load_rules, and the deletion records neither — `scripts/mutation/review-022-task-41.py`
    outcome: waived
    reason: the list's own rule removes a mutation that no longer applies; M19 is equivalent since 58770da5, when load_rules began resolving the config through disabled_for_analysis before feature_dir, so no test can kill it, and this record states why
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
---

# Review — 022-deterministic-runtime

## Summary

Reviewed 022's change since its last review ended at `15b4af74` (`base-source: last-review`), read at `b657386d` with this run's first fixes uncommitted and recorded against `5ef8a018`, which committed them: tasks 73 to 76 (exec fold's writeSpecBody upstream spec, the mutation harness's green baseline, exec fold's host-responsibility steps, the mutation-list docstrings), the two entries 022's last record left unread, and 022's in-scope design subjects. Read depth was the agent's recommendation, adopted by the operator, 2026-12-04: the passes were given 45 entries, 4,346,484 bytes, and read every one whole, across 15 passes parts each running all five passes over all five loaded rule files read whole (232,248 bytes), plus one criteria part, one check of every data-model claim against the code, and a re-run of the passes over the 47,489-byte fix diff. 083's rebased commits between `b657386d` and `5ef8a018` changed nine scope files (`framework/bootstrap/ductus.md`, `runtime/CHANGELOG.md`, `runtime/src/interpreter/mod.rs`, `runtime/src/main.rs`, `runtime/src/primitives/compute_review_scope.rs`, `runtime/src/primitives/mod.rs`, `runtime/src/schema/descriptions.rs`, `scripts/mutation/scope-attribution.py`, `scripts/mutation/unreviewed-code-084.py`). On the agent's recommendation, adopted by the operator, 2026-12-04, one more part ran the five passes over their 141,444 bytes of hunks, with the code around each and the five rule files read whole, so each counts as read as a file read whole at `b657386d` plus all of its later diff; it re-judged the nine criteria whose code the hunks touch, all met, and ran neither `cargo test --lib` nor mutants M373, M374, M53 and M54. Of this record's 43 scope entries they read 42 whole; `runtime/src/primitives/read_spec.rs` joined only through this run's fix and was read at its hunk, so it is in `unread`, and the two installed copies of `fold.md` they also read whole are outside the scope as installer-written paths. Not examined: description constants whose text did not change in the window (66 of about 80) were not checked against their primitives' code, and EXTRACT_ARCHIVE's refusal of a non-UTF-8 zip entry name was not driven (the project ships only `.tar.gz`). Findings: one SHOULD (`QUAL-GROUND-001`, routeFold's scenario slug taken by a case-sensitive `.md` trim) fixed in the run through `read-spec`'s own derivation with a test and mutant M16, killed; three low-confidence `QUAL-CLAIM-001` are recorded. The hunk read found no finding and seven observations: six fixed in the run (two descriptions' clause on a walked commit's configuration, the `commit-tag` comment, `compute`'s `# Errors`, `InvalidCommitTag`'s message bound to its constants, 083's changelog entry marked BREAKING, the 084 mutation list's docstring) and one waived. A re-run of the passes over those fixes found nothing in the scope; its two observations on files outside it (`framework/commands/review.md`, `runtime/src/primitives/spec_ownership.rs`) and the hunk read's two on `runtime/src/primitives/commit_attribution.rs` are recorded nowhere and were passed to 083's session, whose clone holds them as 083's tasks 24 and 25. Of the observations, 87 matched stored decisions and the rest took the rule's dispositions. Four stored decisions no longer stand: three whose issues were fixed, and the rule's waiver of the changelog's labelling gap, whose reason (this tree predated 083's push) no longer held, recorded again with corrected text. Four run-together duplicate copies were pruned, and an off-scope note on `runtime/src/primitives/host_config.rs` is recorded nowhere. All 22 criteria were judged met; AC6's closing clause was corrected. `cargo test` passed 4,320 with 2 ignored at `b657386d`, and 4,345 with 2 ignored, with `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean, on `5ef8a018` with the hunk read's fixes applied; mutants M16 and M151 (repaired) were killed, and every mutation list's anchors check. The fix-round loop re-read two rounds, both clean: from `11a6a83b`, this run's first fixes (13 paths); from `4f017ffd`, the hunk read's fixes (6 paths). The round after them was empty.

2 fix round(s): 2 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

24 of 244 commits in the window left a path to no spec.

22 of 22 acceptance criteria judged met.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

*None.*

## Low-confidence findings

### LOW-CONFIDENCE: QUAL-CLAIM-001 — an unreadable spec root lists as an empty corpus, indistinguishable from a root with no features

- **File**: `runtime/src/primitives/mod.rs:4524-4537`
- **Site**: fn list_feature_dirs
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so — a distinct return variant, an accompanying status or guidance field, or a message naming what was not examined — not a bare zero, empty collection, or success string.
- **Finding**: list_feature_dirs maps every read_dir failure, PermissionDenied included, to Ok(vec![]), and its doc says every caller reports the empty case as "no features"; check-owed-work, dashboard and check-audit-records then report a clean empty corpus for a root they could not list. list_scenario_files does the same for an unreadable scenarios directory.
- **Auto-fixable**: no
- **Suggested fix**: Return Ok(vec![]) only when is_missing(&repo.join(specs_root)); return PrimitiveError::Io for any other read_dir error (callers already propagate the Result). Not mechanical: it changes callers' behaviour on an unreadable root.

### LOW-CONFIDENCE: QUAL-CLAIM-001 — An Undeterminable record freshness reads as no changed contracts

- **File**: `runtime/src/primitives/compute_review_scope.rs:1016-1025`
- **Site**: fn contracts_against_digest
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so — a distinct return variant, an accompanying status or guidance field, or a message naming what was not examined — not a bare zero, empty collection, or success string.
- **Finding**: contracts_against_digest returns an empty list for every RecordFreshness except Stale, so a record carrying no reviewed-digest (Undeterminable) is indistinguishable from a Current one: the contracts that changed before the window are silently not held in scope, and the scope result carries no field saying the comparison could not run.
- **Auto-fixable**: no
- **Suggested fix**: Surface the Undeterminable reason (for example a scope field or notice) when the record at HEAD names a run but carries no reviewed-digest, instead of collapsing it to an empty list.

### LOW-CONFIDENCE: QUAL-CLAIM-001 — dashboard reports scenario-open-question-count 0 and scenarios-count 0 for a scenario file or scenarios directory it could not read

- **File**: `runtime/src/primitives/dashboard.rs:385-393, 418-420`
- **Site**: fn load_one_spec
- **Rule**: A result that reports a clean, empty, or in-sync state SHOULD distinguish *examined the subject and found nothing* from *could not examine the subject*. When a code path skips part of its subject, cannot reach it, or has no basis to inspect it, its output SHOULD say so — a distinct return variant, an accompanying status or guidance field, or a message naming what was not examined — not a bare zero, empty collection, or success string.
- **Finding**: load_one_spec takes only `.questions` from read_spec::collect_scenario_open_questions and drops its unreadable set, and count_scenario_files returns 0 for an unreadable directory, so the payload (and the Scenarios cell and callouts rendered from it) reads as examined-and-clean when a scenario was never read. The code comment and 022's scenario unreadable-scenario-is-reported ('The dashboard deliberately discards it') record this as a decision with the distinction left to read-spec and check-artifacts, so it is recorded low-confidence for the owner to waive with that reason.
- **Auto-fixable**: no

## Waived findings

*None.*

## Deferred findings

*None.*

## Acceptance criteria

- AC1 — met: runtime/Cargo.toml has one [[bin]] ductus; `ductus --help` lists `mcp` and `exec`; `ductus mcp` answers initialize (driven); tests/mcp.rs and tests/exec_subprocess.rs pass
- AC2 — met: PRIMITIVE_REGISTRY less CLI_ONLY_PRIMITIVES (run-generator) is the served set; tests/mcp.rs lists_every_manifest_tool_and_canonical_set and run_generator_is_not_an_mcp_tool pass (56 passed); §runtime-host-integration marker exists in framework/constitution.md
- AC3 — met: runtime/README.md `JSON-over-stdio protocol` and specs/022-deterministic-runtime/data-model.md document the closed set of 7 envelope types, matching ProtocolMessage in runtime/src/schema/protocol.rs; README Stability section states the protocol is supported public surface
- AC4 — met: `ductus parse --check` exits 0 on status, target, analyze, implement, plan, specify (driven); clarify, review, groom now also parse (0) so none is legacy
- AC5 — met: AssessSpecQuality/WriteCode/WriteSpecBody Request+Response types in runtime/src/schema/extensions.rs with round-trip tests; data-model.md has each section; `<!-- llm:... -->` markers in framework/commands/analyze.md (steps 11,12), implement.md (step 5), plan.md (4-6), specify.md (6)
- AC6 — met: framework-checks.yml step (f) runs scripts/lint-procedure-parseability.sh; driven `ductus parse --check` over framework/commands and bootstrap: every rc=2 file is on runtime/legacy-prose-commands.txt, none Invalid
- AC7 — met: runtime/tests/parity.rs run_parity_case asserts assert_eq!(actual, golden) of the full stdout stream (only runtime-version templated) for status, target, analyze, implement, plan, specify against runtime/tests/golden/*.jsonl; cargo test --test parity: 13 passed
- AC8 — met: `ductus exec status` on this 90-spec corpus completed in 4.0s wall (driven); the 13 parity exec walks finished in 1.4s total; extension points are host answers (no runtime-side LLM)
- AC10 — met: framework/runtime-tools.txt held set-equal to served tools by tests/mcp.rs lists_every_manifest_tool_and_canonical_set (passes); scripts/lint-tool-coverage.sh exits 0 (17 files, 16 naming a tool, 16 with the pointer)
- AC11 — met: .github/workflows/runtime.yml build-and-test runs `cargo build --release --locked` and `cargo test --release --locked` on ubuntu and macos (fails on test failure); every registry primitive has a module with #[test] fixtures and result_sizes.rs every_registry_name_has_a_case asserts a case per name
- AC13 — met: mark_task.rs, mark_criterion.rs, set_status.rs write via guarded::write_guarded -> write_if_unchanged -> write_atomic_bytes (NamedTempFile::new_in parent + persist); tests/atomic_writes.rs 3 tests pass (parallel reader sees only pre/post content)
- AC14 — met: `ductus --version` prints `ductus 0.67.1`; driven `ductus exec` on a legacy-prose command emitted error envelope code parse-error with runtime-version and 'version mismatch is a possible cause'; tests/exec_subprocess.rs exec_emits_terminal_error_envelope_on_unparseable_command_file asserts it
- AC15 — met: runtime-release.yml matrix builds exactly aarch64/x86_64-apple-darwin and x86_64/aarch64-unknown-linux-gnu, each with a .sha256 sidecar; `gh release view ductus-v0.67.1` lists the four tarballs with .sha256 and no Windows asset; README `## The runtime` section gives the acquisition instructions (heading is 'The runtime', not 'Runtime')
- AC16 — met: framework/bootstrap/ductus-procedure.md §Post-Scaffolding Output items 7 and the Tip line point to the README 'The runtime' section (optionality removed as the criterion states)
- AC17 — met: grep of framework/commands/*.md finds no install nag; a command whose MCP server is absent says to restart or re-run /ductus (constitution §runtime-boundary), not to install
- AC18 — met: specs/022-deterministic-runtime/analysis.md records hard-fail 0, blocking-findings 0 (2026-12-01); `ductus check-artifacts` on a clone at HEAD returns 2 advisory findings and none blocking; semantic judges not re-run against HEAD
- AC19 — met: markdownlint-cli2 (repo node_modules, config globs 956 files incl. framework/commands/*.md and specs/022-deterministic-runtime) run from a HEAD clone: 0 issues in 0 files
- AC20 — met: apply_manifest.rs run() calls validate_substitution_key (rejects empty or brace-carrying keys) before resolve_root and any write; tests placeholder_shaped_substitution_key_is_rejected_with_zero_writes, empty_substitution_key_is_rejected, bare_keys_with_punctuation_and_spaces_are_accepted pass (67 apply_manifest tests ok); runtime/CHANGELOG.md has 0.43.0 BREAKING entry
- AC21 — met: ApplyManifestResult.substitutions_applied/entries_substituted and per-entry Option<u32> (Some(0) vs None asserted in apply_manifest.rs tests); bare-key contract in module docs, primitives.rs substitutions doc comment, ductus.md §Placeholder Substitution; both counts in ductus-procedure.md §Post-Scaffolding Output ('N substitutions across M files')
- AC28 — met: main.rs tests::every_registry_primitive_has_a_clap_subcommand compares BTreeSets both directions with NON_PRIMITIVE_SUBCOMMANDS (mcp, exec, parse, hook, help) each reasoned; passes; registry.rs module docs state the clap surface is test-held; AGENTS.md carries no 'unpinned' claim
- AC29 — met: primitives/mod.rs validate_no_traversal doc has 'The config-sourced path boundary' with the writer-origin rule and 'Nothing enforces this'; resolve_constitutions::classify and resolve_references::classify cite it and name their table's obligation
- AC31 — met: inbox_standing.rs standing() yields four states (Outstanding dated/undated, Clean, NoFile) with tests; pipeline_view.rs pushes inbox_line last in the summary items; driven `render-status` in a clone shows 'Inbox: ✓ clean' last before 'Next actions:' and 'Inbox: ? no readable specs/inbox.md' with the file removed

## Observations

- security — Pointer materialization steps 3 and 4 put the Branch 1 [runtime] path into the ln -sf and cp command strings with no quoting or character rule, where {pin} and the ref get an explicit grammar for the same reason (later steps interpolate them); Branch 1 step 3 already executes that path with --version, and the seed grants neither command, so each prompts on Claude — `framework/bootstrap/ductus.md:461` — `framework/bootstrap/ductus.md` — **waived**: The committed path already names a binary this run executes (048's stated escape hatch for a project-supplied runtime), so a quoting rule adds no boundary the executing step does not already cross. (decided by the rule)
- security: `await_llm_response` and `await_gate_response` interpolate a host-supplied request-id into a stderr warning via `crate::io::warn`, which does not neutralize control characters — `runtime/src/interpreter/mod.rs` — **waived**: the id comes from the operator's own agent host over a local stdio protocol and the line is a diagnostic, not a log store; the same class as the low-confidence finding recorded for `report_broken_links` (decided by the rule)
- security — load_scope_files sends each scope file's content in the performReview request with a containment check only; the secret guard runs only for writeCode's plan-relevant files. — `runtime/src/interpreter/payload.rs` — **waived**: No loaded rule or 022 contract states a secret guard on performReview's scope: the data model and scenario writecode-payload-canonicalize-paths scope the guard to writeCode, so adding one is a new requirement, not a chore. (decided by the rule)
- security — ductus parse FILE reads any path it is given with no containment and prints the parsed procedure (the whole AST, content included) when the file is Procedure-shaped markdown; every primitive path argument goes through validate_contained. The subcommand is CLI-only (excluded from the MCP registry by NON_PRIMITIVE_SUBCOMMANDS) and is driven by scripts/lint-procedure-parseability.sh over framework/commands. — `runtime/src/main.rs:635-681` — `runtime/src/main.rs` — **waived**: a local CLI debug and CI surface the MCP server does not expose, supplied by the operator or a script, and an agent that can run it can already read the same file with its shell; no host-to-runtime trust boundary lies between the path's supplier and its reader, and the plan's path-argument section scopes the check to primitives (decided by the rule)
- security — the .gitignore layer of the writeCode secret guard answers 'not ignored' when libgit2 errors (is_gitignored unwrap_or(false)) and is skipped when no work tree is found; secret_pattern stays the floor. — `runtime/src/interpreter/payload.rs` — **waived**: the degradation is stated on is_gitignored and on load_plan_relevant_files (gitignore is an opt-in second layer, the secret-pattern check the floor) and writecode-payload-bundling requires no failure mode for the layer; the guard only refuses, so a skipped layer sends no more than the plan's own listed files inside the project (decided by the rule)
- security — the framework archive, whose files include .githooks/pre-commit that runs on every commit, is fetched with no digest check (fetch-archive returns verified false without a sidecar, and --ref=main names a moving ref), where the runtime binary is held to a missing-sidecar-is-a-failure rule — `framework/bootstrap/ductus.md:32` — `framework/bootstrap/ductus.md` — **waived**: Recorded design of 015, 048 and 061: GitHub's source tarballs carry no sidecar, the ref is chosen by the operator, and the fetch is HTTPS-only with TLS 1.2 or later; no commit in this window changed it. (decided by the rule)
- security — the seeded Bash(.ductus/bin/ductus enforce-manifest *) deletes any file matching its glob inside the project with no prompt (checked on a fixture: a directory under the project lost its markdown file; a directory outside the project was refused for its parent-directory component); plan section Agent reach decides only run-another-command, write-outside-project and host-settings routes — `framework/bootstrap/ductus.md:64` — `framework/bootstrap/ductus.md` — **waived**: Step 8 runs it, it is bounded to the project by the traversal check and the protected-destination screens, and a deletion inside a git work tree is recoverable; the plan's three categories do not include project-internal writes. (decided by the rule)
- security — refuse_outward_link, InvalidPath and InvalidSlug print a caller-held name raw, so a name holding a newline forges a line in an operator-facing refusal — `runtime/src/primitives/mod.rs` — **waived**: Same trust boundary D17 waived: the runtime answers the operator's own agent over stdio, and a file name that reaches the message needs a link planted under a feature directory, which no ductus artifact is authored as. Fixing it (flatten `shown` and the echoed values) is cheap if the owner prefers consistency with `BE-INPUT-011`'s use elsewhere in this file. (decided by the rule)
- security — a path read from committed config ([constitutions.*], [services]) gets no canonicalization or containment, which BE-INPUT-004 counts as user input — `runtime/src/primitives/mod.rs` — **waived**: A deliberate, owner-decided exemption stated in the code (AC29, `validate_no_traversal`'s 'The config-sourced path boundary') and in 022's plan §Path arguments ('a path a project's committed config names is the converse'): a sibling checkout such as `../governance` is the layout the manual prescribes, and the runtime is a local process whose operator wrote the config. The offending reads are in `resolve_constitutions::classify` and `resolve_references::classify`, other parts' files; mod.rs only holds the helper and the statement. No `departure` entry records the waiver of the rule, so the host may want one. (decided by the rule)
- `framework/constitution.md` §runtime-host-integration and spec 022 AC2 call every tool a bare `<verb>-<noun>` name, but `dashboard` (an MCP tool and primitive) is a single noun; the convention is stated as universal. — `specs/022-deterministic-runtime/spec.md` — `specs/022-deterministic-runtime/spec.md` — **waived**: The substance (a bare name that each host prefixes) holds for all 77 tools; `dashboard` is shipped and renaming it is a breaking change out of proportion. It is the pipeline's own machinery, so waived per AGENTS.md. (decided by the rule)
- behavior — a root not created yet and listed after a root that holds it, or a dangling link inside a root, is accepted as inside the outer root — `runtime/src/primitives/mod.rs` — **waived**: each needs a staging root that does not exist or a link planted in one, which /ductus's own arguments never produce, and a path accepted that way is still contained by its root; the comment and plan now say exactly what is refused
- bug — parse_feature_dir reads a name holding a "." as branch-scoped, so 042-support-node-1.5 is dropped and 043-oauth2.1-support misread — `runtime/src/primitives/mod.rs` — **deferred** to `specs/051-branch-scoped-spec-numbering/tasks.md` task 40
- bug — analysis.md's three waivers of borderline grounding advisories give one reason ('states its population, its date and that it is an estimate'), which plan.md supports for none of the three completely: the 3.4% figure states population (8,591 calls in 201 transcripts) and that it is an estimate but no measurement date, the job-timeout figures state 2026-10-21 and their 15-recent-runs population but no estimate marker beyond 'a query not restated here', and generators.yml's 3.1 minutes states date and population but no estimate status; the review's own phrase 'for any of the three' overstates it, since each lacks one attribute, none all three — `specs/022-deterministic-runtime/analysis.md` — **waived**: /ductus:analyze rewrites the record and judges each waiver again; 022 is in progress now and owes that analysis before done (decided by the rule)
- bug — parse_atx_heading strips every trailing # from a heading, so "### 3. Port to C#" reads as "3. Port to C" — `runtime/src/primitives/mod.rs` — **waived**: no heading in this repository ends in an unspaced `#`, and `append_task.rs` `pending_task_matching` and its test `dedup_title_matches_a_title_ending_in_a_hash` rely on the trim; adopting CommonMark's closing-sequence rule is a requirement change across both, not a chore (decided by the rule)
- bug: a writeCode delete of a link inside the boundary is judged by where the link points, so deleting a runtime/ link into framework/ is refused — `runtime/src/schema/extensions.rs` — `runtime/src/schema/extensions.rs` — **waived**: it errs safe: the boundary refuses an edit it could admit and never admits one it should refuse, and this repository tracks no symlinks
- compat — on Linux an MCP server whose TMPDIR differs from the /ductus shell's refuses the shell's {tempdir} — `runtime/src/primitives/mod.rs` — **waived**: the refusal names the path and the directories it was held to, and on the host measured the two environments agree
- convention — about thirty descriptions repeat the same past-the-read-size sentence (form is file, lists-file names the JSON file under .ductus/results/ holding the moved lists whole) and ten repeat the changed-since-read sentence in near-identical wording; the copies already differ (DASHBOARD's variant above), and a macro or shared fragment would hold one. — `runtime/src/schema/descriptions.rs:26` — `runtime/src/schema/descriptions.rs` — **waived**: each description is the one text an MCP host and the --help output show for its primitive (the file's own header), so it must stand alone; a concat-style fragment would change how every constant is built and none of the copies is wrong except the one named above (decided by the rule)
- convention — the tests build the Affected Files table three times (plan_listing, two_specs's plan closure, owned_before_the_window's plan closure) and a merge commit four times. — `runtime/src/primitives/compute_review_scope.rs` — **waived**: a test-only refactor across 079's, 081's, 083's and 084's tests that adds no behavior (decided by the rule)
- convention — the Exec arguments paragraph sits between the inbound messages' JSON-shape sentence and the gate-response paragraph that continues the same topic — `specs/022-deterministic-runtime/data-model.md:124` — `specs/022-deterministic-runtime/data-model.md` — **waived**: the move would change no claim, rule or behavior, which the Observations rules in framework/reference/review.md say is no observation (decided by the rule)
- convention — the `CHECK_STEP_REFERENCES` description omits that a command source or reference that is, or runs through, a symbolic link leaving the project is a skip, and that the subject includes two bootstrap files — `runtime/src/schema/descriptions.rs` — `runtime/src/schema/descriptions.rs` — **waived**: no loaded rule requires a description to carry them and the code is correct; its exit clause, which was wrong, is fixed (decided by the rule)
- convention: `Walker::new` defaults `command_file` to `framework/commands/{command}.md` for callers that never call `with_command_file` — `runtime/src/interpreter/mod.rs` — **waived**: The only caller whose envelopes a host reads is `run_exec`, and it always sets the real file. The doc comment on `with_command_file` states the default as a default ('the first place `ductus exec` looks'), not as the file read. Making the argument required would change the `Walker::new` signature at about 40 call sites for no host-visible effect. (decided by the rule)
- convention: three hand-rolled string-list extractions from a context key (`write_boundary`, the `derive-boundary` union in `merge_primitive_result`, `note_restored_lists`) beside the private `payload::string_array` — `runtime/src/interpreter/mod.rs` — **waived**: Reuse pass, with no loaded rule behind it. Each site is a three-line `get/as_array/filter_map(as_str)` chain and the shared helper is private to `payload.rs`, so sharing it widens a module boundary for no behaviour change. (decided by the rule)
- convention — `summary()` cuts a description at its first ". " or ": ", so `ductus --help` lists a 1,400-character line for `prune-tasks` (its first sentence runs to the parenthetical-laden end of the `next-task:` clause), 561 for `append-task`, 430 for `check-artifact-size`, 397 for `invalidate-review` and 381 for `prune-project`, beside the two instances the stored decision names; display only, the MCP tool and `<primitive> --help` carry the full text — `runtime/src/schema/descriptions.rs` — **waived**: Display only; the full text is what the MCP tool and `<primitive> --help` carry. The cut is the module's documented first-sentence-or-colon rule, and the old COMPUTE_REVIEW_SCOPE was cut the same way (after `ended`, inside an open parenthesis). The pipeline's own machinery, per AGENTS.md. (decided by the rule)
- convention — targeted_scenario_questions in payload.rs and derive_analyze_seeds in interpreter/mod.rs keep their own feature lookup beside targeted_feature. — `runtime/src/interpreter/payload.rs` — **waived**: each needs the refusal itself, which targeted_feature's Option discards: the first maps it to its own error codes and the second propagates a config error (decided by the rule)
- convention: the error code `config-unreadable` is a literal in `project_namespace`, `payload.rs` and `main.rs`, not one constant — `runtime/src/interpreter/mod.rs` — **waived**: the runtime's error codes are open machine-readable strings written inline where each is raised, as the stored decision on the exec walker's `error` envelope codes records; `config-unreadable` was already spelled in `payload.rs` and `main.rs` before task 67, and naming one code alone would split the set (decided by the rule)
- convention: the `error` codes `unknown-primitive`, `primitive-args-mismatch` and `invalid-edit` are raised inline in `take_dispatched` and `validate_llm_response` and listed in no data model or scenario — `runtime/src/interpreter/mod.rs` — **waived**: The data model gives `code` as an open machine-readable string ('e.g. parse-error') and no criterion asks for a closed list of codes, so listing them is a new requirement, not a chore. `unknown-primitive` is unreachable from a parsed command file, since the parser rejects unrecognized primitive names and `dispatch_handles_every_registry_primitive` pins the dispatch arms. (decided by the rule)
- convention: the test `the_review_walk_judges_every_criterion_and_writes_its_tick` builds the same procedure and context as the helper `criteria_walk` in a local closure — `runtime/src/interpreter/mod.rs` — **waived**: Test-only duplication of about 40 lines with no behaviour or claim at stake, and no loaded rule requires one helper; the first test also reads the stream (`verifyCriteria` request) that `criteria_walk` discards, so a merge needs the helper to return it. (decided by the rule)
- convention — two resolvers answer 'which file is the spec': resolve_spec_path in payload.rs (askClarifyQuestion, routeFold, verifyCriteria, and now a fold's writeSpecBody) and spec_file in interpreter/mod.rs (assessSpecQuality). — `runtime/src/interpreter/payload.rs` — **waived**: The walker context carries a `feature` and a `path` that name the same spec in every walk (target and read-spec set both), so the two resolvers return the same file; unifying them would change assessSpecQuality's precedence and needs its own scenario, not a chore. (decided by the rule)
- defect — resolve_symlinks_within recurses per component of a missing path — `runtime/src/primitives/mod.rs` — **waived**: pre-existing in task 4's writeCode resolution, and this run took the staging check off that resolver; the caller is the agent that spawned the runtime, so a crash ends its own session and crosses no trust boundary (AGENTS.md's backend-rule entry)
- design — load_scope_files drops an in-project file it cannot read from scope-files without naming it in unexaminable. — `runtime/src/interpreter/payload.rs` — **waived**: the data model documents that an unreadable path is skipped; naming it is a design choice with its own request field and test, not a defect of this window (decided by the rule)
- edge — a macOS root spelled through more than PATH_MAX bytes of links to . is accepted — `runtime/src/primitives/mod.rs` — **waived**: the OS cannot open such a path either, so nothing is reached through it
- other — Instructions step 5 and 6 call merge-managed-block, whose description now says a changed-since-read refusal is cured by running it again, while the State A rule (line 340) says a primitive refusal halts the run and never falls back; a changed-since-read error names the file, so by line 340's own test it halts the run rather than re-running the one step. No window commit of this file introduced the tension (the guard is 022 task 38) — `framework/bootstrap/ductus.md:340` — `framework/bootstrap/ductus.md` — **waived**: Halting names the file and leaves the run restartable; /ductus is idempotent, so the operator's re-run is the description's run it again one level up, and nothing proceeds on unwritten state. (decided by the rule)
- other — MARK_CRITERION, SET_STATUS (and MARK_TASK) say the call is refused with changed-since-read when the file changed between the read and the write, but a flip or status change that changes nothing writes nothing (mark_criterion.rs and set_status.rs guard the write with previous != checked and to != from), so such a call succeeds whatever another writer did; only MARK_TASK states the no-op writes nothing. — `runtime/src/schema/descriptions.rs:70` — `runtime/src/schema/descriptions.rs` — **waived**: a call that writes nothing has no write for the clause to refuse and leaves no lost update, since the file already holds the requested state when read; the clause is stated for the calls that write (decided by the rule)
- other — `a_brace_that_opens_no_known_token_is_kept` passes against the old function, a scanner guard rather than the fix's proof, and neither the no-closing-brace path nor a multi-line `test result:` sum has a case — `runtime/src/primitives/apply_manifest.rs` — `runtime/src/primitives/apply_manifest.rs` — **waived**: the fix's proof is `a_value_naming_a_placeholder_is_not_substituted_again`, shown failing on the old function; the guard is named as one in e5dfe1fb, and cargo prints one summary line under each of the harness's three invocations, so a multi-line sum is not reachable (decided by the rule)
- other — blob_text returns None both for an absent path and for a non-UTF-8 blob — `runtime/src/primitives/mod.rs` — **waived**: reachable only through a markdown file committed in a non-UTF-8 encoding, which no project here holds; the doc states the collapse (decided by the rule)
- other — `emit_exec_parse_error` repeats `emit_exec_error`'s envelope-and-warn body — `runtime/src/main.rs` — `runtime/src/main.rs` — **waived**: a refactor of 022's exec error path that adds no behavior (decided by the rule)
- other — `every_json_flag_help_states_its_arguments_shape` in `runtime/src/main.rs` compares field names only, and `scripts/mutation/json-flag-help-022.py` has no mutant for type labels or three developer-note regex arms — `runtime/src/main.rs` — `runtime/src/main.rs` — **waived**: QUAL-TEST-001's Not flagged clause covers a test whose mutation list records how it was shown to fail, as M1 to M4 do for the named behaviors; mutants for the type labels are hardening no criterion asks for. (decided by the rule)
- other — `every_mcp_argument_has_a_cli_form` in `runtime/src/main.rs` starts an in-memory MCP server to read schemas that `tool_input_schemas` now returns directly — `runtime/src/main.rs` — `runtime/src/main.rs` — **waived**: The test proves the served tools/list response, which tool_input_schemas does not build (no reject_unknown_fields or flag_always_loaded), so replacing it would change which surface the test proves. (decided by the rule)
- other — load_current_task falls back to the first task when none is incomplete and no task-number is seeded. — `runtime/src/interpreter/payload.rs` — **waived**: read from code only and not driven: whether `ductus exec implement` reaches step 5 with every box checked is the walker's own order, which no run here exercised (decided by the rule)
- other — output_within kills only the direct child on timeout, so an npx grandchild outlives a timed-out lint — `runtime/src/primitives/mod.rs` — **waived**: it needs a hung linter under the npx fallback, and the primitive still returns, so no run hangs (decided by the rule)
- other — a stdout reader that has gone is a quiet exit 141 for every result written through write_stdout_line, but ductus exec (protocol envelopes written by the interpreter and emit_exec_error) and gate-confirm still report it as exit 1 or 74 with a stderr message. Driven on a fixture: resolve-session exits 141 with empty stderr; exec of an unknown command exits 1 and prints 'failed to emit error envelope: Broken pipe'. No panic in either, and the scenario a-closed-stdout-is-a-quiet-exit scopes the fix to the result emitters in main.rs. — `runtime/src/main.rs:733-748` — `runtime/src/main.rs` — **waived**: the scenario's Context names the result emitters in main.rs as the sites and its test covers three of them; exec's stdout is the walk's protocol channel, where a closed reader ends the walk with an error status distinct from a panic, which the scenario's second behavior requires, and nothing is written twice (decided by the rule)
- other — fold.md steps 7 to 11 and the resumption table restate rewrite-spec-links, create-scenario and retire-feature behavior the primitives' descriptions already carry. — `framework/commands/fold.md` — **waived**: an observation about the pipeline's own command text made while reviewing framework work; the restated claims were checked against the compiled descriptions and hold, and no contract of 022 is broken (decided by the rule)
- other — load_scope_files and load_rule_files skip a path that is missing or not UTF-8 text, so performReview's scope-files can hold fewer files than the scope with nothing on the request naming the omission (an outside-project path is now named in unexaminable). — `runtime/src/interpreter/payload.rs` — **waived**: the omission is the documented posture of the builder ('the pass reviews what it can read') and review-runtime-acceleration states the request carries the in-scope files; the walker context's scope and selected lists travel in the legacy tail (or the lists file past the bound), so the host can compare them with scope-files, and compute-review-scope sets deleted files apart before the request is built (decided by the rule)
- other — reapply_source_mode returns true both when it chmodded and when it left a symbolic-link destination alone, so a link destination whose mode was never re-applied is not named in modes-kept while its entry reads unchanged; the doc comment states the link is deliberately left alone because the bytes compared were its target's. — `runtime/src/primitives/apply_manifest.rs:484-509` — `runtime/src/primitives/apply_manifest.rs` — **waived**: The doc comment and the test an_unchanged_destination_that_is_a_link_is_not_chmodded_through state it as the design: the mode is a property of the file the link names, which the destination check did not judge. (decided by the rule)
- other — released changelog entries in the last third misstate what their release shipped: 0.46.0 lists write-analysis under Added though 0.44.0 introduced it; 0.42.0 says 71 tools to 69 (runtime-tools.txt held 54 at ductus-v0.41.0 and 53 at v0.42.0); 0.3.0 says 14 to 17 tools (gvrn-v0.3.0 holds 21, gvrn-v0.2.1 18); 0.23.0 calls itself comment-only though its diff rewrites config_path in runtime/src/schema/paths.rs; 0.29.10 cites specs/022-deterministic-runtime/scenarios/review-scope-union.md, moved to spec 066 in d852b627; 0.19.0 says 'unreleased' and 'in progress' about work that tag gvrn-v0.19.0 shipped — `runtime/CHANGELOG.md` — **waived**: a released section is what that release published, and AGENTS.md keeps published release notes as written; the entries are history and change no behavior (decided by the rule)
- other — routeFold's load_fold_source_scenarios gives a scenario whose section frontmatter cannot be read an empty section (read_scenario_section ... unwrap_or_default). — `runtime/src/interpreter/payload.rs` — **waived**: the scenario is still listed by slug, so the fold's host sees it exists, and the section is context the route decision does not key on (the scenario crosses over unchanged, as the builder's doc states); unreadable-scenario-is-reported governs the open-question collector, which this reader is not (decided by the rule)
- other — run.py's run_one zips as_list(old) with as_list(new), so a list whose old and new differ in length silently drops the surplus replacements, and --check validates anchors only, never that the lengths agree; all 2752 mutations in scripts/mutation/*.py currently agree (probed by AST), as do their paths (none absolute or containing ..) — `scripts/mutation/run.py` — **waived**: a filter naming no test now errors at a run through `verdict_of`, and the lists are the repository's own, none holding an absolute or `..` path (decided by the rule)
- other — the 21 --{name}-json flags are each hydrated by one hydrate_field call in main.rs (checked: 21 flags in schema/primitives.rs, 21 calls, every flag paired with its own field), but only process-waivers' fired-json and write-review's fix-rounds-json are driven by a test; every_mcp_argument_has_a_cli_form checks that a flag exists, not that main.rs reads it, so dropping a hydrate_field call for any of the other 19 passes the suite and silently sends an empty list. The commit message records one mutation proof only. — `runtime/src/main.rs:1719-1814` — `runtime/src/main.rs` — **waived**: scenario every-mcp-argument-has-a-cli-form requires one test that every MCP argument has a CLI form, which every_mcp_argument_has_a_cli_form meets, and the hydration test the commit adds proves its behavior for two flags; the other pairings were read and are correct today, and no loaded rule's Statement is violated by the gap (decided by the rule)
- other — the CLI flag hydration is a table of 21 hydrate_field calls and tests prove only the shared helper and two primitives, so a call dropped or pointed at the wrong argument (applied against expired waivers, say) fails no test; every_mcp_argument_has_a_cli_form pins clap presence only — `runtime/src/main.rs:339` — `runtime/src/main.rs` — **waived**: d3192610 records the hydration helper proved red with its assignment removed, and each of the 21 calls pairs a flag with its same-named field, so a swap shows in review as a name mismatch (decided by the rule)
- other — the REWRITE_SPEC_LINKS description in descriptions.rs states every behavior a listed commit changed except the project-root prefixes (a leading ./ or / in a root markdown file, ./ in the hook, ../ or / in system.md, kept as written) that 38fc39f6 and 54715126 added; it says only spec-root paths named in the referrers. Every claim it does make was checked against the code and holds, including the five lists, counts and refused semantics; the parenthetical that a spec root that is itself a link is followed holds only inside the project, where a root resolving outside is refused as an invalid path (driven on a fixture) — `runtime/src/schema/descriptions.rs:94` — `runtime/src/schema/descriptions.rs` — **waived**: an omission, not a false claim: the prefix forms are spec-root paths the description already names, 067's data model states the boundary, and the outside-the-project refusal is the primitive's documented InvalidPath error (decided by the rule)
- other — the `DERIVE_DEPENDENCIES` and `DERIVE_REFERENCES` descriptions say a zero `updated-count` means examined-and-clean when `unwritable-count` and `refused-count` are also zero, and those two are absent at zero — `runtime/src/schema/descriptions.rs` — `runtime/src/schema/descriptions.rs` — **waived**: the same descriptions say absent at zero earlier, so a reader resolves it, and no check is made to pass that should not (decided by the rule)
- other — the bootstrap's curl downloads write to an unquoted -o {tempdir}/... operand; a TMPDIR containing a space would split it, though mktemp -d -t directories on macOS and Linux carry none — `framework/bootstrap/ductus.md:410` — `framework/bootstrap/ductus.md` — **waived**: Observation about the pipeline's own machinery; the URLs are quoted, the tempdir is a fresh mktemp directory the step creates, and the runtime path does not use these commands. (decided by the rule)
- other — the command-file lookup ladder is built twice, by exec_candidates in runtime/src/main.rs and locate_command_file in payload.rs; both take installed candidates from Host::command_file_candidates. — `runtime/src/interpreter/payload.rs` — **waived**: Both take their installed candidates from Host::command_file_candidates, so the layout set lives in one place; merging the two ladders is a refactor of two callsites, not a chore. (decided by the rule)
- other — the two CLI json-flag tests drive 2 of the 14 hydration arms task 24 added (fired-json and fix-rounds-json), so deleting or mis-wiring another arm leaves both green while the flag is ignored; the commit records a mutant for each test, not for each arm — `runtime/src/main.rs:1774` — `runtime/src/main.rs` — **waived**: each omitted arm is one hydrate_field call whose flag and field names were read pairwise here and agree, and the commit records how each test was shown to fail (decided by the rule)
- other: 61ec6512's message counts eleven mutations for twelve new check sites — `runtime/src/primitives/mod.rs` — `runtime/src/primitives/mod.rs` — **waived**: commit history; the review record states what was mutated
- other — the `form` / `lists-file` / `*-count` field group and its near-identical doc text repeat across the result types of this half (29 `lists-file` fields and 29 `form: ListsForm` fields in lines 1-6079). — `runtime/src/schema/primitives.rs` — **waived**: Reuse observation on the pipeline's own machinery with no loaded rule; the bounded-list shapes sit under flattened halves that must share no key (the tests `prune_tasks_unexamined_keys_survive_a_round_trip_in_each_shape` and `check_artifact_size_round_trip_in_the_file_form` pin that), so a shared embedded struct would change the wire shape or the round trips; a refactor is its own change. (decided by the rule)
- other — `parse_entry_removal` repeats `parse_plan_removal`'s split-on-first-colon grammar for the CLI `--remove <digest>:<...>` form, and only the latter has a test (`a_cli_removal_splits_at_the_first_colon`), so `prune-project`'s `--remove` form is pinned by no test. — `runtime/src/schema/primitives.rs` — **waived**: the two parse different forms, a CLI flag value and a list entry, so sharing them is a refactor, and a test of the CLI `--remove` form is new coverage, not a chore (decided by the rule)
- other — write_new_atomic repeats write_atomic_bytes's create-parent, tempfile, write, sync_all sequence — `runtime/src/primitives/mod.rs` — **waived**: Pre-existing since task 33, no behavioural divergence found, and a shared helper would put a change inside the atomic-write core both guarantees (AC13, BE-RACE-003) rest on for a saving of about fifteen lines. (decided by the rule)
- other — the stored decision key naming analysis.md's artifact-size figures states the findings 'now measure 131,196 and 75,236', but analysis.md's plan.md advisory reads 131970 bytes (plan.md at its analyzed commit 57f3b641 is 131970 bytes by git show | wc -c; data-model.md 75236 matches), so 131,196 matches no measurement — `specs/022-deterministic-runtime/analysis.md` — **waived**: a stored decision's key is a stable identifier: record.py keys each measured artifact-size finding to its stored decision through decision-key and regenerates analysis.md, so the key's figure is the measurement at the decision, not a claim about the file now, and analysis.md is never hand-edited (decided by the rule)
- other — canonicalize-and-contain logic exists in both payload.rs (classify_contained, read_repo_file) and primitives/mod.rs (contained_path); the two differ on purpose (skip vs refuse). — `runtime/src/interpreter/payload.rs` — **waived**: the two differ on purpose: the payload readers skip a missing or outside path and give None for a non-UTF-8 name, where the check refuses with an error and judges a missing path, so one helper would carry both behaviors
- other: framework-checks step (m) tests the pins check on fixtures only, so a pull request adding a tag-pinned uses: merges green until the weekly run reports it — `.github/workflows/framework-checks.yml` — `.github/workflows/framework-checks.yml` — **waived**: The owner chose the weekly currency check as the pins' update process (022 task 3, option c); a per-pull-request pin lint is not part of it and would be its own decision.
- other: runs-on: ubuntu-latest is mutable and now supplies framework-checks' Node too — `.github/workflows/framework-checks.yml` — `.github/workflows/framework-checks.yml` — **waived**: The owner chose the runner image's Node (022 task 3, option a), and a GitHub-hosted image has no immutable reference to pin.
- other: spec.md's 'Subprocess interpreter' bullets now carry `request-id` on the four request and response messages, but its `complete` and `error` bullets still omit `runtime-version` (and `error`'s `location`), which `ProtocolMessage` always emits — `specs/022-deterministic-runtime/spec.md` — `specs/022-deterministic-runtime/spec.md` — **waived**: Outbound fields are ones a host reads and does not have to send, and a host that ignores them still works, unlike the `request-id` an inbound message must carry. The data model is the protocol's documentation and gives all of them. (decided by the rule)
- other: `derive_analyze_seeds` binds no `paths` for a feature `validate_feature_argument` refuses, instead of raising; `read-spec` raises it at the walk's first step — `runtime/src/interpreter/mod.rs` — **waived**: it opens nothing, and the walk's first step, read-spec on the same feature, raises the InvalidPath before any step reads paths
- other — the error for an outward link prints the absolute path the link resolves to — `runtime/src/primitives/mod.rs` — **waived**: the runtime answers the operator's own agent over stdio, so no caller sits across a trust boundary, and the resolved path is what the operator needs to find the link
- other: `every_feature_argument_site_refuses_an_outward_feature_link` pins its table by `assert_eq!(cases.len(), 43)`, which cannot catch a call site missing from the table — `runtime/src/interpreter/mod.rs` — **waived**: it pins the table against an accidental deletion; completeness against the call sites is the count the scenario records, and keying the table to the registry would need each primitive's arguments, which the registry does not hold
- other — the predicate "symlink_metadata answers NotFound or NotADirectory" stands in three places — `runtime/src/primitives/mod.rs` — **waived**: Reuse, advisory. Sharing `is_missing` (as `pub(crate)`) is not mechanical here: `scripts/mutation/review-scope-cells-and-deletions.py` M4 and M10 quote `deleted_paths`' literal text and would need rewriting, and `rewrite_spec_links` returns an `Io` error for any other kind inside the same match. Three small copies of a two-kind predicate carry no divergence today. (decided by the rule)
- other — validate_in_staging repeats resolve_contained_dir's absolute-under-base shape — `runtime/src/primitives/mod.rs` — **waived**: the two contracts differ: enforce-manifest accepts a relative path and judges an absolute one against the project root as spelled, while a staging path must be absolute and may be spelled canonically, so one helper would change one of them
- other: validate_write_code_resolution takes its resolver as a closure with one caller — `runtime/src/schema/extensions.rs` — `runtime/src/schema/extensions.rs` — **waived**: the closure keeps filesystem access out of the schema module, which otherwise holds shapes and their checks
- perf — a performReview or writeCode request is serialized and measured twice per build (typed_with_legacy_context then fits, then bound_lists' fits), each measure re-reading the config. — `runtime/src/interpreter/payload.rs` — **waived**: one request per host round trip, each measured twice at the size of the request itself, against a model call that takes seconds (decided by the rule)
- perf — apply-manifest reads each update or create source twice (the placeholder pre-pass, then the walk or the host-destination check) when the substitutions map is non-empty — `runtime/src/primitives/apply_manifest.rs:158-162` — `runtime/src/primitives/apply_manifest.rs` — **waived**: the an-unsubstituted-placeholder-is-not-a-clean-run scenario states the cost (one extra read per entry, a pre-write pass over every entry) and the owner chose it on 2026-11-12; sources are small local files (decided by the rule)
- perf — build_perform_review_request runs load_scope_files and load_rule_files in each of the five passes, reading the scope and all rule files five times per review. — `runtime/src/interpreter/payload.rs` — **waived**: local file reads once per human-timescale review pass, against an LLM call that dominates; the performance-backend rules are design-time commitments for a deployed service and do not fire against a local stdio runtime (decided by the rule)
- perf — each assessSpecQuality request reads the spec once and runs the read-size check twice (fits in build_assess_spec_quality_request, then bound_lists), each reading the config. — `runtime/src/interpreter/payload.rs` — **waived**: each parse is a sub-millisecond read of one small file and the walk is bounded at 192 requests, each of which waits on a host round trip that costs seconds (decided by the rule)
- perf — framework/bootstrap/ductus.md is 170,516 bytes read into context on every /ductus invocation (line 902 says so), and the Permission Setup paragraph at line 163 alone is about 4.6K characters restating plan section Agent reach (the xargs disclosure, the curl and tar rule, the pointer-link prompt); the commits in this window grew that paragraph while removing three hosts' text elsewhere — `framework/bootstrap/ductus.md:163` — `framework/bootstrap/ductus.md` — **waived**: Plan section Agent reach places each disclosure in this section, so the paragraph is required content; the archive half already moves nine sections out of the file (spec 056) and the line-163 restatement is the disclosure a gate reads. (decided by the rule)
- perf: `dispatch_primitive` clones the whole walker context into `bindings` on every dispatch and `handle_primitive` clones it again under its tally/gate/transition/lint condition (the `Walker::run` step-list clone this decision also names is gone: `run` binds `let procedure = self.procedure`) — `runtime/src/interpreter/mod.rs` — **waived**: Efficiency pass, no loaded rule file. The copies are per step of one local walk (about 20 to 30 steps), the context holds only what bounded results restore, and the cost is milliseconds against the host's model turns (AC8 names the extension points as what the wall clock is made of). Removing them changes borrow structure with no behaviour change. (decided by the rule)
- perf — compute runs diff_since twice (base to working tree in compute, HEAD to working tree in window_and_uncommitted), each walking untracked directories, and Attributor::new is built in attribute_window and again in held_elsewhere; the code is unchanged and no measurement shows it matters. — `runtime/src/primitives/compute_review_scope.rs` — **waived**: Bounded by project size and dwarfed by the history walk last_review_commit and attribute_window already do; no measurement shows the second diff matters, and held_elsewhere returns before building its Attributor when no uncommitted path is a candidate. (decided by the rule)
- perf — validate_glob_contained walks the whole project for a glob with an empty literal prefix or a path naming the project root — `runtime/src/primitives/mod.rs` — **waived**: no shipped caller passes one, and the walk errs toward refusal, naming the link it met
- perf — a link inside a feature directory to an ancestor makes every call on that feature walk the whole project — `runtime/src/primitives/mod.rs` — **waived**: only a feature directory holding a link to an ancestor reaches it, no ductus artifact is authored as a link (067's sibling-symlink-trust-boundary), the visited set walks each directory once, and following inside links is what keeps a read through two links from passing unseen
- perf: `project_namespace` (from `stop_before_any_step` and the clarify stop branch) calls `Host::load` again although `run_exec` loaded it — `runtime/src/interpreter/mod.rs` — **waived**: one small read of the config and session files on a walk that ends there, which the plan's Cost bullet states; the walker's own load also serves a library `Walker` caller and a config changed after `run_exec` read it, which a namespace passed in would not (decided by the rule)
- perf — each request builder serializes its whole payload twice (fits in the builder, then bound_lists) and typed_with_legacy_context clones every file body through serde_json::to_value; a fold's writeSpecBody additionally clones the upstream body into target-content. — `runtime/src/interpreter/payload.rs` — **waived**: Cost is bounded by one spec (tens of KB) times the loaded rules (a few hundred), a few tens of MB of in-memory serialization per analyze walk, which is small against the LLM round trips each request waits on; caching the measured size would add state across two functions for no measurable gain. (decided by the rule)
- perf — the `ReviewGateBlock` variant doc comments carry incident narrative and dates that specs 047 and 066 already hold, and inflate the advertised `check-review-gate` output schema (the `///` lines of the enum now measure 9,791 bytes, up from the 8,210 the decision recorded). — `runtime/src/schema/primitives.rs` — **waived**: Observation about the pipeline's own machinery, made while reviewing framework work (AGENTS.md); no loaded rule governs doc-comment length, the schema is fetched lazily per tool, and the claims are accurate. Trimming is a design choice with its own spec, not a defect of the window. (decided by the rule)
- reuse — 'read spec.md from disk, take its frontmatter status' is spelled in is_done, transition_is_uncommitted and held_elsewhere's plan-reading loop, and resolve_feature.rs holds a private read_status of the same shape. — `runtime/src/primitives/compute_review_scope.rs` — **waived**: the three reads agree today, read in place by the passes; folding them into one helper refactors 084's primitive, which is not a chore (decided by the rule)
- scope — the staging check accepts any existing subdirectory of a shared /tmp — `runtime/src/primitives/mod.rs` — **waived**: the owner's answer (a) bounds staging writes to the system temp directory, which this does, and /ductus passes a directory mktemp has just made
- tests — a darwin_user_temp_dir that followed TMPDIR would still pass the macOS unit test where it runs — `runtime/src/primitives/mod.rs` — **waived**: the integration test, which runs the binary with TMPDIR pointed outside the per-user directory, fails under that mutation
- tests — no test pins that a staging path is matched by text before it is resolved — `runtime/src/primitives/mod.rs` — **waived**: on Unix the order changes only one message, and on Windows its effect is a network contact that does not happen, which a test could observe only by contacting a host
- tests — no test pins that staging_roots calls staging_roots_for — `runtime/src/primitives/mod.rs` — **waived**: a one-line delegation read once per process, which no test can re-run with another TMPDIR in-process; the macOS integration test drives the real roots end to end through the binary
- tests — the doc says a directory standing where a record belongs is an error, but only the dangling link is pinned — `runtime/src/primitives/mod.rs` — **waived**: The dangling-link assertions kill a revert of `is_missing` in both functions, and a directory takes the same non-missing branch (`symlink_metadata` succeeds, `read_to_string` errors), so a second test would add no separating input. (decided by the rule)
- stale claim — AC6 says the three not-yet-rewritten commands pass 'under the legacy prose-walk path', but clarify, review and groom now parse as Procedures (rc 0); runtime/legacy-prose-commands.txt header still names them as TRANSITIONAL follow-ons — `specs/022-deterministic-runtime/spec.md` — **fixed** (decided by the rule)
- AC17 was written for an optional runtime; commands now detect the absent MCP server and stop with a restart or re-run /ductus message (the constitution's host-integration rule). Judged not an install nag, but the criterion's wording no longer states what is checked — `specs/022-deterministic-runtime/spec.md` — **waived**: AC17 still states a property the commands keep: none prints an install nag, and the stop the host-integration rule gives when the MCP server is absent is a halt naming the fix, not a nag; AC16's note records that the runtime became required (decided by the rule)
- other — stops.rs's module header lists the domain stops it holds (implement, clarify, plan/specify/log bindings) but not fold_skip, the /fold writeSpecBody skip added by task 75, so the header no longer says what the module holds. — `runtime/src/interpreter/stops.rs` — **fixed** (decided by the rule)
- other — under `ductus exec fold` nothing writes the body edit: the walker forwards step 6's writeSpecBody response into the context and dispatches no write (steps 7 to 13 are the host's), and fold.md step 6 says only that the host 'returns the section's new body', not that the host writes it into the upstream spec, while step 9 reads 'once steps 6 to 8 have written' and step 12 retires the only copy. — `framework/commands/fold.md` — **waived**: under ductus exec the walker writes no writeSpecBody response for /plan or /specify either, forwarding each through the context for the host, and since task 75 it dispatches nothing at fold.md steps 7 to 13, so no exec walk retires the directory; the markdown host writes the section at step 6 as that step says (decided by the rule)
- bug — `ReviewFinding.confidence` is a free `String` (default empty) with no closed-set binding: write_review.rs buckets with `eq_ignore_ascii_case("low")`, so any other value (a typo, "Low ", "medium") is filed as high confidence and counts toward blocking; the schema advertises no `high`/`low` set, unlike `severity`, which scenario `severity-is-a-closed-set-not-a-string` binds as an enum. — `runtime/src/schema/primitives.rs` — **waived**: it fails closed: write-review counts any value but low as high, so a mistyped confidence can only over-block, never hide a finding; making confidence a closed set changes the MCP schema, which is no chore (decided by the rule)
- other — doc comments on `ReadSpecArgs.feature`, `ReadTasksArgs.feature` and `DashboardSpec` (`has-plan`, `has-tasks`, `has-data-model`, `scenarios-count`) name the literal `specs/` directory, although the spec root is configurable (`[paths] specs-root`) and sibling args (`LabelCriteriaArgs.feature`, `PruneTasksArgs.feature`) say "the spec root"; these doc comments render into the MCP/`--help` schema, so a project with a renamed root is told a wrong path. — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- other — `FiredFinding` and `FiredViolation` repeat the same rule/file/site/line-range field group with the same docs; `FiredViolation` only adds `decision-key`, so `process-waivers` and `process-decisions` could share one embedded or base type. — `runtime/src/schema/primitives.rs` — **waived**: a refactor that changes no behavior: the two types are the arguments of two primitives, process-waivers and process-decisions, and FiredViolation adds decision-key; sharing a base type would couple their schemas (decided by the rule)
- other — closed value sets are carried as bare `String`s that the runtime refuses or fixes elsewhere, so the advertised schema hides the legal values: `ManifestEntry.strategy`, `ManifestEntryResult.action`, `MergeManagedBlockArgs.marker_style`, `MergeManagedBlockResult.action`, `MergePermissionsResult.action`, `MergeStatusHookResult.action`, `ExtractArchiveArgs.format`, `SetStatusArgs.from`/`to`, `AnchorReference.kind`, `RuleContradiction.earlier`, `DepartureUnexamined.reason`, `RejudgedFile.reason`, `RuleVerdictsBlock.reason`; the values appear only in doc prose. — `runtime/src/schema/primitives.rs` — **waived**: the runtime refuses an unknown value for each of these where it reads it, and typing the sets as enums changes the advertised MCP schema across primitives, which is no chore (decided by the rule)
- other — the doc comment on `ValidationError` says it is raised by `validate_response` and `validate_write_code_boundary`, but `validate_write_code_resolution` also returns `ValidationError::OutOfBoundary` (the variant's own doc names it), so the enum's header is stale — `runtime/src/schema/extensions.rs` — **fixed** (decided by the rule)
- other (low confidence) — ENFORCE_MANIFEST says a pinned file is kept whatever `expected` says and reported as `pinned-kept`, but enforce_manifest::run tests `expected` first, so a file named in both lists is reported under `kept`; the bootstrap builds `expected` from every manifest destination and `pinned` from every `[pinned] files` entry, so a pinned file that is also a manifest destination (the ordinary pin) is reachable and lands in `kept`. The file is still kept, only the label differs. — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- other — the comment in the interpreter's response-validation match says `OutOfBoundary` is "Reachable only through validate_write_code_boundary; validate_response never produces it", but `validate_write_code_resolution` (called in the same function, a few lines below) also produces it; the first half is stale — `runtime/src/interpreter/mod.rs` — **fixed** (decided by the rule)
- perf — dashboard's load() runs measure_reopenings::counts and check_unreviewed_code::counts back to back, each walking the git history, so every dashboard, render-status and `hook status` call costs about 4.1 s here: measure-reopenings 1.35 s + check-unreviewed-code 2.79 s of 4.1 s — runtime/src/primitives/dashboard.rs fn load — `runtime/src/primitives/dashboard.rs` — **waived**: AC8 bounds a walk in seconds and no figure states a bound for the status view; the two history walks feed two lines the view prints on every run, Reopenings and Unreviewed code, which read different measures (decided by the rule)
- other — the claim that a substitution key holding a brace 'matches nothing' / is 'incapable of matching' is false for a key holding only `{`: apply_substitutions takes a token's inside as the text between a `{` and the NEXT `}`, which may itself contain `{` (text `{a{b}` has the inside `a{b`), so a key `a{b` could match; the rejection is harmless but the 'exact' justification (AC20, the scenario, the schema doc comment, the module doc) overstates it — runtime/src/primitives/apply_manifest.rs — `runtime/src/primitives/apply_manifest.rs` — **waived**: a placeholder is one framework/bootstrap/ductus.md Placeholder Substitution declares (KNOWN_PLACEHOLDERS), and none holds a brace, so a key holding one matches no placeholder a source holds: AC20's exactness holds against the declared set (decided by the rule)
- convention — apply_manifest.rs's module doc says keep-literals is 'used to keep {project} and {cli-config-dir} literal in a self-installed ductus.md', but the bootstrap's self-install passes an empty substitutions map (framework/bootstrap/ductus.md §Instructions step 9) and the scenario apply-manifest-substitution-contract's edge case says so; no manifest row the installer builds sets keep-literals — runtime/src/primitives/apply_manifest.rs module doc (the keep_literals_preserves_named_placeholders_for_that_entry_only test comment repeats it) — `runtime/src/primitives/apply_manifest.rs` — **fixed** (decided by the rule)
- other — the Unreleased AC15 entry and the 'Each commit is judged by its own tree's configuration' entry narrow what compute-review-scope and check-unreviewed-code report as code, yet carry no BREAKING mark, where 0.66.0 marks every comparable scope-narrowing entry (the 084 AC23 and 083 AC17-AC19 entries) BREAKING, so the release-time count of entries marked BREAKING will leave them out — `runtime/CHANGELOG.md` — **waived**: 081's plan section 'AC15 and AC16 are additive' classifies these entries additive by BE-COMPAT-001, a classification of 081's that marking them would re-decide; the Unreleased intro now states 083's attribution change as the breaking one, and this run marks 083's own entry BREAKING (decided by the rule)
- other — scripts/mutation/run.py's run_filter calls subprocess.run with no timeout, so a mutant that removes a loop's termination makes the filtered test hang and the harness wait forever, with that mutant applied until someone interrupts it (the finally restores on Ctrl-C or SIGTERM) — `scripts/mutation/run.py` — **waived**: no list holds a mutant that removes a loop's termination, and a run is started and watched by hand, where Ctrl-C or SIGTERM restores the file; a timeout needs a per-filter figure nothing states (decided by the rule)
- other — framework/bootstrap/ductus.md still carries a Windows store path (`~/.ductus/bin/ductus.exe --version` probes, the seed's `chmod +x ~/.ductus/bin/ductus.exe` and `~/.ductus/bin/ductus.exe --version` grants, the {store-path} row), though 048's AC25 says a Windows host halts at the triple table and never acquires into the store, so nothing can create that file; the pointer-side .exe forms stay reachable through Branch 1's [runtime] path — `framework/bootstrap/ductus.md` — **waived**: the store-side .exe forms are unreachable since 048's AC25 dropped Windows, and harmless, while the pointer-side forms stay live through [runtime] path; removing the store-side grants needs a retired-seed entry and a migration in 048's acquisition surface, which is no chore (decided by the rule)
- other — .ductus/docs/agents/developing-ductus.md is 49,998 bytes, 2 under the 50,000-byte read size, so the pre-commit hook refuses any commit that grows it; the next lesson added there must retire text — `.ductus/docs/agents/developing-ductus.md` — **waived**: a size near the limit is no defect: the pre-commit hook refuses a commit that grows the part past it, and the next addition cuts restatement as task 74's did (decided by the rule)
- bug — review-022-task-41.py M19 ('the rule load reads a malformed config as no feature') is an equivalent mutant: it SURVIVES at HEAD (run in a clone: 29 killed, 1 survived), so `run.py` exits 1 on the list with EXPECTED_SURVIVORS empty. `load_rules` calls `disabled_for_analysis(repo)?` first, whose `load_ductus_toml` and `resolve_rules_dir` (-> `Paths::load`) already halt on any config `feature_dir`'s own `Paths::load(repo)?` would reject, so the mutated `let Ok(paths) = ... else { return Ok(None) }` is unreachable. Equivalent since impl(025) task 11 (58770da5) put `disabled_for_analysis` at the top of `load_rules`. The list's own header says a mutation that no longer applies is removed. — `scripts/mutation/review-022-task-41.py` — **fixed** (decided by the rule)
- bug — scope-attribution.py M151 ('the list comes from the working tree') does not compile at HEAD, so `run.py` reports ERROR and exits 1 on the list (301 run: 300 killed, 0 survived, 1 errored). Its replacement names `feature_dir`, which is not in scope in `records_hand_on` since impl(079) tasks 42/43 (4ace1d51); the function takes `rel_dir` and `repo`. With `repo.join(rel_dir)` the mutant compiles and is KILLED by a_path_left_open_comes_from_head_and_is_named_as_owing_a_review (verified in a clone), so the test is sound and only the list is stale. `--check` cannot see this: it validates the anchor, not that the replacement compiles. — `scripts/mutation/scope-attribution.py` — **fixed** (decided by the rule)
- other — scope-attribution.py's docstring scopes the list to commit attribution, window and scope, fix rounds, diff-cross-spec and the dispositions rule, but at `b657386d` 8 of its 18 mutated files are outside that (decisions.rs 16, check_review_gate.rs 17, check_stuck.rs 19, process_decisions.rs 3, process_waivers.rs 2, read_tasks.rs 3, write_analysis.rs 2, check_artifacts.rs 3, prune_plan.rs 1): a reader looking for the gate's, the stored-decision or the open-task mutations is not pointed here. — `scripts/mutation/scope-attribution.py` — **fixed** (decided by the rule)
- other — artifact-size-bounded.py leaves two main.rs behaviors (`size_check_blocks` reading `skipped_count`, `report_refused_sizes` using the whole result) held only by integration tests run by hand, and says 'main.rs is the binary, which no unit test run here compiles'. run.py now takes `--test NAME` and `--bin NAME` filters (unreviewed-code-084.py M34-M52 mutate src/main.rs that way), so the two are mutable by `--test check_artifact_size_cli unmeasurable`; as written the claim that the harness cannot is stale and the proof is a recorded caveat rather than a measured result. Adding the two mutants needs test-name and anchor choices, so no mechanical edit is offered; not run. — `scripts/mutation/artifact-size-bounded.py` — **waived**: the docstring's claim is about this list, whose filters run unit tests, and holds; holding main.rs's two behaviors through --bin mutants is new test work, not a chore (decided by the rule)
- other — scope-attribution.py M246 hard-codes the killing test's fixture name (`!= Some("1234.1-foo")`) in its replacement, so it proves the test names that fixture, not that a renamed spec's old slug reading as another spec's is caught; it is killed, but would stay killed under a fixture change only by luck of the literal (low value, advisory). — `scripts/mutation/scope-attribution.py` — **waived**: M246 is killed, and its killing test names that fixture, so the replacement fails the behavior as written; a fixture-free replacement would hold no further behavior (decided by the rule)
- other — merge-status-hook.py's docstring says M5, M6 and M7's killing tests are Unix-only (`#[cfg(unix)]`), yet EXPECTED_SURVIVORS is empty, whose run.py contract is 'no portable test can kill it'; on a non-Unix machine those three would read as unexpected survivors. Mutation runs are local and by hand (CI runs `--check` only, framework-checks.yml step u), so no run reaches that state today. — `scripts/mutation/merge-status-hook.py` — **waived**: mutation runs are by hand on a supported platform, macOS or Linux since 048's AC25 dropped Windows, where the Unix-only killing tests always run (decided by the rule)
- other — review.md's Summary says 'ten were waived by the rule' of the new observations, but the record holds nine waived observations decided at 2026-12-04T13:13:31Z (the changelog, a_brace, load_current_task, emit_exec_parse_error, compute_review_scope tests, blob_text, output_within, the analysis.md waiver bug and run.py's --check); the other 73 waived match stored decisions, and 9 + 73 = 82, the frontmatter's dispositions.waived, not 83 — **fixed** (decided by the rule)
- other — four stored decisions (invalidated_record, parse_atx_heading, parse_entry_removal, normalize_rel) appear twice in the decisions list, the second copy decided 26 seconds after the first (2026-11-29T20:10:59Z against 20:10:33Z) with its backticks run into the surrounding words ('invalidated_record`drops a`SCALARS`key'), and two of those observations (parse_atx_heading, parse_entry_removal) are rendered twice in Observations and counted twice in dispositions.waived (82 holds 80 distinct) — **fixed** (decided by the rule)
- Plan `## Affected Files` is stale for tasks 73 to 76: it lists no row for `scripts/mutation/exec-fold-write-spec-body-022.py` (created by tasks 73 and 75), `scripts/mutation/run.py` and `scripts/tests/test-mutation-run.py` (task 74), `.ductus/docs/agents/developing-ductus.md` (task 74), or the twelve mutation lists task 76 edits, and its `framework/commands/fold.md` row still says only 'Steps 2 and 14 ... (task 72)' although task 75 edited steps 7, 8, 11 and 12 (git show --stat 0cbffbb7). compute-review-scope draws on these rows on a spec's first review, so the next scope would omit the files. — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- Plan §'The mutation harness proves its filters green first (task 74)' Cost states '0.7 s for `exec-fold-write-spec-body-022.py`'s 6 filters'; the list held 6 distinct filters at b0affa60 but holds 8 (15 mutations) since task 75's 0cbffbb7, so a reader re-deriving the figure at HEAD gets a different count (QUAL-CLAIM-001 spirit: the recorded measurement names no commit). — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- bug — the data model says an error's `location` is present on a parse error, but a legacy-prose command file under `ductus exec` emits a `parse-error` envelope with no `location` — `specs/022-deterministic-runtime/data-model.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- stale claim — `derive-routing-candidates`' `path-claim` source is described as shipping at the next minor version under `[Unreleased]`, but it shipped in runtime 0.65.0 — `specs/022-deterministic-runtime/data-model.md` — **fixed** (decided by the rule)
- drift — the extension-point intro counts 'three initial-release' points plus five named follow-ons, which leaves `performReview` (the ninth point, whose section sits under this heading) unnamed — `specs/022-deterministic-runtime/data-model.md` — **fixed** (decided by the rule)
- drift — the legacy-context filter is described as dropping `llm:*` echoes and the accumulated `findings` array, but the walker also filters the accumulated `observations` array and every `walker:`-prefixed key — `specs/022-deterministic-runtime/data-model.md` — **fixed** (decided by the rule)
- drift — the parser-rejection sentence lists only 'an unrecognized primitive name' and a two-primitive step; the parser rejects a code span only when it plausibly is a typo'd primitive, also rejects a primitive named outside any numbered step, and exempts extension steps from the two-primitive rule — `specs/022-deterministic-runtime/data-model.md` — **fixed** (decided by the rule)
- drift — `derive-routing-candidates`' `runtime-work` source is described as taking a primitive name only; the code also fires on any description naming a path under `runtime/` — `specs/022-deterministic-runtime/data-model.md` — **fixed** (decided by the rule)
- drift — the `writeCode` response schema shows `create` and `edit` actions only; the code also accepts `delete`, and a `create` edit with no `content` or an `edit` edit with neither `patch` nor `content` halts with `invalid-edit`, not the `schema-mismatch` the intro says a failed validation emits — `specs/022-deterministic-runtime/data-model.md` (breaks the spec's contract) — **fixed** (decided by the rule)
- drift — the primitive shapes are headed 'canonical', but omit optional members the code emits: `create-feature`'s `branch-id` and `fold-into` args and `identifier` result, `read-tasks`' per-task `phase`, and `read-spec`'s `frontmatter` `folds-into` and `cross-spec-impact` — `specs/022-deterministic-runtime/data-model.md` — **fixed** (decided by the rule)
- stale claim — plan.md's cost line says exec-fold-write-spec-body-022.py has '8 filters since task 75' and review-022-task-41.py '14', but this same diff adds M16 (a ninth distinct filter, 9 now) and removes M19 (review-022-task-41.py now has 13 distinct filters); the line was edited in this diff and is already out of date — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- removed mutant hides an unkilled behavior — M19 ('the rule load reads a malformed config as no feature', feature_dir) was deleted from review-022-task-41.py, but running it from HEAD's list in a clone SURVIVED (no test kills it) and EXPECTED_SURVIVORS is {} ; the surviving mutant is evidence that feature_dir's `Paths::load(repo)?` halt (documented as CFG-ENV-008 behavior in feature_dir's doc comment) is either untested or redundant with the earlier config loads of load_rules, and the deletion records neither — `scripts/mutation/review-022-task-41.py` — **waived**: the list's own rule removes a mutation that no longer applies; M19 is equivalent since 58770da5, when load_rules began resolving the config through disabled_for_analysis before feature_dir, so no test can kill it, and this record states why (decided by the rule)
- false comment — the fix rewrote the OutOfBoundary arm's comment in Walker::validate_llm_response to 'Reachable through validate_write_code_boundary and validate_write_code_resolution; validate_response never produces it', but the arm matches the error of extensions::validate_response, which cannot yield OutOfBoundary, so the arm is unreachable (kept only for match exhaustiveness); the real out-of-boundary-edit emission is in the `checked` block below it — `runtime/src/interpreter/mod.rs` — **fixed** (decided by the rule)
- doc overstates — read_spec::scenario_slug's new doc says it is 'the one derivation every reader of a feature's scenarios takes its slugs by', but check_artifacts::scenario_slugs still derives slugs with its own Path::file_stem chain (the very surface the fold's doc and the CHANGELOG name as the reference), so the derivation is duplicated, not single; a divergence there is the QUAL-DELEG-001 shape the fix set out to close — `runtime/src/primitives/read_spec.rs` — **fixed** (decided by the rule)
- sibling doc contradicts the corrected description — the ENFORCE_MANIFEST description now says a file `expected` names is `kept` whether or not pinned, and `pinned-kept` is a pinned file `expected` omits (matches enforce_manifest.rs run), but EnforceManifestArgs.pinned and EnforceManifestResult.pinned_kept in schema/primitives.rs, which the MCP tool schema and --help advertise, still say pinned files are 'kept regardless of `expected`' and 'Reported under `pinned-kept`' / 'kept because they were in `pinned`' — `runtime/src/schema/primitives.rs` — **fixed** (decided by the rule)
- incomplete enumeration — the data model's new sentence lists the optional members later specs added as create-feature's branch-id/fold-into/identifier, read-tasks' phase and read-spec's frontmatter folds-into/cross-spec-impact, but dashboard's per-spec `folds-into` (spec 051, skipped when absent) is also an optional member the dashboard shape in the data model omits; the list is stated as the whole set — `specs/022-deterministic-runtime/data-model.md` — **fixed** (decided by the rule)
- incomplete enumeration — scope-attribution.py's repaired docstring names decisions.rs, process_decisions.rs, process_waivers.rs, check_review_gate.rs, check_artifacts.rs, check_stuck.rs, read_tasks.rs and write_analysis.rs as what the list also mutates, but it still omits brief_re_read.rs (4 mutations), primitives/mod.rs (4), prune_plan.rs (1), fix_rounds.rs by file name, and schema/extensions.rs and schema/primitives.rs (1 each) — `scripts/mutation/scope-attribution.py` — **fixed** (decided by the rule)
- other — the CHECK_UNREVIEWED_CODE and COMPUTE_REVIEW_SCOPE descriptions said a walked commit's configuration 'exempts nothing and reads no tag', which holds only for one that does not parse: CodeRule::lenient still exempts under a malformed commit-tag, and Attributor::template_in reads the tag past a malformed exempt entry — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- other — the commit-tag comment in the config template named compute-review-scope and check-unreviewed-code as the checks a malformed template halts and left out a value that is not a string, though Attributor::new reads the working tree's template strictly for every caller, so diff-cross-spec and brief-re-read halt too — `framework/bootstrap/ductus.md` — **fixed** (decided by the rule)
- other — compute's '# Errors' doc enumerated CodeRule::working_tree's errors as Toml and InvalidExemptPath, omitting the InvalidCommitTag that CodeRule::strict now returns — `runtime/src/primitives/compute_review_scope.rs` — **fixed** (decided by the rule)
- convention — PrimitiveError::InvalidCommitTag's message spelled the setting and its default template as literals beside commit_tag's SECTION, KEY and DEFAULT, where InvalidReadSize binds its constants, so a change to DEFAULT would leave the message naming the old default — `runtime/src/primitives/mod.rs` — **fixed** (decided by the rule)
- convention — reopened_under appends a checked box to specs/001-x/tasks.md with the same three lines change_with_tick uses — `runtime/src/primitives/compute_review_scope.rs` — **waived**: the two write different file content, box text and subject, so sharing the lines needs a helper over the tick append alone: a test-only refactor that adds no behavior, as the stored decision on this file's repeated test tables decides (decided by the rule)
- other — 083's Unreleased Changed entry carried no BREAKING mark, though 083's plan classifies the change breaking by BE-COMPAT-001 and 0.66.0 and 0.67.0 mark each breaking entry — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- other — unreviewed-code-084.py's docstring listed the sources the check reads at a commit as commit_attribution.rs's plans and may_claim, omitting may_give and gives_to, which M53 and M54 mutate — `scripts/mutation/unreviewed-code-084.py` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/review.md`
- `.ductus/config.toml`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/clarify.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/review.md`
- `.gitattributes`
- `.githooks/pre-commit`
- `.github/workflows/generators.yml`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime-release.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-review.md`
- `AGENTS.md`
- `README.md`
- `docs/configuration.md`
- `docs/rules.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/govern.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
- `framework/commands/clarify.md`
- `framework/commands/review.md`
- `framework/constitution.md`
- `framework/migrations.toml`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/clarify.md`
- `framework/reference/fold.md`
- `framework/reference/review.md`
- `framework/rules/security-backend.md`
- `framework/templates/ci/adopter-generators.yml`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/legacy-prose-commands.txt`
- `runtime/src/host.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/code_rule.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/commit_tag.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/host_config.rs`
- `runtime/src/primitives/installed_paths.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/prune_review.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/config_unknown_keys.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/mcp.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/walker.rs`
- `scripts/audit/README.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/destination-checks.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-transitional-bootstrap-parity.sh`
- `specs/000-slash-commands/analysis.md`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/spec.md`
- `specs/000-slash-commands/tasks.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/be-err-001-flags-what-its-statement-requires.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/014-reclarify-backedge/analysis.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/a-secret-at-rest-is-flagged-in-every-project-shape.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
- `specs/019-config-decisions/tasks.md`
- `specs/020-code-review/spec.md`
- `specs/021-runtime-boundary/review.md`
- `specs/025-rule-opt-out/analysis.md`
- `specs/025-rule-opt-out/plan.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/025-rule-opt-out/spec.md`
- `specs/025-rule-opt-out/tasks.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/030-cross-service-references/plan.md`
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/spec.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/040-configurable-specs-dir/analysis.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/041-task-pruning/review.md`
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
- `specs/051-branch-scoped-spec-numbering/plan.md`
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
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/062-concurrent-session-targets/review.md`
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
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/068-api-backend-rules/analysis.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/070-performance-frontend-rules/analysis.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/spec.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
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
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/review.md`
- `version`
- `.claude/commands/ductus/review.md` — left out of fix round 1
- `.pi/prompts/ductus-review.md` — left out of fix round 1
- `docs/configuration.md` — left out of fix round 1
- `framework/bootstrap/ductus.md` — left out of fix round 1
- `framework/commands/review.md` — left out of fix round 1
- `runtime/src/main.rs` — left out of fix round 1
- `runtime/src/primitives/brief_re_read.rs` — left out of fix round 1
- `runtime/src/primitives/check_review_gate.rs` — left out of fix round 1
- `runtime/src/primitives/check_unreviewed_code.rs` — left out of fix round 1
- `runtime/src/primitives/code_rule.rs` — left out of fix round 1
- `runtime/src/primitives/commit_attribution.rs` — left out of fix round 1
- `runtime/src/primitives/commit_tag.rs` — left out of fix round 1
- `runtime/src/primitives/compute_review_scope.rs` — left out of fix round 1
- `runtime/src/primitives/diff_cross_spec.rs` — left out of fix round 1
- `runtime/src/primitives/mod.rs` — left out of fix round 1
- `runtime/src/primitives/process_decisions.rs` — left out of fix round 1
- `runtime/src/primitives/prune_review.rs` — left out of fix round 1
- `runtime/src/primitives/read_tasks.rs` — left out of fix round 1
- `runtime/src/primitives/spec_ownership.rs` — left out of fix round 1
- `runtime/src/primitives/write_review.rs` — left out of fix round 1
- `runtime/src/primitives/write_review/moved_scope.rs` — left out of fix round 1
- `runtime/src/schema/config_keys.rs` — left out of fix round 1
- `runtime/tests/config_unknown_keys.rs` — left out of fix round 1
- `runtime/tests/fix_rounds.rs` — left out of fix round 1
- `runtime/tests/golden/review-basic.jsonl` — left out of fix round 1
- `runtime/tests/mcp.rs` — left out of fix round 1
- `runtime/tests/result_sizes.rs` — left out of fix round 1
- `runtime/tests/walker.rs` — left out of fix round 1
- `scripts/mutation/commit-counts.py` — left out of fix round 1
- `scripts/mutation/project-record-084.py` — left out of fix round 1
- `scripts/mutation/review-022-task-42.py` — left out of fix round 1
- `scripts/mutation/reviews-follow-what-changed.py` — left out of fix round 1
- `scripts/mutation/spec-ownership-086.py` — left out of fix round 1
- `scripts/mutation/unreviewed-code-084.py` — left out of fix round 1
- `specs/000-slash-commands/review.md` — left out of fix round 1
- `specs/008-security-rules/review.md` — left out of fix round 1
- `specs/012-multi-agent-govern/review.md` — left out of fix round 1
- `specs/014-reclarify-backedge/review.md` — left out of fix round 1
- `specs/017-derive-dont-ask/review.md` — left out of fix round 1
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md` — left out of fix round 1
- `specs/020-code-review/spec.md` — left out of fix round 1
- `specs/021-runtime-boundary/review.md` — left out of fix round 1
- `specs/025-rule-opt-out/review.md` — left out of fix round 1
- `specs/037-observability-backend-rules/review.md` — left out of fix round 1
- `specs/041-task-pruning/review.md` — left out of fix round 1
- `specs/048-govern-acquired-runtime/review.md` — left out of fix round 1
- `specs/051-branch-scoped-spec-numbering/spec.md` — left out of fix round 1
- `specs/058-findings-route-at-discovery/review.md` — left out of fix round 1
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md` — left out of fix round 1
- `specs/062-concurrent-session-targets/review.md` — left out of fix round 1
- `specs/063-oversized-artifacts-warn-with-a-fix/review.md` — left out of fix round 1
- `specs/066-audit-records-and-the-completion-gate/data-model.md` — left out of fix round 1
- `specs/066-audit-records-and-the-completion-gate/review.md` — left out of fix round 1
- `specs/066-audit-records-and-the-completion-gate/spec.md` — left out of fix round 1
- `specs/069-accessibility-frontend-rules/review.md` — left out of fix round 1
- `specs/073-decided-rule-departures-are-recorded/review.md` — left out of fix round 1
- `specs/079-review-and-analysis-work-converges/review.md` — left out of fix round 1
- `specs/079-review-and-analysis-work-converges/spec.md` — left out of fix round 1
- `specs/081-reviews-and-checks-follow-what-changed/review.md` — left out of fix round 1
- `specs/081-reviews-and-checks-follow-what-changed/spec.md` — left out of fix round 1
- `specs/083-commit-attribution/analysis.md` — left out of fix round 1
- `specs/083-commit-attribution/plan.md` — left out of fix round 1
- `specs/083-commit-attribution/review.md` — left out of fix round 1
- `specs/083-commit-attribution/spec.md` — left out of fix round 1
- `specs/083-commit-attribution/tasks.md` — left out of fix round 1
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md` — left out of fix round 1
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md` — left out of fix round 1
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/review.md` — left out of fix round 1
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md` — left out of fix round 1
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md` — left out of fix round 1
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md` — left out of fix round 1
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md` — left out of fix round 1
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md` — left out of fix round 1
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md` — left out of fix round 1

## Unexamined governance

*None.*

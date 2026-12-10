---
spec: 022-deterministic-runtime
last-run: 2026-12-10T15:17:47Z
analyzed-against: 5344a772aa896117c33a7b17bc630bce7225ff21
hard-fail: 0
blocking-findings: 0
advisory: 9
unexamined: 81
analyzed-digest:
  data-model.md: 36cee25a113d2964c62ba87658c79947c9ffe79f52ff9e8b6b1041ec8c958e64
  plan.md: 26d22aa5b4988195e483b2f3b0955047ca0ea859c1889bad68014e218ca26912
  review.md: 5be31add534eb4d6220fef29258ee1e6933313a42192df0e5a4278598b422648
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
  scenarios/commands-dir-parameterization.md: 93be8c76a5fca6076b204524515fb2b10b4e5e70b4b9e81d1963f9081752dd7f
  scenarios/config-readers-name-unknown-keys.md: 569aec4b2acbb964f737bb9499a4fecc7dfc1807aad5a4db0ad360d4da6e5fff
  scenarios/config-resolution-single-probe.md: a487eec0a7cce706acd911511115140073284ca5b35409ec24cf4f2546b38724
  scenarios/config-sourced-paths-and-the-traversal-boundary.md: 3ed48e5af4e6a0ca019f9f7ae961771a01e94e595c02ae7c614258b42d777873
  scenarios/constitution-excerpts-as-skill-resources.md: c75c503b4d2e2fa62d9f3a012471a41c809c73fdf15b54506d8e372f3a81ef15
  scenarios/coverage-expansion-primitives.md: e7e8d84c235adbae463b4abed4042649ac898da6c0be568f6b58b72ba059fd61
  scenarios/coverage-residue-cleanup.md: ebf8c646a3a1db7713bfc98b5b8a95c735c09b16315af539cd862692b2ce16cd
  scenarios/criterion-label-assignment.md: 57e455a91d0b76c6a3a5bdea80288300c246d00d53425730be88896e89c25305
  scenarios/dashboard-primitive.md: 9a4a7253516981bbf2fd0ba4c63d702a5c0dc2c93f831aaacca0ab581973f1ab
  scenarios/derive-boundary-uncommitted-spec-dir.md: 64edf042d36ea149576e46e44ddf9bd4bce4e6eea12c59a092a31781baec5c6b
  scenarios/done-when-authoring-forms.md: 8cf2c40315fc62905b424b74ae21f5396a3201af5f4e2427e8ec11a36092a695
  scenarios/every-mcp-argument-has-a-cli-form.md: 942f7dac34955cf0f4714e53045b295e2aa9d47667ec56fb0d174ae2ae1f8191
  scenarios/exec-analyze-derives-its-list-seeds.md: c08b033e53d166c18ac72f1e0b93ca52b8d03c8c0546abf8be62ed0c060328bf
  scenarios/exec-clarify-asks-each-open-question.md: 0a82d6ae0d3e0b86e4b23181066935524addb47e732a913044993fd82f99ac5e
  scenarios/extension-request-hygiene.md: 354e60c54f311def29e273078bf0892ac9b2e966fafc4738d7362a30706d6490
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
  scenarios/mcp-arg-unknown-field-strictness.md: 71190fe052c84466e28cb95e0a59a542e6122205af643b7432b71be65754f8c4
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
  scenarios/runtime-primitive-structural-bugs.md: 04ac40a321f813061a32db4dd48f3f4d46e6c0706350f16a2d1d168cc7defbf1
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
  scenarios/writecode-payload-bundling.md: dcad09b5f2be90f77f565b1818933d19434a59759bf59c41299fe3083f1b0ebb
  scenarios/writecode-payload-canonicalize-paths.md: 8a1514da3f0f52837348ecfc7122d423025bd76b67499cf93660ba2d17eadff2
  spec.md: 596559c87bb514266c508a364c4d2871b93250a27b5253a69442154a6f13a056
  tasks.md: 7c11c83b08a750ba2f779897104180bfa462cb10e76e90d5269aeb1dbe455021
unexamined-by-reason:
  anchor-target-unjudgeable: 3
  never-existed: 12
  not-a-live-claim: 8
  root-absent: 53
  ships-to-adopter: 5
rule-digest:
  accessibility-frontend.md: 20fb956e35bb749f061090adf631329bafe3e37662a4e47b0076b697784bbf50
  api-backend.md: 8e496f92a50b68b1ae8b1954e30a85dd142dc65d3b3882089f9c48560096d800
  concurrency-backend.md: 2650d82125bd67945fd327f7fb9f76c57ca10d165925733139afa3cd50562dd4
  configuration-cross.md: 050a5b8dd375fe4790f5d92753db27ae53ac730db1557cbee84b923b72499ca9
  observability-backend.md: 5bcb2fd18edbec49ac4d007deff21dbe838f5868039a77f98b3c6f443131ee47
  performance-backend.md: c3ef56bf285d3a2c368cf67f855951ab889dc9ee381bc5b9b10556beb55fa585
  performance-frontend.md: 892bcab669f003264587558fe8234c3efcdfd835e93b38c9eeb07060f1e9e037
  quality-cross.md: d43c791c0365f61ced787e152b9e4c68117040db196818846fa74041ecb220e2
  reliability-backend.md: 26c045df79b6a99319bd7dfa09490b4a2d5ac742eee70a6b3ad0235d49093d2a
  security-backend.md: c5e47af7136d57ef11eb97eae2e0cdb64d1ca30751f542b4d399afb33df730f8
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 688d1d86ece05da4ee067447d00f4f0e595e0111394ac77f9eefde8aa2402e46
section-digest:
  "data-model.md": e3b0c44298fc1c14
  "data-model.md#022 — Deterministic Runtime Data Model": 8bc35f991053c7d0
  "data-model.md#A refused write — the guarded read-modify-writes": 429bf030580a8a5f
  "data-model.md#Command-file candidates — `Host::command_file_candidates`": 1e69948eb5713926
  "data-model.md#Envelope": 51c069403ccedae6
  "data-model.md#Extension-point schemas (initial release)": cf63d09198a3239a
  "data-model.md#Inbound (host → runtime) messages": 541a75ef2421b339
  "data-model.md#JSON-over-stdio protocol": ccbe6020bb7cc2ab
  "data-model.md#Notes": 6c1743351dbeb285
  "data-model.md#Outbound (runtime → host) messages": 1c3808239bfc2939
  "data-model.md#Per-project file resolution": 6840b672bb6ac93e
  "data-model.md#Primitive request/response schemas": e01e2f6bc2c6ba64
  "data-model.md#Procedure AST": c049d2cea489d00a
  "data-model.md#Request bodies past the read size": dff84bcfdd2cd7c3
  "data-model.md#Severity tiers — three closed sets, not one": ff4bc2433ce7d4d4
  "data-model.md#Versioning of these schemas": 0e86b067ee7ae612
  "data-model.md#`append-inbox` — append one bullet to the inbox": cff5cbfd2b050ecf
  "data-model.md#`append-question` — append one bullet to Open Questions": 0e75c5dbc3eca727
  "data-model.md#`askClarifyQuestion` (follow-on)": f819ef2a900056f8
  "data-model.md#`assessSpecQuality`": 95eccec5f5b8820c
  "data-model.md#`check-stuck` — count tasks.md commits since `in-progress`": 8c5bb3da2a65f494
  "data-model.md#`create-feature` — scaffold the next feature directory": fbae8adaf83e3a4a
  "data-model.md#`create-plan-artifacts` — copy the plan/tasks/data-model templates into a feature directory": a33fb9640d111ced
  "data-model.md#`dashboard` — fields added since (addendum)": 0ae14e064c9003e1
  "data-model.md#`derive-boundary` — compute runtime write boundary": 07c4b00aca75049f
  "data-model.md#`derive-routing-candidates` — the homes proposed work could already have": fce6a7144624cdcc
  "data-model.md#`discover-rule-files` — `notices` bounded (addendum)": c01c06a97e5f4eb3
  "data-model.md#`gate-confirm` — surface a gate to the user through the host": de3ac5e81b1dec8d
  "data-model.md#`label-criteria` — assign stable `AC{n}` labels to acceptance criteria": d68afddc3647f38d
  "data-model.md#`lint-markdown` — wrap `npx markdownlint-cli2`": 27fe236269545fd1
  "data-model.md#`mark-criterion` — flip checkbox state on an acceptance criterion": 25cf57fae65c3477
  "data-model.md#`mark-task` — flip checkbox state on a task": 15ac90356db899c9
  "data-model.md#`performReview`": 6999d4465cf2935d
  "data-model.md#`read-spec` — parse spec frontmatter and body sections": 567fb2ce2de8bb41
  "data-model.md#`read-tasks` — parse tasks.md into structured task list": bd1f57bc56c3eb08
  "data-model.md#`registerService` (follow-on)": b4385e6b0373f1fb
  "data-model.md#`remove-inbox-item` — remove one bullet from the inbox": 849aec195149ffaa
  "data-model.md#`render-status` — the pipeline view (spec 080)": 20487741dd677a38
  "data-model.md#`resolve-feature` — resolve an identifier to a feature directory": 5d840aa4d23859b0
  "data-model.md#`routeFold` (follow-on)": 068fa433a9ae7900
  "data-model.md#`routeInboxItem` (follow-on)": 934df268a35459c2
  "data-model.md#`routeInboxItem` — `candidates` request field (addendum)": d229219c69ad712c
  "data-model.md#`run-generator` — invoke a bash generator in `--dry-run`": f9c03b7b2afd9144
  "data-model.md#`set-status` — update spec frontmatter status field": a4fac6779c319cf3
  "data-model.md#`verifyCriteria` (follow-on)": ded7e087b8cf4cfc
  "data-model.md#`writeCode`": ff97a7e2b8e96cac
  "data-model.md#`writeSpecBody`": ce74d38bb77a6077
  "plan.md": e3b0c44298fc1c14
  "plan.md#022 — Deterministic Runtime Plan": eaf90dc4c15758bf
  "plan.md#A step backticks only the primitive it invokes (task 72)": 5e98e66e3a8424ec
  "plan.md#Affected Files": ca181708b7fd6964
  "plan.md#Agent reach: what ductus installs grants only what its steps need": 9afc21eb49fa6a73
  "plan.md#Atomic writes: tempfile in same directory, then `std::fs::rename`": 8577c0ab1834554e
  "plan.md#Bootstrap completion-message pointer": 855364db192e57f6
  "plan.md#CLI surface shape": bff3ae8251f1a71b
  "plan.md#Compare before persist": dd37a4f509736c2c
  "plan.md#Contract changes of tasks 77 to 82 and 022's review of 2026-12-05": 72753c0a2418b78c
  "plan.md#Dependency pinning, provenance, and upgrades": 235d06a6ea220de1
  "plan.md#Dependency selection": 8828f3b3a0c4f3ed
  "plan.md#Error semantics and exit codes": 264099ad8fe0350c
  "plan.md#Fixture-based integration testing": d9fdbd8d5a2b7518
  "plan.md#Interpreter: synchronous walk + stdio JSON for asynchronous seams": 1217f1f70ef604ef
  "plan.md#JSON-over-stdio framing: line-delimited JSON, one message per line": 7f10b58acdbd3947
  "plan.md#Known limitations": 44e8bbafffeb1b26
  "plan.md#MCP surface: one tool per primitive, no orchestration tools": a2e50c48193f4c76
  "plan.md#No data persistence outside session file + markdown": 307e5c96972a59a0
  "plan.md#Overview": 8bedd4423af164d1
  "plan.md#Parseability check: a step in `framework-checks.yml`": 62549c162c539fa1
  "plan.md#Parser strategy: pulldown-cmark events + hand-walked structural recognizer": e7dae20c42498126
  "plan.md#Path arguments: a lexical screen, then canonical containment": 2dafbf641cb25fda
  "plan.md#Per-command parity testing: golden envelope streams": 7e564bf601171181
  "plan.md#Project layout: single Rust crate at `runtime/`": 09b3c9d148889a06
  "plan.md#README placement: root `README.md` Runtime section": 6199dc184bbef09e
  "plan.md#Release workflow": 21bb407a069e49e7
  "plan.md#Slash command frontmatter: no runtime field": c916d17e9ff73933
  "plan.md#Slash command rewrites: order and rewrite shape": 2d6808ad57e3b19f
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#The mutation harness proves its filters green first (task 74)": 34cd549d39d1581e
  "plan.md#This repository's generator scripts stay bash": 05cef77134d63969
  "plan.md#Trade-offs": e3d0fe2023a835e9
  "plan.md#Versioning: built-in from `Cargo.toml`": 91b7a8ec148418fc
  "plan.md#`ductus exec clarify` follows step 2's branches (tasks 69 and 70)": 9066665b635730b2
  "plan.md#`ductus exec fold` walks its route and writes nothing (task 75)": 2c1d45009076a226
  "plan.md#`ductus exec fold`'s body edit carries the upstream spec (task 73)": 33cc363fe3d8cc89
  "plan.md#`ductus exec implement` stops where its steps say to (tasks 66 and 67)": b50acd2e858235d8
  "plan.md#`ductus exec plan`, `specify` and `log` bind what no session seeds (task 71)": 2933b79ad442ff30
  "plan.md#`fetch-archive` transport": 8982d4b601e07614
  "plan.md#`framework/runtime-tools.txt` is the manifest": 68ce6f44dea15c85
  "plan.md#`runtime.yml` CI workflow": 16a9ede711e0b139
  "scenarios/a-closed-stdout-is-a-quiet-exit.md": 6260d2e0860b5319
  "scenarios/a-closed-stdout-is-a-quiet-exit.md#A-closed-stdout-is-a-quiet-exit": 6e4fd7403bf7adfb
  "scenarios/a-closed-stdout-is-a-quiet-exit.md#Behavior": 119565c018064a66
  "scenarios/a-closed-stdout-is-a-quiet-exit.md#Context": 8fb1115d089344ca
  "scenarios/a-closed-stdout-is-a-quiet-exit.md#Edge Cases": 74c1f8a45c5f5ce4
  "scenarios/a-closed-stdout-is-a-quiet-exit.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-closed-stdout-is-a-quiet-exit.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md": 9c2b5be431a4c855
  "scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md#A-confirmed-gate-authorizes-the-writes-after-it": b41820ce32d9e5d4
  "scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md#Behavior": 353a8e754123fcce
  "scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md#Context": 3f461dae4ee3b03d
  "scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md#Edge Cases": c356438fab30f7e0
  "scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/a-done-when-clause-reads-to-its-end.md": 6260d2e0860b5319
  "scenarios/a-done-when-clause-reads-to-its-end.md#A-done-when-clause-reads-to-its-end": ac3f15d892f6ecc6
  "scenarios/a-done-when-clause-reads-to-its-end.md#Behavior": d42476240b79f30c
  "scenarios/a-done-when-clause-reads-to-its-end.md#Context": 4ba8189f48db99ef
  "scenarios/a-done-when-clause-reads-to-its-end.md#Edge Cases": a69426ddc17479c7
  "scenarios/a-done-when-clause-reads-to-its-end.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-done-when-clause-reads-to-its-end.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/a-path-argument-resolves-inside-its-base.md": f4036d4aa3763d17
  "scenarios/a-path-argument-resolves-inside-its-base.md#A-path-argument-resolves-inside-its-base": b782a055b5d76160
  "scenarios/a-path-argument-resolves-inside-its-base.md#Behavior": 839c37235ef21168
  "scenarios/a-path-argument-resolves-inside-its-base.md#Context": 424261caeff067c2
  "scenarios/a-path-argument-resolves-inside-its-base.md#Edge Cases": e6c987b87a9b4e54
  "scenarios/a-path-argument-resolves-inside-its-base.md#Open Questions": 545eadd502d01a7c
  "scenarios/a-path-argument-resolves-inside-its-base.md#Resolved Questions": b09b5c74dbad4c2d
  "scenarios/an-unsubstituted-placeholder-is-not-a-clean-run.md": 6260d2e0860b5319
  "scenarios/an-unsubstituted-placeholder-is-not-a-clean-run.md#An-unsubstituted-placeholder-is-not-a-clean-run": 5af5339aaff36ab0
  "scenarios/an-unsubstituted-placeholder-is-not-a-clean-run.md#Behavior": af9dbb367325b410
  "scenarios/an-unsubstituted-placeholder-is-not-a-clean-run.md#Context": 5366ab259aa567ff
  "scenarios/an-unsubstituted-placeholder-is-not-a-clean-run.md#Edge Cases": 3ff90d8fe66b146a
  "scenarios/an-unsubstituted-placeholder-is-not-a-clean-run.md#Open Questions": 20edda8881516e4e
  "scenarios/an-unsubstituted-placeholder-is-not-a-clean-run.md#Resolved Questions": 67680ff65c8b2fd3
  "scenarios/append-inbox-comment-aware-write.md": f4036d4aa3763d17
  "scenarios/append-inbox-comment-aware-write.md#Append-inbox-comment-aware-write": 997d34dbe7ce99ae
  "scenarios/append-inbox-comment-aware-write.md#Behavior": c4eec986e9614e37
  "scenarios/append-inbox-comment-aware-write.md#Context": b602ca1bf5da1a38
  "scenarios/append-inbox-comment-aware-write.md#Edge Cases": 54daf06603352d04
  "scenarios/append-inbox-comment-aware-write.md#Open Questions": 9fc5979d590cdb97
  "scenarios/append-inbox-comment-aware-write.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/append-primitive-marker-normalization.md": f4036d4aa3763d17
  "scenarios/append-primitive-marker-normalization.md#Append-primitive-marker-normalization": bf12604562486056
  "scenarios/append-primitive-marker-normalization.md#Behavior": 0db56ce5b4d07c0f
  "scenarios/append-primitive-marker-normalization.md#Context": b39b3d1391d8204b
  "scenarios/append-primitive-marker-normalization.md#Edge Cases": 5cce2c27ff6c7613
  "scenarios/append-primitive-marker-normalization.md#Open Questions": 9fc5979d590cdb97
  "scenarios/append-primitive-marker-normalization.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/append-task-honours-slug-with-explicit-body.md": 6260d2e0860b5319
  "scenarios/append-task-honours-slug-with-explicit-body.md#Append-task-honours-slug-with-explicit-body": 9466c776efb44ba0
  "scenarios/append-task-honours-slug-with-explicit-body.md#Behavior": f06105be449aa279
  "scenarios/append-task-honours-slug-with-explicit-body.md#Context": 38125502b3008030
  "scenarios/append-task-honours-slug-with-explicit-body.md#Edge Cases": 61ea0a7f306f91ed
  "scenarios/append-task-honours-slug-with-explicit-body.md#Open Questions": 9fc5979d590cdb97
  "scenarios/append-task-honours-slug-with-explicit-body.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/apply-manifest-substitution-contract.md": f4036d4aa3763d17
  "scenarios/apply-manifest-substitution-contract.md#Apply-manifest — the substitution-key contract, and a count that was computed and thrown away": d3f2929a04e2b42b
  "scenarios/apply-manifest-substitution-contract.md#Behavior": 32b3db617834f8e8
  "scenarios/apply-manifest-substitution-contract.md#Context": 3450ac2132aa032d
  "scenarios/apply-manifest-substitution-contract.md#Edge Cases": 9cef45a33ebaae63
  "scenarios/apply-manifest-substitution-contract.md#Resolved Questions": 0e9397a0a1265f44
  "scenarios/apply-manifest.md": f4036d4aa3763d17
  "scenarios/apply-manifest.md#Apply-manifest — strategy-aware bulk substitute + write for the bootstrap": cf5d025145bb098e
  "scenarios/apply-manifest.md#Behavior": 377d76de1e79ff8d
  "scenarios/apply-manifest.md#Context": 2edf6358f83ec2a0
  "scenarios/apply-manifest.md#Edge Cases": 7649fbf9f8751251
  "scenarios/apply-manifest.md#Open Questions": 9fc5979d590cdb97
  "scenarios/apply-manifest.md#Resolved Questions": b6d11b8f9b5403fe
  "scenarios/archive-network-hardening.md": f4036d4aa3763d17
  "scenarios/archive-network-hardening.md#Archive-network-hardening": ebc004a0b713252a
  "scenarios/archive-network-hardening.md#Behavior": 177cbcde0b85f2f0
  "scenarios/archive-network-hardening.md#Context": f5963cdac65cb5b8
  "scenarios/archive-network-hardening.md#Edge Cases": a48603ef7cd72c7e
  "scenarios/archive-network-hardening.md#Open Questions": 9fc5979d590cdb97
  "scenarios/archive-network-hardening.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/ask-consolidation.md": f4036d4aa3763d17
  "scenarios/ask-consolidation.md#Ask-consolidation — primitives for `/amend`'s scenario branch": 9e1c689e5c51369c
  "scenarios/ask-consolidation.md#Behavior": 48a00fc81dde1883
  "scenarios/ask-consolidation.md#Context": bfd0aeff982967a2
  "scenarios/ask-consolidation.md#Edge Cases": e971840f9a0324d6
  "scenarios/ask-consolidation.md#Open Questions": 9fc5979d590cdb97
  "scenarios/ask-consolidation.md#Resolved Questions": 0a7ef7543c1efc33
  "scenarios/check-stuck-tasks-md-advancement.md": f4036d4aa3763d17
  "scenarios/check-stuck-tasks-md-advancement.md#Behavior": 07ed1cc99bbade09
  "scenarios/check-stuck-tasks-md-advancement.md#Check-stuck-tasks-md-advancement": dfebbab10bbbabe0
  "scenarios/check-stuck-tasks-md-advancement.md#Context": 0ed513b9bd5ef906
  "scenarios/check-stuck-tasks-md-advancement.md#Edge Cases": a5d3f078fb5d5fe3
  "scenarios/check-stuck-tasks-md-advancement.md#Open Questions": 20edda8881516e4e
  "scenarios/check-stuck-tasks-md-advancement.md#Resolved Questions": e52a37a4b9249d8d
  "scenarios/clarify-command-acceleration.md": f4036d4aa3763d17
  "scenarios/clarify-command-acceleration.md#Behavior": e3f0b05cd14d9b6f
  "scenarios/clarify-command-acceleration.md#Clarify-command-acceleration": d315b446e99040dd
  "scenarios/clarify-command-acceleration.md#Context": 02dfb7356bb8659b
  "scenarios/clarify-command-acceleration.md#Edge Cases": 63d8b38ed28fc627
  "scenarios/clarify-command-acceleration.md#Open Questions": 9fc5979d590cdb97
  "scenarios/clarify-command-acceleration.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/cli-config-dir-per-contributor.md": f4036d4aa3763d17
  "scenarios/cli-config-dir-per-contributor.md#Behavior": e6a17a157f4386cd
  "scenarios/cli-config-dir-per-contributor.md#Cli-config-dir-per-contributor": a4b23208be1f3576
  "scenarios/cli-config-dir-per-contributor.md#Context": 27529616072f4521
  "scenarios/cli-config-dir-per-contributor.md#Edge Cases": 82d48d28a6d96859
  "scenarios/cli-config-dir-per-contributor.md#Open Questions": 9fc5979d590cdb97
  "scenarios/cli-config-dir-per-contributor.md#Resolved Questions": 94cd5195f61d8631
  "scenarios/commands-dir-parameterization.md": f4036d4aa3763d17
  "scenarios/commands-dir-parameterization.md#Behavior": 279fa0c372424cb5
  "scenarios/commands-dir-parameterization.md#Commands-dir parameterization": 15944a76ed14a806
  "scenarios/commands-dir-parameterization.md#Context": 4b10ac5d7a4c38d6
  "scenarios/commands-dir-parameterization.md#Edge Cases": d811f40ba62642b3
  "scenarios/commands-dir-parameterization.md#Implementation shape": 427bdeb9711c9561
  "scenarios/commands-dir-parameterization.md#Open Questions": 9fc5979d590cdb97
  "scenarios/commands-dir-parameterization.md#Resolved Questions": 691e88d50578df7c
  "scenarios/commands-dir-parameterization.md#Scope": 469c8ca3638386ae
  "scenarios/config-readers-name-unknown-keys.md": f4036d4aa3763d17
  "scenarios/config-readers-name-unknown-keys.md#Behavior": 9199c5705dc3e548
  "scenarios/config-readers-name-unknown-keys.md#Config-readers-name-unknown-keys": 54496ee06f349e81
  "scenarios/config-readers-name-unknown-keys.md#Context": 35674617286756a5
  "scenarios/config-readers-name-unknown-keys.md#Edge Cases": bc457eecff08863b
  "scenarios/config-readers-name-unknown-keys.md#Open Questions": 9fc5979d590cdb97
  "scenarios/config-readers-name-unknown-keys.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/config-resolution-single-probe.md": f4036d4aa3763d17
  "scenarios/config-resolution-single-probe.md#Behavior": 527e58ab6e969b86
  "scenarios/config-resolution-single-probe.md#Config-resolution-single-probe": 74862aa7072e5a87
  "scenarios/config-resolution-single-probe.md#Context": ce877813bd385a30
  "scenarios/config-resolution-single-probe.md#Edge Cases": a136d6978152bc12
  "scenarios/config-resolution-single-probe.md#Open Questions": 9fc5979d590cdb97
  "scenarios/config-resolution-single-probe.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/config-sourced-paths-and-the-traversal-boundary.md": f4036d4aa3763d17
  "scenarios/config-sourced-paths-and-the-traversal-boundary.md#Behavior": e5d91cb910acc73b
  "scenarios/config-sourced-paths-and-the-traversal-boundary.md#Config-sourced-paths-and-the-traversal-boundary": 2d184a0323fd1bf3
  "scenarios/config-sourced-paths-and-the-traversal-boundary.md#Context": f2a248b368a6c787
  "scenarios/config-sourced-paths-and-the-traversal-boundary.md#Edge Cases": 7041dca84d0f3743
  "scenarios/config-sourced-paths-and-the-traversal-boundary.md#Open Questions": 9fc5979d590cdb97
  "scenarios/config-sourced-paths-and-the-traversal-boundary.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/constitution-excerpts-as-skill-resources.md": 037db3ce16126339
  "scenarios/constitution-excerpts-as-skill-resources.md#Behavior": 25b0fb88949cabfd
  "scenarios/constitution-excerpts-as-skill-resources.md#Constitution-excerpts-as-skill-resources": 3f241bfdc4d39319
  "scenarios/constitution-excerpts-as-skill-resources.md#Context": 182c103fd9e34334
  "scenarios/constitution-excerpts-as-skill-resources.md#Edge Cases": 41e1b980bc0eb35c
  "scenarios/constitution-excerpts-as-skill-resources.md#Open Questions": 20edda8881516e4e
  "scenarios/constitution-excerpts-as-skill-resources.md#Resolved Questions": b7367946e3300a88
  "scenarios/coverage-expansion-primitives.md": f4036d4aa3763d17
  "scenarios/coverage-expansion-primitives.md#Behavior": d9eff63ae346019b
  "scenarios/coverage-expansion-primitives.md#Context": e56fc5b45fab65a9
  "scenarios/coverage-expansion-primitives.md#Coverage-expansion-primitives": 0666b59cd53e64aa
  "scenarios/coverage-expansion-primitives.md#Edge Cases": db595aa86533c041
  "scenarios/coverage-expansion-primitives.md#Open Questions": 20edda8881516e4e
  "scenarios/coverage-expansion-primitives.md#Resolved Questions": 93eec881016c3079
  "scenarios/coverage-residue-cleanup.md": f4036d4aa3763d17
  "scenarios/coverage-residue-cleanup.md#Behavior": 545f8fee2c514b64
  "scenarios/coverage-residue-cleanup.md#Context": 52836f28902d8912
  "scenarios/coverage-residue-cleanup.md#Coverage-residue-cleanup": 754506991d9a472e
  "scenarios/coverage-residue-cleanup.md#Edge Cases": 42db7fb0764da9cf
  "scenarios/coverage-residue-cleanup.md#Open Questions": 20edda8881516e4e
  "scenarios/coverage-residue-cleanup.md#Resolved Questions": c1fcf521dad9df66
  "scenarios/criterion-label-assignment.md": f4036d4aa3763d17
  "scenarios/criterion-label-assignment.md#Behavior": 29ab98cdbf8ff7c1
  "scenarios/criterion-label-assignment.md#Context": b1a9c29c00f4555d
  "scenarios/criterion-label-assignment.md#Criterion-label-assignment": 61c2b2f85f51c3e0
  "scenarios/criterion-label-assignment.md#Edge Cases": 506cc382a864fd69
  "scenarios/criterion-label-assignment.md#Label-aware addressing": 2f2ab875389f327a
  "scenarios/criterion-label-assignment.md#Open Questions": 9fc5979d590cdb97
  "scenarios/criterion-label-assignment.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/criterion-label-assignment.md#The audit invariant": 22cb5fb6df781b25
  "scenarios/criterion-label-assignment.md#The labelling pass": 3fd0e09de970f100
  "scenarios/dashboard-primitive.md": f4036d4aa3763d17
  "scenarios/dashboard-primitive.md#Behavior": a488180a50f9257c
  "scenarios/dashboard-primitive.md#Context": e6a56a50cd03a1a0
  "scenarios/dashboard-primitive.md#Dashboard-primitive": 6b05af106008cb1c
  "scenarios/dashboard-primitive.md#Edge Cases": beb037ffaca5928d
  "scenarios/dashboard-primitive.md#Open Questions": 20edda8881516e4e
  "scenarios/dashboard-primitive.md#Resolved Questions": 8c7414542b4995f0
  "scenarios/derive-boundary-uncommitted-spec-dir.md": f4036d4aa3763d17
  "scenarios/derive-boundary-uncommitted-spec-dir.md#Behavior": d0bf1a65a50d4803
  "scenarios/derive-boundary-uncommitted-spec-dir.md#Context": fed640615bb1172e
  "scenarios/derive-boundary-uncommitted-spec-dir.md#Derive-boundary-uncommitted-spec-dir": 98e25785e93164ff
  "scenarios/derive-boundary-uncommitted-spec-dir.md#Edge Cases": bce41114f2955963
  "scenarios/derive-boundary-uncommitted-spec-dir.md#Open Questions": 9fc5979d590cdb97
  "scenarios/derive-boundary-uncommitted-spec-dir.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/done-when-authoring-forms.md": f4036d4aa3763d17
  "scenarios/done-when-authoring-forms.md#Behavior": cc1c9a302bc181d7
  "scenarios/done-when-authoring-forms.md#Context": a651ee267034aa72
  "scenarios/done-when-authoring-forms.md#Done-when-authoring-forms": 4bb6a1e91b1adbed
  "scenarios/done-when-authoring-forms.md#Edge Cases": dcb9ce871a4473a3
  "scenarios/done-when-authoring-forms.md#Open Questions": 9fc5979d590cdb97
  "scenarios/done-when-authoring-forms.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/every-mcp-argument-has-a-cli-form.md": 6260d2e0860b5319
  "scenarios/every-mcp-argument-has-a-cli-form.md#Behavior": b82b9a159d873b24
  "scenarios/every-mcp-argument-has-a-cli-form.md#Context": cdf262127b72246d
  "scenarios/every-mcp-argument-has-a-cli-form.md#Edge Cases": a24696c37e42d133
  "scenarios/every-mcp-argument-has-a-cli-form.md#Every-mcp-argument-has-a-cli-form": deb29e66ffdf0da1
  "scenarios/every-mcp-argument-has-a-cli-form.md#Open Questions": 20edda8881516e4e
  "scenarios/every-mcp-argument-has-a-cli-form.md#Resolved Questions": 7a527e5701ee55c7
  "scenarios/exec-analyze-derives-its-list-seeds.md": f4036d4aa3763d17
  "scenarios/exec-analyze-derives-its-list-seeds.md#Behavior": 7899a0eb49614253
  "scenarios/exec-analyze-derives-its-list-seeds.md#Context": 4bbcf43d70abac18
  "scenarios/exec-analyze-derives-its-list-seeds.md#Edge Cases": 4618bd956d1ca13c
  "scenarios/exec-analyze-derives-its-list-seeds.md#Exec-analyze-derives-its-list-seeds": d158a04db71ae960
  "scenarios/exec-analyze-derives-its-list-seeds.md#Open Questions": 9fc5979d590cdb97
  "scenarios/exec-analyze-derives-its-list-seeds.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/exec-clarify-asks-each-open-question.md": 037db3ce16126339
  "scenarios/exec-clarify-asks-each-open-question.md#Behavior": 03259c4c031d51c4
  "scenarios/exec-clarify-asks-each-open-question.md#Context": af24058954269783
  "scenarios/exec-clarify-asks-each-open-question.md#Edge Cases": 2ac7d9fab0c2daa6
  "scenarios/exec-clarify-asks-each-open-question.md#Exec-clarify-asks-each-open-question": 2a41e2359f7f2e5f
  "scenarios/exec-clarify-asks-each-open-question.md#Open Questions": 9fc5979d590cdb97
  "scenarios/exec-clarify-asks-each-open-question.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/extension-request-hygiene.md": f4036d4aa3763d17
  "scenarios/extension-request-hygiene.md#Behavior": 2488bcb336396968
  "scenarios/extension-request-hygiene.md#Context": 34c0fc2d61afe636
  "scenarios/extension-request-hygiene.md#Edge Cases": 565da531b782015f
  "scenarios/extension-request-hygiene.md#Extension-request-hygiene": 06d52e1597ea33ed
  "scenarios/extension-request-hygiene.md#Open Questions": 9fc5979d590cdb97
  "scenarios/extension-request-hygiene.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/fetch-archive-bounds-the-whole-download.md": f4036d4aa3763d17
  "scenarios/fetch-archive-bounds-the-whole-download.md#Behavior": 3074143d8ec91495
  "scenarios/fetch-archive-bounds-the-whole-download.md#Context": 698cadb9d49fdca2
  "scenarios/fetch-archive-bounds-the-whole-download.md#Edge Cases": a8ae7006b2fd436e
  "scenarios/fetch-archive-bounds-the-whole-download.md#Fetch-archive-bounds-the-whole-download": 46587eba2f5ccf5c
  "scenarios/fetch-archive-bounds-the-whole-download.md#Open Questions": 9fc5979d590cdb97
  "scenarios/fetch-archive-bounds-the-whole-download.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/fetch-archive-dns-rebinding.md": f4036d4aa3763d17
  "scenarios/fetch-archive-dns-rebinding.md#Behavior": e78b007cdd034182
  "scenarios/fetch-archive-dns-rebinding.md#Context": a742483968b0beb2
  "scenarios/fetch-archive-dns-rebinding.md#Edge Cases": 9bddc59af2483bf5
  "scenarios/fetch-archive-dns-rebinding.md#Fetch-archive-dns-rebinding": 141e86b3489c8e4e
  "scenarios/fetch-archive-dns-rebinding.md#Open Questions": 9fc5979d590cdb97
  "scenarios/fetch-archive-dns-rebinding.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/fetch-archive-names-its-timeout.md": f4036d4aa3763d17
  "scenarios/fetch-archive-names-its-timeout.md#Behavior": d88997713dc12c87
  "scenarios/fetch-archive-names-its-timeout.md#Context": bfee0bc9061d690e
  "scenarios/fetch-archive-names-its-timeout.md#Edge Cases": 42d9d7f6c11e95a2
  "scenarios/fetch-archive-names-its-timeout.md#Fetch-archive-names-its-timeout": 3e16bbcfd2f7b904
  "scenarios/fetch-archive-names-its-timeout.md#Open Questions": 9fc5979d590cdb97
  "scenarios/fetch-archive-names-its-timeout.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/framework-list-dedup.md": f4036d4aa3763d17
  "scenarios/framework-list-dedup.md#Behavior": 29ab98cdbf8ff7c1
  "scenarios/framework-list-dedup.md#Context": dee92d617ad90b8e
  "scenarios/framework-list-dedup.md#Edge Cases": 73db40dd21de8b24
  "scenarios/framework-list-dedup.md#Framework-list-dedup": 6ace62ec6b91b936
  "scenarios/framework-list-dedup.md#Open Questions": 9fc5979d590cdb97
  "scenarios/framework-list-dedup.md#Part A — `merge-permissions` (new primitive, JSON surface)": 5d79aed37b4cceb6
  "scenarios/framework-list-dedup.md#Part B — `merge-managed-block` cross-boundary dedup (existing primitive, line-prefix style)": 278ca0b89989a1cc
  "scenarios/framework-list-dedup.md#Resolved Questions": 7e3d3bb284ce16bc
  "scenarios/govern-bootstrap.md": f4036d4aa3763d17
  "scenarios/govern-bootstrap.md#Behavior": 6a2de2cedbde4c64
  "scenarios/govern-bootstrap.md#Context": d7b57b02584f787d
  "scenarios/govern-bootstrap.md#Ductus bootstrap": 81a306507fdec762
  "scenarios/govern-bootstrap.md#Edge Cases": d042e28d40d8f7fb
  "scenarios/govern-bootstrap.md#Open Questions": 9fc5979d590cdb97
  "scenarios/govern-bootstrap.md#Resolved Questions": de223b10b9c179f9
  "scenarios/groom-command-acceleration.md": f4036d4aa3763d17
  "scenarios/groom-command-acceleration.md#Behavior": fa0a8deb2ab2748d
  "scenarios/groom-command-acceleration.md#Context": b30e3627aa3dfbec
  "scenarios/groom-command-acceleration.md#Edge Cases": d547269465a1f078
  "scenarios/groom-command-acceleration.md#Groom-command-acceleration": a5a3f2e61b8ef398
  "scenarios/groom-command-acceleration.md#Open Questions": 9fc5979d590cdb97
  "scenarios/groom-command-acceleration.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/host-protocol-conformance.md": f4036d4aa3763d17
  "scenarios/host-protocol-conformance.md#Behavior": efe117e5c6ee35fa
  "scenarios/host-protocol-conformance.md#Context": d5420c3ceffdfa81
  "scenarios/host-protocol-conformance.md#Edge Cases": eaa29a859f3af9b5
  "scenarios/host-protocol-conformance.md#Host-protocol-conformance": 475273f7d5e5d3d3
  "scenarios/host-protocol-conformance.md#Open Questions": 9fc5979d590cdb97
  "scenarios/host-protocol-conformance.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/implement-completion-gate.md": f4036d4aa3763d17
  "scenarios/implement-completion-gate.md#Behavior": 948b10b23d139f68
  "scenarios/implement-completion-gate.md#Context": bb47350b11c5f09a
  "scenarios/implement-completion-gate.md#Edge Cases": f3c842c11d1cceb3
  "scenarios/implement-completion-gate.md#Implement-completion-gate": 204cc0472f557d41
  "scenarios/implement-completion-gate.md#Open Questions": 9fc5979d590cdb97
  "scenarios/implement-completion-gate.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/installed-files-are-not-group-writable.md": f4036d4aa3763d17
  "scenarios/installed-files-are-not-group-writable.md#Behavior": e443599244097ab9
  "scenarios/installed-files-are-not-group-writable.md#Context": 5c4ea08989bf90be
  "scenarios/installed-files-are-not-group-writable.md#Edge Cases": 5be5aa4d6f91724b
  "scenarios/installed-files-are-not-group-writable.md#Installed-files-are-not-group-writable": b8cd56b0a97d4d90
  "scenarios/installed-files-are-not-group-writable.md#Open Questions": 9fc5979d590cdb97
  "scenarios/installed-files-are-not-group-writable.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/link-registration-is-an-extension-point.md": 037db3ce16126339
  "scenarios/link-registration-is-an-extension-point.md#Behavior": d4eb70acc7a1bf75
  "scenarios/link-registration-is-an-extension-point.md#Context": 235445d7c59f1fd6
  "scenarios/link-registration-is-an-extension-point.md#Edge Cases": 1a92c160be10ba94
  "scenarios/link-registration-is-an-extension-point.md#Link-registration-is-an-extension-point": f612a819ab587051
  "scenarios/link-registration-is-an-extension-point.md#Open Questions": 20edda8881516e4e
  "scenarios/link-registration-is-an-extension-point.md#Resolved Questions": 5e0e12d3ec21e9a1
  "scenarios/lint-markdown-lints-only-what-it-is-given.md": 6260d2e0860b5319
  "scenarios/lint-markdown-lints-only-what-it-is-given.md#Behavior": a4a06aced7357c98
  "scenarios/lint-markdown-lints-only-what-it-is-given.md#Context": c0a0ee2fd9acd249
  "scenarios/lint-markdown-lints-only-what-it-is-given.md#Edge Cases": ed3bf156306fe825
  "scenarios/lint-markdown-lints-only-what-it-is-given.md#Lint-markdown-lints-only-what-it-is-given": b51cbcba00ce1f9b
  "scenarios/lint-markdown-lints-only-what-it-is-given.md#Open Questions": 9fc5979d590cdb97
  "scenarios/lint-markdown-lints-only-what-it-is-given.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/lint-markdown-tool-resolution.md": f4036d4aa3763d17
  "scenarios/lint-markdown-tool-resolution.md#Behavior": 1a5b3f94da1a55dd
  "scenarios/lint-markdown-tool-resolution.md#Context": b9d98b29c99f4e6d
  "scenarios/lint-markdown-tool-resolution.md#Edge Cases": 4e210f5452c8ba05
  "scenarios/lint-markdown-tool-resolution.md#Lint-markdown-tool-resolution": a6def4b8c35af471
  "scenarios/lint-markdown-tool-resolution.md#Open Questions": 9fc5979d590cdb97
  "scenarios/lint-markdown-tool-resolution.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/mark-task-backtick-headings.md": f4036d4aa3763d17
  "scenarios/mark-task-backtick-headings.md#Behavior": 3c8f04c6a9dac22b
  "scenarios/mark-task-backtick-headings.md#Context": 0206fd69c10645c0
  "scenarios/mark-task-backtick-headings.md#Edge Cases": 4c166d79aad2b86c
  "scenarios/mark-task-backtick-headings.md#Mark-task-backtick-headings": 1e219997149acb62
  "scenarios/mark-task-backtick-headings.md#Open Questions": 9fc5979d590cdb97
  "scenarios/mark-task-backtick-headings.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/mark-task-untick-symmetry.md": f4036d4aa3763d17
  "scenarios/mark-task-untick-symmetry.md#Behavior": 24257a25e4be83ac
  "scenarios/mark-task-untick-symmetry.md#Context": c370cf5ad7f5334a
  "scenarios/mark-task-untick-symmetry.md#Edge Cases": 10c5680df2ab6bfb
  "scenarios/mark-task-untick-symmetry.md#Mark-task-untick-symmetry": 840dd10f305793f1
  "scenarios/mark-task-untick-symmetry.md#Open Questions": 9fc5979d590cdb97
  "scenarios/mark-task-untick-symmetry.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/mcp-arg-unknown-field-strictness.md": f4036d4aa3763d17
  "scenarios/mcp-arg-unknown-field-strictness.md#Behavior": ad24e92d4ba0a668
  "scenarios/mcp-arg-unknown-field-strictness.md#Context": e9a9db7e2cc930d8
  "scenarios/mcp-arg-unknown-field-strictness.md#Edge Cases": d0a5106ccb0d5458
  "scenarios/mcp-arg-unknown-field-strictness.md#Mcp-arg-unknown-field-strictness": fe981603a7bfe2c9
  "scenarios/mcp-arg-unknown-field-strictness.md#Open Questions": 4e6614fe0e100066
  "scenarios/mcp-arg-unknown-field-strictness.md#Resolved Questions": 0a19145706d12dd0
  "scenarios/merge-managed-block-multi-subsection-end.md": f4036d4aa3763d17
  "scenarios/merge-managed-block-multi-subsection-end.md#Behavior": ef0c3a453da389fd
  "scenarios/merge-managed-block-multi-subsection-end.md#Context": bb39d09dabf65884
  "scenarios/merge-managed-block-multi-subsection-end.md#Edge Cases": 5296f51f062be14b
  "scenarios/merge-managed-block-multi-subsection-end.md#Merge-managed-block-multi-subsection-end": b23d5f754f3f2cbc
  "scenarios/merge-managed-block-multi-subsection-end.md#Open Questions": 9fc5979d590cdb97
  "scenarios/merge-managed-block-multi-subsection-end.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/merge-managed-block-renamed-subsection.md": f4036d4aa3763d17
  "scenarios/merge-managed-block-renamed-subsection.md#Behavior": 332fbb8bf80b8409
  "scenarios/merge-managed-block-renamed-subsection.md#Context": ab248985423a6478
  "scenarios/merge-managed-block-renamed-subsection.md#Edge Cases": 035565b3c6686ee7
  "scenarios/merge-managed-block-renamed-subsection.md#Merge-managed-block-renamed-subsection": 96da96ed576ad41e
  "scenarios/merge-managed-block-renamed-subsection.md#Open Questions": 9fc5979d590cdb97
  "scenarios/merge-managed-block-renamed-subsection.md#Resolved Questions": 83b9fc3e8c3ce336
  "scenarios/merge-managed-block-subsection-insertion.md": f4036d4aa3763d17
  "scenarios/merge-managed-block-subsection-insertion.md#Behavior": fd263af69480ba3f
  "scenarios/merge-managed-block-subsection-insertion.md#Context": 4c8fc412b7673aad
  "scenarios/merge-managed-block-subsection-insertion.md#Edge Cases": f800e94d3af185cf
  "scenarios/merge-managed-block-subsection-insertion.md#Merge-managed-block-subsection-insertion": 5f488fb4024c1a7d
  "scenarios/merge-managed-block-subsection-insertion.md#Open Questions": 9fc5979d590cdb97
  "scenarios/merge-managed-block-subsection-insertion.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/merge-managed-block-trailing-append.md": f4036d4aa3763d17
  "scenarios/merge-managed-block-trailing-append.md#Behavior": cd4c2bb1242a82e3
  "scenarios/merge-managed-block-trailing-append.md#Context": 12a8fb5c43b62a13
  "scenarios/merge-managed-block-trailing-append.md#Edge Cases": 93c9870c31e74238
  "scenarios/merge-managed-block-trailing-append.md#Merge-managed-block-trailing-append": 2bf2168a01725d99
  "scenarios/merge-managed-block-trailing-append.md#Open Questions": 9fc5979d590cdb97
  "scenarios/merge-managed-block-trailing-append.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/numbered-heading-grammar-single-source.md": f4036d4aa3763d17
  "scenarios/numbered-heading-grammar-single-source.md#Behavior": 5d3d8ff94b9b1b34
  "scenarios/numbered-heading-grammar-single-source.md#Context": cfbb9b9c7ba0de45
  "scenarios/numbered-heading-grammar-single-source.md#Edge Cases": 5330259410fbf029
  "scenarios/numbered-heading-grammar-single-source.md#Numbered-heading-grammar-single-source": b26c83270c836b46
  "scenarios/numbered-heading-grammar-single-source.md#Open Questions": 9fc5979d590cdb97
  "scenarios/numbered-heading-grammar-single-source.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/open-questions-are-any-list-item.md": 6260d2e0860b5319
  "scenarios/open-questions-are-any-list-item.md#Behavior": 7de3393a445c5938
  "scenarios/open-questions-are-any-list-item.md#Context": 0e5ebd941961f4dc
  "scenarios/open-questions-are-any-list-item.md#Edge Cases": 40d864b98a642b17
  "scenarios/open-questions-are-any-list-item.md#Open Questions": 9fc5979d590cdb97
  "scenarios/open-questions-are-any-list-item.md#Open-questions-are-any-list-item": cc0ec512842df3e1
  "scenarios/open-questions-are-any-list-item.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/parser-nested-list-continuation.md": f4036d4aa3763d17
  "scenarios/parser-nested-list-continuation.md#Behavior": 331168ed99f08914
  "scenarios/parser-nested-list-continuation.md#Context": 094572a7bdeee051
  "scenarios/parser-nested-list-continuation.md#Edge Cases": 0a6a9394a562a340
  "scenarios/parser-nested-list-continuation.md#Open Questions": 51567fc383af6a9c
  "scenarios/parser-nested-list-continuation.md#Parser-nested-list-continuation": c44ca5857c31c8f4
  "scenarios/parser-nested-list-continuation.md#Resolved Questions": ab3f3391b5a16689
  "scenarios/parser-walker-conventions.md": f4036d4aa3763d17
  "scenarios/parser-walker-conventions.md#Behavior": fd90f4fc59717264
  "scenarios/parser-walker-conventions.md#Context": bbf00d212f4b2928
  "scenarios/parser-walker-conventions.md#Edge Cases": de63c25be8056ee1
  "scenarios/parser-walker-conventions.md#Open Questions": 9fc5979d590cdb97
  "scenarios/parser-walker-conventions.md#Parser-walker-conventions": 63897e4efc6f205c
  "scenarios/parser-walker-conventions.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/primitive-robustness-hardening.md": f4036d4aa3763d17
  "scenarios/primitive-robustness-hardening.md#Behavior": d899afdc1b9bf950
  "scenarios/primitive-robustness-hardening.md#Context": cf8791223b3bcee8
  "scenarios/primitive-robustness-hardening.md#Edge Cases": 9ead5aa2b1934e9d
  "scenarios/primitive-robustness-hardening.md#Open Questions": 9fc5979d590cdb97
  "scenarios/primitive-robustness-hardening.md#Primitive-robustness-hardening": f4e9da42882e7813
  "scenarios/primitive-robustness-hardening.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/project-directory-resolution-chain.md": 6260d2e0860b5319
  "scenarios/project-directory-resolution-chain.md#Behavior": 65de3603e60d74e2
  "scenarios/project-directory-resolution-chain.md#Context": b673a29e58e28833
  "scenarios/project-directory-resolution-chain.md#Edge Cases": 16d2fdedf09f1426
  "scenarios/project-directory-resolution-chain.md#Open Questions": bcccfc1fb1fb2471
  "scenarios/project-directory-resolution-chain.md#Project-directory-resolution-chain": 71aa789a7b9edfd9
  "scenarios/resolve-references-cli-exec-wiring.md": f4036d4aa3763d17
  "scenarios/resolve-references-cli-exec-wiring.md#Behavior": 646a63f6de437bd2
  "scenarios/resolve-references-cli-exec-wiring.md#Context": 622d02c3bf7b748c
  "scenarios/resolve-references-cli-exec-wiring.md#Edge Cases": 2f6024e14d22a93f
  "scenarios/resolve-references-cli-exec-wiring.md#Open Questions": 9fc5979d590cdb97
  "scenarios/resolve-references-cli-exec-wiring.md#Resolve-references-cli-exec-wiring": ca94d59a9530614d
  "scenarios/resolve-references-cli-exec-wiring.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/review-exec-wiring.md": f4036d4aa3763d17
  "scenarios/review-exec-wiring.md#Behavior": 0921df36b6b8c9f5
  "scenarios/review-exec-wiring.md#Context": 97d530deabd09376
  "scenarios/review-exec-wiring.md#Edge Cases": 339dab6005317445
  "scenarios/review-exec-wiring.md#Open Questions": 9fc5979d590cdb97
  "scenarios/review-exec-wiring.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/review-exec-wiring.md#Review-exec-wiring — thread primitive results so `/ductus:review` runs under `ductus exec`": 388ede255f3216f5
  "scenarios/review-runtime-acceleration.md": f4036d4aa3763d17
  "scenarios/review-runtime-acceleration.md#Behavior": 29ab98cdbf8ff7c1
  "scenarios/review-runtime-acceleration.md#Content-ingestion convention (one payload, not multiple large params)": a3eab0b8bdfbb593
  "scenarios/review-runtime-acceleration.md#Context": 28af659b6895dd98
  "scenarios/review-runtime-acceleration.md#Edge Cases": 53b52e32e4d9c468
  "scenarios/review-runtime-acceleration.md#Extension point": 08d851a8c5a3f95b
  "scenarios/review-runtime-acceleration.md#Open Questions": 20edda8881516e4e
  "scenarios/review-runtime-acceleration.md#Primitives": d369137f009abec6
  "scenarios/review-runtime-acceleration.md#Prose-convention tightening (#3 / #4 — applies to every rewritten command)": d99d76cd01262003
  "scenarios/review-runtime-acceleration.md#Resolved Questions": c8580a1d9f4599a0
  "scenarios/review-runtime-acceleration.md#Review-runtime-acceleration — primitives + `performReview` for `/ductus:review`": 10b59c3c23b568fb
  "scenarios/review-runtime-acceleration.md#Tests (comprehensive — concrete and testable per the constitution; never depend on human diligence)": 8ac85c87940c74ca
  "scenarios/review-scope-parse-fidelity.md": f4036d4aa3763d17
  "scenarios/review-scope-parse-fidelity.md#Behavior": e04691431f5be789
  "scenarios/review-scope-parse-fidelity.md#Context": f07d080aa58b50a4
  "scenarios/review-scope-parse-fidelity.md#Edge Cases": f019b681389dba3a
  "scenarios/review-scope-parse-fidelity.md#Open Questions": 9fc5979d590cdb97
  "scenarios/review-scope-parse-fidelity.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/review-scope-parse-fidelity.md#Review-scope-parse-fidelity": 55fe3d5d5db00dca
  "scenarios/routing-ranks-by-claimed-path.md": f4036d4aa3763d17
  "scenarios/routing-ranks-by-claimed-path.md#Behavior": 9d664579ed0addc9
  "scenarios/routing-ranks-by-claimed-path.md#Context": 264d6a51e68eb877
  "scenarios/routing-ranks-by-claimed-path.md#Edge Cases": 2045dab175432f00
  "scenarios/routing-ranks-by-claimed-path.md#Open Questions": 9fc5979d590cdb97
  "scenarios/routing-ranks-by-claimed-path.md#Resolved Questions": 8f951ada2f6cdaa2
  "scenarios/routing-ranks-by-claimed-path.md#Routing-ranks-by-claimed-path": eb8ef9d4c8d2d8b7
  "scenarios/runtime-primitive-structural-bugs.md": f4036d4aa3763d17
  "scenarios/runtime-primitive-structural-bugs.md#Behavior": 82c086389232989b
  "scenarios/runtime-primitive-structural-bugs.md#Bug 1: `append-task` default body uses `title` where it expects a slug": 297ea8ec216123bf
  "scenarios/runtime-primitive-structural-bugs.md#Bug 2: `append-task` numbering hardcoded to `## N.` top-level": 7e0edc410c9784eb
  "scenarios/runtime-primitive-structural-bugs.md#Bug 3: `read-tasks` returns empty when tasks.md is phased": 8956097f990fd211
  "scenarios/runtime-primitive-structural-bugs.md#Bug 4: `check-stuck` measures from the wrong baseline": f7fec4f9c9f82d49
  "scenarios/runtime-primitive-structural-bugs.md#Context": ce01040e86cb0a8d
  "scenarios/runtime-primitive-structural-bugs.md#Edge Cases": 578f0067f45bfa85
  "scenarios/runtime-primitive-structural-bugs.md#Open Questions": 20edda8881516e4e
  "scenarios/runtime-primitive-structural-bugs.md#Resolved Questions": 9f96a043287c169c
  "scenarios/runtime-primitive-structural-bugs.md#Runtime-primitive-structural-bugs": 41ced06691413ffa
  "scenarios/runtime-review-019-hardening.md": f4036d4aa3763d17
  "scenarios/runtime-review-019-hardening.md#Behavior": 6316c3ba286032ff
  "scenarios/runtime-review-019-hardening.md#Context": 1ff2cd57ec68b83c
  "scenarios/runtime-review-019-hardening.md#Edge Cases": cbd5f6fb70d2ef18
  "scenarios/runtime-review-019-hardening.md#Open Questions": 9fc5979d590cdb97
  "scenarios/runtime-review-019-hardening.md#Resolved Questions": 140717fec5f57ecc
  "scenarios/runtime-review-019-hardening.md#Runtime-review-019-hardening": e44b4facb747c4d7
  "scenarios/scaffolding-primitives.md": f4036d4aa3763d17
  "scenarios/scaffolding-primitives.md#Behavior": 811e81af21976dfc
  "scenarios/scaffolding-primitives.md#Context": ecdf902029489574
  "scenarios/scaffolding-primitives.md#Edge Cases": 1ee46fb4422e7ad0
  "scenarios/scaffolding-primitives.md#Open Questions": 9fc5979d590cdb97
  "scenarios/scaffolding-primitives.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/scaffolding-primitives.md#Scaffolding-primitives": 1560e589a58868f2
  "scenarios/scenario-open-question-signal.md": f4036d4aa3763d17
  "scenarios/scenario-open-question-signal.md#Behavior": c6614a2f50072857
  "scenarios/scenario-open-question-signal.md#Context": 29b298a473df6563
  "scenarios/scenario-open-question-signal.md#Edge Cases": 658d3393ecd298c1
  "scenarios/scenario-open-question-signal.md#Open Questions": 20edda8881516e4e
  "scenarios/scenario-open-question-signal.md#Resolved Questions": 7dc1cc1bfc2861e9
  "scenarios/scenario-open-question-signal.md#Scenario-open-question-signal": b43f06f251de4575
  "scenarios/scenario-question-parser-fix.md": f4036d4aa3763d17
  "scenarios/scenario-question-parser-fix.md#Behavior": 29c9e4ff8a95953e
  "scenarios/scenario-question-parser-fix.md#Context": 83ff6b11d123c758
  "scenarios/scenario-question-parser-fix.md#Edge Cases": 30f6bc27437878dc
  "scenarios/scenario-question-parser-fix.md#Open Questions": f7af3fc1755659ec
  "scenarios/scenario-question-parser-fix.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/scenario-question-parser-fix.md#Scenario-question-parser-fix": 931f99521bbf61fe
  "scenarios/severity-is-a-closed-set-not-a-string.md": f4036d4aa3763d17
  "scenarios/severity-is-a-closed-set-not-a-string.md#Behavior": 2389bf9dcaa0ed6a
  "scenarios/severity-is-a-closed-set-not-a-string.md#Context": 4d1859255bc720fa
  "scenarios/severity-is-a-closed-set-not-a-string.md#Edge Cases": 12f16126d549ed73
  "scenarios/severity-is-a-closed-set-not-a-string.md#Open Questions": 9fc5979d590cdb97
  "scenarios/severity-is-a-closed-set-not-a-string.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/severity-is-a-closed-set-not-a-string.md#Severity-is-a-closed-set-not-a-string": d1b3fc040ac32b5d
  "scenarios/skipscanner-inline-code-exemption.md": f4036d4aa3763d17
  "scenarios/skipscanner-inline-code-exemption.md#Behavior": 6939965cb550def7
  "scenarios/skipscanner-inline-code-exemption.md#Context": c51380ac5288812b
  "scenarios/skipscanner-inline-code-exemption.md#Edge Cases": dcc867353f83c4a2
  "scenarios/skipscanner-inline-code-exemption.md#Open Questions": 9fc5979d590cdb97
  "scenarios/skipscanner-inline-code-exemption.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/skipscanner-inline-code-exemption.md#Skipscanner-inline-code-exemption": da57fbccfa088eec
  "scenarios/spec-side-parser-hardening.md": f4036d4aa3763d17
  "scenarios/spec-side-parser-hardening.md#Behavior": d20071511bf8a7f6
  "scenarios/spec-side-parser-hardening.md#Context": 7b58f34b8b6fb9bb
  "scenarios/spec-side-parser-hardening.md#Edge Cases": f4e92a9a3452f26e
  "scenarios/spec-side-parser-hardening.md#Open Questions": 9fc5979d590cdb97
  "scenarios/spec-side-parser-hardening.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/spec-side-parser-hardening.md#Spec-side-parser-hardening": 52c59e3892c00ce4
  "scenarios/specify-routes-before-scaffolding.md": f4036d4aa3763d17
  "scenarios/specify-routes-before-scaffolding.md#Behavior": 9046ca505bc86d9b
  "scenarios/specify-routes-before-scaffolding.md#Context": 0b47293c6bf33e98
  "scenarios/specify-routes-before-scaffolding.md#Edge Cases": 90edc084ac9039f1
  "scenarios/specify-routes-before-scaffolding.md#Open Questions": 9fc5979d590cdb97
  "scenarios/specify-routes-before-scaffolding.md#Resolved Questions": b091a3f2d5b531dd
  "scenarios/specify-routes-before-scaffolding.md#Specify-routes-before-scaffolding": c6dbdd6c9b5d5b82
  "scenarios/the-cli-surface-nothing-pins.md": f4036d4aa3763d17
  "scenarios/the-cli-surface-nothing-pins.md#Behavior": 517f873b45f0e6c7
  "scenarios/the-cli-surface-nothing-pins.md#Context": 459eb4734578eab0
  "scenarios/the-cli-surface-nothing-pins.md#Edge Cases": cabb4c4332258463
  "scenarios/the-cli-surface-nothing-pins.md#Open Questions": 9fc5979d590cdb97
  "scenarios/the-cli-surface-nothing-pins.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/the-cli-surface-nothing-pins.md#The-cli-surface-nothing-pins": d100a862dd541f24
  "scenarios/the-constitutions-registry-validates-its-values.md": f4036d4aa3763d17
  "scenarios/the-constitutions-registry-validates-its-values.md#Behavior": 693daf159678adeb
  "scenarios/the-constitutions-registry-validates-its-values.md#Context": 108d67e1da1b2a67
  "scenarios/the-constitutions-registry-validates-its-values.md#Edge Cases": d3290fc59e16dbe8
  "scenarios/the-constitutions-registry-validates-its-values.md#Open Questions": 9fc5979d590cdb97
  "scenarios/the-constitutions-registry-validates-its-values.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/the-constitutions-registry-validates-its-values.md#The-constitutions-registry-validates-its-values": 83436a898f3e93d8
  "scenarios/the-pi-command-candidate.md": 24fa40bf71f310f7
  "scenarios/the-pi-command-candidate.md#Behavior": 2aa182fb70d0cd32
  "scenarios/the-pi-command-candidate.md#Context": 36b8fa239d02f028
  "scenarios/the-pi-command-candidate.md#Edge Cases": 9a6ebb90d777122d
  "scenarios/the-pi-command-candidate.md#Open Questions": 9fc5979d590cdb97
  "scenarios/the-pi-command-candidate.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/the-pi-command-candidate.md#The-pi-command-candidate": 8ce4802fb2a12b8f
  "scenarios/unchecked-done-when-clause-tally.md": f4036d4aa3763d17
  "scenarios/unchecked-done-when-clause-tally.md#Behavior": d4557a50790a733e
  "scenarios/unchecked-done-when-clause-tally.md#Context": 4b29159d55568799
  "scenarios/unchecked-done-when-clause-tally.md#Edge Cases": 6020d38e0565a57f
  "scenarios/unchecked-done-when-clause-tally.md#Open Questions": 9fc5979d590cdb97
  "scenarios/unchecked-done-when-clause-tally.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/unchecked-done-when-clause-tally.md#Unchecked-done-when-clause-tally": 4836cfd0fc969655
  "scenarios/unreadable-scenario-is-reported.md": f4036d4aa3763d17
  "scenarios/unreadable-scenario-is-reported.md#Behavior": 5ffd0c602a574186
  "scenarios/unreadable-scenario-is-reported.md#Context": 46b8d80792d67693
  "scenarios/unreadable-scenario-is-reported.md#Edge Cases": 90aefc5a30442c5c
  "scenarios/unreadable-scenario-is-reported.md#Open Questions": 9fc5979d590cdb97
  "scenarios/unreadable-scenario-is-reported.md#Resolved Questions": 85ae5c696e0e0b80
  "scenarios/unreadable-scenario-is-reported.md#Unreadable-scenario-is-reported": 7f678e02d44b3ccc
  "scenarios/waiver-processing-order.md": f4036d4aa3763d17
  "scenarios/waiver-processing-order.md#Behavior": 25e01f73114a40c3
  "scenarios/waiver-processing-order.md#Context": cef9e15dc8c7abdc
  "scenarios/waiver-processing-order.md#Edge Cases": e8ad69633d43da41
  "scenarios/waiver-processing-order.md#Open Questions": 9fc5979d590cdb97
  "scenarios/waiver-processing-order.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/waiver-processing-order.md#Waiver-processing-order": 32a41e1a0fcd73bc
  "scenarios/write-boundary-path-normalization.md": f4036d4aa3763d17
  "scenarios/write-boundary-path-normalization.md#Behavior": 0d1f1bc44a80b93d
  "scenarios/write-boundary-path-normalization.md#Context": 3ad395860f50a684
  "scenarios/write-boundary-path-normalization.md#Edge Cases": 25b5ad1691e30b55
  "scenarios/write-boundary-path-normalization.md#Open Questions": 9fc5979d590cdb97
  "scenarios/write-boundary-path-normalization.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/write-boundary-path-normalization.md#Write-boundary-path-normalization": 18432baab9cb2c3b
  "scenarios/write-session-primitive.md": 6260d2e0860b5319
  "scenarios/write-session-primitive.md#Behavior": 100132e56aee4461
  "scenarios/write-session-primitive.md#Context": 057c8cd2ff017ac2
  "scenarios/write-session-primitive.md#Edge Cases": 83553e909e19ed52
  "scenarios/write-session-primitive.md#Open Questions": 9fc5979d590cdb97
  "scenarios/write-session-primitive.md#Resolved Questions": 37a991886b047c84
  "scenarios/write-session-primitive.md#Write-session-primitive": 1fe658d59a0f4f6c
  "scenarios/writecode-boundary-derivation.md": f4036d4aa3763d17
  "scenarios/writecode-boundary-derivation.md#Behavior": fc0bc95a7c8de563
  "scenarios/writecode-boundary-derivation.md#Context": 3480da3ca1b4ff4b
  "scenarios/writecode-boundary-derivation.md#Edge Cases": 8bb948a62e754441
  "scenarios/writecode-boundary-derivation.md#Open Questions": 20edda8881516e4e
  "scenarios/writecode-boundary-derivation.md#Resolved Questions": 285e75188306d789
  "scenarios/writecode-boundary-derivation.md#Writecode-boundary-derivation": 988d467e981b9317
  "scenarios/writecode-payload-bundling.md": 037db3ce16126339
  "scenarios/writecode-payload-bundling.md#Behavior": e72a7064918c9aed
  "scenarios/writecode-payload-bundling.md#Context": b0adb138c2f517fb
  "scenarios/writecode-payload-bundling.md#Edge Cases": 7d4ecc7829332368
  "scenarios/writecode-payload-bundling.md#Open Questions": 9fc5979d590cdb97
  "scenarios/writecode-payload-bundling.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/writecode-payload-bundling.md#Writecode-payload-bundling": 261736dcfb964819
  "scenarios/writecode-payload-canonicalize-paths.md": 037db3ce16126339
  "scenarios/writecode-payload-canonicalize-paths.md#Behavior": 994de01bb7a1947e
  "scenarios/writecode-payload-canonicalize-paths.md#Context": 3793eafcfd54c175
  "scenarios/writecode-payload-canonicalize-paths.md#Edge Cases": 2d6b90b116f31864
  "scenarios/writecode-payload-canonicalize-paths.md#Open Questions": 9fc5979d590cdb97
  "scenarios/writecode-payload-canonicalize-paths.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/writecode-payload-canonicalize-paths.md#Writecode-payload-canonicalize-paths": bb1b2ff6b957301a
  "spec.md": 834df61be356de98
  "spec.md#022 — Deterministic Runtime": 59526c5f91c0de49
  "spec.md#Acceptance Criteria": 9de3192c77cb8482
  "spec.md#Applicable Rules": d8847bb8ee61d088
  "spec.md#Architecture": 2d87a83033453ad1
  "spec.md#Bash script relationships": 8f282eb90564f863
  "spec.md#CI integration": 4680f59708329faa
  "spec.md#Follow-on scenarios": 080847bfe94edae0
  "spec.md#Initial release — six commands": 40da364488900954
  "spec.md#Install policy": cbbfed1054805a4c
  "spec.md#LLM extension points": bc4471bca83050fe
  "spec.md#MCP server": 19f5a6c583823fe8
  "spec.md#Motivation": adc513f89dfb734c
  "spec.md#Non-Goals": ba35f284b7e99061
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Parseable slash command procedures": afb4e3b80aea2d83
  "spec.md#Per-rewrite checklist": 5cbe3f6396168074
  "spec.md#Resolved Questions": 3d45ddfc934ade28
  "spec.md#Slash command rewiring": 27e47c5f99a0b0b8
  "spec.md#Subprocess interpreter": adc280aa8138cf81
  "spec.md#Surface choice by adopter": 45fbeadc4e45e9e1
  "spec.md#Surfaces": 473807f7c4c2d2ac
  "spec.md#The interpreter": a4cc8522c0949f1b
  "spec.md#The primitive library": 4f8adb1342e30ffe
  "spec.md#Without the MCP server": 552d53da54a24914
rule-verdicts:
  BE-ASYNC-001: {verdict: addressed, cite: "plan.md#`fetch-archive` transport"}
  BE-AUTHZ-001: {verdict: addressed, cite: "plan.md#Agent reach: what ductus installs grants only what its steps need"}
  BE-AUTHZ-003: {verdict: addressed, cite: "plan.md#Agent reach: what ductus installs grants only what its steps need"}
  BE-AUTHZ-004: {verdict: addressed, cite: "plan.md#Agent reach: what ductus installs grants only what its steps need"}
  BE-AUTHZ-007: {verdict: addressed, cite: "plan.md#Agent reach: what ductus installs grants only what its steps need"}
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#Contract changes of tasks 77 to 82 and 022's review of 2026-12-05"}
  BE-COORD-002: {verdict: addressed, cite: "plan.md#Release workflow"}
  BE-DATA-001: {verdict: addressed, cite: "plan.md#`fetch-archive` transport"}
  BE-DATA-003: {verdict: addressed, cite: "plan.md#`runtime.yml` CI workflow"}
  BE-DATA-011: {verdict: addressed, cite: "plan.md#`fetch-archive` transport"}
  BE-DATA-013: {verdict: addressed, cite: "plan.md#`runtime.yml` CI workflow"}
  BE-DEPS-001: {verdict: addressed, cite: "plan.md#`runtime.yml` CI workflow"}
  BE-DEPS-002: {verdict: addressed, cite: "plan.md#Dependency pinning, provenance, and upgrades"}
  BE-DEPS-003: {verdict: addressed, cite: "plan.md#Release workflow"}
  BE-DEPS-004: {verdict: addressed, cite: "plan.md#Dependency pinning, provenance, and upgrades"}
  BE-DEPS-005: {verdict: addressed, cite: "plan.md#Dependency pinning, provenance, and upgrades"}
  BE-DEPS-007: {verdict: addressed, cite: "plan.md#`runtime.yml` CI workflow"}
  BE-ERR-002: {verdict: waived, reason: "no error the runtime returns carries a correlation ID, and no MCP tool error a stable code. One `ductus exec` process walks one command for the host holding its pipes and halts at its first `error` envelope (`runtime/src/interpreter/mod.rs`' module docs), so the pipe correlates the error, as `request-id` correlates each `llm-request` and `gate-confirm` with its response (the data model's *JSON-over-stdio protocol*). Over MCP a primitive's error is the text of a `CallToolResult` with `isError` set, which rmcp's `IntoCallToolResult` makes of the tool's `Err` (`runtime/src/mcp/server.rs`) and which has no code field, its response correlated by the request's JSON-RPC `id`. The entry decides the rule as a whole, as every entry does, while the `error` envelope still carries a stable `code` and a `message` (the agent's recommendation, adopted by the operator, 2026-12-09)", decided-by: "andy@stone.dev", decided-at: "2026-12-10T14:08:53Z"}
  BE-ERR-004: {verdict: addressed, cite: "data-model.md#Outbound (runtime → host) messages"}
  BE-ERR-005: {verdict: addressed, cite: "plan.md#Agent reach: what ductus installs grants only what its steps need"}
  BE-INPUT-001: {verdict: addressed, cite: "data-model.md#`writeCode`"}
  BE-INPUT-002: {verdict: addressed, cite: "scenarios/writecode-payload-bundling.md#Behavior"}
  BE-INPUT-003: {verdict: addressed, cite: "plan.md#Trade-offs"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Path arguments: a lexical screen, then canonical containment"}
  BE-INPUT-006: {verdict: addressed, cite: "plan.md#Path arguments: a lexical screen, then canonical containment"}
  BE-INPUT-007: {verdict: addressed, cite: "plan.md#`fetch-archive` transport"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#Dependency selection"}
  BE-INPUT-010: {verdict: addressed, cite: "scenarios/apply-manifest-substitution-contract.md#Edge Cases"}
  BE-INPUT-011: {verdict: addressed, cite: "plan.md#Dependency selection"}
  BE-INPUT-016: {verdict: addressed, cite: "plan.md#`fetch-archive` transport"}
  BE-LOCK-001: {verdict: addressed, cite: "plan.md#Compare before persist"}
  BE-LOCK-002: {verdict: addressed, cite: "plan.md#Compare before persist"}
  BE-LOG-002: {verdict: addressed, cite: "plan.md#Dependency selection"}
  BE-LOG-005: {verdict: addressed, cite: "data-model.md#Notes"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "data-model.md#Request bodies past the read size"}
  BE-PAYLOAD-002: {verdict: addressed, cite: "data-model.md#`read-spec` — parse spec frontmatter and body sections"}
  BE-RACE-001: {verdict: addressed, cite: "plan.md#MCP surface: one tool per primitive, no orchestration tools"}
  BE-RACE-002: {verdict: addressed, cite: "plan.md#MCP surface: one tool per primitive, no orchestration tools"}
  BE-RACE-003: {verdict: addressed, cite: "data-model.md#`create-feature` — scaffold the next feature directory"}
  BE-REPR-001: {verdict: addressed, cite: "data-model.md#Notes"}
  BE-REPR-002: {verdict: finding, tier: should, at: "data-model.md#Outbound (runtime → host) messages", message: "The protocol's JSON contract names no casing convention for enum values and specs/system.md declares none; field names are kebab-case throughout, but enum values mix camelCase (extension-point identifiers like writeCode), lower-kebab-case (message types, severities, error codes, outcomes) and upper-case (ReReadSeverity MUST/SHOULD/NOTE)."}
  BE-RETRY-001: {verdict: addressed, cite: "plan.md#Release workflow"}
  BE-RETRY-003: {verdict: finding, tier: should, at: "plan.md#Release workflow", message: "verify-installer's retry honors a numeric Retry-After as the minimum wait but states that an HTTP-date Retry-After is not parsed and the jittered wait applies, which can be shorter than the delay the server named, so the SHOULD to wait at least the Retry-After delay is committed to for one RFC 9110 form only, with no stated reason or waiver for the other."}
  BE-SCHEMA-002: {verdict: addressed, cite: "plan.md#Project layout: single Rust crate at `runtime/`"}
  BE-TIMEOUT-001: {verdict: waived, reason: "`ductus exec`'s waits for an `llm-response` or a `gate-response` are on the host that spawned the runtime and holds both of its pipes, and a gate waits on a person, so no bound fits either wait; the walk ends when the host closes stdin, which `read_envelope` reports as the end of input (owner decision, 2026-11-19)", decided-by: "andy@stone.dev", decided-at: "2026-11-19T17:20:03Z"}
  BE-TIMEOUT-002: {verdict: addressed, cite: "plan.md#`fetch-archive` transport"}
  BE-TXN-002: {verdict: addressed, cite: "plan.md#Compare before persist"}
  BE-TXN-004: {verdict: addressed, cite: "plan.md#Compare before persist"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#Agent reach: what ductus installs grants only what its steps need"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#Trade-offs"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#Trade-offs"}
  CFG-CONST-004: {verdict: addressed, cite: "plan.md#Path arguments: a lexical screen, then canonical containment"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#`fetch-archive` transport"}
  CFG-ENV-003: {verdict: addressed, cite: "scenarios/the-constitutions-registry-validates-its-values.md#Behavior"}
  CFG-ENV-004: {verdict: addressed, cite: "plan.md#Release workflow"}
  CFG-ENV-006: {verdict: addressed, cite: "plan.md#Dependency selection"}
  CFG-ENV-007: {verdict: addressed, cite: "plan.md#Path arguments: a lexical screen, then canonical containment"}
  CFG-ENV-008: {verdict: addressed, cite: "data-model.md#Request bodies past the read size"}
  CFG-ENV-010: {verdict: addressed, cite: "plan.md#Versioning: built-in from `Cargo.toml`"}
  CFG-ENV-012: {verdict: addressed, cite: "plan.md#MCP surface: one tool per primitive, no orchestration tools"}
  CFG-ENV-013: {verdict: addressed, cite: "plan.md#`runtime.yml` CI workflow"}
  QUAL-CLAIM-001: {verdict: addressed, cite: "data-model.md#`writeCode`"}
  QUAL-DELEG-001: {verdict: addressed, cite: "scenarios/numbered-heading-grammar-single-source.md#Behavior"}
  QUAL-GROUND-001: {verdict: addressed, cite: "plan.md#Agent reach: what ductus installs grants only what its steps need"}
  SEC-DATA-001: {verdict: addressed, cite: "plan.md#`runtime.yml` CI workflow"}
  SEC-DEPS-001: {verdict: addressed, cite: "plan.md#Release workflow"}
  SEC-LOG-001: {verdict: addressed, cite: "plan.md#Dependency selection"}
rules-judged: 305
rules-carried: 2
blocking: false
dispositions:
  fixed: 16
  deferred: 0
  waived: 9
  undispositioned: 0
decisions:
  - key: scenario-consistency — scenario done-when-authoring-forms.md has no task in tasks.md and never had one in its history
    outcome: waived
    reason: "written after the fact for behavior shipped in the same commit (959d897d, fix(022): recognize all done-when authoring forms in read-tasks); implemented and tested, read_tasks.rs recognizes_all_done_when_authoring_forms (operator decision, 2026-10-16)"
    decided-at: 2026-10-16T02:59:11Z
    decided-by: andy@stone.dev
  - key: scenario-consistency — scenario scenario-question-parser-fix.md has no task in tasks.md and never had one in its history
    outcome: waived
    reason: written after the fact to record shipped scenario-open-question work (f43818d1); implemented and tested, read_spec.rs parse_open_questions with commented_out_example_questions_are_not_counted, fenced_questions_are_not_counted and every_placeholder_is_skipped_even_as_a_bullet (operator decision, 2026-10-16)
    decided-at: 2026-10-16T02:59:11Z
    decided-by: andy@stone.dev
  - key: "rule-assessment — BE-REPR-002: The protocol's JSON contract names no casing convention for enum values and specs/system.md declares none; field names are kebab-case throughout, but enum values mix camelCase (extension-point identifiers like writeCode), lower-kebab-case (message types, severities, error codes, outcomes) and upper-case (ReReadSeverity MUST/SHOULD/NOTE)."
    outcome: waived
    reason: "SHOULD tier and advisory: each casing is a closed set with its own readers, which `data-model.md` names shape by shape: extension-point names camelCase as the `<!-- llm:… -->` markers in command sources spell them (`assessSpecQuality`, `writeCode`), message types, severities, error codes and outcomes lower-kebab-case, and `ReReadSeverity`'s `MUST`, `SHOULD` and `NOTE` the severity bar a fix round's brief states; renaming any of them is a breaking change to the exec protocol for no reader, and `specs/system.md` declares no convention to follow"
    decided-at: 2026-11-29T21:08:57Z
    decided-by: rule
  - key: artifact-size — `specs/022-deterministic-runtime/plan.md` is 141617 bytes, 3 read pages at the 50000-byte read size
    outcome: waived
    reason: 022's plan and data model are the design record of the runtime core and its shared surfaces; prune-plan finds no section outside the design record, and no slice of 022 can reach done on its own to split off, so each reader reads them in parts by offset, as this run's judges did
    decided-at: 2026-12-05T21:24:52Z
    decided-by: rule
  - key: artifact-size — `specs/022-deterministic-runtime/data-model.md` is 78556 bytes, 2 read pages at the 50000-byte read size
    outcome: waived
    reason: 022's plan and data model are the design record of the runtime core and its shared surfaces; prune-plan finds no section outside the design record, and no slice of 022 can reach done on its own to split off, so each reader reads them in parts by offset, as this run's judges did
    decided-at: 2026-12-05T21:24:52Z
    decided-by: rule
  - key: "grounding — §Agent reach, 'Bare Edit and Write' bullet: the '3.4% of edits (8,591 Edit and Write calls in 201 of this repository's session transcripts' figure names its population but says its query is 'not restated here', so its method is not re-derivable."
    outcome: waived
    reason: the plan names the figure an estimate and says its query is not restated; the 201 session transcripts it counted are a per-user store outside this repository, so no method the repository could hold re-derives the count, and naming a query now would invent the one used
    decided-at: 2026-12-05T21:24:52Z
    decided-by: rule
  - key: "grounding — §Release workflow, job-timeout paragraph: 'Measured 2026-10-21 by a query not restated here, the longest runs were 15.2 minutes for the build and test' gives units and population (15 recent runs) but no method, since the query is not restated."
    outcome: waived
    reason: a dated measurement that states its population (each job's 15 most recent runs) and its units, from which the job timeouts were sized; the query was not recorded, so naming one now would assert a method not used, and the sizing rule beside it (four times the longest successful run, rounded up to five minutes, never under ten) is what a re-measure applies
    decided-at: 2026-12-05T21:24:52Z
    decided-by: rule
  - key: "rule-assessment — BE-RETRY-003: verify-installer's retry honors a numeric Retry-After as the minimum wait but states that an HTTP-date Retry-After is not parsed and the jittered wait applies, which can be shorter than the delay the server named, so the SHOULD to wait at least the Retry-After delay is committed to for one RFC 9110 form only, with no stated reason or waiver for the other."
    outcome: waived
    reason: "an advisory SHOULD on one CI step: verify-installer retries one download of the release's own asset, so no shared downstream depends on the wait; an HTTP-date Retry-After falls back to the jittered backoff, which FETCH_ATTEMPTS bounds, and the plan states that exception where a reader meets it; parsing the date form in the shell step is no mechanical edit"
    decided-at: 2026-12-05T21:24:52Z
    decided-by: rule
  - key: artifact-size — `specs/022-deterministic-runtime/spec.md` is 51966 bytes, 2 read pages at the 50000-byte read size
    outcome: waived
    reason: 022's spec states the runtime core's contract and its shared surfaces' criteria, 1,966 bytes past the read size since task 82's departure entry; no slice of 022 can reach done on its own to split off, so each reader reads it in parts by offset, as this run's judges did
    decided-at: 2026-12-10T15:17:47Z
    decided-by: rule
---

# Analysis — 022-deterministic-runtime

## Summary

0 hard-fail, 0 blocking, 9 advisory; not blocking. 81 unexamined target(s). Dispositions: 16 fixed, 0 deferred, 9 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- scenario-consistency — scenario done-when-authoring-forms.md has no task in tasks.md and never had one in its history; append the task that implements it — `specs/022-deterministic-runtime/scenarios/done-when-authoring-forms.md` — **waived**: written after the fact for behavior shipped in the same commit (959d897d, fix(022): recognize all done-when authoring forms in read-tasks); implemented and tested, read_tasks.rs recognizes_all_done_when_authoring_forms (operator decision, 2026-10-16)
- scenario-consistency — scenario scenario-question-parser-fix.md has no task in tasks.md and never had one in its history; append the task that implements it — `specs/022-deterministic-runtime/scenarios/scenario-question-parser-fix.md` — **waived**: written after the fact to record shipped scenario-open-question work (f43818d1); implemented and tested, read_spec.rs parse_open_questions with commented_out_example_questions_are_not_counted, fenced_questions_are_not_counted and every_placeholder_is_skipped_even_as_a_bullet (operator decision, 2026-10-16)
- artifact-size — `specs/022-deterministic-runtime/spec.md` is 51966 bytes, 2 read pages at the 50000-byte read size — `specs/022-deterministic-runtime/spec.md` — **waived**: 022's spec states the runtime core's contract and its shared surfaces' criteria, 1,966 bytes past the read size since task 82's departure entry; no slice of 022 can reach done on its own to split off, so each reader reads it in parts by offset, as this run's judges did (decided by the rule)
- artifact-size — `specs/022-deterministic-runtime/plan.md` is 142474 bytes, 3 read pages at the 50000-byte read size — `specs/022-deterministic-runtime/plan.md` — **waived**: 022's plan and data model are the design record of the runtime core and its shared surfaces; prune-plan finds no section outside the design record, and no slice of 022 can reach done on its own to split off, so each reader reads them in parts by offset, as this run's judges did (decided by the rule)
- artifact-size — `specs/022-deterministic-runtime/data-model.md` is 79802 bytes, 2 read pages at the 50000-byte read size — `specs/022-deterministic-runtime/data-model.md` — **waived**: 022's plan and data model are the design record of the runtime core and its shared surfaces; prune-plan finds no section outside the design record, and no slice of 022 can reach done on its own to split off, so each reader reads them in parts by offset, as this run's judges did (decided by the rule)
- grounding — §Release workflow states the longest job runs 'measured 2026-10-21 by a query not restated here' (15.2, 8.4, 4.0, 3.6, 2.0, 1.5, 1.4 minutes), a measurement whose query is neither named nor cited, so it cannot be re-derived. — `specs/022-deterministic-runtime/plan.md` — **waived**: a dated measurement that states its population (each job's 15 most recent runs) and its units, from which the job timeouts were sized; the query was not recorded, so naming one now would assert a method not used, and the sizing rule beside it (four times the longest successful run, rounded up to five minutes, never under ten) is what a re-measure applies (decided by the rule)
- grounding — §Agent reach (the Bare Edit and Write bullet) states '8,591 Edit and Write calls in 201 of this repository's session transcripts ... counted for task 18 by a query not restated here', a count whose query is not named; the text labels it an estimate, but the transcripts are outside the repository. — `specs/022-deterministic-runtime/plan.md` — **waived**: the plan names the figure an estimate and says its query is not restated; the 201 session transcripts it counted are a per-user store outside this repository, so no method the repository could hold re-derives the count, and naming a query now would invent the one used (decided by the rule)
- rule-assessment — BE-REPR-002: The protocol's JSON contract names no casing convention for enum values and specs/system.md declares none; field names are kebab-case throughout, but enum values mix camelCase (extension-point identifiers like writeCode), lower-kebab-case (message types, severities, error codes, outcomes) and upper-case (ReReadSeverity MUST/SHOULD/NOTE). — `specs/022-deterministic-runtime/data-model.md` — **waived**: SHOULD tier and advisory: each casing is a closed set with its own readers, which `data-model.md` names shape by shape: extension-point names camelCase as the `<!-- llm:… -->` markers in command sources spell them (`assessSpecQuality`, `writeCode`), message types, severities, error codes and outcomes lower-kebab-case, and `ReReadSeverity`'s `MUST`, `SHOULD` and `NOTE` the severity bar a fix round's brief states; renaming any of them is a breaking change to the exec protocol for no reader, and `specs/system.md` declares no convention to follow (decided by the rule)
- rule-assessment — BE-RETRY-003: verify-installer's retry honors a numeric Retry-After as the minimum wait but states that an HTTP-date Retry-After is not parsed and the jittered wait applies, which can be shorter than the delay the server named, so the SHOULD to wait at least the Retry-After delay is committed to for one RFC 9110 form only, with no stated reason or waiver for the other. — `specs/022-deterministic-runtime/plan.md` — **waived**: an advisory SHOULD on one CI step: verify-installer retries one download of the release's own asset, so no shared downstream depends on the wait; an HTTP-date Retry-After falls back to the jittered backoff, which FETCH_ATTEMPTS bounds, and the plan states that exception where a reader meets it; parsing the date form in the shell step is no mechanical edit (decided by the rule)

## Deferred to other specs

*None.*

## Waived rules

- BE-ERR-002 (MUST) — no error the runtime returns carries a correlation ID, and no MCP tool error a stable code. One `ductus exec` process walks one command for the host holding its pipes and halts at its first `error` envelope (`runtime/src/interpreter/mod.rs`' module docs), so the pipe correlates the error, as `request-id` correlates each `llm-request` and `gate-confirm` with its response (the data model's *JSON-over-stdio protocol*). Over MCP a primitive's error is the text of a `CallToolResult` with `isError` set, which rmcp's `IntoCallToolResult` makes of the tool's `Err` (`runtime/src/mcp/server.rs`) and which has no code field, its response correlated by the request's JSON-RPC `id`. The entry decides the rule as a whole, as every entry does, while the `error` envelope still carries a stable `code` and a `message` (the agent's recommendation, adopted by the operator, 2026-12-09) — decided by `andy@stone.dev` at `2026-12-10T14:08:53Z`
- BE-TIMEOUT-001 (MUST) — `ductus exec`'s waits for an `llm-response` or a `gate-response` are on the host that spawned the runtime and holds both of its pipes, and a gate waits on a person, so no bound fits either wait; the walk ends when the host closes stdin, which `read_envelope` reports as the end of input (owner decision, 2026-11-19) — decided by `andy@stone.dev` at `2026-11-19T17:20:03Z`

## Contradictions

*None.*

## Unexamined targets

- anchor-target-unjudgeable: 3
- never-existed: 12
- not-a-live-claim: 8
- root-absent: 53
- ships-to-adopter: 5

## Fixed in this run

- grounding — §Motivation states `/ductus:target` and `/ductus:status` are '100% deterministic' as fact about existing commands, with no citation or assumption marker (the hedge covers only the analyze count and the minutes estimates). — `specs/022-deterministic-runtime/spec.md` — **fixed** (decided by the rule)
- grounding — §Motivation states every `/ductus:implement` gate, checkbox update, boundary derivation and status transition 'is deterministic' as fact about the existing command, with no citation or assumption marker. — `specs/022-deterministic-runtime/spec.md` — **fixed** (decided by the rule)
- grounding — §Resolved Questions, 'Per-command opt-out', states the only opt-out mechanisms are the host's MCP client configuration and `[runtime] path` ('no env var, config section, CLI flag or per-command annotation'), a claim about existing code with no file or symbol cited. — `specs/022-deterministic-runtime/spec.md` — **fixed** (decided by the rule)
- grounding — §Fixture-based integration testing states that updating goldens uses a `BLESS=1` env var and that CI runs without it, a claim about the existing test harness citing no file or symbol. — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- grounding — §Dependency selection states `regex` has 'limited use in lints' and that 'the bulk of matching is structural via pulldown-cmark events', a claim about existing code with no file or symbol cited. — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- grounding — §Trade-offs, 'Cargo workspace' entry, states 'the boundary between primitive logic and CLI args is already small', a descriptive claim about the existing code with no citation or assumption marker. — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- grounding — §Bash script relationships: 'in this repository, `/{project}:analyze` runs `scripts/gen-help-tables.sh` through it' carried no citation to the source that grounds it (framework/commands/analyze.md Scope Boundaries: 'May invoke `scripts/gen-help-tables.sh --dry-run` to surface generator drift') — `specs/022-deterministic-runtime/spec.md` — **fixed** (decided by the rule)
- grounding — §Dependency selection: '`walkdir` — `derive-boundary` and lint primitives need recursive directory walks.' carried no citation to the source that grounds it (FALSE as written: derive_boundary.rs uses git2, not walkdir. WalkDir is used in runtime/src/primitives/enforce_manifest.rs, rewrite_spec_links.rs and analyze_subjects.rs) — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- grounding — §Dependency selection: 'Observability is a single function in `src/io.rs` that writes one JSON object per line.' carried no citation to the source that grounds it (runtime/src/io.rs `write_envelope` (serde_json::to_string plus newline) and `warn`) — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- grounding — §Dependency selection: 'no shell-out to `git`, which would couple the runtime to system git on PATH' carried no citation to the source that grounds it (runtime/src/primitives/derive_boundary.rs `use git2::{Repository, Sort}`; every `Command::new("git")` under runtime/src sits in a `#[cfg(test)]` module (check_unreviewed_code.rs from line 1114, rule_verdicts.rs)) — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- grounding — §Project layout: single Rust crate at `runtime/`: '`schemars` derives each JSON Schema from these types at runtime' carried no citation to the source that grounds it (runtime/Cargo.toml `schemars = "1"`; `#[derive(... JsonSchema)]` in runtime/src/schema/procedure.rs; `tool_input_schemas` in runtime/src/mcp/server.rs) — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- grounding — §`runtime.yml` CI workflow: '`framework-checks.yml` builds it for the derivation primitives' carried no citation to the source that grounds it (.github/workflows/framework-checks.yml comment 'The two frontmatter derivations are runtime primitives since spec' and its pinned-toolchain step) — `specs/022-deterministic-runtime/plan.md` — **fixed** (decided by the rule)
- scenario-consistency — scenarios/coverage-residue-cleanup.md (context): Context opens 'Two smaller findings' but lists three bullets (dead primitives, exec-path narrowing, merge-permissions single-format note). — `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md` — **fixed** (decided by the rule)
- scenario-consistency — scenarios/runtime-primitive-structural-bugs.md (context): Context says 'Three MCP primitives' then names four (append-task, create-scenario, read-tasks, check-stuck), and create-scenario has none of the four bugs. — `specs/022-deterministic-runtime/scenarios/runtime-primitive-structural-bugs.md` — **fixed** (decided by the rule)
- scenario-consistency — scenarios/runtime-primitive-structural-bugs.md (behavior): Its Resolved Question says slug is 'optional and ignored' when body is supplied, which append-task-honours-slug-with-explicit-body overturned; Behavior and its resolution no longer agree with the sibling scenario. — `specs/022-deterministic-runtime/scenarios/runtime-primitive-structural-bugs.md` — **fixed** (decided by the rule)
- scenario-consistency — scenarios/extension-request-hygiene.md (behavior): The writeSpecBody bullet leaves the requirement undecided ('populate the fields, or the data model is amended to drop them — one of the two'), so Behavior does not state a single required outcome. — `specs/022-deterministic-runtime/scenarios/extension-request-hygiene.md` — **fixed** (decided by the rule)

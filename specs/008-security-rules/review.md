---
spec: 008-security-rules
last-run: 2026-12-08T19:48:57Z
reviewed-against: 95e28585a2c6b7257fd12360fb5de35a4bf570a8
diff-base: 609e11bd23e94ef4c0b04474531b41aa9e5de304
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 16
scope: 19
unread:
  - runtime/CHANGELOG.md
  - runtime/src/schema/descriptions.rs
  - runtime/src/schema/primitives.rs
excluded: 438
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: 3ac5f601393266feb56b35053c47ab17d9f7ce965c8b4633b5701d9df525c914
  scenarios/a-cache-partition-is-purged-when-the-session-ends.md: 482b7e2099f5bae522f49820d1830f6cc99d5afeb41ff2ed2cfff756910ef535
  scenarios/a-custom-credential-header-does-not-follow-a-redirect.md: 2c25f447f5731eb05192956205e08b600cc355376fd35492fc47573d2ebe0b2f
  scenarios/a-statement-carries-one-obligation-keyword.md: d4a0ce6b40a3aae1ae732295938b10eaf8cf798f60788ae0b9821941bcd455b7
  scenarios/a-throwaway-credential-owes-no-revocation-path.md: 255adbbe25663fa352e74fa91395fa8c8971c882ffddf52c0afe7c2703825a9d
  scenarios/an-absent-origin-on-a-cookie-connection-is-flagged.md: c8eaad9079d0165017055265c821745084c7c448be8e742132702422d5283499
  scenarios/an-operator-proxy-is-the-fetch-trust-boundary.md: db3d868a816c78dd41f62dd5bb08b44da41e0d694ea28097e8de53dcba753011
  scenarios/be-deps-005-flags-what-its-statement-requires.md: f8ac2b621a3cdfb580d1499f4739ad6ef9412f4fe4d74a8106a5ce0941dc7493
  scenarios/be-err-001-flags-what-its-statement-requires.md: 7db4fa9b4907d59b39c5f7f6415fc5e02afd7b3e195dfe813d1e4f4f150a2566
  scenarios/independent-review-findings-await-the-owner.md: 356a0ea3225449ddeff7e75966ade95c35af36f83e3187baf9ca05db8eed5c30
  scenarios/rules-are-as-short-as-their-required-content.md: a8035c71e16d8f49dea58385a6c99c1e0c569cc2a2d50faa65f0ba7dc0877677
  scenarios/security-rules-flag-what-their-sources-support.md: 06bd4aeb2c2ce217df0452da7d6310ed4247b6572296fbfcdbeddd99c427f6f8
  scenarios/single-host-appliance-rule-fit.md: 8f352bb3397cb2ccd81c841a72c74a19f6f125f8171485948969d337b1441a14
  scenarios/the-tag-check-reads-every-entry-above-the-newest-version.md: 9996dcc1c45968e29903cd2d1c85f9e5b8169d5a4581ef3a412543112ab65d0a
  scenarios/x-frame-options-carries-one-strength.md: 4de3a89ad6be15fd1518269432c74dc19f365f60b077564b642632f728cecea4
criteria-judged: 28
criteria-met: 28
criteria-verdicts:
  - label: AC1
    digest: b4d09fa7c145f62be251e9ca3f8c2b301cd6538d46af68e6494294d48be039c3
  - label: AC2
    digest: cabce85d72d75007ddb7adb8220beedadf423c7bf431ff55cfe36612eca0d508
  - label: AC3
    digest: 686cd8d2edc031ef0978942ecd2a0b6fde996eb94f9db4ab887e1180941c6bf5
  - label: AC4
    digest: a8efad0b674277e744889cb038379de81de0bf5c7898cdf97a0f5c281a52674c
  - label: AC5
    digest: c9965486b58795d539d5250687efec00b3b01e896afe169125078132d8caafda
  - label: AC6
    digest: 532dc30c596fc3f7e87e03b04edd580c9248608f390341fe95e76d9f08760fc3
  - label: AC7
    digest: e420a2d39fb5082d1ec0488ce237e92aa8d5c28b64ee1f88127f66ba3a5190dc
  - label: AC8
    digest: 3b87d77d1ef6ded42149adcdc51da4088e4e62a5bcd1a83a2a9a7734c626c7db
  - label: AC9
    digest: 81a8549a522954c99351d2b94ec4eba31cf946f704af2e444f42ea6b4f4e5916
  - label: AC10
    digest: 119afdaf7e3aa75e18ca129f25e7e4cf28030ecbf41fb36c574c6c99ccd0452c
  - label: AC11
    digest: 6714297c571183bf5078f5c695991864643b5d5d2baec8647f654ff93fea08e6
  - label: AC12
    digest: bef424f509ad791b6b03517943d26e3e1aa9ab11fe0be5fde715016bd33a9c8d
  - label: AC13
    digest: 8d13f6ae853e453b6c9df2a60105f192f41450de19526a2e0ab80b620e8c6297
  - label: AC14
    digest: a37593eb5dbfc8f96cf0f0143680788e7bcaf8837318e70e7895d1e1040c42d1
  - label: AC15
    digest: f208034be72f0cba47d97dfe484709fa0e344da46dc180ae96b0782b5a8e0ecd
  - label: AC16
    digest: 7b344e1695e811aed5fe45c572a58c3d0f465f90d9358999c069263141faac8a
  - label: AC17
    digest: 987a7132b8338980e7081af9f3270ac5636998074a73324a60cd6044c163fe98
  - label: AC18
    digest: 952ed7971b94dfa8ff24090549a9a90a0eb952d8326c7cb5ccac36788ea07444
  - label: AC19
    digest: 3e2677aaffa390a1dbb5136102f4f08c6531ee4d753b8e3e2c3a49d591708e42
  - label: AC20
    digest: 308e8ed9d279071db0925ab0062112dbbfe755efa088b9f36395c7078892324f
  - label: AC21
    digest: 15af43f4da9954d57b97229ac411ffda847ff83f0c5124a07dbfa3880d6cdf7d
  - label: AC22
    digest: 7ac3e85d4cc741296ef12b94d9ccfadd5f601cc072d3af426666b0f522959534
  - label: AC23
    digest: e664d67684d43efd8ac8a948e27e1d203841c8dc40d90f9e592db1aa29afd25d
  - label: AC24
    digest: bb6c0595e9c95a31fe1c7e44a9414129459b2e0b044aefe2947e3d5feef2ee79
  - label: AC25
    digest: 86a8c11b60f3b381a01754d3f1d0852ca2c8fdcf118509bcab1e439254d54222
  - label: AC26
    digest: 1a9515351ff33d8ea20946f4c2fa11a80063862b4ec2f58e3b6fe3425348d52f
  - label: AC27
    digest: e8fc9f0f67de214d45a6c0264bc696a35ff3b3f3b766f8e5f5bf1706ba3b4b1f
  - label: AC28
    digest: 4fad35e992db5210370122d09d2a41bc182cf0cc5bbe4d08506a3cec1ce9808d
blocking: false
dispositions:
  fixed: 7
  deferred: 0
  waived: 29
  undispositioned: 0
decisions:
  - key: "security: BE-API-015's handshake-URL MUST NOT also bars a CSRF token there, which the OWASP WebSocket Security Cheat Sheet suggests sending in the handshake — `framework/rules/security-backend.md`"
    outcome: waived
    reason: the owner's 2026-10-20 answer keeps every token out of the handshake URL, following the same cheat sheet's advice against tokens in URL query strings; (a)'s Origin allowlist is the handshake's cross-site defense, and a CSRF token can still be checked in the first message
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: the pre-signed-URL MAY covers object storage only, so another signed-URL scheme, a CDN's or an application's own HMAC-signed link, falls under BE-API-013 and FE-STORAGE-003 — `framework/rules/security-backend.md`"
    outcome: waived
    reason: the owner's 2026-10-20 answer scoped the MAY to a pre-signed URL for one object and one method; whether other signed-URL schemes fit that scope is a new decision
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: BE-AUTHN-007's Verification asks for legitimate-recovery paths during lockout, which its Statement does not name — `framework/rules/security-backend.md`"
    outcome: waived
    reason: no flag condition fires on its absence; adding it to the MUST or removing it changes scope, and no accuracy defect requires either
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "security: BE-AUTHN-018's newer-token invalidation would cancel a code issued by one method when a code by another is issued in the same recovery — `framework/rules/security-backend.md`"
    outcome: waived
    reason: a recovery that verifies the first code before issuing the second complies, since the first is already used; NIST SP 800-63B-4 sets no invalidation across codes and nothing in BE-AUTHN-018 forbids that order
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-005, widened to every source, does not say whether a value read from several sources is range-checked as resolved or at each source — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: the value validated at startup is the one CFG-ENV-007's resolution yields, the reading CFG-ENV-003 states for presence, and no spec here reads a ranged value from two sources
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: configuration-cross.md's header names only analyze as enforcing it; which review pass applies the file is open — `framework/rules/configuration-cross.md`"
    outcome: deferred
    target: specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: FE-SEMHTML-001 and FE-ARIA-001 both forbid a div with role=button — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: consistent overlap of two MUSTs with no contradiction; consolidating them changes rule ownership, which 069's clarify owns
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: FE-KBD-002 and FE-CONTRAST-001 both require 3:1 for focus indicators — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: the owner decided FE-KBD-002's MUST carries the 3:1 ratio (069 Resolved Questions, 2026-10-19); the overlap is consistent
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: accessibility-frontend.md's first header paragraph is long — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: style only; the content is accurate, and 069's first open question owns what the header claims about conformance
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: FE-STORAGE-006 confines its Cache API MUST to service-worker code — `framework/rules/security-frontend.md`"
    outcome: waived
    reason: the rule is accurate as scoped; widening a MUST to page scripts is a new requirement for the owner, not an accuracy defect
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: BE-REPR-001's Verification names specs/system.md for the API-wide representation — `framework/rules/api-backend.md`"
    outcome: waived
    reason: the Statement's one representation across the API needs a declared one to be checkable; the Verification names where it is declared
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: BE-AUTHN-010's factor list reads as closed — `framework/rules/security-backend.md`"
    outcome: waived
    reason: the sentence carries no obligation keyword and the Verification enforces MFA presence, the SMS-sole ban and no skip path, consistent with BE-AUTHN-021; whether push is acceptable is a substantive owner change
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: security-backend.md's header lists its categories in a different order from its sections — `framework/rules/security-backend.md`"
    outcome: waived
    reason: the category set matches; no artifact specifies the order, and the header matches 008's data-model table order
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: BE-COORD-001's Verification asks a plan to say whether a lock guards correctness or efficiency — `framework/rules/concurrency-backend.md`"
    outcome: waived
    reason: the Statement's MAY turns on that classification; the Verification asks for exactly the fact it needs
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: BE-QUERY-004, BE-POOL-005 and BE-TXN-004 repeat PostgreSQL background sentences — `framework/rules/performance-backend.md`"
    outcome: waived
    reason: the repeated sentences are accurate and not contradictory; each rule stands alone
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: concurrency, observability, reliability, quality and configuration section titles are sentence case — `framework/rules/concurrency-backend.md`"
    outcome: waived
    reason: 017's and 036's data models record their files' category names in sentence case (017 task 38, an owner decision); 008's title-case bullet describes the security files
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: 008's first resolved question reasons from CI gating — `specs/008-security-rules/spec.md`"
    outcome: waived
    reason: a resolved question records the reasoning at the time; rewriting it records a fiction
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: BE-AUTHN-018 (d)'s 'asking the user instead does not comply' is stricter than its OWASP source, a reason only its pre-cut Rationale recorded — `framework/rules/security-backend.md`"
    outcome: waived
    reason: The rule format states no reason for a Statement (scenario rules-are-as-short-as-their-required-content, owner, 2026-10-28), and the cut kept (d)'s obligation; recording why a rule is stricter than its source is a new record of the kind 008 task 43's first item made by an owner's call.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: external claims in the authentication and credential rules have no fetched copy to re-check them against: Go net/http and crypto/tls, Python requests, RFC 7143, the Amazon EBS encryption guide, and OWASP's Authentication, Forgot Password and CSRF Prevention cheat sheets — `framework/rules/security-backend.md`"
    outcome: waived
    reason: Each was fetched and cited when its rule was written, or kept verbatim by the cut, which rewords no claim from recall (scenario rules-are-as-short-as-their-required-content); re-fetching every source is outside the passes, and the Summary names these as not re-checked.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: BE-ERR-002's Verification reaches a request-response protocol a process serves over its stdio, while AGENTS.md's gotcha says BE-ERR-002's correlation ID never fires against the runtime and an MCP tool error carries no code — `AGENTS.md`"
    outcome: deferred
    target: specs/022-deterministic-runtime/tasks.md
    task: "82"
    reason: "a real bug (AC31): a rule and AGENTS.md disagree; the agent's recommendation, applied under the operator's delegation, 2026-12-07"
    real-bug: true
    decided-at: 2026-12-07T23:29:03Z
    decided-by: andy@stone.dev
  - key: "other: CFG-ENV-006 and FE-STORAGE-003 yield a sensitive configuration value the build injects into a client artifact to CFG-ENV-010, which bars only secrets, so a build-injected PII value has no owner — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: "no real bug under AC34: no written rule bars a build-injected personal-data value, so a rule for it is a feature request; the agent's recommendation, adopted by the operator, 2026-12-09"
    real-bug: true
    decided-at: 2026-12-09T02:41:17Z
    decided-by: andy@stone.dev
  - key: "other: BE-ERR-003's Statement requires a structured 5xx while its Verification reaches an API that is not an HTTP API, which has no 5xx — `framework/rules/security-backend.md`"
    outcome: waived
    reason: Its Verification holds a non-HTTP API to the handler's existence and to no unhandled exception reaching the client, as its last Not-flagged sentence says, and leaves the response's shape to BE-ERR-002; the 5xx names the HTTP case, and restating the Statement is a rule decision.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: BE-API-013 and FE-STORAGE-003 more than doubled in the window, their flag sentences restating the Statements' MAYs where a pointer would carry them — `framework/rules/security-frontend.md`"
    outcome: waived
    reason: "Not mechanical: each flag sentence names the carve-outs a reviewer acts on at the flag, compliant cases the cut keeps, and replacing them with a pointer rewrites two rules five re-read rounds settled."
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: external claims the window added have no fetched copy to re-check them against: OpenID Connect RP-Initiated Logout 1.0 §2, JSON-RPC 2.0 §5.1, gRPC's error model, Stripe's API keys page, OWASP Secrets Management §3.6 and the Sealed Secrets README — `framework/rules/security-backend.md`"
    outcome: waived
    reason: Each was fetched and cited when tasks 43 and 44 wrote it, as their records state; re-fetching every source is outside the passes, and the Summary names these as not re-checked.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "security: BE-API-001 does not cover Permissions-Policy or Cross-Origin-Opener-Policy, leaving them to FE-CSP-007 and FE-CSP-009, so a backend-only project serving HTML is asked for neither — `framework/rules/security-backend.md`"
    outcome: waived
    reason: "Not mechanical: a single-surface coverage gap of the kind task 40 decided rule by rule, and adding the headers to a backend rule is a new obligation."
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: BE-API-006 requires validating Content-Type on incoming requests, while its OWASP REST source requires it only of a request with a body — `framework/rules/security-backend.md`"
    outcome: waived
    reason: Predates the window, and narrowing the Statement to requests with a body is a rule decision.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "security: BE-INPUT-016's MAY exempts only the lookup of an operator proxy's host by name, so a connection to a proxy given as an internal IP literal is exempted by no sentence of the Statement — `framework/rules/security-backend.md`"
    outcome: waived
    reason: "Low confidence, and the MAY makes the operator's configured proxy the fetch's trust boundary: an IP-literal proxy is never looked up, so there is no lookup to exempt, and the Verification sets aside a fetch through a forward proxy."
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: external claims in the dependency, input and header rules have no fetched copy to re-check them against: RFC 9110 §9.3.6, OWASP SSRF Prevention, RFC 9111, Cloudflare Cache Rules, W3C CSP and Referrer Policy, OWASP Forgot Password and HTTP Headers, PostgreSQL, Redis ACL, PgBouncer, Cloud SQL Auth Proxy, OWASP Deserialization, CSP3 on default-src, the Topics API explainer, Go net/http, Python requests and curl --proto — `framework/rules/security-backend.md`"
    outcome: waived
    reason: Each was fetched and cited when its rule was written, or kept verbatim by the cut, which rewords no claim from recall; re-fetching every source is outside the passes, and the Summary names these as not re-checked.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: BE-TXN-004's Verification restates its Statement's rollback-before-retry clause as a fact with a reason — `framework/rules/concurrency-backend.md`"
    outcome: waived
    reason: "Not a restatement to cut: the sentence is the Verification's only check of the clause the cut moved into the Statement."
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: FE-A11YFORM-002's Not-flagged sentence nests its exception inside its carve-out and is hard to parse — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: Accurate as written; rewording it for readability is a judgment edit, and 069, a draft, owns the file's next pass.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: x-frame-options-carries-one-strength's Non-HTML edge case cites OWASP's HTTP Headers sheet on JSON API responses, while the fetched OWASP REST Security sheet recommends X-Frame-Options on browser-consumed API responses — `specs/008-security-rules/scenarios/x-frame-options-carries-one-strength.md`"
    outcome: waived
    reason: "Not a misquote: BE-API-012 cites the HTTP Headers and Clickjacking sheets, which the scenario's Resolved Question read; the REST sheet's compatibility advice is a scope question for BE-API-012."
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "convention: 008's data-model introduction template leaves out the tier-posture sentence five rule-file headers carry — `specs/008-security-rules/data-model.md`"
    outcome: waived
    reason: Kept on purpose, as 70bb4af5's message records, because 068's and 070's open questions cite those headers' tier sentences.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "convention: BE-API-001's header table follows its Verification paragraph, so the ductus exec walker's assessSpecQuality request, which carries the Verification paragraph, sends BE-API-001 without the header values — `framework/rules/security-backend.md`"
    outcome: waived
    reason: 060's scenario an-assessment-sees-the-rule-it-asks-about requires a request's Verification to run to the rule's next field, BE-API-001's header table included, so 060's pending work owns it; /analyze's host path reads each rule from its file whole.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: external claims in accessibility-frontend.md, performance-frontend.md and concurrency-backend.md have no fetched copy to re-check them against: WCAG 2.2 and its Understanding documents, ARIA in HTML, the APG, web.dev, MDN, database vendors' locking documentation, Kafka, SQS, RabbitMQ, Kubernetes and Kleppmann — `framework/rules/accessibility-frontend.md`"
    outcome: waived
    reason: Each was fetched and cited when its rule was written, or kept verbatim by the cut, which rewords no claim from recall; re-fetching every source is outside the passes, and the Summary names these as not re-checked.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: 008's first Resolved Question expresses an acknowledge tier as a SHOULD whose rationale says to record the deviation, a mechanism task 19 removed with every Rationale paragraph — `specs/008-security-rules/spec.md`"
    outcome: waived
    reason: A resolved question records the decision as taken, and 073, a draft, owns how a decided rule departure is now recorded, its open question 3 citing this one.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: `BE-API-013`'s Statement says the server MUST NOT send a credential or PII to a client in a URL, naming no list where its first sentence and Verification list passwords, session identifiers, tokens and API keys; low confidence; `framework/rules/security-backend.md` — `framework/rules/security-backend.md`"
    outcome: waived
    reason: the scenario `security-rules-flag-what-their-sources-support` defines credentials as that list and the owner's decision names no change to it; the edit would re-judge the rule file for every spec's next analysis for a reading the Verification already bounds
    decided-at: 2026-11-20T04:28:13Z
    decided-by: rule
  - key: "other: the lifecycle sentence in `specs/008-security-rules/data-model.md` that deprecated rules are removed in the release their label names has no early-removal path, and two labelled rules were removed before their target — `specs/008-security-rules/data-model.md`"
    outcome: waived
    reason: Resolved Question 16 records the owner's one-off for two rules no tag carried; the sentence states the rule for a released rule, and editing a canonical data model reopens 008 and the specs restating it
    decided-at: 2026-11-20T04:28:13Z
    decided-by: rule
  - key: "other: `AC21`'s duplicate-ID blocking message is produced only by the host reading `discover-rule-files` output and is absent under `ductus exec`, and only `scripts/lint-rule-ids.sh` enforces uniqueness in CI; `specs/008-security-rules/spec.md` — `specs/008-security-rules/spec.md`"
    outcome: waived
    reason: an observation about the analyze walker's own machinery made while reviewing framework work; `framework/reference/analyze.md` states the exec reduction
    decided-at: 2026-11-20T04:28:13Z
    decided-by: rule
  - key: "other: `AC22` to `AC27` (the brownfield audit) are procedure text in `framework/bootstrap/ductus-procedure.md` only and no test exercises the audit's output; `specs/008-security-rules/spec.md` — `specs/008-security-rules/spec.md`"
    outcome: waived
    reason: the audit is a deliberate procedural step with no host-level enforcement of the deterministic path (AGENTS.md Boundaries; spec 029) and 058 owns its contract
    decided-at: 2026-11-20T04:28:13Z
    decided-by: rule
  - key: "other: BE-API-015's new Verification flag fires only on a spec that says the endpoint accepts a handshake with no Origin on a cookie-authenticated connection; its MUST-name list (a) asks only for the Origin allowlist, so a cookie-authenticated spec that names an allowlist and says nothing about an absent Origin passes analyze though Statement (a) refuses that handshake. This is inside the owner's 2026-11-23 decision (flag acceptance, Statement unchanged); recorded as a residual gap, not a defect in the change. — `framework/rules/security-backend.md`"
    outcome: waived
    reason: "within the owner's decision of 2026-11-23 (008's Resolved Question 24): the new flag catches a spec that accepts a handshake with no Origin on a cookie-authenticated connection, and requiring every such spec to state its absent-Origin handling is a further commitment the owner did not decide"
    decided-at: 2026-11-23T17:01:12Z
    decided-by: rule
  - key: "convention: 008's data model says a rule ID is a level-3 heading while every runtime reader takes a rule at level 2, 3 or 4 and `scripts/lint-rule-ids.sh` checks only level-3 lines — `specs/008-security-rules/data-model.md`"
    outcome: waived
    reason: "The data model states the format a rule file is held to, and /analyze's integrity check enforces it (every rule heading is level-3, framework/reference/analyze.md, Rules (blocking and advisory)), so a level-2 or level-4 rule is a blocking finding there; the readers' leniency is deliberate, pinned by Family 40's case that a ## rule heading is a rule."
    decided-at: 2026-12-08T19:48:57Z
    decided-by: rule
  - key: "other: the lint's fence scan is a second implementation of the runtime's `FenceRun` and `Fences`, and no test runs the two over one input — `scripts/lint-rule-ids.sh`"
    outcome: waived
    reason: Each is held to the same fence cases by its own suite, rule_sections.rs's fence tests and test-lint-rule-ids.sh's cases C, D and G, and a test comparing the two over one input is a requirement no spec or rule states.
    decided-at: 2026-12-08T19:48:57Z
    decided-by: rule
  - key: "other: low confidence; `BE-ERR-001` yields an unhandled exception that reaches a production client to `BE-ERR-003`, whose Verification flags only a pipeline spec omitting the global handler, and the scenario `be-err-001-flags-what-its-statement-requires` does not state the hand-off — `framework/rules/security-backend.md`"
    outcome: waived
    reason: A spec in which an unhandled exception reaches a production client either commits to no global handler, which BE-ERR-003 flags as a pipeline spec omitting it, or commits to one whose response carries the trace, a handled error response whose internal detail BE-ERR-001 keeps; no spec shape lies between the two, and the scenario records task 51's change, which left the hand-offs it lists as they were.
    decided-at: 2026-12-08T19:48:57Z
    decided-by: rule
---

# Review — 008-security-rules

## Summary

Review of 008's reopening for task 52 over the window 609e11bd..95e28585 (base source: last-review; no override). Three readers ran in subagents on one brief: P1 the five passes over the rule readers (`runtime/src/primitives/rule_sections.rs`, `check_rule_ids.rs`, `read_deprecation_labels.rs`, `shipped_rule_ids.txt`), `scripts/lint-rule-ids.sh`, its test, the mutation list, `scripts/tests/test-deprecation-removal.sh` and `.github/workflows/framework-checks.yml`; P2 the five passes over `framework/rules/security-backend.md`, `framework/rules/security-frontend.md` and 008's spec, data model, tasks, analysis and all 14 scenarios, with a fresh verdict on each of the 30 stored decisions keyed to those files; P3 the criteria step. Each pass part read the five loaded rule files whole (233,270 bytes: `configuration-cross.md` 29,932, `quality-cross.md` 9,087, `security-backend.md` 119,510, `security-cross.md` 24,283, `security-frontend.md` 50,458). By the operator's decision of 2026-12-08 (the agent's recommendation), `runtime/src/schema/primitives.rs`, `runtime/src/schema/descriptions.rs` and `runtime/CHANGELOG.md` were read only at 008's hunks in 0297ac52 and 95e28585, with context, and are listed unread; every other entry was read whole, and the run's own record is regenerated, not read. Copies of OWASP's HTTP Headers and REST Security cheat sheets fetched 2026-12-08 checked `BE-API-001`'s narrowed Statement and `BE-API-016`; the rules' other external sources were not re-fetched, so their claims are not re-checked here. Two findings were fixed in the run and no longer fire: `QUAL-TEST-001` (low confidence: the lint test held no case for a backtick in an info string, delimiter whitespace or line endings) and, from the passes' re-run over the fix, `QUAL-CLAIM-001` (the lint exited 0 having read no heading when its scan could not run). Ten new observations: seven fixed in the run by the rule, one of them a broken contract (the lint's fence scan trimmed other whitespace than the runtime's), and three waived by the rule. Twenty-six stored decisions still fire and keep their outcome; four no longer fire and are dropped (task 52's three deferrals, now fixed, and the `FE-CSRF-003` one, whose premise ended when 020's owner routing landed), and five keyed to files 008 does not own are dropped. All 28 criteria are judged met; AC16, AC18 and AC21 rest on host-emitted messages in reference prose and AC22 to AC27 on procedure prose, judged by reading.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

12 of 240 commits in the window left a path to no spec.

28 of 28 acceptance criteria judged met.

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

- AC1 — met: framework/rules/security-backend.md: 91 `###` `BE-<CAT>-<NNN>` rules; `bash scripts/lint-rule-ids.sh` rc 0 (12 files, 307 IDs); structural parse found 0 duplicates.
- AC2 — met: framework/rules/security-frontend.md: 45 `###` `FE-<CAT>-<NNN>` rules, 0 duplicates; same lint run rc 0.
- AC3 — met: python parse of every `###` section in both files: each has a `>` Statement and a `**Verification:**` paragraph (0 missing of 136); grep -ci 'rationale' returns 0 in both files.
- AC4 — met: every `###` heading in both files fully matches `(BE|FE)-[A-Z]+-\d{3}` (0 non-matching); lint-rule-ids.sh rc 0.
- AC5 — met: python parse of each Statement: all 136 carry exactly one tier family (MUST/MUST NOT xor SHOULD/SHOULD NOT), 0 anomalies; runtime test rule_sections::tests::no_shipped_statement_mixes_tiers passes.
- AC6 — met: framework/bootstrap/ductus.md `### ductus-owned shared files (strategy: update)` (heading before the table, next heading is the create-strategy section) lists both security rows (table rows `framework/rules/security-backend.md` and `security-frontend.md`); apply_manifest.rs tests update_* pass.
- AC7 — met: manifest row `framework/rules/security-backend.md` -> `specs/rules/security-backend.md` in ductus.md Shared Files; runtime apply_manifest::apply_update writes dest from source, test update_creates_when_dest_absent passes (112 tests across check_rule_ids, rule_sections, apply_manifest, fresh target dir).
- AC8 — met: manifest row `framework/rules/security-frontend.md` -> `specs/rules/security-frontend.md` in ductus.md Shared Files; same apply-manifest update path and tests as AC7.
- AC9 — met: apply_manifest.rs apply_update; test update_updates_when_dest_differs passes (and update_is_unchanged_and_preserves_mtime_when_matched).
- AC10 — met: apply_manifest.rs pinned_match short-circuits to `skipped-pinned`; tests pinned_short_circuits_before_any_io_regardless_of_strategy and pinned_wins_over_skip_if_conflict_label pass; ductus.md Project Configuration documents `[pinned] files`.
- AC11 — met: framework/reference/analyze.md `## Rules (blocking and advisory)` loads every discovered file; drove `discover-rule-files --all --rules` in a scratch project: security-backend.md and security-frontend.md selected and their rules listed.
- AC12 — met: framework/commands/analyze.md step 11: MUST-tier rule findings join the Blocking tier, tier from the Statement's keyword.
- AC13 — met: framework/commands/analyze.md step 12: SHOULD-tier findings join the Advisory tier.
- AC14 — met: framework/commands/analyze.md step 11 requires a finding carrying `rule-id`, and step 22 renders each finding with its rule; check-rule-ids citations carry `rule-id`.
- AC15 — met: framework/commands/analyze.md steps 11 and 12 assess only a rule "whose Verification trigger fires" and answer `passed: true` when it does not; analyze.md Rules section states the same.
- AC16 — met: framework/reference/analyze.md `## Rules (blocking and advisory)` emits advisory `No rule files found, skipping rule checks`; drove `discover-rule-files --all --rules` on an empty specs/rules: selected [], notice `loading rule files:` (the empty case the advisory is for). The advisory text itself is host-emitted, not runtime-tested.
- AC17 — met: drove `discover-rule-files --all --rules` with only security-frontend.md present: selected only it, no unreadable/missing-file notice; reference states no finding for the missing file.
- AC18 — met: analyze.md `## Rules` makes a missing field/ID-format violation/parse failure Blocking `Malformed rule file ...`; discover-rule-files surfaced a malformed `### XX-AA-1` under `other-headings` and lists unreadable files under `unreadable` (driven in scratch project). Host judgment applies the block; no runtime test of the block itself.
- AC19 — met: runtime/src/primitives/check_rule_ids.rs: driven `check-rule-ids` on a spec citing BE-AUTHN-999 reported it in `missing`; analyze.md and commands/analyze.md step 5 make `missing` Blocking; tests missing_rule_is_flagged and examined_distinguishes_a_real_miss_from_an_empty_rule_file_list pass.
- AC20 — met: driven `check-rule-ids` on a rule section with a `**DEPRECATED` line: the citation lands in `deprecated`, not `missing`; step 5 makes it advisory; test deprecated_rule_is_flagged passes.
- AC21 — met: analyze.md `## Rules` emits Blocking `Duplicate rule ID {ID} in {file}; refusing to load`; drove discover-rule-files on a file with a duplicated `### FE-XSS-001`: the rules list carries FE-XSS-001 twice (46 vs 45), the data the host checks. Host-applied, no runtime test of the block.
- AC22 — met: framework/bootstrap/ductus-procedure.md `## Security Audit (brownfield)` Trigger and Per-rule check: runs on a newly created security file with at least one spec directory (both numbering forms), reports per spec, 'writes nothing'. Procedure prose, no runtime test.
- AC23 — met: ductus-procedure.md Security Audit Trigger: 'Greenfield adoption' (no feature spec directories) is skipped silently.
- AC24 — met: ductus-procedure.md Security Audit Trigger: 'Routine re-run' (files updated/unchanged, not created) is skipped silently.
- AC25 — met: ductus-procedure.md `### Reporting findings` code block `{Rule ID}: {affected artifact path} does not address — {one-line summary}`, identical to the spec's format.
- AC26 — met: ductus-procedure.md Reporting findings: 'The audit writes no file ... **Nothing is written to `specs/inbox.md`**' and the re-trigger paragraph reports the same gaps again, changing no file.
- AC27 — met: ductus-procedure.md `### Security audit summary`: block `Security audit: {N} gap(s) in {M} existing spec(s) — nothing was written.`, one group per spec with every finding, no cap, omitted when none.
- AC28 — met: framework/constitution.md `<!-- §rules -->` section: 'kept in `specs/rules/{rule-set}.md`', and its Filename suffix rule covers `security-*.md` (-backend/-frontend/-cross).

## Observations

- security: BE-API-015's handshake-URL MUST NOT also bars a CSRF token there, which the OWASP WebSocket Security Cheat Sheet suggests sending in the handshake — `framework/rules/security-backend.md` — **waived**: the owner's 2026-10-20 answer keeps every token out of the handshake URL, following the same cheat sheet's advice against tokens in URL query strings; (a)'s Origin allowlist is the handshake's cross-site defense, and a CSRF token can still be checked in the first message
- security: BE-AUTHN-018's newer-token invalidation would cancel a code issued by one method when a code by another is issued in the same recovery — `framework/rules/security-backend.md` — **waived**: a recovery that verifies the first code before issuing the second complies, since the first is already used; NIST SP 800-63B-4 sets no invalidation across codes and nothing in BE-AUTHN-018 forbids that order
- security: BE-API-001 does not cover Permissions-Policy or Cross-Origin-Opener-Policy, leaving them to FE-CSP-007 and FE-CSP-009, so a backend-only project serving HTML is asked for neither — `framework/rules/security-backend.md` — **waived**: Not mechanical: a single-surface coverage gap of the kind task 40 decided rule by rule, and adding the headers to a backend rule is a new obligation. (decided by the rule)
- security: BE-INPUT-016's MAY exempts only the lookup of an operator proxy's host by name, so a connection to a proxy given as an internal IP literal is exempted by no sentence of the Statement — `framework/rules/security-backend.md` — **waived**: Low confidence, and the MAY makes the operator's configured proxy the fetch's trust boundary: an IP-literal proxy is never looked up, so there is no lookup to exempt, and the Verification sets aside a fetch through a forward proxy. (decided by the rule)
- other: the pre-signed-URL MAY covers object storage only, so another signed-URL scheme, a CDN's or an application's own HMAC-signed link, falls under BE-API-013 and FE-STORAGE-003 — `framework/rules/security-backend.md` — **waived**: the owner's 2026-10-20 answer scoped the MAY to a pre-signed URL for one object and one method; whether other signed-URL schemes fit that scope is a new decision
- other: BE-AUTHN-007's Verification asks for legitimate-recovery paths during lockout, which its Statement does not name — `framework/rules/security-backend.md` — **waived**: no flag condition fires on its absence; adding it to the MUST or removing it changes scope, and no accuracy defect requires either
- other: FE-STORAGE-006 confines its Cache API MUST to service-worker code — `framework/rules/security-frontend.md` — **waived**: the rule is accurate as scoped; widening a MUST to page scripts is a new requirement for the owner, not an accuracy defect
- other: BE-AUTHN-010's factor list reads as closed — `framework/rules/security-backend.md` — **waived**: the sentence carries no obligation keyword and the Verification enforces MFA presence, the SMS-sole ban and no skip path, consistent with BE-AUTHN-021; whether push is acceptable is a substantive owner change
- other: security-backend.md's header lists its categories in a different order from its sections — `framework/rules/security-backend.md` — **waived**: the category set matches; no artifact specifies the order, and the header matches 008's data-model table order
- other: 008's first resolved question reasons from CI gating — `specs/008-security-rules/spec.md` — **waived**: a resolved question records the reasoning at the time; rewriting it records a fiction
- other: BE-AUTHN-018 (d)'s 'asking the user instead does not comply' is stricter than its OWASP source, a reason only its pre-cut Rationale recorded — `framework/rules/security-backend.md` — **waived**: The rule format states no reason for a Statement (scenario rules-are-as-short-as-their-required-content, owner, 2026-10-28), and the cut kept (d)'s obligation; recording why a rule is stricter than its source is a new record of the kind 008 task 43's first item made by an owner's call. (decided by the rule)
- other: external claims in the authentication and credential rules have no fetched copy to re-check them against: Go net/http and crypto/tls, Python requests, RFC 7143, the Amazon EBS encryption guide, and OWASP's Authentication, Forgot Password and CSRF Prevention cheat sheets — `framework/rules/security-backend.md` — **waived**: Each was fetched and cited when its rule was written, or kept verbatim by the cut, which rewords no claim from recall (scenario rules-are-as-short-as-their-required-content); re-fetching every source is outside the passes, and the Summary names these as not re-checked. (decided by the rule)
- other: BE-ERR-003's Statement requires a structured 5xx while its Verification reaches an API that is not an HTTP API, which has no 5xx — `framework/rules/security-backend.md` — **waived**: Its Verification holds a non-HTTP API to the handler's existence and to no unhandled exception reaching the client, as its last Not-flagged sentence says, and leaves the response's shape to BE-ERR-002; the 5xx names the HTTP case, and restating the Statement is a rule decision. (decided by the rule)
- other: BE-API-013 and FE-STORAGE-003 more than doubled in the window, their flag sentences restating the Statements' MAYs where a pointer would carry them — `framework/rules/security-frontend.md` — **waived**: Not mechanical: each flag sentence names the carve-outs a reviewer acts on at the flag, compliant cases the cut keeps, and replacing them with a pointer rewrites two rules five re-read rounds settled. (decided by the rule)
- other: external claims the window added have no fetched copy to re-check them against: OpenID Connect RP-Initiated Logout 1.0 §2, JSON-RPC 2.0 §5.1, gRPC's error model, Stripe's API keys page, OWASP Secrets Management §3.6 and the Sealed Secrets README — `framework/rules/security-backend.md` — **waived**: Each was fetched and cited when tasks 43 and 44 wrote it, as their records state; re-fetching every source is outside the passes, and the Summary names these as not re-checked. (decided by the rule)
- other: BE-API-006 requires validating Content-Type on incoming requests, while its OWASP REST source requires it only of a request with a body — `framework/rules/security-backend.md` — **waived**: Predates the window, and narrowing the Statement to requests with a body is a rule decision. (decided by the rule)
- other: external claims in the dependency, input and header rules have no fetched copy to re-check them against: RFC 9110 §9.3.6, OWASP SSRF Prevention, RFC 9111, Cloudflare Cache Rules, W3C CSP and Referrer Policy, OWASP Forgot Password and HTTP Headers, PostgreSQL, Redis ACL, PgBouncer, Cloud SQL Auth Proxy, OWASP Deserialization, CSP3 on default-src, the Topics API explainer, Go net/http, Python requests and curl --proto — `framework/rules/security-backend.md` — **waived**: Each was fetched and cited when its rule was written, or kept verbatim by the cut, which rewords no claim from recall; re-fetching every source is outside the passes, and the Summary names these as not re-checked. (decided by the rule)
- other: x-frame-options-carries-one-strength's Non-HTML edge case cites OWASP's HTTP Headers sheet on JSON API responses, while the fetched OWASP REST Security sheet recommends X-Frame-Options on browser-consumed API responses — `specs/008-security-rules/scenarios/x-frame-options-carries-one-strength.md` — **waived**: Not a misquote: BE-API-012 cites the HTTP Headers and Clickjacking sheets, which the scenario's Resolved Question read; the REST sheet's compatibility advice is a scope question for BE-API-012. (decided by the rule)
- convention: 008's data-model introduction template leaves out the tier-posture sentence five rule-file headers carry — `specs/008-security-rules/data-model.md` — **waived**: Kept on purpose, as 70bb4af5's message records, because 068's and 070's open questions cite those headers' tier sentences. (decided by the rule)
- convention: BE-API-001's header table follows its Verification paragraph, so the ductus exec walker's assessSpecQuality request, which carries the Verification paragraph, sends BE-API-001 without the header values — `framework/rules/security-backend.md` — **waived**: 060's scenario an-assessment-sees-the-rule-it-asks-about requires a request's Verification to run to the rule's next field, BE-API-001's header table included, so 060's pending work owns it; /analyze's host path reads each rule from its file whole. (decided by the rule)
- other: 008's first Resolved Question expresses an acknowledge tier as a SHOULD whose rationale says to record the deviation, a mechanism task 19 removed with every Rationale paragraph — `specs/008-security-rules/spec.md` — **waived**: A resolved question records the decision as taken, and 073, a draft, owns how a decided rule departure is now recorded, its open question 3 citing this one. (decided by the rule)
- other: `BE-API-013`'s Statement says the server MUST NOT send a credential or PII to a client in a URL, naming no list where its first sentence and Verification list passwords, session identifiers, tokens and API keys; low confidence; `framework/rules/security-backend.md` — `framework/rules/security-backend.md` — **waived**: the scenario `security-rules-flag-what-their-sources-support` defines credentials as that list and the owner's decision names no change to it; the edit would re-judge the rule file for every spec's next analysis for a reading the Verification already bounds (decided by the rule)
- other: the lifecycle sentence in `specs/008-security-rules/data-model.md` that deprecated rules are removed in the release their label names has no early-removal path, and two labelled rules were removed before their target — `specs/008-security-rules/data-model.md` — **waived**: Resolved Question 16 records the owner's one-off for two rules no tag carried; the sentence states the rule for a released rule, and editing a canonical data model reopens 008 and the specs restating it (decided by the rule)
- other: `AC21`'s duplicate-ID blocking message is produced only by the host reading `discover-rule-files` output and is absent under `ductus exec`, and only `scripts/lint-rule-ids.sh` enforces uniqueness in CI; `specs/008-security-rules/spec.md` — `specs/008-security-rules/spec.md` — **waived**: an observation about the analyze walker's own machinery made while reviewing framework work; `framework/reference/analyze.md` states the exec reduction (decided by the rule)
- other: `AC22` to `AC27` (the brownfield audit) are procedure text in `framework/bootstrap/ductus-procedure.md` only and no test exercises the audit's output; `specs/008-security-rules/spec.md` — `specs/008-security-rules/spec.md` — **waived**: the audit is a deliberate procedural step with no host-level enforcement of the deterministic path (AGENTS.md Boundaries; spec 029) and 058 owns its contract (decided by the rule)
- other: BE-API-015's new Verification flag fires only on a spec that says the endpoint accepts a handshake with no Origin on a cookie-authenticated connection; its MUST-name list (a) asks only for the Origin allowlist, so a cookie-authenticated spec that names an allowlist and says nothing about an absent Origin passes analyze though Statement (a) refuses that handshake. This is inside the owner's 2026-11-23 decision (flag acceptance, Statement unchanged); recorded as a residual gap, not a defect in the change. — `framework/rules/security-backend.md` — **waived**: within the owner's decision of 2026-11-23 (008's Resolved Question 24): the new flag catches a spec that accepts a handshake with no Origin on a cookie-authenticated connection, and requiring every such spec to state its absent-Origin handling is a further commitment the owner did not decide (decided by the rule)
- convention: `rule_headings`' two `strip_suffix` lines changed no result and their comment's reason was false, and `heading_id_regex`'s multi-line flag was unused once every caller passed it one line — `runtime/src/primitives/rule_sections.rs` — **fixed** (decided by the rule)
- bug: the lint's fence scan trimmed only space, tab and carriage return where the runtime trims every `char::is_whitespace` character, so a form feed or a no-break space beside a fence delimiter was read two ways — `scripts/lint-rule-ids.sh` (breaks the spec's contract) — **fixed** (decided by the rule)
- convention: `parse_rule_sections`' doc comment called its boundary the one `check-rule-ids` scopes a deprecation label by, which holds for its same-or-higher-level clause only — `runtime/src/primitives/rule_sections.rs` — **fixed** (decided by the rule)
- other: the `check-rule-ids` description said an ID follows its `#` run after a space, where the code takes a space and any further whitespace — `runtime/src/schema/descriptions.rs` — **fixed** (decided by the rule)
- other: the x-frame scenario's edge case for a project loading both security files said `/{project}:review` applies no Not-flagged routing and reports a missing header under both rules, which 020's scenario `review-reports-a-defect-under-its-owner` ended — `specs/008-security-rules/scenarios/x-frame-options-carries-one-strength.md` — **fixed** (decided by the rule)
- convention: task 52's heading cited AC31, a criterion of 079 and not of 008 — `specs/008-security-rules/tasks.md` — **fixed** (decided by the rule)
- convention: 008's data model says a rule ID is a level-3 heading while every runtime reader takes a rule at level 2, 3 or 4 and `scripts/lint-rule-ids.sh` checks only level-3 lines — `specs/008-security-rules/data-model.md` — **waived**: The data model states the format a rule file is held to, and /analyze's integrity check enforces it (every rule heading is level-3, framework/reference/analyze.md, Rules (blocking and advisory)), so a level-2 or level-4 rule is a blocking finding there; the readers' leniency is deliberate, pinned by Family 40's case that a ## rule heading is a rule. (decided by the rule)
- other: the lint's fence scan is a second implementation of the runtime's `FenceRun` and `Fences`, and no test runs the two over one input — `scripts/lint-rule-ids.sh` — **waived**: Each is held to the same fence cases by its own suite, rule_sections.rs's fence tests and test-lint-rule-ids.sh's cases C, D and G, and a test comparing the two over one input is a requirement no spec or rule states. (decided by the rule)
- other: low confidence; `BE-ERR-001` yields an unhandled exception that reaches a production client to `BE-ERR-003`, whose Verification flags only a pipeline spec omitting the global handler, and the scenario `be-err-001-flags-what-its-statement-requires` does not state the hand-off — `framework/rules/security-backend.md` — **waived**: A spec in which an unhandled exception reaches a production client either commits to no global handler, which BE-ERR-003 flags as a pipeline spec omitting it, or commits to one whose response carries the trace, a handled error response whose internal detail BE-ERR-001 keeps; no spec shape lies between the two, and the scenario records task 51's change, which left the hand-offs it lists as they were. (decided by the rule)
- convention: `scripts/lint-rule-ids.sh -h` printed the script's lines 2 to 20, which 008 task 52's longer header outgrew, dropping the tail of its source list and its Consumed-by line — `scripts/lint-rule-ids.sh` — **fixed** (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/consolidate.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/plan.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/target.md`
- `.ductus/config.toml`
- `.ductus/docs/agents/developing-ductus.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/review.md`
- `.githooks/pre-commit`
- `.githooks/pre-push`
- `.github/workflows/runtime-currency.yml`
- `.github/workflows/runtime.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-configure.md`
- `.pi/prompts/ductus-consolidate.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-implement.md`
- `.pi/prompts/ductus-plan.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `README.md`
- `docs/analyze.md`
- `docs/configuration.md`
- `docs/runtime.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/configure/pi.md`
- `framework/bootstrap/ductus.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/bootstrap/hooks/ductus-pre-push`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
- `framework/commands/clarify.md`
- `framework/commands/consolidate.md`
- `framework/commands/fold.md`
- `framework/commands/implement.md`
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/target.md`
- `framework/constitution.md`
- `framework/reference/analyze.md`
- `framework/reference/fold.md`
- `framework/reference/implement.md`
- `framework/reference/review.md`
- `framework/rules/performance-backend.md`
- `framework/rules/quality-cross.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `install.sh`
- `runtime/Cargo.lock`
- `runtime/Cargo.toml`
- `runtime/src/host.rs`
- `runtime/src/interpreter/mod.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/primitives/apply_manifest.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifact_size.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_review_gate.rs`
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
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_feature.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/rewrite_decision.rs`
- `runtime/src/primitives/rewrite_spec_links.rs`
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
- `runtime/tests/config_unknown_keys.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/mcp.rs`
- `runtime/tests/mixed_corpus.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/walker.rs`
- `scripts/audit/README.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/audit-family-parity.sh`
- `scripts/audit/command-flag-hint-parity.sh`
- `scripts/audit/lib.sh`
- `scripts/audit/migration-coverage.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/primitive-promotion-candidates.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/gen-claude-commands.sh`
- `scripts/gen-configure-mcp.sh`
- `scripts/measure-command-cost.py`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/containment-and-bounds-067.py`
- `scripts/mutation/corpus-walk-visits-once-022.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departures-bounded.py`
- `scripts/mutation/destination-checks.py`
- `scripts/mutation/dotted-sequential-names-051.py`
- `scripts/mutation/exec-fold-write-spec-body-022.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/merge-permissions-canonical.py`
- `scripts/mutation/merge-status-hook.py`
- `scripts/mutation/outward-link-reads-067.py`
- `scripts/mutation/owner-reviews-067-checks.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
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
- `scripts/tests/test-departure-attribution.sh`
- `scripts/tests/test-gen-claude-commands.sh`
- `scripts/tests/test-gen-configure-mcp.sh`
- `scripts/tests/test-install.sh`
- `scripts/tests/test-migration-coverage.sh`
- `scripts/tests/test-mutation-run.py`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-stale-literals.sh`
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
- `specs/010-agent-autonomy/review.md`
- `specs/011-brownfield-process/spec.md`
- `specs/011-brownfield-process/tasks.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/015-tarball-fetch/review.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/018-adopter-owned-pre-commit/tasks.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/data-model.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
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
- `specs/022-deterministic-runtime/scenarios/dashboard-primitive.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/mcp-arg-unknown-field-strictness.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/unreadable-scenario-is-reported.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-bundling.md`
- `specs/022-deterministic-runtime/scenarios/writecode-payload-canonicalize-paths.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/review.md`
- `specs/025-rule-opt-out/review.md`
- `specs/026-framework-self-audit/review.md`
- `specs/026-framework-self-audit/scenarios/family-22-adopter-shell-behavior.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/030-cross-service-references/plan.md`
- `specs/030-cross-service-references/spec.md`
- `specs/033-rule-surface-setting/plan.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/037-observability-backend-rules/review.md`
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
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/048-govern-acquired-runtime/plan.md`
- `specs/048-govern-acquired-runtime/review.md`
- `specs/048-govern-acquired-runtime/spec.md`
- `specs/048-govern-acquired-runtime/tasks.md`
- `specs/049-rename-govern-to-ductus/analysis.md`
- `specs/049-rename-govern-to-ductus/plan.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-hand-off-prompt-carries-the-closing-line.md`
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
- `specs/055-shared-constitution/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/analysis.md`
- `specs/057-analyze-artifact-and-record-relocation/plan.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/data-model.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/059-project-in-a-repository-subdirectory/tasks.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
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
- `specs/064-pi-host-support/spec.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/review.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/deprecation-labels-are-read-by-the-runtime.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-link-grammar-is-the-shared-one.md`
- `specs/067-analyze-and-audit-checks/scenarios/sibling-symlink-trust-boundary.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/071-command-reference-split/review.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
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
- `specs/083-commit-attribution/analysis.md`
- `specs/083-commit-attribution/plan.md`
- `specs/083-commit-attribution/review.md`
- `specs/083-commit-attribution/spec.md`
- `specs/083-commit-attribution/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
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
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/inbox.md`
- `specs/review.md`
- `version`

## Unexamined governance

*None.*

---
spec: 008-security-rules
last-run: 2026-12-03T12:49:30Z
reviewed-against: 7471d256bc818fd2329c7b5a3d22a62ce00ad769
diff-base: 2feb7206072ca99311c725af357cea9d587f9741
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 8
scope: 9
unread:
  - runtime/CHANGELOG.md
excluded: 796
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: b3c50297287cbc973c443e03f8f40f62dd8921d274b613aabf22bc87cdbc7acc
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
  scenarios/x-frame-options-carries-one-strength.md: 3f003bce779297c8d2af9d604d36f9d197534e28cfe7e835a2c4d5463ce5ee06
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
  fixed: 3
  deferred: 0
  waived: 24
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
  - key: "other: BE-API-001's Statement requires frame protection on all HTTP responses while its Verification table sets frame-ancestors on HTML responses only — `framework/rules/security-backend.md`"
    outcome: waived
    reason: predates this window; OWASP's HTTP Headers Cheat Sheet, which BE-API-001 cites, says X-Frame-Options gives no security on a redirect or a JSON API response, while its REST Security Cheat Sheet recommends frame-ancestors 'none' on API responses, so aligning the two decides what the rule requires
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
  - key: "reliability: dropping a timed-out client joins its runtime thread, so a slow connect-time lookup can hold a fetch past FETCH_TIMEOUT — `runtime/src/primitives/fetch_archive.rs`"
    outcome: waived
    reason: the GaiResolver it replaced behaves the same way, and in production the lookup is getaddrinfo, which the operating system resolver's own timeouts bound
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "reliability: the initial and redirect-screen lookups run outside the client's timeout — `runtime/src/primitives/fetch_archive.rs`"
    outcome: waived
    reason: unchanged by this fix and bounded the same way, by the operating system resolver's timeouts; FETCH_DEADLINE bounds the download itself
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "security: a redirect hop is looked up twice rather than connected to the address its screen resolved — `runtime/src/primitives/fetch_archive.rs`"
    outcome: waived
    reason: 022's scenario allows an equivalent connect-time re-check, both lookups are screened, and the owner prescribed this resolver and its staged-rebind test
    decided-at: 2026-10-20T15:42:12Z
    decided-by: andy@stone.dev
  - key: "other: two proxy tests each define the same four-line internal-address lookup — `runtime/src/primitives/fetch_archive.rs`"
    outcome: waived
    reason: test fixtures local to each test; sharing one would couple the tests for no gain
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
  - key: "bug: FE-CSRF-003's Statement bars every state-changing GET while its Not-flagged clause sets aside an OAuth client's GET redirection endpoint, so /review, which applies Statements and no routing, reports a MUST on a compliant callback /analyze sets aside — `framework/rules/security-frontend.md`"
    outcome: waived
    reason: "Not mechanical: the clause names its owner, security-cross.md SEC-AUTHN-002 (a), and how /review applies a Not-flagged clause that names an owner is what 008 task 43's item gave to 020's scenario review-reports-a-defect-under-its-owner; this is one more case of it."
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: BE-AUTHN-017 and security-frontend.md FE-STORAGE-004 both warn on a session cookie's unjustified Domain attribute in a full-stack project, and neither names the other — `framework/rules/security-backend.md`"
    outcome: waived
    reason: "Not mechanical: both warn alike at SHOULD, so the double report gives no wrong result, and it predates this window; choosing an owner is an overlap decision of task 30's kind."
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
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
    outcome: waived
    reason: "Not mechanical, and 077's review waived the same tension by the rule: AGENTS.md's gotcha is this repository's reading of the rule against its own local runtime, naming the parts that assume a deployed service, while the rule states what an adopter's API owes, and the two meet at the gotcha's 'Name the boundary first'."
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: CFG-ENV-006 and FE-STORAGE-003 yield a sensitive configuration value the build injects into a client artifact to CFG-ENV-010, which bars only secrets, so a build-injected PII value has no owner — `framework/rules/configuration-cross.md`"
    outcome: waived
    reason: "Not mechanical: CFG-ENV-010 holds every injected value public and neither Statement names a PII value in a build, so barring one is a new obligation, decided with its sources as tasks 43 and 44 decided theirs."
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: BE-ERR-003's Statement requires a structured 5xx while its Verification reaches an API that is not an HTTP API, which has no 5xx — `framework/rules/security-backend.md`"
    outcome: waived
    reason: Its Verification holds a non-HTTP API to the handler's existence and to no unhandled exception reaching the client, as its last Not-flagged sentence says, and leaves the response's shape to BE-ERR-002; the 5xx names the HTTP case, and restating the Statement is a rule decision.
    decided-at: 2026-11-08T14:04:07Z
    decided-by: rule
  - key: "other: the errors.md template's Error Codes example does not say the codes are declared in the published schema, which BE-ERRENV-002's commitment asks of specs/errors.md's envelope — `framework/templates/project/errors.md`"
    outcome: waived
    reason: The template is an example a project replaces, and no BE-ERRENV-002 flag trips on it; whether its commitment reaches an unedited template is a new question of the kind task 43 item 7 answered for BE-ERR-002.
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
  - key: "other: BE-ERR-001 and BE-ERR-003 can both fire on an unhandled exception whose stack trace reaches a production client, and neither Verification names the other — `framework/rules/security-backend.md`"
    outcome: waived
    reason: "Not mechanical and predates the window: the old Verification flagged the same internal-detail case, and double-reporting needs a spec that both lacks a global handler and returns the raw trace; naming an owner between the two is a rule-boundary decision for 008's owner."
    decided-at: 2026-12-03T12:49:30Z
    decided-by: rule
---

# Review — 008-security-rules

## Summary

Review of 008's reopening for the BE-ERR-001 scenario (task 51) over the window 2feb7206..7471d256 (base source: last-review; no override); 556 commits examined, 45 of them leaving a path to no spec. One reader ran the five passes and the criteria step in a subagent: it read the rule files whole (security-backend.md 118,632 of 118,632 bytes, security-frontend.md 50,341, security-cross.md 24,283, configuration-cross.md 29,932, quality-cross.md 9,060), eight of the nine scope entries whole, and runtime/CHANGELOG.md (715,425 bytes) only in its Unreleased section, this spec's change there, so that entry is listed unread, as 008's last review listed it. It also read data-model.md whole, and the siblings naming BE-ERR-001 (configuration-cross.md CFG-ENV-006, api-backend.md BE-ERRENV-001, 068's spec), which stay true. No rule finding: BE-ERR-001's new Verification matches its Statement, data-model.md's six Verification-phrasing requirements and the scenario. Four observations: three chores fixed in the run (the changelog's and scenario's no-finding-added claim stated on its basis, spec.md's Authentication bullet naming the moved IDs as removed, and the Measured cost dating its 14 entries against the 15 splits), one waived by the rule (the BE-ERR-001 and BE-ERR-003 overlap, which predates the window). 23 stored decisions on in-scope files were checked against their files, which the window changed only at BE-ERR-001's Verification, and fired again; task 45's expired with the pruned task, and 15 on files 008 does not own were dropped. External sources the rules cite were not re-fetched. All 28 criteria judged met; AC12 to AC15, AC21 and AC22 to AC27 rest on command and procedure text, the runtime owning no test of the per-rule assessment or the brownfield audit.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

45 of 557 commits in the window left a path to no spec.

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

- AC1 — met: framework/rules/security-backend.md exists: 90 numbered `### BE-` rules under 8 `## BE-` categories, every ID matching BE-(AUTHN|AUTHZ|INPUT|DATA|API|LOG|DEPS|ERR)-NNN
- AC2 — met: framework/rules/security-frontend.md exists: 45 numbered `### FE-` rules under 7 `## FE-` categories, every ID matching FE-(XSS|CSRF|STORAGE|AUTHN|CSP|DEPS|PII)-NNN
- AC3 — met: all 306 sections in framework/rules/*.md carry a block-quote Statement and a Verification paragraph and none a Rationale; runtime test every_shipped_rule_is_assessable (rule_sections.rs)
- AC4 — met: all 135 IDs in the two files match {BE|FE}-{CATEGORY}-{NNN} with three-digit zero-padded NNN; data-model.md Rule ID format states the grammar
- AC5 — met: every Statement carries one tier of RFC 2119 keyword: runtime tests no_shipped_statement_mixes_tiers and every_shipped_rule_is_assessable (rule_sections.rs)
- AC6 — met: framework/bootstrap/ductus.md's `ductus`-owned shared files (strategy: update) table lists security-backend.md, security-cross.md and security-frontend.md to specs/rules/
- AC7 — met: the manifest row maps framework/rules/security-backend.md to specs/rules/security-backend.md, applied by apply-manifest at ductus.md step 4
- AC8 — met: the manifest row maps framework/rules/security-frontend.md to specs/rules/security-frontend.md, applied by apply-manifest at ductus.md step 4
- AC9 — met: the update strategy overwrites a changed destination (ductus.md manifest application, update strategy); apply_manifest.rs update-strategy tests
- AC10 — met: ductus.md's pinned.files turns an update entry into skip; apply_manifest.rs test pinned_short_circuits_before_any_io_regardless_of_strategy
- AC11 — met: framework/reference/analyze.md Rules: discover-rule-files with all loads every file in specs/rules/; runtime test an_analysis_loads_every_rule_file_whatever_its_header_names
- AC12 — met: framework/commands/analyze.md step 11: MUST-tier findings join the Blocking tier; framework/reference/analyze.md Severity tiers
- AC13 — met: framework/commands/analyze.md step 12: SHOULD-tier findings join the Advisory tier, which does not block advancement
- AC14 — met: framework/commands/analyze.md step 11 requires each finding to carry its rule-id; the analysis record keys rule-verdicts by rule ID
- AC15 — met: framework/commands/analyze.md steps 11 and 12 assess only rules whose Verification trigger fires against the spec; spec.md Analyze Integration states the inert case
- AC16 — met: framework/reference/analyze.md Rules: no rule file selected emits the advisory No rule files found, skipping rule checks and the pass continues; test no_rule_directory_yields_empty_selection
- AC17 — met: discover-rule-files lists whichever files are present (test all_selects_every_file_past_surfaces_and_the_disabled_filter) and the reference states no finding for an absent surface file
- AC18 — met: framework/reference/analyze.md Rules reports a malformed rule file as Blocking with its path, location and reason; test an_unreadable_rule_file_stays_selected
- AC19 — met: framework/reference/analyze.md Rules: a reference to an unknown rule ID is Blocking; check-rule-ids tests missing_rule_is_flagged and a_listed_removed_rule_is_retired_not_missing
- AC20 — met: framework/reference/analyze.md Rules: a reference to a DEPRECATED rule is Advisory naming its removal version; check-rule-ids test deprecated_rule_is_flagged
- AC21 — met: framework/reference/analyze.md Rules lists Duplicate rule ID {ID} in {file}; refusing to load as Blocking, instruction-level per the plan's prompt-and-data design, and scripts/lint-rule-ids.sh holds uniqueness in CI
- AC22 — met: framework/bootstrap/ductus-procedure.md Security Audit (brownfield): triggers on a newly created security rule file and an existing feature spec directory, reports each finding under its spec and writes no file
- AC23 — met: ductus-procedure.md Security Audit trigger skips the section silently when no feature spec directory exists
- AC24 — met: ductus-procedure.md Security Audit trigger skips the section silently on a routine re-run where the rule files already exist
- AC25 — met: ductus-procedure.md Reporting findings: each finding is one line {Rule ID}: {affected artifact path} does not address — {one-line summary}
- AC26 — met: ductus-procedure.md: the audit writes no file, so a re-trigger reports the gaps again and changes no file
- AC27 — met: ductus-procedure.md Security audit summary reports the gap and spec counts and lists each finding under its spec, omitted when the audit did not run or found nothing
- AC28 — met: framework/constitution.md Rules keeps each rule in specs/rules/{rule-set}.md, which covers specs/rules/security-*.md

## Observations

- security: BE-API-015's handshake-URL MUST NOT also bars a CSRF token there, which the OWASP WebSocket Security Cheat Sheet suggests sending in the handshake — `framework/rules/security-backend.md` — **waived**: the owner's 2026-10-20 answer keeps every token out of the handshake URL, following the same cheat sheet's advice against tokens in URL query strings; (a)'s Origin allowlist is the handshake's cross-site defense, and a CSRF token can still be checked in the first message
- security: BE-AUTHN-018's newer-token invalidation would cancel a code issued by one method when a code by another is issued in the same recovery — `framework/rules/security-backend.md` — **waived**: a recovery that verifies the first code before issuing the second complies, since the first is already used; NIST SP 800-63B-4 sets no invalidation across codes and nothing in BE-AUTHN-018 forbids that order
- security: BE-API-001 does not cover Permissions-Policy or Cross-Origin-Opener-Policy, leaving them to FE-CSP-007 and FE-CSP-009, so a backend-only project serving HTML is asked for neither — `framework/rules/security-backend.md` — **waived**: Not mechanical: a single-surface coverage gap of the kind task 40 decided rule by rule, and adding the headers to a backend rule is a new obligation. (decided by the rule)
- security: BE-INPUT-016's MAY exempts only the lookup of an operator proxy's host by name, so a connection to a proxy given as an internal IP literal is exempted by no sentence of the Statement — `framework/rules/security-backend.md` — **waived**: Low confidence, and the MAY makes the operator's configured proxy the fetch's trust boundary: an IP-literal proxy is never looked up, so there is no lookup to exempt, and the Verification sets aside a fetch through a forward proxy. (decided by the rule)
- other: the BE-ERR-001 changelog entry says a spec that passed before still passes, and the scenario's first edge case says the change removes a finding while attaching it to the environment-conditional design — `runtime/CHANGELOG.md` — **fixed** (decided by the rule)
- convention: the Authentication bullet of Two Rule Files says the moved credential rules' old IDs are deprecated here until removed, though BE-AUTHN-009 and BE-AUTHN-013 were removed in 0.62.0 — `specs/008-security-rules/spec.md` — **fixed** (decided by the rule)
- convention: the Measured cost resolved question counts 14 new rule entries without its 2026-09-27 date, beside a Behavior bullet saying 15 are split — `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md` — **fixed** (decided by the rule)
- other: BE-ERR-001 and BE-ERR-003 can both fire on an unhandled exception whose stack trace reaches a production client, and neither Verification names the other — `framework/rules/security-backend.md` — **waived**: Not mechanical and predates the window: the old Verification flagged the same internal-detail case, and double-reporting needs a spec that both lacks a global handler and returns the raw trace; naming an owner between the two is a rule-boundary decision for 008's owner. (decided by the rule)
- other: the pre-signed-URL MAY covers object storage only, so another signed-URL scheme, a CDN's or an application's own HMAC-signed link, falls under BE-API-013 and FE-STORAGE-003 — `framework/rules/security-backend.md` — **waived**: the owner's 2026-10-20 answer scoped the MAY to a pre-signed URL for one object and one method; whether other signed-URL schemes fit that scope is a new decision
- other: BE-AUTHN-007's Verification asks for legitimate-recovery paths during lockout, which its Statement does not name — `framework/rules/security-backend.md` — **waived**: no flag condition fires on its absence; adding it to the MUST or removing it changes scope, and no accuracy defect requires either
- other: BE-API-001's Statement requires frame protection on all HTTP responses while its Verification table sets frame-ancestors on HTML responses only — `framework/rules/security-backend.md` — **waived**: predates this window; OWASP's HTTP Headers Cheat Sheet, which BE-API-001 cites, says X-Frame-Options gives no security on a redirect or a JSON API response, while its REST Security Cheat Sheet recommends frame-ancestors 'none' on API responses, so aligning the two decides what the rule requires
- other: BE-AUTHN-010's factor list reads as closed — `framework/rules/security-backend.md` — **waived**: the sentence carries no obligation keyword and the Verification enforces MFA presence, the SMS-sole ban and no skip path, consistent with BE-AUTHN-021; whether push is acceptable is a substantive owner change
- other: security-backend.md's header lists its categories in a different order from its sections — `framework/rules/security-backend.md` — **waived**: the category set matches; no artifact specifies the order, and the header matches 008's data-model table order
- other: 008's first resolved question reasons from CI gating — `specs/008-security-rules/spec.md` — **waived**: a resolved question records the reasoning at the time; rewriting it records a fiction
- other: BE-AUTHN-017 and security-frontend.md FE-STORAGE-004 both warn on a session cookie's unjustified Domain attribute in a full-stack project, and neither names the other — `framework/rules/security-backend.md` — **waived**: Not mechanical: both warn alike at SHOULD, so the double report gives no wrong result, and it predates this window; choosing an owner is an overlap decision of task 30's kind. (decided by the rule)
- other: BE-AUTHN-018 (d)'s 'asking the user instead does not comply' is stricter than its OWASP source, a reason only its pre-cut Rationale recorded — `framework/rules/security-backend.md` — **waived**: The rule format states no reason for a Statement (scenario rules-are-as-short-as-their-required-content, owner, 2026-10-28), and the cut kept (d)'s obligation; recording why a rule is stricter than its source is a new record of the kind 008 task 43's first item made by an owner's call. (decided by the rule)
- other: external claims in the authentication and credential rules have no fetched copy to re-check them against: Go net/http and crypto/tls, Python requests, RFC 7143, the Amazon EBS encryption guide, and OWASP's Authentication, Forgot Password and CSRF Prevention cheat sheets — `framework/rules/security-backend.md` — **waived**: Each was fetched and cited when its rule was written, or kept verbatim by the cut, which rewords no claim from recall (scenario rules-are-as-short-as-their-required-content); re-fetching every source is outside the passes, and the Summary names these as not re-checked. (decided by the rule)
- other: BE-ERR-003's Statement requires a structured 5xx while its Verification reaches an API that is not an HTTP API, which has no 5xx — `framework/rules/security-backend.md` — **waived**: Its Verification holds a non-HTTP API to the handler's existence and to no unhandled exception reaching the client, as its last Not-flagged sentence says, and leaves the response's shape to BE-ERR-002; the 5xx names the HTTP case, and restating the Statement is a rule decision. (decided by the rule)
- other: external claims the window added have no fetched copy to re-check them against: OpenID Connect RP-Initiated Logout 1.0 §2, JSON-RPC 2.0 §5.1, gRPC's error model, Stripe's API keys page, OWASP Secrets Management §3.6 and the Sealed Secrets README — `framework/rules/security-backend.md` — **waived**: Each was fetched and cited when tasks 43 and 44 wrote it, as their records state; re-fetching every source is outside the passes, and the Summary names these as not re-checked. (decided by the rule)
- other: BE-API-006 requires validating Content-Type on incoming requests, while its OWASP REST source requires it only of a request with a body — `framework/rules/security-backend.md` — **waived**: Predates the window, and narrowing the Statement to requests with a body is a rule decision. (decided by the rule)
- other: external claims in the dependency, input and header rules have no fetched copy to re-check them against: RFC 9110 §9.3.6, OWASP SSRF Prevention, RFC 9111, Cloudflare Cache Rules, W3C CSP and Referrer Policy, OWASP Forgot Password and HTTP Headers, PostgreSQL, Redis ACL, PgBouncer, Cloud SQL Auth Proxy, OWASP Deserialization, CSP3 on default-src, the Topics API explainer, Go net/http, Python requests and curl --proto — `framework/rules/security-backend.md` — **waived**: Each was fetched and cited when its rule was written, or kept verbatim by the cut, which rewords no claim from recall; re-fetching every source is outside the passes, and the Summary names these as not re-checked. (decided by the rule)
- convention: BE-API-001's header table follows its Verification paragraph, so the ductus exec walker's assessSpecQuality request, which carries the Verification paragraph, sends BE-API-001 without the header values — `framework/rules/security-backend.md` — **waived**: 060's scenario an-assessment-sees-the-rule-it-asks-about requires a request's Verification to run to the rule's next field, BE-API-001's header table included, so 060's pending work owns it; /analyze's host path reads each rule from its file whole. (decided by the rule)
- other: 008's first Resolved Question expresses an acknowledge tier as a SHOULD whose rationale says to record the deviation, a mechanism task 19 removed with every Rationale paragraph — `specs/008-security-rules/spec.md` — **waived**: A resolved question records the decision as taken, and 073, a draft, owns how a decided rule departure is now recorded, its open question 3 citing this one. (decided by the rule)
- other: `BE-API-013`'s Statement says the server MUST NOT send a credential or PII to a client in a URL, naming no list where its first sentence and Verification list passwords, session identifiers, tokens and API keys; low confidence; `framework/rules/security-backend.md` — `framework/rules/security-backend.md` — **waived**: the scenario `security-rules-flag-what-their-sources-support` defines credentials as that list and the owner's decision names no change to it; the edit would re-judge the rule file for every spec's next analysis for a reading the Verification already bounds (decided by the rule)
- other: `AC21`'s duplicate-ID blocking message is produced only by the host reading `discover-rule-files` output and is absent under `ductus exec`, and only `scripts/lint-rule-ids.sh` enforces uniqueness in CI; `specs/008-security-rules/spec.md` — `specs/008-security-rules/spec.md` — **waived**: an observation about the analyze walker's own machinery made while reviewing framework work; `framework/reference/analyze.md` states the exec reduction (decided by the rule)
- other: `AC22` to `AC27` (the brownfield audit) are procedure text in `framework/bootstrap/ductus-procedure.md` only and no test exercises the audit's output; `specs/008-security-rules/spec.md` — `specs/008-security-rules/spec.md` — **waived**: the audit is a deliberate procedural step with no host-level enforcement of the deterministic path (AGENTS.md Boundaries; spec 029) and 058 owns its contract (decided by the rule)
- other: BE-API-015's new Verification flag fires only on a spec that says the endpoint accepts a handshake with no Origin on a cookie-authenticated connection; its MUST-name list (a) asks only for the Origin allowlist, so a cookie-authenticated spec that names an allowlist and says nothing about an absent Origin passes analyze though Statement (a) refuses that handshake. This is inside the owner's 2026-11-23 decision (flag acceptance, Statement unchanged); recorded as a residual gap, not a defect in the change. — `framework/rules/security-backend.md` — **waived**: within the owner's decision of 2026-11-23 (008's Resolved Question 24): the new flag catches a spec that accepts a handshake with no Origin on a cookie-authenticated connection, and requiring every such spec to state its absent-Origin handling is a further commitment the owner did not decide (decided by the rule)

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
- `docs/cross-service-references.md`
- `docs/rules.md`
- `docs/runtime.md`
- `docs/slash-commands.md`
- `framework/bootstrap/configure/claude.md`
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
- `framework/rules/observability-backend.md`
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
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/departures.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/derive_routing_candidates.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/inbox_standing.rs`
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
- `runtime/src/primitives/read_re_read.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/relocate_audit_records.rs`
- `runtime/src/primitives/remove_inbox_item.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/review_subject.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/set_status.rs`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/start_fix_rounds.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/primitives/write_review/seed.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/descriptions.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/primitives.rs`
- `runtime/src/schema/protocol.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/check_audit_records_cli.rs`
- `runtime/tests/check_unreviewed_code_cli.rs`
- `runtime/tests/common/mod.rs`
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
- `runtime/tests/mcp.rs`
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
- `scripts/analyze/record.py`
- `scripts/analyze/scenario-brief.md`
- `scripts/analyze/split.py`
- `scripts/analyze/step15-brief.md`
- `scripts/audit/README.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/archive-contents.sh`
- `scripts/audit/check-zero.sh`
- `scripts/audit/cross-doc-consistency.sh`
- `scripts/audit/done-spec-criteria.sh`
- `scripts/audit/permission-wildcard-position.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/rename-sweep-residue.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/ssot-invariants.sh`
- `scripts/audit/step-reference-integrity.sh`
- `scripts/audit/sweep-target-manifest-parity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-release-ordering.sh`
- `scripts/lint-tool-coverage.sh`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/compare-and-set-041.py`
- `scripts/mutation/compare-and-set-066.py`
- `scripts/mutation/config-key-lists-bounded.py`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departure-waivers.py`
- `scripts/mutation/departures.py`
- `scripts/mutation/disabled-rule-files-in-analysis-025.py`
- `scripts/mutation/exec-arguments.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/freshness-results-have-a-bounded-size.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/line-citation-strip-066.py`
- `scripts/mutation/loop-inputs-screened.py`
- `scripts/mutation/never-owed-084.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owed-work-084.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/plan-edit-takes-no-back-edge.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/reference-and-rule-reads.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/reopen-measure.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-022-task-46.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-read-credit.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/routing-path-claims.py`
- `scripts/mutation/rule-files-left-to-analysis-020.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-count-084.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/suffixed-task-number.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/unreviewed-code-084.py`
- `scripts/mutation/waiver-notices-flatten.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/stale-literals.sh`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-archive-contents.sh`
- `scripts/tests/test-audit-path-containment.sh`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-done-spec-owed-work.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-lint-release-ordering.sh`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-stale-literals.sh`
- `scripts/tests/test-transitional-bootstrap-parity.sh`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/a-done-stop-says-the-request-is-not-built.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/implement-stops-below-planned.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/scenarios/target-clear-flag.md`
- `specs/000-slash-commands/spec.md`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/003-bootstrap-automation/analysis.md`
- `specs/003-bootstrap-automation/plan.md`
- `specs/003-bootstrap-automation/review.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/spec.md`
- `specs/007-govern-workflow/tasks.md`
- `specs/008-security-rules/review.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/review.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/spec.md`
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
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/review.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/plan.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/scenarios/an-unknown-config-key-is-named.md`
- `specs/019-config-decisions/spec.md`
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
- `specs/022-deterministic-runtime/scenarios/ask-consolidation.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/coverage-expansion-primitives.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/groom-command-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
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
- `specs/022-deterministic-runtime/scenarios/spec-side-parser-hardening.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/scenarios/write-session-primitive.md`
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
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-23-sweep-target-manifest-parity.md`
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
- `specs/035-groom-session-target/scenarios/confirmation-names-reopen.md`
- `specs/035-groom-session-target/scenarios/reopen-done-spec-on-scenario.md`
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
- `specs/040-configurable-specs-dir/plan.md`
- `specs/040-configurable-specs-dir/scenarios/command-prose-resolves-spec-root.md`
- `specs/040-configurable-specs-dir/spec.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/a-plan-edit-does-not-reopen-a-done-spec.md`
- `specs/041-task-pruning/scenarios/a-suffixed-task-number-is-a-task.md`
- `specs/041-task-pruning/scenarios/prune-all-walks-every-spec.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/scenarios/prune-walks-the-project-files.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/analysis.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/review.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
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
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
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
- `specs/057-analyze-artifact-and-record-relocation/data-model.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/review.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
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
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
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
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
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
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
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
- `specs/080-deterministic-runtime-efficiency/scenarios/groom-derives-routing-candidates.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/082-rule-assessments-converge-across-runs/data-model.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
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
- `version`

## Unexamined governance

*None.*

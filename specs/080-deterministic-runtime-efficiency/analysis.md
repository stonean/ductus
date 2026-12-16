---
spec: 080-deterministic-runtime-efficiency
last-run: 2026-12-16T19:11:05Z
analyzed-against: 942918b65c2d123d7456f4e21419bb83007d1f88
hard-fail: 0
blocking-findings: 0
advisory: 26
unexamined: 7
analyzed-digest:
  data-model.md: adf104531f67e9f33dc5b0b57f25fc29b0064130cfa934ddbf5c9c3a35a12deb
  plan.md: b825b44881863dc9840deabbea58a72b69e9636ac09cbda6a27c785b7d74e563
  research.md: 5650d469afd3b226693a0d7a35a206e1f27b4f30311a4ef0ab53640c256f7cd6
  review.md: 0449203bc0248b8ab55ff120028408f68e3d0d652257b03b9ff6a315bf5a9cd5
  scenarios/a-step-gates-on-a-bounded-list-by-its-count.md: bdf77659a5e3c0b7dac784691889a9a0160fbe5859a072adb33f7a4134217e83
  scenarios/configure-types-no-permission-entries.md: 6c764c4d44c20f0b7d88582dbd52de2d9c1efd915080813f41eb858e16ca7313
  scenarios/groom-derives-routing-candidates.md: 4eb0d78c838663e44391d9ff28ec9f88f815673edffbfa6e3c2e9d86e865eb09
  scenarios/help-answers-with-no-model-turn.md: 8962bafa8cbf7224dc43d5d73a0507d3bd1088492c5977c287eac52acff33189
  scenarios/one-search-covers-referenced-sections.md: 8f024532fe05b863b06fdb6facb8cae8ebe1e979dbfc8fd28035b6336fec97c3
  scenarios/reference-reads-follow-the-cited-sections.md: 66a004c23e55c8e1a4823a5fa13370220af42c42563194fc693c7067998d9c5f
  scenarios/rules-load-without-shell-reads.md: 052d22a0ed61649128bdada4bf6cef556aba1568aa64f6d6055eb5dbe84b92dd
  scenarios/the-search-goes-out-with-the-first-call.md: fb2cfb2453ca185c97d8fd9e81daad0c09fe92280d925c2ee2b52d6273dc000e
  spec.md: c44c3c2cbc9a0c04facad41a2898ba5e652d569e13d950573f9c1a80a852ee83
  tasks.md: 2d70d7eb579e1b9b939a893b2c11f9699bb2cef830d247e39727b34e90f43213
unexamined-by-reason:
  anchor-target-unjudgeable: 2
  never-existed: 1
  root-absent: 4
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
  "data-model.md#080 — Deterministic runtime efficiency Data Model": 8dde779474480c0c
  "data-model.md#Bounded results": 20767fae21827e2b
  "data-model.md#The hook entries in `{cli-config-dir}/settings.local.json`": 1399b298d1f614d0
  "data-model.md#The pipeline view": c7c799a4ee74f3b0
  "data-model.md#`ManifestEntry.tool-search-line`": 48fff4f84c72cff0
  "data-model.md#`_meta` on `tools/list`": de505ec03f02fbef
  "data-model.md#`discover-rule-files`' rules": 0dc69f427416a499
  "data-model.md#`ductus hook help`": 17046739e94612f6
  "data-model.md#`ductus hook status`": add4ad566fd25876
  "data-model.md#`merge-permissions`' canonical call": ebee29fb76c3dfe3
  "data-model.md#`merge-status-hook`": dd1571cfc8830f42
  "data-model.md#`read-section`": eba5ec5076ff3ed8
  "data-model.md#`render-help`": afad6e4c9a8e6675
  "data-model.md#`render-status`": c44664780041fd3d
  "plan.md": e3b0c44298fc1c14
  "plan.md#080 — Deterministic runtime efficiency Plan": 2bde2027a7b75184
  "plan.md#A `claude -p` harness records each command's cost": 5b9eb7e591ed8c4e
  "plan.md#A generated corpus and a size script measure before anything is bounded": 22909a5e8f246e02
  "plan.md#Affected Files": 3d0d76127bea1f2d
  "plan.md#Claude Code's hook runs `ductus hook status`, a host surface, not a primitive": 828eae7c4407fa04
  "plan.md#Configure's canonical sets come from the runtime": 4aa3d4e60b1cb38a
  "plan.md#Corpus-growing results are bounded through `bounded_lists`": cec0f30774206214
  "plan.md#Cross-spec impact": 7fee0769710d7d81
  "plan.md#Data Model": 2758f2864e4a3ab9
  "plan.md#Help answers through the status surfaces": 59162fd4fbb6b220
  "plan.md#One view model, two renderings, one bound": ea30c53a42b0030e
  "plan.md#Open Questions Resolved": 4ce1bc7c4846b8f7
  "plan.md#Overview": fa4d590cc53ee1a4
  "plan.md#Pi registers the command in the bridge": 1a6f6faf407702b5
  "plan.md#Reference sections are read through `read-section`": 4b4ac728b0e93605
  "plan.md#Rules reach the model through `discover-rule-files`": d33e2d1a5ef8d867
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Tool loading derives from each command's parsed steps": 6875331b532b295e
  "plan.md#Trade-offs": 7cff0c7a0ceaabce
  "plan.md#`merge-status-hook` installs the hook and gates it on the version": ceba65cddc69f819
  "plan.md#`render-status` serves the view, and `dashboard` stops carrying it": b3103066337ea370
  "plan.md#groom derives its routing candidates": f36b5843c3fe57de
  "scenarios/a-step-gates-on-a-bounded-list-by-its-count.md": 50d3794a575f214e
  "scenarios/a-step-gates-on-a-bounded-list-by-its-count.md#A-step-gates-on-a-bounded-list-by-its-count": dba0722d6a7e097a
  "scenarios/a-step-gates-on-a-bounded-list-by-its-count.md#Behavior": e6b5ce6bcacfaa6b
  "scenarios/a-step-gates-on-a-bounded-list-by-its-count.md#Context": eed2571095ade271
  "scenarios/a-step-gates-on-a-bounded-list-by-its-count.md#Edge Cases": 3e6137307d0c93be
  "scenarios/a-step-gates-on-a-bounded-list-by-its-count.md#Open Questions": 9fc5979d590cdb97
  "scenarios/a-step-gates-on-a-bounded-list-by-its-count.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/configure-types-no-permission-entries.md": 50d3794a575f214e
  "scenarios/configure-types-no-permission-entries.md#Behavior": 12aeb76ad026899d
  "scenarios/configure-types-no-permission-entries.md#Configure-types-no-permission-entries": 985242536b392c63
  "scenarios/configure-types-no-permission-entries.md#Context": fa500f085a11b15d
  "scenarios/configure-types-no-permission-entries.md#Edge Cases": 94d87d4cddf2ed5a
  "scenarios/configure-types-no-permission-entries.md#Open Questions": 9fc5979d590cdb97
  "scenarios/configure-types-no-permission-entries.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/groom-derives-routing-candidates.md": 50d3794a575f214e
  "scenarios/groom-derives-routing-candidates.md#Behavior": f77924225b21332f
  "scenarios/groom-derives-routing-candidates.md#Context": 4cd2333ae6e6dba5
  "scenarios/groom-derives-routing-candidates.md#Edge Cases": 0d4ee6331561a158
  "scenarios/groom-derives-routing-candidates.md#Groom-derives-routing-candidates": b2a13b8f9fcf781f
  "scenarios/groom-derives-routing-candidates.md#Open Questions": 9fc5979d590cdb97
  "scenarios/groom-derives-routing-candidates.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/help-answers-with-no-model-turn.md": 50d3794a575f214e
  "scenarios/help-answers-with-no-model-turn.md#Behavior": 2d8a0841be5dfc01
  "scenarios/help-answers-with-no-model-turn.md#Context": 03f7df1375a6f65a
  "scenarios/help-answers-with-no-model-turn.md#Edge Cases": 97d08e6949ca3686
  "scenarios/help-answers-with-no-model-turn.md#Help-answers-with-no-model-turn": 0f614ca491bed7c1
  "scenarios/help-answers-with-no-model-turn.md#Open Questions": 9fc5979d590cdb97
  "scenarios/help-answers-with-no-model-turn.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/one-search-covers-referenced-sections.md": cb923bc6c520d885
  "scenarios/one-search-covers-referenced-sections.md#Behavior": eb4cdc89cb3771db
  "scenarios/one-search-covers-referenced-sections.md#Context": 0c52c47a6560da73
  "scenarios/one-search-covers-referenced-sections.md#Edge Cases": bdd0569eb5b64c4e
  "scenarios/one-search-covers-referenced-sections.md#One-search-covers-referenced-sections": 763e79c13b6bf910
  "scenarios/one-search-covers-referenced-sections.md#Open Questions": 9fc5979d590cdb97
  "scenarios/one-search-covers-referenced-sections.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/reference-reads-follow-the-cited-sections.md": 50d3794a575f214e
  "scenarios/reference-reads-follow-the-cited-sections.md#Behavior": 7f7beebd1d93133e
  "scenarios/reference-reads-follow-the-cited-sections.md#Context": 95d01ed3d85da4ab
  "scenarios/reference-reads-follow-the-cited-sections.md#Edge Cases": 2e396e1f0464085b
  "scenarios/reference-reads-follow-the-cited-sections.md#Open Questions": 9fc5979d590cdb97
  "scenarios/reference-reads-follow-the-cited-sections.md#Reference-reads-follow-the-cited-sections": 3f4664e2b21ee299
  "scenarios/reference-reads-follow-the-cited-sections.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/rules-load-without-shell-reads.md": 50d3794a575f214e
  "scenarios/rules-load-without-shell-reads.md#Behavior": c0314a10daca8ffa
  "scenarios/rules-load-without-shell-reads.md#Context": 3ab17e32e196e039
  "scenarios/rules-load-without-shell-reads.md#Edge Cases": 7d4f62c2b91d3876
  "scenarios/rules-load-without-shell-reads.md#Open Questions": 9fc5979d590cdb97
  "scenarios/rules-load-without-shell-reads.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/rules-load-without-shell-reads.md#Rules-load-without-shell-reads": 8d87b33640c35aac
  "scenarios/the-search-goes-out-with-the-first-call.md": cb923bc6c520d885
  "scenarios/the-search-goes-out-with-the-first-call.md#Behavior": 1bda8fc7f0f9d4d6
  "scenarios/the-search-goes-out-with-the-first-call.md#Context": c50f825b9386d65a
  "scenarios/the-search-goes-out-with-the-first-call.md#Edge Cases": e5765fcb05b522af
  "scenarios/the-search-goes-out-with-the-first-call.md#Open Questions": 9fc5979d590cdb97
  "scenarios/the-search-goes-out-with-the-first-call.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/the-search-goes-out-with-the-first-call.md#The-search-goes-out-with-the-first-call": 10eb5658eaecebec
  "spec.md": 68bf40ed3440dfba
  "spec.md#080 — Deterministic runtime efficiency": 67305eed78f0c877
  "spec.md#A view for each path": 88f92c30fcb563cb
  "spec.md#Acceptance Criteria": eed9179e151e2ef4
  "spec.md#Applicable Rules": 4ed691b6ecb873a8
  "spec.md#Behavior": 9eefe5610fa92954
  "spec.md#Bounded tool results": ed5e9e87a4219b15
  "spec.md#Edge Cases": 86970d58dae27734
  "spec.md#Loading tools": 149ca89a5b2ae964
  "spec.md#Motivation": df4dac1820c9e059
  "spec.md#Open Questions": 20edda8881516e4e
  "spec.md#Resolved Questions": 1d54766b5f6c4d9a
  "spec.md#`/{project}:status` without a model turn": fe1050dd9d692ea9
rule-verdicts:
  BE-COMPAT-001: {verdict: addressed, cite: "plan.md#`render-status` serves the view, and `dashboard` stops carrying it"}
  BE-ERR-002: {verdict: waived, reason: "the tools 080 adds (`render-status`, `read-section`, `render-help` and `merge-status-hook`) return their errors through the runtime's surface, which 022's departure from this rule decides: no error the runtime returns carries a correlation ID, and no MCP tool error a stable code, its response correlated by the request's JSON-RPC `id` (the agent's recommendation, adopted by the operator, 2026-12-16)", decided-by: "andy@stone.dev", decided-at: "2026-12-16T19:08:18Z"}
  BE-INPUT-001: {verdict: addressed, cite: "plan.md#Rules reach the model through `discover-rule-files`"}
  BE-INPUT-002: {verdict: addressed, cite: "data-model.md#Bounded results"}
  BE-INPUT-003: {verdict: addressed, cite: "plan.md#`merge-status-hook` installs the hook and gates it on the version"}
  BE-INPUT-004: {verdict: addressed, cite: "plan.md#Rules reach the model through `discover-rule-files`"}
  BE-INPUT-008: {verdict: addressed, cite: "plan.md#`merge-status-hook` installs the hook and gates it on the version"}
  BE-INPUT-011: {verdict: addressed, cite: "plan.md#One view model, two renderings, one bound"}
  BE-PAYLOAD-001: {verdict: addressed, cite: "spec.md#Bounded tool results"}
  BE-PAYLOAD-002: {verdict: addressed, cite: "plan.md#Reference sections are read through `read-section`"}
  BE-QUERY-003: {verdict: addressed, cite: "plan.md#Corpus-growing results are bounded through `bounded_lists`"}
  BE-TIMEOUT-001: {verdict: addressed, cite: "plan.md#Tool loading derives from each command's parsed steps"}
  BE-TXN-002: {verdict: waived, reason: "concurrent `/{project}:configure` runs read-modify-write the per-contributor `settings.local.json` through `merge-status-hook` with no version check or lock, so one run's hook entry can be lost; both merges are idempotent, so the next run restores it, and a lock would serialize a file two runs rarely share (Edge Cases; owner, 2026-11-14)", decided-by: "andy@stone.dev", decided-at: "2026-11-14T17:31:43Z"}
  CFG-CONST-001: {verdict: addressed, cite: "plan.md#Claude Code's hook runs `ductus hook status`, a host surface, not a primitive"}
  CFG-CONST-002: {verdict: addressed, cite: "plan.md#Tool loading derives from each command's parsed steps"}
  CFG-CONST-003: {verdict: addressed, cite: "plan.md#Tool loading derives from each command's parsed steps"}
  CFG-CONST-004: {verdict: addressed, cite: "plan.md#Tool loading derives from each command's parsed steps"}
  CFG-ENV-001: {verdict: addressed, cite: "plan.md#Tool loading derives from each command's parsed steps"}
  CFG-ENV-002: {verdict: addressed, cite: "plan.md#Tool loading derives from each command's parsed steps"}
  CFG-ENV-004: {verdict: addressed, cite: "plan.md#Tool loading derives from each command's parsed steps"}
  CFG-ENV-005: {verdict: addressed, cite: "plan.md#Tool loading derives from each command's parsed steps"}
  CFG-ENV-007: {verdict: addressed, cite: "plan.md#Claude Code's hook runs `ductus hook status`, a host surface, not a primitive"}
  CFG-ENV-008: {verdict: addressed, cite: "plan.md#Tool loading derives from each command's parsed steps"}
rules-judged: 307
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 26
  undispositioned: 0
decisions:
  - key: artifact-size — `specs/080-deterministic-runtime-efficiency/plan.md` is 65585 bytes, 2 read pages at the 50000-byte read size
    outcome: waived
    reason: plan.md is 080's design record, over one read before this reopening (it was 64,683 bytes at 0.59.11's review); its finished Affected Files rows are trimmed with /ductus:prune once 080 is done
    decided-at: 2026-11-26T01:21:32Z
    decided-by: andy@stone.dev
  - key: "grounding — Motivation: 'Claude Code saves a result over 50,000 characters to a file and replaces one over its token cap with an error' is stated as fact with no source in that section (the MCP docs are cited only later, under Resolved Questions)."
    outcome: waived
    reason: "advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:12Z
    decided-by: rule
  - key: "grounding — Resolved Questions (alwaysLoad entry), Constraint: 'Claude Code cuts the description of a tool loaded upfront at 4,096 characters, against 16,384 through tool search' carries no citation or hedge; the plan's Always loaded (AC21) test relies on it."
    outcome: waived
    reason: "advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:12Z
    decided-by: rule
  - key: "grounding — Resolved Questions (older Claude Code release entry), Rejected alternatives: 'Claude Code reads only user, project and local settings, and the project file is the team's' is stated as fact with no source."
    outcome: waived
    reason: "advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:12Z
    decided-by: rule
  - key: "grounding — Resolved Questions (block presentation entry), No alternative: 'MessageDisplay transforms only assistant text, and a systemMessage without a block lets the prompt reach the model' carries no citation, test or hedge."
    outcome: waived
    reason: "advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:12Z
    decided-by: rule
  - key: "grounding — Behavior, Loading tools: 'Each search costs an extra model step, while the search itself returns in about 0.01 s' is uncited at that point (figures sit later in Resolved Questions without a method pointer to research.md)."
    outcome: waived
    reason: "advisory and no chore: a measurement recorded where the decision was made; no behavior rests on it"
    decided-at: 2026-12-01T22:46:12Z
    decided-by: rule
  - key: "grounding — Claude Code's hook entry, Failure: 'The reference makes exit 2 block the expansion, and any other non-zero exit a non-blocking error' names no source; 'the reference' is not tied to the hooks document cited in the preceding bullets."
    outcome: waived
    reason: "advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:12Z
    decided-by: rule
  - key: "grounding — Always loaded (AC21): 'rmcp 3.9.0's Tool.meta serializes as _meta' is a claim about an external crate's behavior with no file, symbol or test cited."
    outcome: waived
    reason: "advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:12Z
    decided-by: rule
  - key: "grounding — Help answers through the status surfaces, ductus hook help: 'clap otherwise generates ductus hook help itself' is a claim about clap's behavior with no source."
    outcome: waived
    reason: "advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:12Z
    decided-by: rule
  - key: "grounding — Rules reach the model through discover-rule-files, Malformed rule headings: 'The parser opens a rule only at a heading the rule-ID grammar matches' describes existing code behavior without naming the grammar's file or symbol in that bullet."
    outcome: waived
    reason: "advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it"
    decided-at: 2026-12-01T22:46:12Z
    decided-by: rule
  - key: "grounding — Behavior, Loading tools: 'Claude Code defers each MCP tool's schema until the agent searches for it' cites no source."
    outcome: waived
    reason: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it
    decided-at: 2026-12-03T23:17:14Z
    decided-by: rule
  - key: "grounding — Resolved Questions (What bound do primitive results keep?): 'A text result over 50,000 characters is saved to a file unless the tool declares _meta[\"anthropic/maxResultSizeChars\"], which allows up to 500,000' cites 'its MCP docs' by name only, with no URL or page."
    outcome: waived
    reason: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it
    decided-at: 2026-12-03T23:17:14Z
    decided-by: rule
  - key: "grounding — Tool loading derives from each command's parsed steps: 'The parser ends the section at its first sub-heading, so a command whose steps all sit under sub-headings, as amend's do, parses as legacy prose' states how the parser behaves without a file-and-symbol citation."
    outcome: waived
    reason: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it
    decided-at: 2026-12-03T23:17:14Z
    decided-by: rule
  - key: "grounding — Trade-offs, 'Making the canonical sets the default when no entry is passed': 'Over MCP an omitted list and an empty one arrive alike' is a claim about the MCP transport with no citation."
    outcome: waived
    reason: a claim about how MCP delivers an omitted and an empty list, the protocol's behavior rather than this system's; citing it is a fetch outside analyze's scope, and the Trade-off it supports gates nothing
    decided-at: 2026-12-03T23:17:14Z
    decided-by: rule
  - key: "grounding — One view model, two renderings, one bound (What the agent gets past the bound): the 279,572-byte and 791,817-byte file sizes and 'lacks the references readout' are stated with no method, command or research.md citation."
    outcome: waived
    reason: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure
    decided-at: 2026-12-03T23:17:14Z
    decided-by: rule
  - key: "grounding — One view model, two renderings, one bound: 'Without that exception the view would pass the read size at about 660 unresolved questions on this repository's slugs' is a computed figure with no stated derivation."
    outcome: waived
    reason: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure
    decided-at: 2026-12-03T23:17:14Z
    decided-by: rule
  - key: "grounding — Resolved Questions (Does the status path keep dashboard's payload?; Does read-tasks gain an inline unchecked count?): '`check-review-gate` reads `tasks.md` itself and blocks `done` on an unchecked task in both forms' states existing code behavior with no file or symbol cited."
    outcome: waived
    reason: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
  - key: "grounding — Resolved Questions (Does the status path keep dashboard's payload?), Consumers: which command sources read the payload ('only review.md's --all ... and target.md's step 3'; 'clarify.md mentions the dashboard only in prose') is a search result stated with no command or method."
    outcome: waived
    reason: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
  - key: "grounding — Corpus-growing results are bounded: 'The walker emits no result to a host, so the read size bounds nothing there' states the walker's behavior with no file or symbol cited."
    outcome: waived
    reason: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
  - key: "grounding — Corpus-growing results are bounded: '`implement` runs five bounded primitives in one walk' states a count of the walk's primitives with no source cited."
    outcome: waived
    reason: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
  - key: "grounding — Corpus-growing results are bounded: '`read-spec` carries no audit record' and '`check-artifacts` still reads the review record through the unbounded `compute`' state existing code behavior with no file or symbol cited."
    outcome: waived
    reason: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
  - key: "grounding — Trade-offs (One entry for status and help, with a widened matcher): 'a `hook` member that reads `command_name` from the input, a field this project has not observed' states the host's hook input with no source cited."
    outcome: waived
    reason: a claim about an external tool's behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
  - key: "grounding — Trade-offs (Leaving every body search to the model): 'the 6.99 s and 3 of 7 model requests the failed round's three `grep`s cost' is a measurement with no method or `research.md` pointer."
    outcome: waived
    reason: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
  - key: "grounding — Edge Cases: 'the hook's environment carries `CLAUDE_CODE_SESSION_ID` (verified 2026-11-08)' is a dated verification whose method is not stated."
    outcome: waived
    reason: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
  - key: "grounding — Edge Cases: 'Collapsing took the 77-spec table from 7,625 to 4,271 characters' is a measurement with no stated method."
    outcome: waived
    reason: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
  - key: "grounding — Corpus-growing results are bounded and Trade-offs (Renaming merge-status-hook): 'Those readers sit in 12 command sources and 5 references' and 'The name is in 28 live files (115 occurrences, 7 specs)' are counts with no stated method."
    outcome: waived
    reason: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure
    decided-at: 2026-12-16T18:23:31Z
    decided-by: rule
---

# Analysis — 080-deterministic-runtime-efficiency

## Summary

0 hard-fail, 0 blocking, 26 advisory; not blocking. 7 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 26 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

- artifact-size — `specs/080-deterministic-runtime-efficiency/plan.md` is 66475 bytes, 2 read pages at the 50000-byte read size — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: plan.md is 080's design record, over one read before this reopening (it was 64,683 bytes at 0.59.11's review); its finished Affected Files rows are trimmed with /ductus:prune once 080 is done
- grounding — Resolved Questions, 'Which ductus tools set anthropic/alwaysLoad', Constraint: states Claude Code cuts a tool description loaded upfront at 4,096 characters against 16,384 through tool search, with no citation or assumption marker. — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Tool loading section, Always loaded (AC21): states rmcp 3.9.0's Tool.meta serializes as _meta, with no file, symbol or command cited for the library behavior. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Tool loading section: states the parser ends the Instructions section at its first sub-heading, so amend's steps parse as legacy prose, with no parser file or symbol cited at that claim. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Configure's canonical sets section, Trade-offs entry 'Making the canonical sets the default': states that over MCP an omitted list and an empty one arrive alike, with no source cited. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a claim about how MCP delivers an omitted and an empty list, the protocol's behavior rather than this system's; citing it is a fetch outside analyze's scope, and the Trade-off it supports gates nothing (decided by the rule)
- grounding — Help answers through the status surfaces, ductus hook help: states clap otherwise generates `ductus hook help` itself, with no citation or command shown for it. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions (block presentation entry), No alternative: 'MessageDisplay transforms only assistant text, and a systemMessage without a block lets the prompt reach the model' carries no citation, test or hedge. — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions (older Claude Code release entry), Rejected alternatives: 'Claude Code reads only user, project and local settings, and the project file is the team's' is stated as fact with no source. — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Behavior, Loading tools: 'Each search costs an extra model step, while the search itself returns in about 0.01 s' is uncited at that point (figures sit later in Resolved Questions without a method pointer to research.md). — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: advisory and no chore: a measurement recorded where the decision was made; no behavior rests on it (decided by the rule)
- grounding — Motivation: 'Claude Code saves a result over 50,000 characters to a file and replaces one over its token cap with an error' is stated as fact with no source in that section (the MCP docs are cited only later, under Resolved Questions). — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions (What bound do primitive results keep?): 'A text result over 50,000 characters is saved to a file unless the tool declares _meta["anthropic/maxResultSizeChars"], which allows up to 500,000' cites 'its MCP docs' by name only, with no URL or page. — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Claude Code's hook entry, Failure: 'The reference makes exit 2 block the expansion, and any other non-zero exit a non-blocking error' names no source; 'the reference' is not tied to the hooks document cited in the preceding bullets. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: advisory and no chore: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Rules reach the model through discover-rule-files, Malformed rule headings: 'The parser opens a rule only at a heading the rule-ID grammar matches' describes existing code behavior without naming the grammar's file or symbol in that bullet. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: advisory and no chore: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — One view model, two renderings, one bound (What the agent gets past the bound): the 279,572-byte and 791,817-byte file sizes and 'lacks the references readout' are stated with no method, command or research.md citation. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure (decided by the rule)
- grounding — Behavior, Loading tools: 'Claude Code defers each MCP tool's schema until the agent searches for it' cites no source. — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: a claim about an external tool's documented behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — One view model, two renderings, one bound: 'Without that exception the view would pass the read size at about 660 unresolved questions on this repository's slugs' is a computed figure with no stated derivation. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure (decided by the rule)
- grounding — Resolved Questions (Does the status path keep dashboard's payload?; Does read-tasks gain an inline unchecked count?): '`check-review-gate` reads `tasks.md` itself and blocks `done` on an unchecked task in both forms' states existing code behavior with no file or symbol cited. — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Resolved Questions (Does the status path keep dashboard's payload?), Consumers: which command sources read the payload ('only review.md's --all ... and target.md's step 3'; 'clarify.md mentions the dashboard only in prose') is a search result stated with no command or method. — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure (decided by the rule)
- grounding — Corpus-growing results are bounded: 'The walker emits no result to a host, so the read size bounds nothing there' states the walker's behavior with no file or symbol cited. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Corpus-growing results are bounded: '`implement` runs five bounded primitives in one walk' states a count of the walk's primitives with no source cited. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Corpus-growing results are bounded: '`read-spec` carries no audit record' and '`check-artifacts` still reads the review record through the unbounded `compute`' state existing code behavior with no file or symbol cited. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a claim about existing repository behavior whose re-sourcing needs a source read outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Trade-offs (One entry for status and help, with a widened matcher): 'a `hook` member that reads `command_name` from the input, a field this project has not observed' states the host's hook input with no source cited. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a claim about an external tool's behavior whose re-sourcing needs a fetch outside analyze's scope, research rather than a chore; no requirement rests on it (decided by the rule)
- grounding — Trade-offs (Leaving every body search to the model): 'the 6.99 s and 3 of 7 model requests the failed round's three `grep`s cost' is a measurement with no method or `research.md` pointer. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure (decided by the rule)
- grounding — Edge Cases: 'the hook's environment carries `CLAUDE_CODE_SESSION_ID` (verified 2026-11-08)' is a dated verification whose method is not stated. — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure (decided by the rule)
- grounding — Edge Cases: 'Collapsing took the 77-spec table from 7,625 to 4,271 characters' is a measurement with no stated method. — `specs/080-deterministic-runtime-efficiency/spec.md` — **waived**: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure (decided by the rule)
- grounding — Corpus-growing results are bounded and Trade-offs (Renaming merge-status-hook): 'Those readers sit in 12 command sources and 5 references' and 'The name is in 28 live files (115 occurrences, 7 specs)' are counts with no stated method. — `specs/080-deterministic-runtime-efficiency/plan.md` — **waived**: a measurement recorded where the decision it sized was made; re-deriving it at its own commit is research, not a mechanical fix, and no behavior rests on the figure (decided by the rule)

## Deferred to other specs

*None.*

## Waived rules

- BE-ERR-002 (MUST) — the tools 080 adds (`render-status`, `read-section`, `render-help` and `merge-status-hook`) return their errors through the runtime's surface, which 022's departure from this rule decides: no error the runtime returns carries a correlation ID, and no MCP tool error a stable code, its response correlated by the request's JSON-RPC `id` (the agent's recommendation, adopted by the operator, 2026-12-16) — decided by `andy@stone.dev` at `2026-12-16T19:08:18Z`
- BE-TXN-002 (MUST) — concurrent `/{project}:configure` runs read-modify-write the per-contributor `settings.local.json` through `merge-status-hook` with no version check or lock, so one run's hook entry can be lost; both merges are idempotent, so the next run restores it, and a lock would serialize a file two runs rarely share (Edge Cases; owner, 2026-11-14) — decided by `andy@stone.dev` at `2026-11-14T17:31:43Z`

## Contradictions

*None.*

## Unexamined targets

- anchor-target-unjudgeable: 2
- never-existed: 1
- root-absent: 4

## Fixed in this run

*None.*

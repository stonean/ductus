# 058 — Findings route at discovery Data Model

The shapes 058 adds to or removes from the two audit records and the
primitives that write them. Field shapes follow `ReviewBlock` and
`AnalyzeBlock` in `runtime/src/schema/primitives.rs`, and the waiver record in
the 020 data model.

Since [076](../076-waived-and-deferred-findings-are-distinct-dispositions/data-model.md),
`routed` is `deferred` and `discarded` is `waived`, read under the old names
from a record written before; that data model adds a deferral's `task`,
`work-item` and derived `gating`, and the `lapsed` result.

## `dispositions` — in both `review.md` and `analysis.md` frontmatter

```yaml
dispositions:
  fixed: 1
  deferred: 2
  waived: 1
  undispositioned: 0
```

| Field | Type | Notes |
| --- | --- | --- |
| `fixed` | u32 | Findings fixed in the run. A fixed finding is gone from the re-check, so it is counted from the run's first pass. |
| `deferred` | u32 | As [076's data model](../076-waived-and-deferred-findings-are-distinct-dispositions/data-model.md) defines it. |
| `waived` | u32 | As [076's data model](../076-waived-and-deferred-findings-are-distinct-dispositions/data-model.md) defines it. |
| `undispositioned` | u32 | Live findings with neither. Recorded and reported; the gate does not read it, since only a gating finding holds `done`, and a review's open real bug does so through `open-findings` (079, AC34). |

**Notes.**

- **What is counted.** In `review.md` the map counts **observations** only.
  MUST and SHOULD violations keep their own counts and their fix, waive or defer
  model. In `analysis.md` it counts findings of every tier.
- **Absent is not zero.** `Option<Dispositions>` on both structs. `None` means
  the record predates 058, and the gate blocks an `in-progress` spec on it.
  `Some` with every count zero means a run that found nothing.
- **Derived, never authored.** Both writers compute the map from the
  dispositions they are given. `analysis.md`'s `undispositioned` is the re-check's
  live tier total (the host-supplied `hard-fail`, `blocking-findings` and
  `advisory` arguments, before 076 nets released findings out of the recorded
  gating counts) minus the live findings carrying `deferred` or `waived`. A finding the caller does not
  itemize therefore counts as undispositioned.

## `decisions` — the persisted list, in both records

```yaml
decisions:
  - key: "grounding — plan.md cites runtime/src/foo.rs, which does not exist"
    outcome: deferred
    target: specs/031-some-feature/scenarios/foo-grounding.md
    decided-at: 2026-09-25T14:40:00Z
    decided-by: dev@example.com
  - key: "applicable-rules — BE-AUTHN-001 is listed but its trigger does not fire"
    outcome: waived
    reason: "Spec cites the rule for a future endpoint; no trigger surface yet"
    decided-at: 2026-09-25T14:41:00Z
    decided-by: dev@example.com
```

| Field | Type | Required | Notes |
| --- | --- | --- | --- |
| `key` | string | yes | Analyze: `{family} — {message}`. Review: the observation's rendered line, as `observation_line` builds it — its text, then an em dash and its path in backticks, or the text alone. A deferred MUST or SHOULD violation: `` rule {rule-id} at {file} in `{site}` ``, by site since 020's AC19 (076's data model). |
| `outcome` | `deferred` \| `waived` | yes | `fixed` is never stored: a fixed finding stops firing. `undispositioned` is never stored: it is the absence of a decision. |
| `target` | string (repo-relative path) | when `deferred` without a `work-item` | The scenario, `tasks.md`, spec, or rule file the finding was deferred to. |
| `reason` | string | when `waived` | Free text; an empty string is invalid. |
| `decided-at` | ISO 8601 timestamp | yes | The run's own timestamp (`reviewed-at` or `analyzed-at`), stamped by the writer when the decision is new, or the time `rewrite-decision` rewrote a review decision (spec 079). A re-matched decision keeps its original. |
| `decided-by` | string | yes | The writer's `decided-by` argument — `git config user.email`, as `waived-by` is — or `rule` for what the disposition rule decided (`079-review-and-analysis-work-converges`). |
| (additional fields) | any | no | Open-schema, preserved verbatim on re-render, as waiver extras are. |

**Lifecycle.** The rules mirror review waivers
(`framework/reference/review.md` §Per-run waiver processing, §Malformed and duplicate waivers):

- **Matched.** The key fired this run. The entry is re-rendered unchanged, and
  the finding counts under its outcome without being asked about.
- **Expired.** The key did not fire, and the run evaluated its source, or, on
  any run, more findings fire at a violation's key than its `covers`, or the key
  was recorded before sites (020's AC19; 076's data model). The
  entry is dropped on this write. For a deferred finding, this is the moment the
  deferred work landed.
- **Retained.** The key did not fire, but the run did not evaluate its source:
  a review with a pass that did not run (a dimension-restricting flag, or an
  empty scope), or an analysis that could not read a target it meant to
  examine (a skipped target in the *could not be read* class) or could not
  resolve a registered shared constitution. A target excluded by construction
  does not count
  ([only-unreadable-targets-retain-decisions](scenarios/only-unreadable-targets-retain-decisions.md)).
  On the review record a key naming a file still on disk that the run's scope
  does not hold is retained too (079). The entry is re-rendered unchanged.
- **Malformed.** A required field is missing, the outcome's companion is missing
  (a deferral's `target` and `work-item` both, or a waiver's `reason`), or a
  field its outcome forbids is present (076's data model). It produces a notice, is never expired, and
  applies to nothing. An entry with no fields at all is the one exception: it
  holds no decision to lose, so a re-render drops it, as it drops an all-empty
  waiver.
- **Duplicate key.** Keys compare flattened to one line, as the writers store
  them. The first entry applies; each duplicate produces a notice and is never
  applied. It is dropped when its key expires or is decided again, as a
  duplicate waiver goes with its key, because a new decision replaces every
  stored entry for that key.
- **Unparseable list.** `validate-frontmatter` reports it as a hard failure
  naming the file, and the writers refuse to write rather than treat it as
  empty. So does a record whose frontmatter does not parse at all, since its
  list cannot be read either. `write-analysis` overwrites a prior
  `analysis.md` that opens no frontmatter block: it stores no decisions, and
  re-running `/{project}:analyze` repairs it.

A hard-fail or blocking analyze finding is never stored as `waived`, because
the writer rejects that outcome for those tiers. A stored `deferred` decision
for one keeps the finding blocking until the re-check no longer produces it,
unless its deferral releases it (076).

## Removed fields

| Where | Field | Replaced by |
| --- | --- | --- |
| `review.md` frontmatter | `captured-issues` | `dispositions` |
| `analysis.md` frontmatter | `captured-issues` | `dispositions` |
| `review.md` body | `## Captured issues` | — (observations carry their disposition inline) |
| `analysis.md` body | `## Captured issues` | `## Fixed in this run` |
| `compute-review-scope` result | `captured-issues` | — |
| `diff-cross-spec` result | `inbox-additions`, `inbox-standing` | — |
| `write-review` args | `captured-issues` | — |
| `write-review` result | `observations-captured`, `inbox-standing` | `dispositions` |
| `write-analysis` args | `captured-issues` | `findings` |
| `write-analysis` result | `captured-issues` | `dispositions` |
| `append-inbox` args | `dedup-prefix` | — |
| `append-inbox` result | `deduped` | — |

`append-inbox`'s dedup guard existed for `/{project}:implement`'s auto-capture
and the adoption security audit, the two writers 058 removed; `/{project}:log`
never passed it, so it had no caller left. A caller that still passes
`dedup-prefix` is refused on MCP and the CLI, which reject an unknown argument
by name; only the exec interpreter, which binds a primitive's arguments from a
wider context, ignores it, and the append then always happens.

A record written before 058 that carries `captured-issues` still parses,
because neither record struct denies unknown fields. The key is dropped the
next time its writer runs.

## Changed primitive inputs

Neither writer takes a list of new decisions. Each derives them from the
dispositioned findings it is handed — every deferred or waived live finding
not already stored with the same outcome and, for a deferral, the same work
(076's data model), except that a decision the rule made never replaces a person's
standing one (079) — and requires `decided-by` only when
at least one is new and no rule decided it. The shared disposition shape is `Disposition`
(`outcome`, a `DispositionOutcome`, plus `target` and `reason`, and 076's
`task` and `work-item`).

### `write-review` args

| Field | Type | Notes |
| --- | --- | --- |
| `observations` | list of `ReviewObservation` | Each now carries its disposition (below). |
| `expired-decisions` | list of decision refs | From `process-decisions`' `expired`; dropped on this write. |
| `decided-by` | string, optional | Author of this run's new decisions. Required when any observation is newly deferred or waived other than `by-rule`, or any violation newly deferred (076), or any `new-waivers` item is passed (079), or a fix round is waived (078). |

### `ReviewObservation` — the `write-review` `observations` entry

| Field | Type | Notes |
| --- | --- | --- |
| `text` | string | Unchanged. Single line, non-empty. |
| `path` | string, optional | Unchanged. |
| `disposition.outcome` | `fixed` \| `deferred` \| `waived` \| `undispositioned` | New. Defaults to `undispositioned`. |
| `disposition.target` | string | Required when `deferred` without a `work-item`. |
| `disposition.reason` | string | Required when `waived`. |
| `disposition.by-rule` | bool, optional | The disposition rule decided it (079): a fix, or a waiver stored with `decided-by: rule`. Allowed only with `fixed` or `waived`. |
| `contract-break` | bool, optional | The observation shows the spec's own code breaks its contract (079): fixed or deferred, never waived by the rule. |
| `real-bug` | bool, optional | The observation shows a real bug in any spec's code (079, AC34): fixed, or decided by a person, never waived by the rule. |
| `decision-key` | string, optional | The key of a stored decision the host matched this observation to. |

### `write-analysis` args

| Field | Type | Notes |
| --- | --- | --- |
| `findings` | list of `AnalysisFinding` | Replaces `captured-issues`. |
| `expired-decisions` | list of decision refs | From `process-decisions`' `expired`; dropped on this write. |
| `decided-by` | string, optional | Author of this run's new decisions. Required when any live finding is newly deferred or waived other than `by-rule`. |

The tier counts stay host-supplied scalars from the re-check.

### `AnalysisFinding` — the new `write-analysis` `findings` entry

Its optional `decision-key` names the stored decision the host matched the
finding to, because many analyze messages are host-worded and do not
reproduce byte for byte (scenario
`analyze-findings-match-decisions-by-host-judgment`). Absent, the key is
`{family} — {message}`.

| Field | Type | Notes |
| --- | --- | --- |
| `tier` | `AnalysisTier`: `hard-fail` \| `blocking` \| `advisory` | Tier as detected. Required: the waiver refusal reads it, so no default is safe. |
| `family` | string | The detecting family, e.g. `review-state-drift`, `grounding`. |
| `message` | string | Single line. With `family`, forms the key. |
| `path` | string | The citing artifact. |
| `live` | bool | `false` for a finding fixed in the run and absent from the re-check. Defaults to `true`. |
| `disposition` | as above | `waived` is rejected when `tier` is `hard-fail` or `blocking`. |
| `decision-key` | string, optional | The key of a stored decision the host matched this finding to. A blank one is no key. |

### `AppendTaskArgs.dedup-title`

`bool`, default `false`. When `true`, an existing **pending** task section whose
title equals `title` and whose checkbox items equal the ones this call would
write is returned with `appended: false` rather than appended again. The items
are part of the match because a disposition task's title carries only the
finding's summary, and its `{path} — {detail}` body item is what tells two
findings sharing a summary apart. A spent section never matches.

## New primitive: `process-decisions`

| Arg | Type | Notes |
| --- | --- | --- |
| `feature` | string | Feature directory under the spec root. |
| `record` | `review` \| `analysis` | Which record's `decisions:` to read. |
| `fired` | list of strings | This run's finding keys; on the CLI, `--fired-json FILE` from a staging directory, as `process-waivers`' `fired` is (022 task 24). |
| `fired-violations` | list of `{rule, file, site, line-range, decision-key}` | The review record's MUST and SHOULD violations, one entry per finding: each keyed `` rule {rule-id} at {file} in `{site}` `` (`rule {rule-id} at {file}` for a finding naming no site, which no stored decision matches), a `decision-key` that is not that key refused, and the findings at a key counted per site as `process-waivers` counts its `fired` (020's AC19, task 23). Refused on the analysis record; on the CLI, `--fired-violations-json FILE`. |
| `restricted` | bool | The run did not evaluate every source: a review pass did not run, or an analysis could not read a target it meant to examine or could not resolve a registered shared constitution. |
| `since` | string, optional | A review's `--since`. On the review record a decision whose key names a file still on disk that this window's scope does not hold is retained (079). |

| Result field | Type | Notes |
| --- | --- | --- |
| `matched` | list of decision refs | Key, outcome, and a deferral's work or a waiver's reason. A deferral whose work is complete is listed in `lapsed` instead (076). |
| `expired` | list of decision refs | Passed to the writer as `expired-decisions`. |
| `retained` | list of decision refs | Re-rendered unchanged; inline only when empty, and otherwise in the file `lists-file` names (066 task 22). |
| `notices` | list of strings | Malformed, duplicate and expired entries, each named, 076's lapsed deferrals and unreadable deferral targets, and one line per reason a decision was retained; each retained decision's own line is in the file's `retained-notices`. |
| `form`, `lists-file`, each list's `-count` | | The bound 066's data model states (`process-decisions`, **Size**): past the read size the lists move to the file `lists-file` names, and each count stays inline. |

[076's data model](../076-waived-and-deferred-findings-are-distinct-dispositions/data-model.md) adds the `lapsed` result field and a decision ref's `task` and `work-item`.

## New gate blocks — `ReviewGateBlock`

| Variant | When | Message names |
| --- | --- | --- |
| `record-predates-dispositions` | An `in-progress` spec's `review.md` or `analysis.md` has no `dispositions:` map | The record, and the command to re-run |
| `undispositioned-findings` | An outstanding gating finding: the review record's MUST and SHOULD violations, or the analysis's hard-fail and blocking findings, neither waived nor released by its deferral, above zero. The wire name predates scenario `findings-cost-in-proportion-to-risk`, when it read `dispositions.undispositioned` | The count per record, each deferral that holds `done` with its work (076), and the command to re-run |

Since 079 each is checked with its record's half of the gate: the review
record's predates and gating checks with the rest of what only a review clears,
before the fix-round and review-owed checks, and the analysis record's after the
analyze record checks. Each message names one record.

## New `check-artifacts` family — `disposition-drift`

At `done`, `Advisory`, one finding when `review.md`'s `undispositioned` is
above zero, with `path` = `spec.md`. A record without a `dispositions:` map
produces nothing. `analysis.md` is not judged here: `/{project}:analyze` judges
it after writing it, from the record it wrote
([analysis-drift-judges-the-record-it-writes](scenarios/analysis-drift-judges-the-record-it-writes.md)). `/{project}:analyze --fix` does not revert on this family: the
`review.md` observations it counts do not hold `done`, and a broken contract left open, which does since 079, is review-state drift's.

## `DashboardResult.inbox-standing`

The existing `InboxStanding` (in `primitives.rs`), moved from the
`write-review` and `diff-cross-spec` results. `pipeline_view::inbox_line`
renders it, in `render-status`'s view (080), as one `Inbox:` line in one of
four states:

- `Inbox: N item(s) outstanding, oldest YYYY-MM-DD — run /{project}:groom to route`
- `Inbox: N item(s) outstanding, age undeterminable — run /{project}:groom to route`
- `Inbox: ✓ clean`
- `Inbox: ? no readable {specs-root}/inbox.md — nothing examined`

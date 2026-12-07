---
status: done
dependencies: [022-deterministic-runtime]
next-criterion: 8
cross-spec-impact: [000-slash-commands, 020-code-review, 079-review-and-analysis-work-converges, 081-reviews-and-checks-follow-what-changed]
---

# 066 — Audit Records and the Completion Gate

The runtime primitives that record a spec's two audits — `/{project}:review` in `review.md` and `/{project}:analyze` in `analysis.md` — and the pre-`done` gate that reads them. The parser, the interpreter, the protocol and the shared surfaces these primitives build on are [022 — Deterministic Runtime](../022-deterministic-runtime/spec.md)'s; the record schema itself is the constitution's (§text-first-artifacts, Audit records). The argument and result shapes are in [data-model.md](data-model.md).

> **Signpost:** [020](../020-code-review/spec.md)'s AC19 anchors a review waiver at a rule, file and site: `process-waivers` classifies each `anchors` item, with its `covers` count, and a departure waiver's `file` paths at any site, and expires an anchor recorded before sites. [data-model.md](data-model.md)'s `process-waivers` section and scenario `process-waivers-file-lists` state it.
>
> **Changed by [076 — Waived and deferred findings are distinct dispositions](../076-waived-and-deferred-findings-are-distinct-dispositions/spec.md).**
> `write-review` and `write-analysis` record a deferral's work (`target`,
> `task`, `work-item`) and its derived `gating`, refuse a deferral that names
> no work or work that does not exist, and leave a gating finding its deferral
> releases out of the counts. `process-decisions` returns `lapsed`
> for a deferral whose work is complete while its finding still fires, and
> `check-review-gate`'s gating-finding check names each deferral that holds `done`. The
> `dispositions:` map counts `deferred` and `waived` where it counted `routed`
> and `discarded`. [data-model.md](data-model.md) records the renamed keys.
>
> **Signpost:** [079](../079-review-and-analysis-work-converges/spec.md) changed the records and the gate. `review.md` gains `excluded`, `contract-breaks`, `open-findings` and `fix-rounds-open`, a stored decision may read `decided-by: rule`, the gate blocks on `fix-round-loop-open` and `review-owed` with every review check ahead of the analyze checks, and `compute-review-scope`'s window and scope replace the union this spec defined.
>
> **Signpost:** [081 — Reviews and checks follow what changed](../081-reviews-and-checks-follow-what-changed/spec.md) retired the gate's review-staleness check, `check-review-freshness` and audit Family 19. A review is owed for code alone, so a changed scenario or data model owes an analysis and no review; `reviewed-digest` now only puts each contract it says changed in the scope of a review that runs.
>
> **Signpost:** [082](../082-rule-assessments-converge-across-runs/spec.md) added the rule assessments to the analyze record and `write-analysis`: the `rule-verdicts`, `unjudged-rules`, `rule-digest` and `section-digest` fields, the `rule-verdicts` and `judged-rules` arguments, `contradictions` in the result, and a count of the rules left unjudged in `rule-assessments-not-checked`. The gate also blocks `done` with `unjudged-rules` while the record names any. Its data model carries the shapes.
>
> **Signpost:** [073 — Decided rule departures are recorded](../073-decided-rule-departures-are-recorded/spec.md) added the `waived` verdict to `rule-verdicts`, the `waived` and `waived-count` result fields and the `## Waived rules` body section of `write-analysis`, and derives departure waivers in `write-review` and expires them in `process-waivers`. Its data model carries the shapes.
>
> **Signpost:** [067 — Analyze and Audit Checks](../067-analyze-and-audit-checks/spec.md) added reasons to the analysis record's closed set of unexamined reasons, each listed with its class in [data-model.md](data-model.md): its path families now run at `in-progress` and say when they do not run, its reference, integrity and decision-reason checks name what they could not judge, and a path that leaves the project is its own reason.
>
> **Signpost:** [050 — Constitution](../050-constitution/spec.md)'s AC24 forbids a line-number citation in a spec artifact; AC6 here makes removing a citation's line suffix a mechanical edit, so the strips of 050's sweep reopened no spec on their own.
>
> **Signpost:** [067 — Analyze and Audit Checks](../067-analyze-and-audit-checks/spec.md)'s AC6 added two refusals to `write-analysis`: a gating finding at a design subject of the spec recorded deferred to its own `tasks.md`, and one recorded undispositioned at a subject a fixed finding of the run cites. [data-model.md](data-model.md) states them.
>
> **Signpost:** [083 — Commit attribution](../083-commit-attribution/spec.md) states whose change a commit is, and added `commits-examined` and `commits-unclaimed` to `compute-review-scope`'s result, inline in both forms, and a line stating them to the `## Summary` `write-review` renders. [data-model.md](data-model.md) states the fields and the file form's size with them.
>
> **Signpost:** [084 — Reopen for owed code, review every code change](../084-reopen-for-owed-code-review-every-code-change/spec.md) added a project record in the review record's schema: `{specs-root}/review.md`, the latest review of the code no spec claims, with `spec: project`, no criteria fields, no `reviewed-digest`, no status and no gate. `write-review` writes it when called with no feature, and its seed with `seed`. On a `done` spec, scenario `criteria-are-verified-in-review`'s untick waits on the owner saying which side is correct, as that scenario's Behavior states. Its AC23 leaves out of a spec's scope an uncommitted path another open spec's plan holds or one under another spec's directory, as scenario `review-scope-includes-uncommitted-work`'s edge cases state.
>
> **Signpost:** [085 — The audit-record gate reads records through the runtime](../085-the-audit-record-gate-reads-records-through-the-runtime/spec.md) gave the records' loaders a corpus caller, `check-audit-records`, which the shipped CI template's audit-record gate runs. `load_record` split into its read and parse halves, `read_record` and `parse_record`, which it composes, so that caller reads each record file once and parses its text into the record and a `blocking` probe; the loaders and their callers are unchanged.
>
> **Signpost:** [086 — Review records hold only what their scope judged](../086-review-records-hold-only-what-their-scope-judged/spec.md) changed four surfaces this spec owns: `write-review` refuses an outcome on a file outside the run's scope, `process-decisions` and `process-waivers` report `dropped` and `ownership`, and a first review's `compute-review-scope` holds the files the spec's attributed commits changed, each in this spec's data model.
>
> **Signpost:** [088 — Rule judgments cost only what changed](../088-rule-judgments-cost-only-what-changed/spec.md) added `rules-judged` and `rules-carried` to the analyze record, which `write-analysis` writes on every record, and narrowed which stored verdicts it carries: a rule file whose digest moved is compared rule by rule at the record's `analyzed-against`. Its `backfill-section-digest` writes `section-digest` outside a run, into a record still current that carries none. Its data model carries the shapes, and [data-model.md](data-model.md)'s `write-analysis` rule-assessment bullet points there.
>
> **Signpost:** [089 — The pipeline's own cost is stated and bounded](../089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md) moved the analyze reference's account of the two constitution reasons `write-analysis` adds itself, `constitution-unresolved` and `constitution-registry-unreadable`, into `write-analysis`' description. No behavior changed.
>
> **Signpost:** [051 — Branch-scoped spec numbering](../051-branch-scoped-spec-numbering/spec.md)'s task 40 reads a sequential slug holding a `.`, so a cross-spec-impact entry such as `050-x/../../elsewhere` parses as a feature name. The gate's containment refuses its `..` and reports the entry `outside-project`, never read, where the parse used to refuse it as `target-missing`. [plan.md](plan.md) states it.

## Motivation

022's data model had reached 99,953 bytes (`wc -c` at `fd8e44a6`, 2026-10-15) against a 50,000-byte read size, and trimming could not close the gap, since its content was contract. The primitives that write and judge the audit records were a slice of it with a single subject, so they became a spec of their own.

## The review record

`compute-review-scope` resolves the review's diff base, whose start `base-source` names, and its scope, the spec's own change, with what it left out under `excluded`. `process-waivers` classifies the recorded waivers against the passes' findings and `process-decisions` the stored decisions, before anything is written. `write-review` writes `review.md`: the report, and in its frontmatter the record — the violation counts and `blocking`, the observations' `dispositions:`, `examined` as the caller's claim over a `scope` the primitive derives, the criteria step's verdicts (`criteria-judged`, `criteria-met`, `criteria-not-met` and `criteria-verdicts`), and `reviewed-digest`, which only `compute-review-scope` reads (spec 081).

## The analyze record

`write-analysis` writes `analysis.md`: the record in its frontmatter and a fixed report skeleton below it. It derives `blocking`, `unexamined`, the `dispositions:` map and the digest of what the run read, and never accepts them from the caller.

## The completion gate

`check-review-gate` evaluates `/{project}:implement`'s pre-`done` gate in the order its description states (`ductus check-review-gate --help`), the first failure winning: a spec already `done`, the feature's markdown lint, an unresolved question in the spec body's `## Open Questions` (AC7), then one in a scenario, an unchecked task, an unticked acceptance criterion (only a review ticks one), an undischarged `cross-spec-impact:` entry, then every review check and last every analyze check. The review checks are the review record, a record that predates dispositions, an outstanding gating finding, a fix-round loop still open or a review fix round that needed a re-read and has neither one nor a waiver, and a review owed; the analyze checks are the analyze record and its freshness, a loaded rule no run has judged, a record that predates dispositions, and an outstanding gating finding. `diff-cross-spec` reports the sibling specs the feature's own run has changed, for the summary `/{project}:implement` shows beside the gate.

## Record freshness

A record is stale when the files it read have changed since, compared by content: each record carries a per-path sha256 of its subjects as the run read them from disk. The analysis's subjects are every markdown file under the feature except `analysis.md` (`is_analyze_subject` in `runtime/src/primitives/analyze_subjects.rs`), with `spec.md` digested less its acceptance criteria's checkbox state, so a tick does not stale the analysis (`scenarios/checkbox-state-is-outside-the-analysis-digest.md`), and on a `done` spec the comparison also ignores an in-place edit to `plan.md` or `tasks.md` (`scenarios/a-done-specs-plan-edit-leaves-its-analysis-current.md`). The recorded commit is provenance, read only to exempt a mechanical rename sweep or a line-number strip (AC6). The review's digest covers the spec's durable contracts, `scenarios/*.md` and `data-model.md`, and no gate check compares it (spec 081): a review is owed for code alone, so a changed contract owes an analysis, and `compute-review-scope` puts each contract the digest says changed in the scope of a review that runs.

## Acceptance Criteria

- [x] AC1: `write-analysis` writes `analysis.md` — the run's record in its frontmatter and a fixed report skeleton below it — deriving `blocking` from the gating tiers rather than accepting it, and refusing a spec whose `spec.md` frontmatter does not parse. `check-review-gate` reads the review record from `review.md` and the analyze record from `analysis.md`, and reports `not-analyzed` and `analyze-findings` after every review check.
- [x] AC2: `write-analysis` records `unexamined-by-reason` over the closed skip-reason set and derives `unexamined` by summing it, so the total and its parts cannot disagree. The map is omitted when empty, a malformed pair is rejected rather than defaulted to zero, and the written total is returned so a caller can confirm agreement.
- [x] AC3: `write-review` records `reviewed-digest`, a per-path sha256 of the durable contracts (`scenarios/*.md` and `data-model.md`) as the review read them from disk, and `compute-review-scope` compares it against the same files now: each changed contract on disk inside the project joins the scope of a review that runs, and owes no review of its own (spec 081). A contract changed only by a mechanical sweep since `reviewed-against` is exempt, and when a tree is unavailable every candidate is kept rather than dropped. A record with no digest adds no contract to the scope, since what it read is unknown; a spec with no durable contracts records an empty digest, which reads as current. `check-review-gate` compares no digest. `reviewed-against` is the head of the scope the review's passes read, which `write-review` guards (scenario `a-commit-after-the-scope-was-resolved-refuses-the-write`), and, for a record the gate holds, where `compute-review-scope` starts the next window (spec 079).
- [x] AC4: `check-review-gate` reports a spec at `status: done` as having no transition to gate — its own blocked variant, never `passed: true` — ordered first, ahead of the markdown lint, so a completed spec is never held against a later lint violation or a freshness check its own completing `set-status` disturbed. Only the exact value `done` short-circuits; an unrecognized status falls through to the checks, and `/{project}:implement` halts on the outcome cleanly.
- [x] AC5: `check-review-gate` blocks `in-progress → done` on an undischarged `cross-spec-impact:` entry, ordered after the scenario-question check and ahead of the review-record checks. Discharge is the reciprocal link — the named spec's body or a scenario under it links back — read with `derive-dependencies`' matcher over the pointer scope, so a blockquoted signpost discharges. An affected spec whose directory, `spec.md`, `scenarios/` or a scenario is a symbolic link leaving the project, or that holds a scenario whose name is not UTF-8 and so has no spelling to contain, is never read: it is reported as `outside-project`, with the link or that reason, and holds `done`. The result reports each entry as `discharged`, `undischarged`, `target-missing`, `self-reference` or `outside-project` on a pass as well as a block, and the check never writes.
- [x] AC6: **Stripping a line-number suffix is mechanical.** A changed line counts as mechanical when its only difference from the original is a removed `:N`, `:N-M` or `:N:C` suffix, or a removed `#LN` or `#LN-LM` anchor, after a path ending in a file extension, a listed one when the path holds no `/`, so a host's port is no strip. It counts under `mechanical_sweep`'s one rule, which the analysis record's freshness (`analyze_subjects::freshness_of`) and the review record's digest (`analyze_subjects::review_freshness`, called from `compute_review_scope::contracts_against_digest`) both apply through `analyze_subjects::exempt_renames`. A commit that only strips such suffixes therefore stales no analysis and adds no contract to a review's scope through the review record's digest. A line that changes anything else is judged as before. §drift-prevention's mechanical-sweep rule names this case beside the deprecated-label substitution.
- [x] AC7: `check-review-gate` blocks `in-progress → done` while the spec body's `## Open Questions` section holds an unresolved question, counted by the parser that counts a spec's open questions, as its own blocked variant ordered ahead of the review and analysis records, so no record, deferral or waiver releases it.

## Open Questions

*None.*

## Resolved Questions

- **Why a spec of its own rather than a scenario on 022?** `/{project}:specify`'s routing gate offered 022, the runtime-owning spec (`runtime_home` in `runtime/src/primitives/derive_routing_candidates.rs`). Declined: 022's data model exceeded one read, and these primitives share one subject — the two audit records and the gate that reads them — that no other part of 022 needs to understand. (Operator-approved split, 2026-10-15.)
- **Why two new specs and not one?** One subject per spec: this one holds the audit records and the gate that reads them, and `067-analyze-and-audit-checks` the checks whose findings feed the analyze record, which have readers these primitives do not — the `/{project}:audit` families and the pre-commit hook. Size does not decide it: one spec holding both would carry a data model of about 40 KB (the two as built, 19,775 and 20,201 bytes by `wc -c` at `391af75b`, 2026-10-15), some 10 KB under the 50,000-byte read size, where two keep each near 20 KB; 022's 44,823 bytes there are the same either way. The dependency runs 067 → 066 → 022.
- **Why split from code-review:** 020 owns `/{project}:review`, the command and what a review decides; this spec owns the primitives that record a review and an analysis and the gate that reads both records, which `/{project}:analyze` and `/{project}:implement` share. Folded into 020, the analyze record and the completion gate would sit in the code-review spec, and the two still meet only where a review decision changes a record's shape, as 020's AC19 did, through `cross-spec-impact:` and this spec's signpost. Recorded 2026-11-22, when 066's reopen for that AC made audit Family 7 (`scripts/audit/sibling-coupling.sh`) pair the two.
